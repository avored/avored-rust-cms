#![allow(clippy::unwrap_used, clippy::expect_used)]

use avored_api::{
    core::{
        application::{
            dtos::entity_dto::{CreateAttributeCommand, CreateEntityCommand, EntityResponse},
            use_cases::EntityUseCase,
        },
        domain::entities::entity::{
            StorableEntity, StorableEntityAttribute, UpdatableEntity, UpdatableEntityAttribute,
        },
    },
    error::Error,
    infrastructure::persistence::entity_repository::test_entity_repository,
};

#[tokio::test]
async fn field_metadata_persists_updates_and_scopes_names_to_entities() {
    let repository = test_entity_repository().await;
    let use_case = EntityUseCase::new(repository);
    let entity = use_case
        .create(StorableEntity {
            name: "Articles".to_string(),
            identifier: "schema_articles".to_string(),
            logged_in_user_email: "admin@example.com".to_string(),
            attributes: vec![StorableEntityAttribute {
                name: "Status".to_string(),
                identifier: "status".to_string(),
                data_type: "string".to_string(),
                field_type: "select".to_string(),
                is_required: true,
                config: serde_json::json!({"options": ["draft", "published"]}),
            }],
        })
        .await
        .expect("entity with field schema should be created");

    let second_entity = use_case
        .create(StorableEntity {
            name: "Pages".to_string(),
            identifier: "schema_pages".to_string(),
            logged_in_user_email: "admin@example.com".to_string(),
            attributes: vec![StorableEntityAttribute {
                name: "Status".to_string(),
                identifier: "status".to_string(),
                data_type: "string".to_string(),
                field_type: "text".to_string(),
                is_required: false,
                config: serde_json::json!({}),
            }],
        })
        .await
        .expect("the same field name should be allowed on another entity");
    assert_eq!(second_entity.attributes[0].identifier, "status");

    let fetched = use_case
        .get_by_id(&entity.id)
        .await
        .expect("entity with field definitions should be readable");
    assert!(fetched.attributes[0].is_required);
    assert_eq!(
        fetched.attributes[0].config,
        serde_json::json!({"options": ["draft", "published"]})
    );
    let mut invalid_choice = serde_json::Map::new();
    invalid_choice.insert(
        "status".to_string(),
        serde_json::Value::String("scheduled".to_string()),
    );
    assert!(matches!(
        use_case
            .create_entity_record(&entity.identifier, invalid_choice, "author@example.com")
            .await,
        Err(Error::BadRequest(_))
    ));

    let response: EntityResponse = fetched.clone().into();
    let response_json = serde_json::to_value(response).expect("entity response should serialize");
    assert_eq!(response_json["attributes"][0]["is_required"], true);
    assert_eq!(
        response_json["attributes"][0]["config"],
        serde_json::json!({"options": ["draft", "published"]})
    );

    let field = &fetched.attributes[0];
    let duplicate_update = use_case
        .update(
            &fetched.id,
            UpdatableEntity {
                name: fetched.name.clone(),
                logged_in_user_email: "admin@example.com".to_string(),
                attributes: vec![
                    UpdatableEntityAttribute {
                        id: Some(field.id.clone()),
                        name: field.name.clone(),
                        identifier: field.identifier.clone(),
                        data_type: field.data_type.clone(),
                        field_type: field.field_type.clone(),
                        is_required: field.is_required,
                        config: field.config.clone(),
                        is_new: false,
                    },
                    UpdatableEntityAttribute {
                        id: None,
                        name: "Duplicate status".to_string(),
                        identifier: "status".to_string(),
                        data_type: "string".to_string(),
                        field_type: "text".to_string(),
                        is_required: false,
                        config: serde_json::json!({}),
                        is_new: true,
                    },
                ],
            },
        )
        .await;
    assert!(matches!(duplicate_update, Err(Error::BadRequest(_))));
    let unchanged = use_case
        .get_by_id(&fetched.id)
        .await
        .expect("entity should remain readable after rejected update");
    assert!(unchanged.attributes[0].is_required);
    assert_eq!(
        unchanged.attributes[0].config,
        serde_json::json!({"options": ["draft", "published"]})
    );

    use_case
        .update(
            &fetched.id,
            UpdatableEntity {
                name: fetched.name.clone(),
                logged_in_user_email: "admin@example.com".to_string(),
                attributes: vec![UpdatableEntityAttribute {
                    id: Some(field.id.clone()),
                    name: field.name.clone(),
                    identifier: field.identifier.clone(),
                    data_type: field.data_type.clone(),
                    field_type: field.field_type.clone(),
                    is_required: false,
                    config: serde_json::json!({"options": ["draft", "published", "archived"]}),
                    is_new: false,
                }],
            },
        )
        .await
        .expect("field schema should be updatable");

    let updated = use_case
        .get_by_id(&fetched.id)
        .await
        .expect("updated entity should be readable");
    assert!(!updated.attributes[0].is_required);
    assert_eq!(
        updated.attributes[0].config,
        serde_json::json!({"options": ["draft", "published", "archived"]})
    );
}

