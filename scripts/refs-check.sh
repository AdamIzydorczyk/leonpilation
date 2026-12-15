#!/usr/bin/env bash
# Citations must resolve (the other accept-harness guardrail — there is
# no CI here, so scripts/accept.sh check runs this too).
#
#   scripts/refs-check.sh — one pass, every finding, non-zero if any
#
# The 2026-12 audit found thirty-five citations of a plan file that had
# been deleted; retiring the ADR mechanism nearly made a second set.
# Memory is not a check, so this is: every reference a reader or an
# agent could follow must answer, or the harness refuses the tree.
#
# What fails:
#   * a markdown link to a file that is not there — resolved relative to
#     the file holding the link, which is what a reader clicks;
#   * a path naming crates/, docs/, scripts/ or assets_cooked/ that is
#     not on disk — resolved from the repository root, which is how the
#     docs and the code comments name things everywhere else. In .rs the
#     rule reads comment text: the part of a code line from its first
#     string literal on is DATA — a fixture, a made-up bundle — and the
#     test that uses it is the check on that;
#   * `ADR NNNN` or a docs/adr/ path — the mechanism is retired and its
#     record deleted: a decision's home is its topic doc and the JOURNAL;
#   * a retired plan named by anything but its archived path: a bare
#     REFACTOR-PLAN mention, or a §-number section (`§6`) — the form
#     that rots. The qualified form `docs/archive/REFACTOR-PLAN.md P4`
#     resolves, so it passes; a phase ID standing on its own inside a
#     comment is prose, not a citation, and this check does not follow
#     one comment across lines (that wording sweep is a docs task);
#   * any mention of the work order that ran 2026-12-01→02, in either
#     spelling — the hyphenated path (`structure-plan`) or the prose
#     form ("structure plan D7"). It was deleted when its last phase
#     closed, and the prose spelling is exactly how the last plan's
#     citations rotted: the check read one spelling while the tree cited
#     the other, and thirteen code comments and three docs lines were
#     still pointing at a file being deleted. Its outcome is the dated
#     JOURNAL entry of 2026-12-02; the work it left unrun lives in the
#     roadmap files;
#   * a backticked name in the descriptive-test-name shape (four words
#     or more) that matches no `fn` under crates/. Test names are
#     citable API, and this tree cites them in docs and comments. Short
#     snake_case is field names, RON keys and the original game's own
#     symbols (`FUN_00053ae0`, `ll_seq_shape_push2` — names in its
#     binary, not here), so the long shape is what the rule reads;
#   * a path that leaves the repository: an absolute /home/… /Users/…
#     path, or a citation into the sibling recompile by its name
#     (LL_RECOMPILE). That name appears here only as the thing forbidden
#     — nothing in this repository depends on or follows it, which is
#     the invariant in docs/provenance.md; a rule that forbids a name
#     has to write it once. In code, scripts or docs. A line that
#     carries such a path ON PURPOSE — a made-up spelling under test —
#     says so with the marker `refs-check: named exception` on that line
#     or the one before it; an unnamed one fails;
#   * a commit SHA that resolves neither in this repository nor through
#     an archived rewrite map (`docs/archive/*-sha-map.tsv`, one per
#     history rewrite) — old SHAs stay followable exactly that way, so a
#     written abbreviation must be a prefix of a mapped pair. A hex
#     token written with an ellipsis
#     is a content hash — the docs' style for a pinned frame's sha256 —
#     not a commit pointer, and is left alone;
#   * a backticked DOTTED NAME (`gadgets::loosen_row`, `Gadget::answer_the_wall`,
#     `level::ObjectRole`) that resolves to no module, function, method,
#     constant, field or enum variant under crates/ — resolved by
#     `scripts/cites.py`, which answers from an index of the code itself.
#     The 2026-12-15 sitting renamed and removed symbols that docs and
#     recipe comments kept citing, and no check saw it. A doc that cites
#     a superseded name ON PURPOSE says so in the words `cited as
#     replaced` on that line or the one before — the same standing-
#     exception convention as the path rule above; an unresolved name
#     with no such wording fails.
#
# Exempt by design: docs/JOURNAL.md and docs/archive/** are dated
# records — they may name things that no longer exist, and the maps
# keep their SHAs followable; the deleted work order is named in those
# records and nowhere else. .opencode/** is editor
# tooling, not this project's writing. data/ and the cooked bundles are
# data, not prose: nothing here reads their bytes. And this script does
# not read itself — see the note by the file list.
set -euo pipefail
shopt -s nullglob
cd "$(dirname "$0")/.."

fails=0
refuse() { echo "dangling: $1" >&2; fails=$((fails + 1)); }

# A stated exception covers its line and the line above it, so a comment
# can sit where it reads well.
exception() { sed -n "$2p;$(( $2 - 1 ))p" "$1" 2>/dev/null | grep -q 'refs-check: named exception'; }

# in scope: tracked text, minus the dated records, the
# editor's own skill files (tooling boilerplate, not this project's
# text), and this script itself. The checker is not one of its own
# inputs: its lines ARE the patterns it rejects (`docs/adr/`, `§6`,
# `LL_RECOMPILE`), so a self-scan would only restate the rules. What
# proves this check bites is the break-it record in
# docs/testing-and-harness.md.
files=()
while IFS= read -r _f; do
    files+=("$_f")
