#!/usr/bin/env python3
# Max control-nesting depth and widest function signature per .rs file,
# for the fifth and sixth columns of the budget in scripts/size.sh (see
# its header for the law).
#
#   usage: nesting.py FNS_TABLE OUT
#     FNS_TABLE: lizard rows as size.sh keeps them
#                ("nloc ccn token param length name@L1-L2@path")
#     OUT:       "path<TAB>max-depth<TAB>max-params", one row per file.
#
#   usage: nesting.py --counts [PATH...]
#     one row per file: "path<TAB>fns-over-5-params<TAB>fns-nesting-over-3"
#     — the new-code law (AGENTS.md: at most 5 parameters, at most 3
#     nesting levels) counted over a whole tree or a file list;
#     scripts/arch-check.sh runs it on HEAD and the working tree and
#     refuses any growth.
#
# Depth: an `{` opening an if/else/for/while/loop/unsafe/const body, a
# match arm (`=> {`), a closure body (`|x| {`), or a bare block counts
# as a level, measured inside each function's range. A function's own
# body brace, struct and type literals, macro-call braces and `match`
# headers (the arm carries that level) are walked but not counted;
# comments, strings, raw strings, char literals and lifetimes hide their
# braces. Parameters: the commas of a signature's paren group, as
# clippy counts them — `self` not counted. Lizard's own PARAM field is
# NOT used: it counts the commas inside tuple types too. Both metrics
# are proxies, not oracles: as with lizard's NLOC and CCN, the ratchet
# is the law, not the number.
import bisect
import sys

KEYWORDS = {"if", "else", "for", "while", "loop", "unsafe", "const"}


def tokenize(src):
    """[(kind, text, start)] over the source, in order: 'word', 'sym',
    and 'fill' for literals (comments dropped) so brace rules never see
    inside them."""
    toks = []
    i, n = 0, len(src)
    ident = lambda k: k.isalnum() or k == "_"
    while i < n:
        c = src[i]
        if src.startswith("//", i):
            j = src.find("\n", i)
            i = n if j < 0 else j
            continue
        if src.startswith("/*", i):
            depth, i = 1, i + 2
            while i < n and depth:
                if src.startswith("/*", i):
                    depth, i = depth + 1, i + 2
                elif src.startswith("*/", i):
                    depth, i = depth - 1, i + 2
                else:
                    i += 1
            continue
        if c in "rb" and (i == 0 or not ident(src[i - 1])):
            j = i
            while j < n and src[j] in "rb":
                j += 1
            m = j
            while m < n and src[m] == "#":
                m += 1
            if m < n and src[m] == '"':
                close = '"' + "#" * (m - j)
                end = src.find(close, m + 1)
                end = n if end < 0 else end + len(close)
                toks.append(("fill", src[i:end], i))
                i = end
                continue
        if c == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            toks.append(("fill", src[i : min(j + 1, n)], i))
            i = j + 1
            continue
        if c == "'":
            # 'x' and '\x' chars, 'a lifetimes, 'lab: labels — none carry braces
            if src.startswith("\\", i + 1) and src[i + 3 : i + 4] == "'":
                toks.append(("fill", src[i : i + 4], i))
                i += 4
                continue
            if src[i + 2 : i + 3] == "'" and not src[i + 1 : i + 2] == "\\":
                toks.append(("fill", src[i : i + 3], i))
                i += 3
                continue
            if src[i + 1 : i + 2].isalpha() or src[i + 1 : i + 2] == "_":
                j = i + 1
                while j < n and ident(src[j]):
                    j += 1
                toks.append(("fill", src[i:j], i))
                i = j
                continue
            i += 1
            continue
        if c.isalpha() or c == "_":
            j = i
            while j < n and ident(src[j]):
                j += 1
            toks.append(("word", src[i:j], i))
            i = j
            continue
        if not c.isspace():
            toks.append(("sym", c, i))
        i += 1
    return toks


