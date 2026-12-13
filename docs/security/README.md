# Security overview

Twinrun's raw material is production data from banks, telecom operators and government agencies, and its output is evidence that a risk committee signs. Two things must never happen:

1. **Recorded data is exposed.** PRD risk R6: low likelihood, fatal impact.
2. **A wrong verdict is trusted.** PRD risk R7: a verifier defect, or a tampered result, lets a real difference through.

Most security writing covers only the first. In this product the second is equally a security property: the integrity of a verdict is what the customer buys.

This folder holds:

| Document | Contents |
| --- | --- |
| [threat-model.md](threat-model.md) | Assets, actors, trust boundaries, threats and mitigations per component |
| [secure-development.md](secure-development.md) | How code is written, reviewed, built and released |
| [data-handling.md](data-handling.md) | Rules for production data, masking, keys, logs, telemetry and AI features |
| [../SECURITY.md](../SECURITY.md) | How to report a vulnerability |

## 1. Security principles

From PRD sections 6, 10.1, 10.2 and 14.

| Principle | Meaning in practice |
| --- | --- |
| Data stays home | Default deployment is entirely inside the customer's network with no outbound connections. Nothing leaves without explicit configuration |
| No vendor access | Twinrun staff have no standing access to customer data. Keys are customer-managed |
| Mask before egress | When capture components are installed, masking runs before data leaves the system of origin |
| Deterministic verdicts | No model, and nothing non-deterministic, decides a verdict. AI only proposes and explains |
| Tamper evidence | Run records are signed with a customer-held key. The audit log is hash-chained. Fixtures are content-addressed and write-once |
| Independently checkable | Formats are open and an offline verifier reproduces every result. The customer does not have to trust Twinrun's word |
| Limitations always shown | A report cannot be produced without its generated limitations section. A run with limitations never shows an unqualified pass |
| Least privilege | Each connector has its own minimal service account. Roles separate engineers, approvers and read-only auditors |
| Fail safe | Capture fails open so the legacy transaction continues. Verification fails closed so a missing verdict is never a pass |
| Small trusted base | The code that reads customer bytes has no dependencies and no `unsafe` |

## 2. Control matrix

The security requirements of PRD section 10.1, with status on 2026-12-13.

| ID | Requirement | Priority | Status | Evidence today | Remaining work |
| --- | --- | --- | --- | --- | --- |
| SEC-001 | All data encrypted in transit (TLS 1.3 where supported) and at rest | P0 | Not started | No network or storage code exists | T-325; API transport rules in [interfaces](../interfaces.md) |
| SEC-002 | Customer-managed keys. Twinrun staff have no standing access to customer data | P0 | Not started | Design only | T-261, T-325 |
| SEC-003 | Default deployment is fully inside the customer's network, with no outbound connections | P0 | Holds trivially | The only crate has no dependencies and makes no network call. Rule stated in `CLAUDE.md` | Keep true as components are added; add an egress test |
| SEC-004 | Signed releases, software bill of materials and reproducible builds | P0 | Started | Compiler pinned in `rust-toolchain.toml`; `Cargo.lock` committed; all commands use `--locked`; CI actions pinned to commit hashes; generated tables pinned by input digest | T-321, T-322, T-323 |
| SEC-005 | Least-privilege service accounts for each connector, documented per connector | P0 | Not started | No connectors exist | Document with each connector |
| SEC-006 | Secrets held only in the customer's vault | P0 | Not started | No secrets are used. `.gitignore` excludes common key and environment files | T-320, T-326 |
| SEC-007 | Independent penetration test before general availability and yearly after | P1 | Not started | | T-605 |
| SEC-008 | Secure development lifecycle with dependency scanning and code review on every change | P0 | Partial | Quality gate `tools/verify.py`; `cargo deny` for advisories, licences, sources and duplicates; Dependabot; pull request template and review checklist; `CODEOWNERS` | Branch protection on `main` and GitHub secret scanning with push protection enabled 2026-12-13; approvals T-022; gate secret scan T-320; fuzzing T-110, T-301; nightly advisory check T-328 |
| SEC-009 | Mainframe-side components ship with source available for customer review | P1 | Not started | No mainframe components exist | T-604 |

## 3. Controls that exist in the repository today

