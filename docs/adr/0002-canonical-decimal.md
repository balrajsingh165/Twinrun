# 0002. Canonical exact decimal as the numeric comparison value

- Status: Accepted
- Date: 2026-12-13
- Requirements: CMP-003, CMP-004, CMP-008, CMP-021
- Todo: T-100, T-108

## Context

Legacy numeric fields are decimal: packed, zoned and scaled binary. Target systems return the same amounts as JSON numbers, database numerics or text. CMP-004 requires that `00012.50` in a legacy file equals `12.5` in a JSON response. CMP-021 requires that the same inputs always yield the same result hash.

Binary floating point cannot represent most decimal fractions exactly. Comparing money through `f64` would create false differences and, worse, false matches.

Records are aligned by business key, and keys are often numeric, so numeric values must be usable as hash-map and sort keys.

## Decision

`twinrun_codec::Decimal` is the single numeric value type used for comparison. It is:

1. **Exact.** A sign, an unsigned 128-bit magnitude and a scale from 0 to 38. The value is `magnitude / 10^scale`.
2. **Canonical.** Trailing fractional zeros are removed on construction and zero is never negative. Each number has exactly one representation.
3. **Structurally comparable.** Because of rule 2, derived equality and hashing are numeric equality and a consistent hash. No custom `Eq` or `Hash` is needed.
4. **Totally ordered** by a comparison that splits each value into whole and fractional parts and aligns only the fractions. It cannot overflow.
5. **Sign-magnitude**, not two's complement, so that division by a non-zero unsigned power of ten can never fault and `i128::MIN` has no special case.

Text parsing accepts plain decimals only. Whitespace, exponents and separators are rejected, because normalizing them is a rule-level choice that must be recorded per field (CMP-011).

## Alternatives considered

| Alternative | Why not |
| --- | --- |
| `f64` | Inexact for decimal fractions. Unacceptable for financial comparison |
| A third-party decimal crate | Adds a dependency to the crate that reads raw customer bytes. The needed operations are few and small enough to own and test exhaustively at their boundaries |
| Keep the declared scale, compare numerically with a custom `Eq` | Equal values would have different bit patterns. A derived `Hash` would then be wrong and a hand-written one is an easy place for a subtle defect |
| Signed `i128` mantissa | Division and remainder need checked operations that can only fail for `MIN / -1`, producing an unreachable error path. Negative zero is avoided, but so it is here |
| Arbitrary-precision integers | COBOL fields hold at most 31 digits, or 18 without extended arithmetic. 38 digits cover every case. Unbounded size brings allocation into the per-field path |

## Consequences

- `==`, `<`, hashing and use as a join key are all correct with derived or simple code.
- The scale a value was written with is not kept. `12.50` and `12.5` are indistinguishable as `Decimal`. A requirement to report formatting differences must use the raw bytes or text, which the comparison engine keeps (CMP-023). Recorded as risk E10.
- A packed negative zero decodes to zero. Reporting negative zero as a byte-level difference is the comparison engine's job.
- Values need at most 38 significant digits and 38 fractional digits. Anything larger is a typed error, never a silent truncation.
- Arithmetic for tolerance rules (difference, absolute and relative bounds) is still to be added, and must stay exact (T-108).

## Verification

- `decimal::tests::equal_numbers_are_structurally_equal` proves the CMP-004 example.
- `decimal::tests::ordering_survives_extreme_values` proves ordering at `u128::MAX` and scale 38.
- `decimal::tests::display_round_trips` proves text output parses back to an equal value.
- Revisit if a customer field is found that exceeds 38 digits.
