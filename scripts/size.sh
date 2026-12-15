#!/usr/bin/env bash
# The size ratchet (the accept harness's own guardrail — there is no
# CI here, so scripts/accept.sh check IS the gate, and it calls this).
#
#   scripts/size.sh record — measure every .rs under crates/ and write
#                            scripts/size-budget.tsv
#   scripts/size.sh check  — re-measure and refuse anything the budget
#                            does not carry
#
# What is measured, and why those numbers: per file its raw line count,
# its largest function's NLOC and CCN — `uvx lizard` 1.26.1 (pinned,
# runs offline from the local uv cache), straight out of its function
# table — its widest function signature and the deepest control nesting
# any function reaches — `scripts/nesting.py`, over the same table's
# line ranges (nesting counts if/else/for/while/loop/unsafe/const
# bodies, match arms, closures and bare blocks, not struct literals or
# type braces; params are counted as clippy counts them, since lizard's
# PARAM field counts the commas inside tuple types). Proxies all, like
# the CCN beside them — the ratchet is the law, not the number. wc -l
# for the file number. src/, tests/ and tests.rs alike: a 3,000-line
# test file is still a file. The budgets in scripts/size-budget.tsv are
# generated, never typed; the ratchet is the point — growth is allowed
# only by re-running `record`, so a budget move is a reviewed line in
# the commit that asked for it. The split main.rs may not come back.
#
# The parameters and nesting columns are ratchets against an AGENTS.md
# law, not the law itself: the law for new code is at most 5 parameters
# and at most 3 nesting levels. The columns record the debt first
# measured 2026-12-15, so no file may drift deeper today, and the
# numbers come down only as refactors pay. clippy.toml states the
# ceilings where the compiler can see them (`excessive-nesting-threshold
# = 8` — the clippy metric counts the function body itself, above this
# proxy; `too-many-arguments-threshold = 7`); the lints run under
# `cargo lint`.
#
# Two meta rows in the budget carry what no single file measures:
#
#  * the '*' row holds the SHARED function budget — the number the
#    length lint enforces (clippy.toml too-many-lines-threshold);
#    check refuses when the two disagree, and refuses any per-file
#    budget above the shared number unless that file carries a named
#    #[allow(clippy::too_many_lines)] — the allow list is the live
#    edge of the debt register, and the ratchet is never looser than
#    the lint. The reverse is refused too: an allow with no function
#    over the shared number behind it is a dead exception, and a dead
#    record is a wrong one.
#  * the 'tree' row holds the weight of the tree: no blob in HEAD may
#    exceed it (git ls-tree -rl HEAD), so a removed original of the
#    original game cannot come back by accident, and nothing larger is
#    quietly added. 40 MiB sits above the largest thing the project
#    now ships — the intro film riding the screens bundle,
#    36,502,850 bytes (CD/LEO/INTRO_P.IS, hash-pinned in
#    docs/provenance.md) — a line the owner drew on 2026-12-03 with
#    the answer to "where do the cooked assets live?" (kept in git: no
#    git-lfs, no asset package; docs/JOURNAL.md). It replaced a 20 MiB
#    line written when the largest thing any bundle carried was a
#    chapter film, 18,789,872 bytes, and raising it is what the
#    trigger below asked for: that is a decision, in a commit, not a
#    quiet cook change.
#
# If uvx lizard cannot run (no uv, empty cache, no network for the
# first fetch), this script says so and fails — it has no substitute,
# and a silently missing guardrail is the thing this script exists
# to prevent.
set -euo pipefail
cd "$(dirname "$0")/.."

BUDGET="scripts/size-budget.tsv"

MODE="${1:-}"; shift || true
case "$MODE" in record|check) ;; *) echo "usage: $0 record|check" >&2; exit 2 ;; esac

run_lizard() {
    if command -v uvx >/dev/null 2>&1; then
        uvx 'lizard==1.26.1' "$@"
    elif command -v lizard >/dev/null 2>&1; then
        lizard "$@"
    elif command -v python3 >/dev/null 2>&1 && python3 -m lizard --version >/dev/null 2>&1; then
        python3 -m lizard "$@"
    else
        echo "FAIL: neither uvx nor lizard is on PATH — this guardrail has no substitute (lizard 1.26.1 required)" >&2
        exit 1
    fi
}

