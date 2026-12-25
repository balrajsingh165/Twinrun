# Twinrun todo

The single list of work for this repository. If a task is not here, it is not planned. If it is here and unticked, it is not done.

## Protocol

1. **Everything goes here first.** Before starting any task, find its item. If there is none, add one with the next free number in the matching section.
2. **Marking done.** When the work is finished and `python tools/verify.py` passes, tick the box and append the completion date at the end of the line:
   `- [x] T-101 Decode packed decimal (CMP-003) — done 2026-12-13`
3. **Never tick partial work.** Split the item and tick the part that is finished.
4. **Never delete items.** Finished items stay as the record. A dropped item is struck through with the reason and date.
5. **Same commit.** `todo.md` changes in the commit that does the work.
6. **IDs.** `T-` numbers are permanent. Codes in brackets are requirement IDs from [`docs/prd.md`](docs/prd.md), tracked in [`docs/requirements-traceability.md`](docs/requirements-traceability.md).
7. **Owner tags.** `[founder]` needs a human decision or action outside the codebase. `[z/OS]` needs the mainframe specialist.

## Every change, every time

These apply to 100% of changes. They are not ticked; they are the definition of done.

- Run `python tools/verify.py` and commit only when it prints `gate passed`.
- No comments in code. Every function, type, module and test has a two-to-three line docstring.
- Every new behaviour has a test, and the test docstring names the requirement it guards.
- No `unsafe`, no panics, no recursion, no unbounded loops, no unchecked arithmetic in library code.
- No production data, secrets or customer identifiers anywhere in the repository.
- Update the matching document in `docs/` when behaviour, formats, interfaces or security posture change.
- Update this file: add the item before the work, tick and date it after.
- Work on a branch, use a Conventional Commit message, and merge through a reviewed pull request.

## Phase 0: project bootstrap

- [x] T-001 Create the Rust workspace with a pinned toolchain (1.100.1), edition 2024 and a committed lockfile (SEC-004) — done 2026-12-13
- [x] T-002 Configure workspace lints: forbid `unsafe`, deny panics, indexing, unchecked arithmetic, `as` casts and missing docs (SEC-008) — done 2026-12-13
- [x] T-003 Add the single quality gate `tools/verify.py` covering format, lint, tests, docs, dependency policy and source policy (SEC-008) — done 2026-12-13
- [x] T-004 Add the source policy checker `tools/policy_check.py` with its own tests: no comments, two-to-three line docstrings — done 2026-12-13
- [x] T-005 Add the dependency policy `deny.toml`: advisories, licence allow-list, banned duplicates, crates.io only (SEC-008) — done 2026-12-13
- [x] T-006 Author the CI workflow with commit-pinned actions on Linux and Windows, plus the code page provenance job (SEC-004, SEC-008) — done 2026-12-13
- [x] T-007 Add repository hygiene files: `.gitignore`, `.gitattributes`, `.editorconfig`, `CODEOWNERS`, pull request template, Dependabot — done 2026-12-13
- [x] T-008 Write `CLAUDE.md` with commands, rules and the todo protocol — done 2026-12-13
- [x] T-009 Create the `docs/` set from the PRD: architecture, traceability, roadmap, standards, testing, formats, interfaces, risks, glossary, ADRs — done 2026-12-13
- [x] T-010 Create the security documentation: policy, posture and control matrix, threat model, secure development, data handling (SEC-008) — done 2026-12-13
- [x] T-011 Move `prd.md` into `docs/` — done 2026-12-13
- [x] T-012 Create this file with the full backlog derived from the PRD — done 2026-12-13
- [x] T-013 Push the bootstrap branch, open a pull request and confirm CI is green on both runners — done 2026-12-13
- [x] T-014 Protect `main`: pull request, all three CI checks up to date, linear history, resolved conversations, no force push or deletion, enforced for admins, squash merge only (SEC-008) — done 2026-12-13
- [ ] T-022 Require one approving review on `main` once a second maintainer exists. Set to zero while the owner is the only collaborator `[founder]`
- [x] T-015 Enable GitHub private vulnerability reporting, secret scanning and push protection (SEC-008) — done 2026-12-13
- [ ] T-016 Name a security contact and confirm the response targets in `docs/SECURITY.md` `[founder]`
- [ ] T-017 Decide whether to run the 30-day validation in PRD section 20. This is the decision the PRD asks for `[founder]`
- [x] T-018 Decide the language of the Phase 1 command-line tool: Rust, recorded in ADR 0005. The control-plane language stays open — done 2026-12-25
- [ ] T-019 Engage a z/OS specialist to review PRD sections 9, 10 and 12 and `docs/decoder-reference.md` (R5) `[founder]` `[z/OS]`
- [ ] T-020 Reconcile PRD priorities with PRD section 15.1. Several P0 requirements are outside the Phase 1 must-have list; see `docs/roadmap.md` `[founder]`
- [ ] T-021 Decide what is open source and under which licence terms: decoder, comparison engine, verifier (PRD open question 3) `[founder]`

