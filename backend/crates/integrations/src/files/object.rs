//! Shared by all kinds of storage that `object_store` offers.

use object_store::{
    Attribute, Attributes, Error, ObjectStore, ObjectStoreExt, PutOptions, path::Path,
};

use super::FileStoreError;

/// Stores content. The type is only for people who look into the storage, and
/// a folder has no place for it.
pub(super) async fn put(
    store: &impl ObjectStore,
    key: &str,
    content: Vec<u8>,
    content_type: Option<&str>,
) -> Result<(), FileStoreError> {
    let mut attributes = Attributes::new();
    if let Some(content_type) = content_type {
        attributes.insert(Attribute::ContentType, content_type.to_owned().into());
    }
    let options = PutOptions {
        attributes,
        ..PutOptions::default()
    };
    store
        .put_opts(&Path::from(key), content.into(), options)
        .await
        .map_err(explain)?;
    Ok(())
}

/// Reads content.
pub(super) async fn get(store: &impl ObjectStore, key: &str) -> Result<Vec<u8>, FileStoreError> {
    let found = store.get(&Path::from(key)).await.map_err(explain)?;
    Ok(found.bytes().await.map_err(explain)?.into())
}

/// Removes content.
pub(super) async fn delete(store: &impl ObjectStore, key: &str) -> Result<(), FileStoreError> {
    match store.delete(&Path::from(key)).await {
        Ok(()) | Err(Error::NotFound { .. }) => Ok(()),
        Err(error) => Err(explain(error)),
    }
}

/// Translates an error of the library.
pub(super) fn explain(error: Error) -> FileStoreError {
    match error {
        Error::NotFound { .. } => FileStoreError::Missing,
        error => FileStoreError::Failed(error.to_string()),
    }
}
