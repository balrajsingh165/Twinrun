# Decoder reference: `twinrun-codec`

This document describes code that exists today. It states exactly what the decoder accepts, what it returns and where it stops. Anything not listed as supported is rejected with a typed error.

**Review status.** The semantics below were written from general knowledge of IBM data formats and checked by tests against hand-built values, an independent test encoder and, for three code pages, the CPython codecs. They have not yet been reviewed by a z/OS specialist (T-019) or checked against output of a COBOL compiler (T-107). Treat them as correct for the cases tested and unproven beyond.

## 1. Scope

| Requirement | Supported today | Not yet supported |
| --- | --- | --- |
| CMP-002 EBCDIC code pages | CP037, CP500, CP1047, CP1140, decode and encode | Other pages, double-byte and mixed data |
| CMP-003 numeric storage | Packed decimal (`COMP-3`); zoned decimal with leading or trailing, embedded or separate sign; binary of 2, 4 and 8 bytes in either byte order (`COMP`, `COMP-4`, `COMP-5`) | Floating point `COMP-1`, `COMP-2` (T-104); ASCII overpunch (T-112); strict sign mode (T-106) |
| CMP-004 typed comparison | Exact decimal with numeric equality and ordering |
| CMP-008 numeric tolerance | Exact signed difference; absolute and relative tolerance checks | Dates, strings, bytes (T-149, T-150, T-180) |

The crate has no dependencies, contains no `unsafe` code and never panics on any input.

## 2. Public surface

```rust
pub struct Decimal;
pub const MAX_SCALE: u8 = 38;

pub fn decode_packed(bytes: &[u8], scale: u8) -> Result<Decimal, DecodeError>;
pub const MAX_PACKED_BYTES: usize = 20;

pub fn decode_zoned(bytes: &[u8], scale: u8) -> Result<Decimal, DecodeError>;
pub enum ZonedSign { TrailingEmbedded, LeadingEmbedded, TrailingSeparate, LeadingSeparate }
pub fn decode_zoned_signed(bytes: &[u8], scale: u8, sign: ZonedSign) -> Result<Decimal, DecodeError>;
pub const MAX_ZONED_BYTES: usize = 38;

pub enum Signedness { Signed, Unsigned }
pub enum ByteOrder { BigEndian, LittleEndian }
pub fn decode_binary(bytes: &[u8], signedness: Signedness, scale: u8) -> Result<Decimal, DecodeError>;
pub fn decode_binary_ordered(bytes: &[u8], signedness: Signedness, order: ByteOrder, scale: u8) -> Result<Decimal, DecodeError>;

impl Decimal {
    pub fn difference(self, other: Decimal) -> Result<Decimal, DecodeError>;
    pub fn within_absolute(self, other: Decimal, tolerance: Decimal) -> Result<bool, DecodeError>;
    pub fn within_relative(self, other: Decimal, tolerance: Decimal) -> Result<bool, DecodeError>;
}

pub enum CodePage { Cp037, Cp500, Cp1047, Cp1140 }
pub enum DecodeError { /* see section 7 */ }
```

`scale` is the number of implied fractional digits: the count of digit positions after `V` in the picture clause. `PIC S9(5)V99` has scale 2.

## 3. `Decimal`

An exact signed decimal: a sign, a 128-bit unsigned magnitude and a scale from 0 to 38. The numeric value is `magnitude / 10^scale`, negated when the sign is set.

### 3.1 Canonical form

Every value is stored in exactly one way:

- Trailing fractional zeros are removed. `12.50` is stored as magnitude 125, scale 1.
- Zero is magnitude 0, scale 0, not negative. There is no negative zero.

Consequences:

- `==` is numeric equality. `"00012.50".parse::<Decimal>()` equals `"12.5".parse()`. This is the example in the acceptance criterion of CMP-004.
- `Hash` agrees with `==`, so a `Decimal` can be a join key.
- `scale()` returns the canonical scale, which can be smaller than the scale passed in. The declared scale of a field belongs to its layout, not to its value.
- A packed field holding negative zero (`0x0D`) decodes to zero. Whether negative zero in the raw bytes is itself a reportable difference is a byte-level question for the comparison engine (CMP-023), not a numeric one.

