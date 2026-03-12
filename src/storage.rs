use anyhow::Result;
use async_trait::async_trait;
use std::path::{Path, PathBuf};
use tokio::fs;

#[async_trait]
pub trait FileStorage: Send + Sync {
    async fn store(&self, company_id: &str, file_name: &str, bytes: Vec<u8>) -> Result<PathBuf>;
}

#[derive(Debug, Clone)]
pub struct LocalFileStorage {
    root: PathBuf,
}

impl LocalFileStorage {
    pub fn new(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().to_path_buf(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
}

#[async_trait]
impl FileStorage for LocalFileStorage {
    async fn store(&self, company_id: &str, file_name: &str, bytes: Vec<u8>) -> Result<PathBuf> {
        let company_dir = self.root.join(company_id);
        fs::create_dir_all(&company_dir).await?;

        let path = company_dir.join(file_name);
        fs::write(&path, bytes).await?;

        Ok(path)
    }
}
