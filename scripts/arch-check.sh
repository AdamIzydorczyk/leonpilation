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
MAX_NEW_RS_LINES = 800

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

prod_allows = 0
test_ignores = 0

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

# 4. Guard against silently inflating scripts/size-budget.tsv vs HEAD.
def parse_budget(text: str):
    rows = {}
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split("\t")
        if len(parts) >= 4 and parts[0] not in ("*", "tree"):
            try:
                rows[parts[0]] = tuple(int(p) for p in parts[1:])
            except ValueError:
                pass
    return rows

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
            # joined 2026-12-15); only columns both versions carry are
            # comparable, and none of those may grow.
            if any(n > o for o, n in zip(old_vals, new_vals)):
                errors.append(
                    f"scripts/size-budget.tsv: {path} budget increased "
                    f"({'/'.join(map(str, old_vals))} -> {'/'.join(map(str, new_vals))}); "
                    "split code or set ALLOW_BUDGET_INCREASE=1 for an intentional change"
                )

# 5. Enforce a line-count ceiling on newly added non-test .rs files.
added = subprocess.run(
    ["git", "status", "--porcelain", "--", "crates"],
    capture_output=True,
    text=True,
)
if added.returncode == 0:
    for entry in added.stdout.splitlines():
        if len(entry) < 4:
            continue
        status = entry[:2]
        rel = entry[3:].strip().strip('"')
        if not rel.endswith(".rs"):
            continue
        if status in ("??", "A ", "AM") and "/tests/" not in rel and not rel.endswith("/tests.rs"):
            p = root / rel
            if p.is_file():
                line_count = len(p.read_text(encoding="utf-8").splitlines())
                if line_count > MAX_NEW_RS_LINES:
                    errors.append(
                        f"{rel}: newly added prod file has {line_count} lines "
                        f"(limit for new files: {MAX_NEW_RS_LINES})"
                    )

if errors:
    print("arch-check: FAILED", file=sys.stderr)
    for err in errors:
        print(f"  - {err}", file=sys.stderr)
    sys.exit(1)

print(
    f"arch-check: ok (prod #[allow]: {prod_allows}/{MAX_PROD_ALLOWS}, "
    f"#[ignore]: {test_ignores}/{MAX_TEST_IGNORES}, boundaries & opencode lock intact)"
)
PY
