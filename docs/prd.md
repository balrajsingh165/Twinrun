# Twinrun: Product Requirements Document

Independent behavioral-equivalence verification for legacy system migrations.

| Field | Value |
| --- | --- |
| Document status | Draft v0.1 for founder review |
| Date | 13 December 2026 |
| Product stage | Pre-build. No code, customers or design partners yet |
| Author | Drafted with Claude from a one-line product concept |
| Decision needed | Whether to run the 30-day validation in section 20 |

## How to read this document

Three labels separate what is known from what is proposed.

- **[E] Evidence.** A claim backed by a linked source in section 23.
- **[A] Assumption.** A belief that has not been validated. Each one is a risk until a customer or an expert confirms it.
- **[T] Target.** A number proposed as a design goal. It is not a measurement.

Mainframe internals in this document (exits, log formats, subsystem behavior) come from general knowledge. A z/OS specialist must review sections 9, 10 and 12 before engineering starts.

---

## 1. Summary

Banks, telecom operators and government agencies are using AI to rewrite decades-old COBOL, PL/I and legacy Java systems. Code generation has become fast. Proving that the new system behaves like the old one has not.

Twinrun records real production transactions on the legacy system, replays them against the migrated system, and reports every difference in outputs, data changes and emitted messages. It then turns the results into signed evidence that a risk committee, an auditor or a regulator can accept.

**Positioning.** Twinrun is an independent verification layer. It does not rewrite code, and it does not care which vendor or cloud does. The party that generated the code should not be the only party certifying it.

**The hard truth about this market.** Capture-and-compare for mainframe migration already exists. Google Cloud Dual Run, Mechanical Orchard's Imogen, AWS Transform and IBM's testing tools all address it [E]. Each is tied to its owner's cloud, platform or rewrite service. Twinrun's only defensible opening is neutrality, auditor-grade evidence, and coverage of migrations those vendors do not serve. If design partners do not value independence, this product should not be built.

**Smallest useful version.** A copybook-aware comparison engine that customers feed with files and message logs they already extract. It needs no agent on the mainframe and is feasible in about six weeks [A]. Capture and replay follow in later phases.

---

## 2. Problem

### 2.1 What is happening

- Mainframe modernization has moved from manual rewrites to AI-driven translation and "reimagining". Hyperscalers and IBM all ship generative tooling for it [E: AWS Transform, Google Mainframe Code Rewrite, IBM watsonx Code Assistant for Z].
- Translation is the easy part. IBM argues that language conversion captures little of the real difficulty, which sits in data architecture, runtime replacement, transaction integrity and non-functional behavior [E: IBM newsroom].
- Status reports mislead leadership. A passing unit-test suite is described as one of the most dangerous signals, because it sounds like validation without covering jobs, schedules and interfaces [E: SD Times].
- Functional-equivalence projects need output comparison down to the bit [E: AWS migration blog].
- Regulated organizations feel they can never be fully sure every case was tested, and manual testing is what makes migrations slow and expensive [E: Google Dual Run white paper].
- Test generation from code alone cannot guarantee equivalence, because it explores only part of the path and data space [E: arXiv 2504.10548].

### 2.2 Who feels it

| Role | Pain |
| --- | --- |
| Head of modernization | Owns a multi-year program whose largest risk is a silent behavioral difference found after cutover |
| Chief risk officer and operational-risk team | Must sign off on a change to a system of record without independent evidence |
| QA and test lead | Cannot build enough test cases by hand. Subject-matter experts who know the old system are retiring |
| Migration engineers and system integrators | Spend most of the project reconciling outputs, not writing code |
| Internal audit and regulators | Receive test summaries written by the same vendor that did the migration |

### 2.3 When and how often

- At every migration wave. Large estates are migrated application by application over years [A].
- At every regeneration. AI rewrites are iterative, so the same module may be regenerated dozens of times, and each version needs re-verification [A].
- At cutover, and for weeks after, while the legacy system still runs as a fallback [A].

### 2.4 Cost of the problem

- Testing has historically consumed a large share of modernization budgets. One practitioner account puts it at up to half [E: weak source, CM-Alliance blog. Treat as anecdote].
- Vendors report large testing-time reductions from automation, for example a 75% cut at BMW Group and more than 90% at Itau [E: AWS, vendor-reported].
- A single undetected rounding or date-handling difference in a ledger, billing or benefits system creates customer harm, restatement work and regulatory exposure. No public figure was found that quantifies this, so the business case needs customer-supplied numbers [A].

### 2.5 Why existing approaches fall short

| Approach | Limit |
| --- | --- |
| Hand-written test cases | Encode what testers remember, not what production does. Miss rare paths such as month-end and leap-year logic |
| AI-generated unit tests | Verify functions in isolation. Do not cover data, schedules, interfaces or sequencing |
| Vendor-bundled verification | Works for that vendor's target platform. Evidence is produced by the party being evaluated |
| Parallel run in production | Strongest evidence, but late, expensive, and hard to stage for dozens of regenerations |
| Formal verification | Proves equivalence for the logic it can model. Does not cover data, middleware and platform behavior [A] |

### 2.6 Why now

1. AI collapsed the cost of producing candidate code, so verification is the new bottleneck.
2. Regenerating code many times makes one-off manual testing uneconomic.
3. Boards and regulators are asking how AI-generated changes to critical systems are validated [A].
4. Verification vendors are bundling with specific clouds, which leaves multi-cloud, on-premises and sovereign migrations without a neutral option [A].

---

## 3. Market and competition

### 3.1 Existing solutions

| Product | What it does | Tie-in | Source |
| --- | --- | --- | --- |
| Google Cloud Dual Run | Runs mainframe and modernized workloads in parallel, replays live mainframe events, compares online transactions and batch outputs with field-level comparison files. Uses interceptors for network traffic and a session handler for TN3270 | Modernized side runs on Google Cloud | [E] |
| Mechanical Orchard Imogen | Captures real production data flows across component interfaces and uses them to guide and validate AI code generation. Summer 2026 release integrates with AWS Transform | Part of Mechanical Orchard's own rewrite platform and services | [E] |
| AWS Transform for mainframe | Generates test plans, JCL scripts to collect test data, and automation scripts for equivalence testing | Target is AWS | [E] |
| IBM watsonx Code Assistant for Z with Test Accelerator for Z | Validates COBOL-to-Java transformation with automated tests and side-by-side outcome comparison | Stays on IBM Z | [E] |
| Formal and differential verifiers | Use solvers to prove equivalence between legacy and migrated logic | Early-stage, logic-level only | [E: single vendor post] |
| General traffic-replay tools | Replay HTTP traffic and diff responses | Not aware of copybooks, EBCDIC, packed decimals or batch | [A] |
| System-integrator harnesses | Bespoke scripts built per project | Not a product. Rebuilt every engagement | [A] |

### 3.2 Where the gap is

The capability is not new. The gaps are in who can use it and who can trust it.

1. **Neutral target.** Migrations to Azure, Oracle Cloud, private cloud, sovereign cloud or a Linux-on-Z target have no first-party equivalent [A].
2. **Neutral source of code.** Teams using general coding agents or in-house pipelines get no bundled verifier.
3. **Independent evidence.** Segregation of duties favors a verifier that does not profit from declaring the migration done [A].
4. **Non-mainframe legacy.** Old Java EE, Oracle Forms, AS/400 RPG and stored-procedure estates face the same proof problem with less tooling [A].
5. **Regeneration loops.** A verifier callable from CI on every regenerated module, with stable fixtures, is not the focus of parallel-run products [A].

### 3.3 Competitive risks

- A hyperscaler makes its verifier multi-cloud. Low probability, high impact.
- Mechanical Orchard unbundles Imogen's verification. Their AWS Transform integration is a step in that direction [E].
- Large integrators (Accenture, TCS, Infosys, Kyndryl) treat verification as a services line and resist a product that shrinks billable hours [A].

### 3.4 Positioning statement

For modernization leaders in regulated industries who must prove that a rewritten system behaves like the original, Twinrun is an independent equivalence-verification platform that produces signed, replayable evidence from real production behavior. Unlike verification bundled with a cloud or a rewrite vendor, Twinrun works across any source, any target and any code generator.

---

## 4. Goals, non-goals and success metrics

### 4.1 Product goals

| ID | Goal |
| --- | --- |
| G1 | Detect behavioral differences between a legacy system and its replacement using recorded production behavior |
| G2 | Cut the human effort of reconciling outputs by an order of magnitude [T] |
| G3 | Produce evidence that risk, audit and regulatory readers accept without re-running tests themselves |
| G4 | Make verification repeatable on every code regeneration, from CI |
| G5 | Stay neutral across source platforms, target platforms and rewrite tools |

### 4.2 Non-goals

- Translating or generating application code.
- Migrating data. Twinrun compares data states. It does not move them.
- Performance engineering of the target system. Twinrun reports latency differences but does not tune.
- Replacing user-acceptance testing of new features. Twinrun verifies sameness, not desirability.
- Running production traffic routing or cutover switching.

### 4.3 Success metrics

