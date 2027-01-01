//! Files in memory, for tests.

use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard, PoisonError},
};

use async_trait::async_trait;

use super::{FileStore, FileStoreError};

/// Keeps files until the program ends.
#[derive(Debug, Default)]
pub struct MemoryStore {
    files: Mutex<HashMap<String, Vec<u8>>>,
}

impl MemoryStore {
    /// How many files there are.
    pub fn count(&self) -> usize {
        self.files().len()
    }

    fn files(&self) -> MutexGuard<'_, HashMap<String, Vec<u8>>> {
        self.files.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[async_trait]
impl FileStore for MemoryStore {
    async fn put(&self, key: &str, content: Vec<u8>, _: &str) -> Result<(), FileStoreError> {
        self.files().insert(key.to_owned(), content);
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<Vec<u8>, FileStoreError> {
        self.files()
            .get(key)
            .cloned()
            .ok_or(FileStoreError::Missing)
    }

    async fn delete(&self, key: &str) -> Result<(), FileStoreError> {
        self.files().remove(key);
        Ok(())
    }
}
