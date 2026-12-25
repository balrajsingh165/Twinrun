# Twinrun

Independent behavioral-equivalence verification for legacy system migrations.

Twinrun compares what a legacy system produced with what its replacement produces, field by field, under explicit rules, and turns the result into signed evidence that a risk committee, an auditor or a regulator can check for themselves. It does not rewrite code and does not care which vendor or cloud does.

## Status

Alpha. First release `v0.1.0-alpha` published on 2026-12-26. No customers yet. Phase 1 (Twinrun Compare) is in progress.

| Area | State on 2026-12-25 |
| --- | --- |
| Product definition | [PRD draft v0.1](docs/prd.md), awaiting the founder's decision on the 30-day validation |
| Decoder library `twinrun-codec` | Working and tested: EBCDIC (CP037, CP500, CP1047, CP1140), packed decimal, zoned decimal, binary in either byte order, exact decimal tolerance checks |
| Copybook parser `twinrun-copybook` | Working and tested: layouts with `REDEFINES`, nested `OCCURS` and `OCCURS DEPENDING ON` (sized for the maximum). Supported subset in [`docs/copybook-reference.md`](docs/copybook-reference.md) |
| Record decoding `twinrun-record` | Working and tested: fixed-length streaming, one definition per `REDEFINES` area, `DEPENDING ON` presence, typed cells. See [`docs/record-reference.md`](docs/record-reference.md) |
| Comparison `twinrun-compare` | Working and tested: merge join by key, missing, extra and duplicate records, typed field comparison, tolerance, control totals. See [`docs/compare-reference.md`](docs/compare-reference.md) |
| Triage `twinrun-triage` | Working and tested: clusters differences by field and pattern, with counts and examples. See [`docs/triage-reference.md`](docs/triage-reference.md) |
| Command `twinrun` | Working: `demo`, `layout`, `compare` with text and JSON reports and CI exit codes |
| Rules files, signed evidence, web view | Not started. See [`todo.md`](todo.md) |
| CI | Runs the full quality gate on Ubuntu and Windows for every pull request; `main` is protected and requires it |

## Quick start

Requirements: `rustup`, Python 3.12 or newer, and on Windows the MSVC build tools.

```sh
cargo install cargo-deny --version 0.22.3 --locked
python -m pip install ruff==0.17.7
python tools/verify.py
```

The last command is the full quality gate. It must print `gate passed` before any commit. The Rust toolchain is pinned in `rust-toolchain.toml` and installs itself on first use.

Try the decoder:

```rust
use twinrun_codec::{CodePage, decode_packed};

let amount = decode_packed(&[0x12, 0x34, 0x5D], 2)?;
assert_eq!(amount.to_string(), "-123.45");
assert_eq!(CodePage::Cp037.decode(&[0xC8, 0xC5, 0xD3, 0xD3, 0xD6]), "HELLO");
```

## Download and user guide

Prebuilt `twinrun` binaries and the setup guide: **https://docs-twinrun.fortiqo.xyz**

## Documentation

| Document | Read it when you need |
| --- | --- |
| [`docs/README.md`](docs/README.md) | The index of every document |
| [`docs/prd.md`](docs/prd.md) | What the product must do and why |
| [`docs/architecture.md`](docs/architecture.md) | How it is built and how it will be built |
| [`docs/coding-standards.md`](docs/coding-standards.md) | The rules every change follows |
| [`docs/CONTRIBUTING.md`](docs/CONTRIBUTING.md) | Setup, workflow and the definition of done |
| [`docs/SECURITY.md`](docs/SECURITY.md) | How to report a vulnerability |
| [`todo.md`](todo.md) | Everything that is planned and everything that is done |
| [`CLAUDE.md`](CLAUDE.md) | The working agreement for AI coding assistants |

## Licence

Apache License 2.0. See [`LICENSE`](LICENSE).