# measure — one row per .rs file: path <TAB> file-lines <TAB>
# max-function-NLOC <TAB> max-function-CCN <TAB> max-function-params
# <TAB> max-block-nesting. Lizard prints its function table and repeats
# the over-threshold rows among its warnings; the dedup keeps each
# function once. scripts/nesting.py takes the same table for its ranges
# and answers the nesting and parameter columns (not lizard's PARAM
# field, which counts the commas inside tuple types).
measure() {
    local fns="$1" agg="$2" files="$3" nest="$4" agg5="$5" out="$6"
    # lizard exits non-zero when any warning was printed — which it
    # always is over this tree — so its status is not the signal here;
    # an empty answer is.
    { run_lizard crates --languages rust 2>/dev/null || true; } \
        | grep -E '^[[:space:]]+[0-9]+[[:space:]]+[0-9]+[[:space:]]+[0-9]+[[:space:]]+[0-9]+[[:space:]]+[0-9]+[[:space:]]+[^[:space:]]+@[0-9]+-[0-9]+@' \
        | awk '!seen[$0]++' > "$fns"
    [ -s "$fns" ] || { echo "FAIL: uvx lizard ran but answered no functions — refusing to record an empty tree" >&2; exit 1; }
    python3 scripts/nesting.py "$fns" "$nest" \
        || { echo "FAIL: scripts/nesting.py could not run over the function table — this guardrail has no substitute (see its header)" >&2; exit 1; }
    awk '{n=$1; c=$2; split($6, a, "@"); f=a[3];
          if (n>fm[f]) fm[f]=n; if (c>cm[f]) cm[f]=c}
         END{for (f in fm) printf "%s\t%d\t%d\n", f, fm[f], cm[f]}' "$fns" | sort > "$agg"
    find crates -name '*.rs' -print0 | sort -z | xargs -0 wc -l \
        | awk '$2 != "total" {lines[$2]=$1} END{for (f in lines) print f "\t" lines[f]}' | sort > "$files"
    awk -F'\t' 'NR==FNR {fm[$1]=$2; cm[$1]=$3; next}
                {printf "%s\t%s\t%d\t%d\n", $1, $2, ($1 in fm ? fm[$1] : 0), ($1 in cm ? cm[$1] : 0)}' \
        "$agg" "$files" > "$agg5"
    awk -F'\t' 'NR==FNR {nm[$1]=$2; pm[$1]=$3; next}
                {printf "%s\t%s\t%s\t%s\t%d\t%d\n", $1, $2, $3, $4, ($1 in pm ? pm[$1] : 0), ($1 in nm ? nm[$1] : 0)}' \
        "$nest" "$agg5" > "$out"
}

TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
measured="$TMP/measured.tsv"
measure "$TMP/fns.txt" "$TMP/agg.txt" "$TMP/files.txt" "$TMP/nest.txt" "$TMP/agg5.txt" "$measured"

case "$MODE" in
record)
    shared='*	-	100	-'
    # The ceiling a first record starts from: the same 40 MiB line the
    # header above explains, written here too so a lost budget file
    # cannot quietly re-record a lower one.
    tree='tree	41943040	-	-'
    if [ -e "$BUDGET" ]; then
        got=$(awk -F'\t' '$1=="*"{print; exit}' "$BUDGET")
        [ -n "$got" ] && shared="$got"
        got=$(awk -F'\t' '$1=="tree"{print; exit}' "$BUDGET")
        [ -n "$got" ] && tree="$got"
    fi
    {
        printf '# %s — generated by `scripts/size.sh record`, read by `scripts/size.sh check`. Do not hand-edit.\n' "$BUDGET"
        printf '# Columns: path\\tmax-file-lines\\tmax-function-nloc\\tmax-function-ccn\\tmax-function-params\\tmax-block-nesting. One row per .rs under crates/, src/ and tests/ alike.\n'
        printf '# The * row is the shared function budget (field 3): it must equal the too-many-lines-threshold\n'
        printf '# in clippy.toml (check refuses the disagreement), and a per-file function budget above it\n'
        printf '# needs a named #[allow(clippy::too_many_lines)] in that file — see scripts/size.sh for the law.\n'
        printf '# The params and nesting columns ratchet the AGENTS.md law (new code: at most 5 parameters,\n'
        printf '# at most 3 nesting levels): each value is the debt standing at the last record, and moves\n'
        printf '# only down as refactors pay, or upward by a reviewed re-record.\n'
        printf '# The tree row: no blob in HEAD exceeds field 2, bytes (git ls-tree -rl HEAD).\n'
        printf '%s\n%s\n' "$shared" "$tree"
        cat "$measured"
    } > "$BUDGET.tmp"
    mv "$BUDGET.tmp" "$BUDGET"
    echo "recorded $(grep -vc '^#' "$BUDGET") budget rows (shared function budget: $(awk -F'\t' '$1=="*"{print $3}' "$BUDGET"); tree blob ceiling: $(awk -F'\t' '$1=="tree"{print $2}' "$BUDGET") bytes)"
    exit 0
    ;;
