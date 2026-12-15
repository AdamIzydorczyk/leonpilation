#!/usr/bin/env bash
# Single verification entrypoint for developers, AI agents, local git hooks,
# and GitHub Actions CI.
#
#   scripts/verify.sh --fast  (default; local pre-commit gate, ~3-5s)
#     fmt + arch-check + size ratchet + clippy lint + fast format tests
#
#   scripts/verify.sh --ena   (targeted ENA.03 gate)
#     --fast + ENA.03 regression tests
#
#   scripts/verify.sh --full  (enforced on GitHub CI for every push & PR)
#     fmt + arch-check + size ratchet + refs-check + clippy lint + full test suite
set -euo pipefail
cd "$(dirname "$0")/.."

MODE="${1:---fast}"
case "$MODE" in
    --fast|--ena|--full) ;;
    *)
        echo "usage: $0 [--fast|--ena|--full]" >&2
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
    --ena)
        step "cargo test-fast + cargo test-ena"
        cargo test-fast
        cargo test-ena
        ;;
    --full)
        step "cargo test-full"
        cargo test-full
        ;;
esac

echo "verify ($MODE): PASS"
