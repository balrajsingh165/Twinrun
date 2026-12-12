# Data model and file formats

This document restates PRD section 12 for engineering and adds the rules that an implementation must follow. None of these formats is implemented yet. The examples are the PRD's. Field-level schemas will be published with the code that reads them (VLT-001, RUL-001).

A z/OS specialist must review the mainframe-related parts before they are treated as final (PRD, "How to read this document").

## 1. Principles for every format

1. **Open and documented.** A third party can read a fixture or verify a pack using only the published specification (VLT-001).
2. **Versioned.** Every file starts with a `version` field. A reader rejects a version it does not know. It never guesses.
3. **Validated before use.** Each file validates against a published schema. Unknown keys are errors, not warnings, because a misspelled key in a rule file could silently widen what is ignored.
4. **Content-addressed.** Anything that feeds a verdict is identified by a digest written with its algorithm, as in `sha256:...`.
5. **Write-once.** Fixtures and run records are never modified. A correction is a new version with lineage (VLT-003).
6. **Canonical when hashed.** A hashed record has exactly one byte representation. The canonical form is fixed by an ADR before the first run record exists (T-186).
7. **Text is UTF-8 with LF line endings.** Binary payloads stay as bytes and are never transcoded on storage.
8. **No secrets.** Files hold references to keys, such as `kms://prod/twinrun-billing`, never key material.

## 2. Core entities

From PRD section 12.1.

| Entity | Key fields | Mutability |
| --- | --- | --- |
| Project | id, name, key reference, retention policy, masking policy version | Mutable metadata |
| InventoryItem | id, project, type (transaction, job, interface, file), name, criticality, production frequency, owner | Mutable |
| Layout | id, project, source (copybook, schema), version, parsed structure, code page | Versioned, each version immutable |
| Mapping | id, project, legacy layout, target schema, field mappings, key definition, version | Versioned, each version immutable |
| Fixture | id, hash, inventory item, business date, calendar tags, origin (recorded, synthetic, supplied), input refs, expected output refs, expected change refs, non-determinism values, state ref, masking policy version | Immutable |
| Suite | id, project, version, fixture ids, hash | Versioned, each version immutable |
| RuleSet | id, project, Git commit, hash, rules | Immutable per commit |
| Environment | id, project, kind (non-production only by default), endpoints, clock method | Mutable, changes audited |
| Run | id, suite version, rule-set hash, target build id, environment, operator, start, end, status, result hash, limitations | Immutable once complete |
| Difference | run, fixture, record key, field, legacy value, target value, difference kind, cluster | Immutable; re-scoring writes a new set |
| Cluster | id, project, signature, first run, status, classification, owner, ticket, condition | Status mutable, every change audited |
| Approval | id, subject (rule, cluster, gap, run), approver, authority, reason, timestamp, signature | Immutable |
| AuditEvent | sequence, actor, action, subject, timestamp, previous hash, hash | Append-only |
| EvidencePack | id, run ids, contents manifest, signature | Immutable |

### 2.1 Invariants an implementation must keep

- A Run names the exact Suite version and RuleSet hash it used (VLT-004, EVD-001). A run record has no optional gaps.
- A Fixture's hash covers its manifest and every file it references. Changing one byte changes the hash and is detected on read (VLT-002).
- A Cluster has exactly one status at any time (TRI-005). A resolved cluster that reappears is reopened, not duplicated (TRI-009).
- An AuditEvent's hash covers the previous event's hash. A deleted event is detectable (EVD-003).
- A Difference's values are masked exactly as the fixture is. Unmasked views need a specific permission and produce an audit entry (ADM-003).
- A synthetic Fixture is labelled and reported separately from recorded ones (VLT-010).

## 3. Fixture layout

A fixture is an immutable, self-describing recording (PRD section 12.2).

```
fixture/
  manifest.json          ids, hashes, tags, masking policy version, schema refs
  input/                 request payloads or input files (masked)
  expected/output/       legacy responses or output files (masked)
  expected/changes/      before and after images of rows, in commit order
  expected/outbound/     messages the legacy system sent onward
  nondeterminism.json    clock, sequences, random values, external responses
  state/                 snapshot pointer or read set
```

| Part | Needed in Phase 1 | Notes |
| --- | --- | --- |
| `manifest.json` | Yes | Origin is `supplied` for customer files. Carries business date and calendar tags (CAP-016) |
| `input/` | Optional | Phase 1 compares outputs. Inputs are kept when supplied so a later replay can use them |
| `expected/output/` | Yes | The legacy side of the comparison |
| `expected/changes/` | No | Phase 2, with database-change capture |
| `expected/outbound/` | No | Phase 2 |
| `nondeterminism.json` | No | Phase 2, with replay |
| `state/` | No | Phase 2. Without it, reports carry the uncontrolled-state warning (SED-007) |

Data in a fixture is masked before it is stored. The manifest records the masking policy version so both sides can be shown to use the same keys (MSK-005).

