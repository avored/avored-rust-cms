use crate::core::application::dtos::collection_dto::{
    CollectionPaginationResponse, PaginateCollectionCommand,
};
use crate::core::application::dtos::entity_dto::PaginateEntityCommand;
use crate::core::domain::constants::{DEFAULT_PAGE, DEFAULT_PAGE_SIZE};
use crate::core::domain::entities::entity::{
    StorableEntityAttribute, UpdableIdentifierEntity, UpdatableEntity,
};
use crate::core::domain::entities::{AttributeModel, EntityModel, StorableEntity};
use crate::core::domain::repositories::EntityRepository;
use crate::error::{Error, Result};

fn required_value_missing(value: Option<&serde_json::Value>) -> bool {
    match value {
        None | Some(serde_json::Value::Null) => true,
        Some(serde_json::Value::String(value)) => value.trim().is_empty(),
        Some(_) => false,
    }
}

fn required_field_errors(
    entity: &EntityModel,
    attributes: &serde_json::Map<String, serde_json::Value>,
    require_all: bool,
) -> Vec<crate::core::domain::entities::error_message::ErrorMessageResponse> {
    entity
        .attributes
        .iter()
        .filter(|field| field.is_required)
        .filter(|field| require_all || attributes.contains_key(&field.identifier))
        .filter(|field| required_value_missing(attributes.get(&field.identifier)))
        .map(
            |field| crate::core::domain::entities::error_message::ErrorMessageResponse {
                key: field.identifier.clone(),
                message: format!("Attribute '{}' is required", field.identifier),
            },
        )
        .collect()
}

fn field_value_matches_definition(
    field: &AttributeModel,
    value: &serde_json::Value,
    allow_null: bool,
) -> bool {
    if value.is_null() {
        return allow_null;
    }

    let matches_type = match field.data_type.as_str() {
        "string" | "date" => value.is_string(),
        "integer" => value.is_i64() || value.is_u64(),
        "boolean" => value.is_boolean(),
        "json" => value.is_object() || value.is_array(),
        _ => true,
    };
    if !matches_type {
        return false;
    }

    if field.field_type == "select" {
        if let Some(options_value) = field.config.get("options") {
            let Some(options) = options_value.as_array() else {
                return false;
            };
            return value
                .as_str()
                .is_some_and(|value| options.iter().any(|option| option.as_str() == Some(value)));
        }
    }

    true
}

#[derive(Clone)]
pub struct EntityUseCase<R>
where
    R: EntityRepository,
{
    repository: R,
}

