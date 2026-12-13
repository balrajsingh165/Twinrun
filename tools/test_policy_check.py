"""Tests for the source policy checker.
Each case feeds a small source text to the checker and inspects the reported problems.
"""

from __future__ import annotations

import unittest

from policy_check import check_python, check_rust

DOCUMENTED = (
    "/// Adds one.\n/// Saturates at the maximum.\nfn add(x: u8) -> u8 { x.saturating_add(1) }\n"
)


class RustCommentTests(unittest.TestCase):
    """Comment detection in Rust source.
    Literals that merely contain slashes must never be reported.
    """

    def test_ordinary_comments_are_reported(self) -> None:
        """Line comments, four-slash comments and block comments are all rejected.
        Each is reported on the line where it starts.
        """
        text = DOCUMENTED + "// note\n//// banner\n/* block\n   more */\n/** doc block */\n"
        lines = [line for line, message in check_rust(text) if "ordinary comment" in message]
        self.assertEqual(lines, [4, 5, 6, 8])

    def test_literals_are_not_comments(self) -> None:
        """Slashes inside strings, raw strings and character literals are not comments.
        Lifetimes must not be mistaken for the start of a character literal.
        """
        body = (
            'const URL: &str = "https://example.com/a//b";\n'
            'const RAW: &str = r#"// "quoted" /* text */"#;\n'
            "const SLASH: char = '/';\n"
            "const QUOTE: char = '\\'';\n"
            'const ESCAPED: &str = "a \\" // b";\n'
            "struct Holder<'a>(&'a str);\n"
        )
        self.assertEqual(check_rust(body), [])


class RustDocstringTests(unittest.TestCase):
    """Docstring presence and size in Rust source.
    Functions need two to three lines; fields and variants may use one.
    """

    def test_documented_function_passes(self) -> None:
        """A two-line docstring satisfies the rule, with or without attributes.
        A multi-line attribute between docstring and function is allowed.
        """
        attributed = DOCUMENTED.replace(
            "fn add", '#[expect(\n    lint,\n    reason = "[x"\n)]\nfn add'
        )
        self.assertEqual(check_rust(DOCUMENTED), [])
        self.assertEqual(check_rust(attributed), [])

    def test_missing_docstring_is_reported(self) -> None:
        """A function without a docstring is rejected, including trait methods.
        A blank line between docstring and function detaches the docstring.
        """
        self.assertEqual(check_rust("fn bare() {}\n"), [(1, "function has no docstring")])
        detached = "/// One.\n/// Two.\n\nfn detached() {}\n"
        self.assertEqual(check_rust(detached), [(4, "function has no docstring")])

    def test_docstring_size_is_enforced(self) -> None:
        """Docstrings of one or four lines on an item are rejected.
        Module docstrings follow the same two-to-three line rule.
        """
        short = "/// Only one line.\nfn short() {}\n"
        long = "/// One.\n/// Two.\n/// Three.\n/// Four.\nstruct Long;\n"
        module = "//! Only one line.\n\n" + DOCUMENTED
        self.assertEqual(check_rust(short), [(2, "docstring has 1 lines, expected 2 to 3")])
        self.assertEqual(check_rust(long), [(5, "docstring has 4 lines, expected 2 to 3")])
        self.assertEqual(check_rust(module), [(1, "module docstring has 1 lines, expected 2 to 3")])

    def test_members_may_use_one_line(self) -> None:
        """Struct fields and enum variants may carry a single-line docstring.
        The enclosing type still needs two to three lines.
        """
        text = "/// A point.\n/// Immutable.\nstruct Point {\n    /// Horizontal position.\n    x: u8,\n}\n"
        self.assertEqual(check_rust(text), [])


class PythonPolicyTests(unittest.TestCase):
    """Comment and docstring rules in Python source.
    The standard tokenizer and syntax tree make these checks exact.
    """

    def test_compliant_module_passes(self) -> None:
        """A module whose every scope has a two-line docstring is accepted.
        A hash inside a string literal is not a comment.
        """
        text = '"""Module.\nSecond line.\n"""\n\n\ndef f() -> str:\n    """Return a hash.\n    Second line.\n    """\n    return "#"\n'
        self.assertEqual(check_python(text), [])

    def test_violations_are_reported(self) -> None:
        """Comments and missing or undersized docstrings are each reported.
        Problems are returned in line order.
        """
        text = '"""Module."""\nx = 1  # note\n\n\ndef f() -> None:\n    pass\n'
        messages = [message.split(";")[0].split(",")[0] for _, message in check_python(text)]
        self.assertEqual(messages, ["docstring has 1 lines", "comment", "docstring has 0 lines"])


if __name__ == "__main__":
    unittest.main()
