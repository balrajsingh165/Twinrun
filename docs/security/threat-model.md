# Threat model

Version 0.1, 2026-12-13. Covers the Phase 1 design (Twinrun Compare) in detail and later phases in outline. Most of the system is not built, so most mitigations are requirements on future code. The Status column says which exist.

Extend this document in the same pull request that adds a component (T-324). Review it in full at the end of each phase.

## 1. Scope and method

- **In scope:** the components in [architecture](../architecture.md), the build and release pipeline, and this repository.
- **Out of scope:** the customer's mainframe, network, identity provider, key service and storage, except where Twinrun's use of them creates risk.
- **Method:** identify assets, actors and trust boundaries; enumerate threats per component using the STRIDE categories (spoofing, tampering, repudiation, information disclosure, denial of service, elevation of privilege) plus one category specific to this product, **wrong verdict**; record the mitigation and whether it exists.

## 2. Assets

| # | Asset | Why it matters | Worst outcome |
| --- | --- | --- | --- |
| A1 | Recorded production data: inputs, outputs, row images, messages | Personal, financial and payment data from systems of record | Disclosure. Regulatory breach for the customer (R6) |
| A2 | Verdict integrity: differences, result hash, run record | It is the product. A cutover decision rests on it | A real difference passes unnoticed (R7) |
| A3 | Rules, mappings and policies | They define what counts as equal | A broad rule hides a defect |
| A4 | Signing keys and masking keys | Signing proves integrity; masking keys reverse tokenization | Forged evidence; unmasked data |
| A5 | Audit log and approvals | Who accepted what, when, under what authority | An approval is forged, altered or removed |
| A6 | Evidence packs | Handed to auditors and regulators | A pack that verifies but is false |
| A7 | Source code, build pipeline and releases | Everything above depends on the code being what was reviewed | A backdoored verifier |
| A8 | Legacy system availability | Capture components run next to production | Capture degrades or stops a system of record |
| A9 | Credentials to target environments and stores | Reach into customer systems | Lateral movement |

## 3. Actors

| Actor | Capability | Motive |
| --- | --- | --- |
| External attacker | No access to start with. Twinrun is not internet-facing by default | Data theft, sabotage |
| Malicious or careless insider at the customer | Valid account with some role | Hide a defect to meet a deadline; curiosity about data |
| Migration vendor or engineer under delivery pressure | Can write rules, mappings and target code; controls target outputs | Make the gate pass |
| Compromised or over-eager coding agent | Reads results through the agent interface; writes code and possibly rule files | Make the gate pass by the shortest path |
| Supply-chain attacker | Controls a dependency, a CI action, a mirror or a mapping file source | Backdoor, data exfiltration |
| Twinrun staff | No standing access by design | Should be unable to reach customer data at all |
| Author of a hostile input file | Controls bytes of a copybook, data file, rule file or evidence pack | Crash, hang, exhaust memory, or mislead the parser |

The third and fourth actors are unusual and central. Twinrun exists because the party that produced the code should not be the only party certifying it. The threat model therefore assumes that people and agents with legitimate access have an incentive to weaken verification.

## 4. Trust boundaries

```
   customer network
 +------------------------------------------------------------------------------+
 |                                                                              |
 |  legacy side          B1          Twinrun           B3        target side    |
 |  files, logs   ---------------->  ingest, decode  ---------->  non-production|
 |  capture (P1+)                    compare, store  <----------  outputs       |
 |                                       |   ^                                  |
 |                                    B4 |   | B2                               |
 |                                       v   |                                  |
 |                              key service  users, CI, agents                  |
 |                              vault        (SSO, roles)                       |
 |                              storage                                         |
 +------------------------------------------------------------------------------+
           ^                                             |
        B5 | releases, updates (offline)                 | B6 evidence packs
           |                                             v
      Twinrun build pipeline                      auditors, regulators
```

