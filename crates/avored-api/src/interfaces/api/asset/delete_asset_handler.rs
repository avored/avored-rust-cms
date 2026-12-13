use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;

use crate::{avored_state::AppState, error::Result};

#[derive(Debug, Serialize)]
pub struct DeleteAssetResponse {
    pub success: bool,
}

pub async fn delete_asset_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<DeleteAssetResponse>> {
    let asset = state.asset_use_case.delete_asset(&id).await?;
    state.asset_storage.delete(&asset.storage_key).await?;
    Ok(Json(DeleteAssetResponse { success: true }))
}
