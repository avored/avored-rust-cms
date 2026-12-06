use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ApiKeyPermission {
    pub endpoint: String,
    pub method: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ApiKeySummary {
    pub id: String,
    pub name: String,
    pub key_prefix: String,
    pub permissions: Vec<ApiKeyPermission>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ApiKeyDetails {
    pub id: String,
    pub name: String,
    pub key_prefix: String,
    pub permissions: Vec<ApiKeyPermission>,
    pub created_at: String,
    pub updated_at: String,
    pub plain_secret: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PaginatedApiKeysResponse {
    pub data: Vec<ApiKeySummary>,
    pub pagination: ApiKeyPagination,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ApiKeyPagination {
    pub total: u64,
    pub last_page: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct ApiKeyPayload {
    pub name: String,
    pub permissions: Vec<ApiKeyPermission>,
}
