# Architecture decision records

An architecture decision record (ADR) fixes one significant design decision and the reasons for it, so that a later reader can tell a deliberate choice from an accident.

## When to write one

- A choice of language, dependency, storage, format or protocol.
- A choice that constrains later work or would be expensive to reverse.
- A deviation from the PRD's proposed technology.
- Anything that affects how a verdict or a hash is computed.
- Any exception to the [coding standards](../coding-standards.md) that is wider than a single item.

Small, local choices belong in the pull request description instead.

## Rules

- One decision per record. Short: aim for one page.
- Numbered in order, never renumbered: `NNNN-short-title.md`.
- A record is not edited after it is accepted, except to change its status. A changed decision is a new record that supersedes the old one.
- State what was not chosen and why. That is the part people need later.
- Label unvalidated beliefs as assumptions.

## Status values

`Proposed`, `Accepted`, `Superseded by NNNN`, `Rejected`.

## Index

| # | Title | Status | Date |
| --- | --- | --- | --- |
| [0001](0001-rust-workspace-for-the-deterministic-core.md) | Rust workspace for the deterministic core | Accepted for the core; rest open | 2026-12-13 |
| [0002](0002-canonical-decimal.md) | Canonical exact decimal as the numeric comparison value | Accepted | 2026-12-13 |
| [0003](0003-generated-code-page-tables.md) | Code page tables generated from digest-pinned sources | Accepted | 2026-12-13 |
| [0004](0004-source-policy-and-single-gate.md) | Source policy and a single quality gate | Accepted | 2026-12-13 |
| [0005](0005-rust-command-line-tool.md) | The command-line tool is written in Rust | Accepted | 2026-12-25 |

## Decisions that need a record before the dependent code merges

| Decision | Todo |
| --- | --- |
| Language of the control plane | Open |
| In-memory batch format, including whether to depend on Apache Arrow | T-145 |
| Difference store, including Parquet and DuckDB | T-187 |
| Canonical serialization for hashed records, and the hash algorithm | T-186 |
| Signature scheme and key-service interface | T-261 |
| Rule, mapping and policy schema language and the permitted YAML subset | T-160, T-200 |
| Property-testing and fuzzing tools | T-110, T-300 |

## Template

```markdown
# NNNN. Title

- Status: Proposed
- Date: YYYY-MM-DD
- Requirements: IDs from the PRD
- Todo: T-xxx

## Context

What forces the decision. Facts first, then constraints. Label assumptions.

## Decision

What we will do, in the active voice.

## Alternatives considered

Each alternative and the reason it was not chosen.

## Consequences

What becomes easier, what becomes harder, what must now be true.

## Verification

How we will know the decision is working, or when to revisit it.
```
