use axum::{
    extract::{Query, State},
    Json,
};
use serde::Deserialize;

use crate::{avored_state::AppState, core::domain::entities::AssetFolderModel, error::Result};

#[derive(Debug, Deserialize)]
pub struct ListAssetFoldersQuery {
    pub parent_id: Option<String>,
}

pub async fn list_asset_folders_handler(
    State(state): State<AppState>,
    Query(query): Query<ListAssetFoldersQuery>,
) -> Result<Json<Vec<AssetFolderModel>>> {
    let folders = state
        .asset_use_case
        .list_folders(query.parent_id.as_deref())
        .await?;
    Ok(Json(folders))
}
