# Requirements traceability

This matrix lists every numbered requirement in the [PRD](prd.md), the component that owns it, its delivery status and the tests that prove it. It is the engineering view of PRD sections 9 and 10.1.

## How to use this document

- **The PRD stays the source of truth for wording.** Requirement text and acceptance criteria below are copied from it. If the PRD changes, update this file in the same pull request.
- **A requirement is `Done` only when its acceptance criterion is proven by an automated test** that runs in the quality gate. Name that test in the Evidence column.
- **Every test docstring names the requirement it guards** (for example `Guards CMP-003`). Search the code for an ID to find its tests.
- **Work is planned in [`todo.md`](../todo.md).** Each todo item names the requirement IDs it advances.
- **Status values:** `Not started`, `Foundation only` (supporting code exists, the criterion is not yet testable), `Partial` (some of the criterion is proven), `Met at decoder level` or `Met at library level` (proven for the library, not yet through the product), `Done`.

## Priority and phase

| Priority | Meaning in the PRD | Phase | Count |
| --- | --- | --- | --- |
| P0 | Required for Phase 1, Twinrun Compare | 1 | 76 |
| P1 | Required for Phases 2 and 3 | 2 to 3 | 68 |
| P2 | Later | Later | 12 |
| **Total** | | | **156** |

## Summary by area

| Area | Name | PRD section | P0 | P1 | P2 | Total |
| --- | --- | --- | --- | --- | --- | --- |
| CAP | Capture | 9.1 | 3 | 10 | 4 | 17 |
| MSK | Masking and privacy | 9.2 | 4 | 4 | 0 | 8 |
| VLT | Vault and fixtures | 9.3 | 6 | 3 | 1 | 10 |
| SED | State seeding | 9.4 | 1 | 5 | 1 | 7 |
| RPL | Replay | 9.5 | 0 | 11 | 1 | 12 |
| CMP | Comparison | 9.6 | 17 | 6 | 0 | 23 |
| RUL | Rules | 9.7 | 6 | 3 | 0 | 9 |
| TRI | Triage | 9.8 | 6 | 5 | 0 | 11 |
| COV | Coverage | 9.9 | 4 | 4 | 1 | 9 |
| EVD | Evidence | 9.10 | 7 | 4 | 0 | 11 |
| GAT | Gates | 9.11 | 1 | 3 | 2 | 6 |
| INT | Integrations | 9.12 | 4 | 4 | 2 | 10 |
| ADM | Administration and access | 9.13 | 3 | 3 | 0 | 6 |
| UXI | User interface | 9.14 | 7 | 1 | 0 | 8 |
| SEC | Security | 10.1 | 7 | 2 | 0 | 9 |
| **All** | | | **76** | **68** | **12** | **156** |

## Status on 2026-12-25

| Status | Requirements |
| --- | --- |
| Not started | 140 |
| Partial | 10 |
| Met at library level | 4 |
| Met at decoder level | 1 |
| Started | 1 |

Phase 1 has delivered the decoders, the copybook parser, record decoding, key-aligned comparison and clustering. No requirement is `Done` yet, because none is exercised end to end through the product.

