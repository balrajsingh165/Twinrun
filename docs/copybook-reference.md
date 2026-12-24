# Copybook reference: `twinrun-copybook`

This document describes code that exists today. It is the published list of the copybook subset Twinrun supports (T-130, risk R10). Anything not listed as supported is rejected with a line-numbered error. The parser never skips a construct that could change an offset.

**Review status.** Written from general knowledge of IBM Enterprise COBOL data division rules. Tested against hand-computed layouts, not yet against a public copybook corpus or compiler listings (T-129), and not yet reviewed by a z/OS specialist (T-019). Treat the layouts as correct for the cases tested and unproven beyond.

## 1. What it does

```rust
use twinrun_copybook::{parse, SourceFormat};

let layout = parse(source, SourceFormat::Fixed)?;
let balance = layout.find("ACCT-REC.ACCT-BAL")?;
let field = layout.field(balance).unwrap();
// field.offset, field.size, field.extent, field.kind
```

`parse` turns copybook source into a `Layout`: every field with its name, level, type, absolute byte offset, size of one occurrence and extent across all occurrences. It covers PRD requirement CMP-001 at layout level. Reading records with the layout is the next crate (T-140 onward).

The crate has no dependencies, no `unsafe` code, no recursion and never panics.

## 2. Source formats

| Format | Rules |
| --- | --- |
| `SourceFormat::Fixed` | Columns 1 to 6 are ignored. Column 7 is the indicator. Columns 8 to 72 hold program text. Columns 73 to 80 are ignored. Columns are counted in characters |
| `SourceFormat::Free` | The whole line is program text |

Indicator column, fixed format only:

| Indicator | Meaning | Handling |
| --- | --- | --- |
| space | Normal line | Read |
| `*` or `/` | Comment or page eject | Skipped |
| `D` or `d` | Debugging line | Skipped, as when the compiler's debugging mode is off |
| `-` | Continuation | **Rejected** with `ContinuationUnsupported` (T-131) |
| anything else | Not valid | Rejected with `InvalidIndicator` |

In both formats, `*>` starts a comment that runs to the end of the line, except inside a literal. Commas and semicolons between words are separators. A period ends an entry only when it is followed by a space or the end of the line, so `PIC ZZ9.99.` reads as the picture `ZZ9.99` and then the end of the entry.

## 3. Entries

| Level | Supported | Notes |
| --- | --- | --- |
| 01 | Yes | Starts a record. Several records may share a copybook; each starts at offset 0 |
| 02 to 49 | Yes | Subordinate items. Siblings must share a level number |
| 77 | Yes | Independent elementary item, starting at offset 0, with no subordinates |
| 88 | Skipped | Condition names take no storage |
| 66 | **No** | `RENAMES` is rejected with `UnsupportedClause` (T-132) |

A copybook may start below level 01, as copybooks included under a record in the program usually do. Its top-level items are laid out end to end from offset 0, as siblings under the record that the including program declares. Once a level 01 or 77 entry has appeared, a later entry that has no enclosing group is an error.

A name is optional. `FILLER` and an unnamed entry both have no name and still take storage. Names are stored in upper case; lookups ignore case.

## 4. Clauses

| Clause | Supported | Effect on the layout |
| --- | --- | --- |
| `PIC` / `PICTURE [IS]` | Yes | Type and length. See section 5 |
| `USAGE [IS]` and bare usage words | Yes, except as listed in section 6 | Storage format. A group's usage applies to its items unless an item declares its own |
| `SIGN [IS] LEADING \| TRAILING [SEPARATE [CHARACTER]]`, or bare `LEADING` / `TRAILING` | Yes | Sign position of a signed display numeric item. `SEPARATE` adds one byte |
| `OCCURS n [TIMES]` | Yes | Repeats the item `n` times. Not allowed at level 01 or 77 |
| `OCCURS m TO n [TIMES] DEPENDING [ON] name` | Layout only | Storage is reserved for `n`. The controlling field's name is kept. Per-record lengths are not resolved yet (T-126) |
| `ASCENDING` / `DESCENDING [KEY] [IS]`, `INDEXED [BY]` | Yes | Skipped; they take no storage |
| `REDEFINES name` | Yes | The item starts where the named item starts. See section 7 |
| `VALUE` / `VALUES [IS \| ARE]` | Yes | Skipped; values take no storage |
| `JUSTIFIED` / `JUST [RIGHT]` | Yes | Skipped |
| `BLANK [WHEN] ZERO` | Yes | Skipped |
| `GLOBAL`, `EXTERNAL` | Yes | Skipped |
| `SYNC` / `SYNCHRONIZED` | **No** | Rejected. Alignment would insert slack bytes the parser does not compute (T-136) |
| `RENAMES` | **No** | Rejected (T-132) |

