"""Render real twinrun sessions as terminal-style SVG images for the documentation site.
Every image shows a command run in a scratch directory and its exact output and exit code.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from xml.sax.saxutils import escape

CHAR_WIDTH = 8.4
LINE_HEIGHT = 20
TITLE_HEIGHT = 36
PADDING = 18
MAX_COMMAND_WIDTH = 92
MAX_OUTPUT_WIDTH = 104
MAX_JSON_LINES = 34
DEMO = "twinrun-demo"
COMPARE = [
    "compare",
    "--copybook",
    f"{DEMO}/ACCOUNT.cpy",
    "--legacy",
    f"{DEMO}/legacy.dat",
    "--target",
    f"{DEMO}/target.dat",
    "--key",
    "ACCT-ID",
    "--codepage",
    "CP037",
    "--byte-order",
    "big",
    "--ignore",
    "RUN-STAMP",
]


@dataclass(frozen=True)
class Scene:
    """One image: a file name, a window title and the commands it shows.
    Commands run in order in the same scratch directory.
    """

    name: str
    title: str
    commands: tuple[tuple[str, ...], ...]
    pretty_json: bool = False


SCENES = (
    Scene("verify.svg", "Check the installation", (("version",), ("help",))),
    Scene("demo.svg", "Create demo files", (("demo", DEMO),)),
    Scene("layout.svg", "Read a copybook", (("layout", "--copybook", f"{DEMO}/ACCOUNT.cpy"),)),
    Scene("compare.svg", "Compare legacy and target", (tuple(COMPARE),)),
    Scene(
        "compare-clean.svg",
        "Compare a file with itself",
        (tuple(arg.replace("target.dat", "legacy.dat") for arg in COMPARE),),
    ),
    Scene(
        "compare-json.svg",
        "JSON output for pipelines",
        ((*COMPARE, "--output", "json", "--examples", "1"),),
        pretty_json=True,
    ),
)


def wrap_command(arguments: tuple[str, ...]) -> list[str]:
    """Format a command line as shell text, wrapped with backslashes at a fixed width.
    Wrapping happens only between arguments, so every line can be pasted as is.
    """
    lines: list[str] = []
    current = "$ twinrun"
    for argument in arguments:
        if len(current) + len(argument) + 1 > MAX_COMMAND_WIDTH:
            lines.append(current + " \\")
            current = "    " + argument
        else:
            current = f"{current} {argument}"
    lines.append(current)
    return lines


def soft_wrap(line: str) -> list[str]:
    """Split a long output line at spaces so the image stays readable.
    Continuation lines are indented four spaces; the words themselves are unchanged.
    """
    if len(line) <= MAX_OUTPUT_WIDTH:
        return [line]
    indent = len(line) - len(line.lstrip(" "))
    pieces: list[str] = []
    current = ""
    for word in line.split(" "):
        candidate = word if not current else f"{current} {word}"
        if current and len(candidate) > MAX_OUTPUT_WIDTH:
            pieces.append(current)
            current = " " * (indent + 4) + word
        else:
            current = candidate
    pieces.append(current)
    return pieces


def run(binary: Path, arguments: tuple[str, ...], directory: Path) -> tuple[list[str], int]:
    """Run twinrun with `arguments` in `directory` and capture its output lines.
    Standard error follows standard output, as a terminal would show it.
    """
    result = subprocess.run(
        [str(binary), *arguments], cwd=directory, capture_output=True, text=True, check=False
    )
    text = (result.stdout + result.stderr).rstrip("\n")
    return text.split("\n") if text else [], result.returncode


def pretty(lines: list[str]) -> list[str]:
    """Indent a one-line JSON document for display and shorten it to a fixed height.
    The full document is what twinrun prints; the image shows its beginning.
    """
    document = json.dumps(json.loads("\n".join(lines)), indent=2).split("\n")
    if len(document) <= MAX_JSON_LINES:
        return document
    return [*document[:MAX_JSON_LINES], "  ..."]


def session(scene: Scene, binary: Path, directory: Path) -> list[tuple[str, str]]:
    """Run every command of a scene and return styled lines for rendering.
    Styles are `command`, `output` and `exit`.
    """
    styled: list[tuple[str, str]] = []
    for arguments in scene.commands:
        styled.extend(("command", line) for line in wrap_command(arguments))
        output, code = run(binary, arguments, directory)
        if scene.pretty_json:
            output = pretty(output)
        styled.extend(("output", piece) for line in output for piece in soft_wrap(line))
        styled.append(("exit", f"exit code {code}"))
    return styled


def render(title: str, lines: list[tuple[str, str]]) -> str:
    """Render styled lines as a dark terminal window in SVG.
    Text uses preserved spaces so columns line up exactly as in a terminal.
    """
    widest = max([len(text) for _, text in lines] + [len(title) + 12])
    width = round(PADDING * 2 + widest * CHAR_WIDTH)
    height = TITLE_HEIGHT + PADDING + len(lines) * LINE_HEIGHT + PADDING // 2
    colours = {"command": "#e6edf3", "output": "#c9d1d9", "exit": "#8b949e"}
    weights = {"command": "700", "output": "400", "exit": "400"}
    rows = [
        f'<text x="{PADDING}" y="{TITLE_HEIGHT + PADDING + index * LINE_HEIGHT}" fill="{colours[style]}" '
        f'font-weight="{weights[style]}" xml:space="preserve">{escape(text)}</text>'
        for index, (style, text) in enumerate(lines)
    ]
    return "\n".join(
        [
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
            f'viewBox="0 0 {width} {height}" role="img" aria-label="{escape(title)}">',
            f'<rect width="{width}" height="{height}" rx="10" fill="#0d1117"/>',
            f'<rect width="{width}" height="{TITLE_HEIGHT}" rx="10" fill="#161b22"/>',
            f'<rect y="{TITLE_HEIGHT - 10}" width="{width}" height="10" fill="#161b22"/>',
            '<circle cx="20" cy="18" r="6" fill="#ff5f57"/>',
            '<circle cx="40" cy="18" r="6" fill="#febc2e"/>',
            '<circle cx="60" cy="18" r="6" fill="#28c840"/>',
            f'<text x="{width / 2}" y="23" fill="#8b949e" text-anchor="middle" '
            f'font-family="sans-serif" font-size="13">{escape(title)}</text>',
            '<g font-family="ui-monospace, SFMono-Regular, Menlo, Consolas, monospace" font-size="14">',
            *rows,
            "</g>",
            "</svg>",
            "",
        ]
    )


def main() -> int:
    """Render every scene with the given binary into the output directory.
    Returns zero on success and one if a scene produced no output.
    """
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True, help="path to a built twinrun binary")
    parser.add_argument("--out", type=Path, required=True, help="directory for the SVG images")
    arguments = parser.parse_args()
    binary = arguments.binary.resolve()
    arguments.out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as scratch:
        for scene in SCENES:
            lines = session(scene, binary, Path(scratch))
            if not any(style == "output" for style, _ in lines):
                print(f"{scene.name}: no output", file=sys.stderr)
                return 1
            (arguments.out / scene.name).write_text(
                render(scene.title, lines), encoding="utf-8", newline="\n"
            )
    return 0


if __name__ == "__main__":
    sys.exit(main())