| Metric | Definition | Target |
| --- | --- | --- |
| North star: verified transaction coverage | Share of production transaction types and batch jobs with a passing equivalence run in the last 30 days | 95% before cutover [T] |
| Time to first diff | Hours from install to the first field-level difference report | Under 8 hours for the comparison-only product [T] |
| Triage compression | Raw differing records divided by distinct root-cause clusters | 100 to 1 or better [T] |
| False difference rate | Differences later classified as noise, divided by all reported differences, after rules are tuned | Under 2% [T] |
| Escaped differences | Behavioral defects found after cutover on verified scope | Zero [T] |
| Reconciliation effort | Person-days per migration wave spent on output comparison | 80% lower than customer baseline [T] |
| Evidence acceptance | Share of evidence packs accepted by internal audit without rework | 90% [T] |
| Capture overhead | Added CPU on the legacy system during capture | Under 2% of the captured workload [T, must be validated] |

### 4.4 Business metrics

- Three paid design partners within six months of first build [T].
- One system-integrator partner using Twinrun on a live engagement within nine months [T].
- Annual contract value of $150,000 to $600,000 per program [A].

---

## 5. Users, personas and jobs to be done

### 5.1 Personas

**Maya, head of modernization (economic buyer).** Runs a three-year program with a board-level deadline. Measures progress in applications cut over. Fears a public incident after cutover more than a delay. Needs a number she can defend: what share of real behavior is proven equivalent.

**Raj, migration engineer (daily user).** Regenerates modules with an AI pipeline and needs to know within minutes whether the new version still matches. Lives in a terminal and CI. Hates opaque diffs of raw bytes.

**Ingrid, test lead (daily user and champion).** Owns the equivalence test strategy. Today maintains spreadsheets of expected outputs. Needs coverage views, rule management and a triage queue.

**Tomás, mainframe systems programmer (gatekeeper).** Controls what runs on the mainframe. Will block anything that adds CPU cost, touches production data without masking, or needs authorized code he has not reviewed.

**Elena, operational-risk officer (approver).** Signs the go/no-go memo. Does not read diffs. Needs a clear statement of scope, coverage, open exceptions and who accepted them.

**Daniel, external auditor or regulator examiner (reader).** Needs to reproduce a claim. Wants immutable records, the exact inputs, the rule set applied, and proof nobody edited results.

**Priya, system-integrator delivery lead (channel).** Delivers the migration under a fixed-price contract. Wants to shorten the testing phase and shift acceptance arguments from opinion to evidence.

### 5.2 Buying committee

| Role | Stake | Typical objection |
| --- | --- | --- |
| Head of modernization | Budget owner | "My cloud vendor already gives me this" |
| CIO or CTO office | Sponsor | "Another tool in a program that is already complex" |
| Chief risk officer | Approver | "Who validates the validator?" |
| CISO | Veto | "Production data leaving the mainframe" |
| Mainframe operations | Veto | "CPU overhead and stability" |
| Procurement | Process | "Unknown vendor, no references" |

### 5.3 Jobs to be done

1. When I regenerate a module, tell me within minutes whether its behavior changed, so I can keep iterating.
2. When outputs differ, show me the smallest explanation, so I do not read ten thousand rows.
3. When a difference is intended, let me approve it once with a reason, so it stops appearing.
4. When I ask for cutover approval, give me coverage and exceptions in one page, so the committee can decide.
5. When an auditor asks how we know, let me hand over evidence they can replay, so I do not reconstruct it by hand.
6. When production behaves in a way we never tested, tell me before cutover, so rare paths are not discovered by customers.

---

## 6. Product principles

1. **Evidence over opinion.** Every verdict traces to recorded inputs, recorded outputs and a named rule. No verdict comes from a model's judgment alone.
2. **Deterministic core.** Capture, replay and comparison are deterministic and reproducible. AI assists explanation and rule drafting only.
3. **Independent by design.** No revenue from code generation or cloud consumption. Results are signed and cannot be edited.
4. **Data stays home.** Default deployment keeps all recorded data inside the customer's network. Nothing leaves without explicit configuration.
5. **Mainframe-respectful.** Minimal footprint, measurable overhead, removable in one step, readable by the systems programmer.
6. **Start without capture.** A customer can get value from files they already have before installing anything on the legacy system.
7. **Explain every difference.** A diff a human cannot understand is a defect in Twinrun.

---

## 7. Product overview

### 7.1 Pillars

| Pillar | Purpose |
| --- | --- |
| Capture | Record inputs, outputs, data changes and outbound messages on the legacy system |
| Vault | Store recordings as immutable, masked, versioned fixtures |
| Seed | Put the target system into the data state the legacy system had |
| Replay | Drive recorded inputs into the target system under a controlled clock |
| Compare | Evaluate outputs, data changes and messages field by field under explicit rules |
| Triage | Cluster differences, propose causes, route work, track decisions |
| Coverage | Show which real behavior is verified and which is not |
| Evidence | Produce signed reports and replayable packs for approvers and auditors |
| Gate | Turn policy into a pass or fail signal for CI and cutover |

### 7.2 Editions

| Edition | Contents | Phase |
| --- | --- | --- |
| Twinrun Compare | Compare, Triage, Evidence on customer-supplied files | Phase 1 |
| Twinrun Replay | Adds Vault, Seed, Replay, Coverage for distributed capture points | Phase 2 |
| Twinrun Capture for z/OS | Adds mainframe-side capture | Phase 3 |
| Twinrun Assure | Adds Gate, post-cutover shadow comparison, regulator packs | Phase 4 |

---

## 8. End-to-end user journeys

### 8.1 Journey A: first value with no install on the mainframe

1. Ingrid creates a project and uploads COBOL copybooks for three output files of a nightly billing job.
2. She uploads last night's legacy output files and the same job's output from the migrated system, both run from the same input extract.
3. Twinrun parses both sides with the copybooks, decodes EBCDIC and packed-decimal fields, and aligns records by the declared key.
4. The report shows 1.2 million records compared, 3,400 differing, grouped into four clusters.
5. Cluster one is a rounding difference in a tax field. Cluster two is a timestamp field that should be ignored. Ingrid adds an ignore rule with a reason, and the run is re-evaluated without re-uploading.
6. Raj receives cluster one with the legacy paragraph and the candidate Java method that write the field.
7. After the fix, the re-run shows zero unexplained differences. Ingrid exports a signed report.

### 8.2 Journey B: regeneration loop in CI

1. Raj's pipeline regenerates the claims-adjudication module.
2. CI calls `twinrun verify --suite claims-core --target $BUILD_URL`.
3. Twinrun seeds the target database from the fixture's state snapshot, replays 40,000 recorded transactions against the build, and compares responses, row changes and outbound messages.
4. The gate fails. The pull request shows two new clusters and links to the triage view.
5. Raj fixes and pushes. The gate passes and the evidence record is attached to the build.

### 8.3 Journey C: capture on the legacy system

1. Tomás reviews the capture component's footprint, permissions and uninstall procedure.
2. He enables capture for one CICS region and two MQ queues in a test LPAR, then in production with a sampling rate of 5%.
3. Masking rules tokenize account numbers and names before data leaves the mainframe.
4. The overhead dashboard shows CPU cost against the agreed budget. Capture pauses automatically if the budget is exceeded.
5. Recordings land in the Vault as fixtures tagged by transaction type and business date.

### 8.4 Journey D: cutover decision

1. Maya opens the readiness view: 96% of transaction types and 100% of batch jobs in scope have passing runs in the last 30 days.
2. Eleven accepted differences are listed with owner, reason and approval date.
3. Month-end and quarter-end fixtures are present. Year-end is missing and is flagged.
4. Elena reviews the evidence pack, records a conditional approval that excludes year-end processing, and signs.
5. After cutover, shadow comparison runs for 30 days against the still-running legacy system and alerts on any new cluster.

### 8.5 Journey E: audit

1. Daniel asks how the team knows interest calculations are unchanged.
2. Ingrid exports the evidence pack for the interest-accrual suite.
3. Daniel verifies the signature chain, re-runs the comparison from the fixtures with the open-source verifier, and gets the same result hash.

---

## 9. Functional requirements

Priority key: **P0** is required for Phase 1 (Twinrun Compare). **P1** is required for Phases 2 and 3. **P2** is later.

Every requirement has an acceptance criterion that can be tested without interpretation.

### 9.1 Capture (CAP)

