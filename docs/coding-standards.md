# Coding standards

Twinrun tells banks and regulators whether a rewritten system of record behaves like the original. A verifier that is wrong is worse than none (PRD section 18, risk R7). These standards exist so that the code can be read, reasoned about and trusted by people who did not write it.

The rules are adapted from the NASA/JPL "Power of Ten" rules for safety-critical code (Gerard Holzmann, 2006). That set was written for C. This document restates each rule for Rust and for a data-processing product, and says plainly where the adaptation differs from the original. It is an internal standard. It does not claim certification against any NASA, JPL or other external standard.

Almost every rule here is enforced by a machine. The last column of each table says which one. A rule that only a reviewer can check is marked **Review**.

## 1. The gate

One command decides whether a change is acceptable:

```sh
python tools/verify.py
```

| Step | Command | Fails when |
| --- | --- | --- |
| Rust format | `cargo fmt --all --check` | Any file differs from `rustfmt` output |
| Rust lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` | Any warning from the lint set in `Cargo.toml` |
| Rust test | `cargo test --workspace --locked` | Any test fails |
| Rust docs | `cargo doc --workspace --no-deps --locked` with `-D warnings` | Any broken or missing documentation |
| Dependency policy | `cargo deny check` | A known vulnerability, a disallowed licence, a duplicate version or an unknown source |
| Python format | `ruff format --check tools` | Any tool file is unformatted |
| Python lint | `ruff check tools` | Any finding from the rule set in `ruff.toml` |
| Source policy | `python tools/policy_check.py` | A comment, or a missing or wrongly sized docstring |
| Tool tests | `python -m unittest discover -s tools` | Any tool test fails |

CI runs the same script on Linux and Windows. There is no second, different set of checks to drift out of step.

## 2. The ten rules

| # | Original rule | Twinrun rule | Enforced by |
| --- | --- | --- | --- |
| 1 | Simple control flow. No `goto`, no recursion | No recursion, direct or indirect. Walk trees and nested structures with an explicit stack. No `loop` without a reachable exit | `clippy::infinite_loop`, rustc `unconditional_recursion`. Indirect recursion: **Review** |
| 2 | Every loop has a fixed upper bound | Every loop is bounded by the length of an input that has already been size-checked, or by a named constant. State the bound in the docstring when it is not obvious | **Review**, plus limit constants such as `MAX_PACKED_BYTES` |
| 3 | No dynamic allocation after initialization | Adapted. A data tool must allocate, so the rule is: no allocation per record or per field on a hot path. Allocate buffers once per file or batch and reuse them. Every input-driven allocation has an explicit size limit | **Review**, benchmarks (T-109) |
| 4 | No function longer than one printed page | A function is at most 60 lines, has at most 5 parameters and a cognitive complexity of at most 10 | `clippy::too_many_lines`, `too_many_arguments`, `cognitive_complexity` with thresholds in `clippy.toml` |
| 5 | At least two assertions per function | Adapted. Rust's type system carries most invariants. The rule is: validate every external input at the boundary and return a typed error; state internal invariants with `debug_assert!`; prove compile-time facts with `const` assertions | **Review**. See section 5 |
| 6 | Declare data at the smallest scope | No global mutable state. `static` is for immutable tables only. Bind variables where they are first used. Keep items private unless a caller outside the module needs them | `unsafe_code = "forbid"` rules out `static mut`; `unreachable_pub` |
| 7 | Check every return value and every parameter | Every `Result` and `Option` is handled. Nothing is discarded silently. Parameters from outside the crate are validated before use | `unused_must_use`, `let_underscore_drop`, `clippy::unwrap_used`, `expect_used` |
| 8 | Limit the preprocessor | No procedural macros of our own. Declarative macros only when a function or generic cannot express the code, with an ADR. Conditional compilation is limited to `#[cfg(test)]` and target facts | **Review** |
| 9 | Restrict pointers. No function pointers | No `unsafe`, so no raw pointers. Prefer generics to trait objects on hot paths. Index-based arenas instead of reference graphs | `unsafe_code = "forbid"` |
| 10 | Compile with all warnings on and use static analysis | Zero warnings from `rustc`, `clippy` (`all`, `pedantic`, `cargo` and a restriction set), `rustdoc`, `ruff` and `cargo deny` | The gate |