### 3.2 Ordering

`Ord` is numeric. The comparison splits each magnitude into whole and fractional parts, compares the whole parts, then compares the fractions aligned to the larger scale. It never rescales a full magnitude, so it cannot overflow, even for `u128::MAX` at scale 0 against scale 38. Cost is constant.

### 3.3 Text

| Operation | Behaviour |
| --- | --- |
| `to_string()` | Plain decimal, optional leading `-`, no exponent, no grouping. Fractions keep leading zeros: `-0.05` |
| `parse()` | Optional `+` or `-`, digits, optional `.` and digits. Leading zeros allowed. `.5` and `3.` are accepted |
| Rejected with `InvalidText` | Empty text, a sign alone, `.` alone, exponents, separators, whitespace, any non-digit |
| Rejected with `ScaleTooLarge` | More than 38 fractional digits, even if they are zeros |
| Rejected with `Overflow` | A magnitude above `u128::MAX` |

Whitespace is not trimmed. Trimming is a normalization rule that must be chosen and recorded per field (CMP-011).

### 3.4 Limits

| Limit | Value | Reason |
| --- | --- | --- |
| Largest scale | 38 | `10^38` is the largest power of ten in `u128` |
| Largest magnitude | `u128::MAX`, about `3.4 * 10^38` | All 38-digit values fit; some 39-digit values do not |

COBOL numeric fields hold at most 18 digits, or 31 with extended arithmetic, so every COBOL value fits with room to spare.

### 3.5 Difference and tolerance (CMP-008)

| Method | Result | Fails with |
| --- | --- | --- |
| `a.difference(b)` | `a - b` exactly, at the larger of the two scales, canonical | `Overflow` when the result exceeds the 128-bit magnitude |
| `a.within_absolute(b, t)` | `|a - b| <= t` | `NegativeTolerance` when `t < 0`. Otherwise total |
| `a.within_relative(b, t)` | `|a - b| <= t * max(|a|, |b|)`. Symmetric in `a` and `b` | `NegativeTolerance` when `t < 0`; `Overflow` when the exact product exceeds 256 bits |

**Method.** Operands are aligned to a common scale by multiplying each magnitude by a power of ten into a 256-bit integer. A 128-bit magnitude times `10^38` always fits, so alignment is total and nothing is rounded. Relative checks compare `|a - b| * 10^scale(t)` with `magnitude(t) * max(|a|, |b|)`, both as exact 256-bit products, so no division is needed.

**Semantics chosen.** The relative bound uses the larger magnitude of the two values, so swapping legacy and target never changes the answer. Two zeros are within any tolerance, including zero. A tolerance of zero means numeric equality: `12.50` is within zero of `12.5`.

**Limits.** `within_relative` returns `Overflow` rather than guess when the exact comparison needs more than 256 bits. That needs both very large magnitudes and very long fractions, for example a 38-digit integer compared with a value at scale 38. COBOL data stays far inside the range.

**Example.** The acceptance case of CMP-008: with `t = 0.01`, `10.005` against `10` is within tolerance and `10.02` against `10` is not.

## 4. Packed decimal (`COMP-3`)

**Layout.** Each byte holds two 4-bit digits. The low nibble of the last byte is the sign. A field of `n` bytes holds `2n - 1` digits.

**Sign nibble.**

| Nibble | Meaning | Status |
| --- | --- | --- |
| `C` | Positive | Preferred |
| `D` | Negative | Preferred |
| `F` | Unsigned, treated as positive | Preferred |
| `A`, `E` | Positive | Accepted alternate |
| `B` | Negative | Accepted alternate |
| `0` to `9` | Invalid | `InvalidSign` |

All six sign codes are accepted today. A strict mode that reports alternates is planned (T-106), because whether a program produces them depends on compiler options a z/OS specialist must confirm.

**Validation.** Every digit nibble must be 0 to 9, otherwise `InvalidDigit` with the byte offset. Spaces (`0x40`) or low-values in a packed field are reported, not read as zero.

