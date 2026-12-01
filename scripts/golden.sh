#!/usr/bin/env bash
# The golden anchors (docs/archive/REFACTOR-PLAN.md P0): the level's
# opening pinned as logs and one picture. P1-P3 split main.rs and give
# the flow a state machine; these runs must say the same words across
# every refactor[...] commit. A feat/fix that changes behaviour on
# purpose re-records the anchor (and says so in its commit body).
#
#   scripts/golden.sh record   — run the scenarios, write the anchors
#   scripts/golden.sh check    — re-run and diff against the anchors
#
# What is pinned, and what can be:
# - a windowed `--steps` measurement is frame-counted and deterministic
#   in the SIMULATION, so its log is the anchor (its end-shot is not:
#   plane scenery and backdrop drift ride the wall-clock frame clock,
#   so their animation phase at step N is not — verified 2026-12-01,
#   same log, two pictures);
# - the windowless `--shot` IS the level's opening picture: every layer
#   and placement at its rest frame, the lion at spawn — hashed whole.
#
# Why the scenarios look like this: the README's walk-from-spawn
# opening chain was never a scripted reality (the west animals stop him
# before the first palm — verified unchanged at a65805b), so the
# opening is anchored at its stations the way the README's own journal
# does: the catapult chain, and the first rung reached through
# --climbs-down, exactly the route the README says a climb has to be
# checkable from.
set -euo pipefail
cd "$(dirname "$0")/.."

# The anchor mechanism itself is shared with the per-level accept
# harness (`scripts/accept.sh`) — one set of pinned words, one way of
# pinning them (docs/archive/REFACTOR-PLAN.md P6).
# shellcheck source=anchor.sh
source "$(dirname "$0")/anchor.sh"

# Build once, OUTSIDE the runs' timeout: a cold build must not eat a
# run's budget, and build output (warnings naming crate files) must
# never reach an anchor.
cargo build -p ll_game -q

MODE="${1:-}"
case "$MODE" in record|check) ;; *) echo "usage: $0 record|check" >&2; exit 2 ;; esac

# Station one: the catapult. The lion's presence arms and throws
# (README journal, 2026-11-30); the fling unrolls the opening ladder;
# walking to it runs past the west animals — the level's opening is a
# fight, and the anchor says so.
anchor_log opening-cat \
    --mute --spawn "320,560" --steps 1200 --script "i4,a1.5,u2.0"

# Station two: the first rung, through the state its own trigger
# reaches (--climbs-down, the route the README's law requires).
anchor_log opening-climb \
    --mute --climbs-down --spawn "185,600" --steps 600 --script "i0.2,u1.5"

# The opening picture itself: the whole level at rest, the lion at its
# spawn — the windowless --shot, deterministic by construction.
REST_DIR="$(mktemp -d)"
anchor_shot opening-rest "$REST_DIR/opening-rest.png" \
    --mute
rm -rf "$REST_DIR"

echo "all golden anchors ${MODE}ed"