Capture records what the legacy system received, what it returned, what it changed and what it sent onward.

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| CAP-001 | Import customer-supplied batch input and output files (sequential, VSAM unloads, Db2 unloads, CSV, fixed-width) | P0 | A 10 GB fixed-width file with a matching copybook imports without manual conversion |
| CAP-002 | Import customer-supplied message logs (MQ message dumps, HTTP access logs with bodies, Kafka topic exports) | P0 | Request and response pairs are reconstructed by correlation identifier with 100% pairing on a clean log |
| CAP-003 | Capture HTTP, REST and SOAP traffic at a proxy or sidecar in front of legacy services | P1 | Requests and responses are recorded with headers, body, timing and a stable transaction identifier |
| CAP-004 | Capture IBM MQ request and reply traffic without changing applications | P1 | Messages on configured queues are recorded with message descriptor fields and payload, in put order |
| CAP-005 | Capture CICS transaction inputs and outputs (COMMAREA, channels and containers) | P1 | For a configured transaction, each execution yields one recorded input and output pair with task identifiers |
| CAP-006 | Capture IMS transaction messages | P2 | Input and output message segments are recorded per transaction code |
| CAP-007 | Capture 3270 screen sessions as field-level interactions | P2 | A scripted user session is recorded as ordered screens with named fields, not as raw data streams only |
| CAP-008 | Capture database changes as before and after images through change data capture or log reading | P1 | Every insert, update and delete in configured tables during the window is recorded with commit order |
| CAP-009 | Capture read sets: the rows a transaction read, where the platform allows | P2 | For supported subsystems, replay can supply exactly the rows the legacy transaction read |
| CAP-010 | Capture sources of non-determinism: system date and time, sequence and identity values, random values, and responses from external systems | P1 | A replay with captured values produces byte-identical output on the legacy system itself |
| CAP-011 | Capture batch job context: job name, step, parameters, input dataset versions, return codes, start and end times | P1 | A job run can be listed with all datasets it read and wrote |
| CAP-012 | Sampling controls by transaction type, time window, percentage and business key | P1 | Setting 5% sampling yields between 4.5% and 5.5% of executions over one hour of steady traffic |
| CAP-013 | Overhead budget with automatic pause | P1 | Capture suspends within 60 seconds when measured overhead exceeds the configured limit, and logs the event |
| CAP-014 | One-step enable, disable and removal of every capture component | P1 | A systems programmer removes all components with a single documented procedure and no residual resources |
| CAP-015 | Capture-health view showing volume, lag, drops and overhead | P1 | Dropped records are counted and never silently ignored |
| CAP-016 | Tag recordings by business date, calendar event (month-end, quarter-end, year-end) and transaction type | P0 | Fixtures can be filtered by any tag |
| CAP-017 | Capture from non-mainframe legacy systems (Java EE, AS/400, Oracle) through the same proxy and database-change paths | P2 | A Java EE application behind the proxy is captured with no code change |

### 9.2 Masking and privacy (MSK)

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| MSK-001 | Field-level masking rules defined against copybook or schema field names | P0 | A rule on a named field applies to every record layout that includes it |
| MSK-002 | Deterministic tokenization so the same input value always maps to the same token within a project | P0 | Joins and key matching still work after masking |
| MSK-003 | Format-preserving masking for numeric identifiers, dates and check-digit fields | P1 | Masked account numbers pass the target system's format validation |
| MSK-004 | Masking executes before data leaves the system of origin when capture components are installed | P1 | Network inspection shows no clear-text values of masked fields leaving the source |
| MSK-005 | Both sides are masked with the same keys so comparison remains valid | P0 | A field that is equal before masking is equal after masking |
| MSK-006 | Discovery scan that proposes fields likely to hold personal or payment data | P1 | On a labelled sample, the scan finds at least 95% of labelled sensitive fields [T] |
| MSK-007 | Masking keys held in the customer's key-management system | P1 | Twinrun cannot unmask data without a call to the customer's key service |
| MSK-008 | Masking policy report listing every field, its rule and its approver | P0 | The report exports as part of the evidence pack |

### 9.3 Vault and fixtures (VLT)

A fixture is an immutable, self-describing recording: inputs, expected outputs, expected data changes, expected outbound messages, non-determinism values and the starting data state or a pointer to it.

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| VLT-001 | Store fixtures in an open, documented format | P0 | A third party can read a fixture using only the published specification |
| VLT-002 | Content-addressed storage with a hash per fixture and per suite | P0 | Changing one byte changes the hash and is detected on read |
| VLT-003 | Fixtures are write-once. Corrections create a new version with lineage | P0 | No API or interface path can modify a stored fixture |
| VLT-004 | Suites group fixtures and are versioned | P0 | A verification run records the exact suite version it used |
| VLT-005 | Storage on customer-controlled object storage or file systems | P0 | Deployment succeeds with S3-compatible storage and with a mounted file system |
| VLT-006 | Encryption at rest with customer-managed keys | P0 | Data is unreadable when the key is revoked |
| VLT-007 | Retention policies per project with legal-hold override | P1 | Expired fixtures are deleted and the deletion is logged. Held fixtures are not deleted |
| VLT-008 | De-duplication of equivalent recordings | P1 | A suite can be reduced to one representative per behavior class while preserving coverage metrics |
| VLT-009 | Suite minimization that keeps the smallest set covering all observed behavior classes | P2 | Minimized suite run time is reported next to coverage retained |
| VLT-010 | Synthetic fixtures authored by users for behavior not yet seen in production | P1 | A synthetic fixture is clearly labelled and reported separately from recorded ones |

### 9.4 State seeding (SED)

Outputs depend on data. Replay is meaningful only if the target starts from the state the legacy system had. This is the hardest part of the product.

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| SED-001 | Snapshot mode: load a point-in-time copy of legacy data into the target before replay, using the customer's own data-migration mapping | P1 | Target row counts and checksums match the mapped snapshot before replay starts |
| SED-002 | Read-set mode: for each transaction, load only the rows it read on the legacy system | P2 | A transaction replays correctly against an otherwise empty database |
| SED-003 | Schema mapping between legacy record layouts and target tables, declared once and reused by seeding and comparison | P1 | The same mapping file drives both seed and data-change comparison |
| SED-004 | State reset between runs | P1 | Two consecutive runs of the same suite produce identical results |
| SED-005 | Ordered replay with cumulative state for sequences where each transaction depends on the previous one | P1 | A day of transactions replayed in commit order ends with matching end-of-day state |
| SED-006 | State-drift detection during long replays | P1 | The first transaction after which target state diverges from legacy state is identified |
| SED-007 | Compare-only fallback when seeding is impossible, with the limitation stated in the report | P0 | Reports generated without controlled state carry a visible warning |

### 9.5 Replay (RPL)

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| RPL-001 | Drivers for HTTP, REST, SOAP, gRPC, MQ, Kafka and JDBC-invoked procedures | P1 | Each driver passes its conformance suite |
| RPL-002 | Batch driver that stages input files, triggers the target job and collects outputs | P1 | A nightly job is replayed end to end from one command |
| RPL-003 | Virtual clock: the target sees the business date and time of the recording | P1 | Date-dependent logic produces the legacy result. Supported injection methods are documented per runtime |
| RPL-004 | Injection of recorded sequence, identity and random values where the target exposes a hook | P1 | Generated identifiers match, or are mapped and excluded by rule with a stated reason |
| RPL-005 | Service virtualization: recorded responses from external systems are served to the target | P1 | The target makes no real outbound call during replay unless allowed |
| RPL-006 | Capture of the target's outbound calls for comparison with the legacy system's outbound calls | P1 | A missing, extra or changed outbound message is reported as a difference |
| RPL-007 | Ordering modes: strict serial, per-key serial, and concurrent | P1 | Per-key mode preserves order for the same account while parallelizing across accounts |
| RPL-008 | Rate control, including faster-than-real-time replay | P1 | 1 million simple transactions replay in under one hour on the reference environment [T] |
| RPL-009 | Resume after interruption without re-running completed transactions | P1 | A killed run resumes and yields the same result hash as an uninterrupted run |
| RPL-010 | Target adapters as plug-ins with a published interface | P2 | A partner builds an adapter without changes to core |
| RPL-011 | Dry-run that validates connectivity, schema mapping and clock injection before a full replay | P1 | Misconfiguration is reported in under five minutes |
| RPL-012 | Never replay into a production target | P1 | Replay refuses to start unless the environment is registered as non-production, with an explicit override that is logged |