## CAP: Capture (PRD 9.1)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CAP-001 | P0 | 1 | Import customer-supplied batch input and output files (sequential, VSAM unloads, Db2 unloads, CSV, fixed-width) | A 10 GB fixed-width file with a matching copybook imports without manual conversion | Ingest gateway (import) | Partial | `twinrun-record` streams fixed-length records and decodes them with a copybook layout (`tests/records.rs`). Open: the 10 GB acceptance run, variable-length records, CSV and Db2 unloads (T-141, T-143, T-148) |
| CAP-002 | P0 | 1 | Import customer-supplied message logs (MQ message dumps, HTTP access logs with bodies, Kafka topic exports) | Request and response pairs are reconstructed by correlation identifier with 100% pairing on a clean log | Ingest gateway (import) | Not started |  |
| CAP-003 | P1 | 2 to 3 | Capture HTTP, REST and SOAP traffic at a proxy or sidecar in front of legacy services | Requests and responses are recorded with headers, body, timing and a stable transaction identifier | Capture components | Not started |  |
| CAP-004 | P1 | 2 to 3 | Capture IBM MQ request and reply traffic without changing applications | Messages on configured queues are recorded with message descriptor fields and payload, in put order | Capture components | Not started |  |
| CAP-005 | P1 | 2 to 3 | Capture CICS transaction inputs and outputs (COMMAREA, channels and containers) | For a configured transaction, each execution yields one recorded input and output pair with task identifiers | Capture components | Not started |  |
| CAP-006 | P2 | Later | Capture IMS transaction messages | Input and output message segments are recorded per transaction code | Capture components | Not started |  |
| CAP-007 | P2 | Later | Capture 3270 screen sessions as field-level interactions | A scripted user session is recorded as ordered screens with named fields, not as raw data streams only | Capture components | Not started |  |
| CAP-008 | P1 | 2 to 3 | Capture database changes as before and after images through change data capture or log reading | Every insert, update and delete in configured tables during the window is recorded with commit order | Capture components | Not started |  |
| CAP-009 | P2 | Later | Capture read sets: the rows a transaction read, where the platform allows | For supported subsystems, replay can supply exactly the rows the legacy transaction read | Capture components | Not started |  |
| CAP-010 | P1 | 2 to 3 | Capture sources of non-determinism: system date and time, sequence and identity values, random values, and responses from external systems | A replay with captured values produces byte-identical output on the legacy system itself | Capture components | Not started |  |
| CAP-011 | P1 | 2 to 3 | Capture batch job context: job name, step, parameters, input dataset versions, return codes, start and end times | A job run can be listed with all datasets it read and wrote | Capture components | Not started |  |
| CAP-012 | P1 | 2 to 3 | Sampling controls by transaction type, time window, percentage and business key | Setting 5% sampling yields between 4.5% and 5.5% of executions over one hour of steady traffic | Capture components | Not started |  |
| CAP-013 | P1 | 2 to 3 | Overhead budget with automatic pause | Capture suspends within 60 seconds when measured overhead exceeds the configured limit, and logs the event | Capture components | Not started |  |
| CAP-014 | P1 | 2 to 3 | One-step enable, disable and removal of every capture component | A systems programmer removes all components with a single documented procedure and no residual resources | Capture components | Not started |  |
| CAP-015 | P1 | 2 to 3 | Capture-health view showing volume, lag, drops and overhead | Dropped records are counted and never silently ignored | Capture components | Not started |  |
| CAP-016 | P0 | 1 | Tag recordings by business date, calendar event (month-end, quarter-end, year-end) and transaction type | Fixtures can be filtered by any tag | Ingest gateway (import) | Not started |  |
| CAP-017 | P2 | Later | Capture from non-mainframe legacy systems (Java EE, AS/400, Oracle) through the same proxy and database-change paths | A Java EE application behind the proxy is captured with no code change | Capture components | Not started |  |

## MSK: Masking and privacy (PRD 9.2)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| MSK-001 | P0 | 1 | Field-level masking rules defined against copybook or schema field names | A rule on a named field applies to every record layout that includes it | Masking engine | Not started |  |
| MSK-002 | P0 | 1 | Deterministic tokenization so the same input value always maps to the same token within a project | Joins and key matching still work after masking | Masking engine | Not started |  |
| MSK-003 | P1 | 2 to 3 | Format-preserving masking for numeric identifiers, dates and check-digit fields | Masked account numbers pass the target system's format validation | Masking engine | Not started |  |
| MSK-004 | P1 | 2 to 3 | Masking executes before data leaves the system of origin when capture components are installed | Network inspection shows no clear-text values of masked fields leaving the source | Masking engine | Not started |  |
| MSK-005 | P0 | 1 | Both sides are masked with the same keys so comparison remains valid | A field that is equal before masking is equal after masking | Masking engine | Not started |  |
| MSK-006 | P1 | 2 to 3 | Discovery scan that proposes fields likely to hold personal or payment data | On a labelled sample, the scan finds at least 95% of labelled sensitive fields [T] | Masking engine | Not started |  |
| MSK-007 | P1 | 2 to 3 | Masking keys held in the customer's key-management system | Twinrun cannot unmask data without a call to the customer's key service | Masking engine | Not started |  |
| MSK-008 | P0 | 1 | Masking policy report listing every field, its rule and its approver | The report exports as part of the evidence pack | Masking engine | Not started |  |

