use crate::{
    core::domain::entities::asset::{
        AssetFolderModel, AssetModel, StorableAsset, StorableAssetFolder,
    },
    error::Result,
};

#[async_trait::async_trait]
pub trait AssetRepository: Send + Sync {
    async fn create_asset(&self, asset: StorableAsset) -> Result<AssetModel>;
    async fn find_asset_by_id(&self, id: &str) -> Result<AssetModel>;
    async fn list_assets(&self, folder_id: Option<&str>) -> Result<Vec<AssetModel>>;
    async fn delete_asset(&self, id: &str) -> Result<()>;

    async fn create_folder(&self, folder: StorableAssetFolder) -> Result<AssetFolderModel>;
    async fn find_folder_by_id(&self, id: &str) -> Result<AssetFolderModel>;
    async fn list_folders(&self, parent_id: Option<&str>) -> Result<Vec<AssetFolderModel>>;
    async fn folder_is_empty(&self, id: &str) -> Result<bool>;
    async fn delete_folder(&self, id: &str) -> Result<()>;
}
