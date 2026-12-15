#!/usr/bin/env python3
# The code-line counter — one counter, shared by every reader (clippy,
# scripts/size.sh, scripts/arch-check.sh cannot disagree about it).
#
#   usage: code_lines.py [PATH...]     one row per .rs: "path<TAB>code-lines"
#                                     (no PATHs: every .rs under crates/)
#
# A file's size is its CODE lines: blank lines and comments — line, block
# and doc — are not counted. A line carrying code after a trailing comment
# is code; a line inside a multi-line string is code (part of a token).
# The counter reuses scripts/nesting.py's tokenizer: it drops comments
# whole and hides string, char and lifetime contents, so the lines its
# tokens touch are exactly the code lines. Like every number in the
# ratchet: a proxy; the ratchet is the law, not the number.
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from nesting import tokenize  # noqa: E402 — the shared tokenizer lives beside this file


def code_lines(src):
    """Count of lines carrying at least one token (comment-free by the
    tokenizer; strings count as code, including every line a multi-line
    string spans)."""
    lines = set()
    pos = 0
    line = 0
    for _kind, text, at in tokenize(src):
        line += src.count("\n", pos, at)
        pos = at
        lines.update(range(line, line + text.count("\n") + 1))
    return len(lines)


def main():
    paths = sys.argv[1:]
    if not paths:
        paths = sorted(str(p) for p in pathlib.Path("crates").rglob("*.rs"))
    for path in paths:
        try:
            src = open(path, encoding="utf-8", errors="replace").read()
        except OSError:
            continue
        print(f"{path}\t{code_lines(src)}")


if __name__ == "__main__":
    main()
