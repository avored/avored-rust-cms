#!/usr/bin/env bash
set -euo pipefail

# Token-efficient CLI wrapper for Antigravity, GitHub Copilot, and local devs.
# Suppresses noisy progress logs on success and formats errors concisely on failure.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

MAX_LINES=50
VERBOSE=0

usage() {
  cat <<'EOF'
Usage: ./scripts/dev.sh [--verbose] <command> [args...]

Commands:
  typecheck               Run TypeScript type check (tsc --noEmit)
  js-build                Build frontend JS bundle (npm run build)
  fmt                     Format Rust workspace (cargo fmt)
  check [target]          Run quiet short-format cargo check:
                            all (default: fmt-check + web + wasm + api)
                            web | ssr | wasm | api | core
  build [target]          Run quiet short-format cargo build:
                            all (default) | web | wasm | api | core | leptos
  run [target] [-- args]  Run server quietly (default: api -> cargo run -p avored-api)
  verify [--skip-js]      Run typecheck + check all + js-build in one command
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --verbose|-v)
      VERBOSE=1
      shift
      ;;
    --help|-h)
      usage
      exit 0
      ;;
    *)
      break
      ;;
  esac
done

if [[ $# -lt 1 ]]; then
  usage
  exit 2
fi

CMD="$1"
shift

run_compact() {
  local label="$1"
  shift

  if [[ "$VERBOSE" -eq 1 ]]; then
    "$@"
    echo "OK: $label"
    return 0
  fi

  local tmp_log
  tmp_log="$(mktemp)"

  local status=0
  "$@" >"$tmp_log" 2>&1 || status=$?

  if [[ $status -eq 0 ]]; then
    rm -f "$tmp_log"
    echo "OK: $label"
    return 0
  fi

  echo "FAIL ($status): $label"
  local filtered
  filtered="$(grep -v -E '^(Blocking waiting for file lock| *Compiling | *Checking | *Finished | *Updating | *Downloading | *Downloaded )' "$tmp_log" || true)"
  if [[ -z "$filtered" ]]; then
    filtered="$(cat "$tmp_log")"
  fi
  rm -f "$tmp_log"

  local total_lines
  total_lines="$(printf '%s\n' "$filtered" | wc -l | tr -d ' ')"
  printf '%s\n' "$filtered" | head -n "$MAX_LINES"
  if [[ "$total_lines" -gt "$MAX_LINES" ]]; then
    echo "... ($((total_lines - MAX_LINES)) more lines omitted; run with --verbose to see all)"
  fi
  return "$status"
}

run_typecheck() {
  if [[ -x "./node_modules/.bin/tsc" ]]; then
    run_compact "typecheck (tsc --noEmit)" ./node_modules/.bin/tsc --noEmit
  else
    run_compact "typecheck (npx tsc --noEmit)" npx tsc --noEmit
  fi
}

run_js_build() {
  if [[ "$VERBOSE" -eq 1 ]]; then
    npm run build
    return 0
  fi

  local tmp_log
  tmp_log="$(mktemp)"

  local status=0
  npm run build >"$tmp_log" 2>&1 || status=$?

  if [[ $status -eq 0 ]]; then
    local bundle_line
    bundle_line="$(grep -E 'assets/|built in' "$tmp_log" | tail -n 2 | tr '\n' ' ' | sed 's/[[:space:]]\+/ /g; s/^ //; s/ $//')"
    rm -f "$tmp_log"
    if [[ -n "$bundle_line" ]]; then
      echo "OK: js-build ($bundle_line)"
    else
      echo "OK: js-build"
    fi
    return 0
  fi

  echo "FAIL ($status): js-build"
  head -n "$MAX_LINES" "$tmp_log"
  rm -f "$tmp_log"
  return "$status"
}

run_check_target() {
  local target="${1:-all}"
  case "$target" in
    all)
      run_compact "cargo fmt --check" cargo fmt -- --check
      run_compact "cargo check avored-web (ssr)" cargo check --quiet -p avored-web --message-format=short
      run_compact "cargo check avored-web (wasm32)" cargo check --quiet -p avored-web --features hydrate --target wasm32-unknown-unknown --message-format=short
      run_compact "cargo check avored-api" cargo check --quiet -p avored-api --message-format=short
      ;;
    web|ssr)
      run_compact "cargo check avored-web (ssr)" cargo check --quiet -p avored-web --message-format=short
      ;;
    wasm|hydrate)
      run_compact "cargo check avored-web (wasm32)" cargo check --quiet -p avored-web --features hydrate --target wasm32-unknown-unknown --message-format=short
      ;;
    api)
      run_compact "cargo check avored-api" cargo check --quiet -p avored-api --message-format=short
      ;;
    core)
      run_compact "cargo check avored-core" cargo check --quiet -p avored-core --message-format=short
      ;;
    *)
      echo "Unknown check target: $target (expected: all, web, ssr, wasm, api, core)" >&2
      return 2
      ;;
  esac
}

run_build_target() {
  local target="${1:-all}"
  case "$target" in
    all)
      run_compact "cargo build (workspace)" cargo build --quiet --message-format=short
      ;;
    web|ssr)
      run_compact "cargo build avored-web (ssr)" cargo build --quiet -p avored-web --message-format=short
      ;;
    wasm|hydrate)
      run_compact "cargo build avored-web (wasm32)" cargo build --quiet -p avored-web --features hydrate --target wasm32-unknown-unknown --message-format=short
      ;;
    api)
      run_compact "cargo build avored-api" cargo build --quiet -p avored-api --message-format=short
      ;;
    core)
      run_compact "cargo build avored-core" cargo build --quiet -p avored-core --message-format=short
      ;;
    leptos)
      run_compact "cargo leptos build" cargo leptos build --project avored-rust-cms
      ;;
    *)
      echo "Unknown build target: $target (expected: all, web, ssr, wasm, api, core, leptos)" >&2
      return 2
      ;;
  esac
}

run_app() {
  local target="${1:-api}"
  if [[ $# -gt 0 ]]; then
    shift
  fi
  if [[ "${1:-}" == "--" ]]; then
    shift
  fi

  case "$target" in
    api)
      exec cargo run --quiet -p avored-api -- "$@"
      ;;
    dev)
      exec npm run dev -- "$@"
      ;;
    *)
      echo "Unknown run target: $target (expected: api, dev)" >&2
      return 2
      ;;
  esac
}

case "$CMD" in
  typecheck|tc)
    run_typecheck
    ;;
  js-build|build-js)
    run_js_build
    ;;
  fmt)
    run_compact "cargo fmt" cargo fmt
    ;;
  check)
    run_check_target "${1:-all}"
    ;;
  build)
    run_build_target "${1:-all}"
    ;;
  run)
    run_app "$@"
    ;;
  verify)
    SKIP_JS=0
    if [[ "${1:-}" == "--skip-js" ]]; then
      SKIP_JS=1
    fi
    run_typecheck
    run_check_target all
    if [[ "$SKIP_JS" -eq 0 ]]; then
      run_js_build
    fi
    ;;
  *)
    echo "Unknown command: $CMD" >&2
    usage
    exit 2
    ;;
esac
