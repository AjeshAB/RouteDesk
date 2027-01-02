//! What people see of their two-step sign-in.

use serde::Serialize;
use utoipa::ToSchema;

/// Whether two-step sign-in is on, and whether it has to be.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TwoFactorStatus {
    /// Whether codes from an app are asked for at sign-in.
    pub is_enabled: bool,
    /// Whether one of the person's roles insists on it. It cannot be turned off
    /// then.
    pub is_required: bool,
    /// Backup codes that have not been used yet.
    pub backup_codes_left: i64,
}

/// What an app needs to be set up. Shown to its owner once, while setting up.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct TwoFactorSetup {
    /// The secret in letters, for typing into an app by hand.
    pub secret: String,
    /// The `otpauth://` address, which phones open in their app.
    pub setup_address: String,
    /// A QR code of the address, as an SVG picture.
    pub qr_code_svg: String,
}
