//! Files in a folder of this computer.

use std::path::Path;

use async_trait::async_trait;
use object_store::local::LocalFileSystem;

use super::{FileStore, FileStoreError, object};

/// Keeps files in a folder. For development or a single server: a folder has no
/// copies elsewhere and cannot be shared by several servers.
#[derive(Debug)]
pub struct FolderStore(LocalFileSystem);

impl FolderStore {
    /// Uses a folder, which is made if it is missing.
    pub fn new(folder: &Path) -> Result<Self, FileStoreError> {
        std::fs::create_dir_all(folder).map_err(|error| {
            FileStoreError::Failed(format!("the folder cannot be made: {error}"))
        })?;
        LocalFileSystem::new_with_prefix(folder)
            .map(Self)
            .map_err(object::explain)
    }
}

#[async_trait]
impl FileStore for FolderStore {
    async fn put(&self, key: &str, content: Vec<u8>, _: &str) -> Result<(), FileStoreError> {
        object::put(&self.0, key, content, None).await
    }

    async fn get(&self, key: &str) -> Result<Vec<u8>, FileStoreError> {
        object::get(&self.0, key).await
    }

    async fn delete(&self, key: &str) -> Result<(), FileStoreError> {
        object::delete(&self.0, key).await
    }
}