## VLT: Vault and fixtures (PRD 9.3)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| VLT-001 | P0 | 1 | Store fixtures in an open, documented format | A third party can read a fixture using only the published specification | Vault | Not started |  |
| VLT-002 | P0 | 1 | Content-addressed storage with a hash per fixture and per suite | Changing one byte changes the hash and is detected on read | Vault | Not started |  |
| VLT-003 | P0 | 1 | Fixtures are write-once. Corrections create a new version with lineage | No API or interface path can modify a stored fixture | Vault | Not started |  |
| VLT-004 | P0 | 1 | Suites group fixtures and are versioned | A verification run records the exact suite version it used | Vault | Not started |  |
| VLT-005 | P0 | 1 | Storage on customer-controlled object storage or file systems | Deployment succeeds with S3-compatible storage and with a mounted file system | Vault | Not started |  |
| VLT-006 | P0 | 1 | Encryption at rest with customer-managed keys | Data is unreadable when the key is revoked | Vault | Not started |  |
| VLT-007 | P1 | 2 to 3 | Retention policies per project with legal-hold override | Expired fixtures are deleted and the deletion is logged. Held fixtures are not deleted | Vault | Not started |  |
| VLT-008 | P1 | 2 to 3 | De-duplication of equivalent recordings | A suite can be reduced to one representative per behavior class while preserving coverage metrics | Vault | Not started |  |
| VLT-009 | P2 | Later | Suite minimization that keeps the smallest set covering all observed behavior classes | Minimized suite run time is reported next to coverage retained | Vault | Not started |  |
| VLT-010 | P1 | 2 to 3 | Synthetic fixtures authored by users for behavior not yet seen in production | A synthetic fixture is clearly labelled and reported separately from recorded ones | Vault | Not started |  |

## SED: State seeding (PRD 9.4)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SED-001 | P1 | 2 to 3 | Snapshot mode: load a point-in-time copy of legacy data into the target before replay, using the customer's own data-migration mapping | Target row counts and checksums match the mapped snapshot before replay starts | Seeder | Not started |  |
| SED-002 | P2 | Later | Read-set mode: for each transaction, load only the rows it read on the legacy system | A transaction replays correctly against an otherwise empty database | Seeder | Not started |  |
| SED-003 | P1 | 2 to 3 | Schema mapping between legacy record layouts and target tables, declared once and reused by seeding and comparison | The same mapping file drives both seed and data-change comparison | Seeder | Not started |  |
| SED-004 | P1 | 2 to 3 | State reset between runs | Two consecutive runs of the same suite produce identical results | Seeder | Not started |  |
| SED-005 | P1 | 2 to 3 | Ordered replay with cumulative state for sequences where each transaction depends on the previous one | A day of transactions replayed in commit order ends with matching end-of-day state | Seeder | Not started |  |
| SED-006 | P1 | 2 to 3 | State-drift detection during long replays | The first transaction after which target state diverges from legacy state is identified | Seeder | Not started |  |
| SED-007 | P0 | 1 | Compare-only fallback when seeding is impossible, with the limitation stated in the report | Reports generated without controlled state carry a visible warning | Seeder | Not started |  |

## RPL: Replay (PRD 9.5)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RPL-001 | P1 | 2 to 3 | Drivers for HTTP, REST, SOAP, gRPC, MQ, Kafka and JDBC-invoked procedures | Each driver passes its conformance suite | Replay engine and drivers | Not started |  |
| RPL-002 | P1 | 2 to 3 | Batch driver that stages input files, triggers the target job and collects outputs | A nightly job is replayed end to end from one command | Replay engine and drivers | Not started |  |
| RPL-003 | P1 | 2 to 3 | Virtual clock: the target sees the business date and time of the recording | Date-dependent logic produces the legacy result. Supported injection methods are documented per runtime | Replay engine and drivers | Not started |  |
| RPL-004 | P1 | 2 to 3 | Injection of recorded sequence, identity and random values where the target exposes a hook | Generated identifiers match, or are mapped and excluded by rule with a stated reason | Replay engine and drivers | Not started |  |
| RPL-005 | P1 | 2 to 3 | Service virtualization: recorded responses from external systems are served to the target | The target makes no real outbound call during replay unless allowed | Replay engine and drivers | Not started |  |
| RPL-006 | P1 | 2 to 3 | Capture of the target's outbound calls for comparison with the legacy system's outbound calls | A missing, extra or changed outbound message is reported as a difference | Replay engine and drivers | Not started |  |
| RPL-007 | P1 | 2 to 3 | Ordering modes: strict serial, per-key serial, and concurrent | Per-key mode preserves order for the same account while parallelizing across accounts | Replay engine and drivers | Not started |  |
| RPL-008 | P1 | 2 to 3 | Rate control, including faster-than-real-time replay | 1 million simple transactions replay in under one hour on the reference environment [T] | Replay engine and drivers | Not started |  |
| RPL-009 | P1 | 2 to 3 | Resume after interruption without re-running completed transactions | A killed run resumes and yields the same result hash as an uninterrupted run | Replay engine and drivers | Not started |  |
| RPL-010 | P2 | Later | Target adapters as plug-ins with a published interface | A partner builds an adapter without changes to core | Replay engine and drivers | Not started |  |
| RPL-011 | P1 | 2 to 3 | Dry-run that validates connectivity, schema mapping and clock injection before a full replay | Misconfiguration is reported in under five minutes | Replay engine and drivers | Not started |  |
| RPL-012 | P1 | 2 to 3 | Never replay into a production target | Replay refuses to start unless the environment is registered as non-production, with an explicit override that is logged | Replay engine and drivers | Not started |  |

