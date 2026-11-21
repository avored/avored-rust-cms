#[cfg(target_arch = "wasm32")]
pub mod entity_api;
#[cfg(target_arch = "wasm32")]
pub mod workflow_api;

#[cfg(target_arch = "wasm32")]
pub use entity_api::EntityApiClient;
#[cfg(target_arch = "wasm32")]
pub use workflow_api::WorkflowApiClient;
