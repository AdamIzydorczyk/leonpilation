#!/usr/bin/env python3
# The code-citation resolver, run by scripts/refs-check.sh.
#
# Every backticked dotted name (`gadgets::loosen_row`,
# `Gadget::answer_the_wall`, `level::ObjectRole`) in tracked prose —
# docs, comments, scripts — must resolve to a real module, function,
# method, constant, field or enum variant under crates/, or the tree is
# refused. The 2026-12-15 sitting renamed and removed symbols that docs
# and recipe comments kept citing, and no check saw it; that gap is this
# gate. A doc that intentionally cites a superseded name must say so in
# the words `cited as replaced` on that line or the one before — the
# same standing-exception convention as the rest of refs-check.
#
# What resolves:
#   * a sequence the code itself writes: every `X::Y` adjacency in the
#     citation appears in some .rs under crates/ (this covers real
#     qualified paths, associated items, enum variants, and namespaced
#     tool names like `clippy::too_many_lines` — the code using a name
#     is the existence proof); or
#   * the final name is DEFINED in the subtree the prefix names: the
#     prefix walks module paths (short names, as the docs cite them) or
#     a type name, and the item sits in that module's file, any module
#     directory under it (impls live in sibling files — `Lion` methods
#     ride in `lion/ride.rs`), or an inline `mod` inside it (the test
#     modules). "Defined" is fn/type/const/static/mod/variant/field
#     declarations in that file.
# Docs cite modules by their short name (`combat::answer_the_crowns`,
# not the crate-qualified path), so the walk matches last segments —
# what it must never do is accept a name defined nowhere.
#
# Like every check here: it reads comment text in .rs (a string literal
# on a code line is that test's data) and non-fenced text elsewhere;
# the dated records (docs/JOURNAL.md, docs/archive/) may name things
# that no longer exist; and this script is not its own input — its
# lines ARE the patterns, exactly as with refs-check.sh itself.
import collections
import pathlib
import re
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from nesting import tokenize  # noqa: E402 — the shared tokenizer lives beside this file

CR = pathlib.Path("crates")

pair_used = set()                     # (X, Y) qualified sequences the code writes
defs = collections.defaultdict(set)   # module path -> names defined in its file
type_modules = collections.defaultdict(set)  # type name -> module paths defining it
crate_defs = collections.defaultdict(set)    # crate -> names defined anywhere in it
string_constants = set()              # short string literals — the record grammar the parsers match
crates = set()
mod_decls = set()                     # full paths of declared modules, file-based and inline

DEF_PATTERNS = (
    re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+|async\s+)*fn\s+([A-Za-z_][A-Za-z0-9_]*)"),
    re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum|union|trait)\s+([A-Za-z_][A-Za-z0-9_]*)"),
    re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const|static|type)\s+([A-Za-z_][A-Za-z0-9_]*)"),
    re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:#\[cfg\([^\)]*\)\]\s*)?mod\s+([a-z_][a-z0-9_]*)"),
    re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?([a-z_][a-z0-9_]*)\s*:\s*[A-Za-z(_\[&]"),  # struct fields
    re.compile(r"^\s{4,}([A-Z][A-Za-z0-9_]*)(?:\s*[,(]|$)"),                          # enum variants
)
TYPE_RE = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum|union|trait)\s+([A-Za-z_][A-Za-z0-9_]*)", re.M)


def module_of(rel):
    """The module path a file's own comments belong to, mirroring
    index_tree's naming (crates/<crate>/src/… or tests/…)."""
    parts = pathlib.Path(rel).parts
    if not parts or parts[0] != "crates":
        return None
    parts = parts[1:]
    if len(parts) < 2 or parts[1] not in ("src", "tests"):
        return None
    body = [p for p in parts[2:-1]]
    stem = "" if parts[-1] == "mod.rs" else parts[-1][:-3]
    return "::".join([parts[0]] + body + ([stem] if stem else []))


