# Install and verify

Installing Twinrun means putting one file somewhere your shell can find it. Pick your platform.

## Windows

1. Download `twinrun-v0.1.0-alpha-windows-x86_64.zip` from the [Download](download.md) page and verify its checksum.
2. Unpack it and copy `twinrun.exe` to a folder of your own, for example `C:\Tools\twinrun`. In PowerShell:

   ```powershell
   Expand-Archive .\twinrun-v0.1.0-alpha-windows-x86_64.zip -DestinationPath .
   New-Item -ItemType Directory -Force C:\Tools\twinrun
   Copy-Item .\twinrun-v0.1.0-alpha-windows-x86_64\twinrun.exe C:\Tools\twinrun\
   ```

3. Add that folder to your `PATH` for your user account:

   ```powershell
   [Environment]::SetEnvironmentVariable("Path", $env:Path + ";C:\Tools\twinrun", "User")
   ```

   Open a new terminal so the change takes effect.

4. **First run.** Because alpha binaries are not code-signed, Windows SmartScreen may show "Windows protected your PC". After you have verified the checksum, choose **More info**, then **Run anyway**. Running from a terminal usually shows no prompt at all.

## Linux

1. Download and verify `twinrun-v0.1.0-alpha-linux-x86_64.tar.gz`.
2. Unpack it and install the program:

   ```sh
   tar -xzf twinrun-v0.1.0-alpha-linux-x86_64.tar.gz
   sudo install -m 0755 twinrun-v0.1.0-alpha-linux-x86_64/twinrun /usr/local/bin/twinrun
   ```

   Without administrator rights, install to your home directory instead:

   ```sh
   mkdir -p ~/.local/bin
   install -m 0755 twinrun-v0.1.0-alpha-linux-x86_64/twinrun ~/.local/bin/twinrun
   ```

   and make sure `~/.local/bin` is on your `PATH`.

The Linux build is statically linked, so it runs on any distribution without extra libraries.

## macOS

1. Download and verify the package for your Mac: `macos-arm64` for Apple silicon (M1 and later), `macos-x86_64` for Intel.
2. Unpack it and install:

   ```sh
   tar -xzf twinrun-v0.1.0-alpha-macos-arm64.tar.gz
   sudo install -m 0755 twinrun-v0.1.0-alpha-macos-arm64/twinrun /usr/local/bin/twinrun
   ```

3. **First run.** macOS marks downloaded files as quarantined and refuses to open unsigned programs. After verifying the checksum, remove the mark:

   ```sh
   sudo xattr -d com.apple.quarantine /usr/local/bin/twinrun
   ```

## Check that it works

In a new terminal, run:

```sh
twinrun version
twinrun help
```

You should see the version and the usage summary:

![twinrun version and help](images/verify.svg)

If your shell says the command is not found, the folder holding `twinrun` is not on your `PATH`. You can always run it with its full path instead, for example `C:\Tools\twinrun\twinrun.exe version`.

Next: [Quick start with the demo](quick-start.md).
