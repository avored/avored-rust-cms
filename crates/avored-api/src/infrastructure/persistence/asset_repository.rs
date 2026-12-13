use std::{collections::BTreeMap, sync::Arc};

use surrealdb::types::{Number, Object, Value};
use surrealdb_rpc::QueryResult;

use crate::{
    core::domain::{
        constants::{ASSETS_TABLE_NAME, ASSET_FOLDERS_TABLE_NAME},
        entities::asset::{AssetFolderModel, AssetModel, StorableAsset, StorableAssetFolder},
        repositories::asset_repository::AssetRepository,
    },
    error::{Error, Result},
    infrastructure::persistence::{into_iter_objects, RecordIdExtension},
    providers::avored_database_provider::AvoRedDatabaseProvider,
};

#[derive(Clone)]
pub struct AssetRepositoryImpl {
    database_provider: Arc<AvoRedDatabaseProvider>,
}

impl AssetRepositoryImpl {
    pub fn new(database_provider: Arc<AvoRedDatabaseProvider>) -> Self {
        Self { database_provider }
    }

    async fn count_by_reference(&self, table: &str, field: &str, id: &str) -> Result<u64> {
        let (datastore, session) = &self.database_provider.db;
        let sql = format!("SELECT count() AS total FROM {table} WHERE {field} = $id GROUP ALL;");
        let values = BTreeMap::from([(
            "id".to_string(),
            Value::RecordId(id.to_record_id(ASSET_FOLDERS_TABLE_NAME)),
        )]);
        let response = datastore
            .execute(&sql, session, Some(values.into()))
            .await?;
        let object = into_iter_objects(response)?
            .next()
            .ok_or_else(|| Error::Generic("Count query returned no result".to_string()))??;
        let count = match object.get("total") {
            Some(Value::Number(number)) => number
                .into_int()
                .map_err(|_| Error::Generic("Count query returned an invalid total".to_string()))?,
            _ => {
                return Err(Error::Generic(
                    "Count query returned an invalid total".to_string(),
                ))
            }
        };
        u64::try_from(count)
            .map_err(|_| Error::Generic("Count query returned a negative total".to_string()))
    }
}

#[async_trait::async_trait]
impl AssetRepository for AssetRepositoryImpl {
    async fn create_asset(&self, asset: StorableAsset) -> Result<AssetModel> {
        let (datastore, session) = &self.database_provider.db;
        let folder_id = asset
            .folder_id
            .map(|id| Value::RecordId(id.to_record_id(ASSET_FOLDERS_TABLE_NAME)))
            .unwrap_or(Value::None);
        let values = BTreeMap::from([
            (
                "original_filename".to_string(),
                Value::String(asset.original_filename),
            ),
            ("storage_key".to_string(), Value::String(asset.storage_key)),
            ("mime_type".to_string(), Value::String(asset.mime_type)),
            (
                "size_bytes".to_string(),
                Value::Number(Number::Int(i64::try_from(asset.size_bytes).map_err(
                    |_| Error::Generic("Asset size exceeds database limits".to_string()),
                )?)),
            ),
            ("folder_id".to_string(), folder_id),
            ("created_by".to_string(), Value::String(asset.created_by)),
        ]);
        let response = datastore
            .execute(
                "CREATE assets SET original_filename = $original_filename, storage_key = $storage_key, mime_type = $mime_type, size_bytes = $size_bytes, folder_id = $folder_id, created_at = time::now(), created_by = $created_by RETURN AFTER;",
                session,
                Some(values.into()),
            )
            .await?;
        let object = first_object(response, "Asset create returned no record")?;
        object.try_into()
    }

    async fn find_asset_by_id(&self, id: &str) -> Result<AssetModel> {
        let (datastore, session) = &self.database_provider.db;
        let values = BTreeMap::from([(
            "id".to_string(),
            Value::RecordId(id.to_record_id(ASSETS_TABLE_NAME)),
        )]);
        let response = datastore
            .execute(
                "SELECT * FROM assets WHERE id = $id LIMIT 1;",
                session,
                Some(values.into()),
            )
            .await?;
        let object = first_object(response, "Asset not found")?;
        object.try_into()
    }

    async fn list_assets(&self, folder_id: Option<&str>) -> Result<Vec<AssetModel>> {
        let (datastore, session) = &self.database_provider.db;
        let (sql, values) = match folder_id {
            Some(id) => (
                "SELECT * FROM assets WHERE folder_id = $folder_id ORDER BY created_at DESC;",
                Some(
                    BTreeMap::from([(
                        "folder_id".to_string(),
                        Value::RecordId(id.to_record_id(ASSET_FOLDERS_TABLE_NAME)),
                    )])
                    .into(),
                ),
            ),
            None => ("SELECT * FROM assets ORDER BY created_at DESC;", None),
        };
        let response = datastore.execute(sql, session, values).await?;
        let mut assets = Vec::new();
        for object in into_iter_objects(response)? {
            assets.push(object?.try_into()?);
        }
        Ok(assets)
    }

