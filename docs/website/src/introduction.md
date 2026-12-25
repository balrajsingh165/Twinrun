# Twinrun

**Independent behavioural-equivalence verification for legacy system migrations.**

Banks, insurers and public agencies are rewriting decades-old COBOL systems, often with AI. Writing the new code has become fast. Proving that the new system behaves exactly like the old one has not.

Twinrun takes the output files your legacy system produced and the files your migrated system produced from the same input. It decodes both field by field, using the COBOL copybook that describes the records, pairs the records by business key and reports every difference. Thousands of differing rows become a short list of likely causes: a rounding mode, a misplaced decimal point, lost records, a field that went blank.

![How Twinrun works](images/how-it-works.svg)

## What you get

- **Exact decoding of mainframe data.** EBCDIC text in code pages 037, 500, 1047 and 1140; packed decimal (`COMP-3`), zoned decimal and binary fields; copybooks with `REDEFINES`, `OCCURS` and `OCCURS DEPENDING ON`.
- **Exact comparison.** Decimal values are compared exactly, never through floating point. `00012.50` equals `12.5`; `825.13` does not equal `825.12` unless you allow a tolerance.
- **Clusters, not rows.** Differences are grouped by field and pattern, each with a count and examples.
- **A verdict CI can use.** Text or JSON reports, and exit codes that fail a build when behaviour changed.
- **Nothing leaves your machine.** Twinrun is a single program that makes no network connections and sends no telemetry.

## Who it is for

| You are | Twinrun helps you |
| --- | --- |
| A migration engineer | Know within minutes whether a regenerated module still matches |
| A test lead | Replace spreadsheets of expected outputs with clustered, explained differences |
| A risk or audit reader | See exactly what was compared, what was not, and why |

## Status

This is an **alpha** release, `0.1.0-alpha`. It compares files you already have. Rule files, signed evidence packs, replay and mainframe capture are planned; see [Limitations and roadmap](limitations.md).

Start with [Download](download.md), then the [Quick start](quick-start.md). The demo needs no data of your own.