| Boundary | Crossing | Trust decision |
| --- | --- | --- |
| B1 | Files and capture streams enter Twinrun | Untrusted bytes, even from the customer's own systems. Parsed with limits by memory-safe code |
| B2 | Users, CI jobs and agents call the API and command line | Authenticated, authorized per role and project, audited |
| B3 | Twinrun drives and reads the target | Target must be registered non-production. Target outputs are untrusted input |
| B4 | Twinrun uses the key service, vault and storage | Twinrun holds references only. Least-privilege accounts |
| B5 | Releases enter the customer network | Signed, with a bill of materials, verifiable offline |
| B6 | Evidence leaves for a reader | Self-verifying: signature chain plus offline recomputation |

## 5. Threats and mitigations

Status: **Built** exists in the repository. **Designed** is a stated requirement with no code. **Open** has no agreed mitigation.

### 5.1 Decoder (`twinrun-codec`), built

| # | Category | Threat | Mitigation | Status |
| --- | --- | --- | --- | --- |
| D1 | Denial of service | A crafted field causes a panic and aborts a run | No panics in library code: lints deny `unwrap`, `expect`, `panic!`, indexing and unchecked arithmetic. Every failure is a typed error | Built |
| D2 | Denial of service | An oversized field causes unbounded work | `MAX_PACKED_BYTES`, `MAX_ZONED_BYTES`, fixed binary widths, checked before decoding | Built |
| D3 | Tampering | Memory corruption through a parsing defect | `unsafe` forbidden for the workspace | Built |
| D4 | Wrong verdict | Corrupt numeric data is read as a plausible number, for example spaces as zero | Every digit and sign nibble is validated. Invalid input is `InvalidDigit` or `InvalidSign`, never a default | Built |
| D5 | Wrong verdict | Arithmetic wraps and yields a wrong value | Checked accumulation; overflow checks on in release | Built |
| D6 | Wrong verdict | A wrong code page table silently changes characters | Tables generated from digest-pinned ICU files, cross-checked with CPython for three of four pages, round-trip tested over all bytes, re-verified in CI | Built. CP1047 has one source ([risks](../risks.md) E2) |
| D7 | Wrong verdict | Decoder semantics differ from the compiler's for some clause | Specialist review and a compiler-generated corpus | Open: T-019, T-107 |
| D8 | Information disclosure | A field value appears in an error message or log | Errors carry at most one byte or character and a position | Built |
| D9 | Tampering | A compromised dependency alters decoding | The crate has no dependencies | Built |
| D10 | Denial of service | Inputs not yet imagined | Fuzzing of every entry point | Open: T-110 |

### 5.2 Copybook parser, built

A copybook is source text from the customer, but it must be treated as hostile: it sizes buffers and directs every later read.

| # | Category | Threat | Mitigation | Status |
| --- | --- | --- | --- | --- |
| P1 | Denial of service | Deep nesting exhausts the stack | Level stack over an index arena; depth is at most 49 by construction. No recursion in any pass | Built |
| P2 | Denial of service | Nested `OCCURS` multiply to an enormous record length and allocation | Checked multiplication capped at `MAX_RECORD_BYTES` (16 MiB); sizes are numbers, nothing is allocated per occurrence | Built |
| P3 | Denial of service | A huge or pathological copybook consumes time | `MAX_SOURCE_BYTES` (4 MiB) and `MAX_ENTRIES` (65,536); every pass is linear | Built |
| P4 | Wrong verdict | An unsupported clause is skipped, shifting every later offset | Every construct that could change offsets and is not supported is refused with a line-numbered error. Counting unparsed bytes at record level is T-128 | Built for the parser |
| P5 | Wrong verdict | `OCCURS DEPENDING ON` count from data is out of range | Storage sized for the maximum count today. Per-record validation of the count against its bounds is T-126 | Partly built |
| P6 | Wrong verdict | `REDEFINES` chosen wrongly, so bytes are read with the wrong layout | `REDEFINES` must name the preceding sibling area; a larger redefinition below level 01 is an error. Choosing which redefinition to read per record is explicit in the mapping (T-142) | Partly built |

