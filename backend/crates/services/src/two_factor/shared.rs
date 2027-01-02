//! What the services of two-step sign-in have in common: keys and codes.

use chrono::Utc;
use common::security::{AuthenticatorKey, generate_backup_codes, hash_backup_code};
use domain::{
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    shared::DomainError,
    two_factor::{BACKUP_CODE_COUNT, SignInCode, format_backup_code},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{AppContext, ServiceError, ServiceResult, auth::SignedIn, shared::passwords};

/// Which kind of code was accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AcceptedCode {
    /// A code from the app.
    App,
    /// One of the backup codes, which is now used up.
    Backup,
}

/// What ties an encrypted secret or a hashed backup code to its owner, so it
/// cannot be moved to another person's row.
pub(crate) fn owner(user_id: Uuid) -> Vec<u8> {
    [b"two_factor:".as_slice(), user_id.as_bytes()].concat()
}

/// Seconds since 1970, as the codes count time.
fn now_seconds() -> u64 {
    u64::try_from(Utc::now().timestamp()).unwrap_or_default()
}

/// Encrypts a new key for storage: the ciphertext and the id of the key used.
pub(crate) fn seal_key(
    ctx: &AppContext,
    user_id: Uuid,
    key: &AuthenticatorKey,
) -> ServiceResult<Vec<u8>> {
    Ok(ctx.secret_box.encrypt(&key.to_stored(), &owner(user_id))?)
}

/// Loads and decrypts a person's key, holding its row until the transaction
/// ends. Returns the key and whether its setup was finished.
pub(crate) async fn lock_key(
    ctx: &AppContext,
    conn: &mut PgConnection,
    user_id: Uuid,
    email: &str,
) -> ServiceResult<Option<(AuthenticatorKey, bool)>> {
    let Some(stored) = db::user_two_factor::lock(conn, user_id).await? else {
        return Ok(None);
    };
    let text = ctx
        .secret_box
        .decrypt(&stored.ciphertext, &owner(user_id))?;
    let key = AuthenticatorKey::from_stored(&text, email)?;
    Ok(Some((key, stored.is_enabled)))
}

/// Refuses further codes while a person has given too many wrong ones.
pub(crate) async fn require_not_blocked(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> ServiceResult<()> {
    if db::failed_two_factor_codes::count_recent(conn, user_id)
        .await?
        .is_blocked()
    {
        return Err(DomainError::TooManyAttempts.into());
    }
    Ok(())
}

/// Checks a code and uses it up if it is right. Returns `None` if it is wrong.
///
/// Call [`refuse_code`] after a wrong code, once the transaction was rolled
/// back, so that the wrong code is counted even though nothing else is kept.
pub(crate) async fn accept_code(
    conn: &mut PgConnection,
    user_id: Uuid,
    key: &AuthenticatorKey,
    code: &SignInCode,
) -> ServiceResult<Option<AcceptedCode>> {
    match code {
        SignInCode::App(digits) => {
            let Some(step) = key.matching_step(digits, now_seconds()) else {
                return Ok(None);
            };
            let step =
                i64::try_from(step).map_err(|error| ServiceError::Internal(error.to_string()))?;
            // A code that was taken once is refused, even within its 30 seconds.
            Ok(db::user_two_factor::use_step(conn, user_id, step)
                .await?
                .then_some(AcceptedCode::App))
        }
        SignInCode::Backup(text) => {
            let hash = hash_backup_code(&owner(user_id), text);
            Ok(db::user_two_factor::use_backup_code(conn, user_id, &hash)
                .await?
                .then_some(AcceptedCode::Backup))
        }
    }
}

/// Counts a wrong code and returns the error to show for it.
pub(crate) async fn refuse_code(ctx: &AppContext, user_id: Uuid) -> ServiceError {
    let counted = async {
        let mut conn = ctx.pool.acquire().await?;
        db::failed_two_factor_codes::insert(&mut conn, user_id).await
    }
    .await;
    if let Err(error) = counted {
        return error.into();
    }
    DomainError::field(
        "code",
        "This code is not right. Check that the time on your phone is correct, and use the newest code.",
    )
    .into()
}

/// Forgets a person's wrong codes after a right one.
pub(crate) async fn forget_wrong_codes(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> ServiceResult<()> {
    Ok(db::failed_two_factor_codes::clear(conn, user_id).await?)
}

/// Replaces a person's backup codes with new ones, and returns them grouped for
/// reading. They are shown this once and never again.
pub(crate) async fn issue_backup_codes(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> ServiceResult<Vec<String>> {
    let codes = generate_backup_codes(BACKUP_CODE_COUNT).map_err(ServiceError::random)?;
    let hashes: Vec<Vec<u8>> = codes
        .iter()
        .map(|code| hash_backup_code(&owner(user_id), code))
        .collect();
    db::user_two_factor::replace_backup_codes(conn, user_id, &hashes).await?;
    Ok(codes.iter().map(|code| format_backup_code(code)).collect())
}

/// Refuses these services to somebody who still has a temporary password,
/// who has to replace it first.
pub(crate) fn require_own_password(current: &SignedIn) -> ServiceResult<()> {
    if current.user.must_change_password {
        return Err(DomainError::PasswordChangeRequired.into());
    }
    Ok(())
}

/// Checks the person's password, for changes that need it again.
pub(crate) async fn require_password(
    conn: &mut PgConnection,
    user_id: Uuid,
    password: String,
) -> ServiceResult<()> {
    let credentials = db::users::lock_credentials(conn, user_id)
        .await?
        .ok_or(DomainError::NotFound("The user"))?;
    if !passwords::verify(password, Some(credentials.password_hash)).await? {
        return Err(DomainError::field("password", "The password is not correct.").into());
    }
    Ok(())
}

/// Writes what happened to a person's two-step sign-in to the change log.
pub(crate) async fn record(
    conn: &mut PgConnection,
    actor_id: Uuid,
    user_id: Uuid,
    action: ChangeAction,
) -> ServiceResult<()> {
    db::change_log::insert(
        conn,
        ChangeEntry {
            actor_id: Some(actor_id),
            rule_name: None,
            entity_type: EntityType::User,
            entity_id: user_id,
            action,
            changes: Changes::default(),
        },
    )
    .await?;
    Ok(())
}