**Limits.** 1 to 20 bytes. 20 bytes carry 39 digits; a value above `u128::MAX` returns `Overflow`.

**Method.** A 256-entry table built at compile time maps each byte to the value of its two digits, or marks it invalid. The decoder folds `total * 100 + pair` per byte. Fields of up to 10 bytes (19 digits) accumulate in `u64`; longer ones in `u128`. All arithmetic is checked.

**Examples.**

| Bytes | Scale | Value |
| --- | --- | --- |
| `12 34 5C` | 2 | `123.45` |
| `12 34 5D` | 2 | `-123.45` |
| `12 34 5F` | 0 | `12345` |
| `00 00 7C` | 5 | `0.00007` |
| `0D` | 0 | `0` |

## 5. Zoned decimal (`DISPLAY` numeric)

**Layout.** One byte per digit. The high nibble (zone) is `F` and the low nibble is the digit, so digits are `0xF0` to `0xF9`. The zone of the last byte carries the sign, using the same six codes as packed decimal.

**Supported.** EBCDIC data with the sign in any of the four positions the `SIGN` clause allows. `decode_zoned` reads the default, trailing embedded. `decode_zoned_signed(bytes, scale, sign)` takes the position explicitly:

| `ZonedSign` | Layout | Example for `-123` |
| --- | --- | --- |
| `TrailingEmbedded` | Sign in the zone of the last digit | `F1 F2 D3` |
| `LeadingEmbedded` | Sign in the zone of the first digit; every other digit has zone `F` | `D1 F2 F3` |
| `TrailingSeparate` | Unsigned digits, then `+` (`0x4E`) or `-` (`0x60`) | `F1 F2 F3 60` |
| `LeadingSeparate` | `+` or `-`, then unsigned digits | `60 F1 F2 F3` |

Each form is copied to a stack buffer, rewritten to the trailing embedded form and decoded once, so every form has the same validation and limits. Error offsets refer to the original field, including the separate sign byte. A separate sign byte does not count towards the 38-digit limit. `+` and `-` have the same byte in all four supported code pages.

**Not supported.** ASCII overpunch as produced by migrated systems that keep display-numeric files (T-112). It fails with `InvalidDigit` or `InvalidSign`; it is never misread.

**Validation.** Every byte except the last must be `0xF0` to `0xF9`. The last byte must have a digit nibble of 0 to 9 and a valid sign zone. A space in a numeric field is `InvalidDigit` or `InvalidSign`.

**Limits.** 1 to 38 bytes. Every accepted value fits, so `Overflow` cannot occur.

**Examples.**

| Bytes | Scale | Value |
| --- | --- | --- |
| `F1 F2 C3` | 0 | `123` |
| `F1 F2 D3` | 0 | `-123` |
| `F1 F2 F3` | 2 | `1.23` |
| `F0 F0 F1 F2 F5 C0` | 2 | `12.5` |

## 6. Binary (`COMP`, `COMP-4`, `COMP-5`)

**Layout.** Two's complement in 2, 4 or 8 bytes. `decode_binary` reads big-endian, which is how z/OS stores `COMP`, `COMP-4` and `COMP-5`. `decode_binary_ordered` takes the byte order explicitly, for files written by migrated systems on little-endian hardware, where native binary (`COMP-5` in Micro Focus and similar runtimes) is least significant byte first. Which order a given target writes is a property of its runtime and must be declared in the mapping, never guessed from the data.

**Signedness** is declared by the caller from the picture clause. The same bytes `FF FE` are `-2` signed and `65534` unsigned.

**Validation.** An empty field returns `EmptyField`. Any other width returns `UnsupportedWidth`. A width that does not match the layout signals a parsing error upstream and is never padded.

**Open question (T-111).** COBOL may truncate a binary field to the decimal digits of its picture, depending on the `TRUNC` compiler option. The decoder returns the full binary value. Whether a value outside the picture range should be flagged is a comparison-level decision that needs specialist input.

**Examples.**

