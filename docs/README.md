# Twinrun documentation

Every project document lives in this folder. Only `README.md`, `CLAUDE.md` and `todo.md` sit at the repository root.

## Start here

| If you are | Read in this order |
| --- | --- |
| New to the product | [PRD](prd.md) sections 1 to 8, then [Glossary](glossary.md) |
| About to write code | [Coding standards](coding-standards.md), [Contributing](CONTRIBUTING.md), [Architecture](architecture.md) |
| Reviewing security | [Security overview](security/README.md), [Threat model](security/threat-model.md), [Data handling](security/data-handling.md) |
| Planning work | [`todo.md`](../todo.md), [Roadmap](roadmap.md), [Requirements traceability](requirements-traceability.md) |
| Deciding whether to build this | [PRD](prd.md) sections 19 and 20, then [Risks](risks.md) |

## Documents

### Product

| Document | Purpose |
| --- | --- |
| [prd.md](prd.md) | Product requirements document, draft v0.1. The source of truth for what and why. All requirement IDs are defined here |
| [roadmap.md](roadmap.md) | Phases, exit criteria, the validation plan, stop conditions and current status |
| [requirements-traceability.md](requirements-traceability.md) | All 156 numbered requirements with owning component, status and proving tests |
| [risks.md](risks.md) | Risk register, unvalidated assumptions, open questions and engineering risks |
| [glossary.md](glossary.md) | Mainframe, product and engineering terms |

### Engineering

| Document | Purpose |
| --- | --- |
| [architecture.md](architecture.md) | Components, data flow, planned crates, algorithms and data structures, deployment |
| [decoder-reference.md](decoder-reference.md) | Exact behaviour of `twinrun-codec`: encodings, limits, errors, provenance, measured throughput |
| [copybook-reference.md](copybook-reference.md) | Exact behaviour of `twinrun-copybook`: the supported copybook subset, sizes, limits and errors |
| [record-reference.md](record-reference.md) | Exact behaviour of `twinrun-record`: decoding plans, cells, coverage, streaming, measured throughput |
| [compare-reference.md](compare-reference.md) | Exact behaviour of `twinrun-compare`: alignment, field comparison, differences, control totals |
| [triage-reference.md](triage-reference.md) | Exact behaviour of `twinrun-triage`: signatures, patterns, clusters and examples |
| [data-formats.md](data-formats.md) | Core entities, fixture layout, rule, mapping and policy files |
| [interfaces.md](interfaces.md) | Command line, REST API, machine-readable result and the Rust library surface |
| [coding-standards.md](coding-standards.md) | The safety, style, performance and determinism rules, and how each is enforced |
| [testing-strategy.md](testing-strategy.md) | How Twinrun itself is verified |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Setup, daily workflow, commit and review rules, definition of done |

### User documentation

| Document | Purpose |
| --- | --- |
| [website/](website/src/SUMMARY.md) | Sources of the user documentation site at docs-twinrun.fortiqo.xyz: download, install, quick start, reference |

### Security

| Document | Purpose |
| --- | --- |
| [SECURITY.md](SECURITY.md) | Vulnerability reporting policy |
| [security/README.md](security/README.md) | Security posture, principles and the control matrix for SEC-001 to SEC-009 |
| [security/threat-model.md](security/threat-model.md) | Assets, trust boundaries, threats and mitigations per component |
| [security/secure-development.md](security/secure-development.md) | Secure development lifecycle: review, dependencies, build integrity, release |
| [security/data-handling.md](security/data-handling.md) | Rules for production data, masking, keys, logs, telemetry and AI features |

### Decisions

| Document | Purpose |
| --- | --- |
| [adr/README.md](adr/README.md) | What an architecture decision record is, the template and the index |
| [adr/0001-rust-workspace-for-the-deterministic-core.md](adr/0001-rust-workspace-for-the-deterministic-core.md) | Language and layout of the decoder, comparison engine and verifier |
| [adr/0002-canonical-decimal.md](adr/0002-canonical-decimal.md) | One representation per numeric value |
| [adr/0003-generated-code-page-tables.md](adr/0003-generated-code-page-tables.md) | Code page tables generated from digest-pinned sources |
| [adr/0004-source-policy-and-single-gate.md](adr/0004-source-policy-and-single-gate.md) | No comments, short docstrings, one gate script |

## Conventions used in every document

- **Labels.** As in the PRD: **[E]** evidence with a source, **[A]** assumption not yet validated, **[T]** target that is a design goal and not a measurement.
- **Built versus planned.** Each document says which parts describe code that exists today and which describe intent. Planned designs are proposals until an ADR records the decision.
- **Requirement IDs** such as `CMP-003` refer to the PRD. **Todo IDs** such as `T-103` refer to [`todo.md`](../todo.md).
- **Dates** are ISO 8601.
- **Keeping documents true.** A pull request that changes behaviour, a format, an interface or the security posture changes the matching document in the same pull request.
