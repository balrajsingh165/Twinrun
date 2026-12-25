# Architecture

This document describes how Twinrun is built. Section 2 describes what exists. Everything else is the intended design from PRD section 11, refined for engineering. Intended designs are proposals: each becomes a decision only when an ADR in [`adr/`](adr/README.md) records it.

The technology choices in PRD section 11.2 are labelled as assumptions [A] in the PRD and stay assumptions here until decided.

## 1. What the system does

Twinrun answers one question: for the same inputs and the same starting state, did the migrated system produce the same outputs, data changes and outbound messages as the legacy system, under rules the customer has agreed?

Nine pillars deliver the answer (PRD section 7.1):

| Pillar | Purpose | Phase |
| --- | --- | --- |
| Capture | Record inputs, outputs, data changes and outbound messages on the legacy system | 1 (import of files and logs), 2 to 3 (live capture) |
| Vault | Store recordings as immutable, masked, versioned fixtures | 2 |
| Seed | Put the target into the data state the legacy system had | 2 |
| Replay | Drive recorded inputs into the target under a controlled clock | 2 |
| Compare | Evaluate outputs, data changes and messages field by field under explicit rules | 1 |
| Triage | Cluster differences, propose causes, route work, track decisions | 1 |
| Coverage | Show which real behaviour is verified and which is not | 2 |
| Evidence | Produce signed reports and replayable packs | 1 |
| Gate | Turn policy into a pass or fail signal for CI and cutover | 1 (exit codes), 4 (policy) |

## 2. What exists today

| Item | State |
| --- | --- |
| `crates/twinrun-codec` | Built and tested. EBCDIC code pages, packed decimal, zoned decimal, binary in either byte order, exact decimal with tolerance checks. See the [decoder reference](decoder-reference.md) |
| `crates/twinrun-copybook` | Built and tested. Copybook source to a resolved layout: types, offsets, sizes, `REDEFINES`, `OCCURS`. See the [copybook reference](copybook-reference.md) |
| `crates/twinrun-record` | Built and tested. Decoding plans, fixed-length record streaming, typed cells, byte coverage. See the [record reference](record-reference.md) |
| `crates/twinrun-compare` | Built and tested. Streaming merge join by key, typed field comparison, tolerance and ignore rules, control totals. See the [comparison reference](compare-reference.md) |
| `crates/twinrun-triage` | Built and tested. Clusters differences by field and pattern: rounding, sign, decimal point, whitespace, case, blank sides. See the [triage reference](triage-reference.md) |
| Quality gate, source policy checker, code page generator | Built. See [coding standards](coding-standards.md) |
| Everything else in this document | Not built |

```
Twinrun/
  Cargo.toml                 workspace, lint set, build profiles
  rust-toolchain.toml        pinned compiler
  deny.toml                  dependency policy
  crates/
    twinrun-codec/           decoders (built)
      src/
        lib.rs               public surface
        decimal.rs           canonical exact decimal
        digits.rs            checked accumulation, sign nibbles, total lookup
        packed.rs            COMP-3
        zoned.rs             DISPLAY numeric
        binary.rs            COMP, COMP-4, COMP-5 in either byte order
        tolerance.rs         exact difference, absolute and relative tolerance
        wide.rs              256-bit helper for exact alignment
        ebcdic.rs            code page conversion
        ebcdic/tables.rs     generated tables
        error.rs             DecodeError
      examples/throughput.rs measurement probe
    twinrun-copybook/        copybook parser (built)
      src/
        lexer.rs             fixed and free format tokens
        picture.rs           picture string analysis
        entry.rs             entries and clauses
        layout.rs            tree, types, sizes, offsets, lookup
        error.rs             ParseError
      tests/layout.rs        layouts through the public API
    twinrun-record/          record decoding (built)
      src/
        plan.rs              layout to slots, redefinition choice, depending-on guards
        decode.rs            one pass per record into reused cells
        reader.rs            fixed-length streaming
        error.rs             PlanError, RecordError, ReadError
      tests/records.rs       copybook to cells, end to end
      examples/record_throughput.rs
    twinrun-compare/         comparison (built)
      src/
        align.rs             merge join, field comparison, summary
        key.rs               owned keys and their order
        value.rs             borrowed values and equivalence
        totals.rs            control totals
        error.rs             CompareError
      tests/compare.rs       two files in, differences out
    twinrun-triage/          clustering (built)
      src/
        pattern.rs           difference patterns
        cluster.rs           signatures, clusters, examples
      tests/clusters.rs      five defects, five clusters
  tools/
    verify.py                the quality gate
    policy_check.py          no-comment and docstring enforcement
    gen_codepages.py         table generator with pinned inputs
  docs/                      all documentation
  todo.md                    all work
```

