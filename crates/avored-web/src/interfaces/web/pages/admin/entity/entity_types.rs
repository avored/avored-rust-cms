use serde::{Deserialize, Serialize};
#[cfg(target_arch = "wasm32")]
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Shared draft type used by both EntityCreatePage and EntityEditPage
// ---------------------------------------------------------------------------

/// Represents an attribute field being drafted in the UI.
///
/// `is_new` distinguishes server-loaded attributes (editable name/data_type/
/// field_type but locked identifier) from newly added ones (all fields open).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct AttributeDraft {
    pub id: String,
    pub name: String,
    pub identifier: String,
    pub data_type: String,
    pub field_type: String,
    /// `true` for attributes added in this session; `false` for server-loaded ones.
    pub is_new: bool,
}

impl Default for AttributeDraft {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            identifier: String::new(),
            data_type: "string".to_string(),
            field_type: "text".to_string(),
            is_new: true,
        }
    }
}

// ---------------------------------------------------------------------------
// API response types (WASM-only — only used for fetch/deserialize in browser)
// ---------------------------------------------------------------------------

/// One field-level validation error from the API.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub(super) struct ApiErrorItem {
    pub key: Option<String>,
    pub message: Option<String>,
}

/// Top-level error envelope returned by the API on 4xx/5xx responses.
///
/// `entity_index_page.rs` only uses the `message` field (no field errors).
/// Create/edit pages use both.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub(super) struct ApiErrorResponse {
    pub message: Option<String>,
    pub errors: Option<Vec<ApiErrorItem>>,
}

/// Parses a failed API response body into a `(general_message, field_errors)` pair.
///
/// If `body` is `None` or provides no message, falls back to
/// `"{action} failed (HTTP {status})"`.
#[cfg(target_arch = "wasm32")]
pub(super) fn parse_api_error(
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

#[derive(Clone, Debug, Deserialize)]
pub(super) struct EntityAttributeResponse {
    pub id: String,
    pub name: String,
    pub identifier: String,
    pub data_type: String,
    pub field_type: String,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct EntityDetailResponse {
    pub id: String,
    pub name: String,
    pub identifier: String,
    #[serde(default)]
    pub attributes: Vec<EntityAttributeResponse>,
}
