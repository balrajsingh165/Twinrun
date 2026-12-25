# Data handling

Production data from systems of record is Twinrun's raw material (PRD section 10.2). This document sets the rules for that data: in the product, in this repository and on the machines of the people and assistants who work on it.

The product rules restate PRD requirements and are not implemented yet, except where marked. The repository rules apply now.

## 1. Data classes

| Class | Examples | Where it may exist |
| --- | --- | --- |
| C1 Customer production data | Account numbers, names, balances, card data, messages, row images, file extracts | Only inside the customer's network, in the Twinrun deployment's stores, masked |
| C2 Customer configuration | Copybooks, schemas, mappings, rules, policies, inventories | The customer's Git repository and deployment. May be confidential. Never in this repository without written permission |
| C3 Verification results | Differences, clusters, run records, evidence packs | The customer's deployment. Contain C1 values, masked |
| C4 Keys and secrets | Signing keys, masking keys, service credentials | The customer's key service and vault only. Twinrun holds references |
| C5 Operational metadata | Counts of runs, records and clusters | The customer's deployment. Leaves only if the customer opts in (PRD section 21) |
| C6 Public and synthetic | Source code, documents, hand-made test bytes, generated test data | Anywhere, including this repository |

Only class C6 is permitted in this repository.

## 2. Rules for this repository

These apply to every commit, issue, pull request, discussion and CI log.

1. **No customer data of any class C1 to C5.** Not in code, tests, fixtures, documents, commit messages, branch names or issue text.
2. **Test data is synthetic.** Hand-written byte literals, or generated from a fixed seed. Never "anonymized" real data: anonymization fails in ways that are hard to see.
3. **A defect found on customer data is reproduced synthetically.** Build the smallest record that triggers the same path. Describe the defect by field type and condition, not by value.
4. **No real names, account numbers or identifiers in examples.** Use obvious placeholders, as the PRD does (`ingrid@example.com`, `INV-0098812/0004`).
5. **No secrets.** See [secure development](secure-development.md), section 8.
6. **No customer names** in the repository until a reference is agreed in writing.
7. **Data file types are ignored by Git** (`.gitignore`: `/data/`, `*.ebcdic`, `*.unload`, `evidence-*.tar` and key formats). This is a safety net, not permission to keep such files in the working tree.

### 2.1 Working with a design partner's files

When the first real pair of files arrives (T-054):

- It arrives under a confidentiality agreement that states where it may be stored and for how long.
- It is processed inside the partner's network where possible. If it must be held elsewhere, it is on an encrypted volume, outside any synced or backed-up folder, outside this repository's directory.
- It is never uploaded to an issue tracker, chat, paste service or AI assistant.
- It is deleted at the agreed time and the deletion is confirmed to the partner in writing.
- Until masking on import exists (T-360), the partner is asked to mask before sending, or accepts the risk in writing.

### 2.2 AI assistants

- Nothing in classes C1 to C5 goes into a prompt, an attachment or a tool call.
- An assistant working in this repository sees only class C6 because that is all the repository holds. Keep it that way.
- Do not point an assistant at a directory that contains customer files.

## 3. Product rules: masking

From PRD section 9.2.

| Rule | Requirement | Priority |
| --- | --- | --- |
| Masking rules are defined against copybook or schema field names and apply to every layout that includes the field | MSK-001 | P0 |
| Tokenization is deterministic within a project, so joins and key matching still work | MSK-002 | P0 |
| Both sides are masked with the same keys, so a field equal before masking is equal after | MSK-005 | P0 |
| A masking policy report lists every field, its rule and its approver, and is part of the evidence pack | MSK-008 | P0 |
| Format-preserving masking for identifiers, dates and check-digit fields | MSK-003 | P1 |
| Masking executes before data leaves the system of origin when capture is installed | MSK-004 | P1 |
| A discovery scan proposes fields likely to hold personal or payment data | MSK-006 | P1 |
| Masking keys are held in the customer's key-management system. Twinrun cannot unmask without a call to it | MSK-007 | P1 |

Design consequences:

- **Masking must not change a verdict.** Equal stays equal and different stays different. A masking scheme that could map two different values to one token would hide differences and is not acceptable for compared fields.
- **Numeric fields under tolerance rules cannot be tokenized** without losing the ability to compare magnitudes. They are either left clear, with that recorded in the policy report, or compared before masking inside the trust boundary. This needs a decision with the first design partner.
- **The masking policy version is recorded in every fixture** so both sides can be shown to match.

## 4. Product rules: keys and encryption