## CMP: Comparison (PRD 9.6)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CMP-001 | P0 | 1 | Parse COBOL copybooks, including REDEFINES, OCCURS, OCCURS DEPENDING ON, and nested groups | The parser passes a public copybook test corpus and the customer's own copybooks | `twinrun-copybook` | Partial | Layouts with `REDEFINES`, nested `OCCURS`, `OCCURS DEPENDING ON` (maximum size) and nested groups resolve exactly in `tests/layout.rs`. Open: public corpus (T-129), per-record `DEPENDING ON` (T-126), the constructs listed in `docs/copybook-reference.md` section 14 |
| CMP-002 | P0 | 1 | Decode EBCDIC code pages, including at least CP037, CP1047, CP500 and CP1140 | Round-trip of all code points in each supported page | `twinrun-codec` | Met at decoder level | `ebcdic::tests::every_byte_round_trips_in_every_page` covers CP037, CP500, CP1047, CP1140 |
| CMP-003 | P0 | 1 | Decode numeric storage formats: zoned decimal, packed decimal (COMP-3), binary (COMP, COMP-4, COMP-5), and floating point (COMP-1, COMP-2) | Decoded values match a reference implementation on a generated corpus | `twinrun-codec`, `twinrun-record` | Partial | Zoned in all four EBCDIC sign positions, packed and binary in both byte orders decode, alone and through a layout (`zoned_sign`, `packed`, `binary`, `tests/records.rs`). Open: COMP-1, COMP-2, ASCII overpunch, strict signs, reference corpus (T-104, T-106, T-107, T-112) |
| CMP-004 | P0 | 1 | Typed comparison: values are compared as numbers, dates, strings or bytes according to their declared type | `00012.50` in a legacy file equals `12.5` in a JSON response when both map to the same decimal field | `twinrun-codec`, `twinrun-compare` | Partial | `decimal::tests::equal_numbers_are_structurally_equal`; numbers, text and bytes compared by type in `tests/compare.rs`. Open: dates (T-149) and cross-format typing (T-165) |
| CMP-005 | P0 | 1 | Record alignment by declared business key, with detection of missing, extra and duplicate records | A run reports counts of matched, missing, extra and duplicate records | `twinrun-compare` | Met at library level | Streaming merge join counts matched, missing, extra and duplicate records (`missing_and_extra_records`, `duplicate_and_invalid_keys_are_reported`); unsorted input stops the run. Unsorted inputs need T-162 |
| CMP-006 | P0 | 1 | Order-insensitive comparison where order is not part of the contract | Two files with the same records in different order compare as equal when the rule is set | Comparison engine | Not started |  |
| CMP-007 | P0 | 1 | Multi-record-type files, with layout chosen by a discriminator field | Header, detail and trailer records are each parsed with the correct layout | Comparison engine | Not started |  |
| CMP-008 | P0 | 1 | Numeric tolerance rules, absolute and relative, per field | A tolerance of 0.01 passes a difference of 0.005 and fails 0.02 | `twinrun-codec`, `twinrun-compare` | Met at library level | `tolerance::tests::absolute_tolerance_matches_the_acceptance_example`; per-field absolute tolerance in `tolerance_applies_per_field`. Relative tolerance per field and YAML rules are T-201 |
| CMP-009 | P1 | 2 to 3 | Rounding-mode analysis: when values differ within one unit of last place, report the likely rounding mode on each side | Half-up versus half-even differences are labelled as such | Comparison engine | Not started |  |
| CMP-010 | P0 | 1 | Date and time normalization across formats and time zones | `2026-12-13`, `20261213` and Julian `2026347` compare as equal for a date field | Comparison engine | Not started |  |
| CMP-011 | P0 | 1 | String normalization options: trailing spaces, padding, case, null versus spaces versus low-values | Each option can be enabled per field and is recorded in the result | Comparison engine | Not started |  |
| CMP-012 | P0 | 1 | Structured-format comparison for JSON, XML, CSV and fixed-width, including cross-format comparison | A fixed-width legacy response is compared with a JSON target response through a mapping | Comparison engine | Not started |  |
| CMP-013 | P1 | 2 to 3 | Database-change comparison: the set of inserts, updates and deletes on the target equals the mapped set on the legacy system | An update to an unexpected column is reported | Comparison engine | Not started |  |
| CMP-014 | P0 | 1 | End-state comparison for batch: full table or file comparison after the job | Row-level differences are reported with keys | `twinrun-compare` | Partial | Whole-file comparison with row differences reported by key (`field_differences_carry_both_values`). Tables need database unloads (T-148) |
| CMP-015 | P1 | 2 to 3 | Outbound-message comparison, including count, order where relevant, destination and payload | A missing downstream notification is reported | Comparison engine | Not started |  |
| CMP-016 | P0 | 1 | Return codes, abends, error messages and exception paths are compared, not only successful outputs | A legacy rejection that the target accepts is reported as a difference | `twinrun-record`, `twinrun-compare` | Partial | A value that decodes on one side only is a difference (`invalid_values_are_compared`). Return codes and abends need job context (T-182) |
| CMP-017 | P1 | 2 to 3 | Report and print-file comparison with layout awareness (page headers, carriage control, totals) | A report differing only in page-break position is classed separately from one differing in totals | Comparison engine | Not started |  |
| CMP-018 | P0 | 1 | Aggregate and control-total comparison (counts, sums, hash totals) as a fast first pass | Control totals are produced in under one minute per GB on the reference machine [T] | `twinrun-compare` | Partial | Counts, exact sums per numeric field and an order-insensitive hash (`control_totals`). The one-minute-per-GB target is not measured |
| CMP-019 | P1 | 2 to 3 | Latency comparison per transaction type, reported as distributions | The report shows median and 99th-percentile response time for both sides | Comparison engine | Not started |  |
| CMP-020 | P1 | 2 to 3 | Scale: compare 1 billion records in a single run using horizontal workers | Linear scaling to at least 32 workers on the reference corpus [T] | Comparison engine | Not started |  |
| CMP-021 | P0 | 1 | Deterministic results: the same fixtures, rules and target outputs always yield the same result hash | Re-evaluation produces an identical hash | `twinrun-compare` | Partial | Identical differences in identical order on every run (`comparison_is_deterministic`, `parsing_is_deterministic`). The result hash is not built (T-186) |
| CMP-022 | P0 | 1 | Re-evaluation without re-run: new rules can be applied to stored outputs | A rule change re-scores a completed run without contacting the target | Comparison engine | Not started |  |
| CMP-023 | P0 | 1 | Binary and opaque fields are compared byte-wise and flagged as unparsed | Unparsed bytes are counted in coverage as not semantically verified | `twinrun-record`, `twinrun-compare` | Met at library level | Unparsed fields compared byte for byte (`unparsed_fields_are_compared_bytewise`) and counted (`unparsed_fields_are_counted`) |

