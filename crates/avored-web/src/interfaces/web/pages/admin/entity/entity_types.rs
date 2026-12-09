use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[cfg(target_arch = "wasm32")]
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Enums for DataType and FieldType
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DataType {
    #[default]
    String,
    Integer,
    Boolean,
    Date,
    Json,
}

impl DataType {
    pub const ALL: [DataType; 5] = [
        DataType::String,
        DataType::Integer,
        DataType::Boolean,
        DataType::Date,
        DataType::Json,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            DataType::String => "string",
            DataType::Integer => "integer",
            DataType::Boolean => "boolean",
            DataType::Date => "date",
            DataType::Json => "json",
        }
    }
}

impl fmt::Display for DataType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for DataType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "string" => Ok(DataType::String),
            "integer" => Ok(DataType::Integer),
            "boolean" => Ok(DataType::Boolean),
            "date" => Ok(DataType::Date),
            "json" => Ok(DataType::Json),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FieldType {
    #[default]
    Text,
    Textarea,
    Number,
    Checkbox,
    Select,
    Date,
}

impl FieldType {
    pub const ALL: [FieldType; 6] = [
        FieldType::Text,
        FieldType::Textarea,
        FieldType::Number,
        FieldType::Checkbox,
        FieldType::Select,
        FieldType::Date,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            FieldType::Text => "text",
            FieldType::Textarea => "textarea",
            FieldType::Number => "number",
            FieldType::Checkbox => "checkbox",
            FieldType::Select => "select",
            FieldType::Date => "date",
        }
    }
}

impl fmt::Display for FieldType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for FieldType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "text" => Ok(FieldType::Text),
            "textarea" => Ok(FieldType::Textarea),
            "number" => Ok(FieldType::Number),
            "checkbox" => Ok(FieldType::Checkbox),
            "select" => Ok(FieldType::Select),
            "date" => Ok(FieldType::Date),
            _ => Err(()),
        }
    }
}

// ---------------------------------------------------------------------------
// Shared draft type used by both EntityCreatePage and EntityEditPage
// ---------------------------------------------------------------------------

/// Represents an attribute field being drafted in the UI.
///
/// `is_new` distinguishes server-loaded attributes (editable name/data_type/
/// field_type but locked identifier) from newly added ones (all fields open).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AttributeDraft {
    pub id: String,
    pub name: String,
    pub identifier: String,
    pub data_type: DataType,
    pub field_type: FieldType,
    pub is_required: bool,
    pub config: serde_json::Value,
    /// `true` for attributes added in this session; `false` for server-loaded ones.
    pub is_new: bool,
}

impl Default for AttributeDraft {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            identifier: String::new(),
            data_type: DataType::String,
            field_type: FieldType::Text,
            is_required: false,
            config: serde_json::Value::Object(serde_json::Map::new()),
            is_new: true,
        }
    }
}

// ---------------------------------------------------------------------------
// API payload & response types
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateEntityPayload {
    pub name: String,
    pub identifier: String,
    pub attributes: Vec<AttributeDraft>,
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UpdateEntityAttributeItem {
    pub id: Option<String>,
    pub name: String,
    pub identifier: String,
    pub data_type: DataType,
    pub field_type: FieldType,
    pub is_required: bool,
    pub config: serde_json::Value,
    pub is_new: bool,
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UpdateEntityPayload {
    pub name: String,
    pub attributes: Vec<UpdateEntityAttributeItem>,
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveIdentifierPayload {
    pub identifier: String,
}

/// One field-level validation error from the API.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub struct ApiErrorItem {
    pub key: Option<String>,
    pub message: Option<String>,
}

/// Top-level error envelope returned by the API on 4xx/5xx responses.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub struct ApiErrorResponse {
    pub message: Option<String>,
    pub errors: Option<Vec<ApiErrorItem>>,
}

/// Parses a failed API response body into a `(general_message, field_errors)` pair.
#[cfg(target_arch = "wasm32")]
pub fn parse_api_error(
    body: Option<ApiErrorResponse>,
    status: u16,
    action: &str,
) -> (String, HashMap<String, String>) {
    let mut field_errors: HashMap<String, String> = HashMap::new();
    let mut general_message = format!("{action} failed (HTTP {status})");

    if let Some(err) = body {
        if let Some(msg) = err.message {
            general_message = msg;
        }
        if let Some(errs) = err.errors {
            for item in errs {
                if let (Some(k), Some(m)) = (item.key, item.message) {
                    field_errors.insert(k, m);
                }
            }
        }
    }

    (general_message, field_errors)
}

// ---------------------------------------------------------------------------
// Entity detail response (used by EntityEditPage fetch)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EntityAttributeResponse {
    pub id: String,
    pub name: String,
    pub identifier: String,
    pub data_type: DataType,
    pub field_type: FieldType,
    #[serde(default)]
    pub is_required: bool,
    #[serde(default = "default_field_config")]
    pub config: serde_json::Value,
}

fn default_field_config() -> serde_json::Value {
    serde_json::Value::Object(serde_json::Map::new())
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, Deserialize)]
pub struct EntityDetailResponse {
    #[allow(dead_code)]
    pub id: String,
    pub name: String,
    pub identifier: String,
    #[serde(default)]
    pub attributes: Vec<EntityAttributeResponse>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EntityOption {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub identifier: String,
    #[serde(default)]
    pub attributes: Vec<EntityAttributeResponse>,
}
