use axum::{
    extract::{Path, State},
    Json,
};

use crate::{avored_state::AppState, core::domain::entities::AssetFolderModel, error::Result};

pub async fn fetch_asset_folder_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<AssetFolderModel>> {
    Ok(Json(state.asset_use_case.get_folder(&id).await?))
}