| Bytes | Signedness | Scale | Value |
| --- | --- | --- | --- |
| `00 7B` | Signed | 0 | `123` |
| `FF FE` | Signed | 0 | `-2` |
| `FF FE` | Unsigned | 0 | `65534` |
| `00 00 30 39` | Signed | 2 | `123.45` |
| `80 00 00 00 00 00 00 00` | Signed | 0 | `-9223372036854775808` |
| `7B 00` little-endian | Signed | 0 | `123` |
| `FE FF` little-endian | Signed | 0 | `-2` |

## 7. Errors

`DecodeError` is a small `Copy` enum. It is marked non-exhaustive, so callers must handle unknown variants.

| Variant | Meaning | Carries |
| --- | --- | --- |
| `EmptyField` | No bytes | Nothing |
| `FieldTooLong` | Longer than the encoding supports | Observed length, limit |
| `InvalidDigit` | A digit position is not a decimal digit | Byte offset, the byte |
| `InvalidSign` | The sign position is not a sign code | The byte |
| `ScaleTooLarge` | More than 38 fractional digits requested | The scale |
| `Overflow` | Value above `u128::MAX` | Nothing |
| `UnsupportedWidth` | Binary field not 2, 4 or 8 bytes | Observed length |
| `Unmappable` | Character absent from the code page | The character |
| `InvalidText` | Text is not a decimal number | Nothing |
| `NegativeTolerance` | A tolerance bound is below zero | Nothing |

An error carries at most one byte or one character of the input. It never carries a whole field value. This keeps error output safe to log and to count without leaking record content. See [data handling](security/data-handling.md).

## 8. EBCDIC code pages

### 8.1 Supported pages

| Variant | Name | Use | Mapping file |
| --- | --- | --- | --- |
| `Cp037` | `CP037` | United States, Canada and others | `ibm-37_P100-1995.ucm` |
| `Cp500` | `CP500` | International Latin-1 | `ibm-500_P100-1995.ucm` |
| `Cp1047` | `CP1047` | Latin-1 for open systems, z/OS UNIX | `ibm-1047_P100-1995.ucm` |
| `Cp1140` | `CP1140` | CP037 with the euro sign | `ibm-1140_P100-1997.ucm` |

Each page is a bijection between all 256 byte values and 256 Unicode characters, including control characters. Decoding is therefore total: `decode_byte` cannot fail.

### 8.2 Operations

| Method | Behaviour |
| --- | --- |
| `decode_byte(u8) -> char` | One table load |
| `encode_char(char) -> Option<u8>` | One table load for characters below U+0100; a scan of at most 256 entries for others; `None` if absent |
| `decode_into(&[u8], &mut String)` | Appends to a caller-owned buffer. Use this in record loops |
| `decode(&[u8]) -> String` | Convenience wrapper that allocates |
| `encode(&str) -> Result<Vec<u8>, DecodeError>` | Fails with `Unmappable` on the first absent character. No substitution |
| `name() -> &'static str` | `CP037` and so on, the spelling used in mapping files |
| `CodePage::ALL` | All pages in numeric order |

### 8.3 Characters that differ between pages

Letters, digits and space are in the same position in all four pages. The characters below are not, and are the usual cause of silent corruption when the wrong page is assumed. These values are asserted by tests.

| Character | CP037 | CP500 | CP1047 | CP1140 |
| --- | --- | --- | --- | --- |
| `[` | `0xBA` | `0x4A` | `0xAD` | `0xBA` |
| `]` | `0xBB` | `0x5A` | `0xBD` | `0xBB` |
| Byte `0x9F` decodes to | `¤` (U+00A4) | not asserted | not asserted | `€` (U+20AC) |

The line-control bytes `0x15` and `0x25` map to U+0085 and U+000A as the mapping files define them. Some environments exchange these two. If a customer's data needs the exchanged form, it will be added as a separate, named page, not as a silent option.

### 8.4 Provenance and integrity

The tables in `crates/twinrun-codec/src/ebcdic/tables.rs` are generated, never typed:

