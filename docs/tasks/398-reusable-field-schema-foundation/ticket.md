
# #398: [NP-001] [Feature]: Add reusable field schema foundation for entity forms

> **Issue Metadata**
> - **URL:** [https://github.com/avored/avored-rust-cms/issues/398](https://github.com/avored/avored-rust-cms/issues/398)
> - **Type:** `features`
> - **State:** `OPEN`
> - **Author:** @indpurvesh
> - **Assignees:** @indpurvesh
> - **Labels:** None
> - **Created:** 2026-11-13T08:33:34Z
> - **Updated:** 2026-12-09T09:58:44Z

---

## Description

**Priority**: High  
**Phase**: Next Phase — Content Model Foundation  
**Dependencies**: None

---

### 📝 User Story
As a CMS administrator,  
I want reusable, validated field definitions for entities,  
So that content forms can support multiple field types consistently.

### 🎯 Scope & Requirements
- [ ] Define a field-definition model with stable ID, name, label, type, required flag, and validation/configuration metadata.
- [ ] Persist field definitions with the entity or content-model configuration using the repository's existing persistence patterns.
- [ ] Validate field names, duplicate definitions, and type-specific configuration on create and update.
- [ ] Expose the field definitions through the existing admin API patterns.
- [ ] Preserve compatibility with existing entities and records that have no new field definitions.

### ✅ Acceptance Criteria
- [ ] **Given** a valid field definition, **When** an administrator saves it, **Then** it is persisted and returned by the admin API.
- [ ] **Given** a malformed or duplicate definition, **When** it is submitted, **Then** the API returns a structured validation error and does not persist it.
- [ ] **Given** existing entity data, **When** the schema support is deployed, **Then** existing records remain readable and editable.

### 🛠️ Technical Context / Notes
* **Backend / API**: Follow existing Axum request, response, and validation conventions.
* **Frontend**: Keep the schema representation consumable by the Leptos admin form builder.
* **Database / Data model**: Reuse the current entity configuration persistence model where suitable; avoid introducing a parallel schema store without need.

### 📋 Task Checklist
- [ ] Define and validate the field-definition model
- [ ] Add persistence and API support
- [ ] Preserve compatibility with existing entities
- [ ] Add focused unit and API tests
