use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub(super) struct EntitySummary {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) identifier: String,
    pub(super) created_at: String,
    pub(super) updated_at: String,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub(super) struct PaginatedEntitiesResponse {
    pub(super) data: Vec<EntitySummary>,
    pub(super) pagination: EntityListPagination,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub(super) struct EntityListPagination {
    pub(super) total: u64,
    pub(super) last_page: u64,
}