## 3. Comments and docstrings

### 3.1 No comments

Code contains no comments: no `//`, no `/* */`, no `#` in Python. The reasons:

- A comment is unchecked text that drifts away from the code it describes. In a verifier, a stale comment is a false statement about how a verdict is reached.
- The need for a comment usually signals a name that is wrong or a function that does too much. Fix that instead.
- What the code is for belongs in the docstring, which `rustdoc` publishes and the gate checks for presence and size.

Where the reason for a decision is longer than a docstring allows, it belongs in an ADR or in the pull request description, not in the source.

### 3.2 Docstrings

| Element | Docstring | Size |
| --- | --- | --- |
| Module (`//!` or Python module string) | Required | 2 to 3 lines |
| Struct, enum, trait, type alias | Required | 2 to 3 lines |
| Function, method, trait method, including private ones and trait implementations | Required | 2 to 3 lines |
| Constant, static | Required | 2 to 3 lines |
| Test function and test module | Required | 2 to 3 lines |
| Struct field, enum variant | Required | 1 to 3 lines |
| Python class, function, method | Required | 2 to 3 non-blank lines |

A docstring answers, in this order:

1. **What it does**, in one sentence that starts with a verb.
2. **What it guarantees or when it fails**: the error returned, the bound on a loop, the invariant kept, or why the item exists.

A test docstring starts with the requirement it guards:

```rust
/// Guards CMP-003: corrupt digits and signs are reported with their position.
/// A decoder that guessed would hide real data defects.
#[test]
fn rejects_corrupt_fields() {
```

Do not restate the signature, do not write `# Errors` or `# Panics` headings (there is no room and there are no panics), and do not leave a line that says nothing.

### 3.3 Enforcement

`tools/policy_check.py` lexes every `.rs` file, ignoring string, raw-string and character literals, and reports any comment that is not a doc comment. It checks that every doc block has the right number of lines and that every `fn` has one. For Python it uses the standard `tokenize` and `ast` modules. `rustc` (`missing_docs`) and `clippy` (`missing_docs_in_private_items`) cover types, fields, variants and constants. The checker has its own tests in `tools/test_policy_check.py`.

Configuration files (`.toml`, `.yml`) are kept free of comments by convention. Markdown is exempt.

## 4. Errors and panics

Library code never panics. A panic in a verifier discards a run, hides which record caused it and, in a service, takes down unrelated work.

| Rule | Enforced by |
| --- | --- |
| No `unwrap`, `expect`, `panic!`, `unreachable!`, `todo!`, `unimplemented!` outside tests | `clippy::unwrap_used`, `expect_used`, `panic`, `unreachable`, `todo`, `unimplemented` |
| No slice or array indexing with a runtime index. Use `get`, iterators, `split_last`, `split_at_checked` | `clippy::indexing_slicing`, `string_slice` |
| No arithmetic that can overflow, wrap or divide by zero. Use `checked_*`, `saturating_*` with a stated reason, or a `NonZero` divisor | `clippy::arithmetic_side_effects`; `overflow-checks = true` in every profile |
| No `as` casts. Use `From`, `TryFrom` or a named conversion | `clippy::as_conversions`, pedantic cast lints |
| Errors are enums with data-only variants and a `Display` that fits on one line. No `String` payloads on hot paths | **Review** |
| An error names the position of the problem (offset, field, record) and at most one offending byte or character, never a whole value | **Review**. See [data handling](security/data-handling.md) |
| A decoder that meets input it does not understand fails. It never substitutes a default, never guesses and never skips | **Review**, negative tests |
| `process::exit`, `mem::forget`, `dbg!`, `print!` and `eprint!` do not appear in library code | `clippy::exit`, `mem_forget`, `dbg_macro`, `print_stdout`, `print_stderr` |

Tests may use `expect` with a message and may index fixtures. `clippy.toml` allows exactly that and nothing more.

### 4.1 Lint exceptions

A lint may be suppressed only with `#[expect(lint, reason = "...")]` on the smallest item that needs it. `#[allow]` is denied (`clippy::allow_attributes`). `expect` fails the build when the suppressed lint stops firing, so an exception cannot outlive its cause.

