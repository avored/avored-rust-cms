use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize)]
pub struct SetupPayload {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
struct SetupResponse {
    success: bool,
}

#[derive(Default)]
pub struct SetupApiError {
    pub message: Option<String>,
    pub field_errors: HashMap<String, String>,
}

pub struct SetupApiClient;

impl SetupApiClient {
    pub async fn submit(payload: &SetupPayload) -> Result<(), SetupApiError> {
        let response = Request::post("/api/misc/setup")
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .json(payload)
            .map_err(|error| SetupApiError {
                message: Some(format!("Failed to serialize setup request: {error}")),
                field_errors: HashMap::new(),
            })?
            .send()
            .await
            .map_err(|error| SetupApiError {
                message: Some(format!("Failed to submit setup form: {error}")),
                field_errors: HashMap::new(),
            })?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<serde_json::Value>().await.ok();
            let mut field_errors = HashMap::new();
            let message = body.as_ref().and_then(|body| {
                body.get("message")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned)
            });

            if let Some(errors) = body
                .as_ref()
                .and_then(|body| body.get("errors"))
                .and_then(serde_json::Value::as_array)
            {
                for error in errors {
                    if let (Some(key), Some(message)) = (
                        error.get("key").and_then(serde_json::Value::as_str),
                        error.get("message").and_then(serde_json::Value::as_str),
                    ) {
                        field_errors.insert(key.to_owned(), message.to_owned());
                    }
                }
            }

            return Err(SetupApiError {
                message: message.or_else(|| {
                    field_errors
                        .is_empty()
                        .then(|| format!("Failed to initialize CMS (HTTP {status})."))
                }),
                field_errors,
            });
        }

        let setup_response =
            response
                .json::<SetupResponse>()
                .await
                .map_err(|error| SetupApiError {
                    message: Some(format!("Failed to parse setup response: {error}")),
                    field_errors: HashMap::new(),
                })?;

        if !setup_response.success {
            return Err(SetupApiError {
                message: Some("CMS setup did not complete.".into()),
                field_errors: HashMap::new(),
            });
        }

        Ok(())
    }
}
