# Specification: Asset storage backend with folders and upload support

## Goal

Provide authenticated asset and folder management APIs backed by filesystem
storage and SurrealDB metadata, with nested folders, safe generated storage keys,
and configurable upload rules.

## Acceptance criteria

- [ ] Define asset metadata including stable ID, original filename, storage key,
      MIME type, size, folder, and creation time.
- [ ] Support folder listing and creation, with a documented policy for nesting.
- [ ] Add an authenticated upload endpoint with configurable storage location and
      size/type validation.
- [ ] Store files using generated storage keys rather than trusting
      client-provided paths or filenames.
- [ ] Add API operations to list, retrieve, and delete assets and folders, with
      appropriate authorization.
- [ ] Ensure failed uploads do not leave orphaned metadata or partially written
      files.
- [ ] Given a valid authenticated upload, return persisted metadata and make the
      file available through the authenticated asset API.
- [ ] Reject unsupported or oversized uploads without recording an asset.
- [ ] List assets in their selected folders.
- [ ] Keep storage confined to the configured asset location when filenames
      contain path separators.

## Implementation plan

1. Add asset and folder domain models, repository contracts, commands, and use
   cases in `avored-core`.
2. Add SurrealDB metadata tables and persistence operations for assets and
   nested folders.
3. Add a filesystem storage adapter using an environment-configured root
   directory, opaque generated storage keys, temporary writes, and cleanup when
   upload or metadata persistence fails.
4. Wire storage and asset use cases into `AppState`; add authenticated admin
   routes and handlers for multipart upload, metadata/file retrieval, listing,
   and deletion of assets and folders.
5. Add asset upload settings to the existing settings API and admin settings
   page, including MIME allowlist and maximum file size.
6. Add focused integration tests covering authenticated CRUD, valid and
   rejected uploads, folder nesting, path traversal attempts, and cleanup.
7. Document the asset storage directory and upload settings in the README.

## Validation commands

- `cargo test -p avored-api --test asset_management_integration_test`
- `./.github/dev.sh verify --skip-js`
- `git diff --check`

## Assumptions

- The maximum upload size defaults to 50 MiB per file and is configurable from
  1 through 50 MiB through the existing asset system settings.
- The MIME allowlist is configurable through system settings and defaults to
  `image/*,application/pdf,audio/*,video/*,text/plain`. Validation checks the
  multipart-declared MIME type; content sniffing is outside this ticket's scope.
- Folders are nested by parent ID. Folder names are single path segments;
  traversal components and separators are rejected. A folder cannot be deleted
  while it contains child folders or assets.
- The storage root is configured by `AVORED_ASSET_STORAGE_DIR`, defaulting to
  `data/uploads`. Files are served only through authenticated API handlers, not
  by exposing the storage directory as a static directory.
- Asset API routes are admin JWT protected, consistent with the existing admin
  API. Failed uploads clean up both temporary files and any finalized file if
  metadata persistence fails.
