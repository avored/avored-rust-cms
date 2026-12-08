use serde::Deserialize;

/// Summary representation of an entity in index/list views.
///
/// NOTE: This struct is deliberately NOT gated with `#[cfg(target_arch = "wasm32")]`
/// because it is referenced by SSR signal type signatures in `EntityIndexPage`
/// (e.g. `RwSignal<Vec<EntitySummary>>`) across both SSR and client hydration targets.
#[derive(Clone, Debug, Deserialize)]
pub struct EntitySummary {
    pub id: String,
    pub name: String,
    pub identifier: String,
    pub created_at: String,
    pub updated_at: String,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub struct PaginatedEntitiesResponse {
    pub data: Vec<EntitySummary>,
    pub pagination: EntityListPagination,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub struct EntityListPagination {
    pub total: u64,
    pub last_page: u64,
}
