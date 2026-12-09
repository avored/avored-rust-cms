use crate::core::application::dtos::pagination_dto::Pagination;
use crate::core::application::use_cases::EntityUseCase;
use crate::core::domain::entities::entity::{
    EntityModel, StorableEntity, StorableEntityAttribute, UpdableIdentifierEntity, UpdatableEntity,
    UpdatableEntityAttribute,
};
use crate::core::domain::entities::error_message::{ApiErrorResponse, ErrorMessageResponse};
use crate::core::domain::entities::AttributeModel;
use crate::core::domain::extensions::string_extension::StringExtension;
use crate::core::domain::repositories::EntityRepository;
use crate::error::Result;
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use surrealdb::types::Datetime;

fn default_config() -> serde_json::Value {
    serde_json::Value::Object(serde_json::Map::new())
}

struct FieldDefinitionInput<'a> {
    name: &'a str,
    identifier: &'a str,
    data_type: &'a str,
    field_type: &'a str,
    config: &'a serde_json::Value,
}

fn validate_field_definitions<'a>(
    definitions: impl IntoIterator<Item = FieldDefinitionInput<'a>>,
) -> Vec<ErrorMessageResponse> {
    let mut errors = Vec::new();
    let mut identifiers = HashSet::new();

    for (index, definition) in definitions.into_iter().enumerate() {
        let name_key = format!("attributes[{index}].name");
        let identifier_key = format!("attributes[{index}].identifier");
        if definition.name.trim().is_empty() {
            errors.push(ErrorMessageResponse {
                key: name_key,
                message: "Field label is required".to_string(),
            });
        }

        let mut identifier_chars = definition.identifier.chars();
        let valid_identifier = identifier_chars
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
            && identifier_chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
        let reserved_identifier = matches!(
            definition.identifier,
            "id" | "created_at"
                | "created_by"
                | "updated_at"
                | "updated_by"
                | "deleted_at"
                | "deleted_by"
        );
        if !valid_identifier || reserved_identifier {
            errors.push(ErrorMessageResponse {
                key: identifier_key.clone(),
                message: "Field name must be a valid identifier and cannot be reserved".to_string(),
            });
        } else if !identifiers.insert(definition.identifier) {
            errors.push(ErrorMessageResponse {
                key: identifier_key,
                message: "Field names must be unique within an entity".to_string(),
            });
        }

        let compatible = matches!(
            (definition.data_type, definition.field_type),
            ("string", "text" | "textarea" | "select")
                | ("integer", "number")
                | ("boolean", "checkbox")
                | ("date", "date")
                | ("json", "textarea")
        );
        if !compatible {
            errors.push(ErrorMessageResponse {
                key: format!("attributes[{index}].data_type"),
                message: "Field type is not compatible with the selected data type".to_string(),
            });
        }

        let Some(config) = definition.config.as_object() else {
            errors.push(ErrorMessageResponse {
                key: format!("attributes[{index}].config"),
                message: "Field configuration must be a JSON object".to_string(),
            });
            continue;
        };

        if let Some(options) = config.get("options") {
            let valid_options = definition.field_type == "select"
                && options.as_array().is_some_and(|options| {
                    let mut values = HashSet::new();
                    !options.is_empty()
                        && options.iter().all(|option| {
                            option.as_str().is_some_and(|value| {
                                !value.trim().is_empty() && values.insert(value)
                            })
                        })
                });
            if !valid_options {
                errors.push(ErrorMessageResponse {
                    key: format!("attributes[{index}].config.options"),
                    message:
                        "Select options must be a non-empty array of unique, non-empty strings"
                            .to_string(),
                });
            }
        }
    }

    errors
}

