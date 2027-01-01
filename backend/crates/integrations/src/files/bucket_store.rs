//! Files in an S3-compatible bucket.

use std::time::Duration;

use async_trait::async_trait;
use common::config::BucketSettings;
use object_store::{
    RetryConfig,
    aws::{AmazonS3, AmazonS3Builder},
};

use super::{FileStore, FileStoreError, object};

/// How long a request is tried again after a failure. Someone is waiting, so this
/// has to end well before a browser or proxy gives up.
const RETRY_FOR: Duration = Duration::from_secs(10);

/// Keeps files in a bucket. It has to be private: RouteDesk checks who may see a
/// file and passes it on itself.
#[derive(Debug)]
pub struct BucketStore(AmazonS3);

impl BucketStore {
    /// Prepares the connection. Does not contact the storage yet.
    pub fn new(settings: BucketSettings) -> Result<Self, FileStoreError> {
        let mut builder = AmazonS3Builder::new()
            .with_bucket_name(settings.bucket)
            .with_region(settings.region)
            .with_access_key_id(settings.access_key_id)
            .with_secret_access_key(settings.secret_access_key)
            .with_retry(RetryConfig {
                max_retries: 3,
                retry_timeout: RETRY_FOR,
                ..RetryConfig::default()
            });
        if let Some(endpoint) = settings.endpoint {
            builder = builder
                // Without encryption only if the address says so, for a storage
                // on the same machine.
                .with_allow_http(endpoint.starts_with("http://"))
                .with_endpoint(endpoint);
        }
        builder.build().map(Self).map_err(object::explain)
    }

    /// Checks that files can be stored, read and removed with these settings, so
    /// that a mistake shows at the start and not at the first upload.
    pub async fn check(&self) -> Result<(), FileStoreError> {
        const KEY: &str = "connection-check";
        self.put(KEY, b"RouteDesk".to_vec(), "text/plain").await?;
        self.get(KEY).await?;
        self.delete(KEY).await
    }
}

#[async_trait]
impl FileStore for BucketStore {
    async fn put(
        &self,
        key: &str,
        content: Vec<u8>,
        content_type: &str,
    ) -> Result<(), FileStoreError> {
        object::put(&self.0, key, content, Some(content_type)).await
    }

    async fn get(&self, key: &str) -> Result<Vec<u8>, FileStoreError> {
        object::get(&self.0, key).await
    }

    async fn delete(&self, key: &str) -> Result<(), FileStoreError> {
        object::delete(&self.0, key).await
    }
}
