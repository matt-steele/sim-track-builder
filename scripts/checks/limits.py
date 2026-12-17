"""Size limits from the dev bible: files at most 250 code lines, functions under 50 lines.

Code lines exclude blank lines, comment lines and docstrings. Function length counts
every line from `def` to the end of the body. Tests are exempt from the function
limit, as upstream.

    python scripts/checks/limits.py PATH...
"""

from __future__ import annotations

import ast
import io
import sys
import tokenize
from collections.abc import Iterator, Sequence
from pathlib import Path

MAX_FILE_CODE_LINES = 250
"""Most code lines a file may have."""
MAX_FUNCTION_LINES = 49
"""Most lines a function may span ("under 50")."""
TEST_DIR = "tests"
"""Folder whose files are exempt from the function limit."""


def code_lines(source: str) -> int:
    """Lines of `source` holding code: not blank, not only a comment, not a docstring."""
    lines: set[int] = set()
    skipped = {
        tokenize.COMMENT,
        tokenize.NL,
        tokenize.NEWLINE,
        tokenize.INDENT,
        tokenize.DEDENT,
        tokenize.ENDMARKER,
        tokenize.ENCODING,
    }
    for token in tokenize.generate_tokens(io.StringIO(source).readline):
        if token.type not in skipped:
            lines.update(range(token.start[0], token.end[0] + 1))
    return len(lines - docstring_lines(source))


def docstring_lines(source: str) -> set[int]:
    """Line numbers taken by module, class and function docstrings."""
    found: set[int] = set()
    for node in ast.walk(ast.parse(source)):
        body = getattr(node, "body", None)
        if not isinstance(body, list) or not body:
            continue
        first = body[0]
        is_text = isinstance(first, ast.Expr) and isinstance(first.value, ast.Constant)
        if is_text and isinstance(first.value.value, str):
            found.update(range(first.lineno, (first.end_lineno or first.lineno) + 1))
    return found


def long_functions(source: str) -> Iterator[tuple[str, int]]:
    """(name, line count) of each function spanning more than `MAX_FUNCTION_LINES`."""
    for node in ast.walk(ast.parse(source)):
        if isinstance(node, ast.FunctionDef | ast.AsyncFunctionDef):
            span = (node.end_lineno or node.lineno) - node.lineno + 1
            if span > MAX_FUNCTION_LINES:
                yield node.name, span


def problems(path: Path) -> list[str]:
    """Every limit `path` breaks, as messages."""
    source = path.read_text(encoding="utf-8")
    found = []
    count = code_lines(source)
    if count > MAX_FILE_CODE_LINES:
        found.append(f"{path}: {count} code lines (limit {MAX_FILE_CODE_LINES})")
    if TEST_DIR not in path.parts:
        for name, span in long_functions(source):
            found.append(f"{path}: {name} spans {span} lines (limit {MAX_FUNCTION_LINES})")
    return found


def python_files(path: Path) -> list[Path]:
    """`path` itself if it is a `.py` file, else every `.py` file under it."""
    return [path] if path.suffix == ".py" else sorted(path.rglob("*.py"))


def main(argv: Sequence[str]) -> int:
    """Checks every `.py` file under the given paths; 1 if any breaks a limit."""
    files = sorted(f for arg in argv for f in python_files(Path(arg)))
    found = [message for path in files for message in problems(path)]
    for message in found:
        print(message)
    print(f"limits: {len(files)} files, {len(found)} problems")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
