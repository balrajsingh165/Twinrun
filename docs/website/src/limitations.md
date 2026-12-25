# Limitations and roadmap

`0.1.0-alpha` is an early release. Know what it does not do yet.

## Current limitations

- **Files only.** Twinrun compares output files you already have. It does not capture or replay transactions.
- **Same layout on both sides.** Both files must follow the same copybook. Comparing a mainframe file with a JSON or database output through a mapping is planned.
- **Sorted input.** Both files must be sorted by the key in the same order. Unsorted files, or files sorted differently, will be supported with an external sort.
- **Rules on the command line.** Tolerance and ignore rules are options today; reviewed rule files are planned.
- **No signed evidence yet.** Reports are not yet signed and there is no evidence pack for auditors.
- **Not code-signed.** Release binaries are checksummed but not signed.
- **Not yet reviewed against compiler output.** Decoding has been tested against hand-built and generated data, not yet against a COBOL compiler's own output or by a z/OS specialist. Treat results as alpha.

## Planned, roughly in this order

1. Rule files in your repository: owner, reason, expiry and expected changes for every rule.
2. Date fields across formats (`YYYYMMDD`, `YYYY-MM-DD`, Julian `YYYYDDD`) and text normalisation rules.
3. CSV and JSON-lines target files, and comparison across formats through a mapping file.
4. Signed run records with a result hash that anyone can recompute, and PDF and JSON evidence reports.
5. Unsorted inputs and variable-length records.
6. Replay of recorded transactions against the migrated system.

The detailed plan and every open item are in the [project repository](https://github.com/balrajsingh165/Twinrun/blob/main/todo.md).
