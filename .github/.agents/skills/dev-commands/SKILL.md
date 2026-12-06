---
name: dev-commands
description: >-
  Token-efficient build, typecheck, format, cargo check, cargo build, and cargo run
  wrapper for Antigravity and GitHub Copilot. Use this skill whenever checking,
  typechecking, building JS/Rust, formatting, or running the app so terminal output
  stays concise and consumes fewer tokens.
---

# Token-Efficient Dev Commands

Use `./scripts/dev.sh` instead of raw `cargo` / `npm` / `tsc` commands so passing
checks emit a single `OK:` line and failures use `--message-format=short` capped
at 50 lines.

## Commands

| Task | Command | Notes |
|---|---|---|
| Full verify (TS + fmt + SSR + WASM + API + JS) | `./scripts/dev.sh verify` | Single command for all checks. Pass `--skip-js` if JS assets weren't touched. |
| TypeScript type check | `./scripts/dev.sh typecheck` | Runs `tsc --noEmit` (`npm run typecheck`). |
| Frontend JS bundle | `./scripts/dev.sh js-build` | Runs `npm run build` (on macOS sandboxed shells, run with `BypassSandbox: true` if `SecItemCopyMatching` fails). |
| Rust checks (all targets + fmt) | `./scripts/dev.sh check` | Runs `cargo fmt --check` + SSR `avored-web` + WASM `avored-web` + `avored-api`. |
| Targeted Rust check | `./scripts/dev.sh check <target>` | Targets: `web`, `wasm`, `api`, `core`. |
| Rust build | `./scripts/dev.sh build [target]` | Targets: `all` (default), `web`, `wasm`, `api`, `core`, `leptos`. |
| Format Rust workspace | `./scripts/dev.sh fmt` | Runs `cargo fmt`. |
| Run app | `./scripts/dev.sh run [api\|dev]` | Starts `cargo run --quiet -p avored-api` or `npm run dev`. |

## Rules for Agents (Antigravity & Copilot)

1. **Prefer one `./scripts/dev.sh verify` (or `verify --skip-js`) call** after edits rather than running multiple separate `cargo check` / `tsc` commands across turns.
2. **Never pass `--verbose` first** — only re-run with `./scripts/dev.sh --verbose <cmd>` if the capped 50-line failure output truncated needed context.
3. **Use targeted checks** (`./scripts/dev.sh check api` or `./scripts/dev.sh check wasm`) during tight edit loops, then run `./scripts/dev.sh verify` once at the end.