/*  #region Paginate Command */

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PaginateEntityCommand {
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

/* #endregion */

/* #region Create Attribute */

#[derive(Debug, Deserialize, Default, Clone)]
pub struct CreateAttributeCommand {
    pub name: String,
    pub identifier: String,
    pub data_type: String,
    pub field_type: String,
    #[serde(default)]
    pub is_required: bool,
    #[serde(default = "default_config")]
    pub config: serde_json::Value,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct CreateEntityCommand {
    pub name: String,
    pub identifier: String,
    pub attributes: Vec<CreateAttributeCommand>,
}

impl CreateEntityCommand {
    pub fn to_storable(&self, logged_in_user_email: String) -> StorableEntity {
        StorableEntity {
            name: self.name.clone(),
            identifier: self.identifier.clone(),
            logged_in_user_email,
            attributes: self
                .attributes
                .iter()
                .map(|attribute| attribute.to_storable())
                .collect(),
        }
    }

    pub async fn validate(
        &self,
        locale: &str,
        entity_usecase: &EntityUseCase<impl EntityRepository>,
    ) -> Result<Vec<ErrorMessageResponse>> {
        let mut errors: Vec<ErrorMessageResponse> = vec![];
        let mut valid = true;

        if !self.name.is_required()? {
            errors.push(ErrorMessageResponse {
                key: String::from("name"),
                message: t!(
                    "required",
                    locale = locale,
                    attribute = t!("name", locale = locale)
                )
                .to_string(),
            });
            valid = false;
        }

        if !self.identifier.is_required()? {
            errors.push(ErrorMessageResponse {
                key: String::from("identifier"),
                message: t!(
                    "required",
                    locale = locale,
                    attribute = t!("identifier", locale = locale)
                )
                .to_string(),
            });
            valid = false;
        }

        let identifier_count = entity_usecase
            .entity_count_by_identifier(&self.identifier)
            .await?;

        if identifier_count > 0 {
            errors.push(ErrorMessageResponse {
                key: String::from("identifier"),
                message: t!(
                    "unique",
                    locale = locale,
                    attribute = t!("identifier", locale = locale)
                )
                .to_string(),
            });
            valid = false;
        }

        let attribute_errors =
            validate_field_definitions(self.attributes.iter().map(|attribute| {
                FieldDefinitionInput {
                    name: &attribute.name,
                    identifier: &attribute.identifier,
                    data_type: &attribute.data_type,
                    field_type: &attribute.field_type,
                    config: &attribute.config,
                }
            }));
        valid &= attribute_errors.is_empty();
        errors.extend(attribute_errors);

        if !valid {
            return Err(crate::error::Error::BadRequest(ApiErrorResponse {
                status: false,
                errors,
                request_id: None,
            }));
        }

        Ok(errors)
    }
}

impl CreateAttributeCommand {
    pub fn to_storable(&self) -> StorableEntityAttribute {
        StorableEntityAttribute {
            name: self.name.clone(),
            identifier: self.identifier.clone(),
            data_type: self.data_type.clone(),
            field_type: self.field_type.clone(),
            is_required: self.is_required,
            config: self.config.clone(),
        }
    }
}

/* #endregion */

/* #region Update entity command */

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdatableAttributeCommand {
    pub id: Option<String>,
    pub name: String,
    pub identifier: String,
    pub data_type: String,
    pub field_type: String,
    #[serde(default)]
    pub is_required: bool,
    #[serde(default = "default_config")]
    pub config: serde_json::Value,
    pub is_new: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateEntityCommand {
    pub name: String,
    #[serde(default)]
    pub identifier: String,
    pub attributes: Vec<UpdatableAttributeCommand>,
}

impl UpdateEntityCommand {
    pub fn to_updatable(&self, logged_in_user_email: String) -> UpdatableEntity {
        UpdatableEntity {
            name: self.name.clone(),
            logged_in_user_email,
            attributes: self.attributes.iter().map(|a| a.to_updatable()).collect(),
        }
    }

    pub async fn validate(
        &self,
        locale: &str,
        _entity_usecase: &EntityUseCase<impl EntityRepository>,
    ) -> Result<Vec<ErrorMessageResponse>> {
        let mut errors: Vec<ErrorMessageResponse> = vec![];
        let mut valid = true;

        if !self.name.is_required()? {
            errors.push(ErrorMessageResponse {
                key: String::from("name"),
                message: t!(
                    "required",
                    locale = locale,
                    attribute = t!("name", locale = locale)
                )
                .to_string(),
            });
            valid = false;
        }

        let attribute_errors =
            validate_field_definitions(self.attributes.iter().map(|attribute| {
                FieldDefinitionInput {
                    name: &attribute.name,
                    identifier: &attribute.identifier,
                    data_type: &attribute.data_type,
                    field_type: &attribute.field_type,
                    config: &attribute.config,
                }
            }));
        valid &= attribute_errors.is_empty();
        errors.extend(attribute_errors);

        if !valid {
            return Err(crate::error::Error::BadRequest(ApiErrorResponse {
                status: false,
                errors,
                request_id: None,
            }));
        }

        Ok(errors)
    }
}

impl UpdatableAttributeCommand {
    pub fn to_updatable(&self) -> UpdatableEntityAttribute {
        UpdatableEntityAttribute {
            id: self.id.clone(),
            name: self.name.clone(),
            identifier: self.identifier.clone(),
            data_type: self.data_type.clone(),
            field_type: self.field_type.clone(),
            is_required: self.is_required,
            config: self.config.clone(),
            is_new: self.is_new,
        }
    }
}

/* #endregion */

/* #region Entity option response */

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EntityOptionResponse {
    pub id: String,
    pub name: String,
}
/* #endregion */

/* #region From trait for entity option response */
impl From<EntityModel> for EntityOptionResponse {
    fn from(model: EntityModel) -> Self {
        Self {
            id: model.id,
            name: model.name,
        }
    }
}
/* #endregion */

/* #region Update identifier command */
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PutEntityIdentifierCommand {
    pub identifier: String,
}

impl PutEntityIdentifierCommand {
    pub fn to_updatable_identifier(&self, logged_in_user_email: String) -> UpdableIdentifierEntity {
        UpdableIdentifierEntity {
            identifier: self.identifier.clone(),
            logged_in_user_email,
        }
    }

    pub async fn validate(
        &self,
        locale: &str,
        entity_usecase: &EntityUseCase<impl EntityRepository>,
    ) -> Result<Vec<ErrorMessageResponse>> {
        let mut errors: Vec<ErrorMessageResponse> = vec![];
        let mut valid = true;

        if !self.identifier.is_required()? {
            errors.push(ErrorMessageResponse {
                key: String::from("identifier"),
                message: t!(
                    "required",
                    locale = locale,
                    attribute = t!("identifier", locale = locale)
                )
                .to_string(),
            });
            valid = false;
        }

        let identifier_count = entity_usecase
            .entity_count_by_identifier(&self.identifier)
            .await?;

        if identifier_count > 0 {
            errors.push(ErrorMessageResponse {
                key: String::from("identifier"),
                message: t!(
                    "unique",
                    locale = locale,
                    attribute = t!("identifier", locale = locale)
                )
                .to_string(),
            });
            valid = false;
        }

        if !valid {
            return Err(crate::error::Error::BadRequest(ApiErrorResponse {
                status: false,
                errors,
                request_id: None,
            }));
        }

        Ok(errors)
    }
}
/* #endregion */

/* #region Entity response */

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AttributeResponse {
    pub id: String,
    pub name: String,
    pub identifier: String,
    pub data_type: String,
    pub field_type: String,
    pub is_required: bool,
    pub config: serde_json::Value,
    pub created_at: Datetime,
    pub created_by: String,
    pub updated_at: Datetime,
    pub updated_by: String,
    pub deleted_at: Option<Datetime>,
    pub deleted_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EntityResponse {
    pub id: String,
    pub name: String,
    pub identifier: String,
    pub created_at: Datetime,
    pub created_by: String,
    pub updated_at: Datetime,
    pub updated_by: String,
    pub deleted_at: Option<Datetime>,
    pub deleted_by: Option<String>,
    pub attributes: Vec<AttributeResponse>,
}

impl From<EntityModel> for EntityResponse {
    fn from(model: EntityModel) -> Self {
        Self {
            id: model.id,
            name: model.name,
            identifier: model.identifier,
            created_at: model.created_at,
            created_by: model.created_by,
            updated_at: model.updated_at,
            updated_by: model.updated_by,
            deleted_at: model.deleted_at,
            deleted_by: model.deleted_by,
            attributes: model.attributes.iter().map(|f| f.clone().into()).collect(),
        }
    }
}

impl From<AttributeModel> for AttributeResponse {
    fn from(model: AttributeModel) -> Self {
        Self {
            id: model.id,
            name: model.name,
            identifier: model.identifier,
            field_type: model.field_type,
            data_type: model.data_type,
            is_required: model.is_required,
            config: model.config,
            created_at: model.created_at,
            created_by: model.created_by,
            updated_at: model.updated_at,
            updated_by: model.updated_by,
            deleted_at: model.deleted_at,
            deleted_by: model.deleted_by,
        }
    }
}
/* #endregion */

/* #region Entity Paginate response */
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityPaginationResponse {
    pub data: Vec<EntityResponse>,
    pub pagination: Pagination,
}
/* #endregion */

#[cfg(test)]
mod tests {
    use super::*;

    fn definition<'a>(
        name: &'a str,
        identifier: &'a str,
        data_type: &'a str,
        field_type: &'a str,
        config: &'a serde_json::Value,
    ) -> FieldDefinitionInput<'a> {
        FieldDefinitionInput {
            name,
            identifier,
            data_type,
            field_type,
            config,
        }
    }

    #[test]
    fn validates_unique_field_definitions_and_select_options() {
        let config = serde_json::json!({"options": ["draft", "published"]});
        let errors = validate_field_definitions([
            definition("Title", "title", "string", "text", &serde_json::json!({})),
            definition("Status", "status", "string", "select", &config),
        ]);

        assert!(errors.is_empty());
    }

    #[test]
    fn rejects_duplicate_names_invalid_types_and_malformed_options() {
        let config = serde_json::json!({"options": ["draft", "draft"]});
        let errors = validate_field_definitions([
            definition("Title", "title", "string", "text", &serde_json::json!({})),
            definition("Another title", "title", "integer", "text", &config),
        ]);

        assert!(errors
            .iter()
            .any(|error| error.key == "attributes[1].identifier"));
        assert!(errors
            .iter()
            .any(|error| error.key == "attributes[1].data_type"));
        assert!(errors
            .iter()
            .any(|error| error.key == "attributes[1].config.options"));
    }

    #[test]
    fn older_create_payloads_default_new_field_metadata() {
        let command: CreateAttributeCommand = serde_json::from_value(serde_json::json!({
            "name": "Title",
            "identifier": "title",
            "data_type": "string",
            "field_type": "text"
        }))
        .expect("legacy attribute payload should deserialize");

        assert!(!command.is_required);
        assert_eq!(command.config, serde_json::json!({}));
    }

    #[test]
    fn older_update_payloads_default_new_field_metadata() {
        let command: UpdatableAttributeCommand = serde_json::from_value(serde_json::json!({
            "name": "Title",
            "identifier": "title",
            "data_type": "string",
            "field_type": "text",
            "is_new": false
        }))
        .expect("legacy update attribute should deserialize");

        assert!(command.id.is_none());
        assert!(!command.is_required);
        assert_eq!(command.config, serde_json::json!({}));
    }
}
