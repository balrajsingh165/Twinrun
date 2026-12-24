# Testing strategy

A verifier that is wrong is worse than none (PRD section 18). Twinrun's own tests have to be stronger than the tests it replaces at customers. This document says how Twinrun is verified, what exists today and what is still owed.

## 1. Principles

1. **Every requirement is proven by a named test.** The test's docstring starts with the requirement ID. [Requirements traceability](requirements-traceability.md) lists the test in its Evidence column. A requirement without such a test is not done.
2. **Prefer proof to sampling.** Where an input space is small enough, test all of it. Where it is not, test properties over generated inputs, then boundaries, then examples.
3. **Use an independent oracle.** A decoder is checked against something that was not written from the same understanding: a hand-computed value, a separately written encoder, another implementation, or a COBOL compiler.
4. **Failure is a feature to be tested.** Every error variant has a test that produces it. A decoder that accepts bad input is a defect as serious as one that rejects good input.
5. **Determinism is tested, not assumed.** Runs execute twice and hashes must match.
6. **Tests are deterministic and hermetic.** No clock, network, shared file or unseeded randomness.
7. **Test data is synthetic.** No production data, ever. See [data handling](security/data-handling.md).
8. **A reported false difference becomes a regression test** before the fix merges.

## 2. Layers

| Layer | Purpose | Tooling | State |
| --- | --- | --- | --- |
| Unit tests | Each function against examples, boundaries and errors | `cargo test`, in the module under test | Built for `twinrun-codec`: 27 tests |
| Exhaustive tests | Whole input space where it is small | `cargo test` | Built: all 256 bytes of 4 code pages; all 5-digit packed values with both signs; all 16 sign nibbles |
| Property tests | Invariants over generated inputs | `cargo test` with a fixed-seed generator in the test, no dependency | Built for comparison: self-comparison yields nothing; every injected mutation is found |
| Reference-corpus tests | Decoded values equal a COBOL compiler's own output | Open-source COBOL compiler, T-107 | Not built |
| Fuzzing | No input causes a panic, hang or unbounded allocation | To be chosen in T-110, T-301 | Not built |
| Integration tests | Copybook plus file through to differences | `cargo test`, `tests/` directories | Not built; nothing to integrate yet |
| Reference application | A sample application migrated twice, once faithfully and once with seeded defects | T-302 | Not built |
| Determinism job | Each run executed twice, result hashes equal | CI, T-303 | Not built |
| Scale run | Nightly synthetic run of one billion records | CI, Phase 2 | Not built |
| Upgrade safety | Evidence packs from old releases verify with the new one | CI, T-307 | Not built |
| Tool tests | The policy checker itself | `python -m unittest` | Built: 8 tests |

## 3. Method by area

From PRD section 18, with the engineering detail added.

| Area | Method | Acceptance | Todo |
| --- | --- | --- | --- |
| Decoder correctness | Generate data with an open-source COBOL compiler across every supported clause. Compare decoded values with the compiler's own display output | Zero mismatches over the corpus (CMP-003) | T-107 |
| Code page correctness | Tables generated from digest-pinned ICU files, cross-checked with CPython codecs, round-trip tested over all bytes | Built. CP1047 has one source only | T-102 done; see [risks](risks.md) E2 |
| Copybook parser | Public copybook corpus plus the customer's own copybooks. Fuzzing for robustness | Corpus passes; fuzzer finds no panic or hang (CMP-001) | T-129 |
| Comparison correctness | Property: a dataset compared with itself yields zero differences. Property: every injected mutation is reported, at the right key and field | Both hold over generated datasets | T-300 done 2026-12-25: `identical_inputs_have_no_differences`, `every_injected_mutation_is_found` |
| Rules | Each rule type has tests for its semantics. Property: adding an `ignore` rule never increases the difference count | RUL-002 | T-201 |
| Clustering | Reference corpus with five injected defects | Clusters map one to one to defects (TRI-001) | T-240 |
| Determinism | Run twice in CI; also across Linux and Windows | Identical result hash (CMP-021) | T-303 |
| Reference application | Faithful migration yields zero unexplained differences. Seeded-defect migration yields every seeded defect | All seeded defects found | T-302 |
| Scale | Billion-record synthetic run | Completes within the memory budget; linear scaling to 32 workers [T] (CMP-020) | T-507 |
| Security | Threat model per component. Fuzzing of parser and readers | No panic, hang or over-allocation on hostile input | T-110, T-301, T-324 |
| Upgrade safety | Archive evidence packs from every release | Each verifies with every later release | T-307 |
| False differences | Each customer-reported false difference becomes a test | Rate under 2% after tuning [T] | T-306 |