## RUL: Rules (PRD 9.7)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RUL-001 | P0 | 1 | Declarative rule language in YAML, stored in the customer's Git repository | A rule file validates against a published schema | Rules | Not started |  |
| RUL-002 | P0 | 1 | Rule types: ignore field, tolerance, normalization, value mapping, key mapping, expected change | Each type has documented semantics and tests | Rules | Not started |  |
| RUL-003 | P0 | 1 | Every rule carries an owner, a reason, a scope and an optional expiry | A rule without a reason is rejected | Rules | Not started |  |
| RUL-004 | P0 | 1 | Expected-change rules for intended differences, linked to a change ticket | An accepted difference appears in reports as accepted, with its ticket, never as hidden | Rules | Not started |  |
| RUL-005 | P0 | 1 | Rule impact preview: how many current differences a proposed rule would suppress | Preview runs on stored outputs in under one minute for a 1 million record run [T] | Rules | Not started |  |
| RUL-006 | P1 | 2 to 3 | Over-broad rule warnings | A rule that would suppress more than a configurable share of a field's differences requires a second approver | Rules | Not started |  |
| RUL-007 | P1 | 2 to 3 | Rule approval workflow with segregation of duties | The author of a rule cannot be its sole approver | Rules | Not started |  |
| RUL-008 | P0 | 1 | Rule audit history | Every rule version, author, approver and timestamp is retained | Rules | Not started |  |
| RUL-009 | P1 | 2 to 3 | AI-drafted rules presented as suggestions with evidence | No suggested rule takes effect without human approval | Rules | Not started |  |

