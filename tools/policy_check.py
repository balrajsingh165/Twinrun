"""Enforce the Twinrun source policy on every Rust and Python file in the repository.
Rejects ordinary comments and requires a short docstring on every function, class and module.
"""

from __future__ import annotations

import ast
import io
import os
import re
import sys
import tokenize
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKIPPED_DIRECTORIES = frozenset({".git", ".venv", "__pycache__", "node_modules", "target"})
DOC_MIN = 2
DOC_MAX = 3
MEMBER_DOC_MIN = 1
RAW_STRING = re.compile(r'b?r(#*)"')
FUNCTION = re.compile(r"^(pub(\([^)]*\))?\s+)?((const|async|unsafe)\s+)*fn\s+\w+")
ITEM = re.compile(
    r"^(pub(\([^)]*\))?\s+)?((const|async|unsafe)\s+)*"
    r"(fn|struct|enum|union|trait|type|mod|static|const|impl|use)\b"
)

Problem = tuple[int, str]


class RustScanner:
    """Single-pass lexer that finds ordinary comments in Rust source.
    It blanks string and character literals so later line checks see only code.
    """

    def __init__(self, text: str) -> None:
        """Prepare a scan over `text`.
        The sanitized copy starts identical to the input and is blanked in place.
        """
        self.text = text
        self.sanitized = list(text)
        self.comment_lines: list[int] = []
        self.position = 0

    def scan(self) -> tuple[list[str], list[int]]:
        """Scan the whole text once from start to end.
        Returns the sanitized lines and the line numbers of ordinary comments.
        """
        while self.position < len(self.text):
            self.position = self.step(self.position)
        return "".join(self.sanitized).split("\n"), self.comment_lines

    def step(self, start: int) -> int:
        """Consume one lexical element beginning at `start`.
        Returns the position of the next element, always greater than `start`.
        """
        text = self.text
        if text.startswith("//", start):
            return self.line_comment(start)
        if text.startswith("/*", start):
            return self.block_comment(start)
        if text[start] == '"':
            return self.blank(start + 1, self.string_end(start + 1))
        if text[start] == "'":
            return self.character(start)
        raw = RAW_STRING.match(text, start)
        if raw and not self.inside_identifier(start):
            closing = text.find('"' + raw[1], raw.end())
            end = len(text) if closing == -1 else closing
            return self.blank(raw.end(), end) + len(raw[1])
        return start + 1

    def inside_identifier(self, start: int) -> bool:
        """Report whether `start` continues an identifier rather than beginning a token.
        Prevents names ending in `r` from being read as raw string prefixes.
        """
        previous = self.text[start - 1] if start else " "
        return previous.isalnum() or previous == "_"

    def line_of(self, position: int) -> int:
        """Return the one-based line number of `position`.
        Computed on demand because violations are rare.
        """
        return self.text.count("\n", 0, position) + 1

    def line_comment(self, start: int) -> int:
        """Consume a `//` comment and record it unless it is a doc comment.
        Doc comments are `///` or `//!`; four slashes are an ordinary comment.
        """
        end = self.text.find("\n", start)
        end = len(self.text) if end == -1 else end
        outer = self.text.startswith("///", start) and not self.text.startswith("////", start)
        if outer or self.text.startswith("//!", start):
            return end
        self.comment_lines.append(self.line_of(start))
        self.blank(start, end)
        return end

    def block_comment(self, start: int) -> int:
        """Consume a `/* */` comment and record it.
        Block comments are never permitted, including block doc comments.
        """
        closing = self.text.find("*/", start + 2)
        end = len(self.text) if closing == -1 else closing + 2
        self.comment_lines.append(self.line_of(start))
        self.blank(start, end)
        return end

    def string_end(self, start: int) -> int:
        """Return the position of the quote closing a string whose body begins at `start`.
        Backslash escapes are skipped so an escaped quote does not end the string.
        """
        position = start
        while position < len(self.text) and self.text[position] != '"':
            position += 2 if self.text[position] == "\\" else 1
        return min(position, len(self.text))

    def character(self, start: int) -> int:
        """Consume a character literal, or step over the quote of a lifetime.
        A literal is a quote, one character or one escape, and a closing quote.
        """
        text = self.text
        if text.startswith("\\", start + 1):
            closing = text.find("'", start + 3)
            end = len(text) if closing == -1 else closing
            return self.blank(start + 1, end)
        if text.startswith("'", start + 2):
            return self.blank(start + 1, start + 2)
        return start + 1

    def blank(self, start: int, end: int) -> int:
        """Replace the characters in `start..end` with spaces, keeping newlines.
        Returns the position just past the delimiter that follows the range.
        """
        for index in range(start, min(end, len(self.text))):
            if self.sanitized[index] != "\n":
                self.sanitized[index] = " "
        return end + 1