## 4. Rule file

Rules state what "equivalent" means for a project. They are data, kept in the customer's Git repository, and reviewed like code (PRD section 9.7).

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

### 4.1 Rule types

| Type | Effect | Requirement |
| --- | --- | --- |
| `ignore` | The field is not compared. It counts against field coverage (COV-005) | RUL-002 |
| `tolerance` | A numeric difference within the absolute or relative bound is not a difference | RUL-002, CMP-008 |
| normalization | Declared transformations before comparison: trailing spaces, padding, case, null versus spaces versus low-values, date formats | RUL-002, CMP-010, CMP-011 |
| `value-map` | A legacy value is equal to its mapped target value | RUL-002 |
| key mapping | Legacy keys are translated before alignment | RUL-002 |
| `expected-change` | An intended difference is reported as accepted, with its ticket. It is never hidden | RUL-002, RUL-004 |

### 4.2 Rules about rules

| Rule | Why | Requirement |
| --- | --- | --- |
| Every rule has an `id`, an `owner`, a `reason` and a scope. A rule without a reason is rejected | A rule suppresses evidence. Someone must be accountable for it | RUL-003 |
| `expires` is optional. An expired rule stops applying and the run reports it | Temporary acceptances must not become permanent by neglect | RUL-003 |
| The rule set is identified by Git commit and content hash, and the run records both | A verdict is meaningless without the exact rules that produced it | EVD-001 |
| Tolerance values are exact decimals, parsed as text. `0.00` means no tolerance | Binary floating point cannot represent `0.01` exactly | CMP-008 |
| A rule that would suppress more than a configured share of a field's differences needs a second approver | Over-broad rules are the easiest way to hide a real defect | RUL-006 (P1) |
| The author of a rule cannot be its only approver | Segregation of duties | RUL-007 (P1) |
| Applying a rule is recorded per field in the result | A reader must see what was not compared and why | CMP-011, EVD-009 |

## 5. Mapping file

A mapping declares how a legacy record layout corresponds to a target schema. The same file drives comparison and, from Phase 2, seeding (SED-003).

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

| Element | Meaning | Constraint |
| --- | --- | --- |
| `legacy.layout` | Copybook that defines the record | Must parse without unsupported clauses, or the affected bytes are counted as unparsed (CMP-023) |
| `legacy.codepage` | EBCDIC page for text fields | One of the names in the [decoder reference](decoder-reference.md): `CP037`, `CP500`, `CP1047`, `CP1140` |
| `legacy.record_selector` | Discriminator field and the layout for each value | Every record must match one value (CMP-007). An unmatched record is an error, not a skip |
| `target.kind` | Shape of the target side | `table`, and file kinds for CSV, JSON lines and fixed-width in Phase 1 |
| `key` | Business key used to align records | Same number of fields on both sides. Uniqueness is checked; duplicates are reported (CMP-005) |
| `fields[].type` | Declared comparison type | `decimal`, `date`, `string`, bytes. Decides how values are compared (CMP-004) |
| `fields[].legacy_format` | Source format for dates | For example `YYYYDDD`, `YYYYMMDD` (CMP-010) |
| `fields[].normalize` | Normalizations applied before comparison | Each is recorded in the result (CMP-011) |

A legacy field that appears in no mapping entry is not silently dropped. It is listed as unmapped and counts against field coverage.

## 6. Policy file

A policy turns thresholds into a pass or fail decision (GAT-001, Phase 4). Phase 1 delivers exit codes only (GAT-002).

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

A policy evaluates to pass or fail with reasons. Conditional approval lists its exclusions explicitly, and those exclusions are printed on the first page of the report (GAT-004).

## 7. Run record and limitations

Every run produces a complete record (EVD-001): fixtures and versions, rule-set version, target build identifier, environment, start and end time, operator and result hash. The record is signed with a customer-held key (EVD-002).

Every report carries a limitations section that is generated, never written by hand, and no report can be produced without it (EVD-009). It lists at least:

- unparsed fields and bytes
- uncontrolled starting state
- missing calendar classes
- synthetic fixtures
- sampling rate

A run with any limitation is shown as "passed with limitations". It never shows an unqualified pass (UXI-008).

## 8. Evidence pack

An evidence pack holds what an independent party needs to reproduce a result offline (EVD-005): fixtures or their hashes, rules, outputs, reports and a verifier. The acceptance test is that someone with only the pack and the open-source verifier reproduces the same result hash with no network access (EVD-006).

## 9. Open format questions

| Question | Tracked by |
| --- | --- |
| Canonical serialization for hashed records | T-186 |
| Schema language and publication location for rule, mapping and policy files | T-160, T-200 |
| Manifest fields and the exact digest construction for fixtures | T-361 |
| Container format of the evidence pack and how the verifier is included | T-265 |
| Whether the fixture format can be proposed as an open standard (PRD open question 6) | T-021 |
