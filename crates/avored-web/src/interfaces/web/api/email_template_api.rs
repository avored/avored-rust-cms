#[cfg(target_arch = "wasm32")]
use gloo_net::http::Request;
#[cfg(target_arch = "wasm32")]
use std::collections::HashMap;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::pages::admin::email::email_template_index_dto::PaginatedEmailTemplatesResponse;
#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::pages::admin::email::email_template_types::{
    parse_api_error, ApiErrorResponse, CreateEmailTemplatePayload, EmailTemplateDetailResponse,
    UpdateEmailTemplatePayload,
};

#[cfg(target_arch = "wasm32")]
pub struct EmailTemplateApiClient;

#[cfg(target_arch = "wasm32")]
impl EmailTemplateApiClient {
    pub async fn fetch_email_templates(
        page: u64,
        per_page: u64,
        token: &str,
    ) -> Result<PaginatedEmailTemplatesResponse, String> {
        let url = format!("/api/v1/admin/email-templates?page={page}&per_page={per_page}");
        let response = Request::get(&url)
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| format!("Failed to load email templates: {e}"))?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            let (msg, _) = parse_api_error(body, status, "Loading email templates");
            return Err(msg);
        }

        response
            .json::<PaginatedEmailTemplatesResponse>()
            .await
            .map_err(|e| format!("Failed to parse email templates response: {e}"))
    }

    pub async fn delete_email_template(id: &str, token: &str) -> Result<(), String> {
        let url = format!("/api/v1/admin/email-templates/{id}");
        let response = Request::delete(&url)
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| format!("Failed to delete email template: {e}"))?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            let (msg, _) = parse_api_error(body, status, "Deleting email template");
            return Err(msg);
        }

        Ok(())
    }

    pub async fn fetch_email_template(
        template_id: &str,
        token: &str,
    ) -> Result<EmailTemplateDetailResponse, (String, HashMap<String, String>)> {
        let response = Request::get(&format!("/api/v1/admin/email-templates/{template_id}"))
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| {
                (
                    format!("Network error loading email template: {e}"),
                    HashMap::new(),
                )
            })?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            return Err(parse_api_error(body, status, "Loading email template"));
        }

        response
            .json::<EmailTemplateDetailResponse>()
            .await
            .map_err(|e| {
                (
                    format!("Failed to parse email template response: {e}"),
                    HashMap::new(),
                )
            })
    }

    pub async fn create_email_template(
        payload: &CreateEmailTemplatePayload,
        token: &str,
    ) -> Result<(), (String, HashMap<String, String>)> {
        let response = Request::post("/api/v1/admin/email-templates")
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .json(payload)
            .map_err(|e| {
                (
                    format!("Failed to serialize email template request: {e}"),
                    HashMap::new(),
                )
            })?
            .send()
            .await
            .map_err(|e| {
                (
                    format!("Network error creating email template: {e}"),
                    HashMap::new(),
                )
            })?;

        if response.ok() {
            Ok(())
        } else {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            Err(parse_api_error(body, status, "Creating email template"))
        }
    }

    pub async fn update_email_template(
        template_id: &str,
        payload: &UpdateEmailTemplatePayload,
        token: &str,
    ) -> Result<(), (String, HashMap<String, String>)> {
        let response = Request::put(&format!("/api/v1/admin/email-templates/{template_id}"))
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
            .map_err(|e| {
                (
                    format!("Network error saving email template: {e}"),
                    HashMap::new(),
                )
            })?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            return Err(parse_api_error(body, status, "Updating email template"));
        }

        Ok(())
    }
}
