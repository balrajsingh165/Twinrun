# Security and data handling

Twinrun is built to run on production data inside your own network.

## What Twinrun does with your data

- **It stays on your machine.** Twinrun reads the files you name and writes only to your terminal or the files you redirect output to. It makes no network connections, and has no telemetry and no update check.
- **It keeps nothing.** No cache, no database, no temporary copies of your records.
- **Errors carry positions, not values.** Error messages name files, fields, line numbers and byte offsets, and at most a single offending byte, so they are safe to paste into tickets.
- **Reports can carry values.** Cluster examples show field values from your records. Use `--examples 0` when a report will leave the environment where the data is allowed.

## Recommendations

- Mask production data before comparing outside its approved environment. Both files must be masked with the same keys, so values that were equal stay equal.
- Treat reports with examples as you treat the data itself.
- Verify the checksum of every download, and pin the version you use in CI.

## How Twinrun is built

- Written in Rust with no `unsafe` code. Malformed input produces an error, never a crash.
- Every input size has an explicit limit, checked before memory is allocated.
- Decimal values are exact; no floating point is used to compare them.
- Every change passes a quality gate in CI on Linux and Windows, including a dependency audit.
- No model or AI is involved in any comparison result.

## Reporting a vulnerability

Please report security problems privately through GitHub: on the [repository](https://github.com/balrajsingh165/Twinrun), open **Security** and choose **Report a vulnerability**. Do not open a public issue. The full policy is in [SECURITY.md](https://github.com/balrajsingh165/Twinrun/blob/main/docs/SECURITY.md).