### 5.3 Record readers and import, partly built

| # | Category | Threat | Mitigation | Status |
| --- | --- | --- | --- | --- |
| I1 | Denial of service | A very large or malformed file exhausts memory | Streaming with a reused buffer. Memory independent of file size | Built for fixed-length records (`FixedRecords`) |
| I2 | Wrong verdict | A truncated final record is dropped | A partial record is an error and a limitation, never ignored | Built: `TruncatedRecord` |
| I3 | Wrong verdict | A record matches no discriminator value and is skipped | Unmatched records are errors and are counted | Designed: T-142 |
| I8 | Wrong verdict | Bytes of a `REDEFINES` area are decoded under every definition, turning valid data into invalid cells, or a `DEPENDING ON` table's unused occurrences are compared | One definition per area, chosen explicitly; occurrences beyond the count are `Absent`, and an unreadable or out-of-range count is reported | Built: `twinrun-record` |
| I9 | Wrong verdict | One undecodable field causes the whole record to be dropped, hiding its other differences | Field failures stay in their cell; only a wrong record length rejects a record | Built: `twinrun-record` |
| I4 | Tampering | A file changes between import and comparison | Content-addressed on import; digest verified on read (VLT-002) | Designed: T-361 |
| I5 | Tampering | Path traversal or link following during import or pack extraction | Paths resolved and confined to the declared root. Archive entries validated before writing | Designed |
| I6 | Denial of service | A hostile CSV or JSON line: huge field, deep nesting | Field size and depth limits in readers. Fuzzing | Designed: T-143, T-144, T-301 |
| I7 | Information disclosure | Unmasked production data imported in Phase 1, where masking at source does not exist | Masking on import with the same keys on both sides; the report states the masking policy (MSK-001, MSK-005, MSK-008) | Open: T-360, pending T-020 |

### 5.4 Rules, mappings and policies, planned

The highest-risk area for a wrong verdict, because a rule is a legitimate way to make a difference disappear.

| # | Category | Threat | Mitigation | Status |
| --- | --- | --- | --- | --- |
| U1 | Wrong verdict | An over-broad `ignore` or tolerance rule hides a real defect | Every rule needs owner, reason and scope. Ignored fields count against coverage. Rule impact preview. Over-broad rules need a second approver | Designed: RUL-003, RUL-005, RUL-006, COV-005 |
| U2 | Wrong verdict | The engineer whose code is failing writes the rule that passes it | Author cannot be the sole approver. Rules live in Git with review | Designed: RUL-007 (P1). Before it exists, branch protection on the rules repository is the control |
| U3 | Wrong verdict | A misspelled key in a rule file changes its meaning | Strict schema: unknown keys are errors | Designed: T-200 |
| U4 | Repudiation | A rule changes and nobody knows who or why | Full rule history; the run records the rule-set commit and hash | Designed: RUL-008, EVD-001 |
| U5 | Wrong verdict | A temporary acceptance becomes permanent | Optional expiry; expired rules stop applying and are reported | Designed: RUL-003 |
| U6 | Wrong verdict | An accepted difference is hidden from approvers | Expected changes are always listed as accepted, with ticket | Designed: RUL-004 |
| U7 | Wrong verdict | Floating-point tolerance behaves unexpectedly at boundaries | Tolerances are exact decimals | Designed: T-108, T-181 |
| U8 | Elevation of privilege | A coding agent edits rules or approvals to pass the gate | Agent interface is read-only. Rule changes go through human review | Designed: INT-008 |
| U9 | Tampering | YAML features (anchors, aliases, tags) used to expand or disguise content | A restricted YAML subset with size and depth limits | Designed: T-200 |

### 5.5 Comparison, triage and storage, partly built

