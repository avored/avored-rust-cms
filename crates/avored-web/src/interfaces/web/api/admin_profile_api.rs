use gloo_net::http::{Request, Response};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AdminProfile {
    pub id: String,
    pub name: String,
    pub email: String,
}

#[derive(Serialize)]
pub struct UpdateAdminProfile {
    pub name: String,
    pub email: String,
}

#[derive(Serialize)]
pub struct ChangeAdminPassword {
    pub current_password: String,
    pub new_password: String,
    pub confirm_password: String,
}

#[derive(Deserialize)]
pub struct ChangeAdminPasswordResponse {
    pub message: String,
}

pub struct AdminProfileApiClient;

impl AdminProfileApiClient {
    pub async fn fetch(token: &str) -> Result<AdminProfile, String> {
        let response = Request::get("/api/v1/admin/me")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|error| format!("Failed to fetch admin profile details: {error}"))?;

        if !response.ok() {
            return Err(response_error(response, "Failed to fetch admin profile details").await);
        }

        response
            .json()
            .await
            .map_err(|error| format!("Failed to parse admin profile response: {error}"))
    }

    pub async fn update(profile: &UpdateAdminProfile, token: &str) -> Result<(), String> {
        let response = Request::put("/api/v1/admin/me")
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .json(profile)
            .map_err(|error| format!("Failed to serialize admin profile request: {error}"))?
            .send()
            .await
            .map_err(|error| format!("Failed to update admin profile: {error}"))?;

        if !response.ok() {
            return Err(response_error(response, "Failed to update admin profile").await);
        }

        Ok(())
    }

    pub async fn change_password(
        password: &ChangeAdminPassword,
        token: &str,
    ) -> Result<ChangeAdminPasswordResponse, String> {
        let response = Request::put("/api/v1/admin/me/password")
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .json(password)
            .map_err(|error| format!("Failed to serialize password request: {error}"))?
            .send()
            .await
            .map_err(|error| format!("Failed to update password: {error}"))?;

        if !response.ok() {
            return Err(response_error(response, "Failed to update password").await);
        }

        response
            .json()
            .await
            .map_err(|error| format!("Failed to parse password response: {error}"))
    }
}

async fn response_error(response: Response, operation: &str) -> String {
    let status = response.status();
    let detail = response
        .json::<serde_json::Value>()
        .await
        .ok()
        .and_then(|body| {
            body.get("message")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
                .or_else(|| {
                    body.get("errors")
                        .and_then(serde_json::Value::as_array)
                        .and_then(|errors| errors.first())
                        .and_then(|error| error.get("message"))
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_owned)
                })
        });

    match detail {
        Some(detail) => format!("{operation}: {detail}"),
        None => format!("{operation} (HTTP {status})."),
    }
}