### 9.6 Comparison (CMP)

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| CMP-001 | Parse COBOL copybooks, including REDEFINES, OCCURS, OCCURS DEPENDING ON, and nested groups | P0 | The parser passes a public copybook test corpus and the customer's own copybooks |
| CMP-002 | Decode EBCDIC code pages, including at least CP037, CP1047, CP500 and CP1140 | P0 | Round-trip of all code points in each supported page |
| CMP-003 | Decode numeric storage formats: zoned decimal, packed decimal (COMP-3), binary (COMP, COMP-4, COMP-5), and floating point (COMP-1, COMP-2) | P0 | Decoded values match a reference implementation on a generated corpus |
| CMP-004 | Typed comparison: values are compared as numbers, dates, strings or bytes according to their declared type | P0 | `00012.50` in a legacy file equals `12.5` in a JSON response when both map to the same decimal field |
| CMP-005 | Record alignment by declared business key, with detection of missing, extra and duplicate records | P0 | A run reports counts of matched, missing, extra and duplicate records |
| CMP-006 | Order-insensitive comparison where order is not part of the contract | P0 | Two files with the same records in different order compare as equal when the rule is set |
| CMP-007 | Multi-record-type files, with layout chosen by a discriminator field | P0 | Header, detail and trailer records are each parsed with the correct layout |
| CMP-008 | Numeric tolerance rules, absolute and relative, per field | P0 | A tolerance of 0.01 passes a difference of 0.005 and fails 0.02 |
| CMP-009 | Rounding-mode analysis: when values differ within one unit of last place, report the likely rounding mode on each side | P1 | Half-up versus half-even differences are labelled as such |
| CMP-010 | Date and time normalization across formats and time zones | P0 | `2026-12-13`, `20261213` and Julian `2026347` compare as equal for a date field |
| CMP-011 | String normalization options: trailing spaces, padding, case, null versus spaces versus low-values | P0 | Each option can be enabled per field and is recorded in the result |
| CMP-012 | Structured-format comparison for JSON, XML, CSV and fixed-width, including cross-format comparison | P0 | A fixed-width legacy response is compared with a JSON target response through a mapping |
| CMP-013 | Database-change comparison: the set of inserts, updates and deletes on the target equals the mapped set on the legacy system | P1 | An update to an unexpected column is reported |
| CMP-014 | End-state comparison for batch: full table or file comparison after the job | P0 | Row-level differences are reported with keys |
| CMP-015 | Outbound-message comparison, including count, order where relevant, destination and payload | P1 | A missing downstream notification is reported |
| CMP-016 | Return codes, abends, error messages and exception paths are compared, not only successful outputs | P0 | A legacy rejection that the target accepts is reported as a difference |
| CMP-017 | Report and print-file comparison with layout awareness (page headers, carriage control, totals) | P1 | A report differing only in page-break position is classed separately from one differing in totals |
| CMP-018 | Aggregate and control-total comparison (counts, sums, hash totals) as a fast first pass | P0 | Control totals are produced in under one minute per GB on the reference machine [T] |
| CMP-019 | Latency comparison per transaction type, reported as distributions | P1 | The report shows median and 99th-percentile response time for both sides |
| CMP-020 | Scale: compare 1 billion records in a single run using horizontal workers | P1 | Linear scaling to at least 32 workers on the reference corpus [T] |
| CMP-021 | Deterministic results: the same fixtures, rules and target outputs always yield the same result hash | P0 | Re-evaluation produces an identical hash |
| CMP-022 | Re-evaluation without re-run: new rules can be applied to stored outputs | P0 | A rule change re-scores a completed run without contacting the target |
| CMP-023 | Binary and opaque fields are compared byte-wise and flagged as unparsed | P0 | Unparsed bytes are counted in coverage as not semantically verified |

### 9.7 Rules (RUL)

Rules state what "equivalent" means for this project. They are data, version-controlled and reviewable.

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| RUL-001 | Declarative rule language in YAML, stored in the customer's Git repository | P0 | A rule file validates against a published schema |
| RUL-002 | Rule types: ignore field, tolerance, normalization, value mapping, key mapping, expected change | P0 | Each type has documented semantics and tests |
| RUL-003 | Every rule carries an owner, a reason, a scope and an optional expiry | P0 | A rule without a reason is rejected |
| RUL-004 | Expected-change rules for intended differences, linked to a change ticket | P0 | An accepted difference appears in reports as accepted, with its ticket, never as hidden |
| RUL-005 | Rule impact preview: how many current differences a proposed rule would suppress | P0 | Preview runs on stored outputs in under one minute for a 1 million record run [T] |
| RUL-006 | Over-broad rule warnings | P1 | A rule that would suppress more than a configurable share of a field's differences requires a second approver |
| RUL-007 | Rule approval workflow with segregation of duties | P1 | The author of a rule cannot be its sole approver |
| RUL-008 | Rule audit history | P0 | Every rule version, author, approver and timestamp is retained |
| RUL-009 | AI-drafted rules presented as suggestions with evidence | P1 | No suggested rule takes effect without human approval |

### 9.8 Triage (TRI)

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| TRI-001 | Cluster differences by field, difference pattern, transaction type and input features | P0 | On the reference corpus with five injected defects, clusters map one to one to defects |
| TRI-002 | Each cluster shows count, first seen, example records, and the input conditions that predict it | P0 | A cluster page loads in under two seconds [T] |
| TRI-003 | Condition mining: find the input predicate that separates differing from matching records | P1 | For an injected defect triggered by `state = 'TX' and amount > 10000`, the predicate is recovered |
| TRI-004 | Side-by-side record view with decoded field names, raw bytes on demand, and highlighted differences | P0 | A user can see the differing field without reading hexadecimal |
| TRI-005 | Classification of each cluster: defect in target, intended change, environment or data issue, non-determinism, legacy defect preserved or fixed | P0 | Every cluster has exactly one status at any time |
| TRI-006 | Link from a differing field to the legacy code that writes it and the target code that writes it, when source maps are provided | P1 | For supported languages, the link opens the correct paragraph and method |
| TRI-007 | AI explanation of a cluster, grounded in the examples and code links, with citations to the records used | P1 | Each explanation lists the record identifiers it relied on. It is marked as generated |
| TRI-008 | Assign clusters to owners and sync with Jira, Azure DevOps and ServiceNow | P1 | A cluster creates one ticket, and status syncs both ways |
| TRI-009 | Regression tracking: a resolved cluster that reappears is flagged as a regression | P0 | Reappearance reopens the original cluster instead of creating a new one |
| TRI-010 | Legacy-defect register: differences where the target is correct and the legacy system was wrong | P1 | These are listed separately for business sign-off, since fixing a bug is still a behavior change |
| TRI-011 | Bulk actions with full audit | P0 | A bulk classification records each affected cluster |

### 9.9 Coverage (COV)

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| COV-001 | Inventory of in-scope transaction types, batch jobs, interfaces and files, imported or discovered | P0 | The inventory can be loaded from CSV and edited |
| COV-002 | Coverage by inventory item: verified, failing, not exercised | P0 | Each item shows last run, result and fixture count |
| COV-003 | Calendar coverage: daily, weekly, month-end, quarter-end, year-end, leap day, daylight-saving transitions | P0 | Missing calendar classes are flagged before cutover |
| COV-004 | Data-variant coverage: distinct combinations of key categorical inputs seen in fixtures | P1 | The view shows which product codes, regions and customer types are covered |
| COV-005 | Field coverage: share of output fields semantically compared, ignored or unparsed | P0 | Ignored and unparsed fields are counted against coverage |
| COV-006 | Legacy code coverage import, where the customer has a coverage tool | P2 | Imported coverage is shown beside fixture coverage per program |
| COV-007 | Production-frequency weighting: coverage weighted by how often each transaction type occurs | P1 | Both weighted and unweighted coverage are shown |
| COV-008 | Gap list with recommended action: capture longer, author a synthetic fixture, or accept the risk | P1 | Each gap has an owner and a decision |
| COV-009 | Error-path coverage: share of known rejection and abend conditions exercised | P1 | Error paths are listed as their own inventory class |

### 9.10 Evidence (EVD)

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| EVD-001 | Run record: fixtures and versions, rule-set version, target build identifier, environment, start and end time, operator, result hash | P0 | Every run has a complete record with no optional gaps |
| EVD-002 | Cryptographic signing of run records with a customer-held key | P0 | A modified record fails verification |
| EVD-003 | Append-only audit log of all user and system actions | P0 | Log entries are hash-chained. A deleted entry is detectable |
| EVD-004 | Equivalence report in PDF and machine-readable form: scope, coverage, results, accepted differences, open items, limitations | P0 | The report is generated from the run record with no manual editing |
| EVD-005 | Evidence pack: fixtures or their hashes, rules, outputs, reports and a verifier | P0 | An independent party reproduces the result hash offline |
| EVD-006 | Open-source offline verifier | P1 | The verifier builds from public source and checks a pack without network access |
| EVD-007 | Approval records: who accepted which difference or gap, when, and under what authority | P0 | Approvals appear in the report and the audit log |
| EVD-008 | Control mapping templates that relate evidence to the customer's change-management and operational-resilience controls | P1 | Templates are editable. Twinrun does not assert legal compliance |
| EVD-009 | Limitations section generated automatically: unparsed fields, uncontrolled state, missing calendar classes, synthetic fixtures, sampling rate | P0 | No report can be produced without it |
| EVD-010 | Trend views across runs for programs and waves | P1 | Coverage and open clusters are charted over time |
| EVD-011 | Tamper-evident export to write-once storage | P1 | Packs can be written to object-lock storage |

### 9.11 Gates (GAT)

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| GAT-001 | Policy as code: thresholds on coverage, open clusters, unapproved rules and calendar classes | P1 | A policy file evaluates to pass or fail with reasons |
| GAT-002 | CI exit codes and status checks for GitHub, GitLab, Jenkins and Azure DevOps | P0 | A failing run blocks a merge when configured |
| GAT-003 | Cutover readiness view per application and wave | P1 | One screen answers: are we ready, and if not, why |
| GAT-004 | Conditional approval with explicit exclusions | P1 | Exclusions are printed on the first page of the report |
| GAT-005 | Post-cutover shadow comparison while the legacy system still runs | P2 | New clusters after cutover raise an alert within the configured window |
| GAT-006 | Rollback signals: configurable conditions that recommend rollback | P2 | Twinrun raises the signal. It does not execute rollback |