def index_tree():
    for rs in sorted(CR.rglob("*.rs")):
        parts = list(rs.relative_to(CR).parts)
        if len(parts) < 2 or parts[1] not in ("src", "tests"):
            continue
        body = [p for p in parts[2:-1]]
        stem = "" if parts[-1] == "mod.rs" else parts[-1][:-3]
        mod = "::".join([parts[0]] + body + ([stem] if stem else []))
        crates.add(parts[0])
        src = rs.read_text(encoding="utf-8", errors="replace")
        # Use sites come from CODE, not comments — the tokenizer drops
        # comments and literals, so a doc comment cannot cite itself
        # into existence: only the compiler seeing a qualified name is
        # an existence proof for it.
        toks = tokenize(src)
        for k in range(len(toks) - 3):
            if (toks[k][0] == "word" and toks[k + 1][0] == "sym" and toks[k + 1][1] == ":"
                    and toks[k + 2][0] == "sym" and toks[k + 2][1] == ":"
                    and toks[k + 3][0] == "word"):
                pair_used.add((toks[k][1], toks[k + 3][1]))
        for m in re.finditer(r'"([^"\n]{2,40})"', src):
            string_constants.add(m.group(1))
        # `use path::{A, B};` — the braces carry the same qualification.
        for m in re.finditer(r"use\s+([\w:]+?)::\{([^}]*)\}", src):
            head = m.group(1).split("::")[-1].strip()
            for item in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", m.group(2)):
                pair_used.add((head, item))
        for line in src.splitlines():
            for pat in DEF_PATTERNS:
                m = pat.match(line)
                if m:
                    defs[mod].add(m.group(1))
        for m in TYPE_RE.finditer(src):
            type_modules[m.group(1)].add(mod)
        # inline modules: `mod name {` contents live in this file, so the
        # subtree of the declared name is its file's definitions.
        for m in re.finditer(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:#\[cfg\([^\)]*\)\]\s*)?mod\s+([a-z_][a-z0-9_]*)\s*\{", src, re.M):
            mod_decls.add(mod + "::" + m.group(1))
            defs[mod + "::" + m.group(1)] |= defs[mod]
    for mod, names in defs.items():
        crate_defs[mod.split("::")[0]] |= names
    # A declared module is a definition its parent carries: `super::level_records`
    # and `present::hud` name the module itself, and a module IS such a thing.
    for mod in list(defs):
        parent, _, stem = mod.rpartition("::")
        if parent:
            defs[parent].add(stem)


def subtree_defs(mod):
    out = set(defs.get(mod, ()))
    prefix = mod + "::"
    for other, names in defs.items():
        if other.startswith(prefix):
            out |= names
    return out


def resolves(cite, file_mod=None):
    segs = cite.split("::")
    rooted = segs[:1] == ["crate"]
    while segs[:1] == ["crate"]:
        segs = segs[1:]
    if all((a, b) in pair_used for a, b in zip(segs, segs[1:])):
        return True
    *prefix, last = segs
    # The code itself spells the final qualified step somewhere: `X::last`
    # appears in some .rs — an existence proof for this item under this
    # prefix (this is also how external chains the code calls,
    # `std::env::set_current_dir`, answer).
    if prefix and (prefix[-1], last) in pair_used:
        return True
    # Record grammar: the original game's record kinds and fields live as
    # the string constants the parsers match on — `PILAGEN::A_GEN` names
    # real symbols of the data layer when the code carries every segment.
    if all(s in string_constants for s in segs):
        return True
    # Module-subtree reading: a comment standing inside its own file may
    # name that file's module — `Self::item`, `super::sibling` and
    # `crate::item` are that form — so those citations start from the
    # file's own module. Every other prefix walks module paths (short
    # names, as the docs cite them; crate names seed the walk) and type
    # names; the final name must then live in a module subtree reached,
    # or — for a type prefix, whose impls ride in sibling modules —
    # anywhere in that type's crate.
    module_contexts, type_crates = set(), set()
    if file_mod and (rooted or any(s.lower() in ("self", "super") for s in prefix)):
        module_contexts = {file_mod}
    for seg in prefix:
        if seg.lower() == "self":
            continue
        if seg.lower() == "super":
            module_contexts = {m.rpartition("::")[0] for m in module_contexts}
            continue
        if not module_contexts and seg in crates:
            module_contexts = {seg} | {m for m in defs if m.startswith(seg + "::")}
            continue
        if module_contexts:
            narrowed = {m for m in defs if any(
                m.startswith(c + "::") and m.split("::")[-1] == seg for c in module_contexts
            )}
            if not narrowed and any(c + "::" + seg in mod_decls for c in module_contexts):
                continue  # an inline mod: its contents live in the module's own file
        else:
            narrowed = {m for m in defs if m.split("::")[-1] == seg}
        if narrowed:
            module_contexts = narrowed
            continue
        if seg in type_modules:
            type_crates |= {m.split("::")[0] for m in type_modules[seg]}
            continue
        return False
    for ctx in module_contexts:
        if last in subtree_defs(ctx):
            return True
    for crate in type_crates:
        if last in crate_defs.get(crate, ()):
            return True
    return False


CITE_RE = re.compile(r"`([A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z0-9_]+)+)`")
EXCLUDED = re.compile(r"^(docs/JOURNAL\.md|docs/archive/|\.opencode/|assets_cooked/|data/|scripts/refs-check\.sh$|scripts/cites\.py$)")
TRACKED = re.compile(r"\.(rs|md|sh|toml)$")
COMMENT = re.compile(r"^\s*(//|///|//!|/\*|\*)")


def scanned_files():
    listed = subprocess.run(["git", "ls-files"], capture_output=True, text=True).stdout.split("\n")
    return [f for f in listed if TRACKED.search(f) and not EXCLUDED.search(f)]


def exception(lines, n):
    return "refs-check: named exception" in lines[n - 1] or (n >= 2 and "refs-check: named exception" in lines[n - 2])


def superseded(lines, n):
    marker = "cited as replaced"
    return marker in lines[n - 1].lower() or (n >= 2 and marker in lines[n - 2].lower())


def main():
    index_tree()
    fails = 0
    for path in scanned_files():
        try:
            lines = open(path, encoding="utf-8", errors="replace").read().splitlines()
        except OSError:
            continue
        file_mod = module_of(path) if path.endswith(".rs") else None
        fences = []
        if path.endswith(".md"):
            open_fence = None
            for n, line in enumerate(lines, 1):
                if line.startswith("```"):
                    if open_fence is None:
                        open_fence = n
                    else:
                        fences.append((open_fence, n))
                        open_fence = None
        for n, line in enumerate(lines, 1):
            if any(a <= n <= b for a, b in fences):
                continue
            if path.endswith(".rs") and not COMMENT.match(line):
                continue
            for m in CITE_RE.finditer(line):
                cite = m.group(1)
                if resolves(cite, file_mod):
                    continue
                if exception(lines, n) or superseded(lines, n):
                    continue
                print(f"dangling: {path}:{n}: code citation '{cite}' matches no module, fn, method, "
                      "constant, field or variant under crates/ — repoint it, or mark it 'cited as replaced'",
                      file=sys.stderr)
                fails += 1
    if fails:
        print(f"cites: {fails} unresolved code citation(s)", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
