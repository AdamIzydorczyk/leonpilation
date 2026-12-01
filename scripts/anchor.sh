# scripts/anchor.sh — the log/picture anchor mechanism, shared by
# scripts/golden.sh (the P0 opening anchors) and scripts/accept.sh (the
# per-level accept recipes). Sourced, never run; the caller sets MODE
# (record|check) and gets the helpers below. Anchors live in
# scripts/golden/ for both — one set of pinned words, one mechanism.

GOLDEN_DIR="scripts/golden"
ENGINE="target/debug/ll_game"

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
