# Command reference

```text
twinrun demo DIR
twinrun layout --copybook FILE [--source-format fixed|free]
twinrun compare --copybook FILE --legacy FILE --target FILE --key FIELD[,FIELD...]
                --codepage CP037|CP500|CP1047|CP1140 --byte-order big|little [options]
twinrun version
twinrun help
```

Options can also be written `--name=value`. Unknown options, and single options given twice, are errors, so a typo never silently changes a run.

## `twinrun demo DIR`

Writes `ACCOUNT.cpy`, `legacy.dat` and `target.dat` into `DIR`, creating it if needed. Refuses to overwrite existing files.

## `twinrun layout`

| Option | Required | Meaning |
| --- | --- | --- |
| `--copybook FILE` | yes | Copybook to read |
| `--source-format fixed\|free` | no, default `fixed` | Copybook column format |

## `twinrun compare`

| Option | Required | Meaning |
| --- | --- | --- |
| `--copybook FILE` | yes | Copybook describing both files |
| `--legacy FILE` | yes | Legacy system's output |
| `--target FILE` | yes | Migrated system's output |
| `--key FIELD[,FIELD...]` | yes | Business key, in sort order |
| `--codepage NAME` | yes | `CP037`, `CP500`, `CP1047` or `CP1140` |
| `--byte-order big\|little` | yes | Byte order of binary fields |
| `--record NAME` | when the copybook has several 01 records | Record the files contain |
| `--source-format fixed\|free` | no, default `fixed` | Copybook column format |
| `--key-order unicode\|ebcdic` | no, default `unicode` | Order the files are sorted in; `ebcdic` for files sorted on z/OS |
| `--tolerance FIELD=AMOUNT` | no, repeatable | Allowed numeric difference |
| `--ignore FIELD` | no, repeatable | Field not compared |
| `--select FIELD` | no, repeatable | Redefinition to decode instead of the original |
| `--output text\|json` | no, default `text` | Report format |
| `--examples N` | no, default 3 | Examples per cluster |
| `--fail-on-limitations` | no | Exit with 2 when there are no differences but there are limitations |

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | No differences |
| 1 | Differences found |
| 2 | Limitations, with `--fail-on-limitations` |
| 3 | Invalid input |
| 4 | File or environment problem |
| 5 | Internal error |
