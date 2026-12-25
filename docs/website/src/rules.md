# Rules: keys, tolerance, ignore

Rules say what "the same" means for your migration. Every rule you add is visible in the report, so nobody can hide a difference without it showing.

## Key

```sh
--key ACCT-ID
--key BRANCH,ACCOUNT-NO
```

The key pairs records. It must be one or more elementary fields outside any table, given in the order the files are sorted by.

## Tolerance

```sh
--tolerance BALANCE=0.01
```

Numbers in `BALANCE` may differ by up to 0.01 and still count as equal. The bound is an exact decimal: `0.01` means one cent, exactly. Repeat the option for more fields. A tolerance on a group applies to every numeric field inside it.

Use tolerances sparingly. A difference of one cent across thousands of accounts can still be a real defect.

## Ignore

```sh
--ignore RUN-STAMP
```

The field is not compared. Use it for values that are meant to differ, such as run timestamps or job numbers. Ignored fields are listed under **Limitations** in every report.

## Choosing a REDEFINES

```sh
--select AMOUNT-NUMERIC
```

Decode a redefinition instead of the area it redefines.

## Coming next

Rules will soon live in a reviewed file in your repository, with an owner and a reason for each rule, expiry dates and expected changes linked to tickets. See [Limitations and roadmap](limitations.md).