## 3. Component view

From PRD section 11.1. Everything inside the middle box runs in the customer's network.

```
            LEGACY SIDE                                  TWINRUN (customer network)                           TARGET SIDE
 +---------------------------+        +------------------------------------------------------+      +-------------------------+
 | Batch files, unloads      |------->| Ingest gateway  -->  Masking  -->  Vault (fixtures)  |      | Migrated services       |
 | Message logs              |        |                                        |             |      | Migrated batch jobs     |
 |                           |        |                                        v             |      | Migrated database       |
 | Capture components (P1+)  |------->| Seeder ------------------------------------------------------>|  (non-production)       |
 |  - HTTP proxy             |        | Replay engine -- drivers (HTTP, MQ, Kafka, batch) ---------->|                         |
 |  - MQ capture             |        | Service virtualizer  <----------------------------------------| outbound calls          |
 |  - CICS capture           |        | Output collector     <----------------------------------------| responses, files, rows  |
 |  - Database change capture|        |        |                                             |      +-------------------------+
 +---------------------------+        |        v                                             |
                                      | Decoder (copybooks, code pages, numeric formats)     |
                                      | Comparison engine (rules)  -->  Difference store     |
                                      | Triage (clustering, condition mining, AI explain)    |
                                      | Coverage  |  Evidence (signing, audit log, reports)  |
                                      | Gate (policy)                                        |
                                      | Control plane: API, web UI, CLI, RBAC, scheduler     |
                                      | Metadata DB (PostgreSQL)  |  Object storage          |
                                      +------------------------------------------------------+
```

## 4. Components

Technology is the PRD's proposal [A] unless the Decision column names an ADR.

| Component | Responsibility | Proposed technology | Decision |
| --- | --- | --- | --- |
| Ingest gateway | Accept files, logs and capture streams. Validate, chunk, checksum | Go service, resumable uploads | Open |
| Masking engine | Apply field rules with keys from the customer key service | Go library, embeddable in capture components | Open |
| Vault | Immutable fixture storage and catalog | Object storage for content, PostgreSQL for catalog | Open |
| Decoder | Parse copybooks, decode EBCDIC and numeric formats into typed columns | Rust library | [ADR 0001](adr/0001-rust-workspace-for-the-deterministic-core.md) |
| Seeder | Load mapped snapshots into the target database | Go, target's bulk-load path | Open |
| Replay engine | Schedule and drive recorded inputs with ordering and clock control | Go, worker pool, per-key queues | Open |
| Drivers | Protocol-specific senders and collectors | Go plug-ins. JVM sidecar only for IBM MQ and JDBC edge cases | Open |
| Service virtualizer | Serve recorded responses for external dependencies | Go | Open |
| Comparison engine | Align, compare, apply rules, emit differences | Rust on Apache Arrow record batches | Rust: ADR 0001. Arrow: open (T-145) |
| Difference store | Queryable store of differences and decoded samples | Parquet queried by DuckDB. ClickHouse for very large programs | Open (T-187) |
| Triage service | Clustering, condition mining, explanations | Clustering built in Rust (`twinrun-triage`); Python proposed for condition mining [A] | Clustering built; rest open |
| Evidence service | Signing, hash-chained audit log, report rendering | Go. Signatures through customer key service | Open |
| Control plane | API, authentication, authorization, scheduling | Go, PostgreSQL | Open (T-018) |
| Web interface | Projects, runs, clusters, rules, coverage, readiness | TypeScript and React | Open |
| Command-line tool | All operations for engineers and CI | Go single binary | Open (T-018) |
| Offline verifier | Independent re-computation of result hashes | Rust, open source | ADR 0001 |

