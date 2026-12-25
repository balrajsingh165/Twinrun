# Interfaces

Twinrun has four interfaces: a Rust library, a command-line tool, a REST API and a machine-readable result for automation. Only the Rust library exists today. The rest restates PRD section 13 with the rules an implementation must follow.

## 1. Rust library (built)

`twinrun-codec` is the only published surface today. Its exact behaviour is in the [decoder reference](decoder-reference.md).

```rust
use twinrun_codec::{CodePage, Decimal, Signedness, decode_binary, decode_packed, decode_zoned};

let balance = decode_packed(&[0x12, 0x34, 0x5D], 2)?;
let count = decode_zoned(&[0xF1, 0xF2, 0xC3], 0)?;
let cents = decode_binary(&[0x00, 0x00, 0x30, 0x39], Signedness::Signed, 2)?;
let name = CodePage::Cp037.decode(&[0xC8, 0xC5, 0xD3, 0xD3, 0xD6]);
let same: bool = "00012.50".parse::<Decimal>()? == "12.5".parse::<Decimal>()?;
```

Stability: the crate is version 0.1.0 and unpublished. Its surface can change without notice until the first release.

## 2. Command-line tool

The `twinrun` binary exists for the commands below marked built (ADR 0005). The others are planned.

### 2.0 Built today

| Command | Purpose |
| --- | --- |
| `twinrun demo DIR` | Write a synthetic copybook and two record files with five known defects into a new directory. Never overwrites |
| `twinrun layout --copybook FILE` | Print every field with offset, size, occurrences and type |
| `twinrun compare --copybook FILE --legacy FILE --target FILE --key FIELD[,FIELD] --codepage NAME --byte-order big\|little` | Align by key, compare, cluster and report. Options: `--record`, `--source-format`, `--key-order unicode\|ebcdic`, `--tolerance FIELD=AMOUNT`, `--ignore FIELD`, `--select FIELD`, `--output text\|json`, `--examples N`, `--fail-on-limitations` |
| `twinrun version`, `twinrun help` | Version and usage |

Code page and byte order are required: guessing them would change values. Field names accept the dotted qualified form of the copybook reference; a group name applies a rule to every field inside it.

### 2.0.1 Planned

Every operation is available from the command line. All Phase 1 journeys must be completable without the web interface (INT-001).

### 2.1 Commands

From PRD section 13.1.

| Command | Purpose | Phase |
| --- | --- | --- |
| `twinrun project create billing --key-ref kms://prod/twinrun-billing` | Create a project bound to a customer-held key | 1 |
| `twinrun layout add copybooks/*.cpy --codepage CP037` | Register copybooks | 1 |
| `twinrun layout sample ACCTREC --file legacy/ACCT.DAILY --records 5` | Decode sample records to check a layout | 1 |
| `twinrun fixture import --item JOB-BILL01 --date 2026-11-30 --tag month-end --input legacy/in/ --expected legacy/out/` | Import supplied files as a fixture | 1 |
| `twinrun compare --suite billing-nightly --actual target/out/ --rules rules/` | Compare target output with a suite | 1 |
| `twinrun rules preview rules/ --run 4812` | Show how many differences a rule change would suppress | 1 |
| `twinrun clusters list --run 4812 --status open` | List clusters of a run | 1 |
| `twinrun evidence export --run 4812 --out evidence-4812.tar` | Build an evidence pack | 1 |
| `twinrun verify --suite claims-core --target https://claims.test.internal --rules rules/ --policy gates/ci.yaml` | Seed, replay, compare and gate | 2 |
| `twinrun-verify evidence-4812.tar` | Offline, open-source verification of a pack | 1 groundwork, 4 release |

### 2.2 Rules for the tool

| Rule | Reason |
| --- | --- |
| Output for humans goes to standard output; diagnostics go to standard error | Pipelines must be able to separate them |
| Every command that produces a result supports `--format json` with a documented schema | CI and rewrite pipelines consume results (INT-007) |
| Machine output is deterministic: stable key order, stable list order, no timestamps unless requested | Diffable, hashable output |
| No interactive prompts when standard input is not a terminal | CI must never hang |
| No command prints a field value by default. Values appear only in views that honour masking and permissions | Production data is the raw material (PRD section 10.2) |
| Secrets are never accepted as command-line arguments. They are read from the customer's vault by reference | Arguments leak through process listings and shell history (SEC-006) |
| A command that writes never overwrites a fixture, run record or evidence pack | Write-once storage (VLT-003) |
| `verify` refuses to run against an environment that is not registered as non-production | RPL-012 |