done < <(git ls-files | grep -E '\.(rs|md|sh|toml)$' |
    grep -vE '^(docs/JOURNAL\.md|docs/archive/|\.opencode/|assets_cooked/|data/|scripts/refs-check\.sh$)')

# Quoted output is not a citation. A fenced block in a markdown file
# quotes what a command printed — including this check's own refusals —
# so the prose forms (rules 3 to 8) are not read inside one. A fenced
# command example still has its paths and links checked (rules 1 and 2),
# because that is where a stale command path hides; a line inside a
# fence that quotes a report — `dangling:`, `FAIL:`, an ok line — is
# output, and is not read at all.
fence_ranges=""
in_fence() {
    [ -n "$fence_ranges" ] || return 1
    awk -v n="$1" '$1 <= n && n <= $2 { f = 1 } END { exit !f }' <<< "$fence_ranges"
}
# A line quoting a report — this check's own refusals, or another
# script's failure line — is output, not a citation.
quoted_report() {
    case "$1" in
        'dangling: '*|'FAIL: '*|'refs: '*|'size: '*|'ok '*) return 0 ;;
        *) return 1 ;;
    esac
}

# the name index for the test-name rule: every fn defined under crates/
fn_index="$(mktemp)"; trap 'rm -f "$fn_index"' EXIT
grep -rhoE '^[[:space:]]*(pub([[:space:]]*\([a-z]+\))?[[:space:]]+)?(unsafe[[:space:]]+)?(async[[:space:]]+)?fn[[:space:]]+[a-z][a-z0-9_]*' \
    crates --include='*.rs' 2>/dev/null | awk '{print $NF}' | sort -u > "$fn_index"

