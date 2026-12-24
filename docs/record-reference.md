# Record decoding reference: `twinrun-record`

This document describes code that exists today. It covers how a resolved copybook layout is compiled into a decoding plan, how records are read and decoded, and what each result means.

**Review status.** Built on `twinrun-codec` and `twinrun-copybook`, so it inherits their review status: tested against hand-built records, not yet against compiler-produced data (T-107, T-129) or a specialist's review (T-019).

## 1. What it does

```rust
use twinrun_codec::{ByteOrder, CodePage};
use twinrun_copybook::{parse, SourceFormat};
use twinrun_record::{DecodedRecord, FixedRecords, Options, Plan, Scope};

let layout = parse(copybook, SourceFormat::Fixed)?;
let root = layout.roots()[0];
let plan = Plan::new(&layout, Scope::Record(root), &Options::new(CodePage::Cp037, ByteOrder::BigEndian))?;

let mut reader = FixedRecords::new(file, plan.record_length())?;
let mut decoded = DecodedRecord::new();
while let Some(bytes) = reader.next_record()? {
    plan.decode(bytes, &mut decoded)?;
    for (slot, cell) in plan.slots().iter().zip(decoded.cells()) {
        // slot.field, slot.occurrence, *cell
    }
}
```

Three steps:

1. **Plan.** `Plan::new` compiles a layout once: it picks one definition for every `REDEFINES` area, expands every `OCCURS` occurrence into a slot with an absolute offset, chooses a decoder per slot and wires `DEPENDING ON` tables to their controlling field.
2. **Read.** `FixedRecords` streams records of the plan's length from any `std::io::Read` through one reused buffer.
3. **Decode.** `Plan::decode` walks the slots once and writes one cell per slot into a reused `DecodedRecord`.

Requirements served: CAP-001 (import fixed-width files, at library level), CMP-001 (layouts applied to data), CMP-003 (numeric decoding through the layout), CMP-023 (unparsed bytes counted).

## 2. Options: what must never be guessed

| Option | Why it is required |
| --- | --- |
| `code_page` | The bytes of text fields mean different characters in different EBCDIC pages. A wrong page silently changes brackets, currency signs and national characters |
| `byte_order` | z/OS stores binary big-endian; a migrated system on x86 may store `COMP-5` little-endian. The same bytes are different numbers |
| `selected` | Which definition of each `REDEFINES` area to decode. Empty means the original definition everywhere |

There are no defaults for code page and byte order. The caller states them, and they will come from the mapping file (T-160).

## 3. Scope

| Scope | Use | Record length |
| --- | --- | --- |
| `Scope::Record(id)` | A level 01 or 77 record of the layout | That record's extent |
| `Scope::Fragment` | A copybook that starts below level 01, decoded as the record its items form end to end | From the first item to the end of the last |

`Scope::Record` with a field that is not top-level is `NotARecord`. `Scope::Fragment` on a layout whose top-level items are records is `AmbiguousRecord`: name the record instead.

## 4. `REDEFINES`: one definition per area

Decoding every definition of the same bytes would decode text as numbers and numbers as text, producing invalid cells and false differences. The plan therefore decodes each area exactly once:

- By default, the original (redefined) definition.
- When a redefining field is listed in `selected`, that field replaces the original and every other redefinition of the same area.

| Selection | Error |
| --- | --- |
| A field that redefines nothing, or one outside the scope | `InvalidSelection` |
| Two fields that redefine the same area | `ConflictingSelection` |

Choosing the definition per record from a discriminator field (a record type code) is T-142.

## 5. Slots

A slot is one elementary field occurrence at a fixed position.

| Field | Meaning |
| --- | --- |
| `field` | The elementary field |
| `occurrence` | Zero-based indices, outermost table first. Empty outside tables |
| `offset`, `size` | Absolute position and length in the record |
| `decoder` | How the bytes become a value |
| `is_conditional()` | Whether the slot is inside a `DEPENDING ON` table |

Slots are grouped by field in source order, and each field's occurrences follow in row-major order. Grouping by field keeps all values of one column together, which suits the columnar comparison the architecture calls for. Occurrences are enumerated with an odometer, not by recursion, and the total is checked against `MAX_SLOTS` (1,048,576) before any slot is created.

### Decoders

| Layout type | Decoder | Library call |
| --- | --- | --- |
| Alphanumeric, alphabetic, edited | `Text` | `CodePage::decode_into` |
| Display numeric | `Zoned { scale, sign }` | `decode_zoned_signed`, all four sign positions |
| Packed decimal | `Packed { scale }` | `decode_packed` |
| Binary, native binary | `Binary { scale, signedness }` | `decode_binary_ordered` with the plan's byte order |
| National, `COMP-1`, `COMP-2` | `Unparsed` | None. Counted as unparsed |

## 6. `OCCURS DEPENDING ON`

In a fixed-length file a `DEPENDING ON` table always occupies its maximum size, but only the first `count` occurrences hold data; the rest are left over from earlier records or filled with padding. Comparing them would report differences in data that is not part of the record.

The plan resolves the controlling field once, and each record decides presence from it:

| Controlling value | Occurrences below the count | Occurrences at or above it |
| --- | --- | --- |
| A whole number within the table's bounds | Decoded | `Cell::Absent` |
| Negative, fractional, or outside the bounds | `Invalid(CountOutOfRange)` | `Invalid(CountOutOfRange)` |
| Not decodable | `Invalid(CountUnavailable)` | `Invalid(CountUnavailable)` |