## Validation: PRD section 20, before building beyond a prototype

- [ ] T-050 Interview 10 modernization leads: what verification they use, who signs off, what they would pay to shorten it (A1, A2) `[founder]`
- [ ] T-051 Interview 5 risk or internal-audit staff: is vendor-produced test evidence acceptable, and why (A1, R1) `[founder]`
- [ ] T-052 Interview 5 integrator delivery leads: person-days spent on output reconciliation per wave (A4) `[founder]`
- [ ] T-053 Prototype the copybook decoder and typed comparison on public sample data and measure throughput (A7). Decoder primitives are done; parser and comparison are not
- [ ] T-054 Obtain one real pair of legacy and target output files under a confidentiality agreement and produce a report (A3) `[founder]`
- [ ] T-055 Hold one session with a z/OS systems programmer on capture options and overhead `[founder]` `[z/OS]`
- [ ] T-056 Ask three prospects to sign a letter of intent for a paid pilot (A5) `[founder]`
- [ ] T-057 Review the stop conditions in PRD section 20.2 after 30 days and record the decision in `docs/roadmap.md` `[founder]`

## Phase 1: Twinrun Compare

Scope is PRD section 15.1. Exit criteria: two design partners run it on real outputs, one real defect found that existing tests missed, and a test lead reaches a first report in under one working day.

### Decoder: `twinrun-codec`

- [x] T-100 Canonical exact decimal with numeric equality, ordering, text parsing and display (CMP-004) — done 2026-12-13
- [x] T-101 Decode packed decimal, zoned decimal with trailing embedded sign, and big-endian binary of 2, 4 and 8 bytes (CMP-003) — done 2026-12-13
- [x] T-102 Decode and encode EBCDIC code pages CP037, CP500, CP1047 and CP1140 from digest-pinned ICU tables, with an exhaustive round-trip test (CMP-002) — done 2026-12-13
- [x] T-103 Decode native byte order binary (`COMP-5`) including little-endian targets (CMP-003) — done 2026-12-25
- [ ] T-104 Decode floating point: `COMP-1` and `COMP-2` in IBM hexadecimal and IEEE binary forms (CMP-003) `[z/OS]`
- [x] T-105 Decode EBCDIC zoned sign variants: `SIGN LEADING` and `SIGN SEPARATE`, leading and trailing (CMP-003) — done 2026-12-25
- [ ] T-112 Decode ASCII zoned overpunch as written by migrated target-side files (CMP-003)
- [ ] T-106 Add a strict sign mode that accepts preferred sign codes only, and validate unsigned fields (CMP-003) `[z/OS]`
- [ ] T-107 Prove decoders against a reference: generate a corpus with an open-source COBOL compiler and compare decoded values (CMP-003 acceptance, PRD section 18)
- [x] T-108 Add exact decimal difference and absolute and relative tolerance checks (CMP-008) — done 2026-12-25
- [ ] T-109 Add a benchmark harness with recorded baselines and a regression threshold (PRD section 10.4)
- [ ] T-110 Add fuzz targets for every decoder entry point (PRD section 18)
- [ ] T-111 Confirm the truncation semantics of binary fields under `TRUNC(STD)`, `TRUNC(OPT)` and `TRUNC(BIN)` and document the comparison impact `[z/OS]`

