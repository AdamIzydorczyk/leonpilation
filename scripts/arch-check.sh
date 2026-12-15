#!/usr/bin/env bash
# Fast (<1s) architectural & anti-cheat guardrail check.
#
# Runs in both local pre-commit (`scripts/verify.sh --fast`) and GitHub CI
# (`scripts/verify.sh --full`) so weaker/faster AI models cannot quietly
# erode crate boundaries, hardcode level slugs, silence lints/tests, or
# inflate file-size budgets.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 - <<'PY'
import json
import os
import pathlib
import re
import subprocess
import sys

# Ratchet ceilings (lower these whenever debt is paid down; never raise lightly).
MAX_PROD_ALLOWS = 23
MAX_TEST_IGNORES = 10
# Outside tests there is no debt to record: production code resolves with
# Result and Option, and never unwraps, expects or panics (AGENTS.md).
MAX_PROD_PANICS = 0

errors = []
root = pathlib.Path(".")

# 1. OpenCode project-level subagent lock must remain intact.
oc_path = root / "opencode.json"
if not oc_path.is_file():
    errors.append("opencode.json is missing")
else:
    try:
        oc = json.loads(oc_path.read_text(encoding="utf-8"))
        perms = oc.get("permissions", [])
        has_subagent_deny = any(
            isinstance(p, dict)
            and p.get("action") == "subagent"
            and p.get("resource") == "*"
            and p.get("effect") == "deny"
            for p in perms
        )
        if not has_subagent_deny:
            errors.append(
                'opencode.json must deny subagents: '
                '{"action": "subagent", "resource": "*", "effect": "deny"}'
            )
    except Exception as exc:
        errors.append(f"opencode.json failed to parse: {exc}")

# 2. Crate dependency boundary checks.
def parse_cargo_sections(cargo_toml: pathlib.Path):
    sections = {}
    current = ""
    for raw in cargo_toml.read_text(encoding="utf-8").splitlines():
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        m = re.match(r"^\[([^\]]+)\]$", line)
        if m:
            current = m.group(1).strip()
            sections.setdefault(current, [])
        else:
            sections.setdefault(current, []).append(line)
    return sections

for leaf_crate in ("ll_format", "ll_render"):
    toml = root / "crates" / leaf_crate / "Cargo.toml"
    secs = parse_cargo_sections(toml)
    for dep_sec in ("dependencies", "dev-dependencies", "build-dependencies"):
        for line in secs.get(dep_sec, []):
            if re.match(r"^ll_[a-z_]+\s*=", line):
                errors.append(
                    f"{toml}: leaf crate {leaf_crate} must not depend on workspace crate ({line})"
                )

ll_game_secs = parse_cargo_sections(root / "crates/ll_game/Cargo.toml")
for line in ll_game_secs.get("dependencies", []):
    if re.match(r"^ll_cook\s*=", line):
        errors.append(
            "crates/ll_game/Cargo.toml: ll_game must never take a runtime dependency on ll_cook"
        )

# 3. Source-level invariants across crates/.
# Derive level slugs dynamically from assets_cooked/ (excluding shared screens/)
# and config/catalog.ron so new levels are guarded automatically without hardcoding.
level_slugs = set()
cooked_dir = root / "assets_cooked"
if cooked_dir.is_dir():
    for entry in cooked_dir.iterdir():
        if entry.is_dir() and entry.name != "screens":
            level_slugs.add(entry.name)
catalog_path = root / "config/catalog.ron"
if catalog_path.is_file():
    for m in re.finditer(r'slug:\s*"([^"]+)"', catalog_path.read_text(encoding="utf-8")):
        level_slugs.add(m.group(1))
level_slug_re = (
    re.compile(r'"(' + "|".join(re.escape(s) for s in sorted(level_slugs)) + r')"')
    if level_slugs
    else None
)
placeholder_macro_re = re.compile(r"\b(todo!|unimplemented!|dbg!)\s*\(")
todo_comment_re = re.compile(r"\b(TODO|FIXME)\b")
panic_call_re = re.compile(r"\.unwrap\(|\.expect\(|\bpanic!\s*\(")

prod_allows = 0
test_ignores = 0
prod_panics = []

for rs in sorted((root / "crates").rglob("*.rs")):
    rel = rs.as_posix()
    lines = rs.read_text(encoding="utf-8").splitlines()
    is_test_file = "/tests/" in rel or rel.endswith("/tests.rs") or "/examples/" in rel
    test_start = None
    for idx, line in enumerate(lines, 1):
        stripped = line.strip()
        if stripped == "#[cfg(test)]" and test_start is None:
            test_start = idx
        if "#[ignore" in line:
            test_ignores += 1
        in_prod = (not is_test_file) and (test_start is None or idx < test_start)
        if in_prod:
            if re.search(r"#\[allow\(", line):
                prod_allows += 1
            code_part = line.split("//", 1)[0]
            panic_here = panic_call_re.search(code_part)
            if panic_here is not None:
                prod_panics.append(f"{rel}:{idx}: {stripped}")
            if placeholder_macro_re.search(code_part):
                errors.append(f"{rel}:{idx}: placeholder/debug macro forbidden in prod code: {stripped}")
            if todo_comment_re.search(line):
                errors.append(f"{rel}:{idx}: TODO/FIXME comment forbidden in crates/: {stripped}")
            if (
                level_slug_re is not None
                and rel.startswith("crates/ll_game/src/")
                and level_slug_re.search(code_part)
            ):
                errors.append(
                    f"{rel}:{idx}: hardcoded level slug forbidden in ll_game/src (use catalog/ObjectRole): {stripped}"
                )