**A point for the founder (T-018).** The PRD splits Phase 1 across Rust, Go, Python and TypeScript while estimating six weeks for one engineer. A single-language Phase 1, with the command-line tool in Rust on top of the comparison library, would remove a foreign-function boundary and three toolchains. That is a change to the PRD's proposal and is not decided here.

## 5. Design decisions from the PRD

These six decisions (PRD section 11.3) shape every component and are treated as fixed.

1. **Columnar, typed intermediate form.** Both sides are decoded into the same typed schema before comparison. Encoding stops being part of the comparison problem, and comparing a fixed-width file with JSON becomes ordinary.
2. **Store outputs, then score.** Target outputs are stored before rules are applied, so a rule change never needs a re-run (CMP-022).
3. **Result hash.** A run's hash is computed from fixture hashes, the rule-set hash, target output hashes and the engine version. It is the unit of evidence.
4. **No model in the verdict path.** Models may propose. Only deterministic code decides.
5. **Capture is optional and layered.** Each capture point is independent, so adoption can start at the edge and move inward.
6. **Boring infrastructure.** PostgreSQL, object storage and containers only. No message broker in Phase 1.

## 6. Phase 1 data flow: Twinrun Compare

Phase 1 needs no component on the mainframe, no replay and no database connection (PRD section 15.1). The customer supplies files from both sides.

```
 copybook (.cpy) --> [tokenize] --> [parse entries] --> [layout arena] --> [offsets]
                                                                              |
 mapping.yaml ---------------------------------------------------------------+--> schema: typed columns + key
                                                                              |
 legacy file  --> [record reader] --> [select layout] --> [decode fields] ----+--> typed batches (legacy)
 target file  --> [record reader | CSV | JSON lines] --> [decode fields] -----+--> typed batches (target)
                                                                              |
                                              +-------------------------------+
                                              v
                    [control totals] --> fast verdict: counts, sums, multiset hash
                                              |
                                              v
                    [align by key] --> matched | missing | extra | duplicate
                                              |
                                              v
        rules.yaml --> [compare fields under rules] --> differences --> [difference store]
                                              |
                                              v
                    [cluster] --> clusters with examples
                                              |
                                              v
                    [run record + result hash + signature + limitations] --> report (PDF, JSON), exit code
```

Stored outputs sit between decode and compare. Re-scoring under new rules starts from them and never touches the target system.

### 6.1 Planned crates

Names and boundaries are a proposal. Each is created by the todo item that needs it.

| Crate | Responsibility | Depends on | Todo |
| --- | --- | --- | --- |
| `twinrun-codec` | Field-level decoding | Nothing | Built; T-103 to T-111 |
| `twinrun-copybook` | Copybook source to resolved layout: fields, types, offsets, lengths | Nothing | Built; T-126, T-128, T-129, T-131 to T-136 open |
| `twinrun-record` | Record readers, layout selection, decoding into typed cells and batches | `twinrun-codec`, `twinrun-copybook` | Built; T-141 to T-150 open |
| `twinrun-rules` | Rule, mapping and policy models, schemas and validation | None of ours | T-160, T-200 to T-205 |
| `twinrun-compare` | Alignment, typed comparison, control totals, differences | `twinrun-record`, later `twinrun-rules` | Built; T-162, T-164, T-165, T-180 to T-188 open |
| `twinrun-evidence` | Hashing, run record, signing, audit chain, evidence pack | None of ours | T-260 to T-266 |
| `twinrun-verify` | Offline verifier binary | `twinrun-compare`, `twinrun-evidence` | T-703, groundwork in T-265 |

