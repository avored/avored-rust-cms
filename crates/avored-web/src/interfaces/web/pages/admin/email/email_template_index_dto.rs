use serde::Deserialize;

/// Summary representation of an email template in index/list views.
///
/// NOTE: This struct is deliberately NOT gated with `#[cfg(target_arch = "wasm32")]`
/// because it is referenced by SSR signal type signatures in `EmailTemplateIndexPage`
/// (e.g. `RwSignal<Vec<EmailTemplateSummary>>`) across both SSR and client hydration targets.
#[derive(Clone, Debug, Deserialize)]
pub struct EmailTemplateSummary {
    pub id: String,
    pub name: String,
    pub subject: String,
    pub created_at: String,
    pub updated_at: String,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub struct PaginatedEmailTemplatesResponse {
    pub data: Vec<EmailTemplateSummary>,
    pub pagination: EmailTemplateListPagination,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, Deserialize)]
pub struct EmailTemplateListPagination {
    pub total: u64,
    pub last_page: u64,
}
