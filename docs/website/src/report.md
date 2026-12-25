# Read the report

![a comparison report](images/compare.svg)

## Counts

`Matched 942, of which 297 differ. Missing 58, extra 0.` Every record of both files is counted exactly once:

| Count | Meaning |
| --- | --- |
| Matched | Records with the same key in both files, compared field by field |
| Differ | Matched records with at least one differing field |
| Missing | Legacy records with no target record of the same key |
| Extra | Target records with no legacy record of the same key |
| Duplicate keys | Records that repeat the previous key; reported, never paired at random |
| Undecodable keys | Records whose key field cannot be read |

## Control totals

Record counts, the exact sum of every numeric field and an order-independent hash of each file. If they differ, the files differ. If they are all equal, that is a strong hint but not proof, and the report says so.

## Clusters

Every difference belongs to exactly one cluster. Clusters are listed largest first, and each shows its size in brackets and a few examples.

| Pattern | Meaning | Usual cause |
| --- | --- | --- |
| one unit in the last decimal place | Values differ by 0.01 in a two-decimal field, and so on | Rounding mode, such as half-up against half-even |
| decimal places higher or lower | One value is the other times 10, 100, ... | A lost or moved implied decimal point (`V` in the picture) |
| sign is reversed | Same number, opposite sign | A sign lost or inverted in conversion |
| target is higher or lower | Any other numeric difference | Logic difference; read the examples |
| differs only in trailing spaces, padding or letter case | Text that is equal apart from whitespace or case | Formatting or padding differences |
| blank on one side | One side lost the value | Missing mapping or default |
| records missing from the target, only in the target | Unpaired records | Filtering, dropped or duplicated records |
| value cannot be decoded | Bytes do not match the copybook, on one side only | Corrupt data, or the target writes a different format |

`--examples N` changes how many examples are shown; `--examples 0` shows none, which keeps record values out of logs.

## Limitations

What the run did **not** verify. It always includes the line *starting state not controlled*, because a file comparison cannot know whether both systems started from the same data. It also lists ignored fields, bytes Twinrun compared only as raw bytes (national text and floating point), and values that failed to decode identically on both sides.

## Result

| Result | Exit code |
| --- | --- |
| `failed` | 1 |
| `passed with limitations` | 0, or 2 with `--fail-on-limitations` |
| `passed` | 0 |

Twinrun never shows a plain `passed` while anything was left unverified.
