# Compare two files

```sh
twinrun compare --copybook LAYOUT.cpy --legacy LEGACY-FILE --target TARGET-FILE \
    --key FIELD --codepage CP037 --byte-order big
```

## What the files must be

| Requirement | Why |
| --- | --- |
| Both files use the record layout of the copybook | Twinrun decodes both sides with it |
| Fixed-length records, no separators | The file is read as consecutive records of the copybook's length. A file whose length is not a multiple of the record length is reported as truncated |
| Sorted by the key, in the same order | Records are paired in one pass. Unsorted input stops the run instead of giving a wrong answer |
| Transferred in binary mode | A text-mode transfer converts bytes and corrupts packed fields |

Getting the files: on z/OS, the job's output datasets or unloads transferred with `BINARY` (for example `ftp` in binary mode, or `IND$FILE` without translation). Both files should be produced from the same input.

## Required options

| Option | Meaning |
| --- | --- |
| `--copybook FILE` | The record layout |
| `--legacy FILE`, `--target FILE` | The two files to compare |
| `--key FIELD[,FIELD...]` | The business key that pairs records, left to right |
| `--codepage NAME` | EBCDIC code page of text fields: `CP037`, `CP500`, `CP1047` or `CP1140` |
| `--byte-order big\|little` | Byte order of binary fields. z/OS writes `big` |

Twinrun has no default code page or byte order. A wrong guess would silently change values, so you state them. If you are unsure of the code page, `CP037` is common in the US and Canada, `CP500` internationally, `CP1047` on z/OS UNIX, and `CP1140` where the euro sign is needed.

## Sort order

Files sorted on z/OS are in EBCDIC order, where letters sort before digits and lower case before upper case. If your key contains letters and digits, tell Twinrun:

```sh
--key-order ebcdic
```

If you forget, the run stops with a message that names this option. Both files must be sorted the same way.

## Field names

Wherever an option takes a field name, use the name from the copybook. When a name appears in several groups, qualify it with a dot: `BILL-DETAIL.TAX-AMOUNT`. A group name applies a rule to every field inside it.

## Choosing a REDEFINES

When an area of the record is described twice with `REDEFINES`, Twinrun decodes the original description. Use `--select FIELD` to decode a redefinition instead.

## Output

By default the report is text for people. `--output json` prints one JSON document for scripts and pipelines:

![JSON output](images/compare-json.svg)

Decimal numbers are JSON strings, so no precision is lost. See [Read the report](report.md).