impl<R> EntityUseCase<R>
where
    R: EntityRepository,
{
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn create(&self, storable_entity: StorableEntity) -> Result<EntityModel> {
        let attributes = storable_entity.attributes.clone();
        let logged_in_user = storable_entity.logged_in_user_email.clone();
        let mut entity_model = self.repository.create(storable_entity).await?;

        for attribute in attributes {
            let attrobute_model = self
                .repository
                .create_attribute(attribute, entity_model.id.clone(), logged_in_user.clone())
                .await?;

            entity_model.attributes.push(attrobute_model);
        }

        self.repository
            .create_collection_table(&entity_model.identifier)
            .await?;

        Ok(entity_model)
    }

    pub async fn get_by_id(&self, id: &str) -> Result<EntityModel> {
        self.repository.find_by_id(id).await
    }

    pub async fn paginate(&self, query: PaginateEntityCommand) -> Result<(Vec<EntityModel>, u64)> {
        let page: u64 = query.page.unwrap_or(DEFAULT_PAGE).max(1);
        let page_size = query.page_size.unwrap_or(DEFAULT_PAGE_SIZE).clamp(1, 100);
        let entities = self.repository.paginate(page, page_size).await?;
        let modal_count = self.repository.count().await?;

        Ok((entities, modal_count.total))
    }

    pub async fn update(
        &self,
        id: &str,
        mut updatable_entity: UpdatableEntity,
    ) -> Result<EntityModel> {
        let current_entity = self.repository.find_by_id(id).await?;
        for attribute in &mut updatable_entity.attributes {
            if !attribute.is_new && attribute.id.is_none() {
                attribute.id = current_entity
                    .attributes
                    .iter()
                    .find(|current| current.identifier == attribute.identifier)
                    .map(|current| current.id.clone());
            }
        }

        let mut unchanged_identifiers: std::collections::HashMap<String, String> = current_entity
            .attributes
            .iter()
            .map(|attribute| (attribute.id.clone(), attribute.identifier.clone()))
            .collect();
        let mut errors = Vec::new();

        for (index, attribute) in updatable_entity.attributes.iter().enumerate() {
            if !attribute.is_new {
                match attribute.id.as_ref() {
                    Some(attribute_id) if unchanged_identifiers.remove(attribute_id).is_some() => {}
                    _ => errors.push(
                        crate::core::domain::entities::error_message::ErrorMessageResponse {
                            key: format!("attributes[{index}].id"),
                            message: "Field definition does not belong to this entity".to_string(),
                        },
                    ),
                }
            }
        }

        let mut identifiers: std::collections::HashSet<String> =
            unchanged_identifiers.into_values().collect();
        for (index, attribute) in updatable_entity.attributes.iter().enumerate() {
            if !identifiers.insert(attribute.identifier.clone()) {
                errors.push(
                    crate::core::domain::entities::error_message::ErrorMessageResponse {
                        key: format!("attributes[{index}].identifier"),
                        message: "Field names must be unique within an entity".to_string(),
                    },
                );
            }
        }

        if !errors.is_empty() {
            return Err(Error::BadRequest(
                crate::core::domain::entities::error_message::ApiErrorResponse {
                    status: false,
                    errors,
                    request_id: None,
                },
            ));
        }

        let mut updated = self.repository.update(id, updatable_entity.clone()).await?;
        let logged_in_user = updatable_entity.logged_in_user_email.clone();

        for attribute in updatable_entity.attributes {
            let attrobute_model: AttributeModel = if attribute.is_new {
                let storable_entity_attribute = StorableEntityAttribute {
                    name: attribute.name,
                    identifier: attribute.identifier,
                    data_type: attribute.data_type,
                    field_type: attribute.field_type,
                    is_required: attribute.is_required,
                    config: attribute.config,
                };
                self.repository
                    .create_attribute(
                        storable_entity_attribute,
                        id.to_string(),
                        logged_in_user.clone(),
                    )
                    .await?
            } else {
                self.repository
                    .update_attribute(attribute, id.to_string(), logged_in_user.clone())
                    .await?
            };

            updated.attributes.push(attrobute_model);
        }

        Ok(updated)
    }

    pub async fn delete(&self, id: &str) -> Result<bool> {
        let result = self.repository.delete(id).await?;

        self.repository.delete_attribute(id).await?;
        // if result

        Ok(result)
    }

    pub async fn get_by_identifier(&self, identifier: &str) -> Result<EntityModel> {
        self.repository.find_by_identifier(identifier).await
    }

    pub async fn entity_count_by_identifier(&self, identifier: &str) -> Result<u64> {
        let entity = self.repository.find_by_identifier(identifier).await;
        match entity {
            Ok(_) => Ok(1),
            Err(Error::NotFound(_)) => Ok(0),
            Err(e) => Err(e),
        }
    }

    pub async fn list_options(&self) -> Result<Vec<EntityModel>> {
        self.repository.list_options().await
    }

    pub async fn update_identifier(
        &self,
        id: &str,
        updatable_identifier: UpdableIdentifierEntity,
    ) -> Result<EntityModel> {
        self.repository
            .update_identifier(id, updatable_identifier)
            .await
    }

    pub async fn paginate_collection(
        &self,
        entity_id: &str,
        query: PaginateCollectionCommand,
    ) -> Result<CollectionPaginationResponse> {
        let entity = self.repository.find_by_id(entity_id).await?;
        let page: u64 = query.page.unwrap_or(DEFAULT_PAGE).max(1);
        let page_size = query.page_size.unwrap_or(DEFAULT_PAGE_SIZE).clamp(1, 100);

        let (data, total) = self
            .repository
            .paginate_collection(&entity.identifier, page, page_size)
            .await?;

        Ok(CollectionPaginationResponse {
            entity,
            data,
            pagination: crate::core::application::dtos::pagination_dto::Pagination::new(
                total, page_size, page,
            ),
        })
    }

    pub async fn fetch_collection_by_id(
        &self,
        entity_id: &str,
        record_id: &str,
    ) -> Result<serde_json::Value> {
        let entity = self.repository.find_by_id(entity_id).await?;
        self.repository
            .fetch_collection_by_id(&entity.identifier, record_id)
            .await
    }

    pub async fn create_collection(
        &self,
        entity_id: &str,
        mut record: serde_json::Map<String, serde_json::Value>,
        logged_in_user: &str,
    ) -> Result<serde_json::Value> {
        let entity = self.repository.find_by_id(entity_id).await?;
        let errors = required_field_errors(&entity, &record, true);
        if !errors.is_empty() {
            return Err(Error::BadRequest(
                crate::core::domain::entities::error_message::ApiErrorResponse {
                    status: false,
                    errors,
                    request_id: None,
                },
            ));
        }

        fn strip_nulls(value: serde_json::Value) -> serde_json::Value {
            match value {
                serde_json::Value::Object(map) => {
                    let mut filtered = serde_json::Map::new();
                    for (key, child) in map {
                        let cleaned = strip_nulls(child);
                        if !matches!(cleaned, serde_json::Value::Null) {
                            filtered.insert(key, cleaned);
                        }
                    }
                    serde_json::Value::Object(filtered)
                }
                serde_json::Value::Array(items) => serde_json::Value::Array(
                    items
                        .into_iter()
                        .map(strip_nulls)
                        .filter(|value| !matches!(value, serde_json::Value::Null))
                        .collect(),
                ),
                other => other,
            }
        }

        record = match strip_nulls(serde_json::Value::Object(record))
            .as_object()
            .cloned()
        {
            Some(filtered) => filtered,
            None => serde_json::Map::new(),
        };

        let now = chrono::Utc::now().to_rfc3339();
        record.insert(
            "created_at".to_string(),
            serde_json::Value::String(now.clone()),
        );
        record.insert(
            "created_by".to_string(),
            serde_json::Value::String(logged_in_user.to_string()),
        );
        record.insert("updated_at".to_string(), serde_json::Value::String(now));
        record.insert(
            "updated_by".to_string(),
            serde_json::Value::String(logged_in_user.to_string()),
        );

        self.repository
            .create_collection(&entity.identifier, record)
            .await
    }

    pub async fn update_collection(
        &self,
        entity_id: &str,
        record_id: &str,
        mut record: serde_json::Map<String, serde_json::Value>,
        logged_in_user: &str,
    ) -> Result<serde_json::Value> {
        let entity = self.repository.find_by_id(entity_id).await?;
        let errors = required_field_errors(&entity, &record, false);
        if !errors.is_empty() {
            return Err(Error::BadRequest(
                crate::core::domain::entities::error_message::ApiErrorResponse {
                    status: false,
                    errors,
                    request_id: None,
                },
            ));
        }

        fn strip_nulls(value: serde_json::Value) -> serde_json::Value {
            match value {
                serde_json::Value::Object(map) => {
                    let mut filtered = serde_json::Map::new();
                    for (key, child) in map {
                        let cleaned = strip_nulls(child);
                        if !matches!(cleaned, serde_json::Value::Null) {
                            filtered.insert(key, cleaned);
                        }
                    }
                    serde_json::Value::Object(filtered)
                }
                serde_json::Value::Array(items) => serde_json::Value::Array(
                    items
                        .into_iter()
                        .map(strip_nulls)
                        .filter(|value| !matches!(value, serde_json::Value::Null))
                        .collect(),
                ),
                other => other,
            }
        }

        record = match strip_nulls(serde_json::Value::Object(record))
            .as_object()
            .cloned()
        {
            Some(filtered) => filtered,
            None => serde_json::Map::new(),
        };

        record.remove("id");
        record.remove("created_at");
        record.remove("created_by");
        record.remove("deleted_at");
        record.remove("deleted_by");

        let now = chrono::Utc::now().to_rfc3339();
        record.insert(
            "updated_at".to_string(),
            serde_json::Value::String(now.clone()),
        );
        record.insert(
            "updated_by".to_string(),
            serde_json::Value::String(logged_in_user.to_string()),
        );

        self.repository
            .update_collection_by_id(&entity.identifier, record_id, record)
            .await
    }

    pub async fn delete_collection(&self, entity_id: &str, record_id: &str) -> Result<bool> {
        let entity = self.repository.find_by_id(entity_id).await?;
        self.repository
            .delete_collection_by_id(&entity.identifier, record_id)
            .await
    }

    /// List dynamic records for a given entity type with optional attribute
    /// equality filters and pagination.
    ///
    /// Returns raw JSON records and their total count.
    pub async fn list_entities(
        &self,
        entity_type: &str,
        page: u64,
        limit: u64,
        filters: std::collections::HashMap<String, String>,
    ) -> Result<(Vec<serde_json::Value>, u64)> {
        use crate::core::domain::constants::{DEFAULT_PAGE, DEFAULT_PAGE_SIZE};

        let page = if page == 0 { DEFAULT_PAGE } else { page };
        let limit = if limit == 0 {
            DEFAULT_PAGE_SIZE
        } else {
            limit.min(100)
        };

        // Resolve entity type to confirm it exists and get its table identifier.
        let entity = self.repository.find_by_identifier(entity_type).await?;

        let (records, total_items) = self
            .repository
            .list_entities(&entity.identifier, page, limit, &filters)
            .await?;

        Ok((records, total_items))
    }

    /// Create a new dynamic record for the given entity type.
    ///
    /// Resolves `entity_type` by its identifier string (returns `NotFound` for
    /// unknown types), then delegates to the existing collection persistence path
    /// which stamps `created_at`, `updated_at`, `created_by`, `updated_by`, and
    /// `deleted_at = NONE`.
    ///
    /// Returns the complete persisted record as raw JSON (all fields including
    /// bookkeeping ones, for the caller to shape into the API response).
    pub async fn create_entity_record(
        &self,
        entity_type: &str,
        attributes: serde_json::Map<String, serde_json::Value>,
        logged_in_user: &str,
    ) -> Result<serde_json::Value> {
        // Confirm entity type exists — returns NotFound if unknown.
        let entity = self.repository.find_by_identifier(entity_type).await?;

        // Validate attribute names and types against entity schema
        let mut errors = required_field_errors(&entity, &attributes, true);
        for (key, val) in &attributes {
            if let Some(attr_def) = entity.attributes.iter().find(|a| a.identifier == *key) {
                if attr_def.is_required && required_value_missing(Some(val)) {
                    continue;
                }
                let is_valid_type =
                    field_value_matches_definition(attr_def, val, !attr_def.is_required);
                if !is_valid_type {
                    errors.push(
                        crate::core::domain::entities::error_message::ErrorMessageResponse {
                            key: key.clone(),
                            message: format!(
                                "Attribute '{}' does not match its field definition",
                                key
                            ),
                        },
                    );
                }
            } else {
                errors.push(
                    crate::core::domain::entities::error_message::ErrorMessageResponse {
                        key: key.clone(),
                        message: format!(
                            "Unknown attribute '{}' for entity '{}'",
                            key, entity_type
                        ),
                    },
                );
            }
        }

        if !errors.is_empty() {
            return Err(crate::error::Error::BadRequest(
                crate::core::domain::entities::error_message::ApiErrorResponse {
                    status: false,
                    errors,
                    request_id: None,
                },
            ));
        }

        // Reuse the collection persistence path (timestamps + deleted_at).
        self.create_collection(&entity.id, attributes, logged_in_user)
            .await
    }

    /// Partially update a dynamic record for the given entity type.
    ///
    /// Validates supplied attributes against the entity schema, updates only
    /// the supplied attributes, refreshes `updated_at` / `updated_by`, and
    /// returns the complete post-update record.
    pub async fn update_entity_record(
        &self,
        entity_type: &str,
        record_id: &str,
        attributes: serde_json::Map<String, serde_json::Value>,
        logged_in_user: &str,
    ) -> Result<serde_json::Value> {
        // Confirm entity type exists — returns NotFound if unknown.
        let entity = self.repository.find_by_identifier(entity_type).await?;

        // Validate attribute names and types against entity schema
        let mut errors = Vec::new();
        for (key, val) in &attributes {
            if let Some(attr_def) = entity.attributes.iter().find(|a| a.identifier == *key) {
                if attr_def.is_required && required_value_missing(Some(val)) {
                    errors.push(
                        crate::core::domain::entities::error_message::ErrorMessageResponse {
                            key: key.clone(),
                            message: format!("Attribute '{}' is required", key),
                        },
                    );
                    continue;
                }
                let is_valid_type =
                    field_value_matches_definition(attr_def, val, !attr_def.is_required);
                if !is_valid_type {
                    errors.push(
                        crate::core::domain::entities::error_message::ErrorMessageResponse {
                            key: key.clone(),
                            message: format!(
                                "Attribute '{}' does not match its field definition",
                                key
                            ),
                        },
                    );
                }
            } else {
                errors.push(
                    crate::core::domain::entities::error_message::ErrorMessageResponse {
                        key: key.clone(),
                        message: format!(
                            "Unknown attribute '{}' for entity '{}'",
                            key, entity_type
                        ),
                    },
                );
            }
        }

        if !errors.is_empty() {
            return Err(crate::error::Error::BadRequest(
                crate::core::domain::entities::error_message::ApiErrorResponse {
                    status: false,
                    errors,
                    request_id: None,
                },
            ));
        }

        // Delegate to existing update_collection persistence path
        self.update_collection(&entity.id, record_id, attributes, logged_in_user)
            .await
    }

    /// Retrieve a single dynamic record by entity type identifier and record ID.
    pub async fn get_entity_record(
        &self,
        entity_type: &str,
        record_id: &str,
    ) -> Result<serde_json::Value> {
        let entity = self.repository.find_by_identifier(entity_type).await?;
        self.repository
            .fetch_collection_by_id(&entity.identifier, record_id)
            .await
    }

    /// Soft-delete a dynamic record by entity type identifier and record ID.
    ///
    /// Verifies the record currently exists (and is not deleted), returning
    /// 404 Not Found if missing or already deleted.
    pub async fn delete_entity_record(&self, entity_type: &str, record_id: &str) -> Result<bool> {
        let entity = self.repository.find_by_identifier(entity_type).await?;
        // Ensure record exists before deleting
        self.repository
            .fetch_collection_by_id(&entity.identifier, record_id)
            .await?;
        self.repository
            .delete_collection_by_id(&entity.identifier, record_id)
            .await
    }
}
