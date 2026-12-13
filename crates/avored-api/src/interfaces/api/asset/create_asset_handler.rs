use axum::{
    extract::{DefaultBodyLimit, Multipart, State},
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Extension, Json,
};
use serde::Serialize;

use crate::{
    avored_state::AppState,
    core::domain::entities::{
        asset::{mime_type_is_allowed, AssetModel, StorableAsset},
        user::TokenClaims,
        ApiErrorResponse, ErrorMessageResponse,
    },
    error::{Error, Result},
};

pub const MAX_ASSET_REQUEST_BYTES: usize = 50 * 1024 * 1024 + 128 * 1024;

#[derive(Debug, Serialize)]
pub struct UploadAssetResponse {
    pub asset: AssetModel,
}

pub async fn create_asset_handler(
    State(state): State<AppState>,
    Extension(claims): Extension<TokenClaims>,
    mut multipart: Multipart,
) -> Result<Response> {
    let settings = state
        .setting_use_case
        .get_all_settings_grouped()
        .await?
        .assets;
    let max_size_mib = settings
        .max_upload_size_mib
        .parse::<u64>()
        .map_err(|_| Error::Generic("Stored asset upload limit is invalid".to_string()))?;
    let max_size_bytes = max_size_mib
        .checked_mul(1024 * 1024)
        .ok_or_else(|| Error::Generic("Stored asset upload limit is too large".to_string()))?;

    let mut filename = None;
    let mut mime_type = None;
    let mut bytes = None;
    let mut folder_id = None;
    let mut saw_folder_field = false;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| validation_error("file", "The multipart upload is malformed."))?
    {
        match field.name() {
            Some("file") if bytes.is_none() => {
                let raw_filename = field.file_name().ok_or_else(|| {
                    validation_error("file", "A filename is required for the uploaded file.")
                })?;
                let safe_filename = raw_filename
                    .rsplit(['/', '\\'])
                    .next()
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                if safe_filename.is_empty()
                    || safe_filename == "."
                    || safe_filename == ".."
                    || safe_filename.len() > 255
                    || safe_filename.chars().any(char::is_control)
                {
                    return Err(validation_error("file", "The filename is invalid."));
                }

                let content_type = field
                    .content_type()
                    .map(str::to_string)
                    .ok_or_else(|| validation_error("file", "A valid MIME type is required."))?;
                let file_bytes = field.bytes().await.map_err(|_| {
                    validation_error("file", "The uploaded file could not be read.")
                })?;
                if file_bytes.is_empty() {
                    return Err(validation_error("file", "The uploaded file is empty."));
                }
                if file_bytes.len() as u64 > max_size_bytes {
                    return Err(payload_too_large());
                }
                filename = Some(safe_filename);
                mime_type = Some(content_type);
                bytes = Some(file_bytes);
            }
            Some("folder_id") if !saw_folder_field => {
                saw_folder_field = true;
                let value = field
                    .text()
                    .await
                    .map_err(|_| validation_error("folder_id", "The folder ID is invalid."))?;
                folder_id = if value.trim().is_empty() {
                    None
                } else {
                    Some(value.trim().to_string())
                };
            }
            _ => {
                return Err(validation_error(
                    "file",
                    "Provide exactly one file and an optional folder_id.",
                ));
            }
        }
    }

    let filename = filename.ok_or_else(|| validation_error("file", "A file is required."))?;
    let mime_type = mime_type.ok_or_else(|| validation_error("file", "A file is required."))?;
    let bytes = bytes.ok_or_else(|| validation_error("file", "A file is required."))?;
    if !mime_type_is_allowed(&mime_type, &settings.allowed_mime_types) {
        return Err(validation_error(
            "file",
            "This file type is not allowed by the asset settings.",
        ));
    }

    if let Some(folder_id) = folder_id.as_deref() {
        state.asset_use_case.get_folder(folder_id).await?;
    }

    let storage_key = state.asset_storage.store(&bytes).await?;
    let asset = StorableAsset {
        original_filename: filename,
        storage_key: storage_key.clone(),
        mime_type: mime_type
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase(),
        size_bytes: bytes.len() as u64,
        folder_id,
        created_by: claims.email,
    };

    let saved_asset = match state.asset_use_case.create_asset(asset).await {
        Ok(asset) => asset,
        Err(error) => {
            if let Err(cleanup_error) = state.asset_storage.delete(&storage_key).await {
                tracing::error!(
                    error = %cleanup_error,
                    "Could not remove asset file after metadata persistence failed"
                );
                return Err(Error::Generic(format!(
                    "Asset metadata persistence failed ({error}) and stored-file cleanup failed ({cleanup_error})"
                )));
            }
            return Err(error);
        }
    };

    let location = format!("/api/v1/admin/assets/{}", saved_asset.id);
    let mut response = (
        StatusCode::CREATED,
        Json(UploadAssetResponse { asset: saved_asset }),
    )
        .into_response();
    response.headers_mut().insert(
        header::LOCATION,
        HeaderValue::from_str(&location)
            .map_err(|_| Error::Generic("Asset location header is invalid".to_string()))?,
    );
    Ok(response)
}

fn validation_error(key: &str, message: &str) -> Error {
    Error::BadRequest(ApiErrorResponse {
        status: false,
        errors: vec![ErrorMessageResponse {
            key: key.to_string(),
            message: message.to_string(),
        }],
        request_id: None,
    })
}

fn payload_too_large() -> Error {
    Error::PayloadTooLarge("The uploaded file exceeds the configured size limit.".to_string())
}

pub fn asset_upload_body_limit() -> DefaultBodyLimit {
    DefaultBodyLimit::max(MAX_ASSET_REQUEST_BYTES)
}
