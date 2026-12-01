#!/usr/bin/env bash
# The golden anchors (REFACTOR-PLAN P0): the level's opening pinned as
# logs and one picture. P1-P3 split main.rs and give the flow a state
# machine; these runs must say the same words across every
# refactor[...] commit. A feat/fix that changes behaviour on purpose
# re-records the anchor (and says so in its commit body).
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

GOLDEN_DIR="scripts/golden"
ENGINE="target/debug/ll_game"

# Build once, OUTSIDE the runs' timeout: a cold build must not eat a
# run's budget, and build output (warnings naming crate files) must
# never reach an anchor.
cargo build -p ll_game -q

# engine_log RAW LOG — keep only ll_game's own log lines, prefix and
# timestamp off. The bracketed-prefix filter drops compiler warnings
# and foreign log targets (wgpu, ll_render) that plain grep 'll_game'
# let through.
engine_log() {
    sed -nE 's/^\[[^]]*ll_game[^]]*\] //p' "$1" > "$2"
    [ -s "$2" ] || { echo "no engine log from this run:" >&2
        sed -n 1,20p "$1" >&2; exit 1; }
}

# anchor_log NAME args… — run a windowed measurement, keep its log
anchor_log() {
    local name="$1"; shift
    local raw log
    raw="$(mktemp)"; log="$(mktemp)"
    # `--seed 0` pins the question-mark boxes' draw: unseeded, their
    # picture changes while the sim is identical (the engine's own test
    # aid for exactly this).
    RUST_LOG=info timeout 120 "$ENGINE" --seed 0 "$@" >"$raw" 2>&1
    engine_log "$raw" "$log"
    compare "$name" "$log" none
    rm -f "$raw" "$log"
}

# anchor_shot NAME path args… — run the windowless rest shot, keep log+hash
anchor_shot() {
    local name="$1"; shift
    local png="$1"; shift
    local raw log hash
    raw="$(mktemp)"; log="$(mktemp)"
    RUST_LOG=info timeout 120 "$ENGINE" --seed 0 "$@" --shot "$png" >"$raw" 2>&1
    engine_log "$raw" "$log"
    # the "wrote <path>" line names this machine's temp dir — the
    # picture itself is pinned by the hash, not by where it landed.
    grep -v '^wrote ' "$log" > "$log.path-free" && mv "$log.path-free" "$log"
    hash="$(sha256sum "$png" | cut -d' ' -f1)"
    compare "$name" "$log" "$hash"
    rm -f "$raw" "$log" "$png"
}

# NAME logfile hash-or-none — record or verify against the anchors
compare() {
    local name="$1" log="$2" hash="$3"
    if [ "$MODE" = record ]; then
        mkdir -p "$GOLDEN_DIR"
        mv "$log" "$GOLDEN_DIR/$name.log"
        if [ "$hash" != none ]; then
            echo "$hash  $name.png" > "$GOLDEN_DIR/$name.sha256"
        fi
        local extra=""
        [ "$hash" != none ] && extra=", $hash"
        echo "recorded $name: $(wc -l < "$GOLDEN_DIR/$name.log") log lines$extra"
    else
        diff -u "$GOLDEN_DIR/$name.log" "$log" || {
            echo "FAIL: $name says something new" >&2; exit 1; }
        if [ "$hash" != none ]; then
            local want
            want="$(cut -d' ' -f1 "$GOLDEN_DIR/$name.sha256")"
            [ "$hash" = "$want" ] || {
                echo "FAIL: $name draws a different picture ($hash != $want)" >&2; exit 1; }
        fi
        echo "ok $name"
    fi
}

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