if prod_allows > MAX_PROD_ALLOWS:
    errors.append(
        f"prod #[allow(...)] count grew to {prod_allows} (ratchet limit: {MAX_PROD_ALLOWS})"
    )
if test_ignores > MAX_TEST_IGNORES:
    errors.append(
        f"#[ignore] count grew to {test_ignores} (ratchet limit: {MAX_TEST_IGNORES})"
    )
if len(prod_panics) > MAX_PROD_PANICS:
    detail = "; ".join(prod_panics[:6])
    more = f" (+{len(prod_panics) - 6} more)" if len(prod_panics) > 6 else ""
    errors.append(
        f"unwrap/expect/panic outside tests: {len(prod_panics)} "
        f"(limit: {MAX_PROD_PANICS} — production resolves with Result and Option): {detail}{more}"
    )

# 4. Guard against silently inflating scripts/size-budget.tsv vs HEAD.
def parse_budget(text: str):
    rows = {}
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split("\t")
        if len(parts) >= 4 and parts[0] not in ("*", "tree", "over"):
            try:
                rows[parts[0]] = tuple(int(p) for p in parts[1:])
            except ValueError:
                pass
    return rows

def read_over_row(text: str):
    for line in text.splitlines():
        if line.startswith("over\t"):
            return {p for p in line.split("\t")[1:] if p}
    return set()

def read_law(text: str):
    for line in text.splitlines():
        if line.startswith("*\t"):
            fields = line.split("\t")
            if len(fields) >= 7 and fields[6].isdigit():
                return int(fields[6])
    return None

# Section 5's law and over list, read once and compared in both places.
budget_path = root / "scripts/size-budget.tsv"
budget_text = budget_path.read_text(encoding="utf-8") if budget_path.is_file() else ""
current_law = read_law(budget_text)
current_over = read_over_row(budget_text)

if os.environ.get("ALLOW_BUDGET_INCREASE") != "1":
    head_budget = subprocess.run(
        ["git", "show", "HEAD:scripts/size-budget.tsv"],
        capture_output=True,
        text=True,
    )
    if head_budget.returncode == 0 and (root / "scripts/size-budget.tsv").is_file():
        old_rows = parse_budget(head_budget.stdout)
        new_rows = parse_budget((root / "scripts/size-budget.tsv").read_text(encoding="utf-8"))
        for path, new_vals in new_rows.items():
            old_vals = old_rows.get(path)
            if old_vals is None:
                continue
            # budgets gain columns over time (parameters and nesting
            # joined 2026-12-15, code lines the same day); only columns
            # both versions carry are comparable, and none of those may
            # grow.
            if any(n > o for o, n in zip(old_vals, new_vals)):
                errors.append(
                    f"scripts/size-budget.tsv: {path} budget increased "
                    f"({'/'.join(map(str, old_vals))} -> {'/'.join(map(str, new_vals))}); "
                    "split code or set ALLOW_BUDGET_INCREASE=1 for an intentional change"
                )
        # the over-1000 list and the shared law are ratchets too: the
        # list only shrinks as refactors pay, the law only tightens.
        # (A HEAD with no over row is the list's first record — the
        # baseline it lands at, not a growth.)
        head_over = read_over_row(head_budget.stdout)
        head_law = read_law(head_budget.stdout)
        if head_over:
            for path in sorted(current_over - head_over):
                errors.append(
                    f"{path} joins the over-1000 list — no file may join it; "
                    f"the list shrinks only as refactors pay"
                )
        if head_law is not None and current_law is not None and current_law > head_law:
            errors.append(
                f"the shared code-line law loosened from {head_law} to {current_law} — it only ever tightens"
            )

# 5. THE 1000-CODE-LINE LAW. A file's size is its CODE lines: blank
# lines and comments — line, block and doc — are not counted.
# scripts/code_lines.py answers the count, the one counter every reader
# shares so clippy, size.sh and arch-check cannot disagree. The shared
# limit is the code-lines field of the '*' row of the budget: NO file
# may exceed 1000 code lines — hard, for every file a change touches
# and for every new file; it replaces the 800-raw-line new-file rule
# (2026-12-15). Files standing over it live in the named 'over' row:
# none may join, none may grow. Refusing a growth is an error naming
# the file, its count and the limit — never a warning.
sys.path.insert(0, str(root / "scripts"))
from code_lines import code_lines