def bracket_depth(line: str) -> int:
    """Return how many attribute brackets `line` leaves open.
    A positive result means the attribute continues on the following lines.
    """
    return max(0, line.count("[") - line.count("]"))


def judge_block(length: int, line: str) -> str | None:
    """Judge the doc block of `length` lines that precedes the code line `line`.
    Returns a message when the block is missing or has the wrong size.
    """
    minimum = DOC_MIN if ITEM.match(line) else MEMBER_DOC_MIN
    if length == 0:
        return "function has no docstring" if FUNCTION.match(line) else None
    if minimum <= length <= DOC_MAX:
        return None
    return f"docstring has {length} lines, expected {minimum} to {DOC_MAX}"


def check_rust_docs(lines: list[str]) -> list[Problem]:
    """Check docstring presence and size over sanitized Rust lines.
    Attributes may sit between a docstring and its item; blank lines may not.
    """
    problems: list[Problem] = []
    outer = inner = depth = 0
    for number, raw in enumerate([*lines, ""], 1):
        line = raw.strip()
        if depth:
            depth = max(0, depth + line.count("[") - line.count("]"))
        elif line.startswith("//!"):
            inner += 1
        elif line.startswith("///"):
            outer += 1
        elif line.startswith(("#[", "#![")):
            depth = bracket_depth(line)
        else:
            if inner and not DOC_MIN <= inner <= DOC_MAX:
                message = f"module docstring has {inner} lines, expected {DOC_MIN} to {DOC_MAX}"
                problems.append((number - 1, message))
            message = judge_block(outer, line) if line else None
            if message:
                problems.append((number, message))
            outer = inner = 0
    return problems


def check_rust(text: str) -> list[Problem]:
    """Apply the comment and docstring rules to one Rust source file.
    Returns line-numbered problems in file order.
    """
    lines, comment_lines = RustScanner(text).scan()
    problems = [(line, "ordinary comment; use a docstring or remove it") for line in comment_lines]
    return sorted(problems + check_rust_docs(lines))


def check_python(text: str) -> list[Problem]:
    """Apply the comment and docstring rules to one Python source file.
    Every module, class and function needs a two-to-three line docstring.
    """
    problems: list[Problem] = [
        (token.start[0], "comment; use a docstring or remove it")
        for token in tokenize.generate_tokens(io.StringIO(text).readline)
        if token.type == tokenize.COMMENT
    ]
    documented = (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)
    for node in ast.walk(ast.parse(text)):
        if isinstance(node, documented):
            docstring = ast.get_docstring(node) or ""
            length = sum(1 for line in docstring.splitlines() if line.strip())
            if not DOC_MIN <= length <= DOC_MAX:
                message = f"docstring has {length} lines, expected {DOC_MIN} to {DOC_MAX}"
                problems.append((getattr(node, "lineno", 1), message))
    return sorted(problems)


def source_files(root: Path) -> list[Path]:
    """List every Rust and Python file under `root`, in a stable order.
    Build output, virtual environments and version-control data are skipped.
    """
    found: list[Path] = []
    for directory, names, files in os.walk(root):
        names[:] = sorted(name for name in names if name not in SKIPPED_DIRECTORIES)
        found.extend(
            Path(directory) / name for name in sorted(files) if name.endswith((".rs", ".py"))
        )
    return found


def main() -> int:
    """Check every source file and print one line for each problem.
    Returns a process exit code: zero when the policy holds, one otherwise.
    """
    failures = 0
    for path in source_files(ROOT):
        text = path.read_text(encoding="utf-8")
        problems = check_rust(text) if path.suffix == ".rs" else check_python(text)
        for line, message in problems:
            print(f"{path.relative_to(ROOT).as_posix()}:{line}: {message}")
        failures += len(problems)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
