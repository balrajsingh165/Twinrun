# Risks, assumptions and open questions

Sections 1 to 3 restate PRD section 19 so engineering sees it daily. Section 4 adds engineering risks found while building. Review this document at the end of each phase and whenever a risk's likelihood changes.

## 1. Risk register (PRD section 19.1)

| # | Risk | Likelihood | Impact | Mitigation | Engineering consequence |
| --- | --- | --- | --- | --- | --- |
| R1 | Buyers accept vendor-bundled verification and see no need for independence | High | Fatal | Validate with risk and audit functions before building (T-050 to T-057) | Do not build beyond a prototype until validated |
| R2 | State seeding proves too hard for real estates, so replay yields noise | High | High | Phase 1 avoids it. Phase 2 starts with one well-mapped application | Mapping model must serve seeding and comparison (SED-003). Reports without controlled state carry a warning (SED-007) |
| R3 | Mainframe capture is blocked by operations teams | High | Medium | Product works without it. Prefer facilities the customer already licenses | Phase 1 needs nothing on the mainframe |
| R4 | Long sales cycles exhaust runway | High | High | Integrator channel, paid pilots, open-source funnel | Keep the decoder clean enough to publish (T-021) |
| R5 | Founder lacks mainframe expertise | Medium to high | High | Recruit a z/OS advisor or co-founder before Phase 3 | Every mainframe claim in code and docs is marked as needing review (T-019) |
| R6 | Production data handling causes a security incident | Low | Fatal | Self-hosted only. Masking at source. No vendor access | [Data handling](security/data-handling.md) rules bind every change |
| R7 | A verifier defect lets a real difference through | Medium | Fatal for trust | PRD section 18. Limitations always printed. Open verifier | [Coding standards](coding-standards.md) and [testing strategy](testing-strategy.md) exist for this risk |
| R8 | Integrators resist a tool that cuts billable testing hours | Medium | Medium | Target fixed-price integrators | None |
| R9 | A hyperscaler or Mechanical Orchard offers neutral verification | Medium | High | Move first on evidence and audit features | Evidence work is not deferred behind comparison features |
| R10 | Copybook and data-format edge cases consume the roadmap | High | Medium | Publish the supported subset. Count unparsed fields openly. Prioritize by partner data | Unsupported input fails loudly and is counted (CMP-023, T-128, T-130) |
| R11 | Intended functional changes in "reimagine" projects make equivalence the wrong test | Medium | Medium | Expected-change rules. Position for refactor and replatform first | Expected changes are first-class and always visible (RUL-004) |
| R12 | Non-determinism in the target produces unstable results | Medium | Medium | Injection hooks, mapping rules, a non-determinism classification in triage | Classification includes non-determinism (TRI-005) |

## 2. Assumptions to validate (PRD section 19.2)

| # | Assumption | How to test | Todo |
| --- | --- | --- | --- |
| A1 | Risk and audit functions want evidence from a party other than the migration vendor | Ten interviews with second-line and audit staff | T-050, T-051 |
| A2 | A meaningful share of migrations target platforms without a first-party verifier | Ask twenty modernization leads for their target platform | T-050 |
| A3 | Teams can supply paired legacy and target outputs today | Ask for sample files in the first design-partner call | T-054 |
| A4 | Reconciliation effort is a large, measurable cost | Collect person-day figures from three programs | T-052 |
| A5 | Buyers will pay $60,000 or more per program for comparison alone | Price test after the first defect is found | T-056 |
| A6 | Self-hosting satisfies security review | Walk one CISO team through the architecture | Not yet planned |
| A7 | Six weeks is enough for a useful Phase 1 | Timebox a prototype of the decoder and comparison core in week 1 | T-053. See E5 below |

## 3. Open questions (PRD section 19.3)