### 9.12 Integrations (INT)

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| INT-001 | Command-line interface for every operation | P0 | All Phase 1 journeys can be completed without the web interface |
| INT-002 | REST API with OpenAPI specification | P0 | The web interface uses only the public API |
| INT-003 | Single sign-on through SAML and OIDC | P0 | Login works with Entra ID, Okta and Ping |
| INT-004 | Git integration for rules, mappings and policies | P0 | A pull request on rules shows the impact preview as a comment |
| INT-005 | Ticketing integrations | P1 | See TRI-008 |
| INT-006 | Event export to SIEM | P1 | Audit events are delivered in a standard format |
| INT-007 | Hooks for AI rewrite pipelines: a machine-readable result that a code-generation agent can consume to repair a module | P1 | The result includes cluster, examples, expected values and code links as JSON |
| INT-008 | MCP server exposing read-only run results and cluster details to coding agents | P2 | An agent can list failing clusters and fetch examples. It cannot change rules or approvals |
| INT-009 | Importers for outputs of vendor tools where formats are published | P2 | Results from a supported vendor harness can be loaded as a run for independent evidence |
| INT-010 | Scheduler integration for batch triggers (Control-M, Autosys, cron, Airflow) | P1 | A replay can be started from the customer's scheduler |

### 9.13 Administration and access (ADM)

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| ADM-001 | Role-based access: administrator, engineer, test lead, approver, auditor (read-only) | P0 | An auditor cannot change any state |
| ADM-002 | Project isolation: data, keys and users separated per project | P0 | A user in one project cannot list another project's fixtures |
| ADM-003 | Field-level access: unmasked views require a specific permission and are logged | P1 | Every unmasked view produces an audit entry |
| ADM-004 | Break-glass access with time limit and mandatory reason | P1 | Access expires automatically |
| ADM-005 | License and usage reporting | P1 | Usage matches the pricing metric in section 16 |
| ADM-006 | Backup and restore of metadata | P0 | A restored instance verifies all existing signatures |

### 9.14 User interface (UXI)

| ID | Requirement | Priority | Acceptance criterion |
| --- | --- | --- | --- |
| UXI-001 | Project home: coverage, open clusters, last runs, readiness | P0 | Key numbers visible without scrolling on a 1440 px display |
| UXI-002 | Run view: summary, clusters, records, rules applied, limitations | P0 | From summary to a single differing field in three clicks or fewer |
| UXI-003 | Record diff view: decoded, raw and mapped views | P0 | Keyboard navigation between differences |
| UXI-004 | Rule editor with preview and approval | P0 | Preview updates within the target in RUL-005 |
| UXI-005 | Copybook and mapping workbench: upload, validate, sample-decode | P0 | A user sees decoded sample records within one minute of upload |
| UXI-006 | Accessibility to WCAG 2.2 AA | P1 | Passes automated checks and a manual audit |
| UXI-007 | All tables exportable to CSV | P0 | Exports respect masking and permissions |
| UXI-008 | No dark patterns in status: a run with limitations never shows an unqualified green state | P0 | Status wording is "passed with limitations" when EVD-009 lists any |

---

## 10. Non-functional requirements

### 10.1 Security

| ID | Requirement | Priority |
| --- | --- | --- |
| SEC-001 | All data encrypted in transit (TLS 1.3 where supported) and at rest | P0 |
| SEC-002 | Customer-managed keys. Twinrun staff have no standing access to customer data | P0 |
| SEC-003 | Default deployment is fully inside the customer's network, with no outbound connections | P0 |
| SEC-004 | Signed releases, software bill of materials and reproducible builds | P0 |
| SEC-005 | Least-privilege service accounts for each connector, documented per connector | P0 |
| SEC-006 | Secrets held only in the customer's vault | P0 |
| SEC-007 | Independent penetration test before general availability and yearly after | P1 |
| SEC-008 | Secure development lifecycle with dependency scanning and code review on every change | P0 |
| SEC-009 | Mainframe-side components ship with source available for customer review | P1 |

### 10.2 Privacy and data handling

- Production data is the raw material, so privacy is a product feature and a sales gate.
- Masking before egress (MSK-004) is mandatory for any installed capture.
- Data residency is satisfied by self-hosting. No recorded data is sent to Twinrun-operated services.
- AI features must be able to run against a model hosted inside the customer's boundary. If none is configured, AI features are off and the product remains fully usable.
- Records sent to a model are masked first. Prompts and responses are logged.

### 10.3 Compliance posture

Twinrun supplies evidence. It does not certify legal compliance. Mapping to specific regulations needs legal review per customer and jurisdiction [A].

| Area | What buyers are likely to ask for [A] |
| --- | --- |
| Vendor assurance | SOC 2 Type II and ISO 27001 for the vendor, even with self-hosting |
| Banking operational resilience | Evidence for change and testing controls under frameworks such as DORA in the EU and supervisory guidance elsewhere |
| Payments | PCI DSS scope analysis when card data appears in recordings |
| Public sector | FedRAMP or national equivalents for any hosted component. Air-gapped install for the rest |
| Privacy | GDPR and similar laws: purpose limitation, minimization, retention and deletion for recorded personal data |
| Financial reporting | Change-management evidence for systems in scope of financial-reporting controls |

### 10.4 Performance targets [T]

| Dimension | Target |
| --- | --- |
| Comparison throughput | 50,000 records per second per worker for 500-byte records with 40 fields |
| Largest single file | 500 GB |
| Largest run | 1 billion records |
| Replay throughput | Limited by the target system. Twinrun overhead under 5 ms per transaction |
| Time to re-score after a rule change | Under 2 minutes per 10 million stored differences |
| Interface responsiveness | 95th percentile under 2 seconds for cluster and record views |
| Capture latency added to a transaction | Under 1 ms at the 99th percentile for proxy capture |
| Capture CPU overhead on legacy system | Under 2% of the captured workload |

### 10.5 Reliability

- Comparison and replay jobs are resumable and idempotent.
- No data loss on single-node failure for metadata. Fixtures rely on the durability of customer storage.
- Capture fails open: if a capture component fails, the legacy transaction continues unaffected.
- Recovery point objective of 15 minutes and recovery time objective of 4 hours for the control plane [T].

### 10.6 Deployability

- Ships as containers with a Helm chart, and as a single-node bundle for evaluation.
- Runs on Kubernetes (any major distribution), OpenShift and plain virtual machines.
- Air-gapped installation with offline license and offline updates.
- No dependency on a specific cloud provider's managed services.
- Upgrade without loss of fixtures, rules or signatures.

### 10.7 Operability

- Health endpoints, structured logs and OpenTelemetry metrics and traces.
- Capacity planning guide with sizing by record volume.
- Runbooks for the ten most likely failures.

### 10.8 Compatibility [A, to be confirmed with design partners]

| Layer | Initial support | Later |
| --- | --- | --- |
| Legacy platforms | z/OS (files and logs first), distributed Java | IBM i, Unisys, HP NonStop |
| Legacy languages for code links | COBOL | PL/I, Natural, RPG, Assembler |
| Legacy data | Sequential files, VSAM unloads, Db2 for z/OS unloads | IMS DB, Adabas, IDMS |
| Targets | Any system reachable through HTTP, messaging, files or JDBC | Platform-specific adapters |
| Target data | PostgreSQL, Oracle, SQL Server, Db2 LUW | Cloud-native databases |

---

## 11. System architecture

### 11.1 Component view

```
            LEGACY SIDE                                  TWINRUN (customer network)                           TARGET SIDE
 ┌───────────────────────────┐        ┌──────────────────────────────────────────────────────┐      ┌─────────────────────────┐
 │ Batch files, unloads       │──────▶│ Ingest gateway  ──▶  Masking  ──▶  Vault (fixtures)   │      │ Migrated services       │
 │ Message logs               │        │                                        │             │      │ Migrated batch jobs     │
 │                            │        │                                        ▼             │      │ Migrated database       │
 │ Capture components (P1+)   │──────▶│ Seeder ───────────────────────────────────────────────┼─────▶│  (non-production)       │
 │  - HTTP proxy              │        │ Replay engine ── drivers (HTTP, MQ, Kafka, batch) ───┼─────▶│                         │
 │  - MQ capture              │        │ Service virtualizer  ◀────────────────────────────────┼──────│ outbound calls          │
 │  - CICS capture            │        │ Output collector     ◀────────────────────────────────┼──────│ responses, files, rows  │
 │  - Database change capture │        │        │                                              │      └─────────────────────────┘
 └───────────────────────────┘        │        ▼                                              │
                                       │ Decoder (copybooks, code pages, numeric formats)      │
                                       │ Comparison engine (rules)  ──▶  Difference store      │
                                       │ Triage (clustering, condition mining, AI explain)     │
                                       │ Coverage  │  Evidence (signing, audit log, reports)   │
                                       │ Gate (policy)                                         │
                                       │ Control plane: API, web UI, CLI, RBAC, scheduler      │
                                       │ Metadata DB (PostgreSQL)  │  Object storage           │
                                       └──────────────────────────────────────────────────────┘
```

### 11.2 Components