1. `tools/gen_codepages.py` reads ICU mapping (`.ucm`) files from the Unicode Consortium's ICU project.
2. Each file is verified against a SHA-256 digest pinned in the script. A changed file stops generation.
3. Each mapping is checked to be a bijection over 256 bytes.
4. CP037, CP500 and CP1140 are compared byte by byte with the CPython codec of the same name. All three agree on all 256 bytes. CPython has no codec for CP1047, so that page rests on the ICU file alone (see [risks](risks.md), E2).
5. The generated file records the source file name and digest in the docstring of each table.
6. Reverse (encode) tables are derived from the forward tables at compile time, so the two directions cannot disagree.
7. A CI job downloads the files at a pinned ICU commit and fails if regenerating would change the committed tables.

| Mapping file | SHA-256 |
| --- | --- |
| `ibm-37_P100-1995.ucm` | `e9ad7c15223a7155c07bd1b3a437a28792882112a0d35e6b0a7eef404322d8ba` |
| `ibm-500_P100-1995.ucm` | `a14579869168fee8e85e0e61e695d4cc61cc5713d1c17cd0ba6a9386e0e72410` |
| `ibm-1047_P100-1995.ucm` | `98ee26f42499be1bbfaeb6ecd69fb08ab305ea49a48b717c9804008537e8edea` |
| `ibm-1140_P100-1997.ucm` | `e57fc29dd0ef28475c86e4c455b7d10ad82c5a6bd12f39b078b29a4e8289cd85` |

Source: `https://github.com/unicode-org/icu`, path `icu4c/source/data/mappings/`, commit `664a72ac0b2d9e2b7682781d339842fce6494fe3`.

To regenerate, download the four files into a directory and run:

```sh
python tools/gen_codepages.py --ucm-dir <directory>
python tools/gen_codepages.py --ucm-dir <directory> --check
```

To add a page: add a `Page` entry with its digest to the script, add the enum variant and table wiring in `ebcdic.rs`, extend the tests, and record the source here.

## 9. Measured throughput

Measured, not targeted. One run of `cargo run --release --locked --example throughput -p twinrun-codec`, repeated twice, on 2026-12-13.

| Workload | Result | Hardware |
| --- | --- | --- |
| Packed decimal, 8-byte fields, one thread | 40 to 43 million fields per second | Intel Core i5-13450HX, Windows 11, Rust 1.100.1, release profile |
| EBCDIC text decode into a reused buffer, one thread | 340 to 377 million bytes per second | Same |

How to read these numbers:

- They cover decoding primitives only. There is no file reading, record splitting, alignment, comparison or storage, so they are an upper bound on what a pipeline built from them can do.
- The PRD target of 50,000 records per second per worker with 40 fields per record [T] needs about 2 million field decodes per second. The primitives leave headroom of roughly twenty times for everything else. That is an indication, not proof that the target will be met.
- The probe is a single-run timer, not a statistical benchmark. A proper harness with recorded baselines is T-109.

## 10. Test coverage of this crate

43 tests, all in the modules they test. Each test docstring names the requirement it guards.

| Module | Tests | What is exhaustive |
| --- | --- | --- |
| `decimal` | 7 | Not exhaustive. Covers canonical form, zero, ordering across signs and scales, extremes, text round trip, malformed text, range errors |
| `packed` | 5 | Every value from 0 to 99,999 with both signs round-trips through an independent encoder |
| `zoned` | 4 | Not exhaustive. Covers reference values, wide path, corrupt input, limits |
| `zoned_sign` | 4 | Not exhaustive. Covers all four sign positions for one value, positive signs, error offsets with a leading sign byte, limits |
| `binary` | 7 | Both byte orders agree on all 65,536 two-byte values, signed and unsigned. Otherwise each supported width, the most negative value of each, scale, and a sample of unsupported widths |
| `tolerance` | 6 | Not exhaustive. Covers the CMP-008 acceptance example, zero tolerance, relative bounds, signed differences, extreme scales, negative tolerance |
| `wide` | 3 | Not exhaustive. Covers the widening product at its extremes, overflow refusal, borrow across words |
| `ebcdic` | 5 | All 256 bytes of all four pages round-trip |
| `digits` | 2 | All 16 sign nibbles |

Not yet done: property-based tests over random widths and values, fuzzing (T-110) and comparison with COBOL compiler output (T-107).
