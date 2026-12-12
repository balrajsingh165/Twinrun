# 0003. Code page tables generated from digest-pinned sources

- Status: Accepted
- Date: 2026-12-13
- Requirements: CMP-002, SEC-004
- Todo: T-102

## Context

CMP-002 requires decoding of at least CP037, CP1047, CP500 and CP1140, with a round trip of all code points in each page. Each page maps 256 bytes to characters. The pages agree on letters and digits and differ on a handful of characters such as brackets, which makes an error easy to miss and costly: text silently changes meaning.

A table typed by hand or recalled from memory, by a person or an AI assistant, cannot be trusted for this. The PRD also requires reproducible builds and a software supply chain that can be audited (SEC-004).

## Decision

1. The byte-to-character tables are **generated** by `tools/gen_codepages.py` from the ICU project's mapping (`.ucm`) files. Nobody edits `tables.rs` by hand.
2. Each input file is **pinned by SHA-256** in the generator. A different file stops generation.
3. Each mapping is checked to be a **bijection** over all 256 byte values.
4. Where CPython ships a codec for the same page (CP037, CP500, CP1140), the generator **cross-checks every byte** against it. Two independent sources must agree.
5. The generated file records each table's **source file and digest** in its docstring.
6. Generated output is **byte-stable**: fixed layout, exempt from the formatter.
7. Reverse (encode) tables are **derived at compile time** from the forward tables, so the two directions cannot disagree.
8. A **CI job** downloads the inputs at a pinned ICU commit and fails if regeneration would change the committed file.
9. The mapping files are **not vendored**. The repository holds their digests and the upstream commit.

## Alternatives considered

| Alternative | Why not |
| --- | --- |
| Type the tables by hand | 1,024 entries with no way to prove any of them |
| Depend on an encoding crate | Adds a dependency to the crate that reads raw customer bytes, and moves the trust question to that crate's tables without answering it |
| Vendor the `.ucm` files in the repository | Adds third-party files and their licence obligations for no gain in integrity, since the digests already pin them |
| Build the tables at compile time with a build script | A build script that reads external files makes builds less hermetic and harder to reproduce offline |
| Use the operating system's or runtime's converters | Behaviour would vary by platform and version, breaking determinism (CMP-021) |

## Consequences

- Every table entry traces to a named upstream file with a known digest.
- Adding a page is a small, reviewable change to the generator, the enum and the tests.
- Regenerating needs the four upstream files, fetched once. CI proves the committed file matches.
- CP1047 has no CPython codec, so it has one source instead of two. Recorded as risk E2.
- The line-control bytes `0x15` and `0x25` follow the ICU files. Environments that exchange them will need a separate, named page.

## Verification

- `ebcdic::tests::every_byte_round_trips_in_every_page` covers all 256 bytes of all four pages.
- `ebcdic::tests::variant_characters_differ_by_page` pins the characters that differ.
- `python tools/gen_codepages.py --ucm-dir <dir> --check` exits zero.
- Revisit when a second source for CP1047 is found, or when a customer needs double-byte or mixed data.