### Copybook parser: `twinrun-copybook`

- [x] T-120 Tokenize fixed and free format copybook source: sequence and indicator columns, comment and debug lines, inline comments, literals, separator periods. Continuation lines are refused (CMP-001) — done 2026-12-25
- [x] T-121 Parse data description entries: level numbers, names, `FILLER`, `PIC`, `USAGE`, `SIGN`, `OCCURS`, `REDEFINES`, `VALUE`, and levels 77 and 88. Level 66 is refused (CMP-001) — done 2026-12-25
- [x] T-122 Expand picture strings into category, digits, scale and length, including `S`, `V`, editing symbols and repeat counts. `P` and `E` are refused (CMP-001) — done 2026-12-25
- [x] T-123 Build the layout tree iteratively with a level stack and store it in an index-based arena. No recursion (CMP-001) — done 2026-12-25
- [x] T-124 Support `REDEFINES`, including redefinition of groups and records (CMP-001) — done 2026-12-25
- [x] T-125 Support fixed `OCCURS`, including nested tables (CMP-001) — done 2026-12-25
- [ ] T-126 Support `OCCURS DEPENDING ON` with per-record length resolution (CMP-001)
- [x] T-127 Compute offsets and lengths with checked arithmetic under explicit limits: source size, entry count, digits, record length (CMP-001) — done 2026-12-25
- [x] T-128 Report unsupported clauses explicitly and count the affected bytes as unparsed. Never skip silently (CMP-023, R10) — done 2026-12-25
- [ ] T-129 Pass a public copybook test corpus and add a parser fuzz target (CMP-001 acceptance, PRD section 18)
- [x] T-130 Publish the supported copybook subset in `docs/copybook-reference.md` (R10) — done 2026-12-25
- [x] T-134 Parse `OCCURS DEPENDING ON` and reserve storage for the maximum count, keeping the controlling field name (CMP-001) — done 2026-12-25
- [x] T-135 Refuse every construct that would change offsets unpredictably with a line-numbered error that carries no copybook text (CMP-001, R10) — done 2026-12-25
- [ ] T-131 Support continuation lines for literals in fixed format (CMP-001)
- [ ] T-132 Support level 66 `RENAMES` (CMP-001)
- [ ] T-133 Support `P` scaling positions in numeric pictures (CMP-001) `[z/OS]`
- [ ] T-136 Support `SYNCHRONIZED` and compute slack bytes as the z/OS compiler does (CMP-001) `[z/OS]`

### Records and import

- [x] T-140 Read fixed-length records as a stream with a reused buffer (CAP-001) — done 2026-12-25
- [ ] T-141 Read variable-length records with record descriptor words. Confirm need with a design partner first (CAP-001)
- [ ] T-142 Select the layout of each record by a discriminator field: header, detail, trailer (CMP-007)
- [ ] T-143 Read CSV with declared types (CAP-001, CMP-012)
- [ ] T-144 Read JSON lines with declared types (CMP-012)
- [ ] T-145 Define the typed columnar batch that both sides decode into, and decide on Apache Arrow in an ADR (PRD section 11.3 decision 1)
- [ ] T-146 Import message logs and pair requests with responses by correlation identifier (CAP-002)
- [ ] T-147 Tag fixtures by business date, calendar event and transaction type (CAP-016)
- [ ] T-148 Prove a 10 GB fixed-width file imports with its copybook and no manual conversion (CAP-001 acceptance)
- [ ] T-149 Decode and normalize dates: ISO, `YYYYMMDD` and Julian `YYYYDDD`, with time zones (CMP-010)
- [ ] T-150 Implement string normalization options per field: trailing spaces, padding, case, null versus spaces versus low-values (CMP-011)
- [x] T-151 Compile a layout into a decoding plan: one slot per field occurrence, decoder per slot, record decoded into reused cells with field errors kept per cell (CAP-001, CMP-016) — done 2026-12-25
- [x] T-152 Decode exactly one definition per `REDEFINES` area, chosen explicitly in the plan (CMP-001) — done 2026-12-25
- [x] T-153 Decide `OCCURS DEPENDING ON` presence per record in fixed-length files, reporting out-of-range and unreadable counts (CMP-001) — done 2026-12-25
- [x] T-154 Measure record decoding throughput at the PRD target shape: 500 bytes, 40 fields (PRD section 10.4) — done 2026-12-25

