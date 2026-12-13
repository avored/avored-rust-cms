use axum::{
    extract::{Query, State},
    Json,
};
use serde::Deserialize;

use crate::{avored_state::AppState, core::domain::entities::AssetModel, error::Result};

#[derive(Debug, Deserialize)]
pub struct ListAssetsQuery {
    pub folder_id: Option<String>,
}

pub async fn list_assets_handler(
    State(state): State<AppState>,
    Query(query): Query<ListAssetsQuery>,
) -> Result<Json<Vec<AssetModel>>> {
    let assets = state
        .asset_use_case
        .list_assets(query.folder_id.as_deref())
        .await?;
    Ok(Json(assets))
}