if current_law is None:
    errors.append("scripts/size-budget.tsv carries no shared code-line law in its * row — run scripts/size.sh record")
    current_law = 1000
code_caps = {}
for line in budget_text.splitlines():
    if not line or line.startswith(("#", "*", "tree", "over")):
        continue
    parts = line.split("\t")
    if len(parts) >= 7:
        try:
            code_caps[parts[0]] = int(parts[6])
        except ValueError:
            pass

for rs in sorted((root / "crates").rglob("*.rs")):
    rel = rs.as_posix()
    count = code_lines(rs.read_text(encoding="utf-8", errors="replace"))
    if count > current_law and rel not in current_over:
        errors.append(
            f"{rel}: {count} code lines, over the shared law of {current_law} — "
            "no file may JOIN the over-1000 list; split it before it lands"
        )
    cap = code_caps.get(rel)
    if cap is not None and count > cap:
        errors.append(
            f"{rel}: {count} code lines, over its recorded ceiling of {cap} "
            f"(the shared law is {current_law}) — the code-line ratchet refuses growth"
        )

# 6. THE NEW-CODE AND WORDING LAWS, diff-aware: the new-code law of
# AGENTS.md (at most 5 parameters, at most 3 control-nesting levels for
# new code) counted by the same scripts/nesting.py machinery that
# answers the budget's columns — gate and ratchet cannot disagree — and
# the wording laws (no single-character identifiers; no quoted user's
# words verbatim in code, comments or assert messages) counted by
# scripts/wording.py, whose header documents exactly what each pattern
# refuses. Both are compared between HEAD and the working tree over the
# .rs files a change touches: a move between files keeps a count and is
# allowed; a count growing is refused. What stands today is debt and
# may only go down.
from nesting import over_counts
from wording import one_char_idents, quoted_phrases

def changed_rs_paths():
    paths = set()
    diff = subprocess.run(
        ["git", "diff", "--name-only", "HEAD", "--no-renames", "--", "crates"],
        capture_output=True, text=True,
    )
    paths.update(e for e in diff.stdout.splitlines() if e.endswith(".rs"))
    others = subprocess.run(
        ["git", "ls-files", "--others", "--exclude-standard", "--", "crates"],
        capture_output=True, text=True,
    )
    paths.update(e for e in others.stdout.splitlines() if e.endswith(".rs"))
    return paths

head_counts = [0, 0, 0, 0]  # over-5-params, over-3-nesting, one-char-idents, quoted-phrases
work_counts = [0, 0, 0, 0]
moved = []
for rel in sorted(changed_rs_paths()):
    head_got = subprocess.run(["git", "show", f"HEAD:{rel}"], capture_output=True, text=True)
    head_src = head_got.stdout if head_got.returncode == 0 else ""
    work_file = root / rel
    work_src = work_file.read_text(encoding="utf-8", errors="replace") if work_file.is_file() else ""
    hp, hd = over_counts(head_src)
    hi = len(one_char_idents(head_src))
    hq = len(quoted_phrases(head_src))
    wp, wd = over_counts(work_src)
    wi = len(one_char_idents(work_src))
    wq = len(quoted_phrases(work_src))
    head_counts[0] += hp
    head_counts[1] += hd
    head_counts[2] += hi
    head_counts[3] += hq
    work_counts[0] += wp
    work_counts[1] += wd
    work_counts[2] += wi
    work_counts[3] += wq
    if (wp, wd, wi, wq) != (hp, hd, hi, hq):
        moved.append(f"{rel}: {hp}/{hd}/{hi}/{hq} -> {wp}/{wd}/{wi}/{wq}")

LAW_NAMES = (
    "functions with more than 5 parameters",
    "functions nesting control flow more than 3 levels deep",
    "single-character identifiers",
    "quoted phrases in comments (no quoted user's words verbatim)",
)
for i, law in enumerate(LAW_NAMES):
    if work_counts[i] > head_counts[i]:
        detail = "" if not moved else f" [{'; '.join(moved)}]"
        errors.append(
            f"{law} grew {head_counts[i]} -> {work_counts[i]} between HEAD and the "
            "working tree — AGENTS.md keeps new code within the law; this count only "
            "goes down as refactors pay" + detail
        )

if errors:
    print("arch-check: FAILED", file=sys.stderr)
    for err in errors:
        print(f"  - {err}", file=sys.stderr)
    sys.exit(1)

print(
    f"arch-check: ok (prod #[allow]: {prod_allows}/{MAX_PROD_ALLOWS}, "
    f"#[ignore]: {test_ignores}/{MAX_TEST_IGNORES}, "
    f"prod unwrap/expect/panic: {len(prod_panics)}/{MAX_PROD_PANICS}, "
    f"touched-file counts (params/nesting/one-char/quoted): "
    f"{'/'.join(map(str, work_counts))} vs HEAD {'/'.join(map(str, head_counts))}, "
    f"over the {current_law}-code-line law: {len(current_over)} named file(s), list shrink-only, "
    "boundaries & opencode lock intact)"
)
PY
