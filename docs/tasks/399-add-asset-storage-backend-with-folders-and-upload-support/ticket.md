# #399: [NP-002] [Feature]: Add asset storage backend with folders and upload support

> **Issue Metadata**
> - **URL:** [https://github.com/avored/avored-rust-cms/issues/399](https://github.com/avored/avored-rust-cms/issues/399)
> - **Type:** `features`
> - **State:** `OPEN`
> - **Author:** @indpurvesh
> - **Assignees:** None
> - **Labels:** None
> - **Created:** 2026-11-13T08:33:35Z
> - **Updated:** 2026-11-13T08:33:35Z

---

## Description

**Priority**: High  
**Phase**: Next Phase — Asset Foundation  
**Dependencies**: None

---

### 📝 User Story
As a content editor,  
I want to upload files and organize them into folders,  
So that assets can be managed and reused across content.

### 🎯 Scope & Requirements
- [ ] Define asset metadata including stable ID, original filename, storage key, MIME type, size, folder, and creation time.
- [ ] Support folder listing and creation, with a documented policy for nesting.
- [ ] Add an authenticated upload endpoint with configurable storage location and size/type validation.
- [ ] Store files using generated storage keys rather than trusting client-provided paths or filenames.
- [ ] Add API operations to list, retrieve, and delete assets and folders, with appropriate authorization.
- [ ] Ensure failed uploads do not leave orphaned metadata or partially written files.

### ✅ Acceptance Criteria
- [ ] **Given** an authenticated user uploads an allowed file, **When** the upload succeeds, **Then** the file and its metadata are available through the asset API.
- [ ] **Given** an unsupported or oversized upload, **When** it is submitted, **Then** the API returns a clear validation error and no asset is recorded.
- [ ] **Given** a folder, **When** an asset is uploaded to it, **Then** the asset is listed under that folder.
- [ ] **Given** a client-supplied filename containing path separators, **When** it is uploaded, **Then** storage remains confined to the configured asset location.

### 🛠️ Technical Context / Notes
* **Backend / API**: Use Axum multipart handling and the project's existing auth/error conventions.
* **Storage**: Keep storage location configurable and isolate storage implementation so local filesystem storage can be replaced later.
* **Database / Data model**: Persist metadata and folder relations; do not store raw file bytes in the metadata record.
* **Security**: Validate authorization, size, MIME/type policy, and generated storage paths.

### 📋 Task Checklist
- [ ] Define asset/folder models and persistence
- [ ] Implement authenticated upload and asset-management endpoints
- [ ] Add validation and cleanup behavior for failed uploads/deletes
- [ ] Add unit and integration tests for valid and rejected requests