## TRI: Triage (PRD 9.8)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| TRI-001 | P0 | 1 | Cluster differences by field, difference pattern, transaction type and input features | On the reference corpus with five injected defects, clusters map one to one to defects | `twinrun-triage` | Met at library level | `five_defects_make_five_clusters`: five injected defects map one to one onto five clusters. Transaction type and input features need fixture tags (T-147) |
| TRI-002 | P0 | 1 | Each cluster shows count, first seen, example records, and the input conditions that predict it | A cluster page loads in under two seconds [T] | `twinrun-triage` | Partial | Count, first seen and capped examples per cluster (`clusters_carry_counts_first_sight_and_examples`). Input conditions are T-400; the page-load target needs the web view |
| TRI-003 | P1 | 2 to 3 | Condition mining: find the input predicate that separates differing from matching records | For an injected defect triggered by `state = 'TX' and amount > 10000`, the predicate is recovered | Triage | Not started |  |
| TRI-004 | P0 | 1 | Side-by-side record view with decoded field names, raw bytes on demand, and highlighted differences | A user can see the differing field without reading hexadecimal | Triage | Not started |  |
| TRI-005 | P0 | 1 | Classification of each cluster: defect in target, intended change, environment or data issue, non-determinism, legacy defect preserved or fixed | Every cluster has exactly one status at any time | Triage | Not started |  |
| TRI-006 | P1 | 2 to 3 | Link from a differing field to the legacy code that writes it and the target code that writes it, when source maps are provided | For supported languages, the link opens the correct paragraph and method | Triage | Not started |  |
| TRI-007 | P1 | 2 to 3 | AI explanation of a cluster, grounded in the examples and code links, with citations to the records used | Each explanation lists the record identifiers it relied on. It is marked as generated | Triage | Not started |  |
| TRI-008 | P1 | 2 to 3 | Assign clusters to owners and sync with Jira, Azure DevOps and ServiceNow | A cluster creates one ticket, and status syncs both ways | Triage | Not started |  |
| TRI-009 | P0 | 1 | Regression tracking: a resolved cluster that reappears is flagged as a regression | Reappearance reopens the original cluster instead of creating a new one | Triage | Not started |  |
| TRI-010 | P1 | 2 to 3 | Legacy-defect register: differences where the target is correct and the legacy system was wrong | These are listed separately for business sign-off, since fixing a bug is still a behavior change | Triage | Not started |  |
| TRI-011 | P0 | 1 | Bulk actions with full audit | A bulk classification records each affected cluster | Triage | Not started |  |

## COV: Coverage (PRD 9.9)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| COV-001 | P0 | 1 | Inventory of in-scope transaction types, batch jobs, interfaces and files, imported or discovered | The inventory can be loaded from CSV and edited | Coverage | Not started |  |
| COV-002 | P0 | 1 | Coverage by inventory item: verified, failing, not exercised | Each item shows last run, result and fixture count | Coverage | Not started |  |
| COV-003 | P0 | 1 | Calendar coverage: daily, weekly, month-end, quarter-end, year-end, leap day, daylight-saving transitions | Missing calendar classes are flagged before cutover | Coverage | Not started |  |
| COV-004 | P1 | 2 to 3 | Data-variant coverage: distinct combinations of key categorical inputs seen in fixtures | The view shows which product codes, regions and customer types are covered | Coverage | Not started |  |
| COV-005 | P0 | 1 | Field coverage: share of output fields semantically compared, ignored or unparsed | Ignored and unparsed fields are counted against coverage | Coverage | Not started |  |
| COV-006 | P2 | Later | Legacy code coverage import, where the customer has a coverage tool | Imported coverage is shown beside fixture coverage per program | Coverage | Not started |  |
| COV-007 | P1 | 2 to 3 | Production-frequency weighting: coverage weighted by how often each transaction type occurs | Both weighted and unweighted coverage are shown | Coverage | Not started |  |
| COV-008 | P1 | 2 to 3 | Gap list with recommended action: capture longer, author a synthetic fixture, or accept the risk | Each gap has an owner and a decision | Coverage | Not started |  |
| COV-009 | P1 | 2 to 3 | Error-path coverage: share of known rejection and abend conditions exercised | Error paths are listed as their own inventory class | Coverage | Not started |  |

