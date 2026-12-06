# Workspace Agent Guidelines (Antigravity & GitHub Copilot)

- **Use the token-efficient dev runner (`./scripts/dev.sh`)** instead of verbose raw `cargo check`, `cargo build`, `cargo run`, `tsc --noEmit`, or `npm run build` commands:
  - `./scripts/dev.sh verify` — runs `typecheck`, `cargo fmt --check`, `cargo check` (SSR + `wasm32` + `avored-api`), and `npm run build` in one call.
  - `./scripts/dev.sh verify --skip-js` — same without JS bundle rebuild (useful when only Rust changed).
  - `./scripts/dev.sh typecheck` — `tsc --noEmit` (or `npm run typecheck`).
  - `./scripts/dev.sh check [all|web|wasm|api|core]` — quiet `cargo check --message-format=short`.
  - `./scripts/dev.sh build [all|web|wasm|api|core|leptos]` — quiet `cargo build --message-format=short`.
  - `./scripts/dev.sh js-build` — compact `npm run build`.
  - `./scripts/dev.sh run [api|dev]` — quiet `cargo run -p avored-api` or `npm run dev`.
- Only pass `--verbose` if a failure was truncated beyond 50 lines.
- Skill details: `.agents/skills/dev-commands/SKILL.md`.