Dependencies point one way. `twinrun-codec` depends on nothing, so the code that reads customer bytes has the smallest possible attack and audit surface.

### 6.2 Algorithms and data structures

The complexity column is the design constraint. A change that worsens it needs an ADR.

| Stage | Approach | Time | Memory | Notes |
| --- | --- | --- | --- | --- |
| Tokenize copybook | Single pass over fixed-format lines, honouring indicator and sequence columns | `O(n)` in characters | `O(1)` beyond output | Input size capped |
| Build layout | Level-number stack over a flat arena of nodes addressed by index. No recursion, no reference graph | `O(n)` in entries | `O(n)` | Depth capped |
| Resolve offsets | One pass with an explicit stack. `REDEFINES` reuses an offset. `OCCURS` multiplies with checked arithmetic | `O(n)` | `O(depth)` | Record length capped |
| `OCCURS DEPENDING ON` | Layout keeps the length expression. The reader resolves it per record from an already decoded field | `O(fields)` per record | `O(1)` | Controlling field must precede the table |
| Read records | Streaming fixed-length reads into one reused buffer | `O(bytes)` | `O(record)` | No allocation per record |
| Select layout | Discriminator value to layout through a small sorted table | `O(log k)` per record, k layouts | `O(k)` | CMP-007 |
| Decode fields | Table-driven decoders, narrow integer path first | `O(record length)` | `O(1)` | Built in `twinrun-codec` |
| Control totals | Counts, exact decimal sums and a commutative multiset hash per side | `O(n)`, one pass | `O(fields)` | Answers "identical?" before any alignment (CMP-018) |
| Align, inputs sorted | Streaming merge join on the key, with duplicate runs detected in line | `O(n + m)` | `O(1)` | Verifies sortedness as it goes |
| Align, inputs unsorted | External merge sort with a k-way heap merge, or hash partitioning to disk then in-memory join per partition | `O(n log n)` | Fixed budget | Needed for the 500 GB file target |
| Compare fields | Column by column over aligned batches, rule lookup resolved once per column, not per row | `O(n * fields)` | `O(batch)` | |
| Cluster | Group by a canonical signature (field, difference kind, normalized pattern), emit in sorted order | `O(d)` in differences | `O(clusters)` | Deterministic output order |
| Result hash | Hash tree over sorted component digests | `O(components)` | `O(1)` | Order-independent by construction |
| Audit log | Hash chain: each entry commits to the previous entry's digest | `O(1)` per append | `O(1)` | Deletion breaks the chain (EVD-003) |

### 6.3 Limits as a design tool

Every input-driven size has a named, documented maximum that is checked before memory is sized from it. This is what makes the bounded-loop rule provable and is the first defence against hostile input (see the [threat model](security/threat-model.md)).

| Limit | Exists today | Value |
| --- | --- | --- |
| Packed field length | Yes | 20 bytes |
| Zoned field length | Yes | 38 bytes |
| Decimal scale | Yes | 38 |
| Copybook source size | Yes | 4 MiB |
| Copybook entry count | Yes | 65,536 |
| Nesting depth | Yes, by construction | 49 levels |
| Record length including every `OCCURS` occurrence | Yes | 16 MiB |
| File size, record count per run | No | PRD targets: 500 GB, one billion records |

## 7. Determinism and the result hash

The result hash is what an auditor reproduces (journey E in the PRD). Its design constraints:

- **Inputs.** Fixture digests, rule-set digest, target output digests and engine version. Nothing else. Not time, host, operator or worker count.
- **Canonical bytes.** Anything hashed has exactly one byte form. The serialization is fixed by an ADR before the first run record is written.
- **Order independence.** Component digests are combined in sorted order, so parallel execution cannot change the result.
- **Algorithm agility.** Digests are stored with their algorithm name, as in `sha256:...` in PRD section 13.3, so the algorithm can change without ambiguity.
- **Proof in CI.** Every run executes twice and the hashes must match (T-303).

The rules that keep ordinary code deterministic are in [coding standards](coding-standards.md), section 6.

