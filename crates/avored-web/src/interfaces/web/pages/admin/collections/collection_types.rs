#[cfg(target_arch = "wasm32")]
use serde::Deserialize;

pub type CollectionRecord = serde_json::Value;

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub struct CollectionPaginationResponse {
    pub entity: crate::interfaces::web::pages::admin::entity::entity_types::EntityOption,
    pub data: Vec<CollectionRecord>,
    pub pagination: CollectionPagination,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub struct CollectionPagination {
    pub total: u64,
    pub last_page: u64,
}
