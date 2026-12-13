use crate::{
    core::domain::{
        entities::asset::{AssetFolderModel, AssetModel, StorableAsset, StorableAssetFolder},
        repositories::asset_repository::AssetRepository,
    },
    error::{Error, Result},
};

#[derive(Clone)]
pub struct AssetUseCase<R: AssetRepository> {
    repository: R,
}

impl<R: AssetRepository> AssetUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn create_asset(&self, asset: StorableAsset) -> Result<AssetModel> {
        if let Some(folder_id) = asset.folder_id.as_deref() {
            self.repository.find_folder_by_id(folder_id).await?;
        }
        self.repository.create_asset(asset).await
    }

    pub async fn get_asset(&self, id: &str) -> Result<AssetModel> {
        self.repository.find_asset_by_id(id).await
    }

    pub async fn list_assets(&self, folder_id: Option<&str>) -> Result<Vec<AssetModel>> {
        if let Some(folder_id) = folder_id {
            self.repository.find_folder_by_id(folder_id).await?;
        }
        self.repository.list_assets(folder_id).await
    }

    pub async fn delete_asset(&self, id: &str) -> Result<AssetModel> {
        let asset = self.repository.find_asset_by_id(id).await?;
        self.repository.delete_asset(id).await?;
        Ok(asset)
    }

    pub async fn create_folder(&self, mut folder: StorableAssetFolder) -> Result<AssetFolderModel> {
        folder.name = folder.name.trim().to_string();
        if !is_valid_folder_name(&folder.name) {
            return Err(Error::BadRequest(
                crate::core::domain::entities::ApiErrorResponse {
                    status: false,
                    errors: vec![crate::core::domain::entities::ErrorMessageResponse {
                        key: "name".to_string(),
                        message: "Folder names must be non-empty single path segments.".to_string(),
                    }],
                    request_id: None,
                },
            ));
        }
        if let Some(parent_id) = folder.parent_id.as_deref() {
            self.repository.find_folder_by_id(parent_id).await?;
        }
        self.repository.create_folder(folder).await
    }

    pub async fn get_folder(&self, id: &str) -> Result<AssetFolderModel> {
        self.repository.find_folder_by_id(id).await
    }

    pub async fn list_folders(&self, parent_id: Option<&str>) -> Result<Vec<AssetFolderModel>> {
        if let Some(parent_id) = parent_id {
            self.repository.find_folder_by_id(parent_id).await?;
        }
        self.repository.list_folders(parent_id).await
    }

    pub async fn delete_folder(&self, id: &str) -> Result<()> {
        self.repository.find_folder_by_id(id).await?;
        if !self.repository.folder_is_empty(id).await? {
            return Err(Error::BadRequest(
                crate::core::domain::entities::ApiErrorResponse {
                    status: false,
                    errors: vec![crate::core::domain::entities::ErrorMessageResponse {
                        key: "folder".to_string(),
                        message: "Folders must be empty before they can be deleted.".to_string(),
                    }],
                    request_id: None,
                },
            ));
        }
        self.repository.delete_folder(id).await
    }
}

fn is_valid_folder_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name
            .chars()
            .any(|character| character.is_control() || matches!(character, '/' | '\\'))
        && name.len() <= 255
}