| Rule | Requirement |
| --- | --- |
| All data is encrypted in transit, TLS 1.3 where supported, and at rest | SEC-001 |
| Keys are customer-managed. Revoking a key makes the data unreadable | SEC-002, VLT-006 |
| Run records are signed with a customer-held key | EVD-002 |
| Twinrun stores key references such as `kms://prod/twinrun-billing`, never key material | SEC-002 |
| Service credentials are read from the customer's vault | SEC-006 |
| Data, keys and users are separated per project | ADM-002 |

## 5. Product rules: logs, errors and metrics

A log line is the most common way sensitive data leaves a secure system.

1. **No field value in a log, error message, metric label or trace attribute.** Log identifiers, positions, counts, field names, types and digests.
2. **Decoder errors carry at most one byte or one character** plus a position. This is built: see `DecodeError` in the [decoder reference](../decoder-reference.md). On unmasked data that is still one byte of customer data, which is accepted and recorded as risk E11.
3. **Field names are metadata but can be sensitive.** They do not leave the deployment (PRD section 21).
4. **Record keys are data.** A key such as an account number is logged only in masked form.
5. **Crash and debug output follow the same rules.** No memory dumps or raw buffers in logs.
6. **A test enforces rule 1** before the first service ships (T-327).

Allowed: `record 48213 field BILL-DETAIL.TAX-AMOUNT: byte 0x40 at offset 3 is not a decimal digit`.

Not allowed: `could not parse tax amount "1234.5 " for account 4539...`.

### 5.1 Cluster examples

Cluster examples copy record values out of the comparison. They are handled as class C3 data, held in memory only, and capped per cluster. `Clusterer::with_examples(0)` keeps counts without any record values for results that leave a restricted environment.

## 6. Product rules: access to data

| Rule | Requirement |
| --- | --- |
| Roles: administrator, engineer, test lead, approver, auditor (read-only) | ADM-001 |
| Unmasked views need a specific permission and every one produces an audit entry | ADM-003 |
| Break-glass access has a time limit and a mandatory reason, and expires automatically | ADM-004 |
| Exports respect masking and permissions | UXI-007 |
| Twinrun staff have no standing access to customer data | SEC-002 |

## 7. Product rules: retention and deletion

| Rule | Requirement |
| --- | --- |
| Retention policy per project | VLT-007 |
| Expired fixtures are deleted and the deletion is logged | VLT-007 |
| Legal hold overrides retention. Held fixtures are not deleted | VLT-007 |
| Fixtures are write-once. A correction is a new version with lineage | VLT-003 |

Open design point: write-once storage and deletion on request (for example a data subject's erasure right) pull against each other. The likely resolution is that deleting the masking key mapping for a subject renders their tokens unlinkable while leaving evidence hashes intact. This needs legal review per customer and jurisdiction, as PRD section 10.3 says, and is not decided.

## 8. Product rules: telemetry

From PRD section 21.

- Self-hosted installs send nothing by default.
- Usage statistics are optional and customer-approved: counts of runs, records and clusters. No field names and no data values.
- In-product feedback creates a local file that the customer can choose to send.
- The product has no default external endpoint of any kind.

## 9. Product rules: AI features

From PRD sections 10.2 and 14.

- AI features run against a model hosted inside the customer's boundary. If none is configured they are off and the product remains fully usable.
- Records sent to a model are masked first.
- Prompts and responses are logged, and those logs are class C3 data.
- Expected outputs for synthetic fixtures must come from the legacy system, never from a model.

## 10. Privacy principles the design must support

Twinrun does not certify legal compliance (PRD section 10.3). The design should let a customer meet the principles they are bound by:

| Principle | How the design supports it |
| --- | --- |
| Purpose limitation | Data is recorded for verification of a named project and is isolated per project |
| Minimization | Sampling controls (CAP-012); masking; read-set seeding loads only the rows a transaction read (SED-002); suite minimization (VLT-009) |
| Storage limitation | Retention policies with logged deletion (VLT-007) |
| Integrity and confidentiality | Encryption, customer-managed keys, role-based access, audit |
| Accountability | Masking policy report with approvers (MSK-008); hash-chained audit log (EVD-003) |
| Data residency | Self-hosting; no data sent to Twinrun-operated services |

## 11. If data is found where it should not be

1. Stop. Do not push, forward or copy it further.
2. Tell the repository owner immediately.
3. If it reached a remote, treat it as disclosed. Removing it from history does not undo exposure.
4. If it belongs to a customer or partner, they are told promptly, with what, where and for how long.
5. Record what happened and add a control that would have prevented it.
