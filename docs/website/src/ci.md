# Use Twinrun in CI

Twinrun's exit code tells the pipeline whether behaviour changed, so a failing comparison blocks the merge.

| Exit code | Meaning | CI should |
| --- | --- | --- |
| 0 | No differences; limitations are listed | Pass |
| 1 | Differences found | Fail |
| 2 | No differences but limitations, with `--fail-on-limitations` | Fail, for strict gates |
| 3 | Invalid input: bad options, copybook or file | Fail |
| 4 | A file could not be opened, read or written | Fail, then retry |
| 5 | Internal error in Twinrun | Fail and report it |

Codes 3 to 5 mean no verdict was reached. Never treat them as a pass.

## GitHub Actions

```yaml
- name: Verify behaviour against the legacy output
  run: |
    curl -sSLO https://github.com/balrajsingh165/Twinrun/releases/download/v0.1.0-alpha/twinrun-v0.1.0-alpha-linux-x86_64.tar.gz
    tar -xzf twinrun-v0.1.0-alpha-linux-x86_64.tar.gz
    ./twinrun-v0.1.0-alpha-linux-x86_64/twinrun compare \
      --copybook copybooks/BILLREC.cpy \
      --legacy fixtures/billing/legacy.dat --target out/billing.dat \
      --key INVOICE-NO --codepage CP037 --byte-order big \
      --ignore RUN-STAMP --output json > twinrun-report.json
- name: Keep the report
  if: always()
  uses: actions/upload-artifact@v4
  with:
    name: twinrun-report
    path: twinrun-report.json
```

Pin the release you use and check its checksum, as you would any tool in a build.

## Other CI systems

Any system that fails a step on a non-zero exit code works the same way: GitLab CI, Jenkins and Azure DevOps all do by default.

## Reports for coding agents

`--output json` gives every cluster with its field, a stable pattern name, a description and examples with both values. A code-generation agent can read it to see what to fix. Add `--examples 0` when the report must not contain record values.