## EVD: Evidence (PRD 9.10)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| EVD-001 | P0 | 1 | Run record: fixtures and versions, rule-set version, target build identifier, environment, start and end time, operator, result hash | Every run has a complete record with no optional gaps | Evidence | Not started |  |
| EVD-002 | P0 | 1 | Cryptographic signing of run records with a customer-held key | A modified record fails verification | Evidence | Not started |  |
| EVD-003 | P0 | 1 | Append-only audit log of all user and system actions | Log entries are hash-chained. A deleted entry is detectable | Evidence | Not started |  |
| EVD-004 | P0 | 1 | Equivalence report in PDF and machine-readable form: scope, coverage, results, accepted differences, open items, limitations | The report is generated from the run record with no manual editing | Evidence | Not started |  |
| EVD-005 | P0 | 1 | Evidence pack: fixtures or their hashes, rules, outputs, reports and a verifier | An independent party reproduces the result hash offline | Evidence | Not started |  |
| EVD-006 | P1 | 2 to 3 | Open-source offline verifier | The verifier builds from public source and checks a pack without network access | Evidence | Not started |  |
| EVD-007 | P0 | 1 | Approval records: who accepted which difference or gap, when, and under what authority | Approvals appear in the report and the audit log | Evidence | Not started |  |
| EVD-008 | P1 | 2 to 3 | Control mapping templates that relate evidence to the customer's change-management and operational-resilience controls | Templates are editable. Twinrun does not assert legal compliance | Evidence | Not started |  |
| EVD-009 | P0 | 1 | Limitations section generated automatically: unparsed fields, uncontrolled state, missing calendar classes, synthetic fixtures, sampling rate | No report can be produced without it | Evidence | Not started |  |
| EVD-010 | P1 | 2 to 3 | Trend views across runs for programs and waves | Coverage and open clusters are charted over time | Evidence | Not started |  |
| EVD-011 | P1 | 2 to 3 | Tamper-evident export to write-once storage | Packs can be written to object-lock storage | Evidence | Not started |  |

## GAT: Gates (PRD 9.11)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| GAT-001 | P1 | 2 to 3 | Policy as code: thresholds on coverage, open clusters, unapproved rules and calendar classes | A policy file evaluates to pass or fail with reasons | Gate | Not started |  |
| GAT-002 | P0 | 1 | CI exit codes and status checks for GitHub, GitLab, Jenkins and Azure DevOps | A failing run blocks a merge when configured | Gate | Not started |  |
| GAT-003 | P1 | 2 to 3 | Cutover readiness view per application and wave | One screen answers: are we ready, and if not, why | Gate | Not started |  |
| GAT-004 | P1 | 2 to 3 | Conditional approval with explicit exclusions | Exclusions are printed on the first page of the report | Gate | Not started |  |
| GAT-005 | P2 | Later | Post-cutover shadow comparison while the legacy system still runs | New clusters after cutover raise an alert within the configured window | Gate | Not started |  |
| GAT-006 | P2 | Later | Rollback signals: configurable conditions that recommend rollback | Twinrun raises the signal. It does not execute rollback | Gate | Not started |  |

## INT: Integrations (PRD 9.12)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| INT-001 | P0 | 1 | Command-line interface for every operation | All Phase 1 journeys can be completed without the web interface | Control plane, CLI and integrations | Not started |  |
| INT-002 | P0 | 1 | REST API with OpenAPI specification | The web interface uses only the public API | Control plane, CLI and integrations | Not started |  |
| INT-003 | P0 | 1 | Single sign-on through SAML and OIDC | Login works with Entra ID, Okta and Ping | Control plane, CLI and integrations | Not started |  |
| INT-004 | P0 | 1 | Git integration for rules, mappings and policies | A pull request on rules shows the impact preview as a comment | Control plane, CLI and integrations | Not started |  |
| INT-005 | P1 | 2 to 3 | Ticketing integrations | See TRI-008 | Control plane, CLI and integrations | Not started |  |
| INT-006 | P1 | 2 to 3 | Event export to SIEM | Audit events are delivered in a standard format | Control plane, CLI and integrations | Not started |  |
| INT-007 | P1 | 2 to 3 | Hooks for AI rewrite pipelines: a machine-readable result that a code-generation agent can consume to repair a module | The result includes cluster, examples, expected values and code links as JSON | Control plane, CLI and integrations | Not started |  |
| INT-008 | P2 | Later | MCP server exposing read-only run results and cluster details to coding agents | An agent can list failing clusters and fetch examples. It cannot change rules or approvals | Control plane, CLI and integrations | Not started |  |
| INT-009 | P2 | Later | Importers for outputs of vendor tools where formats are published | Results from a supported vendor harness can be loaded as a run for independent evidence | Control plane, CLI and integrations | Not started |  |
| INT-010 | P1 | 2 to 3 | Scheduler integration for batch triggers (Control-M, Autosys, cron, Airflow) | A replay can be started from the customer's scheduler | Control plane, CLI and integrations | Not started |  |