| # | Category | Threat | Mitigation | Status |
| --- | --- | --- | --- | --- |
| C1 | Wrong verdict | Non-deterministic output: order, concurrency, hashing | Determinism rules in coding standards; no hash-map order, time or threads in the comparison; `comparison_is_deterministic` runs each comparison twice. Running whole runs twice in CI is T-303 | Partly built |
| C2 | Wrong verdict | Duplicate keys cause records to be paired wrongly | Duplicates are reported and skipped, never paired; out-of-order input stops the run with `Unsorted` | Built: `twinrun-compare` |
| C3 | Wrong verdict | Unparsed bytes are treated as verified | Compared byte-wise and counted as unparsed in `Plan::coverage` | Built: `twinrun-record`, `twinrun-compare` |
| C9 | Wrong verdict | Matching control totals are read as proof of equality | Totals are documented and named as a first pass only; any mismatch proves a difference, a match proves nothing on its own | Built: `twinrun-compare` |
| C10 | Wrong verdict | Identical decoding failures on both sides are counted as verified | Treated as equivalent but counted in `Summary::invalid_on_both` for the limitations section | Built: `twinrun-compare` |
| C4 | Wrong verdict | A green status hides limitations | Limitations generated and mandatory; "passed with limitations" wording | Designed: EVD-009, UXI-008 |
| C5 | Tampering | Stored outputs or differences altered before re-scoring | Content addressing and digests verified on read | Designed |
| C6 | Information disclosure | Decoded samples in the difference store expose data | Stored masked. Unmasked views need a permission and are audited (ADM-003) | Designed |
| C7 | Information disclosure | Cross-project access | Data, keys and users separated per project (ADM-002) | Designed |
| C8 | Wrong verdict | A model's explanation is taken as a finding | Explanations are marked generated, cite record ids and cannot change status | Designed: TRI-007 |

### 5.6 Evidence, signing and audit, planned

| # | Category | Threat | Mitigation | Status |
| --- | --- | --- | --- | --- |
| V1 | Tampering | A run record is edited after the fact | Signed with a customer-held key; a modified record fails verification | Designed: EVD-002 |
| V2 | Tampering, repudiation | An audit entry is deleted or altered | Append-only, hash-chained log; periodic export to write-once storage | Designed: EVD-003, EVD-011 |
| V3 | Spoofing | An approval is recorded as someone else | Approvals bound to the authenticated identity and signed | Designed: EVD-007 |
| V4 | Tampering | The whole log is replaced by a consistent forgery | Anchor the chain head outside Twinrun: write-once storage or the customer's SIEM | Designed: EVD-011, INT-006 |
| V5 | Information disclosure, tampering | The signing key is stolen | Key never leaves the customer's key service; Twinrun requests signatures | Designed: SEC-002 |
| V6 | Wrong verdict | A pack verifies against a compromised verifier | Verifier is open source, builds from public source and runs offline | Designed: EVD-006 |
| V7 | Tampering | Hash or signature algorithm becomes weak | Digests and signatures carry their algorithm; packs remain verifiable across upgrades | Designed: T-307 |
| V8 | Tampering | Two different records serialize to the same hashed bytes, or one record to different bytes | A single canonical serialization, fixed by ADR | Open: T-186 |

### 5.7 Control plane, API, command line and web, planned

| # | Category | Threat | Mitigation | Status |
| --- | --- | --- | --- | --- |
| W1 | Spoofing | Unauthenticated access | Single sign-on through SAML and OIDC; no local default accounts | Designed: INT-003 |
| W2 | Elevation of privilege | An engineer performs an approver's action; an auditor changes state | Role-based access; auditor role is read-only | Designed: ADM-001 |
| W3 | Information disclosure | Secrets in arguments, configuration or logs | Secrets by reference from the customer's vault only | Designed: SEC-006 |
| W4 | Tampering | Replay driven into production | Refuses unless the environment is registered non-production; override is logged | Designed: RPL-012 |
| W5 | Tampering | Standard web attacks: injection, cross-site scripting, request forgery | Parameterized queries, output encoding, strict content security policy, same-site cookies; reviewed and tested per release | Designed |
| W6 | Information disclosure | Exports bypass masking | Exports respect masking and permissions | Designed: UXI-007 |
| W7 | Information disclosure | Break-glass access is abused or forgotten | Time-limited, with a mandatory reason, fully audited | Designed: ADM-004 |
| W8 | Denial of service | Large uploads or expensive queries | Size limits, resumable checksummed uploads, pagination | Designed |