map_paths=(docs/archive/*-sha-map.tsv)

for f in "${files[@]}"; do
    fence_ranges=""
    case "$f" in
        *.md) fence_ranges=$(awk '/^```/ { if (!open) open = NR; else { print open, NR; open = 0 } }' "$f") ;;
    esac

    # 1. markdown links — relative to the file holding them.
    while IFS= read -r line; do
        n="${line%%:*}"; text="${line#*:}"
        exception "$f" "$n" && continue
        { in_fence "$n" && quoted_report "$text"; } && continue
        while IFS= read -r target; do
            [ -n "$target" ] || continue
            case "$target" in http*|mailto:*|'#'*) continue ;; esac
            target="${target%%#*}"
            [ -n "$target" ] || continue
            [ -e "$(dirname "$f")/$target" ] || refuse "$f:$n: markdown link '$target' is not a file"
        done < <(printf '%s\n' "$text" | grep -oE '\]\([^) ]+\)' | sed 's/^](//; s/)$//')
    done < <(grep -nE '\]\([^) ]+\)' "$f" 2>/dev/null || true)

    # 2. repository-rooted path tokens — must exist.
    while IFS= read -r line; do
        n="${line%%:*}"; text="${line#*:}"
        exception "$f" "$n" && continue
        { in_fence "$n" && quoted_report "$text"; } && continue
        # In Rust, a citation lives in a comment. On a code line the
        # text after the first string literal is data for that test, so
        # it is not read here; comment lines are read whole.
        case "$f" in
            *.rs)
                if printf '%s\n' "$text" | grep -qvE '^[[:space:]]*(///|//!|//|/\*|\*)'; then
                    text=$(printf '%s\n' "$text" | sed 's/".*//')
                fi ;;
        esac
        while IFS= read -r p; do
            [ -n "$p" ] || continue
            p=$(printf '%s' "$p" | sed 's/[.,;:)!]*$//')   # prose punctuation is not part of a path
            case "$p" in *'{'*|*'*'*|*'$'*|*'<'*|*'}'*) continue ;; esac   # patterns, globs, placeholders
            case "${text}" in *"/$p"*) continue ;; esac   # the token starts inside a longer path: rule 7 owns that
            [ -e "$p" ] || refuse "$f:$n: path '$p' is not in the tree"
        done < <(printf '%s\n' "$text" | grep -oE '(crates|docs|scripts|assets_cooked)/[A-Za-z0-9_.][-A-Za-z0-9_./]*')
    done < <(grep -nE '(crates|docs|scripts|assets_cooked)/[A-Za-z0-9_.]' "$f" 2>/dev/null || true)

    # 3. the retired ADR mechanism.
    while IFS= read -r m; do
        n="${m%%:*}"
        in_fence "$n" && continue
        refuse "$f:$n: cites the retired ADR mechanism (${m#*:})"
    done < <(grep -nE 'ADR ?[0-9]{4}|docs/adr/' "$f" 2>/dev/null || true)

    # 4. a retired plan, only ever by its archived path; and its section
    # form (`§6`), which rots because the sections moved into topic docs.
    while IFS= read -r m; do
        n="${m%%:*}"; text="${m#*:}"
        in_fence "$n" && continue
        case "$text" in *'docs/archive/REFACTOR-PLAN.md'*) continue ;; esac
        refuse "$f:$n: names the retired plan without pointing at docs/archive/"
    done < <(grep -n 'REFACTOR-PLAN' "$f" 2>/dev/null || true)
    while IFS= read -r m; do
        n="${m%%:*}"
        in_fence "$n" && continue
        refuse "$f:$n: a section number of a retired plan — name the live doc's section instead"
    done < <(grep -nE '§[0-9]' "$f" 2>/dev/null || true)

    # 5. the retired work order is not citable — in either spelling of
    # its name. It was deleted when its last phase closed (2026-12-02);
    # the hyphenated form is the path, the open form ("structure plan
    # D7") is the way a comment cites a plan without naming a file, and
    # both point at nothing now.
    while IFS= read -r m; do
        n="${m%%:*}"
        exception "$f" "$n" && continue
        in_fence "$n" && continue
        refuse "$f:$n: cites the retired work order; its outcome is the dated docs/JOURNAL.md entry, its owed work the roadmap"
    done < <(grep -niE 'structure[ -]plan' "$f" 2>/dev/null || true)

    # 6. test names are citable API: a backticked name in the
    # descriptive-test-name shape must name an fn that still exists.
    while IFS= read -r line; do
        n="${line%%:*}"; text="${line#*:}"
        exception "$f" "$n" && continue
        in_fence "$n" && continue
        while IFS= read -r name; do
            case "$name" in ll_*|fun_*) continue ;; esac   # the original game's own symbols
            grep -qx "$name" "$fn_index" || refuse "$f:$n: test name '$name' matches no fn in crates/"
        done < <(printf '%s\n' "$text" | grep -oE '`[a-z][a-z0-9]*(_[a-z0-9]+){3,}`' | tr -d '`')
    done < <(grep -nE '`[a-z][a-z0-9]*(_[a-z0-9]+){3,}`' "$f" 2>/dev/null || true)

    # 7. paths that leave the repository. A quoted path in code is data,
    # but an absolute one leaves the repository wherever it is written,
    # so this rule reads the line as it stands.
    while IFS= read -r m; do
        n="${m%%:*}"
        in_fence "$n" && continue
        refuse "$f:$n: names a sibling checkout"
    done < <(grep -n 'LL_RECOMPILE' "$f" 2>/dev/null || true)
    while IFS= read -r line; do
        n="${line%%:*}"; text="${line#*:}"
        exception "$f" "$n" && continue
        in_fence "$n" && continue
        while IFS= read -r p; do
            refuse "$f:$n: an absolute path leaves the repository ($p)"
        done < <(printf '%s\n' "$text" | grep -oE '/(home|Users|mnt|media)/[^[:space:]"'"'"'`)]*')
    done < <(grep -nE '/(home|Users|mnt|media)/' "$f" 2>/dev/null || true)

    # 8. commit SHAs resolve here or through an archived rewrite map
    # (the maps hold full SHAs, so a written abbreviation must be a
    # prefix of one of their pairs).
    while IFS= read -r line; do
        n="${line%%:*}"; text="${line#*:}"
        in_fence "$n" && continue
        while IFS= read -r sha; do
            case "$text" in *"${sha}…"*) continue ;; esac   # a truncated content hash, not a commit
            git cat-file -e "${sha}^{commit}" 2>/dev/null && continue
            mapped=0
            for mp in "${map_paths[@]}"; do
                [ -e "$mp" ] || continue
                awk -F'\t' -v s="$sha" 'index($1,s)==1 || index($2,s)==1 {f=1} END{exit !f}' "$mp" && mapped=1
            done
            [ "$mapped" = 1 ] && continue
            refuse "$f:$n: commit '$sha' resolves neither in this repository nor through ${map_paths[*]}"
        done < <(printf '%s\n' "$text" | grep -oE '\b[0-9a-f]{7,9}\b' | grep '[0-9]' | grep '[a-f]')
    done < <(grep -nE '\b[0-9a-f]{7,9}\b' "$f" 2>/dev/null || true)
done

# 9. the maps the old SHAs resolve through are themselves part of the
# contract: at least one must be present, and every rewrite this
# repository has run leaves one behind.
[ ${#map_paths[@]} -gt 0 ] || refuse "no docs/archive/*-sha-map.tsv — old commit SHAs have no route back"

# 10. code citations — every backticked dotted name resolves to a real
# module, function, method, constant, field or variant under crates/,
# answered by scripts/cites.py (the one resolver; its header states the
# reading). Same exemptions, same named-exception and `cited as
# replaced` conventions, so one vocabulary carries every rule here.
cites_report=$(python3 scripts/cites.py 2>&1 >/dev/null || true)
if [ -n "$cites_report" ]; then
    printf '%s\n' "$cites_report" >&2
    cites_fails=$(printf '%s\n' "$cites_report" | grep -c '^dangling:' || true)
    fails=$((fails + cites_fails))
fi

if [ "$fails" -ne 0 ]; then
    echo "refs: $fails dangling reference(s)" >&2
    exit 1
fi
echo "refs: every citation in ${#files[@]} files resolves"
