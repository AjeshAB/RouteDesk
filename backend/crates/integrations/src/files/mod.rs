//! Keeping the content of uploaded files.
//!
//! [`BucketStore`] works with every S3-compatible storage. [`FolderStore`] is
//! for development and [`MemoryStore`] for tests.

mod bucket_store;
mod file_store;
mod folder_store;
mod memory_store;
mod object;

pub use bucket_store::BucketStore;
pub use file_store::{FileStore, FileStoreError};
pub use folder_store::FolderStore;
pub use memory_store::MemoryStore;
