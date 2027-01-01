//! The record of a file.

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{FileAudience, FileFormat};

/// A file, without its content.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct StoredFile {
    /// File id. Also its name in the storage.
    pub id: Uuid,
    /// Name with its ending.
    pub name: String,
    /// What it is.
    pub type_id: Option<Uuid>,
    /// Name of that type, such as "Installation photo".
    pub type_name: Option<String>,
    /// Who gets to see it.
    pub audience: FileAudience,
    /// A remark.
    pub note: Option<String>,
    /// Its format.
    pub format: FileFormat,
    /// Size in bytes.
    pub size_bytes: i64,
    /// Who uploaded it. Empty for customers, and if their account is gone.
    pub uploaded_by_name: Option<String>,
    /// When it was uploaded.
    pub created_at: DateTime<Utc>,
}