## ADM: Administration and access (PRD 9.13)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ADM-001 | P0 | 1 | Role-based access: administrator, engineer, test lead, approver, auditor (read-only) | An auditor cannot change any state | Control plane | Not started |  |
| ADM-002 | P0 | 1 | Project isolation: data, keys and users separated per project | A user in one project cannot list another project's fixtures | Control plane | Not started |  |
| ADM-003 | P1 | 2 to 3 | Field-level access: unmasked views require a specific permission and are logged | Every unmasked view produces an audit entry | Control plane | Not started |  |
| ADM-004 | P1 | 2 to 3 | Break-glass access with time limit and mandatory reason | Access expires automatically | Control plane | Not started |  |
| ADM-005 | P1 | 2 to 3 | License and usage reporting | Usage matches the pricing metric in section 16 | Control plane | Not started |  |
| ADM-006 | P0 | 1 | Backup and restore of metadata | A restored instance verifies all existing signatures | Control plane | Not started |  |

## UXI: User interface (PRD 9.14)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| UXI-001 | P0 | 1 | Project home: coverage, open clusters, last runs, readiness | Key numbers visible without scrolling on a 1440 px display | Web interface | Not started |  |
| UXI-002 | P0 | 1 | Run view: summary, clusters, records, rules applied, limitations | From summary to a single differing field in three clicks or fewer | Web interface | Not started |  |
| UXI-003 | P0 | 1 | Record diff view: decoded, raw and mapped views | Keyboard navigation between differences | Web interface | Not started |  |
| UXI-004 | P0 | 1 | Rule editor with preview and approval | Preview updates within the target in RUL-005 | Web interface | Not started |  |
| UXI-005 | P0 | 1 | Copybook and mapping workbench: upload, validate, sample-decode | A user sees decoded sample records within one minute of upload | Web interface | Not started |  |
| UXI-006 | P1 | 2 to 3 | Accessibility to WCAG 2.2 AA | Passes automated checks and a manual audit | Web interface | Not started |  |
| UXI-007 | P0 | 1 | All tables exportable to CSV | Exports respect masking and permissions | Web interface | Not started |  |
| UXI-008 | P0 | 1 | No dark patterns in status: a run with limitations never shows an unqualified green state | Status wording is "passed with limitations" when EVD-009 lists any | Web interface | Not started |  |

## SEC: Security (PRD 10.1)

| ID | Priority | Phase | Requirement | Acceptance criterion | Component | Status | Evidence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SEC-001 | P0 | 1 | All data encrypted in transit (TLS 1.3 where supported) and at rest | Stated by the requirement | Cross-cutting | Not started |  |
| SEC-002 | P0 | 1 | Customer-managed keys. Twinrun staff have no standing access to customer data | Stated by the requirement | Cross-cutting | Not started |  |
| SEC-003 | P0 | 1 | Default deployment is fully inside the customer's network, with no outbound connections | Stated by the requirement | Cross-cutting | Not started |  |
| SEC-004 | P0 | 1 | Signed releases, software bill of materials and reproducible builds | Stated by the requirement | Cross-cutting | Started | Pinned toolchain, committed `Cargo.lock`, pinned CI actions. Open: signed releases, SBOM, reproducible-build check |
| SEC-005 | P0 | 1 | Least-privilege service accounts for each connector, documented per connector | Stated by the requirement | Cross-cutting | Not started |  |
| SEC-006 | P0 | 1 | Secrets held only in the customer's vault | Stated by the requirement | Cross-cutting | Not started |  |
| SEC-007 | P1 | 2 to 3 | Independent penetration test before general availability and yearly after | Stated by the requirement | Cross-cutting | Not started |  |
| SEC-008 | P0 | 1 | Secure development lifecycle with dependency scanning and code review on every change | Stated by the requirement | Cross-cutting | Partial | `tools/verify.py` gate, `deny.toml`, review checklist. Open: branch protection, secret scanning, fuzzing |
| SEC-009 | P1 | 2 to 3 | Mainframe-side components ship with source available for customer review | Stated by the requirement | Cross-cutting | Not started |  |
