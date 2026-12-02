#!/usr/bin/env bash
# Per-level accept recipes (docs/archive/REFACTOR-PLAN.md P6), the
# codified form of the roadmap's bar for v0.3+ (docs/roadmap/v0.3-0.9.md):
# "Accept per level:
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
# does not stage bundles. Its inputs follow the harness's one order
# (§Input roots in docs/testing-and-harness.md): the level's records from
# data/original/, which this repository carries; the CD's containers from
# the local copy under data/ or, on a clone, from the tree named by
# $LL_CD; and $LL_CD for the films too, which ride a bundle verbatim.
# No path of another checkout is written into this file. A gap is said:
# no containers anywhere skips the cook leg, and no disc named lets the
# cook's own film warn stand — see cook_clean below.
set -euo pipefail
cd "$(dirname "$0")/.."

# shellcheck source=anchor.sh
source "$(dirname "$0")/anchor.sh"

MODE="${1:-}"; shift || true
case "$MODE" in record|check) ;; *) echo "usage: $0 record|check [slug…]" >&2; exit 2 ;; esac

LL_CD="${LL_CD:-}"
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

# The CD's own containers (ETAPY, ANIMACJE, SOUND), in the one order the
# harness is honest about (§Input roots in docs/testing-and-harness.md):
# the local copy under data/, else the disc named by $LL_CD. A clone has
# no data/ — the originals are gitignored there and their hashes are in
# docs/provenance.md — so on a clone the disc is the only answer, and no
# answer is said out loud, never guessed at.
data_root() {
    if [ -e data/ETAPY ]; then
        printf '%s\n' data
        return 0
    fi
    if [ -n "$LL_CD" ] && [ -e "$LL_CD/LEO/ETAPY" ]; then
        printf '%s\n' "$LL_CD/LEO"
        return 0
    fi
    return 1
}

# cook_clean LEVEL — the clean-cook half of the bar: the cook runs, and
# no unknown-record fallback is heard. With RUST_LOG=warn every line
# the cook emits at that level is a record it looked for and did not
# find (no film, no walls, no sounds, no music) — that is exactly the
# phrase the roadmap forbids. On success the cooked bundle stays at
# $COOKED_BUNDLE for a recipe whose routes run against it (a level not
# in the catalog has no other home); `needs_bundle=1` marks those
# recipes, and their routes skip, announced, when there is no cook.
#
# Two gaps a run may have, and each is said, never passed over:
#
#  * no CD containers anywhere — the cook cannot run at all. This is the
#    state of a fresh clone with no disc named: the leg announces its
#    skip (the harness's standing rule for an input that is not there)
#    and the rest of the recipe still runs against the shipped bundle.
#  * no disc named — the films. A level's films are the single input
#    this repository does not carry as an input (they ride bundles
#    verbatim from the disc's .IS files, per docs/asset-pipeline.md), so
#    the cook's two `carries no film` warns are allowed, and the line
#    below says it too.
#
# Any other warn, and a cook that does not finish, still fails the bar.
WORK=""
COOKED_BUNDLE=""
cook_clean() {
    local level="$1"
    local cd_dir
    if ! cd_dir="$(data_root)"; then
        echo "skip clean-cook $level: the CD's containers are in neither data/ nor the tree named by \$LL_CD (docs/provenance.md has their hashes)"
        return 0
    fi
    local raw
    WORK="$(mktemp -d)"
    local -a cook_args=(cook --data "$cd_dir" --originals data/original --out "$WORK" --level "$level")
    if [ -n "$LL_CD" ]; then
        cook_args+=(--reference "$LL_CD")
    fi
    raw="$(RUST_LOG=warn timeout 300 "$COOK" "${cook_args[@]}" 2>&1 || true)"
    local warnings
    warnings="$(printf '%s\n' "$raw" | grep -E '^\[' || true)"
    if [ -z "$LL_CD" ]; then
        warnings="$(printf '%s\n' "$warnings" | grep -v 'carries no film' || true)"
    fi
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
    if [ -z "$LL_CD" ]; then
        echo "clean cook: $level (containers from $cd_dir, records from data/original; with \$LL_CD unset the films cannot be carried, and the cook said so)"
    else
        echo "clean cook: $level (containers from $cd_dir, records from data/original, films from the tree in \$LL_CD)"
    fi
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
        echo "skip routes for $slug: they run against the cooked bundle, and the cook could not run"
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

# The guardrails over the tree itself, run from the gate because there
# is no CI — only this harness and .githooks/commit-msg. Format:
# cargo fmt --all -- --check refuses any .rs that drifted from the
# style pinned in rustfmt.toml (check-only here; what it names,
# `cargo fmt --all` fixes). Sizes:
# scripts/size.sh check refuses a file that grew past scripts/size-budget.tsv
# without a recorded re-budget, and any blob in HEAD over the stated
# weight ceiling — the originals this repository removed from its
# history cannot come back quietly. Citations: scripts/refs-check.sh
# refuses a reference a reader could follow and not find — a dead path,
# a retired plan cited by the wrong name, a test name that no longer
# matches a test, a path into someone else's checkout.
if [ "$MODE" = check ]; then
    echo "== guardrails =="
    cargo fmt --all -- --check
    scripts/size.sh check
    scripts/refs-check.sh
fi

echo "all accept recipes ${MODE}d"
