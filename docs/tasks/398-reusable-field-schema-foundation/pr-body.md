## Summary

- Extend existing entity attributes into persistent field schemas with required flags and JSON configuration.
- Validate field names, per-entity duplicates, supported type combinations, and select options on create and update.
- Include metadata in admin responses and Leptos forms; enforce required fields and configured select options for records.
- Preserve defaults for older entity definitions and make attribute identifiers unique per entity.

## Acceptance criteria

- [x] Valid field definitions are persisted and returned by the admin API.
- [x] Malformed or duplicate definitions return structured validation errors before persistence.
- [x] Existing entities and records remain readable and editable with default metadata.
- [x] Focused unit and API/persistence tests cover validation, round trips, and compatibility defaults.

## Validation

- `./.github/dev.sh verify --skip-js` — passed.
- `cargo test -p avored-core` — passed (20 tests).
- `cargo test -p avored-api --test entity_schema_integration_test` — passed (3 tests).
- Existing entity create/update/fetch integration tests — passed (15 tests).
- `cargo test -p avored-api` — currently fails in two log-cleanup tests in the untouched `infrastructure/logging.rs`; all feature-focused tests pass.

## What remains

- The API-wide test run remains blocked by the two log-cleanup test failures described above.

## Assumptions

- Existing attribute IDs are stable field IDs; `identifier` is the machine name and `name` is the display label.
- Configuration is an extensible JSON object. The initial typed config is select options; no additional validation keywords were specified.
- Required values must be present and non-empty for string fields on create; partial updates may omit required fields but cannot clear them.

Closes #398