Arrangements refused when planning, because presence could not be decided in time:

| Arrangement | Error |
| --- | --- |
| Controlling name not found, or ambiguous | `DependingOnNotFound` |
| Controlling field not elementary numeric | `DependingOnNotNumeric` |
| Controlling field after the table, or not decoded | `DependingOnAfterTable` |
| Controlling field inside a table | `DependingOnInTable` |
| Two `DEPENDING ON` tables enclosing one field | `NestedDependingOn` |

Variable-length files, where a `DEPENDING ON` table also shortens the record, need record framing first (T-141) and per-record lengths (T-126).

## 7. Cells

| Cell | Meaning |
| --- | --- |
| `Number(Decimal)` | Exact, canonical number |
| `Text { start, end }` | Range in the record's text buffer; read it with `DecodedRecord::text(cell)` |
| `Unparsed` | Bytes not decoded; compared byte-wise later (CMP-023) |
| `Absent` | Occurrence beyond the `DEPENDING ON` count |
| `Invalid(CellError)` | The slot could not be decoded: `Decode(DecodeError)`, `CountOutOfRange` or `CountUnavailable` |

A field that fails to decode never stops the record. It becomes an invalid cell, and every other field is still decoded. A legacy rejection or corrupt value is a difference to report (CMP-016), not a reason to discard the record.

`Plan::decode` itself fails only with `LengthMismatch`, when the record is not exactly the plan's length.

## 8. Byte coverage

`Plan::coverage()` reports, counting every possible occurrence:

| Measure | Meaning |
| --- | --- |
| `semantic` | Bytes decoded as text or numbers |
| `unparsed` | Bytes compared only as bytes: national text and floating point |
| `uncovered` | Bytes no slot covers, such as the tail of a shorter selected redefinition |

Unparsed and uncovered bytes are not semantically verified. They feed the limitations section of every report (EVD-009) and field coverage (COV-005).

## 9. Reading records

`FixedRecords::new(source, length)` reads consecutive records of `length` bytes.

| Situation | Result |
| --- | --- |
| A full record | `Ok(Some(bytes))`, valid until the next call |
| End of input exactly at a record boundary | `Ok(None)` |
| End of input partway through a record | `Err(TruncatedRecord { length })`. Never padded, never dropped |
| A short read, as from a pipe | Reading continues until the record is full |
| An interrupted read | Retried, up to 64 times in a row, then `TooManyInterrupts` |
| Any other I/O error | `Err(Io(kind))` |
| `length` of zero | `ZeroLength` when constructing |

Memory use is one record buffer, whatever the file size.

## 10. Performance

Measured, not targeted, on 2026-12-25 with `cargo run --release --locked --example record_throughput -p twinrun-record`, four runs:

| Workload | Result | Hardware |
| --- | --- | --- |
| 500-byte records of 40 fields (20 text, 10 packed, 10 zoned), decode only, one thread | 335,000 to 402,000 records per second; 13 to 16 million fields per second | Intel Core i5-13450HX, Windows 11, Rust 1.100.1, release profile |

How to read these numbers:

- The workload has the record shape of the PRD comparison target: 50,000 records per second per worker for 500-byte records with 40 fields [T].
- They measure decoding from memory only: no file reading, alignment, comparison or storage. The decode step leaves roughly seven times headroom against the target; whether the whole pipeline meets it is unproven until T-305.
- The probe fails if any cell is invalid, so the figure is for correct decoding.
- Steady-state decoding performs no allocation per record: cells and text go into buffers that are reused.

## 11. Errors

None of the errors carries record content.

| Type | Variants |
| --- | --- |
| `PlanError` (with an optional `FieldId`) | `UnknownField`, `NotARecord`, `AmbiguousRecord`, `InvalidSelection`, `ConflictingSelection`, `DependingOnNotFound`, `DependingOnNotNumeric`, `DependingOnAfterTable`, `DependingOnInTable`, `NestedDependingOn`, `TooManySlots`, `Internal` |
| `RecordError` | `LengthMismatch { expected, actual }`, `Internal` |
| `ReadError` | `Io(kind)`, `TruncatedRecord { length }`, `TooManyInterrupts`, `ZeroLength` |
| `CellError` (inside a cell) | `Decode(DecodeError)`, `CountOutOfRange`, `CountUnavailable` |

## 12. Tests

14 tests in `crates/twinrun-record/tests/records.rs`, each naming the requirement it guards: a full account record; nested table expansion and order; `DEPENDING ON` presence, out-of-range and unreadable counts; redefinition selection and coverage; invalid selections; bad fields that do not hide good ones; unparsed counting; byte order and sign positions; wrong record length; scopes; refused `DEPENDING ON` arrangements; streaming with a truncated tail; partial and interrupted reads; buffer reuse without residue.

## 13. Not yet supported

| Item | Todo |
| --- | --- |
| Variable-length records with record descriptor words | T-141 |
| Per-record length for `DEPENDING ON` in variable-length files | T-126 |
| Choosing the `REDEFINES` definition per record from a discriminator | T-142 |
| Typed columnar batches for comparison | T-145 |
| CSV and JSON lines readers | T-143, T-144 |
| Truncation semantics of binary fields | T-111 |
