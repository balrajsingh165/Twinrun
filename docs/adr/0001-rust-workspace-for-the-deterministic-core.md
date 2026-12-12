# 0001. Rust workspace for the deterministic core

- Status: Accepted for the decoder, comparison engine and offline verifier. The language of the command-line tool and control plane remains open (T-018)
- Date: 2026-12-13
- Requirements: CMP-001 to CMP-023, EVD-005, EVD-006, SEC-004, SEC-008
- Todo: T-001, T-002, T-018

## Context

The PRD (section 11.2) proposes, as assumptions, Rust for the decoder, the comparison engine and the offline verifier; Go for services and the command-line tool; Python for triage; TypeScript for the web interface.

The decoder and comparison engine read untrusted bytes from customer files and decide verdicts. A defect there is either a security problem or a wrong verdict (risks R6, R7). They must also meet throughput targets of 50,000 records per second per worker [T] and handle files of 500 GB [T].

The project is at bootstrap, with one engineer assumed for Phase 1 [A].

## Decision

1. The decoder, the comparison engine and the offline verifier are written in Rust, as the PRD proposes.
2. They live in one Cargo workspace under `crates/`, one crate per component, named `twinrun-<component>`.
3. The workspace sets one lint policy for all crates: `unsafe` forbidden; panics, runtime indexing, unchecked arithmetic and `as` casts denied; documentation required on every item.
4. The compiler is pinned to an exact version in `rust-toolchain.toml`. `Cargo.lock` is committed. Edition 2024.
5. Release builds keep overflow checks on, use full link-time optimization and one codegen unit, and abort on panic.
6. `twinrun-codec`, the crate that touches raw customer bytes, has no dependencies.
7. The language of the Phase 1 command-line tool and control plane is not decided here.

## Alternatives considered

| Alternative | Why not |
| --- | --- |
| Go for the core as well | Garbage collection pauses and weaker control over allocation on the per-record path. No compile-time guarantee against data races. The PRD already proposes Rust for this part |
| C or C++ | Memory-unsafe by default. Unacceptable for code that parses untrusted production data and decides verdicts |
| Java or another JVM language | Customers already run JVMs, but start-up cost hurts a command-line tool in CI, and an offline verifier should be one small static binary |
| Python for the core | Cannot meet the throughput targets |
| Separate repositories per component | Slows atomic changes across decoder, parser and comparison while their interfaces are still moving |

## Consequences

- Memory safety, no data races and no undefined behaviour in the verdict path, checked by the compiler.
- One lint policy and one gate for all core code.
- A small static verifier binary is straightforward.
- The pool of engineers who know both Rust and mainframe data formats is small.
- If the services are written in Go as the PRD proposes, the comparison engine must be called across a process or foreign-function boundary. That boundary sits on the verdict path and needs its own design.

## Open point for the founder (T-018)

The PRD's Phase 1 spans four languages for one engineer in six weeks. Writing the Phase 1 command-line tool in Rust, directly on the comparison library, would remove the foreign-function boundary and two toolchains from Phase 1, and defer Go until a multi-user control plane is needed in Phase 2. This departs from the PRD's proposal, so it is recorded as a question and not as a decision.

## Verification

- The gate passes with zero warnings on Linux and Windows.
- Decoder throughput is measured and recorded in the [decoder reference](../decoder-reference.md).
- Revisit if the comparison engine cannot reach the throughput target in T-305, or if hiring for Rust blocks delivery.
