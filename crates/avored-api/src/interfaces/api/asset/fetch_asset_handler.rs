use axum::{
    extract::{Path, State},
    Json,
};

use crate::{avored_state::AppState, core::domain::entities::AssetModel, error::Result};

pub async fn fetch_asset_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<AssetModel>> {
    Ok(Json(state.asset_use_case.get_asset(&id).await?))
}
