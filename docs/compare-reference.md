# Comparison reference: `twinrun-compare`

This document describes code that exists today: aligning legacy and target records by business key, comparing them field by field, and computing control totals. It is the library core of Twinrun Compare. Rules files, clustering, the run record and reports are built on top of it later.

## 1. What it does

```rust
use twinrun_compare::{Comparison, ControlTotals};
use twinrun_record::DecodingReader;

let comparison = Comparison::new(&plan, vec![key_slot])?
    .with_tolerance(amount_slot, "0.01".parse()?)?
    .ignoring(timestamp_slot)?;

let legacy = DecodingReader::new(legacy_file, &plan)?;
let target = DecodingReader::new(target_file, &plan)?;
let summary = comparison.run(legacy, target, |difference| {
    // difference.kind, .legacy_record, .target_record, .key, .slot, .legacy, .target
})?;
```

Both inputs are decoded with the same plan: the same layout, code page and byte order. Comparing a fixed-width legacy file with a JSON target through a mapping is T-165.

Requirements served: CMP-004 (typed comparison), CMP-005 (alignment and counts), CMP-008 (tolerance), CMP-014 (row differences by key), CMP-016 (one-sided failures are differences), CMP-018 (control totals), CMP-021 (determinism), CMP-023 (byte-wise comparison of unparsed fields).

## 2. Alignment: streaming merge join

Records are paired by business key with a merge join over two inputs sorted by key.

| Property | Value |
| --- | --- |
| Time | `O(n + m)`: each input is read once |
| Memory | Constant: one decoded record and two keys per side, reused for every record |
| Output order | Differences are reported in input order |

At each step the current keys are compared:

| Keys | Outcome |
| --- | --- |
| Legacy key lower | `Missing`: the legacy record has no target counterpart. Legacy advances |
| Target key lower | `Extra`: the target record has no legacy counterpart. Target advances |
| Equal | The records are compared field by field. Both advance |

Every record of each input is accounted for in exactly one of: matched, missing or extra, duplicate, invalid key.

### Order and duplicates

Each side remembers its previous key, so order is checked on every record, not assumed:

| Situation | Handling |
| --- | --- |
| A key lower than the previous key on the same side | The run stops with `Unsorted { side, record }`. A merge join over unsorted input would pair records wrongly, so no result is better than a wrong one |
| A key equal to the previous key | `DuplicateKey(side)`. The record is reported and skipped, never paired arbitrarily |
| A key that cannot be decoded | `InvalidKey(side)`. The record is reported and skipped; order checking continues from the last good key |

**Key order.** Numbers order numerically and sort before text; composite keys compare left to right. Text orders according to `with_key_order`:

| `KeyOrder` | Text sorts by | Use for |
| --- | --- | --- |
| `Unicode` (default) | Unicode scalar value, the same as ASCII byte order for ASCII text | Files sorted on ASCII or Unicode platforms |
| `Collating(code_page)` | The byte each character has in that EBCDIC code page | Files sorted on z/OS, where lower case sorts before upper case and letters before digits |

Both inputs of a merge join must be sorted in the same order. If the legacy file was sorted on z/OS and the target file on an ASCII platform, their orders differ and the run stops with `Unsorted`: such inputs need alignment of unsorted data (T-162). Characters a collating page lacks sort after all characters it has, by scalar value, so the order stays total and deterministic.

### Keys

`Comparison::new(plan, key)` takes slot indices in key order. A key slot must exist, appear once, sit outside any `DEPENDING ON` table and not be unparsed. Otherwise the result is `InvalidKeySlot`; an empty key is `EmptyKey`.

## 3. Field comparison

For each matched pair, every slot that is neither a key nor ignored is compared:

| Legacy | Target | Equivalent when | Otherwise |
| --- | --- | --- | --- |
| Number | Number | Equal exactly, or within the slot's absolute tolerance | `Field(Value)` |
| Text | Text | Identical text, padding included | `Field(Value)` |
| Bytes (unparsed) | Bytes | Identical bytes | `Field(Value)` |
| Absent | Absent | Always | |
| Absent | anything else, or the reverse | Never | `Field(Presence)` |
| Invalid | Invalid | The same decoding failure on both sides | `Field(Invalid)` |
| Invalid | a valid value, or the reverse | Never | `Field(Invalid)` |

Notes:

- **Exact by default.** `825.13` against `825.12` is a difference unless a tolerance says otherwise. Equality is numeric: `12.50` equals `12.5`.
- **Text is compared as decoded,** including trailing spaces. Normalization options (trim, case, nulls against spaces) are rules for T-150.
- **Identical failures** on both sides count as equivalent, because both systems hold the same bad data. They are counted in `Summary::invalid_on_both` because they are not semantically verified and belong in the limitations section.
- **A one-sided failure is a difference.** A legacy value the target cannot reproduce, or the reverse, is exactly what CMP-016 asks to see.

### Rules available today

| Builder | Effect | Refused when |
| --- | --- | --- |
| `with_tolerance(slot, t)` | Numbers at `slot` may differ by at most `t` | `t < 0` (`NegativeTolerance`); a key, non-numeric or unknown slot (`InvalidSlot`) |
| `ignoring(slot)` | `slot` is not compared | A key or unknown slot (`InvalidSlot`) |

These are the hooks the YAML rule language (T-200, T-201) will drive. Every ignored slot must be reported as not verified, which the run record will do (EVD-009).

## 4. Differences

The sink receives one `Difference` per finding, borrowed for the duration of the call:

| Field | Meaning |
| --- | --- |
| `kind` | `Missing`, `Extra`, `DuplicateKey(side)`, `InvalidKey(side)` or `Field(mismatch)` |
| `legacy_record`, `target_record` | One-based record positions in each input, where they apply |
| `key` | The key involved; empty for an invalid key. `key.values()` yields its components |
| `slot` | The slot that differs, for field-level differences |
| `legacy`, `target` | Both values, for field-level differences |

Nothing is copied to report a difference: values borrow from the records being compared.

## 5. Summary

`run` returns a `Summary` with: records read on each side; matched pairs; matched pairs that differ; missing; extra; duplicates per side; invalid keys per side; field differences; slots invalid identically on both sides.

## 6. Control totals

`ControlTotals` accumulates, in one pass and fixed memory, per input:

| Total | Detail |
| --- | --- |
| Record count | |
| Exact sum per numeric slot | Decimal addition, never rounded. Overflow is an error, `SumOverflow { slot }` |
| Undecodable numeric cells | Counted separately so they cannot hide in a sum |
| Record hash | FNV-1a over each record's bytes, mixed, then summed with wrapping addition. The sum does not depend on record order |

`a.compare(&b)` returns which totals differ. **Any difference proves the inputs differ. Equal totals do not prove they are equal:** the hash is 64 bits and not cryptographic, and sums can coincide. Control totals are the fast first pass of CMP-018, never a verdict on their own.

## 7. Errors

Every error means no verdict. A gate must treat it as failure.

| Error | Meaning |
| --- | --- |
| `EmptyKey`, `InvalidKeySlot { slot }` | The key is unusable |
| `InvalidSlot { slot }`, `NegativeTolerance` | A rule is unusable |
| `PlanMismatch { side }` | A record was decoded with a different plan |
| `Stream { side, error }` | An input could not be read, or a record had the wrong length |
| `Unsorted { side, record }` | An input is out of key order |
| `SumOverflow { slot }` | A control sum left the decimal range |

Error text carries sides, slots and positions, never values.

## 8. Determinism

The same inputs and configuration always produce the same differences in the same order. Nothing in the comparison depends on time, hash-map order, thread scheduling or locale. `comparison_is_deterministic` runs every comparison twice and requires identical output. The result hash that will seal a run is T-186.

## 9. Tests

16 tests in `crates/twinrun-compare/tests/compare.rs`, each naming the requirement it guards. They include both properties PRD section 18 requires of the comparison engine:

| Property | Test |
| --- | --- |
| A dataset compared with itself yields zero differences | `identical_inputs_have_no_differences`: 500 generated records |
| Every injected mutation is found, at the right record and field | `every_injected_mutation_is_found`: 30 single-byte mutations across the name, amount and timestamp fields |

The others cover missing and extra records, field differences with both values, tolerance, ignored fields, duplicate and invalid keys, unsorted input, one-sided and two-sided decoding failures, byte-wise comparison, `DEPENDING ON` presence, composite keys, EBCDIC collating order, configuration errors and control totals. Generated data comes from a fixed-seed generator, so every run is identical.

## 10. Not yet supported

| Item | Todo |
| --- | --- |
| Unsorted inputs, or inputs sorted in different orders | T-162 |
| Order-insensitive comparison without a key | T-164 |
| Cross-format comparison through a mapping | T-165 |
| Dates and string normalization | T-149, T-150, T-180 |
| Relative tolerance and rules from YAML files | T-181, T-200, T-201 |
| Result hash and stored differences for re-scoring | T-186, T-187, T-188 |
| Clustering of differences | T-240 |