The only standing exceptions today are compile-time table builders, where indexing and arithmetic are checked by constant evaluation, and one total lookup of a `u8` index in a 256-entry table.

## 5. Assertions and invariants

Use the strongest tool that fits:

| Kind of fact | Tool | Example in the code |
| --- | --- | --- |
| True for all programs | A type | `NonZero<u128>` divisors, so division cannot fault |
| True if the build is correct | `const _: () = assert!(...)` | The last entry of the power-of-ten table equals `10^38` |
| True for valid external input | Validation that returns a typed error | `FieldTooLong`, `InvalidDigit`, `ScaleTooLarge` |
| True if our own code is correct | `debug_assert!` with a message | `scale <= MAX_SCALE` before a table lookup |

Release builds keep overflow checks on. They do not keep `debug_assert!`, so a `debug_assert!` must never be the only thing standing between bad input and a wrong answer.

## 6. Determinism

The result hash is the unit of evidence (PRD section 11.3). The same fixtures, rules and target outputs must give the same hash on every machine, every time (CMP-021).

- No iteration over `HashMap` or `HashSet` where order can reach output. Use `BTreeMap`, a sorted vector or an index map with a defined order.
- No wall-clock time, random number, thread identity, environment variable, locale or host name in anything that feeds a verdict or a hash.
- No floating point in comparison of decimal data. Decimals are exact (`twinrun_codec::Decimal`). Floating-point fields from the source (`COMP-1`, `COMP-2`) are compared by declared rule, never by accident of conversion.
- Parallel work is merged in a defined order. A worker count must not change a result.
- Serialization that is hashed uses one canonical form, fixed by an ADR before the first run record exists.
- Generated code is byte-stable: generators pin their inputs by digest and exempt their output from the formatter.

## 7. Performance

Targets come from PRD section 10.4, including 50,000 records per second per worker for 500-byte records with 40 fields [T]. Performance is designed in, then measured. A number is not quoted in a document unless it was measured, with the hardware named.

### 7.1 Rules

1. **Know the complexity.** State time and memory complexity of any new algorithm on a data path in the pull request. Anything worse than `O(n log n)` in records, or `O(n)` in memory, needs a written justification.
2. **Stream.** Process records in one pass with bounded memory. A 500 GB file must not need 500 GB of anything.
3. **Do not allocate per record.** Reuse buffers (`decode_into`, not `decode`, in loops). Size them once from the layout.
4. **Tables over branches.** Replace per-byte decisions with a precomputed lookup built at compile time.
5. **Narrow first.** Use the smallest integer width that provably fits, with a wide path for the rest. The decoders use `u64` up to 19 digits and `u128` beyond.
6. **Batch and stay columnar.** Decode both sides into the same typed columns, then compare column by column.
7. **Measure before and after.** A performance change comes with benchmark output from the same machine.
8. **Never trade correctness for speed.** Checked arithmetic and validation stay on in release builds.

### 7.2 Data structures and algorithms to reach for

| Problem | Structure or algorithm | Cost | Where |
| --- | --- | --- | --- |
| Byte to character, byte to digit pair | Static 256-entry lookup table built by a `const fn` | `O(1)` per byte, one load | `ebcdic`, `packed` (built) |
| Decimal digits to integer | Positional fold with a narrow and a wide accumulator | `O(d)` in digits | `digits` (built) |
| Comparing decimals of different scale | Compare whole parts, then fractions aligned to the larger scale. No full rescale, so no overflow | `O(1)` | `decimal` (built) |
| Equality and hashing of numbers | Canonical form: one representation per value | `O(1)`, hashable keys | `decimal` (built) |
| Copybook hierarchy | Level-number stack over a flat arena of nodes addressed by index | `O(n)` in entries, no recursion | Parser (T-123) |
| Record offsets with `OCCURS` and `REDEFINES` | Single pass with an explicit stack and checked arithmetic | `O(n)` | Parser (T-127) |
| Aligning sorted inputs by key | Streaming merge join | `O(n + m)` time, `O(1)` memory | Alignment (T-161) |
| Aligning unsorted inputs | External merge sort with a k-way heap merge, or partitioned hash join | `O(n log n)` time, bounded memory | Alignment (T-162) |
| Order-insensitive equality, control totals | Commutative multiset hash plus counts and sums | `O(n)`, one pass | Control totals (T-184) |
| Grouping differences into clusters | Hash grouping on a canonical signature, emitted in sorted order | `O(d)` in differences | Triage (T-240) |
| Tamper evidence | Hash chain for the audit log; hash tree over fixtures and outputs for the result hash | `O(1)` per append | Evidence (T-186, T-262) |
| Fixture storage | Content addressing by digest | `O(1)` lookup, free de-duplication | Vault (T-361) |
| Coverage by calendar class and inventory item | Bit sets | `O(1)` update | Coverage (T-362) |
| Repeated field and layout names | Interning to small integer identifiers | `O(1)` compare | Decoder pipeline |

