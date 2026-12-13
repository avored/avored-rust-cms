use std::{io::ErrorKind, path::PathBuf};

use async_trait::async_trait;
use tokio::{fs, io::AsyncWriteExt};
use uuid::Uuid;

use crate::error::{Error, Result};

#[async_trait]
pub trait AssetStorage: Send + Sync {
    async fn store(&self, bytes: &[u8]) -> Result<String>;
    async fn read(&self, storage_key: &str) -> Result<Vec<u8>>;
    async fn delete(&self, storage_key: &str) -> Result<()>;
}

#[derive(Clone)]
pub struct LocalAssetStorage {
    root: PathBuf,
}

impl LocalAssetStorage {
    pub async fn new(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        fs::create_dir_all(&root).await?;
        Ok(Self { root })
    }

    fn storage_path(&self, storage_key: &str) -> Result<PathBuf> {
        Uuid::parse_str(storage_key)
            .map_err(|_| Error::Generic("Asset storage key is invalid".to_string()))?;
        Ok(self.root.join(storage_key))
    }

    async fn remove_temporary_file(&self, path: &PathBuf) -> Result<()> {
        match fs::remove_file(path).await {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(Error::Generic(format!(
                "Could not remove partial asset file: {error}"
            ))),
        }
    }
}

#[async_trait]
impl AssetStorage for LocalAssetStorage {
    async fn store(&self, bytes: &[u8]) -> Result<String> {
        let storage_key = Uuid::new_v4().to_string();
        let target_path = self.storage_path(&storage_key)?;
        let temporary_path = self.root.join(format!(".{storage_key}.tmp"));

        let write_result = async {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary_path)
                .await?;
            file.write_all(bytes).await?;
            file.sync_all().await
        }
        .await;

        if let Err(write_error) = write_result {
            if let Err(cleanup_error) = self.remove_temporary_file(&temporary_path).await {
                tracing::error!(
                    error = %cleanup_error,
                    "Failed to clean up partial asset file after write failure"
                );
                return Err(Error::Generic(format!(
                    "Asset write failed ({write_error}) and temporary-file cleanup failed ({cleanup_error})"
                )));
            }
            return Err(write_error.into());
        }

        if let Err(rename_error) = fs::rename(&temporary_path, &target_path).await {
            if let Err(cleanup_error) = self.remove_temporary_file(&temporary_path).await {
                tracing::error!(
                    error = %cleanup_error,
                    "Failed to clean up temporary asset file after rename failure"
                );
                return Err(Error::Generic(format!(
                    "Asset finalization failed ({rename_error}) and temporary-file cleanup failed ({cleanup_error})"
                )));
            }
            return Err(rename_error.into());
        }

        Ok(storage_key)
    }

    async fn read(&self, storage_key: &str) -> Result<Vec<u8>> {
        let path = self.storage_path(storage_key)?;
        fs::read(path).await.map_err(Into::into)
    }

    async fn delete(&self, storage_key: &str) -> Result<()> {
        let path = self.storage_path(storage_key)?;
        fs::remove_file(path).await?;
        Ok(())
    }
}