## 8. Storage

| Data | Store | Properties |
| --- | --- | --- |
| Fixtures and outputs | Customer object storage or a mounted file system | Content-addressed, write-once, encrypted with customer-managed keys (VLT-002, VLT-003, VLT-005, VLT-006) |
| Differences and decoded samples | Parquet files, queried with DuckDB [A] | Columnar, re-scorable without the target |
| Catalog, runs, rules history, approvals, audit log | PostgreSQL | Backed up and restorable with signatures intact (ADM-006) |
| Secrets and keys | The customer's vault and key service only | Twinrun stores references, never material (SEC-002, SEC-006) |

Phase 1 runs on one node with local disk. The same interfaces must work against object storage without change.

## 9. Trust boundaries

Detailed in the [threat model](security/threat-model.md). In summary:

- All recorded data stays inside the customer's network. The default deployment makes no outbound connection (SEC-003).
- Files from the legacy and target sides are untrusted input, even though they come from the customer. They are parsed by memory-safe code with explicit limits.
- Rule files change what counts as a difference, so they are as sensitive as code. They are versioned, attributed and approved (RUL-003, RUL-007, RUL-008).
- Signing keys are held by the customer. Twinrun asks the customer's key service to sign.
- No AI model sits on the verdict path. AI features are off unless the customer configures a model inside their own boundary (PRD section 14).

## 10. Deployment

From PRD sections 10.6 and 11.4.

| Topology | Use | Notes |
| --- | --- | --- |
| Single node | Evaluation, small programs, Phase 1 | One virtual machine, local disk |
| Cluster in customer data centre | Default for banks and government | Kubernetes or OpenShift, air-gap capable |
| Cluster in customer cloud account | Cloud migrations | Runs next to the target environment |
| Hosted by Twinrun | Not offered at launch | Production data makes hosting a hard sell [A] |

Constraints that bind the design now, even though packaging comes later:

- No dependency on any cloud provider's managed service.
- Installable and updatable with no network access.
- Upgrades keep fixtures, rules and signatures valid. Old evidence packs must verify with every new release (T-307).
- Health endpoints, structured logs and OpenTelemetry metrics and traces (PRD section 10.7).

## 11. Non-functional targets

All are targets [T] from PRD section 10.4, not measurements.

| Dimension | Target |
| --- | --- |
| Comparison throughput | 50,000 records per second per worker for 500-byte records with 40 fields |
| Largest single file | 500 GB |
| Largest run | One billion records |
| Replay overhead | Under 5 ms per transaction |
| Re-score after a rule change | Under 2 minutes per 10 million stored differences |
| Interface responsiveness | 95th percentile under 2 seconds for cluster and record views |
| Proxy capture latency | Under 1 ms at the 99th percentile |
| Capture CPU overhead on the legacy system | Under 2% of the captured workload |
| Control plane recovery | Recovery point 15 minutes, recovery time 4 hours |

The only measured figures so far are for decoder primitives, in the [decoder reference](decoder-reference.md), section 9.

## 12. Later phases

Phases 2 to 4 add replay, seeding, live capture and gates (PRD section 15). Two constraints from those phases shape Phase 1 code now:

- **State seeding is the hardest part of the product** (PRD section 9.4, risk R2). The mapping file must serve both seeding and comparison (SED-003), so the Phase 1 mapping model is designed for both.
- **Mainframe-side capture must not start** until the open questions in PRD section 11.5 have answers from a z/OS specialist and a design partner's systems programmers (T-600).

## 13. Open architectural questions

| Question | Tracked by |
| --- | --- |
| Language of the Phase 1 command-line tool and control plane | T-018 |
| Apache Arrow as the in-memory batch format, given the dependency weight | T-145 |
| Parquet and DuckDB as the difference store | T-187 |
| Canonical serialization for hashed records | T-186 |
| Signature scheme and key-service interface | T-261 |
| Whether the comparison engine is open source in full | T-021 |
| How mainframe capture is implemented at all | T-600 |