Each storage clause may appear at most once per entry. A repeat is `DuplicateClause`.

## 5. Picture strings

| Category | Symbols | Example | Length |
| --- | --- | --- | --- |
| Numeric | `9`, optional leading `S`, at most one `V` | `S9(11)V99` | Digits; scale is the digits after `V` |
| Alphanumeric | `X`, possibly mixed with `A` and `9` | `X(30)` | Characters |
| Alphabetic | `A` only | `A(5)` | Characters |
| Edited | `Z`, `*`, `+`, `-`, `$`, `,`, `.`, `B`, `0`, `/`, `CR`, `DB` with digits or characters | `ZZ,ZZ9.99CR` | Character positions; `CR` and `DB` count two; `V` counts none |
| National | `N` only, or `G` only | `N(10)` | Characters, two bytes each |

Repeat counts `(n)` are expanded arithmetically: `X(1000000)` costs no more to parse than `X(1)`. Symbols and keywords are case-insensitive.

| Rejected | Error |
| --- | --- |
| Empty string, unknown symbol, `S` not first, two `S` or two `V`, `S` or `V` with text symbols, `S` in an edited picture, `(0)`, unclosed or non-numeric repeat | `InvalidPicture` |
| A numeric picture with no digits or more than 38 | `DigitsOutOfRange` |
| `P` (decimal scaling positions) and `E` (floating-point display) | `UnsupportedPicture` (T-133 for `P`) |

## 6. Usage and storage size

| Usage | Words | Size |
| --- | --- | --- |
| Display numeric | `DISPLAY` or none | One byte per digit, plus one for a separate sign |
| Packed decimal | `COMP-3`, `COMPUTATIONAL-3`, `PACKED-DECIMAL` | `digits / 2 + 1` bytes |
| Binary | `COMP`, `COMPUTATIONAL`, `COMP-4`, `COMPUTATIONAL-4`, `BINARY` | 2 bytes for 1 to 4 digits, 4 for 5 to 9, 8 for 10 to 18 |
| Native binary | `COMP-5`, `COMPUTATIONAL-5` | As binary |
| Single float | `COMP-1`, `COMPUTATIONAL-1` | 4 bytes; no picture allowed |
| Double float | `COMP-2`, `COMPUTATIONAL-2` | 8 bytes; no picture allowed |
| National | `NATIONAL` | 2 bytes per character, with a `PIC N` or `PIC G` picture |
| Text | Display with `X`, `A` or edited picture | One byte per character position |

Rejected with `UnsupportedClause`: `INDEX`, `POINTER`, `POINTER-32`, `PROCEDURE-POINTER`, `FUNCTION-POINTER`, `DISPLAY-1`, `COMP-6`, `COMP-X`, and numeric items with `USAGE NATIONAL`. Their size depends on the compiler, the addressing mode or the vendor, and a wrong size would shift every later offset.

Rejected with `UsageConflict`: a group with a picture or sign clause; packed or binary usage on a non-numeric picture; a float with a picture; a sign clause on an unsigned item or on a non-display item. Rejected with `MissingPicture`: an elementary item with no picture whose usage needs one. Rejected with `DigitsOutOfRange`: binary items with more than 18 digits.

Byte order is not part of the layout. z/OS stores every binary usage big-endian; a migrated target may store `COMP-5` little-endian. The mapping declares which, and `twinrun_codec::decode_binary_ordered` reads it.

## 7. `REDEFINES`

- The redefining item must name the latest preceding sibling at the same level that does not itself redefine another item. Several items may redefine the same one in a row. Anything else is `InvalidRedefines`.
- The redefining item starts at the offset of its target.
- Below level 01, a redefining item may not be larger than its target, because it would overlap the next sibling. At level 01 it may be larger.
- A group's size covers the largest of an item and its redefinitions.

## 8. Layout rules

- Items are laid out in source order with no gaps. There is no alignment padding, because `SYNCHRONIZED` is not supported.
- A table's `offset` is that of its first occurrence. `size` is one occurrence; `extent` is `size` times the maximum count. The offset of occurrence `i` (from zero) is `offset + i * size`.
- A record's length is the `extent` of its level 01 or 77 field.

## 9. Limits

Every input-driven size is checked against a named limit before any memory is sized from it.

| Limit | Value | Error |
| --- | --- | --- |
| `MAX_SOURCE_BYTES` | 4 MiB of source text | `SourceTooLarge` |
| `MAX_ENTRIES` | 65,536 entries | `TooManyEntries` |
| `MAX_DIGITS` | 38 digits in a numeric picture | `DigitsOutOfRange` |
| Binary digits | 18 | `DigitsOutOfRange` |
| `MAX_RECORD_BYTES` | 16 MiB per record, counting every occurrence of every table | `RecordTooLarge` |
| Nesting depth | 49 levels, the COBOL maximum, by construction | Not reachable |

