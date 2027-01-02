//! Remembering the browsers that logged in to an account.
//!
//! After a correct password, the browser keeps a mark that only this server
//! can make. Guesses from elsewhere then cannot lock the person out on their
//! own devices: the limits for an account and for a network address as a whole
//! leave marked browsers alone.

use chrono::{Duration, NaiveDate, Utc};

use crate::{AppContext, ServiceError, ServiceResult};

/// Ties the mark to its purpose, so no other sealed value can pass for one.
const PURPOSE: &[u8] = b"known login device";

/// How long a mark counts, in days. The cookie lasts as long.
pub const KNOWN_DEVICE_DAYS: i64 = 180;

/// Makes the mark for a browser that just gave the right password.
pub(super) fn mark_device(ctx: &AppContext, email: &str) -> ServiceResult<String> {
    let today = Utc::now().date_naive();
    ctx.secret_box
        .seal(&format!("{today} {email}"), PURPOSE)
        .map_err(|error| ServiceError::Internal(error.to_string()))
}

/// Whether a browser's mark is one that we made for this email, recently.
pub(super) fn is_known_device(ctx: &AppContext, mark: Option<&str>, email: &str) -> bool {
    let Some(plain) = mark.and_then(|mark| ctx.secret_box.open(mark, PURPOSE).ok()) else {
        return false;
    };
    let Some((day, marked_email)) = plain.split_once(' ') else {
        return false;
    };
    let Ok(day) = day.parse::<NaiveDate>() else {
        return false;
    };
    let oldest = Utc::now().date_naive() - Duration::days(KNOWN_DEVICE_DAYS);
    marked_email == email && day >= oldest
}
