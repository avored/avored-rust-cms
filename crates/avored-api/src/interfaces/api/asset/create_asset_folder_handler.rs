use axum::{extract::State, Extension, Json};
use serde::Deserialize;

use crate::{
    avored_state::AppState,
    core::domain::entities::{asset::StorableAssetFolder, user::TokenClaims, AssetFolderModel},
    error::Result,
};

#[derive(Debug, Deserialize)]
pub struct CreateAssetFolderRequest {
    pub name: String,
    pub parent_id: Option<String>,
}

pub async fn create_asset_folder_handler(
    State(state): State<AppState>,
    Extension(claims): Extension<TokenClaims>,
    Json(payload): Json<CreateAssetFolderRequest>,
) -> Result<(axum::http::StatusCode, Json<AssetFolderModel>)> {
    let folder = state
        .asset_use_case
        .create_folder(StorableAssetFolder {
            name: payload.name,
            parent_id: payload.parent_id,
            created_by: claims.email,
        })
        .await?;
    Ok((axum::http::StatusCode::CREATED, Json(folder)))
}
