# Supported copybooks and data

Twinrun refuses what it cannot read exactly. This page lists what it reads today.

## Data

| Kind | Supported |
| --- | --- |
| Record files | Fixed-length records, no separators |
| Text | EBCDIC code pages 037, 500, 1047 and 1140 |
| Zoned decimal (`DISPLAY` numeric) | Sign trailing or leading, embedded or separate |
| Packed decimal (`COMP-3`, `PACKED-DECIMAL`) | Up to 38 digits |
| Binary (`COMP`, `COMP-4`, `BINARY`, `COMP-5`) | 2, 4 or 8 bytes, big- or little-endian |
| National (`PIC N`), floating point (`COMP-1`, `COMP-2`) | Compared as raw bytes and listed as a limitation |

Not yet: variable-length records with record descriptor words, CSV and JSON files, ASCII files.

## Copybooks

| Construct | Supported |
| --- | --- |
| Levels 01 to 49, 77; level 88 ignored | Yes |
| `PIC` with `9`, `X`, `A`, `S`, `V`, editing symbols and repeat counts | Yes |
| `USAGE` and bare usage words listed above | Yes |
| `SIGN LEADING`, `SIGN TRAILING`, `SEPARATE` | Yes |
| `OCCURS n`, nested tables | Yes |
| `OCCURS m TO n DEPENDING ON field` | Yes; occurrences beyond the count are skipped per record |
| `REDEFINES` | Yes; one definition decoded per area, chosen with `--select` |
| `VALUE`, `JUSTIFIED`, `BLANK WHEN ZERO`, `GLOBAL`, `EXTERNAL` | Accepted and ignored; they take no storage |
| Continuation lines | Not yet |
| Level 66 `RENAMES` | Not yet |
| `SYNCHRONIZED` | Not yet |
| `P` in pictures, floating-point display (`E`) | Not yet |
| `INDEX`, `POINTER`, `DISPLAY-1` usages | Not yet |
| `COPY` and `REPLACE` inside a copybook | Not yet; expand them first |

Unsupported constructs stop the run with the copybook line number. They are never skipped, because skipping one would shift every later field.

## Limits

| Limit | Value |
| --- | --- |
| Copybook size | 4 MiB |
| Entries per copybook | 65,536 |
| Record length, counting every table occurrence | 16 MiB |
| Digits in a numeric field | 38 (18 for binary) |
| File size | No limit: files are streamed, one record at a time |
