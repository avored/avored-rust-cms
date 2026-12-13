## Summary

- Add JWT-protected asset and nested-folder APIs backed by SurrealDB metadata
  and filesystem storage outside static web directories.
- Store uploads under generated UUID keys, enforce configured MIME and size
  policies, and clean up stored files when metadata persistence fails.
- Add asset upload settings to the system settings API and admin UI, with
  defaults for 50 MiB and `image/*,application/pdf,audio/*,video/*,text/plain`.
- Document the storage directory and nested-folder deletion policy.

## Acceptance criteria

- [x] Define persisted asset metadata and nested folder records.
- [x] Support folder listing, creation, retrieval, and deletion; prevent deleting
      non-empty folders.
- [x] Add authenticated upload with configurable storage location, MIME policy,
      and maximum size.
- [x] Use generated storage keys and sanitize client filenames.
- [x] Add authenticated asset listing, metadata/file retrieval, and deletion.
- [x] Clean temporary files on storage failures and remove stored files when
      metadata persistence fails.
- [x] Validate successful uploads, rejected file types and sizes, nested folder
      behavior, and traversal-like filenames with integration tests.

## Validation

- `cargo test -p avored-api --tests` — passed.
- `cargo test -p avored-core --lib error::tests::payload_too_large_returns_413_with_a_message` — passed.
- `./.github/dev.sh verify --skip-js` — passed (typecheck, formatting, SSR,
  WASM, and API checks).
- `git diff --check -- . ':(exclude)docs/tasks/399-add-asset-storage-backend-with-folders-and-upload-support/ticket.md'` — passed; the downloaded ticket retains source Markdown hard breaks.

## What remains

- Nothing known for this ticket.

## Assumptions

- MIME validation checks multipart-declared values against the configurable
  allowlist; content sniffing is not included.
- Nested folders are represented with parent IDs and safe single-segment names.
- Asset files are served only through authenticated API endpoints.

Closes #399
