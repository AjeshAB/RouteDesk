//! Where uploaded files are kept.

use std::path::PathBuf;

use super::env_reader::{ConfigError, optional, required};

/// The chosen storage.
#[derive(Clone)]
pub enum FileStorage {
    /// An S3-compatible bucket.
    Bucket(BucketSettings),
    /// A folder on this computer. For development, or a single server with backups.
    Folder(PathBuf),
}

/// Where the bucket is and how to log in to it.
#[derive(Clone)]
pub struct BucketSettings {
    /// Name of the bucket.
    pub bucket: String,
    /// Region, such as `ap-south-1`.
    pub region: String,
    /// Address of the storage. Empty for Amazon S3.
    pub endpoint: Option<String>,
    /// Name of the access key.
    pub access_key_id: String,
    /// The secret that belongs to it.
    pub secret_access_key: String,
}

impl FileStorage {
    /// Reads the settings. A bucket wins over a folder.
    pub(super) fn from_env() -> Result<Self, ConfigError> {
        if let Some(bucket) = optional("FILES_BUCKET") {
            return Ok(Self::Bucket(BucketSettings {
                bucket,
                region: required("FILES_REGION")?,
                endpoint: optional("FILES_ENDPOINT"),
                access_key_id: required("FILES_ACCESS_KEY_ID")?,
                secret_access_key: required("FILES_SECRET_ACCESS_KEY")?,
            }));
        }
        optional("FILES_FOLDER")
            .map(|folder| Self::Folder(folder.into()))
            .ok_or(ConfigError::Missing("FILES_BUCKET"))
    }
}