check)
    [ -e "$BUDGET" ] || { echo "FAIL: no $BUDGET — run \`$0 record\` first" >&2; exit 1; }
    fails=0
    budget=$(grep -v '^#' "$BUDGET")

    # 1. every .rs file has a budget row, and its numbers fit it.
    stale=$(printf '%s\n' "$budget" | awk -F'\t' '$1!="*" && $1!="tree" && NF<6 {c++} END{print c+0}')
    [ "$stale" -eq 0 ] || { echo "FAIL: $BUDGET predates the parameters/nesting columns — run \`$0 record\`" >&2; exit 1; }
    while IFS=$'\t' read -r file lines fmax cmax pmax dmax; do
        row=$(printf '%s\n' "$budget" | awk -F'\t' -v f="$file" '$1==f{print; exit}')
        if [ -z "$row" ]; then
            echo "FAIL: $file has no budget row — run \`$0 record\` (a new file is budgeted by review, not by silence)" >&2
            fails=$((fails+1)); continue
        fi
        blines=$(printf '%s\n' "$row" | cut -f2); bfn=$(printf '%s\n' "$row" | cut -f3); bccn=$(printf '%s\n' "$row" | cut -f4)
        bp=$(printf '%s\n' "$row" | cut -f5); bd=$(printf '%s\n' "$row" | cut -f6)
        [ "$lines" -le "$blines" ] || { echo "FAIL: $file is $lines lines, over its budget of $blines — split it, or re-record and say why" >&2; fails=$((fails+1)); }
        [ "$fmax" -le "$bfn" ]     || { echo "FAIL: $file has a $fmax-NLOC function, over its budget of $bfn — its largest function grew; the ratchet refuses" >&2; fails=$((fails+1)); }
        [ "$cmax" -le "$bccn" ]     || { echo "FAIL: $file has a CCN-$cmax function, over its budget of $bccn — complexity grew; the ratchet refuses" >&2; fails=$((fails+1)); }
        [ "$pmax" -le "$bp" ]      || { echo "FAIL: $file has a $pmax-parameter function, over its budget of $bp — new code takes at most 5 parameters (group cohesive ones into a context struct), or re-record and say why" >&2; fails=$((fails+1)); }
        [ "$dmax" -le "$bd" ]      || { echo "FAIL: $file nests $dmax levels deep, over its budget of $bd — new code nests at most 3 (guard clauses, named steps), or re-record and say why" >&2; fails=$((fails+1)); }
    done < "$measured"

    # 2. no budget row without a file: the register is a live record.
    while IFS=$'\t' read -r file _rest; do
        case "$file" in '*'|tree) continue ;; esac
        [ -e "$file" ] || { echo "FAIL: $BUDGET budgets $file, which is gone — run \`$0 record\`" >&2; fails=$((fails+1)); }
    done <<< "$budget"

    # 3. one shared budget, no looser than the lint it shares with.
    shared=$(printf '%s\n' "$budget" | awk -F'\t' '$1=="*"{print $3; exit}')
    [ -n "$shared" ] || { echo "FAIL: the budget has no * shared-budget row" >&2; exit 1; }
    if [ -e clippy.toml ]; then
        clippy=$(sed -n 's/^too-many-lines-threshold *= *\([0-9]*\).*/\1/p' clippy.toml | head -1)
        [ -n "$clippy" ] || { echo "FAIL: clippy.toml exists without too-many-lines-threshold — the shared budget must be readable from both places" >&2; exit 1; }
        [ "$shared" = "$clippy" ] || { echo "FAIL: the budgets disagree: the budget shares $shared, clippy.toml enforces $clippy" >&2; exit 1; }
        # 4. a per-file budget above the shared number is an exception,
        # and an exception carries its allow with its reason beside it.
        while IFS=$'\t' read -r file _bl bfn _ccn; do
            case "$file" in '*'|tree) continue ;; esac
            [ "$bfn" -gt "$shared" ] || continue
            grep -q 'allow(clippy::too_many_lines)' "$file" || {
                echo "FAIL: $file budgets a function of $bfn over the shared $shared, but carries no named #[allow(clippy::too_many_lines)]" >&2
                fails=$((fails+1)); }
        done <<< "$budget"
        # 4b. and the reverse: an allow with nothing behind it is dead,
        # so the register stays the live edge of the debt it records.
        while IFS=$'\t' read -r file _rest; do
            case "$file" in '*'|tree) continue ;; esac
            grep -q 'allow(clippy::too_many_lines)' "$file" || continue
            fmax=$(awk -F'\t' -v f="$file" '$1==f{print $3; exit}' "$measured")
            [ "${fmax:-0}" -gt "$shared" ] || {
                echo "FAIL: $file carries #[allow(clippy::too_many_lines)] but no function over the shared $shared — the exception is dead; take it out" >&2
                fails=$((fails+1)); }
        done <<< "$budget"
        # 4c. the nesting ceiling lives where the compiler sees it: no
        # file measured by this proxy may sit at or above the clippy
        # threshold (that lint counts the function body itself, so it
        # runs higher — the ratchet stays never looser than the lint).
        # Parameters need no such guard: a signature above the ceiling
        # is legal exactly when it carries its named allow, and clippy
        # reads that itself; the column just records the debt.
        nestcap=$(sed -n 's/^excessive-nesting-threshold *= *\([0-9]*\).*/\1/p' clippy.toml | head -1)
        if [ -n "$nestcap" ]; then
            while IFS=$'\t' read -r f d; do
                [ -n "$f" ] || continue
                echo "FAIL: $f nests $d levels by this measure, at or over the clippy excessive-nesting ceiling of $nestcap — the tree grew into the lint; the nesting columns and the ceiling come down together" >&2
                fails=$((fails+1))
            done < <(awk -F'\t' -v t="$nestcap" '$6+0 >= t {print $1 "\t" $6}' "$measured")
        fi
    fi

    # 5. the weight of the tree.
    ceiling=$(printf '%s\n' "$budget" | awk -F'\t' '$1=="tree"{print $2; exit}')
    [ -n "$ceiling" ] || { echo "FAIL: the budget has no tree ceiling row" >&2; exit 1; }
    read -r bigsize bigpath < <(git ls-tree -rl HEAD | sort -k4 -rn | head -1 | awk '{print $4, $5}')
    if [ "${bigsize:-0}" -gt "$ceiling" ]; then
        echo "FAIL: HEAD carries a $bigsize-byte blob ($bigpath) over the tree ceiling of $ceiling bytes — a thing larger than this project carries does not come back quietly; raising the line is a decision for docs/JOURNAL.md, not a commit" >&2
        fails=$((fails+1))
    fi

    if [ "$fails" -ne 0 ]; then
        echo "size: $fails refusal(s)" >&2
        exit 1
    fi
    echo "size: $(printf '%s\n' "$budget" | grep -vc '^\*\|^tree') files within budget (largest file $(cut -f2 "$measured" | sort -rn | head -1) lines; largest function $(cut -f3 "$measured" | sort -rn | head -1)-NLOC, highest CCN $(cut -f4 "$measured" | sort -rn | head -1), widest function $(cut -f5 "$measured" | sort -rn | head -1)-parameter, deepest nesting $(cut -f6 "$measured" | sort -rn | head -1); largest blob in HEAD $bigsize bytes under $ceiling)"
    ;;
esac