def params_at(toks, k):
    """The parameter count of the function whose `fn` keyword is toks[k],
    counted as clippy counts it: commas at the top level of the
    signature's paren group, plus one, with `self` not counted. Generic
    bounds are walked with angle-depth care (`->` is an arrow, not a
    close). Lizard's own PARAM field is NOT used — it counts commas
    inside tuple types. Like the depth metric: a proxy; the ratchet is
    the law."""
    j = k + 1
    while j < len(toks) and toks[j][0] == "word" and toks[j][1] != "fn" and toks[j][1] not in ("(", "<"):
        j += 1  # the name
    angle = 0
    while j < len(toks):
        kind, text = toks[j][0], toks[j][1]
        if kind == "sym" and text == "<":
            angle += 1
        elif kind == "sym" and text == ">" and angle > 0 and toks[j - 1][1] != "-":
            angle -= 1
        elif kind == "sym" and text == "(" and angle == 0:
            break
        j += 1
    if j >= len(toks) or toks[j][1] != "(":
        return 0
    depth, angle, params = 0, 0, 0
    has_content = False
    first_param_word = None
    while j < len(toks):
        kind, text = toks[j][0], toks[j][1]
        if depth > 0 and not (kind == "sym" and text in ("(", ")", "<", ">", ",")):
            if kind != "sym" and not has_content:
                has_content = True
                if first_param_word is None:
                    first_param_word = text
        if kind == "sym":
            if text == "(":
                depth += 1
            elif text == ")":
                depth -= 1
                if depth == 0:
                    if has_content:
                        params += 1
                    break
            elif text == "<" and depth > 0:
                angle += 1
            elif text == ">" and angle > 0 and toks[j - 1][1] != "-":
                angle -= 1
            elif text == "," and depth == 1 and angle == 0 and has_content:
                params += 1
                has_content = False
        j += 1
    params -= 1 if first_param_word == "self" else 0
    return max(params, 0)


def scan(src):
    """Tokenize and walk the file once: (line_at, depth_before, depth_after)
    per token, counting as a level only the braces of if/else/for/while/
    loop/unsafe/const bodies, match arms, closures and bare blocks. A
    control-flow keyword arms the NEXT `{` (its body brace); `=>` arms a
    match arm; a brace right after `|` is a closure body."""
    toks = tokenize(src)
    line_at, depth_before, depth_after = [], [], []
    depth, kw_pending, arm_pending = 0, 0, 0
    prev = None
    line, pos = 0, 0  # incremental line numbering: tokens are in order
    for k, (kind, text, at) in enumerate(toks):
        line += src.count("\n", pos, at)
        pos = at
        line_at.append(line)
        depth_before.append(depth)
        nxt = toks[k + 1][1] if k + 1 < len(toks) else ""
        if kind == "word":
            if text in KEYWORDS and not (text == "if" and prev == ("word", "else")):
                kw_pending += 1
                arm_pending = 0
        elif kind == "sym":
            if text == "=" and nxt == ">":
                arm_pending, kw_pending = arm_pending + 1, 0
            elif text in (",", ";"):
                arm_pending = 0
            elif text == "{":
                closure = prev is not None and prev[0] == "sym" and prev[1] == "|"
                bare = prev is None or prev in (("sym", "{"), ("sym", ";"))
                if kw_pending > 0 or arm_pending > 0 or closure or bare:
                    if kw_pending > 0:
                        kw_pending -= 1
                    arm_pending = 0
                    depth += 1
            elif text == "}":
                depth = max(0, depth - 1)
        prev = (kind, text)
        depth_after.append(depth)
    return toks, line_at, depth_before, depth_after


def file_depths(src, ranges):
    """max counted nesting inside each (start, end) 1-based line range."""
    _toks, line_at, depth_before, depth_after = scan(src)
    line_open, line_peak = {}, {}
    for k in range(len(line_at)):
        ln = line_at[k]
        if ln not in line_open:
            line_open[ln] = depth_before[k]
        line_peak[ln] = max(line_peak.get(ln, 0), depth_after[k])
    best = {}
    for start, end, name in ranges:
        lo = start - 1
        hi = end - 1  # 0-based, inclusive
        k0 = bisect.bisect_left(line_at, lo)
        if k0 >= len(line_at) or line_at[k0] > hi:
            continue
        base = depth_before[k0]
        peak = 0
        for ln in range(line_at[k0], hi + 1):
            if ln in line_peak:
                peak = max(peak, line_peak[ln])
        best[name] = max(best.get(name, 0), max(peak - base, 0))
    return best


