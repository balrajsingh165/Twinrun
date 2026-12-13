# Roadmap

Phases, exit criteria and the validation gate, from PRD sections 15 and 20. Durations are the PRD's assumptions [A]. Detailed tasks are in [`todo.md`](../todo.md).

## 1. Where the project stands on 2026-12-13

| Item | State |
| --- | --- |
| PRD | Draft v0.1, awaiting founder review |
| Decision the PRD asks for | Whether to run the 30-day validation (T-017). Not yet taken |
| Customers, design partners | None |
| Code | Decoder library `twinrun-codec`, with tooling and quality gate |
| z/OS specialist review | Not arranged (T-019) |

The PRD is explicit that this product should not be built if design partners do not value independence (PRD section 1). Engineering beyond a prototype waits on the validation in section 3 below.

## 2. Phases

| Phase | Edition | Adds | Timing [A] | Exit criterion |
| --- | --- | --- | --- | --- |
| 0 | Bootstrap | Repository, standards, gate, documents, decoder primitives | Done 2026-12-13, except items needing the founder | CI green on GitHub (T-013) |
| 1 | Twinrun Compare | Compare, Triage and Evidence on customer-supplied files | About 6 weeks for one experienced engineer | Two design partners run it on real outputs. One real defect found that existing tests missed. A test lead reaches a first report in under one working day |
| 2 | Twinrun Replay | Vault, Seed, Replay, Coverage, edge capture | Months 3 to 6 | One partner runs replay in CI on every regeneration of at least one application |
| 3 | Twinrun Capture for z/OS | Mainframe-side capture | Months 6 to 12 | Production capture at one customer inside the agreed overhead budget for 30 days |
| 4 | Twinrun Assure | Gates, shadow comparison, regulator packs, open verifier | Year 2 | Not stated in the PRD |

## 3. Validation before building beyond a prototype

Thirty days (PRD section 20.1). Tracked as T-050 to T-057.

| # | Action | Validates | Owner |
| --- | --- | --- | --- |
| 1 | Interview 10 modernization leads: what verification they use, who signs off, what they would pay | A1, A2 | Founder |
| 2 | Interview 5 risk or internal-audit staff: is vendor-produced evidence acceptable, and why | A1, R1 | Founder |
| 3 | Interview 5 integrator delivery leads: person-days on reconciliation per wave | A4 | Founder |
| 4 | Prototype the copybook decoder and typed comparison on public sample data. Measure throughput | A7 | Engineering. Decoder primitives done; parser and comparison open |
| 5 | Obtain one real pair of legacy and target outputs under a confidentiality agreement and produce a report | A3 | Founder, then engineering |
| 6 | One session with a z/OS systems programmer on capture options and overhead | R3, R5 | Founder |
| 7 | Ask three prospects for a letter of intent for a paid pilot | A5 | Founder |

### 3.1 Stop conditions

Stop or re-scope if any of these holds after 30 days (PRD section 20.2):

- Fewer than 3 of 10 modernization leads see independent verification as worth a separate purchase.
- Risk and audit interviewees are content with vendor-supplied evidence.
- No prospect can or will share paired outputs.
- No letter of intent at any price.

### 3.2 Re-scope options

- **Narrow.** An open-source mainframe data-comparison toolkit with paid support. A smaller business with far lower risk. The decoder already built is the first piece of it.
- **Shift.** Verification for non-mainframe legacy rewrites, where no bundled verifier exists.
- **Partner.** Build the evidence layer on top of existing vendor harnesses.

The outcome of the review is recorded here when it happens (T-057).

## 4. Phase 1 scope

From PRD section 15.1.

### 4.1 Must have