### 2.3 Exit codes

GAT-002 requires that a failing run can block a merge. These codes are implemented by `twinrun` (T-281) and are a compatibility contract. A comparison of supplied files always has the uncontrolled-state limitation (SED-007), so a clean run reports `passed with limitations` and exits 0 unless `--fail-on-limitations` is given.

| Code | Meaning | CI should |
| --- | --- | --- |
| 0 | No differences; any limitations are listed in the report | Pass |
| 1 | Unexplained differences, or a policy gate failed | Fail |
| 2 | No differences but limitations, with `--fail-on-limitations` | Fail or warn, by configuration |
| 3 | Invalid input: unreadable file, schema violation, unknown version, bad rule | Fail |
| 4 | Environment or connectivity problem. The verdict is unknown | Fail and retry |
| 5 | Internal error in Twinrun | Fail and report |

A missing verdict is never reported as a pass. Codes 3 to 5 mean "no verdict", which a gate must treat as failure.

## 3. REST API (planned)

The web interface uses only the public API, which has an OpenAPI specification (INT-002).

### 3.1 Surface

From PRD section 13.2.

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

### 3.2 Rules for the API

| Rule | Requirement |
| --- | --- |
| Every request is authenticated. Single sign-on through SAML and OIDC | INT-003 |
| Every request is authorized against a role and a project. An auditor role can read and cannot change any state | ADM-001 |
| A user in one project cannot list or read another project's data | ADM-002 |
| No endpoint modifies a stored fixture or a completed run record | VLT-003 |
| Every state change writes an audit event before the response is sent | EVD-003 |
| Responses that contain field values honour masking. An unmasked view needs a specific permission and is audited | ADM-003 |
| Transport is TLS 1.3 where supported | SEC-001 |
| Request bodies have size limits and uploads are resumable and checksummed | Ingest gateway, PRD section 11.2 |
| The API is versioned in its path or media type. A breaking change needs a new version | Upgrade safety |
| Errors use one documented shape with a stable code. They do not echo input values | [Data handling](security/data-handling.md) |
| List endpoints paginate and return a stable order | Determinism, interface responsiveness target |

## 4. Machine-readable result (planned)

A code-generation agent or a CI job consumes this to repair a module (INT-007). From PRD section 13.3.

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

| Field | Notes |
| --- | --- |
| `status` | Includes a "passed with limitations" state. An unqualified pass is never reported when limitations exist (UXI-008) |
| `result_hash` | Algorithm-prefixed digest. The unit of evidence |
| `clusters[].condition` | From condition mining (TRI-003), a Phase 1 nice-to-have. Absent when not computed |
| `clusters[].hint` | Deterministic analysis such as rounding-mode detection (CMP-009). Not model output. Model explanations are a separate, marked field (TRI-007) |
| `clusters[].examples` | Values are masked as the fixture is. Numeric values are decimal strings, never JSON numbers, so no precision is lost |
| `clusters[].code_links` | Present only when source maps are supplied (TRI-006) |

Rules: numbers that represent decimal data are strings. Lists have a defined order. The schema is versioned and published.

## 5. Agent interface (planned, Phase 4)

An MCP server exposes run results and cluster details to coding agents, read-only (INT-008). An agent can list failing clusters and fetch examples. It cannot change rules, approvals or any other state. This boundary is a security control, not a convenience: the system that wrote the code must not be able to adjust the evidence about it.

## 6. Integrations (planned)

| Integration | Requirement | Phase |
| --- | --- | --- |
| CI status checks for GitHub, GitLab, Jenkins, Azure DevOps | GAT-002 | 1 |
| Git: rules, mappings and policies in the customer's repository, with rule impact preview on pull requests | INT-004 | 1 by priority; listed as nice to have in PRD 15.1 (T-020) |
| Single sign-on with Entra ID, Okta and Ping | INT-003 | 1 by priority; listed as nice to have in PRD 15.1 (T-020) |
| Ticketing: Jira, Azure DevOps, ServiceNow, two-way status | TRI-008, INT-005 | 2 |
| Audit event export to SIEM | INT-006 | 2 |
| Schedulers: Control-M, Autosys, cron, Airflow | INT-010 | 2 |
| Importers for vendor verification results | INT-009 | 4 |
