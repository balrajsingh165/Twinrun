# Twinrun: working agreement for Claude Code

Twinrun is an independent behavioral-equivalence verifier for legacy system migrations. It compares what a legacy system produced with what its replacement produces, field by field, and turns the result into signed evidence. The product is pre-release. Phase 1 (Twinrun Compare) is in progress: the decoders, the copybook parser, record decoding and key-aligned comparison, clustering and the `twinrun` command exist; rules files and signed evidence do not.

Read these before changing anything:

- [`docs/prd.md`](docs/prd.md): what the product must do. Requirement IDs such as `CMP-003` come from here.
- [`docs/coding-standards.md`](docs/coding-standards.md): the full rule set. The summary below is binding; the document explains why.
- [`todo.md`](todo.md): the only list of work. See the protocol below.
- [`docs/README.md`](docs/README.md): index of every other document.

## Commands

Run everything from the repository root.

| Purpose | Command |
| --- | --- |
| Full quality gate (run before every commit) | `python tools/verify.py` |
| Format Rust | `cargo fmt --all` |
| Lint Rust | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| Test Rust | `cargo test --workspace --locked` |
| One test | `cargo test -p twinrun-codec packed::tests::decodes_wide_fields` |
| Format and lint Python tools | `python -m ruff format tools` then `python -m ruff check tools` |
| Source policy only | `python tools/policy_check.py` |
| Decoder throughput | `cargo run --release --locked --example throughput -p twinrun-codec` |
| Record decoding throughput | `cargo run --release --locked --example record_throughput -p twinrun-record` |
| Build the documentation site | `mdbook build docs/website` (mdBook 0.5.4) |
| Regenerate site images from the real binary | `python tools/render_terminal.py --binary target/release/twinrun --out docs/website/src/images` |
| Regenerate code page tables | `python tools/gen_codepages.py --ucm-dir <dir of pinned ICU .ucm files>` |

One-time setup: `rustup` (the toolchain is pinned in `rust-toolchain.toml`), `cargo install cargo-deny --version 0.22.3 --locked`, `python -m pip install ruff==0.17.7`. Details are in [`docs/CONTRIBUTING.md`](docs/CONTRIBUTING.md).

## Repository map

| Path | Contents |
| --- | --- |
| `crates/twinrun-codec` | EBCDIC, packed decimal, zoned decimal and binary decoders, exact tolerance checks. Zero dependencies |
| `crates/twinrun-copybook` | Copybook parser: source to resolved layout. Zero dependencies |
| `crates/twinrun-record` | Decoding plans and fixed-length record reading. Depends only on the two crates above |
| `crates/twinrun-compare` | Merge join by key, field comparison, control totals |
| `crates/twinrun-triage` | Clusters differences by field and difference pattern |
| `crates/twinrun-cli` | The `twinrun` binary: `demo`, `layout`, `compare` |
| `crates/twinrun-codec/src/ebcdic/tables.rs` | Generated. Never edit by hand |
| `tools/verify.py` | The quality gate. CI runs exactly this |
| `tools/policy_check.py` | Enforces the no-comment and docstring rules |
| `tools/gen_codepages.py` | Generates the code page tables from digest-pinned ICU files |
| `docs/` | All project documentation, including `docs/security/` and `docs/adr/` |
| `docs/website/` | The user documentation site (mdBook), published to docs-twinrun.fortiqo.xyz |
| `.github/workflows/release.yml` | Builds and publishes binaries when a `v*` tag is pushed |
| `todo.md` | Every task, open and done |

## todo.md protocol

1. `todo.md` is the single list of work. Before starting a task, find its item. If none exists, add one with the next free `T-` number in the right section, then start.
2. When a task is finished and the gate passes, tick it and append the completion date at the end of the line: `- [x] T-125 Support fixed OCCURS, including nested tables (CMP-001) — done 2026-12-20`.
3. Never delete a finished item and never tick an item whose work is partial. Split it instead.
4. Update `todo.md` in the same commit as the work it describes.

## Code rules

These are enforced by the gate. A change that violates one does not merge.

1. **No comments in code.** No `//`, `/* */` or `#` comments in Rust or Python. If code needs explaining, rename, restructure or put the explanation in the docstring.
2. **Docstrings are two to three lines.** Every module, type, trait, function, method, constant and test has one. Struct fields and enum variants may use one line. Say what it does and what it guarantees or when it fails.
3. **Test docstrings name the requirement they guard**, for example `Guards CMP-003: ...`.
4. **No panics in library code.** No `unwrap`, `expect`, `panic!`, `unreachable!`, `todo!`, slice indexing or unchecked arithmetic. Return a typed error. Tests may use `expect`.
5. **No `unsafe`.** It is forbidden at the workspace level.
6. **No recursion and no unbounded loops.** Walk trees with an explicit stack. Every loop is bounded by an input length or a named constant.
7. **Functions stay under 60 lines** and under a cognitive complexity of 10. Five parameters at most.
8. **Lint exceptions use `#[expect(lint, reason = "...")]`**, never `#[allow]`, and are scoped to the smallest item.
9. **No allocation per record on a hot path.** Reuse buffers. Prefer lookup tables, streaming and columnar batches. State the complexity of a new algorithm in the pull request.
10. **Determinism.** Anything that affects a verdict gives the same output for the same input, on every platform. No hash-map iteration order, wall-clock time, randomness or floating-point shortcuts in the verdict path.
11. **No model in the verdict path.** AI may explain or propose. Only deterministic code decides.
12. **Dependencies are a last resort.** Each new crate needs a justification in the pull request and must pass `cargo deny check`.

## Security rules

- Never put production data, customer identifiers, secrets or keys in code, tests, fixtures, logs, commit messages or prompts. Test data is synthetic.
- Never add an outbound network call, telemetry or a default external endpoint. Default deployment has no outbound connections (SEC-003).
- Error messages and logs must not carry field values beyond the single offending byte or character.
- Security-relevant changes update [`docs/security/`](docs/security/README.md). Vulnerabilities follow [`docs/SECURITY.md`](docs/SECURITY.md).

## Documentation rules

- Project documents live in `docs/`. Only `README.md`, `CLAUDE.md` and `todo.md` sit at the root.
- A change to behaviour, formats, interfaces or security posture updates the matching document in the same pull request.
- A significant design decision gets a short record in `docs/adr/`.
- Label claims the way the PRD does: evidence, assumption or target. Do not state a number that was not measured.

## Git rules

- Work on a branch named `type/short-description`. Do not commit to `main` directly.
- Commit messages are a single line in Conventional Commits form: `feat(codec): decode COMP-5 fields`. No body, no trailers and no `Co-Authored-By` line.
- Pull request descriptions, issues and comments carry no AI attribution: never add a "Generated with Claude Code" line or similar footer.
- Run `python tools/verify.py` before every commit. Do not bypass hooks or checks.
- Pushing the working branch is allowed. Never force-push. Open pull requests only when asked.

## Domain warnings

- Mainframe details in the PRD come from general knowledge. A z/OS specialist must review PRD sections 9, 10 and 12 before the dependent work is treated as correct. Flag anything you are unsure of instead of guessing.
- A verifier that is wrong is worse than none. When a decoder meets data it does not understand, it must fail with a typed error and count the field as unverified. It must never guess.
