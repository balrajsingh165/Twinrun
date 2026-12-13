# Glossary

Terms from PRD section 22, extended with the engineering and product terms used across these documents. Mainframe definitions are general knowledge and have not been reviewed by a z/OS specialist.

## Mainframe and legacy terms

| Term | Meaning |
| --- | --- |
| Abend | Abnormal end of a mainframe program |
| Batch job | A scheduled program that processes files or tables without user interaction |
| CICS | IBM transaction-processing subsystem for online transactions |
| Code page | Mapping between byte values and characters. Mainframes use EBCDIC code pages such as CP037 and CP1047 |
| COMMAREA | Data area passed between CICS programs |
| `COMP`, `COMP-4` | Binary integer storage, big-endian two's complement |
| `COMP-1`, `COMP-2` | Single and double precision floating-point storage |
| `COMP-3` | Packed-decimal numeric storage: two digits per byte with a sign nibble |
| `COMP-5` | Native binary storage, not truncated to picture digits |
| Copybook | COBOL source file that defines a record layout |
| Db2 | IBM relational database |
| Discriminator | A field whose value says which layout a record uses |
| `DISPLAY` | Default COBOL usage: one byte per character or digit |
| EBCDIC | Character encoding family used on IBM mainframes |
| IMS | IBM hierarchical database and transaction manager |
| JCL | Job Control Language, which describes batch jobs on z/OS |
| Julian date | A date written as year and day-of-year, such as `2026347` |
| Low-values | Bytes of `0x00` |
| LPAR | Logical partition of a mainframe |
| MQ | IBM message-queuing middleware |
| Nibble | Four bits: half a byte |
| `OCCURS` | Copybook clause that repeats a field or group |
| `OCCURS DEPENDING ON` | A repeat whose count comes from another field, giving variable-length records |
| Overpunch | A sign stored in the zone of a digit, which makes the last digit look like a letter |
| Packed decimal | See `COMP-3` |
| `PIC`, picture clause | Declares the type, size and decimal position of a COBOL field. `PIC S9(5)V99` is signed with five whole and two fractional digits |
| `REDEFINES` | Copybook clause that gives a second layout to the same bytes |
| Scale | Number of implied fractional digits: the positions after `V` in a picture clause |
| Sign nibble | The four bits that hold the sign of a packed or zoned number |
| Unload | A file exported from a database or keyed dataset |
| VSAM | IBM file access method for keyed and sequential datasets |
| Zone | The high nibble of a byte in zoned decimal |
| Zoned decimal | Numeric storage with one digit per byte |
| z/OS | IBM mainframe operating system |

## Product terms

| Term | Meaning |
| --- | --- |
| Accepted difference | A difference covered by an expected-change rule. Always shown, with its ticket and approver |
| Calendar class | A kind of business day with its own behaviour: daily, month-end, quarter-end, year-end, leap day |
| Cluster | A group of differences believed to share one cause |
| Control totals | Counts, sums and hash totals compared as a fast first pass |
| Coverage | The share of real behaviour that has a passing equivalence run |
| Cutover | The switch of production use from the legacy system to the target |
| Difference | One field of one record whose legacy and target values are not equivalent under the rules |
| Equivalence | The target produces the same outputs, data changes and messages as the legacy system for the same inputs and starting state, under agreed rules |
| Evidence pack | Fixtures or their hashes, rules, outputs, reports and a verifier, sufficient to reproduce a result offline |
| Expected change | An intended difference, declared in a rule and linked to a change ticket |
| Fixture | A stored, immutable recording of inputs, expected results and context |
| Gate | A policy evaluated to pass or fail, for CI or for cutover |
| Inventory | The list of in-scope transaction types, batch jobs, interfaces and files |
| Layout | The parsed structure of a record: fields, types, offsets and lengths |
| Legacy | The system being replaced |
| Limitations | The generated list of what a run did not verify. Present in every report |
| Mapping | Declares how a legacy layout corresponds to a target schema, including the business key |
| Parallel run | Operating legacy and target systems side by side on live work |
| Read set | The data a transaction read while executing |
| Replatform, refactor, reimagine | Migration strategies with increasing amounts of change |
| Replay | Driving recorded inputs into the target under a controlled clock |
| Re-score | Applying a new rule set to stored outputs without running the target again |
| Result hash | A digest of fixture hashes, rule-set hash, target output hashes and engine version. The unit of evidence |
| Rule | A declared statement of what counts as equivalent: ignore, tolerance, normalization, value map, key map, expected change |
| Run | One execution of a comparison or verification, with a complete, signed record |
| Seeding | Putting the target into the data state the legacy system had |
| Shadow comparison | Comparing live target behaviour with a still-running legacy system after cutover |
| Suite | A versioned group of fixtures |
| Target | The migrated system being verified |
| Triage | Clustering, classifying and routing differences |
| Unparsed | Bytes compared only as bytes, not understood semantically. Counted against coverage |
| Vault | Immutable, content-addressed storage for fixtures |
| Verdict path | Every piece of code whose output can change whether a run passes |
| Wave | A group of applications migrated together |

## Engineering terms

| Term | Meaning |
| --- | --- |
| ADR | Architecture decision record: a short document that fixes one design decision and its reasons |
| Arena | A flat vector of nodes that refer to each other by index, used instead of pointers or recursion |
| Bijection | A mapping where every input has exactly one output and the reverse. Each supported code page is one over 256 bytes |
| Canonical form | The single representation chosen for a value, so equal values are byte-identical |
| Content addressing | Identifying stored data by the digest of its bytes |
| Determinism | Same inputs, same outputs, on every machine and every run |
| Docstring | The documentation attached to an item: `///` or `//!` in Rust, a string literal in Python |
| Gate (quality) | `python tools/verify.py`: the checks every change must pass |
| Hash chain | A log where each entry includes the digest of the one before, so removal is detectable |
| Hot path | Code that runs per record or per field |
| Merge join | Aligning two sorted sequences in one pass |
| Narrow path, wide path | The 64-bit and 128-bit accumulation paths in the decoders |
| Power of Ten | The NASA/JPL rules for safety-critical code that the coding standards adapt |
| SBOM | Software bill of materials: the list of components in a build |
| Typed error | An error expressed as an enum variant with data, not a string or a panic |
| UCM | The ICU project's character-mapping file format, the source of the code page tables |

## Labels used in documents

| Label | Meaning |
| --- | --- |
| [E] | Evidence: a claim backed by a source listed in PRD section 23 |
| [A] | Assumption: a belief not yet validated |
| [T] | Target: a design goal, not a measurement |
| P0, P1, P2 | Requirement priority in the PRD |
| `CMP-003` and similar | A requirement ID from the PRD |
| `T-103` and similar | A task ID from `todo.md` |
| R1 to R12, A1 to A7, E1 to E12 | Risks, assumptions and engineering risks in [risks.md](risks.md) |
