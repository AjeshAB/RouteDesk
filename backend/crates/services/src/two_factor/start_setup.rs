//! Starting to set up an authenticator app.

use common::security::AuthenticatorKey;
use documents::qr_code_svg;
use domain::{shared::DomainError, two_factor::TwoFactorSetup};

use super::shared::{require_own_password, seal_key};
use crate::{AppContext, ServiceResult, auth::SignedIn};

/// Creates a new secret for the person's app and returns it with a QR code.
///
/// Nothing changes at sign-in yet: that needs [`confirm_setup`](super::confirm_setup)
/// with a first code, which proves that the app has the secret. Starting again
/// replaces a secret whose setup was not finished.
pub async fn start_setup(ctx: &AppContext, current: &SignedIn) -> ServiceResult<TwoFactorSetup> {
    require_own_password(current)?;
    let user = &current.user;
    if user.two_factor_enabled {
        return Err(DomainError::Conflict(
            "Two-step sign-in is on already. Turn it off first to use another app.".to_owned(),
        )
        .into());
    }

    let key = AuthenticatorKey::generate(&user.email)?;
    let ciphertext = seal_key(ctx, user.id, &key)?;
    let setup = TwoFactorSetup {
        secret: key.secret_text(),
        setup_address: key.setup_address(),
        qr_code_svg: qr_code_svg(&key.setup_address())?,
    };

    let mut tx = ctx.pool.begin().await?;
    db::user_two_factor::start_setup(&mut tx, user.id, &ciphertext, ctx.secret_box.key_id())
        .await?;
    tx.commit().await?;
    Ok(setup)
}