    async fn delete_asset(&self, id: &str) -> Result<()> {
        let (datastore, session) = &self.database_provider.db;
        let values = BTreeMap::from([(
            "id".to_string(),
            Value::RecordId(id.to_record_id(ASSETS_TABLE_NAME)),
        )]);
        datastore
            .execute(
                "DELETE assets WHERE id = $id;",
                session,
                Some(values.into()),
            )
            .await?;
        Ok(())
    }

    async fn create_folder(&self, folder: StorableAssetFolder) -> Result<AssetFolderModel> {
        let parent_path = match folder.parent_id.as_deref() {
            Some(parent_id) => self.find_folder_by_id(parent_id).await?.path,
            None => String::new(),
        };
        let path = if parent_path.is_empty() {
            folder.name.clone()
        } else {
            format!("{parent_path}/{}", folder.name)
        };
        let parent_id = folder
            .parent_id
            .map(|id| Value::RecordId(id.to_record_id(ASSET_FOLDERS_TABLE_NAME)))
            .unwrap_or(Value::None);
        let values = BTreeMap::from([
            ("name".to_string(), Value::String(folder.name)),
            ("parent_id".to_string(), parent_id),
            ("path".to_string(), Value::String(path)),
            ("created_by".to_string(), Value::String(folder.created_by)),
        ]);
        let (datastore, session) = &self.database_provider.db;
        let response = datastore
            .execute(
                "CREATE asset_folders SET name = $name, parent_id = $parent_id, path = $path, created_at = time::now(), created_by = $created_by RETURN AFTER;",
                session,
                Some(values.into()),
            )
            .await?;
        let object = first_object(response, "Folder create returned no record")?;
        object.try_into()
    }

    async fn find_folder_by_id(&self, id: &str) -> Result<AssetFolderModel> {
        let (datastore, session) = &self.database_provider.db;
        let values = BTreeMap::from([(
            "id".to_string(),
            Value::RecordId(id.to_record_id(ASSET_FOLDERS_TABLE_NAME)),
        )]);
        let response = datastore
            .execute(
                "SELECT * FROM asset_folders WHERE id = $id LIMIT 1;",
                session,
                Some(values.into()),
            )
            .await?;
        let object = first_object(response, "Folder not found")?;
        object.try_into()
    }

    async fn list_folders(&self, parent_id: Option<&str>) -> Result<Vec<AssetFolderModel>> {
        let (datastore, session) = &self.database_provider.db;
        let (sql, values) = match parent_id {
            Some(id) => (
                "SELECT * FROM asset_folders WHERE parent_id = $parent_id ORDER BY name;",
                Some(
                    BTreeMap::from([(
                        "parent_id".to_string(),
                        Value::RecordId(id.to_record_id(ASSET_FOLDERS_TABLE_NAME)),
                    )])
                    .into(),
                ),
            ),
            None => (
                "SELECT * FROM asset_folders WHERE parent_id = NONE ORDER BY name;",
                None,
            ),
        };
        let response = datastore.execute(sql, session, values).await?;
        let mut folders = Vec::new();
        for object in into_iter_objects(response)? {
            folders.push(object?.try_into()?);
        }
        Ok(folders)
    }

    async fn folder_is_empty(&self, id: &str) -> Result<bool> {
        let assets = self
            .count_by_reference(ASSETS_TABLE_NAME, "folder_id", id)
            .await?;
        let folders = self
            .count_by_reference(ASSET_FOLDERS_TABLE_NAME, "parent_id", id)
            .await?;
        Ok(assets == 0 && folders == 0)
    }

    async fn delete_folder(&self, id: &str) -> Result<()> {
        let (datastore, session) = &self.database_provider.db;
        let values = BTreeMap::from([(
            "id".to_string(),
            Value::RecordId(id.to_record_id(ASSET_FOLDERS_TABLE_NAME)),
        )]);
        datastore
            .execute(
                "DELETE asset_folders WHERE id = $id;",
                session,
                Some(values.into()),
            )
            .await?;
        Ok(())
    }
}

fn first_object(response: Vec<QueryResult>, missing_message: &'static str) -> Result<Object> {
    into_iter_objects(response)?
        .next()
        .ok_or_else(|| Error::NotFound(missing_message.to_string()))?
}