1. Refactor or reimagine: which project type dominates among likely early customers, and how much intended change do they carry?
2. Which legacy platform after z/OS has the least-served demand: IBM i, legacy Java EE, or Oracle Forms and PL/SQL?
3. Should the comparison engine be open source in full, with revenue from capture, replay and evidence? (T-021)
4. Is there a role for Twinrun inside integrators' proposals as a named independent verifier?
5. What evidence format do supervisors already accept from parallel runs, and can Twinrun match it?
6. Can the fixture format be proposed as an open standard with a vendor that has complementary interests?

Mainframe capture has five further open design questions in PRD section 11.5. Phase 3 does not start until they are answered (T-600).

## 4. Engineering risks

Found during implementation. Each has an owner action.

| # | Risk | Likelihood | Impact | Current control | Action |
| --- | --- | --- | --- | --- | --- |
| E1 | Decoder semantics differ from what IBM compilers write for some clause or option. The decoder was written from general knowledge | Medium | High: a wrong decode is a wrong verdict | Tests against hand-built values and an independent encoder. The reference document states its review status | Specialist review (T-019). Compiler-generated corpus (T-107) |
| E2 | CP1047 table rests on a single source. CPython has no CP1047 codec to cross-check it, unlike the other three pages | Low | Medium: bracket and similar characters misread | Table generated from a digest-pinned ICU file; bijection and round trip tested | Find a second independent source, or confirm against real z/OS UNIX data |
| E3 | All six sign nibbles are accepted. A program that should never emit alternate signs would not be flagged | Medium | Low to medium | Documented behaviour | Strict mode (T-106), after specialist advice on compiler options |
| E4 | Binary fields may be truncated to picture digits depending on the `TRUNC` option. The decoder returns the full binary value | Medium | Medium | Documented as an open question | T-111 |
| E5 | The six-week Phase 1 estimate assumes the section 15.1 scope, but 76 requirements are marked P0 | High | Medium: schedule and expectation | Mismatch documented in the [roadmap](roadmap.md) | Founder decision (T-020) |
| E6 | The PRD's four-language Phase 1 (Rust, Go, Python, TypeScript) is heavy for one engineer and adds a foreign-function boundary on the verdict path | Medium | Medium | ADR 0001 fixes Rust for the core only and leaves the rest open | Founder decision (T-018) |
| E7 | Closed 2026-12-13. The CI workflow had never run on GitHub | Low | Low | First run on pull request 1 passed on Ubuntu, Windows and the code page provenance job | None |
| E8 | The source policy checker uses its own small Rust lexer. An unusual construct could be misread | Low | Low: a false build failure, or a missed comment | Unit tests for strings, raw strings, characters and lifetimes | Extend tests when a miss is found |
| E9 | Heavy dependencies planned by the PRD (Arrow, Parquet, DuckDB) enlarge the supply chain of the verdict path | Medium | Medium | `deny.toml`; each needs an ADR | Decide in T-145 and T-187 with dependency counts in hand |
| E10 | Canonical decimal drops the written scale. A requirement to report `12.50` versus `12.5` as a formatting difference would need the raw text | Low | Low | Raw bytes remain available to the comparison engine (CMP-023) | Revisit when string and report comparison are built |
| E11 | Error messages include one offending byte or character. On unmasked data that is one byte of customer data in a log | Low | Low | Limit is one byte, by design and documented | Confirm acceptable in the first security review (A6) |
| E12 | Throughput is measured for decoding only: about 335,000 to 402,000 records per second for 500-byte, 40-field records on one thread. The 50,000 records per second target is unproven end to end | Medium | Medium | Figures are labelled as decode-only, with hardware and date | End-to-end benchmark once comparison exists (T-305) |

## 5. How risks are handled in day-to-day work

- A pull request that touches decoding, comparison, rules or evidence states which risks above it affects.
- A newly found engineering risk is added to section 4 in the same pull request, with an action in `todo.md`.
- A risk is closed only with evidence: a test, a measurement, a specialist's written review or a recorded decision.
- Mainframe facts are never stated more confidently in code or documents than the evidence allows.
