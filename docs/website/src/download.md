# Download

**Current release: `v0.1.0-alpha`.** One self-contained program per platform. There is nothing else to install.

<table class="download-table">
<thead><tr><th>Platform</th><th>Download</th><th>Notes</th></tr></thead>
<tbody>
<tr><td>Windows, x86-64</td><td><a href="https://github.com/balrajsingh165/Twinrun/releases/download/v0.1.0-alpha/twinrun-v0.1.0-alpha-windows-x86_64.zip">twinrun-v0.1.0-alpha-windows-x86_64.zip</a></td><td>Windows 10 and 11</td></tr>
<tr><td>Linux, x86-64</td><td><a href="https://github.com/balrajsingh165/Twinrun/releases/download/v0.1.0-alpha/twinrun-v0.1.0-alpha-linux-x86_64.tar.gz">twinrun-v0.1.0-alpha-linux-x86_64.tar.gz</a></td><td>Static binary, any distribution</td></tr>
<tr><td>macOS, Apple silicon</td><td><a href="https://github.com/balrajsingh165/Twinrun/releases/download/v0.1.0-alpha/twinrun-v0.1.0-alpha-macos-arm64.tar.gz">twinrun-v0.1.0-alpha-macos-arm64.tar.gz</a></td><td>M1 and later</td></tr>
<tr><td>macOS, Intel</td><td><a href="https://github.com/balrajsingh165/Twinrun/releases/download/v0.1.0-alpha/twinrun-v0.1.0-alpha-macos-x86_64.tar.gz">twinrun-v0.1.0-alpha-macos-x86_64.tar.gz</a></td><td>Intel Macs</td></tr>
<tr><td>Checksums</td><td><a href="https://github.com/balrajsingh165/Twinrun/releases/download/v0.1.0-alpha/SHA256SUMS">SHA256SUMS</a></td><td>SHA-256 of every package</td></tr>
</tbody>
</table>

All releases, with release notes, are on the [GitHub releases page](https://github.com/balrajsingh165/Twinrun/releases).

Each package holds the `twinrun` program, the Apache 2.0 licence and a short `README.txt`.

## Verify your download

Compare the SHA-256 checksum of the file you downloaded with the line for it in `SHA256SUMS`.

Linux:

```sh
sha256sum -c SHA256SUMS --ignore-missing
```

macOS:

```sh
shasum -a 256 -c SHA256SUMS --ignore-missing
```

Windows, in PowerShell:

```powershell
Get-FileHash .\twinrun-v0.1.0-alpha-windows-x86_64.zip -Algorithm SHA256
```

The hash printed must equal the one in `SHA256SUMS`. If it does not, delete the file and download it again.

> **Alpha binaries are not code-signed yet.** Windows SmartScreen and macOS Gatekeeper will warn the first time you run `twinrun`. [Install and verify](install.md) shows how to proceed safely after checking the checksum.

## Build from source

If you prefer to build it yourself, you need [Rust](https://rustup.rs) and Git:

```sh
git clone https://github.com/balrajsingh165/Twinrun
cd Twinrun
cargo build --release --locked -p twinrun-cli
```

The program is then at `target/release/twinrun` (`twinrun.exe` on Windows). The Rust version is pinned by the repository and installs itself on the first build.
