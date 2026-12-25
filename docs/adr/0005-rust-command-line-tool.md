# 0005. The command-line tool is written in Rust

- Status: Accepted
- Date: 2026-12-25
- Requirements: INT-001, GAT-002, INT-007
- Todo: T-018, T-280, T-281, T-282

## Context

ADR 0001 fixed Rust for the deterministic core and left the language of the command-line tool and control plane open (T-018). The PRD proposed Go for both [A]. The founder decided on 2026-12-25 to ship a downloadable tool built on the existing Rust libraries, released as prebuilt binaries.

## Decision

1. The `twinrun` command is a Rust binary in `crates/twinrun-cli`, calling the comparison libraries directly.
2. It has no dependencies beyond the workspace crates. Arguments are parsed by about 100 lines of our own code.
3. All behaviour lives in the library part of the crate, so tests drive it with in-memory output; `main.rs` only wires the process.
4. Exit codes follow the contract proposed in `docs/interfaces.md` section 2.3, now fixed.
5. The language of a later multi-user control plane is still open; this ADR covers the command-line tool only.

## Alternatives considered

| Alternative | Why not |
| --- | --- |
| Go, as the PRD proposed | A second toolchain and a foreign-function or process boundary on the verdict path, for no gain at this stage |
| An argument-parsing crate | Adds a dependency for a job our own code does in a few functions, against the dependency policy |
| Python wrapper | Needs a Python runtime on the user's machine and cannot ship as one file |

## Consequences

- One self-contained binary per platform; nothing else to install.
- The comparison, the report and the exit code come from the same tested code.
- Hand-written argument parsing must reject unknown and repeated options itself, which `args.rs` does and tests.

## Verification

- `crates/twinrun-cli/tests/cli.rs` runs every command against files the demo writes.
- Release binaries are built by CI on Linux, Windows and macOS from the tagged commit.