## 4. What the existing tests prove

For `twinrun-codec`. The claims are narrow on purpose.

| Claim | Proven by | Strength |
| --- | --- | --- |
| Every byte of every supported code page round-trips | `ebcdic::tests::every_byte_round_trips_in_every_page` | Exhaustive |
| Invariant characters agree across pages; brackets and euro sit where each page defines them | `ebcdic::tests::invariant_characters_agree_across_pages`, `variant_characters_differ_by_page` | Examples |
| Characters outside a page are rejected, not substituted | `ebcdic::tests::unmappable_characters_are_rejected` | Examples |
| Every five-digit packed value decodes correctly with either sign | `packed::tests::round_trips_every_five_digit_value` | Exhaustive for that width, against an independent encoder |
| The 64-bit and 128-bit paths agree at the boundary | `packed::tests::decodes_wide_fields`, `zoned::tests::decodes_wide_fields` | Boundary examples |
| Corrupt digits and signs are reported with their offset | `packed::tests::rejects_corrupt_fields`, `zoned::tests::rejects_corrupt_fields` | Examples |
| Size, overflow and scale limits return typed errors | `packed::tests::enforces_limits`, `zoned::tests::enforces_limits`, `decimal::tests::out_of_range_values_are_rejected` | Boundary examples |
| `00012.50` equals `12.5` | `decimal::tests::equal_numbers_are_structurally_equal` | The CMP-004 acceptance example |
| Ordering is numeric and exact at the limits | `decimal::tests::ordering_is_numeric`, `ordering_survives_extreme_values` | Examples including `u128::MAX` |
| Two's complement decoding at every width, including the most negative value | `binary::tests::decodes_signed_fields` | Examples |

What they do not prove: that the semantics match what an IBM compiler writes for every clause and compiler option. That needs T-107 and specialist review (T-019).

## 5. Writing a test

- Put unit tests in a `tests` module at the bottom of the file they test.
- Name the test for the behaviour: `rejects_corrupt_fields`, not `test_packed_2`.
- Start the docstring with `Guards <ID>:` and say why the behaviour matters.
- Use table-driven cases for examples: an array of inputs and expected outputs, one loop.
- Compare whole `Result` values, so the error variant and its payload are both checked.
- Build expected values a different way from the code under test. Parse a decimal string, do not call the decoder twice.
- Test both sides of every boundary.
- Keep fixtures in the test file as literals. Larger synthetic files are generated by a seeded generator at test time, not committed.

## 6. Coverage

Line coverage is not yet measured (T-304). When it is, the threshold is a floor, not the goal: the goal is requirement coverage, which the traceability matrix tracks. Uncovered lines in a decoder or comparison path must be explained in the pull request.

## 7. Performance testing

| Item | State |
| --- | --- |
| Throughput probe for decoders: `cargo run --release --locked --example throughput -p twinrun-codec` | Built. Single timed run; results in the [decoder reference](decoder-reference.md) |
| Statistical benchmark harness with recorded baselines and a regression threshold | T-109 |
| End-to-end throughput against 50,000 records per second per worker [T] | T-305 |

A performance number is quoted only with the command, the hardware and the date.

## 8. Test data

- Hand-written byte literals for decoder tests.
- Seeded generators for volume and property tests. The seed is fixed and printed on failure.
- A public sample mainframe application for the reference application. The candidate is not yet chosen (PRD section 18 marks this as an assumption).
- Customer files are never copied into this repository, a test, an issue or a prompt. A defect found on customer data is reproduced with a synthetic record that triggers the same path.