### Mapping and alignment

- [ ] T-160 Define the mapping file model, publish its schema and validate files against it (PRD section 12.4)
- [x] T-161 Align records by business key with a streaming merge join when inputs are sorted, stopping on out-of-order input (CMP-005) — done 2026-12-25
- [ ] T-162 Align unsorted inputs under a fixed memory bound with an external sort or partitioned hash join (CMP-005, PRD section 10.4)
- [x] T-192 Align inputs sorted in EBCDIC collating order, as files sorted on z/OS are (CMP-005) — done 2026-12-25
- [x] T-163 Detect and count matched, missing, extra and duplicate records, and records with undecodable keys (CMP-005) — done 2026-12-25
- [ ] T-164 Compare order-insensitively when order is not part of the contract (CMP-006)
- [ ] T-165 Compare across formats through a mapping: fixed-width against JSON (CMP-012)

### Comparison

- [x] T-189 Compare numbers exactly, text by content and unparsed fields byte for byte, with presence and decoding failures as their own outcomes (CMP-004, CMP-016, CMP-023) — done 2026-12-25
- [ ] T-180 Compare dates by declared type and format (CMP-004, CMP-010)
- [x] T-190 Apply absolute numeric tolerance and ignore rules per field in the comparison (CMP-008, RUL-002) — done 2026-12-25
- [ ] T-181 Apply relative numeric tolerance per field from rule files (CMP-008)
- [ ] T-182 Compare return codes, abends, error messages and exception paths (CMP-016)
- [ ] T-183 Compare batch end state: full file or table, row differences reported with keys (CMP-014)
- [x] T-191 Compute control totals: record count, exact sum per numeric field, order-insensitive record hash (CMP-018) — done 2026-12-25
- [ ] T-184 Measure control totals against the target of under one minute per GB (CMP-018)
- [x] T-185 Compare binary and opaque fields byte-wise and count them as not semantically verified (CMP-023) — done 2026-12-25
- [ ] T-186 Compute the result hash from fixture, rule-set and output hashes plus engine version (CMP-021)
- [ ] T-187 Define the difference record and its store, and decide on Parquet with DuckDB in an ADR (PRD section 11.2)
- [ ] T-188 Store target outputs before scoring so a rule change re-scores without a re-run (CMP-022)

### Rules

- [ ] T-200 Define the YAML rule language and publish its schema (RUL-001)
- [ ] T-201 Implement rule types: ignore, tolerance, normalization, value mapping, key mapping, expected change (RUL-002)
- [ ] T-202 Reject any rule without an owner, a reason and a scope. Support optional expiry (RUL-003)
- [ ] T-203 Report expected changes as accepted with their ticket. Never hide them (RUL-004)
- [ ] T-204 Preview how many current differences a proposed rule would suppress, on stored outputs (RUL-005)
- [ ] T-205 Keep every rule version with author, approver and timestamp (RUL-008)

### Triage

- [x] T-240 Cluster differences by field and difference pattern (TRI-001) — done 2026-12-25
- [x] T-241 Show count, first seen and example records for each cluster (TRI-002) — done 2026-12-25
- [ ] T-242 Produce the side-by-side record view: decoded names, highlighted differences, raw bytes on demand (TRI-004)
- [ ] T-243 Classify clusters with exactly one status at a time (TRI-005)
- [ ] T-244 Reopen a resolved cluster that reappears instead of creating a new one (TRI-009)
- [ ] T-245 Record every cluster affected by a bulk action in the audit log (TRI-011)

### Evidence

