# Specification

## Goal

Extend the existing entity attribute definitions into reusable, validated field schemas, persist the added metadata with the existing attribute records, and return a backward-compatible representation through the admin API and Leptos entity form types.

## Acceptance criteria

- [ ] A field definition has a stable persisted ID, machine name, display label, data/field type, required flag, and configuration metadata.
- [ ] Field definitions are stored with their entity using the existing `attributes` persistence model.
- [ ] Create and update reject missing labels/names, malformed or duplicate field names, unsupported or incompatible types, and malformed configuration with structured validation errors and no writes.
- [ ] Admin entity responses include the field schema metadata.
- [ ] Existing entities and records without the new metadata remain readable and editable.
- [ ] Focused unit and API/persistence tests cover valid definitions, invalid/duplicate definitions, metadata round trips, and compatibility defaults.

## Implementation plan

1. Extend the core attribute models and create/update commands with an optional-required flag and JSON configuration object, preserving the existing `id`, `identifier`, and `name` semantics.
2. Add field-definition validation to entity create/update validation, including identifier format/uniqueness within the submitted entity and supported data/field type combinations.
3. Persist and load metadata in `attributes`, with migration defaults and model fallbacks for existing records; make the identifier uniqueness index scoped to an entity.
4. Include the metadata in admin API responses and in the Leptos entity attribute payload/response types; expose the required flag in the existing attribute editor.
5. Enforce required fields on dynamic record creation and prevent explicit null values for required fields on update.
6. Add focused validation and persistence/API integration tests.

## Files to change or add

- `crates/avored-core/src/core/domain/entities/entity.rs`
- `crates/avored-core/src/core/domain/entities/attribute.rs`
- `crates/avored-core/src/core/application/dtos/entity_dto.rs`
- `crates/avored-core/src/core/application/use_cases/entity_use_case.rs`
- `crates/avored-api/src/infrastructure/persistence/entity_repository.rs`
- `crates/avored-api/src/infrastructure/migrations/db_init.rs`
- `crates/avored-api/tests/entity_schema_integration_test.rs`
- `crates/avored-web/src/interfaces/web/pages/admin/entity/entity_types.rs`
- `crates/avored-web/src/interfaces/web/pages/admin/entity/components/attribute_modal.rs`
- `crates/avored-web/src/interfaces/web/pages/admin/entity/entity_create_page.rs`
- `crates/avored-web/src/interfaces/web/pages/admin/entity/entity_edit_page.rs`
- `crates/avored-web/src/interfaces/web/components/collection_record_fields.rs`
- `resources/locales/en.json`
- `resources/locales/fr.json`

## Validation commands

- `./.github/dev.sh check api`
- `cargo test -p avored-core core::application::dtos::entity_dto::tests`
- `cargo test -p avored-api --test entity_schema_integration_test`
- `./.github/dev.sh verify --skip-js`

## Assumptions

- The existing attribute record ID is the stable field-definition ID; `identifier` is the machine name and `name` is its display label. No parallel schema table or redundant `label` column is needed.
- `is_required` defaults to `false` and configuration defaults to an empty JSON object for old records and older clients.
- Configuration is represented as a JSON object. The initial validation checks object shape, supported data-type/field-type compatibility, and any supplied select options; it does not define application-specific validation keywords that the ticket leaves unspecified.
- Required fields must be present and non-null when creating records; partial updates may omit them but may not explicitly clear them to null.
