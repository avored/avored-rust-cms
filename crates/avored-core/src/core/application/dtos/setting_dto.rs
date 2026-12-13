use serde::{Deserialize, Serialize};

use crate::core::domain::entities::asset::{
    DEFAULT_ASSET_MAX_UPLOAD_SIZE_MIB, DEFAULT_ASSET_MIME_TYPES,
};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GeneralSettingsDto {
    pub site_name: String,
    pub logo_url: String,
    pub support_email: String,
    pub timezone: String,
    pub default_language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SeoSettingsDto {
    pub meta_title: String,
    pub meta_description: String,
    pub og_image_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmailSettingsDto {
    pub smtp_host: String,
    pub smtp_port: String,
    pub sender_name: String,
    pub default_reply_to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetSettingsDto {
    pub allowed_mime_types: String,
    pub max_upload_size_mib: String,
}

impl Default for AssetSettingsDto {
    fn default() -> Self {
        Self {
            allowed_mime_types: DEFAULT_ASSET_MIME_TYPES.to_string(),
            max_upload_size_mib: DEFAULT_ASSET_MAX_UPLOAD_SIZE_MIB.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SettingsGroupResponse {
    pub general: GeneralSettingsDto,
    pub seo: SeoSettingsDto,
    pub email: EmailSettingsDto,
    #[serde(default)]
    pub assets: AssetSettingsDto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSettingsPayload {
    pub general: GeneralSettingsDto,
    pub seo: SeoSettingsDto,
    pub email: EmailSettingsDto,
    #[serde(default)]
    pub assets: AssetSettingsDto,
}
