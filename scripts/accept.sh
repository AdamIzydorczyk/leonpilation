#!/usr/bin/env bash
# Per-level accept recipes (docs/archive/REFACTOR-PLAN.md P6), the
# codified form of the ROADMAP's bar for v0.3+: "Accept per level:
# cook clean (no unknown-record fallbacks), a `--script` route through
# it, window-verified feel."
#
#   scripts/accept.sh record [slug…]  — run everything, write the anchors
#   scripts/accept.sh check   [slug…]  — re-run and diff against them
#
# With no slugs, every recipe in scripts/recipes/ is in play. A recipe
# is data (scripts/recipes/<slug>.sh): the level's cook key, its
# scripted routes (run through the same anchor mechanism and anchor
# files as golden.sh — one set of pinned words; a route may name
# '$COOKED_BUNDLE', the bundle this harness cooked for the level, and
# the harness substitutes it literally), and the feel line,
# which the harness can only remind: "window-verified feel" is a human
# judgement and stays one.
#
# The cook step runs into a temp dir — a recipe checks the COOK, it
# does not stage bundles. The reference tree is the one the cook
# recipe names ($LL_CD, default below); without it the cook step
# announces its skip, the suite's convention.
set -euo pipefail
cd "$(dirname "$0")/.."

# shellcheck source=anchor.sh
source "$(dirname "$0")/anchor.sh"

MODE="${1:-}"; shift || true
case "$MODE" in record|check) ;; *) echo "usage: $0 record|check [slug…]" >&2; exit 2 ;; esac

LL_CD="${LL_CD:-/home/aizy/Projects/LL_RECOMPILE/LL_CD}"
COOK="target/debug/ll-cook"

# Build once, outside the runs' timeouts, as golden.sh does.
cargo build -p ll_game -q
cargo build -p ll_cook -q

if [ "$#" -gt 0 ]; then
    recipes=("$@")
else
    recipes=()
    for f in scripts/recipes/*.sh; do
        [ -e "$f" ] && recipes+=("$(basename "$f" .sh)")
    done
fi
[ "${#recipes[@]}" -gt 0 ] || { echo "no recipes under scripts/recipes/" >&2; exit 1; }

# cook_clean LEVEL — the clean-cook half of the bar: the cook runs, and
# no unknown-record fallback is heard. With RUST_LOG=warn every line
# the cook emits at that level is a record it looked for and did not
# find (no film, no walls, no sounds, no music) — that is exactly the
# phrase the ROADMAP forbids. On success the cooked bundle stays at
# $COOKED_BUNDLE for a recipe whose routes run against it (a level not
# in the catalog has no other home); `needs_bundle=1` marks those
# recipes, and their routes skip, announced, when no tree means no cook.
WORK=""
COOKED_BUNDLE=""
cook_clean() {
    local level="$1"
    if [ ! -d "$LL_CD" ]; then
        echo "skip clean-cook $level: no reference tree at $LL_CD"
        return 0
    fi
    local raw
    WORK="$(mktemp -d)"
    raw="$(RUST_LOG=warn timeout 300 "$COOK" cook \
        --data data --reference "$LL_CD" --out "$WORK" --level "$level" 2>&1 || true)"
    local warnings
    warnings="$(printf '%s\n' "$raw" | grep -E '^\[' || true)"
    if [ -n "$warnings" ]; then
        echo "FAIL: cooking $level fell back on records it did not find:" >&2
        printf '%s\n' "$warnings" >&2
        exit 1
    fi
    printf '%s\n' "$raw" | grep -q '^cooked ' || {
        echo "FAIL: the cook for $level did not finish:" >&2
        printf '%s\n' "$raw" >&2; exit 1; }
    # The cook's own slug rule, applied to the level name ONLY
    # (lower, dots to dashes) — not to the path around it.
    local slug="${level,,}"
    slug="${slug//./-}"
    COOKED_BUNDLE="$WORK/$slug"
    echo "clean cook: $level"
}

for slug in "${recipes[@]}"; do
    recipe="scripts/recipes/$slug.sh"
    [ -e "$recipe" ] || { echo "no recipe: $recipe" >&2; exit 1; }
    # The recipe is plain data; nothing carries over from the last
    # one — a recipe that names no shot routes must not run the
    # previous level's under its own name.
    needs_bundle=0
    COOKED_BUNDLE=""
    cook_level=""
    feel_cmd=""
    log_routes=()
    shot_routes=()
    # shellcheck disable=SC1090
    source "$recipe"
    echo "== accept ${slug} =="
    cook_clean "$cook_level"
    if [ "$needs_bundle" = 1 ] && [ -z "$COOKED_BUNDLE" ]; then
        echo "skip routes for $slug: they run against the cooked bundle, and no tree means no cook"
    else
        for route in "${log_routes[@]}"; do
            name="${route%%|*}"; args="${route#*|}"
            # A recipe names the cooked bundle as $COOKED_BUNDLE in
            # single quotes; the harness substitutes it (one step,
            # spelled out — not a second round of shell expansion).
            args="${args//'$COOKED_BUNDLE'/$COOKED_BUNDLE}"
            # Arguments carry no quoted spaces: the scenario DSL and the
            # flags all fit single words (a recipe needing more splits
            # words with the harness, not with quoting).
            # shellcheck disable=SC2086
            anchor_log "$name" $args
        done
        for shot in "${shot_routes[@]}"; do
            name="${shot%%|*}"; args="${shot#*|}"
            args="${args//'$COOKED_BUNDLE'/$COOKED_BUNDLE}"
            tmp="$(mktemp -d)"
            # shellcheck disable=SC2086
            anchor_shot "$name" "$tmp/$name.png" $args
            rm -rf "$tmp"
        done
    fi
    echo "window-verified feel stays human: $feel_cmd"
    [ -n "$WORK" ] && rm -rf "$WORK"
    WORK=""
done

echo "all accept recipes ${MODE}d"