| Component | Responsibility | Proposed technology [A] |
| --- | --- | --- |
| Ingest gateway | Accept files, logs and capture streams. Validate, chunk, checksum | Go service, resumable uploads |
| Masking engine | Apply field rules with keys from the customer key service | Go library, also embeddable in capture components |
| Vault | Immutable fixture storage and catalog | Object storage for content, PostgreSQL for catalog |
| Decoder | Parse copybooks, decode EBCDIC and numeric formats into typed columns | Rust library with Go bindings, for speed and memory safety |
| Seeder | Load mapped snapshots into the target database | Go, using the target database's bulk-load path |
| Replay engine | Schedule and drive recorded inputs with ordering and clock control | Go, worker pool, per-key queues |
| Drivers | Protocol-specific senders and collectors | Go plug-ins. JVM sidecar only for IBM MQ and JDBC edge cases |
| Service virtualizer | Serve recorded responses for external dependencies | Go, HTTP and messaging stubs |
| Comparison engine | Align, compare, apply rules, emit differences | Rust on Apache Arrow record batches |
| Difference store | Queryable store of differences and decoded samples | Parquet on object storage queried by DuckDB. ClickHouse for very large programs |
| Triage service | Clustering, condition mining, explanations | Python service. Decision trees and frequent-pattern mining for conditions |
| Evidence service | Signing, hash-chained audit log, report rendering | Go. Signatures through customer key service |
| Control plane | API, authentication, authorization, scheduling | Go, PostgreSQL |
| Web interface | Projects, runs, clusters, rules, coverage, readiness | TypeScript and React |
| Command-line tool | All operations for engineers and CI | Go single binary |
| Offline verifier | Independent re-computation of result hashes | Rust, open source |

### 11.3 Design decisions

1. **Columnar, typed intermediate form.** Both sides are decoded into the same typed schema before comparison. This removes encoding from the comparison problem and makes cross-format comparison ordinary.
2. **Store outputs, then score.** Target outputs are stored before rules are applied, so rule changes never require a re-run (CMP-022).
3. **Result hash.** A run's hash is computed from fixture hashes, rule-set hash, target output hashes and engine version. It is the unit of evidence.
4. **No model in the verdict path.** Models may propose. Only deterministic code decides.
5. **Capture is optional and layered.** Each capture point is independent, so adoption can start at the edge and move inward.
6. **Boring infrastructure.** PostgreSQL, object storage and containers only. No message broker in Phase 1.

### 11.4 Deployment topologies

| Topology | Use | Notes |
| --- | --- | --- |
| Single node | Evaluation, small programs | One virtual machine, local disk |
| Cluster in customer data center | Default for banks and government | Kubernetes or OpenShift, air-gap capable |
| Cluster in customer cloud account | Cloud migrations | Runs next to the target environment |
| Hosted by Twinrun | Not offered at launch | Production data makes hosting a hard sell [A] |

### 11.5 Mainframe-side capture: open design questions

These need a z/OS specialist and a design partner's systems programmers.

- Which capture points can be served by facilities the customer already licenses (MQ features, database log readers, existing change-data-capture products, monitoring records) instead of new code on the mainframe?
- Where new code is unavoidable, which exit points are acceptable to operations teams, and what is the real CPU cost?
- Can capture be made eligible for specialty-engine offload to limit software charges?
- How are recordings moved off the mainframe: file transfer, MQ, or direct TCP?
- What is the support model when the customer's own mainframe vendor is asked about a third-party component?

Phase 3 must not start until these have answers.

---

## 12. Data model and file formats

### 12.1 Core entities

| Entity | Key fields |
| --- | --- |
| Project | id, name, key reference, retention policy, masking policy version |
| InventoryItem | id, project, type (transaction, job, interface, file), name, criticality, production frequency, owner |
| Layout | id, project, source (copybook, schema), version, parsed structure, code page |
| Mapping | id, project, legacy layout, target schema, field mappings, key definition, version |
| Fixture | id, hash, inventory item, business date, calendar tags, origin (recorded, synthetic, supplied), input refs, expected output refs, expected change refs, non-determinism values, state ref, masking policy version |
| Suite | id, project, version, fixture ids, hash |
| RuleSet | id, project, Git commit, hash, rules |
| Environment | id, project, kind (non-production only by default), endpoints, clock method |
| Run | id, suite version, rule-set hash, target build id, environment, operator, start, end, status, result hash, limitations |
| Difference | run, fixture, record key, field, legacy value, target value, difference kind, cluster |
| Cluster | id, project, signature, first run, status, classification, owner, ticket, condition |
| Approval | id, subject (rule, cluster, gap, run), approver, authority, reason, timestamp, signature |
| AuditEvent | sequence, actor, action, subject, timestamp, previous hash, hash |
| EvidencePack | id, run ids, contents manifest, signature |

### 12.2 Fixture layout

```
fixture/
  manifest.json          # ids, hashes, tags, masking policy version, schema refs
  input/                 # request payloads or input files (masked)
  expected/output/       # legacy responses or output files (masked)
  expected/changes/      # before and after images of rows, in commit order
  expected/outbound/     # messages the legacy system sent onward
  nondeterminism.json    # clock, sequences, random values, external responses
  state/                 # snapshot pointer or read set
```

### 12.3 Rule file example

```yaml
version: 1
suite: billing-nightly
rules:
  - id: ignore-run-timestamp
    type: ignore
    field: BILL-HEADER.RUN-TIMESTAMP
    reason: Wall-clock time of the job. Not business data.
    owner: ingrid@example.com

  - id: tax-rounding-tolerance
    type: tolerance
    field: BILL-DETAIL.TAX-AMOUNT
    absolute: 0.00
    reason: No tolerance. Tax must match to the cent.
    owner: ingrid@example.com

  - id: status-code-mapping
    type: value-map
    field: ACCOUNT.STATUS
    map: { "A": "ACTIVE", "C": "CLOSED", "S": "SUSPENDED" }
    reason: Target uses descriptive codes by design decision DD-114.
    owner: raj@example.com

  - id: new-audit-column
    type: expected-change
    scope: table:ACCOUNT_AUDIT
    change: target-only-column
    column: CREATED_BY_SERVICE
    ticket: MOD-2291
    expires: 2027-06-30
    reason: New column required by the target platform.
    owner: raj@example.com
```

### 12.4 Mapping file example

```yaml
version: 1
legacy:
  layout: copybooks/ACCTREC.cpy
  codepage: CP037
  record_selector: { field: REC-TYPE, values: { "D": DETAIL, "H": HEADER, "T": TRAILER } }
target:
  kind: table
  name: account
key:
  legacy: [ACCT-NO]
  target: [account_number]
fields:
  - legacy: ACCT-BAL          # PIC S9(11)V99 COMP-3
    target: balance           # numeric(13,2)
    type: decimal
  - legacy: OPEN-DATE         # PIC 9(7), Julian
    target: opened_on         # date
    type: date
    legacy_format: YYYYDDD
  - legacy: CUST-NAME
    target: customer_name
    type: string
    normalize: [trim-right]
```

### 12.5 Policy file example

```yaml
version: 1
gate: cutover-wave-3
require:
  weighted_transaction_coverage: ">= 0.95"
  batch_job_coverage: "== 1.0"
  open_defect_clusters: "== 0"
  unapproved_rules: "== 0"
  calendar_classes: [daily, month-end, quarter-end]
  unparsed_field_share: "<= 0.01"
allow_conditional:
  missing_calendar_classes: [year-end]
  approver_role: operational-risk
```

---

## 13. Interfaces

### 13.1 Command-line examples

```
twinrun project create billing --key-ref kms://prod/twinrun-billing
twinrun layout add copybooks/*.cpy --codepage CP037
twinrun layout sample ACCTREC --file legacy/ACCT.DAILY --records 5
twinrun fixture import --item JOB-BILL01 --date 2026-11-30 --tag month-end \
        --input legacy/in/ --expected legacy/out/
twinrun compare --suite billing-nightly --actual target/out/ --rules rules/
twinrun verify  --suite claims-core --target https://claims.test.internal --rules rules/ --policy gates/ci.yaml
twinrun rules preview rules/ --run 4812
twinrun clusters list --run 4812 --status open
twinrun evidence export --run 4812 --out evidence-4812.tar
twinrun-verify evidence-4812.tar          # offline, open-source verifier
```

### 13.2 API surface (abridged)

| Method and path | Purpose |
| --- | --- |
| `POST /projects` | Create a project |
| `POST /projects/{p}/layouts` | Upload a copybook or schema |
| `POST /projects/{p}/fixtures` | Import a fixture |
| `POST /projects/{p}/suites` | Create a suite version |
| `POST /projects/{p}/runs` | Start a compare or verify run |
| `GET /runs/{r}` | Run record and result hash |
| `GET /runs/{r}/clusters` | Clusters with counts and status |
| `GET /clusters/{c}/examples` | Example records with decoded fields |
| `POST /runs/{r}/rescore` | Apply a new rule set to stored outputs |
| `POST /approvals` | Record an approval |
| `GET /projects/{p}/coverage` | Coverage by inventory, calendar and field |
| `GET /projects/{p}/readiness` | Gate evaluation |
| `POST /runs/{r}/evidence` | Build an evidence pack |
| `GET /audit` | Hash-chained audit events |

