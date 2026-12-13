use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, HeaderValue},
    response::Response,
};

use crate::{
    avored_state::AppState,
    error::{Error, Result},
};

pub async fn download_asset_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Response> {
    let asset = state.asset_use_case.get_asset(&id).await?;
    let bytes = state.asset_storage.read(&asset.storage_key).await?;
    let content_type = HeaderValue::from_str(&asset.mime_type)
        .map_err(|_| Error::Generic("Stored asset MIME type is invalid".to_string()))?;

    let mut response = Response::new(Body::from(bytes));
    response
        .headers_mut()
        .insert(header::CONTENT_TYPE, content_type);
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment"),
    );
    response.headers_mut().insert(
        header::HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    Ok(response)
}
