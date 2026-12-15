#!/usr/bin/env bash
# Enable the repository's local git hooks (.githooks/pre-commit + commit-msg).
set -euo pipefail
cd "$(dirname "$0")/.."
chmod +x .githooks/commit-msg .githooks/pre-commit scripts/arch-check.sh scripts/verify.sh
git config core.hooksPath .githooks
echo "git hooks enabled via core.hooksPath=.githooks (pre-commit runs scripts/verify.sh --fast)"