| Item | Todo |
| --- | --- |
| Copybook parser and decoder for the common subset: fixed-length records, `REDEFINES`, `OCCURS`, `COMP`, `COMP-3`, zoned decimal, CP037 and CP1047 | T-100 to T-130. Decoding of `COMP`, `COMP-3`, zoned, CP037 and CP1047 is done |
| Import of legacy and target files, CSV and JSON lines | T-140 to T-148 |
| Mapping file, key alignment, typed comparison, control totals | T-160 to T-165, T-180, T-184 |
| Rule types: ignore, tolerance, normalization, value map, expected change | T-200 to T-205 |
| Stored outputs with re-scoring | T-187, T-188 |
| Clustering by field and difference pattern, with example records | T-240 to T-245 |
| Command-line tool, single-node install, minimal web view for runs and clusters | T-280 to T-285 |
| Signed run record, limitations section, PDF and JSON report | T-260 to T-266 |
| CI exit codes | T-281 |

### 4.2 Nice to have

Condition mining (T-400), rounding-mode analysis (T-401), Git pull-request comments (T-364), single sign-on (T-363).

### 4.3 Deliberately excluded

Any component on the mainframe. Replay, seeding and service virtualization. Database connectivity (Phase 1 compares unloads). AI features. Multi-node scaling.

### 4.4 An inconsistency in the PRD to resolve (T-020)

The PRD's priority key says P0 means "required for Phase 1". It marks 76 requirements P0. Section 15.1 defines a Phase 1 scope that is smaller, and in two places contradicts it:

| P0 requirements | Section 15.1 says |
| --- | --- |
| INT-003 single sign-on | Nice to have |
| INT-004 Git integration with impact preview on pull requests | Nice to have (Git pull-request comments) |
| VLT-001 to VLT-006 vault: fixture format, content addressing, write-once, suites, storage, encryption | Vault with versioned suites is Phase 2 |
| COV-001, COV-002, COV-003, COV-005 coverage | Coverage views are Phase 2 |
| MSK-001, MSK-002, MSK-005, MSK-008 masking | Not mentioned |
| ADM-001, ADM-002, ADM-006 roles, project isolation, backup | Not mentioned; scope is single node with a minimal web view |
| UXI-001, UXI-004, UXI-005, UXI-007 project home, rule editor, workbench, export | Minimal web view for runs and clusters only |

Until the founder decides, `todo.md` plans the section 15.1 list as Phase 1 and holds the rest in a separate group (T-360 to T-366). The six-week estimate (assumption A7) cannot cover all 76 P0 requirements.

## 5. Success metrics

All targets [T] from PRD section 4.3. None is measured yet.

| Metric | Target |
| --- | --- |
| Verified transaction coverage (north star) | 95% of production transaction types and batch jobs with a passing run in the last 30 days, before cutover |
| Time to first diff | Under 8 hours from install, for the comparison-only product |
| Triage compression | 100 raw differing records per root-cause cluster, or better |
| False difference rate | Under 2% after rules are tuned |
| Escaped differences | Zero behavioural defects found after cutover on verified scope |
| Reconciliation effort | 80% lower than the customer baseline |
| Evidence acceptance | 90% of evidence packs accepted by internal audit without rework |
| Capture overhead | Under 2% of the captured workload. Must be validated |

Business targets (PRD section 4.4): three paid design partners within six months of first build; one system-integrator partner on a live engagement within nine months.

## 6. Dependencies between phases

- Phase 2 replay is only meaningful with state seeding, the hardest part of the product (risk R2). It starts with one application whose data is well mapped.
- Phase 3 must not start until the five open design questions of PRD section 11.5 are answered (T-600), and a z/OS advisor or co-founder is in place (risk R5).
- The offline verifier is released in Phase 4 but its foundation, a reproducible result hash, is laid in Phase 1 (T-186, T-265).

## 7. Decisions waiting on the founder

| Decision | Todo |
| --- | --- |
| Run the 30-day validation | T-017 |
| Language of the Phase 1 command-line tool and control plane | T-018 |
| z/OS specialist engagement | T-019 |
| Reconcile P0 priorities with the Phase 1 scope | T-020 |
| Open-source scope | T-021 |
| Security contact and response targets | T-016 |
| Repository protection settings | T-014, T-015 |