### 5.8 Capture components, Phases 2 and 3, outline

| # | Category | Threat | Mitigation | Status |
| --- | --- | --- | --- | --- |
| K1 | Denial of service on the legacy system | Capture adds load or fails and stops a transaction | Fails open. Overhead budget with automatic pause. Sampling | Designed: CAP-012, CAP-013, PRD 10.5 |
| K2 | Information disclosure | Clear-text sensitive fields leave the system of origin | Masking executes before egress | Designed: MSK-004 |
| K3 | Tampering | Capture code is not what was reviewed | Source available for customer review; signed components | Designed: SEC-009 |
| K4 | Elevation of privilege | Capture needs authorized code on z/OS | Prefer facilities the customer already licenses; minimal footprint; one-step removal | Open: PRD 11.5, T-600 |
| K5 | Information disclosure | A proxy in front of legacy services sees credentials | Header and body masking rules; no credential storage | Designed |

### 5.9 Build, dependencies and release

| # | Category | Threat | Mitigation | Status |
| --- | --- | --- | --- | --- |
| S1 | Tampering | A malicious or hijacked crate | `deny.toml`: crates.io only, no git sources, advisories, no yanked versions, licence allow-list. Lockfile and `--locked`. The decoder has no dependencies | Built |
| S2 | Tampering | A CI action tag is moved to malicious code | Actions pinned to full commit hashes; read-only token; credentials not persisted | Built; unproven until first run (T-013) |
| S3 | Tampering | Compiler changes behaviour between builds | Toolchain pinned to an exact version | Built |
| S4 | Tampering | Generated code differs from its declared source | Inputs pinned by digest; CI regenerates from a pinned upstream commit and compares | Built |
| S5 | Tampering | Unreviewed code reaches `main` | Pull request, code-owner review, passing gate | Partly built: template and `CODEOWNERS` exist; branch protection is T-014 |
| S6 | Information disclosure | A secret or data file is committed | `.gitignore` patterns; secret scanning and push protection | Partly built: T-015, T-320 |
| S7 | Tampering | A release artifact is replaced | Signed releases, bill of materials, reproducible builds | Open: T-321 to T-323 |
| S8 | Tampering | Typosquatted or confused dependency name | Dependencies added only by reviewed pull request with justification | Built as process |
| S9 | Information disclosure | Customer data pasted into an issue, a test or an AI assistant prompt | [Data handling](data-handling.md) rules; synthetic data only | Built as process |

## 6. Highest residual risks

| Rank | Risk | Why it remains | Next step |
| --- | --- | --- | --- |
| 1 | Rules that hide real defects (U1, U2) | The approval workflow is P1. Phase 1 relies on Git review in the customer's repository | Make impact preview and the ignored-field count prominent in every report. Recommend branch protection for the rules repository in the install guide |
| 2 | Decoder semantics unverified against a compiler (D7) | No specialist review, no reference corpus | T-019, T-107 before any customer verdict |
| 3 | Unmasked data in Phase 1 imports (I7) | Masking is P0 but outside the section 15.1 scope | Decide in T-020 before the first design-partner file arrives |
| 4 | Canonical serialization undecided (V8) | Nothing is hashed yet | ADR before T-186 |
| 5 | No fuzzing (D10, P-series, I6) | Not built | T-110, T-301 before processing any external file |
| 6 | Repository not yet protected (S5, S6) | Settings need the owner | T-014, T-015 |

## 7. Assumptions

- The customer's network, identity provider, key service and storage are operated securely by the customer.
- Administrators of the Twinrun deployment are trusted to the extent of their role, and their actions are audited.
- Cryptographic primitives from reviewed libraries are sound. Twinrun writes none of its own.
- A design partner will not send real production data before masking on import exists, or will accept the documented risk in writing.