### 13.3 Machine-readable result for rewrite pipelines

```json
{
  "run": 4812,
  "status": "failed",
  "result_hash": "sha256:…",
  "coverage": { "transactions_weighted": 0.93, "fields_compared": 0.98 },
  "clusters": [
    {
      "id": "CL-207",
      "status": "open",
      "field": "BILL-DETAIL.TAX-AMOUNT",
      "kind": "numeric-difference",
      "count": 3391,
      "condition": "STATE-CODE = 'TX' AND LINE-AMOUNT > 10000.00",
      "hint": "Differences are within one cent. Pattern matches half-up versus half-even rounding.",
      "examples": [
        { "key": "INV-0098812/0004", "legacy": "825.13", "target": "825.12" }
      ],
      "code_links": {
        "legacy": "BILLCALC.cbl:2140-COMPUTE-TAX",
        "target": "TaxCalculator.java:computeLineTax"
      }
    }
  ]
}
```

---

## 14. Use of AI

| Use | Model role | Guardrail |
| --- | --- | --- |
| Explain a cluster | Summarize examples and linked code into a probable cause | Marked as generated. Cites record ids. Never changes status |
| Draft rules | Propose ignore, mapping or tolerance rules from patterns | Requires human approval and reason (RUL-009) |
| Draft mappings | Propose field mappings between a copybook and a target schema | Shown with confidence and sample decodes. Human confirms each field |
| Find sensitive fields | Suggest fields for masking | Suggestions only. Policy is approved by a named owner |
| Gap suggestions | Propose synthetic fixtures for uncovered conditions | Labelled synthetic. Expected outputs must come from the legacy system, not from the model |
| Natural-language queries | Translate a question into a query over differences | Query is shown and editable |

**Where AI is not used:** capture, masking, decoding, replay, comparison, coverage calculation, gating, signing. A customer can turn all AI features off and lose no verification capability.

**Model hosting.** Customer-hosted or customer-contracted models only. Twinrun ships with no default external model endpoint.

**Why this matters commercially.** The product verifies AI-generated code. Buyers will ask whether the verifier is itself an unverified AI. The answer must be no.

---

## 15. Scope by phase

### 15.1 Phase 1: Twinrun Compare (about 6 weeks for one experienced engineer [A])

**Must have**

- Copybook parser and decoder for the common subset: fixed-length records, REDEFINES, OCCURS, COMP, COMP-3, zoned decimal, CP037 and CP1047.
- Import of legacy and target files, CSV, and JSON-lines.
- Mapping file, key alignment, typed comparison, control totals.
- Rule types: ignore, tolerance, normalization, value map, expected change.
- Stored outputs with re-scoring.
- Clustering by field and difference pattern, with example records.
- Command-line tool, single-node install, minimal web view for runs and clusters.
- Signed run record, limitations section, PDF and JSON report.
- CI exit codes.

**Nice to have**

- Condition mining.
- Rounding-mode analysis.
- Git pull-request comments.
- Single sign-on.

**Deliberately excluded**

- Any component on the mainframe.
- Replay, seeding and service virtualization.
- Database connectivity. Phase 1 compares unloads.
- AI features.
- Multi-node scaling.

**Exit criteria**

- Two design partners run it on real migration outputs.
- At least one real defect found that the partner's existing tests missed.
- A partner's test lead reaches a first report in under one working day.

### 15.2 Phase 2: Twinrun Replay (months 3 to 6 [A])

- Vault with versioned suites.
- HTTP and MQ capture at the edge, outside the mainframe.
- Replay engine with virtual clock and per-key ordering.
- Snapshot seeding with mapping reuse.
- Service virtualization for external calls.
- Database-change comparison through target-side change capture.
- Coverage views by inventory and calendar.
- Ticketing integration and approvals.

**Exit criteria:** one partner runs replay in CI on every regeneration of at least one application.

### 15.3 Phase 3: Twinrun Capture for z/OS (months 6 to 12 [A])

- Capture for the first subsystem a design partner needs, chosen from CICS, batch context and database changes.
- Masking before egress.
- Overhead budget and auto-pause.
- Systems-programmer documentation and removal procedure.

**Exit criteria:** production capture at one customer with measured overhead inside the agreed budget for 30 days.

### 15.4 Phase 4: Twinrun Assure (year 2 [A])

- Policy gates and readiness views across waves.
- Post-cutover shadow comparison.
- Control-mapping templates and regulator packs.
- Open-source offline verifier.
- Additional legacy platforms.

---

## 16. Pricing and packaging (illustrative [A])

| Package | Price | Metric | Includes |
| --- | --- | --- | --- |
| Evaluation | Free for 30 days | One project, 10 million records | Compare, single node |
| Compare | $60,000 per year | Per migration program, up to 5 applications | Compare, Triage, Evidence |
| Replay | $180,000 per year | Per program, up to 20 applications | Adds Vault, Seed, Replay, Coverage |
| Assure | $400,000 and up per year | Per program, unlimited applications | Adds z/OS capture, Gate, shadow comparison, regulator packs |
| Integrator license | Revenue share or per-engagement fee | Per client engagement | Right to deliver Twinrun as part of a migration |

**Metric rationale.** Programs and applications are how modernization budgets are approved. Pricing by records or CPU would punish thorough testing, which is the behavior the product should encourage.

**Services.** Paid onboarding for copybook and mapping setup is likely necessary at first. Cap it, so the company does not become a consultancy.

**Budget source.** The modernization program's testing budget, not the general tooling budget [A].

---

## 17. Go-to-market

### 17.1 Sequence

1. **Design partners (months 0 to 6).** Three organizations with an active AI-assisted migration and a named test lead. Offer Phase 1 free in exchange for data access, weekly feedback and a reference.
2. **Integrator channel (months 6 to 12).** One mid-size modernization integrator that wins fixed-price work and wants a shorter test phase.
3. **Direct enterprise (year 2).** Banks, insurers, telecom operators and agencies with multi-year programs.

### 17.2 Channels

| Channel | Why | First action |
| --- | --- | --- |
| Open-source decoder and comparison CLI | Mainframe data tooling is scarce and widely needed. Builds trust and inbound | Release the copybook decoder and offline verifier under a permissive license |
| Technical content | Buyers search for equivalence-testing methods | Publish worked examples: rounding modes, packed decimals, date windows, sort order differences between EBCDIC and ASCII |
| Integrators | They hold the customer relationship and the pain | Joint pilot on one engagement |
| Cloud marketplaces | Procurement shortcut for cloud-funded migrations | List once Replay exists |
| Risk and audit communities | The independence message lands with second-line functions | Brief internal-audit leads on evidence packs |
| Conferences | Mainframe and modernization events concentrate the buyers | Speak with a design partner about a defect found |

### 17.3 Sales motion

- **Entry point:** test lead or migration engineer tries Compare on one job.
- **Proof of value:** two weeks, one application, success defined as a real difference found or a measured cut in reconciliation effort.
- **Expansion:** from one application to the wave, then to the program, then to capture.
- **Cycle length:** 6 to 12 months in banks and government [A]. Plan cash accordingly.

### 17.4 Objection handling

| Objection | Response |
| --- | --- |
| "Our cloud vendor includes this" | Use it. Twinrun adds independent evidence and covers what sits outside that cloud. It can also import and re-verify their results (INT-009) |
| "We cannot let production data leave the mainframe" | It does not have to. Masking runs at source, and everything is self-hosted |
| "Capture will cost CPU" | Start with files you already produce. Capture comes later with a budget and automatic pause |
| "Who verifies the verifier?" | The engine is deterministic, the format is open, and an open-source verifier reproduces every result |
| "You are a small vendor" | Source escrow, open formats and an offline verifier mean evidence outlives the vendor |

---

## 18. Quality strategy for Twinrun itself

A verifier that is wrong is worse than none.

| Area | Method |
| --- | --- |
| Decoder correctness | Generate data with an open-source COBOL compiler across all supported clauses and compare decoded values with the compiler's own output |
| Comparison correctness | Property-based tests: comparing a dataset with itself yields zero differences. Injected mutations are always found |
| Determinism | Every run is executed twice in CI and result hashes must match |
| Reference application | A public sample mainframe application, migrated twice: one faithful version and one with seeded defects. All seeded defects must be found [A: candidate sample apps to be confirmed] |
| Scale | Nightly billion-record synthetic run |
| Security | Threat model per component. Fuzzing of the copybook parser and file readers |
| Upgrade safety | Old evidence packs must verify with every new release |
| False-difference tracking | Each customer-reported false difference becomes a regression test |

---

## 19. Risks, assumptions and open questions

### 19.1 Risk register

