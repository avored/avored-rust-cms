#[cfg(target_arch = "wasm32")]
use serde::{Deserialize, Serialize};
#[cfg(target_arch = "wasm32")]
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// API payload & response types
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateEmailTemplatePayload {
    pub name: String,
    pub subject: String,
    pub body_html: Option<String>,
    pub body_plain: Option<String>,
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UpdateEmailTemplatePayload {
    pub name: String,
    pub subject: String,
    pub body_html: Option<String>,
    pub body_plain: Option<String>,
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
// Email template detail response (used by EmailTemplateEditPage fetch)
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, Deserialize)]
pub struct EmailTemplateDetailResponse {
    #[allow(dead_code)]
    pub id: String,
    pub name: String,
    pub subject: String,
    pub body_html: String,
    #[serde(default)]
    pub body_plain: Option<String>,
}
