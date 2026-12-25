# Read a copybook

A copybook is the COBOL source that describes a record: field names, positions, sizes and storage formats. Twinrun needs it to read mainframe files, because those files carry no field names or delimiters.

```sh
twinrun layout --copybook ACCOUNT.cpy
```

![twinrun layout](images/layout.svg)

| Column | Meaning |
| --- | --- |
| `OFFSET` | Byte position of the field from the start of the record, from 0 |
| `SIZE` | Size in bytes of one occurrence |
| `OCCURS` | Number of occurrences, for tables |
| `LEVEL` | COBOL level number |
| `FIELD` | Name, indented to show nesting |
| `TYPE` | How the field is stored and how Twinrun decodes it |

The first line gives each record's total length. The record files you compare must be an exact multiple of that length.

## Copybook formats

| Option | Use when |
| --- | --- |
| `--source-format fixed` (default) | The copybook came from the mainframe: columns 1 to 6 are sequence numbers, column 7 is the indicator, columns 8 to 72 hold the text |
| `--source-format free` | The copybook has been reformatted without the column rules |

Comment lines (`*` or `/` in column 7) and `*>` comments are ignored.

## When a copybook is refused

Twinrun never guesses at a layout. If a copybook uses something it cannot lay out exactly, it stops with the line number:

```text
error: copybook ACCOUNT.cpy: line 14: clause or usage is not supported
```

Errors carry the line number only, never copybook text, so they are safe to paste into a ticket. The full list of what is and is not supported is in [Supported copybooks and data](supported.md).

## Copybooks without a 01 level

Many copybooks start at level 05, because the program that includes them supplies the 01 level. Twinrun lays the top-level items out one after another from offset 0, as the program would.

## Several records in one copybook

If a copybook holds more than one 01 record, choose which one your files contain with `--record NAME` when comparing.