| # | Risk | Likelihood | Impact | Mitigation |
| --- | --- | --- | --- | --- |
| R1 | Buyers accept vendor-bundled verification and see no need for independence | High | Fatal | Validate with risk and audit functions before building. See section 20 |
| R2 | State seeding proves too hard for real estates, so replay yields noise | High | High | Phase 1 avoids it. Phase 2 starts with one application whose data is well mapped |
| R3 | Mainframe capture is blocked by operations teams | High | Medium | Product works without it. Prefer existing customer-licensed facilities |
| R4 | Long sales cycles exhaust runway | High | High | Integrator channel. Paid pilots. Open-source funnel |
| R5 | Founder lacks mainframe expertise | Medium to high | High | Recruit a z/OS advisor or co-founder before Phase 3 |
| R6 | Production data handling causes a security incident | Low | Fatal | Self-hosted only. Masking at source. No vendor access |
| R7 | A verifier defect lets a real difference through | Medium | Fatal for trust | Section 18. Limitations always printed. Open verifier |
| R8 | Integrators resist a tool that cuts billable testing hours | Medium | Medium | Target fixed-price integrators, where shorter testing raises margin |
| R9 | Hyperscaler or Mechanical Orchard offers neutral verification | Medium | High | Move first on evidence and audit features, which are outside their core interest |
| R10 | Copybook and data-format edge cases consume the roadmap | High | Medium | Publish supported subset. Count unparsed fields openly. Prioritize by partner data |
| R11 | Intended functional changes during "reimagine" projects make equivalence the wrong test | Medium | Medium | Expected-change rules. Position for refactor and replatform projects first |
| R12 | Non-determinism in the target (thread timing, generated identifiers) produces unstable results | Medium | Medium | Injection hooks, mapping rules, and a non-determinism classification in triage |

### 19.2 Assumptions to validate

| # | Assumption | How to test |
| --- | --- | --- |
| A1 | Risk and audit functions want evidence from a party other than the migration vendor | Ten interviews with second-line and audit staff |
| A2 | A meaningful share of migrations target platforms without a first-party verifier | Ask twenty modernization leads for their target platform |
| A3 | Teams can supply paired legacy and target outputs today | Ask for sample files in the first design-partner call |
| A4 | Reconciliation effort is a large, measurable cost | Collect person-day figures from three programs |
| A5 | Buyers will pay $60,000 or more per program for comparison alone | Price test with design partners after the first defect is found |
| A6 | Self-hosting satisfies security review | Walk one CISO team through the architecture |
| A7 | Six weeks is enough for a useful Phase 1 | Timebox a prototype of the decoder and comparison core in week 1 |

### 19.3 Open questions

1. Refactor or reimagine: which project type dominates among likely early customers, and how much intended change do they carry?
2. Which legacy platform after z/OS has the least-served demand: IBM i, legacy Java EE, or Oracle Forms and PL/SQL?
3. Should the comparison engine be open source in full, with revenue from capture, replay and evidence?
4. Is there a role for Twinrun inside integrators' proposals as a named independent verifier, similar to an independent test agent?
5. What evidence format do supervisors already accept from parallel runs, and can Twinrun match it?
6. Can the fixture format be proposed as an open standard with a vendor that has complementary interests?

---

## 20. Validation plan and stop conditions

### 20.1 Thirty days, before building beyond a prototype

- [ ] Interview 10 modernization leads. Ask what verification they use, who signs off, and what they would pay to shorten it.
- [ ] Interview 5 risk or internal-audit staff. Ask whether vendor-produced test evidence is acceptable to them, and why.
- [ ] Interview 5 integrator delivery leads. Ask how many person-days go to output reconciliation per wave.
- [ ] Prototype the copybook decoder and typed comparison on public sample data. Measure throughput.
- [ ] Obtain one real pair of legacy and target output files under a confidentiality agreement and produce a report.
- [ ] Hold one session with a z/OS systems programmer on capture options and overhead.
- [ ] Ask three prospects to sign a letter of intent for a paid pilot.

### 20.2 Stop conditions

Stop or re-scope if any of these holds after 30 days.

- Fewer than 3 of 10 modernization leads see independent verification as worth a separate purchase.
- Risk and audit interviewees are content with vendor-supplied evidence.
- No prospect can or will share paired outputs.
- No letter of intent at any price.

### 20.3 Re-scope options

- **Narrow:** an open-source mainframe data-comparison toolkit with paid support. Smaller business, far lower risk.
- **Shift:** verification for non-mainframe legacy rewrites, where no bundled verifier exists.
- **Partner:** build the evidence layer on top of existing vendor harnesses instead of competing with them.

---

## 21. Product telemetry

- Self-hosted installs send nothing by default.
- Optional, customer-approved usage statistics: counts of runs, records and clusters. No field names or data values.
- In-product feedback form that creates a local file the customer can choose to send.

---

## 22. Glossary

| Term | Meaning |
| --- | --- |
| Abend | Abnormal end of a mainframe program |
| Batch job | A scheduled program that processes files or tables without user interaction |
| CICS | IBM transaction-processing subsystem for online transactions |
| Code page | Mapping between byte values and characters. Mainframes use EBCDIC code pages |
| COMMAREA | Data area passed between CICS programs |
| COMP-3 | Packed-decimal numeric storage, two digits per byte with a sign nibble |
| Copybook | COBOL source file that defines a record layout |
| Cutover | The switch of production use from the legacy system to the target |
| EBCDIC | Character encoding family used on IBM mainframes |
| Equivalence | The target produces the same outputs, data changes and messages as the legacy system for the same inputs and starting state, under agreed rules |
| Fixture | A stored recording of inputs, expected results and context |
| IMS | IBM hierarchical database and transaction manager |
| JCL | Job Control Language, which describes batch jobs on z/OS |
| LPAR | Logical partition of a mainframe |
| MQ | IBM message-queuing middleware |
| Parallel run | Operating legacy and target systems side by side on live work |
| Read set | The data a transaction read while executing |
| Replatform, refactor, reimagine | Migration strategies with increasing amounts of change |
| VSAM | IBM file access method for keyed and sequential datasets |
| Wave | A group of applications migrated together |

---

## 23. References

All sources below were read as search-result excerpts on 13 December 2026, not opened in full. Check each before quoting it externally.

**Existing verification products**

- Google Cloud, Dual Run overview: https://docs.cloud.google.com/mainframe-dual-run/docs/dual-run-overview
- Google Cloud, Dual Run online comparison: https://docs.cloud.google.com/mainframe-dual-run/docs/online-comparison-overview
- Google Cloud, Dual Run batch comparison: https://docs.cloud.google.com/mainframe-dual-run/docs/file-comparison-overview
- Google Cloud, Dual Run white paper: https://services.google.com/fh/files/misc/google-cloud-dual-run-white-paper-mainframe-mod.pdf
- Google Cloud, Mainframe Modernization: https://cloud.google.com/solutions/mainframe-modernization
- Mechanical Orchard, Imogen platform: https://mechanical-orchard.com/platform
- Mechanical Orchard, Summer 2026 release: https://www.streetinsider.com/Business+Wire/Mechanical+Orchard+Releases+Imogen+Platform+Improvements/26751801.html
- Mechanical Orchard, closed-loop validation: https://www.mechanical-orchard.com/insights/verify-then-trust-a-closed-loop-method-for-ai-powered-legacy-modernization
- AWS, testing with AWS Transform: https://aws.amazon.com/blogs/migration-and-modernization/accelerating-mainframe-modernization-testing-with-aws-transform
- AWS Transform for mainframe: https://aws.amazon.com/transform/mainframe
- AWS, testing automation announcement: https://aws.amazon.com/about-aws/whats-new/2025/12/transform-mainframe-testing-automation
- IBM, watsonx Code Assistant for Z with Test Accelerator for Z: https://developer.ibm.com/articles/devops-ai-refactor-test/
- IBM watsonx Code Assistant for Z: https://www.ibm.com/products/watsonx-code-assistant-z

**Problem evidence**

- AWS, learnings from COBOL modernization (vendor-reported customer results): https://aws.amazon.com/blogs/machine-learning/learnings-from-cobol-modernization-in-the-real-world
- IBM newsroom, what the AI code debate gets wrong: https://newsroom.ibm.com/blog-lost-in-translation-what-the-ai-code-debate-keeps-getting-wrong
- SD Times, progress does not mean production-ready: https://sdtimes.com/mainframe-ai/ai-assisted-mainframe-modernization-progress-does-not-mean-production-ready/
- ITPro, the costly promise of automated modernization: https://www.itpro.com/it-infrastructure/can-ai-really-kill-the-mainframe-the-costly-promise-of-automated-modernization
- arXiv 2504.10548, testing equivalence of COBOL translated to Java: https://arxiv.org/abs/2504.10548
- Google Cloud, real-world mainframe modernization with AI: https://cloud.google.com/blog/products/infrastructure-modernization/mainframe-migration-and-modernization-with-ai

**Weaker sources, used as anecdote only**

- Differential equivalence verifier, vendor post: https://dev.to/vaibhav_tech4biz/ai-can-migrate-your-cobol-to-java-it-cant-prove-it-didnt-break-anything-we-built-the-part-that-4ohg
- CM-Alliance, legacy code modernization in 2026: https://www.cm-alliance.com/cybersecurity-blog-v4-test/how-ai-is-changing-legacy-code-modernization-in-2026?hs_amp=true

