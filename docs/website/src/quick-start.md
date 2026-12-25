# Quick start with the demo

Five minutes, no data of your own. The demo writes a COBOL copybook and two record files. The second file is the first with five deliberate defects, as a faulty migration might produce. Then you find all five with one command.

## 1. Create the demo files

```sh
twinrun demo twinrun-demo
```

![twinrun demo](images/demo.svg)

This creates the folder `twinrun-demo` with three files:

| File | What it is |
| --- | --- |
| `ACCOUNT.cpy` | A COBOL copybook describing a 33-byte account record |
| `legacy.dat` | 1,000 records in EBCDIC, as the legacy system wrote them |
| `target.dat` | The same records as a faulty migrated system wrote them |

Every value is generated. None of it is real data. The demo never overwrites existing files, so run it in an empty location.

## 2. Look at the record layout

```sh
twinrun layout --copybook twinrun-demo/ACCOUNT.cpy
```

![twinrun layout](images/layout.svg)

Twinrun shows where every field sits in the record and how it is stored. `RATE` and `BALANCE` are packed decimals (`COMP-3`), which no text editor can show you. Checking the layout first catches a wrong copybook before it causes confusing differences.

## 3. Compare the two files

```sh
twinrun compare --copybook twinrun-demo/ACCOUNT.cpy \
    --legacy twinrun-demo/legacy.dat --target twinrun-demo/target.dat \
    --key ACCT-ID --codepage CP037 --byte-order big --ignore RUN-STAMP
```

On Windows PowerShell, put the command on one line or end each line with a backtick `` ` `` instead of `\`.

![twinrun compare](images/compare.svg)

What the options mean:

| Option | Meaning |
| --- | --- |
| `--key ACCT-ID` | Records are paired by account number |
| `--codepage CP037` | Text is EBCDIC code page 037, the common US and Canadian page |
| `--byte-order big` | Binary fields are big-endian, as z/OS writes them |
| `--ignore RUN-STAMP` | The run date is expected to differ, so it is not compared |

## 4. Read the result

398 differing values collapse into **five clusters**, one per injected defect:

| Cluster | What it tells you |
| --- | --- |
| `BALANCE`: one unit in the last decimal place, target lower | 134 balances are one cent lower. Typical of a different rounding mode |
| `RATE`: target magnitude 2 decimal places higher | 85 rates are a hundred times too large. The implied decimal point was lost |
| `CUST-NAME`: differs only in letter case | 72 names came out in lower case |
| records missing from the target | 58 accounts were dropped |
| `STATUS-CODE`: blank on the target side | 49 status codes were lost |

Each cluster shows example records with both values, so you can go straight to the cause.

The **limitations** section lists what was not verified: here, the ignored run date, and the fact that only output files were compared. The result is `failed` and the exit code is `1`, so a CI job running this command would stop.

## 5. See a passing run

Compare the legacy file with itself:

```sh
twinrun compare --copybook twinrun-demo/ACCOUNT.cpy \
    --legacy twinrun-demo/legacy.dat --target twinrun-demo/legacy.dat \
    --key ACCT-ID --codepage CP037 --byte-order big --ignore RUN-STAMP
```

![a passing comparison](images/compare-clean.svg)

No differences, exit code `0`. The result reads **passed with limitations**, never a plain "passed", because Twinrun always tells you what it did not check.

## Next steps

- Use your own files: [Compare two files](compare.md).
- Understand every line of the output: [Read the report](report.md).
- Add tolerances and ignore rules: [Rules](rules.md).
