# Contributing

How to set up, make a change and get it merged. The rules themselves are in [coding standards](coding-standards.md). This document is the procedure.

## 1. Setup

### 1.1 Requirements

| Tool | Version | Notes |
| --- | --- | --- |
| `rustup` | Any recent | The compiler version is pinned in `rust-toolchain.toml` (1.100.1) and installs itself on first use |
| C linker | Platform default | On Windows: Visual Studio Build Tools with the C++ workload |
| Python | 3.12 or newer | For the tools in `tools/` |
| `cargo-deny` | 0.22.3 | `cargo install cargo-deny --version 0.22.3 --locked` |
| `ruff` | 0.17.7 | `python -m pip install ruff==0.17.7` |
| Git | Any recent | |

Tool versions are pinned so that a workstation and CI give the same answer. Change a pin in one pull request that updates this table, `CLAUDE.md` and `.github/workflows/ci.yml` together.

### 1.2 First run

```sh
git clone https://github.com/balrajsingh165/Twinrun
cd Twinrun
python tools/verify.py
```

It should end with `gate passed`. If it does not on a clean clone, that is a defect: report it.

## 2. Making a change

1. **Find or add the todo item.** Every change maps to an item in [`todo.md`](../todo.md). If none exists, add one in the right section with the next free number. Note the requirement IDs it advances.
2. **Branch** from `main`: `type/short-description`, for example `feat/copybook-tokenizer` or `fix/zoned-sign-zone`.
3. **Write the test first** where practical. Its docstring names the requirement.
4. **Write the code** to the [coding standards](coding-standards.md).
5. **Update the documents** that describe what you changed, and the Evidence column of [requirements traceability](requirements-traceability.md).
6. **Run the gate:** `python tools/verify.py`.
7. **Tick the todo item** with the date, if the work is complete.
8. **Commit** with a single-line Conventional Commit message.
9. **Open a pull request** using the template.

## 3. Commands

| Purpose | Command |
| --- | --- |
| Everything, as CI runs it | `python tools/verify.py` |
| Format Rust | `cargo fmt --all` |
| Lint Rust | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| Test Rust | `cargo test --workspace --locked` |
| One test, with output | `cargo test -p twinrun-codec packed::tests::decodes_wide_fields -- --nocapture` |
| Build API docs | `cargo doc --workspace --no-deps --locked --open` |
| Dependency policy | `cargo deny check` |
| Format Python | `python -m ruff format tools` |
| Lint Python | `python -m ruff check tools` |
| Source policy | `python tools/policy_check.py` |
| Tool tests | `python -m unittest discover -s tools` |
| Decoder throughput | `cargo run --release --locked --example throughput -p twinrun-codec` |

## 4. Commit messages

One line. No body and no trailers. [Conventional Commits](https://www.conventionalcommits.org/) form:

```
type(scope): imperative summary in lower case
```

| Type | Use for |
| --- | --- |
| `feat` | New behaviour |
| `fix` | A defect corrected |
| `perf` | Faster or leaner, same behaviour |
| `refactor` | Structure changed, same behaviour |
| `test` | Tests only |
| `docs` | Documents only |
| `build` | Toolchain, dependencies, build configuration |
| `ci` | CI configuration |
| `chore` | Repository housekeeping |

Scope is the crate without its prefix (`codec`, `copybook`) or an area (`tools`, `security`). Keep the line under 72 characters. Detail belongs in the pull request description.

Examples:

```
feat(codec): decode COMP-5 fields in native byte order
fix(codec): reject zoned fields with a blank sign zone
docs(security): add threat model for the copybook parser
```

## 5. Pull requests

- One purpose per pull request. Split unrelated changes.
- Fill in the template: what and why, how it was verified, the checklist.
- State the time and memory complexity of any new algorithm on a data path.
- State and justify any new dependency, lint exception or `debug_assert!`.
- State which entries in [risks](risks.md) the change affects.
- CI must pass on Linux and Windows.
- Review by a code owner, who works through the checklist in coding standards, section 13. While the owner is the only maintainer, `main` requires zero approvals so the owner can merge; one approval becomes mandatory when a second maintainer joins (T-022).
- Merge by squash, so `main` has one single-line commit per change and a linear history.

## 6. Definition of done

A change is done when all of these are true:

- [ ] The gate passes locally and in CI.
- [ ] New behaviour has tests, including every new error path and both sides of every boundary.
- [ ] Each test docstring names the requirement it guards.
- [ ] No comments; every item has a correctly sized docstring.
- [ ] No panics, `unsafe`, recursion, unbounded loops or unchecked arithmetic in library code.
- [ ] Nothing non-deterministic can reach a verdict or a hash.
- [ ] No production data, secrets or customer identifiers anywhere in the change.
- [ ] Documents and the traceability matrix reflect the change.
- [ ] `todo.md` is updated: item ticked with the completion date, or split if partial.
- [ ] The pull request is reviewed and approved.

## 7. Adding things

### 7.1 A dependency

1. Check that the standard library or a few lines of our own code cannot do the job.
2. In the pull request, give: purpose, alternatives considered, licence, maintenance state, number of transitive crates.
3. Add it with an exact minimum version. Commit the updated `Cargo.lock`.
4. `cargo deny check` must pass. Do not widen `deny.toml` in the same pull request without separate justification.
5. `twinrun-codec` takes no dependencies.

### 7.2 A crate

Create it under `crates/` as `twinrun-<component>`, add it to the workspace members, inherit `[workspace.package]` fields and `[lints] workspace = true`. Record its purpose and dependencies in [architecture](architecture.md), section 6.1.

### 7.3 A code page

Follow the steps at the end of [decoder reference](decoder-reference.md), section 8.4. Never edit `tables.rs` by hand.

### 7.4 A design decision

Write an ADR from the template in [`adr/README.md`](adr/README.md). Open questions listed in [architecture](architecture.md), section 13, each need one before the dependent code merges.

## 8. Things not to do

- Do not commit to `main` directly.
- Do not bypass the gate, skip hooks or disable a lint to get a change through.
- Do not use `#[allow]`. Use `#[expect]` with a reason, on the smallest item.
- Do not add a network call, telemetry or an external endpoint.
- Do not copy customer data into the repository, an issue, a chat or an AI prompt.
- Do not state a mainframe fact as certain without a source or a specialist's review.
- Do not quote a performance number that was not measured.

## 9. Security

Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md). Do not open a public issue for one.
