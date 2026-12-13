use crate::{core::domain::extensions::object_extension::ObjectExtension, error::Result};
use serde::{Deserialize, Serialize};
use surrealdb::types::{Datetime, Number, Object, RecordIdKey, Value};

pub const DEFAULT_ASSET_MIME_TYPES: &str = "image/*,application/pdf,audio/*,video/*,text/plain";
pub const DEFAULT_ASSET_MAX_UPLOAD_SIZE_MIB: &str = "50";
pub const MAX_ASSET_UPLOAD_SIZE_MIB: u64 = 50;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AssetModel {
    pub id: String,
    pub original_filename: String,
    pub storage_key: String,
    pub mime_type: String,
    pub size_bytes: u64,
    pub folder_id: Option<String>,
    pub created_at: Datetime,
    pub created_by: String,
}

impl TryFrom<Object> for AssetModel {
    type Error = crate::error::Error;

    fn try_from(object: Object) -> Result<Self> {
        let size_bytes = match object.get("size_bytes") {
            Some(Value::Number(Number::Int(value))) => u64::try_from(*value)
                .map_err(|_| crate::error::Error::Generic("Invalid asset size".to_string()))?,
            _ => {
                return Err(crate::error::Error::Generic(
                    "Asset size is missing".to_string(),
                ))
            }
        };

        Ok(Self {
            id: object.get_id("id")?,
            original_filename: object.get_string("original_filename")?,
            storage_key: object.get_string("storage_key")?,
            mime_type: object.get_string("mime_type")?,
            size_bytes,
            folder_id: optional_record_key(&object, "folder_id")?,
            created_at: object.get_datetime("created_at")?,
            created_by: object.get_string("created_by")?,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StorableAsset {
    pub original_filename: String,
    pub storage_key: String,
    pub mime_type: String,
    pub size_bytes: u64,
    pub folder_id: Option<String>,
    pub created_by: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AssetFolderModel {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub path: String,
    pub created_at: Datetime,
    pub created_by: String,
}

impl TryFrom<Object> for AssetFolderModel {
    type Error = crate::error::Error;

    fn try_from(object: Object) -> Result<Self> {
        Ok(Self {
            id: object.get_id("id")?,
            name: object.get_string("name")?,
            parent_id: optional_record_key(&object, "parent_id")?,
            path: object.get_string("path")?,
            created_at: object.get_datetime("created_at")?,
            created_by: object.get_string("created_by")?,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StorableAssetFolder {
    pub name: String,
    pub parent_id: Option<String>,
    pub created_by: String,
}

fn optional_record_key(object: &Object, field: &str) -> Result<Option<String>> {
    match object.get(field) {
        Some(Value::RecordId(record_id)) => match &record_id.key {
            RecordIdKey::String(key) => Ok(Some(key.clone())),
            _ => Err(crate::error::Error::Generic(format!(
                "Invalid {field} record ID"
            ))),
        },
        Some(Value::None) | None => Ok(None),
        _ => Err(crate::error::Error::Generic(format!(
            "Invalid {field} value"
        ))),
    }
}

pub fn is_valid_mime_allowlist(value: &str) -> bool {
    let entries: Vec<&str> = value.split(',').map(str::trim).collect();
    !entries.is_empty()
        && entries.iter().all(|entry| {
            let mut parts = entry.split('/');
            let Some(media_type) = parts.next() else {
                return false;
            };
            let Some(subtype) = parts.next() else {
                return false;
            };
            parts.next().is_none()
                && !media_type.is_empty()
                && !subtype.is_empty()
                && media_type != "*"
                && (subtype != "*" || token_is_valid(media_type))
                && token_is_valid(media_type)
                && (subtype == "*" || token_is_valid(subtype))
        })
}

pub fn mime_type_is_allowed(mime_type: &str, allowlist: &str) -> bool {
    let Some(mime_type) = mime_type.split(';').next().map(str::trim) else {
        return false;
    };
    let mut actual = mime_type.split('/');
    let (Some(actual_type), Some(actual_subtype)) = (actual.next(), actual.next()) else {
        return false;
    };
    if actual.next().is_some() || !token_is_valid(actual_type) || !token_is_valid(actual_subtype) {
        return false;
    }

    allowlist.split(',').map(str::trim).any(|allowed| {
        let mut parts = allowed.split('/');
        matches!(
            (parts.next(), parts.next(), parts.next()),
            (Some(allowed_type), Some(allowed_subtype), None)
                if allowed_type.eq_ignore_ascii_case(actual_type)
                    && (allowed_subtype == "*" || allowed_subtype.eq_ignore_ascii_case(actual_subtype))
        )
    })
}

fn token_is_valid(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(
                    character,
                    '!' | '#' | '$' | '&' | '^' | '_' | '.' | '+' | '-'
                )
        })
}