Entries marked built exist in `crates/twinrun-codec`. The others are the intended approach and become decisions when the code is written.

## 8. Safety of memory and concurrency

- `unsafe` is forbidden for the whole workspace. A component that cannot live without it (for example a foreign-function binding) goes in its own crate with its own review, an ADR and fuzzing, and the core never depends on it.
- No global mutable state. Pass state explicitly.
- Shared-state concurrency is a last resort. Prefer partitioning the data and merging results in a defined order.
- Input sizes are limited by named constants before any buffer is sized from them.

## 9. Dependencies

Every dependency is code that can change a verdict, leak data or be compromised upstream (SEC-004, SEC-008).

- `twinrun-codec` has no dependencies and stays that way.
- Add a crate only when writing the code ourselves would be riskier. Cryptography, compression and file formats such as Parquet are the expected cases. Never write our own cryptography.
- The pull request that adds a crate states: why it is needed, what was considered instead, its licence, its maintenance state and how many crates it pulls in.
- `deny.toml` allows only crates.io, an explicit licence list, no duplicate versions, no wildcard versions and no yanked or vulnerable releases.
- `Cargo.lock` is committed and every command runs with `--locked`.
- GitHub Actions are pinned to full commit hashes.

## 10. Naming and layout

- Names are full words: `magnitude`, not `mag`. No abbreviations beyond those in the [glossary](glossary.md).
- A module does one thing and is named for it. A file stays under about 400 lines; split before that.
- Public surface is re-exported from `lib.rs`. Modules are private.
- Constants carry their unit in the name: `MAX_PACKED_BYTES`, not `MAX_PACKED`.
- Booleans read as statements: `is_negative`, not `sign`.
- Errors are named for what is wrong with the input: `InvalidSign`, not `SignError`.
- Types that represent a choice are enums, not booleans: `Signedness::Signed`, not `true`.
- Crates are named `twinrun-<component>`.

## 11. Tests

The full approach is in [testing-strategy.md](testing-strategy.md). The rules that apply to every change:

- New behaviour comes with a test that fails without it.
- Every error variant has a test that produces it.
- Boundaries are tested on both sides: the largest accepted size and the first rejected one, the narrow path and the first wide one.
- Where the input space is small, test all of it. The code page tests cover all 256 bytes of every page; the packed decoder round-trips every five-digit value.
- Reference encoders in tests are written independently of the code under test.
- Tests are deterministic. No time, randomness without a fixed seed, network or shared files.
- Test data is synthetic. See [data handling](security/data-handling.md).

## 12. Python tools

Python is used only for repository tooling in `tools/`, never for product code paths that produce a verdict.

- Standard library only, unless an ADR says otherwise.
- Full type annotations. `ruff` runs the rule set in `ruff.toml`, with a complexity limit of 10.
- The same comment and docstring rules as Rust, checked by the same tool.
- Scripts return an exit code from `main` and write problems to standard error.

## 13. Review checklist

A reviewer confirms what machines cannot:

1. The change does what its todo item and requirement say, and nothing else.
2. Every loop has a bound a reader can find. There is no recursion, including through helper functions.
3. No allocation was added inside a per-record or per-field loop.
4. Errors carry position, not data. No field value can reach a log.
5. Nothing non-deterministic can reach a verdict or a hash.
6. Each test would fail if the behaviour it names were removed.
7. Docstrings say something true and useful.
8. Any new dependency, lint exception or `debug_assert!` is justified.
9. Documents and `todo.md` are updated in the same pull request.
