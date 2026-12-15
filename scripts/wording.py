#!/usr/bin/env python3
# The wording counters — the two AGENTS.md laws of 2026-12-15 that no
# compiler can see, counted conservatively so the checks cannot disagree
# with any reader. scripts/arch-check.sh compares both between HEAD and
# the working tree and refuses any growth; the counts only go down as
# code is rewritten to state its rules in its own words.
#
# one_char_idents — NO SINGLE-CHARACTER IDENTIFIERS: every variable,
# parameter, closure argument and field named in full words. What this
# counter REFUSES: any one-letter identifier the tokenizer sees —
# a closure writing |s|, a destructuring `let [a, b, c, d]`, a field
# named x. What it does not count: `_` (a wildcard, not a name), the
# prefixes of byte literals (b'0', b"text") and the `e` of scientific
# notation (1e-3) — those are literal fragments, not identifiers.
#
# quoted_phrases — NO QUOTED USER'S WORDS VERBATIM: no prompt text
# quoted in code, comments or assert messages; state the rule asked for
# in plain terms, carry provenance by a dated docs/JOURNAL.md citation.
# What this counter REFUSES, deliberately conservatively: a double-
# quoted phrase of three or more word-like tokens sitting in a comment
# — the shape a user's words take when they are pasted into code
# ("birds are bit to fast", "long pressing shouldnt work like packa").
# Comments are where quoted answers actually sit; an assert message
# states the law in the project's own words and belongs to the test.
# The counter does not claim to find every paraphrase — it finds the
# quoted shape, and a rewrite that states the rule plainly is what
# lowers it.
import re
import sys

sys.path.insert(0, str(__import__("pathlib").Path(__file__).resolve().parent))
from nesting import tokenize  # noqa: E402 — the shared tokenizer lives beside this file

QUOTED_PHRASE = re.compile(r'"([^"\n]{10,})"')
WORDISH = re.compile(r"[A-Za-z][A-Za-z'’,.!?-]*")
COMMENT = re.compile(r"^(//|///|//!|/\*|\*)")


def _fills_string_or_char(next_token):
    return next_token is not None and next_token[1][:1] in ("'", '"')


def _is_exponent(text, prev_token, next_token):
    if text not in ("e", "E"):
        return False
    prev_text = prev_token[1] if prev_token else ""
    next_text = next_token[1] if next_token else ""
    return (prev_text.isdigit() or prev_text.endswith((".0", "0"))) and (
        next_text[:1].isdigit() or (next_text in ("-", "+"))
    )


def one_char_idents(src):
    """One-letter identifier tokens in the source (see the header)."""
    toks = tokenize(src)
    hits = []
    for k, (kind, text, at) in enumerate(toks):
        if kind != "word" or len(text) != 1 or text == "_":
            continue
        if text in ("b", "r") and _fills_string_or_char(toks[k + 1] if k + 1 < len(toks) else None):
            continue
        if _is_exponent(text, toks[k - 1] if k else None, toks[k + 1] if k + 1 < len(toks) else None):
            continue
        hits.append((at, text))
    return hits


def _phrase_words(phrase):
    tokens = [t for t in WORDISH.findall(phrase) if len(t) > 1]
    return len(tokens) >= 3


def quoted_phrases(src):
    """Quoted phrases of three or more words sitting in comments (see
    the header)."""
    lines = src.splitlines()
    hits = []
    for n, line in enumerate(lines, 1):
        if not COMMENT.match(line.strip()):
            continue
        for m in QUOTED_PHRASE.finditer(line):
            if _phrase_words(m.group(1)):
                hits.append((n, m.group(1)))
    return hits


def main():
    """usage: wording.py [PATH...] — 'path<TAB>one-char-idents<TAB>quoted-phrases'
    (no PATHs: every .rs under crates/)."""
    import pathlib

    paths = sys.argv[1:] or sorted(str(p) for p in pathlib.Path("crates").rglob("*.rs"))
    for path in paths:
        try:
            src = open(path, encoding="utf-8", errors="replace").read()
        except OSError:
            continue
        print(f"{path}\t{len(one_char_idents(src))}\t{len(quoted_phrases(src))}")


if __name__ == "__main__":
    main()
