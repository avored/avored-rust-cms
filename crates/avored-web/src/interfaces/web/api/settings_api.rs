#[cfg(target_arch = "wasm32")]
use gloo_net::http::Request;

use crate::interfaces::web::pages::admin::setting::setting_page::Settings;

#[cfg(target_arch = "wasm32")]
pub struct SettingsApiClient;

#[cfg(target_arch = "wasm32")]
impl SettingsApiClient {
    pub async fn fetch(token: &str) -> Result<Settings, String> {
        let response = Request::get("/api/v1/admin/settings")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| format!("Failed to fetch settings: {e}"))?;
        if !response.ok() {
            return Err(format!(
                "Failed to fetch settings (HTTP {}).",
                response.status()
            ));
        }
        response
            .json()
            .await
            .map_err(|e| format!("Failed to parse settings response: {e}"))
    }

    pub async fn update(settings: &Settings, token: &str) -> Result<Settings, String> {
        let response = Request::put("/api/v1/admin/settings")
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .json(settings)
            .map_err(|e| format!("Failed to serialize settings: {e}"))?
            .send()
            .await
            .map_err(|e| format!("Failed to save settings: {e}"))?;
        if !response.ok() {
            return Err(format!(
                "Failed to save settings (HTTP {}).",
                response.status()
            ));
        }
        response
            .json()
            .await
            .map_err(|e| format!("Failed to parse saved settings response: {e}"))
    }
}
