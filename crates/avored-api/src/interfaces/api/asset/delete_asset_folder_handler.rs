use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;

use crate::{avored_state::AppState, error::Result};

#[derive(Debug, Serialize)]
pub struct DeleteAssetFolderResponse {
    pub success: bool,
}

pub async fn delete_asset_folder_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<DeleteAssetFolderResponse>> {
    state.asset_use_case.delete_folder(&id).await?;
    Ok(Json(DeleteAssetFolderResponse { success: true }))
}