def fn_body_span(toks, k):
    """(open, close) token indices of the body brace of the `fn` keyword at
    toks[k], or None when the signature has no body (trait and extern
    declarations). Brace matching runs over the token stream, so strings,
    chars and comments hold no braces here."""
    j = k + 1
    depth_paren = 0
    while j < len(toks):
        kind, text = toks[j][0], toks[j][1]
        if kind == "sym":
            if text == "(":
                depth_paren += 1
            elif text == ")":
                depth_paren -= 1
            elif depth_paren == 0 and text == "{":
                break
            elif depth_paren == 0 and text == ";":
                return None
        j += 1
    if j >= len(toks):
        return None
    start, depth = j, 0
    while j < len(toks):
        kind, text = toks[j][0], toks[j][1]
        if kind == "sym":
            if text == "{":
                depth += 1
            elif text == "}":
                depth -= 1
                if depth == 0:
                    return (start, j)
        j += 1
    return None


def over_counts(src):
    """(fns with more than 5 parameters, fns whose body nests control flow
    more than 3 levels deep) for one file — the NEW-CODE law of AGENTS.md
    counted over an existing tree. Same tokenizer, same params_at and
    scan() depths as the budget's columns above: one machinery, so a gate
    and the ratchet cannot disagree. A proxy like those columns; the
    ratchet is the law, not the number."""
    toks = tokenize(src)
    _toks, _line_at, depth_before, depth_after = scan(src)
    many_params = deep = 0
    for k, (kind, text, _at) in enumerate(toks):
        if kind != "word" or text != "fn":
            continue
        if params_at(toks, k) > 5:
            many_params += 1
        span = fn_body_span(toks, k)
        if span is None:
            continue
        base = depth_before[k]
        peak = max(depth_after[i] for i in range(span[0], span[1] + 1))
        if peak - base > 3:
            deep += 1
    return many_params, deep


def main():
    if len(sys.argv) > 1 and sys.argv[1] == "--counts":
        # usage: nesting.py --counts [PATH...] — "path<TAB>params>5<TAB>depth>3"
        # per file (no PATHs: every .rs under crates/). The new-code law
        # read off one tree; scripts/arch-check.sh compares HEAD and the
        # working tree with these numbers.
        import pathlib

        paths = sys.argv[2:] or sorted(str(p) for p in pathlib.Path("crates").rglob("*.rs"))
        for path in paths:
            try:
                src = open(path, encoding="utf-8", errors="replace").read()
            except OSError:
                continue
            many_params, deep = over_counts(src)
            print(f"{path}\t{many_params}\t{deep}")
        return
    fns_path, out_path = sys.argv[1], sys.argv[2]
    ranges = {}
    for line in open(fns_path, encoding="utf-8"):
        parts = line.split()
        if len(parts) < 6 or parts[5].count("@") < 2:
            continue
        seg = parts[5].split("@")
        if len(seg) < 3:
            continue
        span = seg[1].split("-")
        if len(span) != 2 or not span[0].isdigit() or not span[1].isdigit():
            continue
        ranges.setdefault(seg[2], []).append((int(span[0]), int(span[1]), parts[5]))
    result = {}
    for path, rs in sorted(ranges.items()):
        try:
            src = open(path, encoding="utf-8", errors="replace").read()
        except OSError:
            continue
        depth = 0
        for _name, d in file_depths(src, rs).items():
            depth = max(depth, d)
        # params are counted off the file itself, not the table — this
        # also covers signatures lizard's rust parser missed.
        toks = tokenize(src)
        params = 0
        for k, (kind, text, _at) in enumerate(toks):
            if kind == "word" and text == "fn":
                params = max(params, params_at(toks, k))
        if depth or params:
            result[path] = (depth, params)
    with open(out_path, "w", encoding="utf-8") as fh:
        for path, (depth, params) in sorted(result.items()):
            fh.write(f"{path}\t{depth}\t{params}\n")


if __name__ == "__main__":
    main()