- [ ] T-260 Write a complete run record: fixtures, rule-set version, target build, environment, times, operator, result hash (EVD-001)
- [ ] T-261 Sign run records with a customer-held key and fail verification on any change (EVD-002)
- [ ] T-262 Keep an append-only, hash-chained audit log where a deleted entry is detectable (EVD-003)
- [ ] T-263 Generate the equivalence report as PDF and JSON from the run record with no manual editing (EVD-004)
- [ ] T-264 Generate the limitations section automatically and refuse to produce a report without it (EVD-009, UXI-008, SED-007)
- [ ] T-265 Build the evidence pack so an independent party reproduces the result hash offline (EVD-005)
- [ ] T-266 Record approvals: who accepted which difference or gap, when, under what authority (EVD-007)

### Command line, API and web view

- [x] T-286 Build the `twinrun` command with `demo`, `layout` and `compare` on supplied files, text and JSON reports (INT-001) — done 2026-12-25
- [ ] T-280 Add the remaining Phase 1 commands of PRD section 13.1: project, fixture import, rules preview, clusters, evidence export (INT-001)
- [x] T-281 Define and document the exit code contract so a failing run blocks a merge (GAT-002) — done 2026-12-25
- [ ] T-282 Emit the machine-readable result of PRD section 13.3 (INT-007 groundwork)
- [ ] T-283 Package the single-node install (PRD section 10.6)
- [x] T-287 Release workflow: tagged builds for Linux (static), Windows and macOS with SHA-256 checksums published as a GitHub release — done 2026-12-25
- [x] T-288 Documentation site for users at docs-twinrun.fortiqo.xyz: download, install, quick start with real terminal images, reference — done 2026-12-25
- [x] T-289 Point the DNS name docs-twinrun.fortiqo.xyz at GitHub Pages with a CNAME record in Cloudflare and enforce HTTPS — done 2026-12-26
- [x] T-290 Publish v0.1.0-alpha: merge to main and push the tag; four binaries and checksums released — done 2026-12-26
- [ ] T-284 Build the minimal web view for runs and clusters (UXI-002, UXI-003)
- [ ] T-285 Define the REST API with an OpenAPI specification. The web view uses only this API (INT-002)

### Quality of Twinrun itself: PRD section 18

- [x] T-300 Add property-based tests: a dataset compared with itself yields zero differences; every injected mutation is found — done 2026-12-25
- [ ] T-301 Add fuzz targets for the copybook parser and every file reader
- [ ] T-302 Build the reference application: one faithful migration and one with seeded defects. All seeded defects must be found
- [ ] T-303 Add a CI job that executes every run twice and fails when result hashes differ (CMP-021)
- [ ] T-304 Measure test coverage in CI and set a threshold
- [ ] T-305 Add throughput benchmarks against the target of 50,000 records per second per worker [T]
- [ ] T-306 Define the process that turns every reported false difference into a regression test
- [ ] T-307 Add the upgrade-safety test: evidence packs from older releases verify with every new release

### Security work for Phase 1

- [ ] T-320 Add secret scanning to the gate and CI (SEC-008)
- [ ] T-321 Generate a software bill of materials for every build (SEC-004)
- [ ] T-322 Sign release artifacts and document verification (SEC-004)
- [ ] T-323 Prove builds are reproducible with a two-build comparison in CI (SEC-004)
- [ ] T-324 Extend the threat model for each new component before it merges (PRD section 18)
- [ ] T-325 Encrypt data at rest with customer-managed keys and prove revocation makes data unreadable (SEC-001, SEC-002, VLT-006)
- [ ] T-326 Read secrets only from the customer's vault. No secrets in configuration files (SEC-006)
- [ ] T-327 Enforce log redaction with a test that fails when a field value reaches a log (PRD section 10.2)
- [ ] T-328 Run the advisory check nightly, not only on change (SEC-008)
- [ ] T-329 Replace the compiled `cargo-deny` install in CI with a checksum-verified binary to shorten runs

### P0 requirements outside the PRD 15.1 must-have list

Pending T-020. Each is P0 in PRD section 9 but absent from, or contradicted by, the Phase 1 scope in section 15.1.

