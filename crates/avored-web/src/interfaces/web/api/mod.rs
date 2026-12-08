#[cfg(target_arch = "wasm32")]
pub mod admin_profile_api;
#[cfg(target_arch = "wasm32")]
pub mod api_key_api;
#[cfg(target_arch = "wasm32")]
pub mod email_template_api;
#[cfg(target_arch = "wasm32")]
pub mod entity_api;
#[cfg(target_arch = "wasm32")]
pub mod settings_api;
#[cfg(target_arch = "wasm32")]
pub mod setup_api;
#[cfg(target_arch = "wasm32")]
pub mod workflow_api;

#[cfg(target_arch = "wasm32")]
pub mod collection_api;

#[cfg(target_arch = "wasm32")]
pub use admin_profile_api::{
    AdminProfile, AdminProfileApiClient, ChangeAdminPassword, UpdateAdminProfile,
};
#[cfg(target_arch = "wasm32")]
pub use api_key_api::ApiKeyApiClient;
#[cfg(target_arch = "wasm32")]
pub use email_template_api::EmailTemplateApiClient;
#[cfg(target_arch = "wasm32")]
pub use entity_api::EntityApiClient;
#[cfg(target_arch = "wasm32")]
pub use settings_api::SettingsApiClient;
#[cfg(target_arch = "wasm32")]
pub use setup_api::{SetupApiClient, SetupApiError, SetupPayload};
#[cfg(target_arch = "wasm32")]
pub use workflow_api::WorkflowApiClient;

#[cfg(target_arch = "wasm32")]
pub use collection_api::CollectionApiClient;