| Control | Where | What it prevents |
| --- | --- | --- |
| `unsafe` forbidden for the whole workspace | `Cargo.toml` | Memory-safety defects in code that parses untrusted bytes |
| No panics, indexing or unchecked arithmetic in library code | `Cargo.toml` lints | Crashes and wrap-around on hostile or corrupt input |
| Overflow checks on in release builds | `Cargo.toml` profiles | Silent arithmetic corruption in production |
| Explicit size limits on every decoded field | `twinrun-codec` constants | Unbounded work from oversized input |
| Typed errors that carry at most one byte of input | `DecodeError` | Field values leaking through error output |
| Zero dependencies in the decoder | `crates/twinrun-codec/Cargo.toml` | Supply-chain compromise of the code closest to customer data |
| Dependency policy: crates.io only, licence allow-list, no duplicates, no yanked or vulnerable versions | `deny.toml` | Malicious or unvetted dependencies |
| Pinned compiler, lockfile, `--locked` everywhere | `rust-toolchain.toml`, `Cargo.lock`, `tools/verify.py` | Unreviewed changes entering a build |
| CI actions pinned to commit hashes, read-only token, no persisted credentials | `.github/workflows/ci.yml` | Compromise through a moved tag or a leaked token |
| Generated tables with digest-pinned inputs and a second-source cross-check | `tools/gen_codepages.py` | Tampered or mistaken character mappings |
| Secret and data file patterns ignored by Git | `.gitignore` | Accidental commit of keys or data files |
| Mandatory review with a security checklist | Pull request template, `CODEOWNERS` | Unreviewed changes. Effective once T-014 is done |

## 4. Privacy

From PRD section 10.2. The working rules are in [data-handling.md](data-handling.md).

- Production data is the raw material, so privacy is a product feature and a sales gate.
- Masking before egress (MSK-004) is mandatory for any installed capture.
- Data residency is satisfied by self-hosting. No recorded data is sent to Twinrun-operated services.
- Self-hosted installs send no telemetry by default (PRD section 21).

## 5. AI features

From PRD section 14.

| Rule | Reason |
| --- | --- |
| AI is never used in capture, masking, decoding, replay, comparison, coverage calculation, gating or signing | The product verifies AI-generated code. The verifier must not itself be an unverified AI |
| AI output is marked as generated, cites the records it used and never changes a status | A reader must be able to tell proposal from fact |
| No suggested rule or mapping takes effect without a named human's approval | RUL-009 |
| Models are customer-hosted or customer-contracted. Twinrun ships with no default external model endpoint | Data stays home |
| Records sent to a model are masked first. Prompts and responses are logged | PRD section 10.2 |
| With no model configured, AI features are off and the product loses no verification capability | Deterministic core |
| The agent interface is read-only | A code-generating agent must not be able to alter the evidence about its own output (INT-008) |

## 6. Compliance posture

Twinrun supplies evidence. It does not certify legal compliance, and no document in this repository claims that it does. Mapping to a specific regulation needs legal review per customer and jurisdiction (PRD section 10.3).

What buyers are likely to ask for, all assumptions [A] from the PRD and none yet held:

| Area | Likely request |
| --- | --- |
| Vendor assurance | SOC 2 Type II and ISO 27001 for the vendor, even with self-hosting |
| Banking operational resilience | Evidence for change and testing controls under frameworks such as DORA |
| Payments | PCI DSS scope analysis when card data appears in recordings |
| Public sector | FedRAMP or national equivalents for any hosted component; air-gapped install otherwise |
| Privacy | GDPR and similar: purpose limitation, minimization, retention and deletion for recorded personal data |
| Financial reporting | Change-management evidence for systems in scope of financial-reporting controls |

## 7. Security work that is owed

In priority order. All are in [`todo.md`](../../todo.md).

1. Protect `main` and enable private vulnerability reporting, secret scanning and push protection (T-014, T-015).
2. Name a security contact (T-016).
3. Add secret scanning to the gate (T-320).
4. Fuzz every decoder and parser entry point before any customer file is processed (T-110, T-301).
5. Extend the threat model with each new component (T-324).
6. Software bill of materials, signed releases and a reproducible-build check before the first release (T-321 to T-323).
7. Encryption at rest, key-service integration and log redaction tests with the first storage and service code (T-325 to T-327).