- [ ] T-360 Field-level masking with deterministic tokenization, identical keys on both sides, and a policy report (MSK-001, MSK-002, MSK-005, MSK-008)
- [ ] T-361 Vault: open fixture format, content addressing, write-once versions, versioned suites, customer storage (VLT-001 to VLT-005)
- [ ] T-362 Coverage: inventory, per-item status, calendar classes, field coverage (COV-001, COV-002, COV-003, COV-005)
- [ ] T-363 Single sign-on through SAML and OIDC. Section 15.1 lists it as nice to have (INT-003)
- [ ] T-364 Git integration with rule impact preview on pull requests. Section 15.1 lists it as nice to have (INT-004)
- [ ] T-365 Role-based access, project isolation, metadata backup and restore (ADM-001, ADM-002, ADM-006)
- [ ] T-366 Remaining interface requirements: project home, rule editor, copybook workbench, CSV export, qualified status wording (UXI-001, UXI-004, UXI-005, UXI-007, UXI-008)

## Phase 1: nice to have

- [ ] T-400 Condition mining: recover the input predicate that separates differing from matching records (TRI-003)
- [ ] T-401 Rounding-mode analysis: label half-up versus half-even differences (CMP-009)

## Phase 2: Twinrun Replay (PRD section 15.2)

Exit criterion: one partner runs replay in CI on every regeneration of at least one application. Break each item down before starting it.

- [ ] T-500 HTTP and MQ capture at the edge, outside the mainframe (CAP-003, CAP-004)
- [ ] T-501 Replay engine with virtual clock and per-key ordering (RPL-001 to RPL-009, RPL-011, RPL-012)
- [ ] T-502 Snapshot seeding with mapping reuse, state reset and drift detection (SED-001, SED-003 to SED-006)
- [ ] T-503 Service virtualization for external calls and capture of outbound calls (RPL-005, RPL-006, CMP-015)
- [ ] T-504 Database-change comparison through target-side change capture (CAP-008, CMP-013)
- [ ] T-505 Coverage views by inventory, calendar, data variant and production frequency (COV-004, COV-007 to COV-009)
- [ ] T-506 Ticketing integration and approval workflow with segregation of duties (TRI-008, RUL-006, RUL-007)
- [ ] T-507 Scale comparison to one billion records with horizontal workers (CMP-020)
- [ ] T-508 Remaining P1 items: latency comparison, report-file comparison, retention, de-duplication, synthetic fixtures (CMP-017, CMP-019, VLT-007, VLT-008, VLT-010)

## Phase 3: Twinrun Capture for z/OS (PRD section 15.3)

Must not start until the open design questions in PRD section 11.5 have answers. Exit criterion: production capture at one customer inside the agreed overhead budget for 30 days.

- [ ] T-600 Answer the five open design questions of PRD section 11.5 `[founder]` `[z/OS]`
- [ ] T-601 Capture for the first subsystem a design partner needs: CICS, batch context or database changes (CAP-005, CAP-008, CAP-011)
- [ ] T-602 Mask before data leaves the system of origin, with keys in the customer's key service (MSK-003, MSK-004, MSK-006, MSK-007)
- [ ] T-603 Overhead budget, automatic pause, sampling and capture health (CAP-012, CAP-013, CAP-015)
- [ ] T-604 Systems-programmer documentation and one-step removal (CAP-014, SEC-009)
- [ ] T-605 Independent penetration test before general availability (SEC-007)

## Phase 4: Twinrun Assure (PRD section 15.4)

- [ ] T-700 Policy gates and readiness views across waves (GAT-001, GAT-003, GAT-004)
- [ ] T-701 Post-cutover shadow comparison and rollback signals (GAT-005, GAT-006)
- [ ] T-702 Control-mapping templates and regulator packs (EVD-008, EVD-010, EVD-011)
- [ ] T-703 Open-source offline verifier (EVD-006)
- [ ] T-704 Additional legacy platforms and capture types (CAP-006, CAP-007, CAP-009, CAP-017)
- [ ] T-705 Agent-facing interfaces: MCP server, vendor result importers, adapter plug-ins (INT-008, INT-009, RPL-010)
