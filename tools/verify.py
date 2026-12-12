"""Run the complete Twinrun quality gate, identically on a workstation and in CI.
Stops at the first failing step and returns that step's exit code.
"""

from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PYTHON = sys.executable
STEPS: tuple[tuple[str, tuple[str, ...]], ...] = (
    ("rust format", ("cargo", "fmt", "--all", "--check")),
    (
        "rust lint",
        ("cargo", "clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"),
    ),
    ("rust test", ("cargo", "test", "--workspace", "--locked")),
    ("rust docs", ("cargo", "doc", "--workspace", "--no-deps", "--locked")),
    ("dependency policy", ("cargo", "deny", "check")),
    ("python format", (PYTHON, "-m", "ruff", "format", "--check", "tools")),
    ("python lint", (PYTHON, "-m", "ruff", "check", "tools")),
    ("source policy", (PYTHON, "tools/policy_check.py")),
    ("tool tests", (PYTHON, "-m", "unittest", "discover", "-s", "tools", "-q")),
)


def main() -> int:
    """Run each gate step in order from the repository root.
    Returns zero when every step passes, otherwise the first failing exit code.
    """
    environment = {**os.environ, "RUSTDOCFLAGS": "-D warnings"}
    for name, command in STEPS:
        print(f"==> {name}", flush=True)
        status = subprocess.run(command, cwd=ROOT, env=environment, check=False).returncode
        if status != 0:
            print(f"gate failed at: {name}", file=sys.stderr)
            return status
    print("gate passed", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
