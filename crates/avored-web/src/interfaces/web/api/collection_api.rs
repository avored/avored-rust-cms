#[cfg(target_arch = "wasm32")]
use gloo_net::http::Request;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::pages::admin::collections::collection_types::CollectionPaginationResponse;
#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::pages::admin::entity::entity_types::{
    parse_api_error, ApiErrorResponse,
};

#[cfg(target_arch = "wasm32")]
pub struct CollectionApiClient;

#[cfg(target_arch = "wasm32")]
impl CollectionApiClient {
    pub async fn fetch_collections(
        entity_id: &str,
        page: u64,
        per_page: u64,
        token: &str,
    ) -> Result<CollectionPaginationResponse, String> {
        let url = format!(
            "/api/v1/admin/collection?entity_id={}&page={}&per_page={}",
            entity_id, page, per_page
        );
        let response = Request::get(&url)
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| format!("Failed to load collections: {e}"))?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            let (message, _) = parse_api_error(body, status, "Loading collections");
            return Err(message);
        }

        response
            .json::<CollectionPaginationResponse>()
            .await
            .map_err(|e| format!("Failed to parse collections response: {e}"))
    }

    pub async fn delete_collection(
        entity_id: &str,
        record_id: &str,
        token: &str,
    ) -> Result<(), String> {
        let url = format!("/api/v1/admin/collection/{record_id}?entity_id={entity_id}");
        let response = Request::delete(&url)
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| format!("Failed to delete collection record: {e}"))?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            let (message, _) = parse_api_error(body, status, "Deleting collection record");
            return Err(message);
        }

        Ok(())
    }
}
