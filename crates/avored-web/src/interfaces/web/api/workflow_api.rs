#[cfg(target_arch = "wasm32")]
use gloo_net::http::Request;
#[cfg(target_arch = "wasm32")]
use std::collections::HashMap;

#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::pages::admin::entity::entity_types::{
    parse_api_error, ApiErrorResponse,
};
#[cfg(target_arch = "wasm32")]
use crate::interfaces::web::pages::admin::workflow::workflow_types::{
    CreateWorkflowPayload, PaginatedWorkflowsResponse, SetWorkflowActivePayload,
    UpdateWorkflowPayload, WorkflowSummary,
};

#[cfg(target_arch = "wasm32")]
pub struct WorkflowApiClient;

#[cfg(target_arch = "wasm32")]
impl WorkflowApiClient {
    pub async fn fetch_workflows(
        page: u64,
        per_page: u64,
        token: &str,
    ) -> Result<PaginatedWorkflowsResponse, String> {
        let url = format!("/api/v1/admin/workflows?page={page}&per_page={per_page}");
        let response = Request::get(&url)
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| format!("Failed to load workflows: {e}"))?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            let (msg, _) = parse_api_error(body, status, "Loading workflows");
            return Err(msg);
        }

        response
            .json::<PaginatedWorkflowsResponse>()
            .await
            .map_err(|e| format!("Failed to parse workflows response: {e}"))
    }

    pub async fn fetch_workflow(
        id: &str,
        token: &str,
    ) -> Result<WorkflowSummary, (String, HashMap<String, String>)> {
        let response = Request::get(&format!("/api/v1/admin/workflows/{id}"))
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| {
                (
                    format!("Network error loading workflow: {e}"),
                    HashMap::new(),
                )
            })?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            return Err(parse_api_error(body, status, "Loading workflow"));
        }

        response.json::<WorkflowSummary>().await.map_err(|e| {
            (
                format!("Failed to parse workflow response: {e}"),
                HashMap::new(),
            )
        })
    }

    pub async fn create_workflow(
        payload: &CreateWorkflowPayload,
        token: &str,
    ) -> Result<WorkflowSummary, (String, HashMap<String, String>)> {
        let response = Request::post("/api/v1/admin/workflows")
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .json(payload)
            .map_err(|e| {
                (
                    format!("Failed to serialize workflow request: {e}"),
                    HashMap::new(),
                )
            })?
            .send()
            .await
            .map_err(|e| {
                (
                    format!("Network error creating workflow: {e}"),
                    HashMap::new(),
                )
            })?;

        if response.ok() {
            response.json::<WorkflowSummary>().await.map_err(|e| {
                (
                    format!("Failed to parse created workflow response: {e}"),
                    HashMap::new(),
                )
            })
        } else {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            Err(parse_api_error(body, status, "Creating workflow"))
        }
    }

    pub async fn update_workflow(
        id: &str,
        payload: &UpdateWorkflowPayload,
        token: &str,
    ) -> Result<WorkflowSummary, (String, HashMap<String, String>)> {
        let response = Request::put(&format!("/api/v1/admin/workflows/{id}"))
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .json(payload)
            .map_err(|e| {
                (
                    format!("Failed to serialize workflow update: {e}"),
                    HashMap::new(),
                )
            })?
            .send()
            .await
            .map_err(|e| {
                (
                    format!("Network error updating workflow: {e}"),
                    HashMap::new(),
                )
            })?;

        if response.ok() {
            response.json::<WorkflowSummary>().await.map_err(|e| {
                (
                    format!("Failed to parse updated workflow response: {e}"),
                    HashMap::new(),
                )
            })
        } else {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            Err(parse_api_error(body, status, "Updating workflow"))
        }
    }

    pub async fn delete_workflow(id: &str, token: &str) -> Result<(), String> {
        let url = format!("/api/v1/admin/workflows/{id}");
        let response = Request::delete(&url)
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| format!("Failed to delete workflow: {e}"))?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            let (msg, _) = parse_api_error(body, status, "Deleting workflow");
            return Err(msg);
        }

        Ok(())
    }

    pub async fn toggle_active(
        id: &str,
        is_active: bool,
        token: &str,
    ) -> Result<WorkflowSummary, String> {
        let payload = SetWorkflowActivePayload { is_active };
        let response = Request::patch(&format!("/api/v1/admin/workflows/{id}/active"))
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .header("Authorization", &format!("Bearer {token}"))
            .json(&payload)
            .map_err(|e| format!("Failed to serialize toggle payload: {e}"))?
            .send()
            .await
            .map_err(|e| format!("Network error updating workflow status: {e}"))?;

        if !response.ok() {
            let status = response.status();
            let body = response.json::<ApiErrorResponse>().await.ok();
            let (msg, _) = parse_api_error(body, status, "Updating workflow status");
            return Err(msg);
        }

        response
            .json::<WorkflowSummary>()
            .await
            .map_err(|e| format!("Failed to parse workflow response: {e}"))
    }
}
