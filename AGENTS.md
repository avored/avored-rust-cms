# Workspace Agent Guidelines (Antigravity & GitHub Copilot)

- **Use the token-efficient dev runner (`./.github/dev.sh`)** instead of verbose raw `cargo check`, `cargo build`, `cargo run`, `tsc --noEmit`, or `npm run build` commands:
  - `./.github/dev.sh verify` — runs `typecheck`, `cargo fmt --check`, `cargo check` (SSR + `wasm32` + `avored-api`), and `npm run build` in one call.
  - `./.github/dev.sh verify --skip-js` — same without JS bundle rebuild (useful when only Rust changed).
  - `./.github/dev.sh typecheck` — `tsc --noEmit` (or `npm run typecheck`).
  - `./.github/dev.sh check [all|web|wasm|api|core]` — quiet `cargo check --message-format=short`.
  - `./.github/dev.sh build [all|web|wasm|api|core|leptos]` — quiet `cargo build --message-format=short`.
  - `./.github/dev.sh js-build` — compact `npm run build`.
  - `./.github/dev.sh run [api|dev]` — quiet `cargo run -p avored-api` or `npm run dev`.
- Only pass `--verbose` if a failure was truncated beyond 50 lines.
- Skill details: `.github/skills/dev-commands/SKILL.md`.
