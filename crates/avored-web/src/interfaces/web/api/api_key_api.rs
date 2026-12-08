#[cfg(target_arch = "wasm32")]
use gloo_net::http::Request;
#[cfg(target_arch = "wasm32")]
use serde::Deserialize;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::pages::admin::api_key::api_key_types::{
    ApiKeyDetails, ApiKeyPayload, PaginatedApiKeysResponse,
};

#[cfg(target_arch = "wasm32")]
#[derive(Deserialize)]
struct ApiErrorResponse {
    message: Option<String>,
    errors: Option<Vec<ApiErrorItem>>,
}

#[cfg(target_arch = "wasm32")]
#[derive(Deserialize)]
struct ApiErrorItem {
    message: String,
}

#[cfg(target_arch = "wasm32")]
async fn error_message(response: gloo_net::http::Response, action: &str) -> String {
    let status = response.status();
    let body = response.json::<ApiErrorResponse>().await.ok();
    if let Some(body) = body {
        if let Some(message) = body.message {
            return message;
        }

        let messages = body
            .errors
            .unwrap_or_default()
            .into_iter()
            .map(|error| error.message)
            .filter(|message| !message.trim().is_empty())
            .collect::<Vec<_>>();
        if !messages.is_empty() {
            return messages.join(" ");
        }
    }

    format!("{action} failed (HTTP {status}).")
}

#[cfg(target_arch = "wasm32")]
pub struct ApiKeyApiClient;

#[cfg(target_arch = "wasm32")]
impl ApiKeyApiClient {
    pub async fn fetch_keys(
        page: u64,
        per_page: u64,
        token: &str,
    ) -> Result<PaginatedApiKeysResponse, String> {
        let url = format!("/api/v1/admin/api-keys?page={page}&per_page={per_page}");
        let response = Request::get(&url)
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|error| format!("Failed to load API keys: {error}"))?;

        if !response.ok() {
            return Err(error_message(response, "Loading API keys").await);
        }

        response
            .json()
            .await
            .map_err(|error| format!("Failed to parse API keys response: {error}"))
    }

    pub async fn create_key(payload: &ApiKeyPayload, token: &str) -> Result<ApiKeyDetails, String> {
        let response = Request::post("/api/v1/admin/api-keys")
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .json(payload)
            .map_err(|error| format!("Failed to serialize API key: {error}"))?
            .send()
            .await
            .map_err(|error| format!("Failed to create API key: {error}"))?;

        if !response.ok() {
            return Err(error_message(response, "Creating API key").await);
        }

        response
            .json()
            .await
            .map_err(|error| format!("Failed to parse created API key response: {error}"))
    }

    pub async fn fetch_key(id: &str, token: &str) -> Result<ApiKeyDetails, String> {
        let response = Request::get(&format!("/api/v1/admin/api-keys/{id}"))
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|error| format!("Failed to load API key: {error}"))?;

        if !response.ok() {
            return Err(error_message(response, "Loading API key").await);
        }

        response
            .json()
            .await
            .map_err(|error| format!("Failed to parse API key response: {error}"))
    }

    pub async fn update_key(id: &str, payload: &ApiKeyPayload, token: &str) -> Result<(), String> {
        let response = Request::put(&format!("/api/v1/admin/api-keys/{id}"))
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .json(payload)
            .map_err(|error| format!("Failed to serialize API key: {error}"))?
            .send()
            .await
            .map_err(|error| format!("Failed to update API key: {error}"))?;

        if !response.ok() {
            return Err(error_message(response, "Updating API key").await);
        }

        Ok(())
    }

    pub async fn delete_key(id: &str, token: &str) -> Result<(), String> {
        let response = Request::delete(&format!("/api/v1/admin/api-keys/{id}"))
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|error| format!("Failed to delete API key: {error}"))?;

        if !response.ok() {
            return Err(error_message(response, "Deleting API key").await);
        }

        Ok(())
    }
}
