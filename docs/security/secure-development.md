# Secure development lifecycle

How Twinrun is written, reviewed, built and released so that the code a customer runs is the code that was reviewed, and that code is safe to point at production data. This is the working definition of SEC-008, with SEC-004 covered in sections 5 and 6.

Each practice is marked **In place** or **Planned** with its todo item. Nothing here is aspirational wording: a practice that is not enforced is listed as planned.

## 1. Lifecycle at a glance

| Stage | Practice | State |
| --- | --- | --- |
| Plan | Every change maps to a todo item and requirement IDs | In place |
| Design | Threat model extended with each new component | In place as a rule; T-324 |
| Design | Architecture decision record for significant choices | In place |
| Code | Memory-safe language, `unsafe` forbidden, no panics, checked arithmetic | In place, enforced by lints |
| Code | No production data or secrets in the repository | In place as a rule; scanning is T-320 |
| Verify | One quality gate, identical locally and in CI | In place |
| Verify | Dependency policy on every change | In place |
| Verify | Fuzzing of parsers and decoders | Planned: T-110, T-301 |
| Verify | Secret scanning | GitHub secret scanning and push protection on; gate step planned: T-320 |
| Review | Pull request, code-owner review, security checklist | Branch protection on `main` since 2026-12-13; approvals required once a second maintainer exists (T-022) |
| Build | Pinned compiler, lockfile, pinned CI actions | In place |
| Build | Reproducible builds proven in CI | Planned: T-323 |
| Release | Signed artifacts, software bill of materials | Planned: T-321, T-322 |
| Operate | Vulnerability intake and response | Policy in place; contact is T-016 |
| Operate | Independent penetration test | Planned before general availability: T-605 |

## 2. Design

### 2.1 Threat modelling

- A pull request that adds a component, an input format, a network path or a trust boundary updates [threat-model.md](threat-model.md) in the same change.
- The update lists the new threats, the mitigation for each and its status.
- A component that parses external input lists its size and depth limits.

### 2.2 Security requirements

Security requirements are the SEC, MSK and ADM families and parts of VLT, EVD and RUL in the PRD. They are tracked in [requirements traceability](../requirements-traceability.md) like any other requirement and are done only when a test proves them.

### 2.3 Design rules that are always true

1. No outbound network connection in the default deployment (SEC-003).
2. No key or secret material stored by Twinrun. References only (SEC-002, SEC-006).
3. No model and nothing non-deterministic in the verdict path.
4. All external input is untrusted, including files from the customer's own systems.
5. Verification fails closed: no verdict is never a pass.
6. Stored evidence is write-once.

## 3. Coding

The full rules are in [coding standards](../coding-standards.md). The security-relevant subset:

| Rule | Enforcement |
| --- | --- |
| `unsafe` is forbidden in the workspace | `unsafe_code = "forbid"` |
| No panics: no `unwrap`, `expect`, `panic!`, indexing or unchecked arithmetic outside tests | Clippy restriction lints, denied |
| Integer overflow is checked in release builds | `overflow-checks = true` |
| Every input-driven size has a named limit, checked before use | Review; limit constants |
| Errors carry position, not data | Review |
| No `print!`, `dbg!` or ad-hoc logging in library code | Clippy lints, denied |
| Lint exceptions are narrow, reasoned and self-expiring | `#[expect(..., reason)]`; `#[allow]` denied |
| No cryptography of our own | Review |
| No comments in code, so no stale security claims in source | `tools/policy_check.py` |

## 4. Dependencies

| Practice | Detail | State |
| --- | --- | --- |
| Minimal by default | The decoder has zero dependencies. Each new crate needs written justification | In place |
| Allowed sources | crates.io only. No git or path dependencies outside the workspace | `deny.toml` |
| Known vulnerabilities | Advisory database checked on every gate run | `cargo deny check` |
| Yanked releases | Denied | `deny.toml` |
| Licences | Allow-list: Apache-2.0, MIT, BSD-3-Clause, ISC, Unicode-3.0 | `deny.toml` |
| Duplicate versions and wildcards | Denied | `deny.toml` |
| Pinning | `Cargo.lock` committed; every command uses `--locked` | In place |
| Updates | Dependabot weekly for Cargo and GitHub Actions; each update is a reviewed pull request | `.github/dependabot.yml` |
| Nightly advisory check | So a new advisory is seen without a code change | Planned: T-328 |
| Third-party data | Code page mapping files pinned by SHA-256 and by upstream commit | In place |

Adding or widening an entry in `deny.toml` is a security change and needs its own justification in the pull request.

## 5. Build integrity (SEC-004)

| Control | Detail | State |
| --- | --- | --- |
| Pinned compiler | Exact version in `rust-toolchain.toml` | In place |
| Locked dependency graph | `Cargo.lock` and `--locked` | In place |
| Pinned CI actions | Full commit hashes, not tags | In place; first run pending (T-013) |
| Least-privilege CI | `permissions: contents: read`; checkout does not persist credentials; no secrets in the workflow | In place |
| Pinned tool versions in CI | `cargo-deny` and `ruff` by exact version | In place |
| Generated code is reproducible | Generator pins inputs by digest; CI regenerates and compares | In place |
| Cross-platform gate | Linux and Windows runners | In place; first run pending |
| Reproducible builds | Two independent builds compared bit for bit | Planned: T-323 |
| Software bill of materials | Generated for every build | Planned: T-321 |
| Signed releases | Artifacts signed; verification documented for offline use | Planned: T-322 |

