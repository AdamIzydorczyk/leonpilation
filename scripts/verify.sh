#!/usr/bin/env bash
# Single verification entrypoint for developers, AI agents, local git hooks,
# and GitHub Actions CI.
#
#   scripts/verify.sh --fast          (default; local pre-commit gate, ~3-5s)
#     fmt + arch-check + size ratchet + clippy lint + fast format tests
#
#   scripts/verify.sh --sim [filter]  (targeted engine simulation gate)
#     --fast + ll_game unit tests (optionally narrowed by a test filter)
#
#   scripts/verify.sh --full          (enforced on GitHub CI for every push & PR)
#     fmt + arch-check + size ratchet + refs-check + clippy lint + full test suite
set -euo pipefail
cd "$(dirname "$0")/.."

MODE="${1:---fast}"
FILTER="${2:-}"
case "$MODE" in
    --fast|--sim|--full) ;;
    *)
        echo "usage: $0 [--fast|--sim [filter]|--full]" >&2
        exit 2
        ;;
esac

step() {
    echo "==> $1"
}

step "cargo fmt --all --check"
cargo fmt --all --check

step "scripts/arch-check.sh"
bash scripts/arch-check.sh

step "scripts/size.sh check"
bash scripts/size.sh check

if [ "$MODE" = "--full" ]; then
    step "scripts/refs-check.sh"
    bash scripts/refs-check.sh
fi

step "cargo lint"
cargo lint

case "$MODE" in
    --fast)
        step "cargo test-fast"
        cargo test-fast
        ;;
    --sim)
        step "cargo test-fast + cargo test-sim${FILTER:+ $FILTER}"
        cargo test-fast
        if [ -n "$FILTER" ]; then
            cargo test-sim "$FILTER"
        else
            cargo test-sim
        fi
        ;;
    --full)
        step "cargo test-full"
        cargo test-full
        ;;
esac

echo "verify ($MODE${FILTER:+ $FILTER}): PASS"