## 10. Errors

`ParseError` carries a one-based line number and a `ParseErrorKind`. It never carries copybook text, so it is safe to log even when copybooks are confidential. `Display` prints `line N: description`. Line 0 means the error concerns the whole source.

| Kind | Meaning |
| --- | --- |
| `SourceTooLarge` | Source exceeds `MAX_SOURCE_BYTES` |
| `TooManyEntries` | More than `MAX_ENTRIES` entries |
| `InvalidIndicator` | Unknown character in the fixed-format indicator column |
| `ContinuationUnsupported` | A continuation line |
| `UnterminatedLiteral` | A literal not closed on its line |
| `InvalidLevel` | An entry does not start with a valid level number |
| `InconsistentLevel` | A level number matches no enclosing or sibling level |
| `UnexpectedToken` | A token that cannot start a clause |
| `MissingOperand` | A clause without its operand |
| `DuplicateClause` | A clause given twice in one entry |
| `MissingPeriod` | The source ends inside an entry |
| `InvalidPicture` | A malformed picture string |
| `UnsupportedPicture` | `P` or `E` in a picture |
| `DigitsOutOfRange` | No digits, more than 38, or more than 18 for binary |
| `UnsupportedClause` | `SYNC`, `RENAMES`, level 66 or an unsupported usage |
| `MissingPicture` | An elementary item with no picture where one is needed |
| `UsageConflict` | Picture, usage and sign do not combine |
| `InvalidOccurs` | Bad bounds, `TO` without `DEPENDING ON` or the reverse, or `OCCURS` at level 01 or 77 |
| `InvalidRedefines` | Target is not the preceding sibling area, or a lower-level redefinition is larger than its target |
| `RecordTooLarge` | A record exceeds `MAX_RECORD_BYTES` |
| `Internal` | A broken internal invariant. A defect in the parser; please report it |

## 11. Field lookup

`Layout::find("BILL-DETAIL.TAX-AMOUNT")` returns the single field whose name is the last segment and whose ancestors include the earlier segments in order, innermost last. Levels may be skipped, as with COBOL `OF` qualification. More than one match is `LookupError::Ambiguous`; none is `LookupError::NotFound`. The dotted form is the one used in rule and mapping files ([data formats](data-formats.md)).

`Layout::qualified_name(id)` returns the full dotted path from the record down, with unnamed fields shown as `FILLER`.

## 12. How it works

Four passes, each linear in the number of entries and none recursive.

| Pass | Method | Cost |
| --- | --- | --- |
| Tokenize | One scan over each line. Tokens borrow from the source, so no text is copied | `O(n)` in characters |
| Entries | Split at separator periods; parse clauses with a cursor that advances on every read | `O(t)` in tokens |
| Tree | A stack of open groups, closed when a level number at the same or a higher level arrives. Fields live in one vector and refer to each other by index | `O(e * d)`, d at most 49 |
| Types | Source order, so a group's usage is known before its items are typed | `O(e)` |
| Sizes | Reverse source order: every child has a larger index than its parent, so children are sized first | `O(e)` |
| Offsets | Source order: a group's offset is known before its children are placed | `O(e)` |

All size arithmetic is checked and capped at `MAX_RECORD_BYTES`.

## 13. Tests

32 tests. Each test docstring names the requirement it guards.

| Area | Tests | Covers |
| --- | --- | --- |
| Lexer | 6 | Picture periods against separator periods; fixed-format columns, comments and debug lines; literals with spaces, periods and doubled quotes; inline comments; continuation, open literal and indicator errors; short and non-ASCII lines |
| Pictures | 6 | Numeric, text, edited and national categories; malformed and unsupported pictures; digit bounds |
| Entries | 6 | Storage clauses, `FILLER`, `OCCURS` forms, storage-neutral clauses, unsupported constructs, 15 malformed entries |
| Layout | 14 | A full account record; types; `REDEFINES` with nested `OCCURS`; sizes for every usage; inherited usage; `DEPENDING ON`; several records; fragments below level 01; qualified lookup; 49-level nesting; 16 structural and type errors; the entry limit; determinism |

Not yet done: a public copybook corpus, comparison with compiler listings (T-129), and a fuzz target (T-129, T-301).

## 14. Not yet supported

| Construct | Todo |
| --- | --- |
| Continuation lines | T-131 |
| Level 66 `RENAMES` | T-132 |
| `P` scaling positions in pictures | T-133 |
| `SYNCHRONIZED` slack bytes | T-136 |
| Per-record resolution of `OCCURS DEPENDING ON` | T-126 |
| `COPY` and `REPLACE` statements inside a copybook | Not planned until a design partner needs it |