## 6. Review and merge

### 6.1 Rules

- No direct commits to `main`. Every change arrives by pull request. Enforcement by branch protection is T-014.
- At least one approving review from a code owner who did not write the change, once a second maintainer exists (T-022). Until then branch protection requires zero approvals and the owner self-reviews against the checklist.
- The gate must pass on both runners.
- Linear history by squash merge.
- A change to anything in section 6.2 needs a reviewer who reads it specifically for security.

### 6.2 Security-sensitive paths

| Path | Why |
| --- | --- |
| `crates/twinrun-codec/` | Parses untrusted bytes; a defect is a wrong verdict |
| `crates/twinrun-codec/src/ebcdic/tables.rs`, `tools/gen_codepages.py` | Character mappings and their provenance |
| `Cargo.toml` lint tables, `clippy.toml` | Weakening a lint weakens every later change |
| `deny.toml`, `Cargo.lock` | The supply chain |
| `.github/` | The build pipeline and its permissions |
| `tools/verify.py`, `tools/policy_check.py` | The gate itself |
| `docs/security/`, `docs/SECURITY.md` | The stated posture |
| Future: rules engine, evidence, signing, masking, authentication | Verdict integrity and data protection |

### 6.3 What the reviewer checks

In addition to the checklist in coding standards, section 13:

1. Could any input make this code panic, hang, or allocate without bound?
2. Could any input make this code report equal when the data differs?
3. Does any value from a record reach a log, an error, a metric or a file outside the store?
4. Does anything here depend on time, order, locale, host or randomness?
5. Is every new dependency, lint exception and limit justified?
6. Is the threat model still true after this change?

## 7. Testing for security

| Technique | Target | State |
| --- | --- | --- |
| Negative tests for every error variant | Decoders | In place |
| Exhaustive tests over small input spaces | Code pages, sign nibbles, five-digit packed values | In place |
| Boundary tests on both sides of every limit | Decoders | In place |
| Fuzzing | Decoders, copybook parser, file readers, rule and mapping loaders, evidence pack reader | Planned: T-110, T-301 |
| Property tests | Self-comparison yields zero differences; injected mutations are always found | Planned: T-300 |
| Determinism tests | Every run twice; across operating systems | Planned: T-303 |
| Log redaction test | Fails when a field value reaches a log | Planned: T-327 |
| Egress test | Fails when the default deployment opens an outbound connection | Planned with the first service |
| Penetration test | Whole product, independent party | Planned: T-605 |

## 8. Secrets

- No secret is ever committed. `.gitignore` excludes common key, certificate and environment files. Push protection and secret scanning are T-015 and T-320.
- The repository needs no secrets today. CI uses only the default read-only token.
- If a secret is committed by mistake: revoke it first, then remove it. Rewriting history does not un-leak a secret.
- Product code reads secrets from the customer's vault by reference (SEC-006) and never accepts them as command-line arguments.

## 9. Using AI coding assistants on this repository

AI assistants are used to write Twinrun. The rules:

- The assistant follows [`CLAUDE.md`](../../CLAUDE.md), which binds it to these standards and to the gate.
- Nothing from a customer goes into a prompt: no data, file samples, copybooks under confidentiality, identifiers or credentials.
- Generated code is reviewed by a human like any other code. Being generated lowers the bar for nothing.
- Mainframe facts produced by an assistant are assumptions until a specialist or a compiler confirms them, and are labelled so.
- An assistant does not change repository settings, secrets, branch protection or release configuration.

## 10. Vulnerability handling

The public policy is [SECURITY.md](../SECURITY.md). Internally:

1. **Intake** through GitHub private vulnerability reporting.
2. **Triage** against the severity table. A defect that can cause a wrong verdict is at least high.
3. **Contain.** If customers are affected, tell them what to stop relying on before a fix exists. For a verdict-integrity defect that means naming which past runs may be wrong.
4. **Fix** on a private branch with a regression test that fails without the fix.
5. **Release** with an advisory that states impact plainly, including whether earlier evidence must be re-run.
6. **Learn.** Add the class of defect to the threat model and, where possible, a lint, test or fuzz target that would have caught it.

Step 3 is specific to a verifier: the damage from a wrong verdict is in decisions already taken, so identifying affected runs matters more than speed of patching.

## 11. Release readiness checklist

Before the first release to any design partner:

- [ ] `main` is protected and all gate steps are required checks (T-014)
- [ ] Private vulnerability reporting, secret scanning and push protection are on (T-015)
- [ ] A security contact is named (T-016)
- [ ] Every parser and decoder entry point has a fuzz target that has run clean (T-110, T-301)
- [ ] Decoder semantics are reviewed by a z/OS specialist (T-019) and checked against a compiler corpus (T-107)
- [ ] The threat model covers every shipped component (T-324)
- [ ] The release is signed and has a bill of materials (T-321, T-322)
- [ ] Masking on import exists, or the partner has accepted the documented risk in writing (T-360, T-020)
- [ ] Logs are proven free of field values (T-327)
- [ ] The install guide states the deployment's network requirements: none outbound
