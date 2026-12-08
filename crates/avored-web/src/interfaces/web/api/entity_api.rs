#[cfg(target_arch = "wasm32")]
use gloo_net::http::Request;
#[cfg(target_arch = "wasm32")]
use std::collections::HashMap;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::pages::admin::entity::entity_index_dto::PaginatedEntitiesResponse;
#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::pages::admin::entity::entity_types::{
    parse_api_error, ApiErrorResponse, CreateEntityPayload, EntityDetailResponse, EntityOption,
    SaveIdentifierPayload, UpdateEntityPayload,
};

#[cfg(target_arch = "wasm32")]
pub struct EntityApiClient;

#[cfg(target_arch = "wasm32")]
impl EntityApiClient {
    pub async fn fetch_entities(
        page: u64,
        per_page: u64,
        token: &str,
    ) -> Result<PaginatedEntitiesResponse, String> {
        let url = format!("/api/v1/admin/entities?page={page}&per_page={per_page}");
        let response = Request::get(&url)
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| format!("Failed to load entities: {e}"))?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            let (msg, _) = parse_api_error(body, status, "Loading entities");
            return Err(msg);
        }

        response
            .json::<PaginatedEntitiesResponse>()
            .await
            .map_err(|e| format!("Failed to parse entities response: {e}"))
    }

    pub async fn delete_entity(id: &str, token: &str) -> Result<(), String> {
        let url = format!("/api/v1/admin/entities/{id}");
        let response = Request::delete(&url)
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| format!("Failed to delete entity: {e}"))?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            let (msg, _) = parse_api_error(body, status, "Deleting entity");
            return Err(msg);
        }

        Ok(())
    }

    pub async fn fetch_entity(
        entity_id: &str,
        token: &str,
    ) -> Result<EntityDetailResponse, (String, HashMap<String, String>)> {
        let response = Request::get(&format!("/api/v1/admin/entities/{entity_id}"))
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| (format!("Network error loading entity: {e}"), HashMap::new()))?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            return Err(parse_api_error(body, status, "Loading entity"));
        }

        response.json::<EntityDetailResponse>().await.map_err(|e| {
            (
                format!("Failed to parse entity response: {e}"),
                HashMap::new(),
            )
        })
    }

    pub async fn create_entity(
        payload: &CreateEntityPayload,
        token: &str,
    ) -> Result<(), (String, HashMap<String, String>)> {
        let response = Request::post("/api/v1/admin/entities")
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .json(payload)
            .map_err(|e| {
                (
                    format!("Failed to serialize entity request: {e}"),
                    HashMap::new(),
                )
            })?
            .send()
            .await
            .map_err(|e| {
                (
                    format!("Network error creating entity: {e}"),
                    HashMap::new(),
                )
            })?;

        if response.ok() {
            Ok(())
        } else {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            Err(parse_api_error(body, status, "Creating entity"))
        }
    }

    pub async fn save_identifier(
        entity_id: &str,
        identifier: &str,
        token: &str,
    ) -> Result<(), (String, HashMap<String, String>)> {
        let payload = SaveIdentifierPayload {
            identifier: identifier.to_string(),
        };

        let response = Request::put(&format!("/api/v1/admin/entities/{entity_id}/identifier"))
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .json(&payload)
            .map_err(|e| {
                (
                    format!("Failed to serialize identifier payload: {e}"),
                    HashMap::new(),
                )
            })?
            .send()
            .await
            .map_err(|e| {
                (
                    format!("Network error saving identifier: {e}"),
                    HashMap::new(),
                )
            })?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            return Err(parse_api_error(body, status, "Saving identifier"));
        }

        Ok(())
    }

    pub async fn update_entity(
        entity_id: &str,
        payload: &UpdateEntityPayload,
        token: &str,
    ) -> Result<(), (String, HashMap<String, String>)> {
        let response = Request::put(&format!("/api/v1/admin/entities/{entity_id}"))
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .json(payload)
            .map_err(|e| {
                (
                    format!("Failed to serialize update payload: {e}"),
                    HashMap::new(),
                )
            })?
            .send()
            .await
            .map_err(|e| (format!("Network error saving entity: {e}"), HashMap::new()))?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            return Err(parse_api_error(body, status, "Updating entity"));
        }

        Ok(())
    }

    pub async fn fetch_entity_options(token: &str) -> Result<Vec<EntityOption>, String> {
        let url = format!("/api/v1/admin/entities/options");
        let response = Request::get(&url)
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| format!("Failed to load entity options: {e}"))?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            let (msg, _) = parse_api_error(body, status, "Loading entity options");
            return Err(msg);
        }

        response
            .json::<Vec<EntityOption>>()
            .await
            .map_err(|e| format!("Failed to parse entity options response: {e}"))
    }
}
