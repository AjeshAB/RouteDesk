//! What every kind of file storage has in common.

use async_trait::async_trait;

/// The storage failed. The details are for the log only.
#[derive(Debug, thiserror::Error)]
pub enum FileStoreError {
    /// The content is not there.
    #[error("the file is not in the storage")]
    Missing,
    /// The storage refused or could not be reached.
    #[error("file storage: {0}")]
    Failed(String),
}

/// Something that can keep files. Keys are made by the program and never hold
/// what a person typed.
#[async_trait]
pub trait FileStore: Send + Sync {
    /// Stores content under a new key.
    async fn put(
        &self,
        key: &str,
        content: Vec<u8>,
        content_type: &str,
    ) -> Result<(), FileStoreError>;

    /// Reads content.
    async fn get(&self, key: &str) -> Result<Vec<u8>, FileStoreError>;

    /// Removes content. Succeeds if it is gone already.
    async fn delete(&self, key: &str) -> Result<(), FileStoreError>;
}
