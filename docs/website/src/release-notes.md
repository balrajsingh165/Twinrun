# Release notes

## v0.1.0-alpha

First public release.

**New**

- `twinrun compare`: decode two fixed-length record files with a COBOL copybook, pair records by key, compare every field exactly, and cluster the differences by likely cause. Text and JSON reports; exit codes for CI.
- `twinrun layout`: show how a copybook lays out a record.
- `twinrun demo`: generate a copybook and two record files with known defects to try Twinrun on.
- EBCDIC code pages 037, 500, 1047 and 1140; zoned, packed and binary numbers; `REDEFINES`, `OCCURS` and `OCCURS DEPENDING ON`.
- Tolerance, ignore and redefinition-selection rules.
- Files sorted in EBCDIC order with `--key-order ebcdic`.

**Known limitations**

See [Limitations and roadmap](limitations.md).

**Downloads**

See [Download](download.md).