#[tokio::test]
async fn invalid_create_schema_returns_structured_errors_without_creating_entity() {
    let repository = test_entity_repository().await;
    let use_case = EntityUseCase::new(repository);
    let command = CreateEntityCommand {
        name: "Invalid Schema".to_string(),
        identifier: "invalid_schema".to_string(),
        attributes: vec![
            CreateAttributeCommand {
                name: "Title".to_string(),
                identifier: "title".to_string(),
                data_type: "string".to_string(),
                field_type: "text".to_string(),
                is_required: false,
                config: serde_json::json!({}),
            },
            CreateAttributeCommand {
                name: "Second title".to_string(),
                identifier: "title".to_string(),
                data_type: "integer".to_string(),
                field_type: "text".to_string(),
                is_required: false,
                config: serde_json::json!({}),
            },
        ],
    };

    let result = command.validate("en", &use_case).await;
    let Err(Error::BadRequest(error)) = result else {
        panic!("invalid schema should return a structured bad request");
    };
    assert!(error
        .errors
        .iter()
        .any(|item| item.key == "attributes[1].identifier"));
    assert!(error
        .errors
        .iter()
        .any(|item| item.key == "attributes[1].data_type"));
    assert!(use_case.get_by_identifier("invalid_schema").await.is_err());
}

#[tokio::test]
async fn required_fields_are_enforced_for_create_and_explicit_null_updates() {
    let repository = test_entity_repository().await;
    let use_case = EntityUseCase::new(repository);
    let entity = use_case
        .create(StorableEntity {
            name: "Required Fields".to_string(),
            identifier: "required_fields".to_string(),
            logged_in_user_email: "admin@example.com".to_string(),
            attributes: vec![StorableEntityAttribute {
                name: "Title".to_string(),
                identifier: "title".to_string(),
                data_type: "string".to_string(),
                field_type: "text".to_string(),
                is_required: true,
                config: serde_json::json!({}),
            }],
        })
        .await
        .expect("entity with required field should be created");

    let missing_required = use_case
        .create_entity_record(
            &entity.identifier,
            serde_json::Map::new(),
            "author@example.com",
        )
        .await;
    assert!(matches!(missing_required, Err(Error::BadRequest(_))));

    let mut record = serde_json::Map::new();
    record.insert(
        "title".to_string(),
        serde_json::Value::String("A title".to_string()),
    );
    let created = use_case
        .create_entity_record(&entity.identifier, record, "author@example.com")
        .await
        .expect("record with required value should be created");
    let record_id = created["id"]
        .as_str()
        .expect("created record should have an id")
        .split(':')
        .next_back()
        .expect("record id should have a key")
        .to_string();

    let mut null_update = serde_json::Map::new();
    null_update.insert("title".to_string(), serde_json::Value::Null);
    let update = use_case
        .update_entity_record(
            &entity.identifier,
            &record_id,
            null_update,
            "author@example.com",
        )
        .await;
    assert!(matches!(update, Err(Error::BadRequest(_))));
}
