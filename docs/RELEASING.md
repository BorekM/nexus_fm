# Building and releasing N+1 FM

**English** | [Čeština](VYDANI.md)

Source releases must include `Cargo.toml`, `Cargo.lock`, `build.rs`, `src/`, `assets/`, `scripts/`, `packaging/`, `.cargo/`, tests, documentation, `LICENSE` and `notices/`. See [README](../README.md) for basic build instructions.

## Reviewing changes

Version 0.9.6 adds the [shared release workflow and update rules](UPDATES.md). Each release needs a `## [VERSION]` section in [CHANGELOG](../CHANGELOG.md); that section becomes the release notes. Source and binary packages include both language versions of CHANGELOG.

Prepare a new version with one command (Python 3 and Cargo, no additional Python packages):

```sh
python3 scripts/prepare-version.py 0.9.9 --notes "- Changes in the new release." --notes-cs "- Popis změn nového vydání."
```

The script updates `Cargo.toml` and both README headings, adds CHANGELOG sections from `--notes` (English) and `--notes-cs` (Czech), refreshes `Cargo.lock` using Cargo metadata and automatically refreshes and verifies the license inventory. It uses existing locked dependency versions rather than running a broad `cargo update`. Omit a notes option if its language's section is already written. Supplying it replaces that section. Older sections and historical version numbers in documentation are preserved. When adding a new release, provide both translations or prepare both sections manually.

After editing `Cargo.toml` or dependencies manually, synchronize the same files without increasing the version:

```sh
python3 scripts/prepare-version.py
# After downloading dependencies, preparation can also run offline:
python3 scripts/prepare-version.py --offline
# Quick version, lockfile, inventory hash, CHANGELOG and README heading check:
python3 scripts/prepare-version.py --check
```

Preparation refreshes the inventory even for application-only version changes because it includes the SHA-256 of all of `Cargo.lock`. Approved license expression and notice coverage checks remain in place; unknown licenses or missing license texts stop preparation. On failure, managed files are restored to their original state. `--check` changes nothing, requires no network and also runs at the start of CI; full dependency and license checks remain part of preparation and subsequent CI tests.

Review changes to `Cargo.toml`, `Cargo.lock`, both CHANGELOG files, both README files, `notices/dependencies.json` and, when changed, `notices/crates.txt`. The script does not create commits or tags or send anything to GitHub. Commit the prepared files together and create a tag only on a commit that passed the checks below. Code and Windows resources read the version automatically. After SVG changes, regenerate icons with `sh scripts/generate-icons.sh` (ImageMagick 7), inspect the 16 px and 256 px variants and include all outputs in source control.

```sh
cargo fmt --check
cargo test --locked
cargo test --locked --no-default-features
python3 scripts/prepare-version.py --check
python3 scripts/audit-licenses.py --check
python3 tests/version.py
python3 tests/release.py
python3 tests/documentation.py
cargo build --release --locked
```

On Linux, also run `python3 tests/terminal.py`, `python3 tests/session.py`, `python3 tests/association.py` and `python3 tests/language.py`. After `Cargo.lock` changes, review licenses, refresh the inventory using `python3 scripts/audit-licenses.py --write` and rerun checks.

## Windows

MSVC requires Rust and Visual Studio Build Tools with Windows SDK. `build.rs` finds `rc.exe` in the SDK or PATH; set `RC` for an explicit path. GNU requires the matching MinGW linker and `windres`; set its path with `WINDRES`. A missing resource compiler is a build error to prevent shipping an EXE without icons and metadata.

```powershell
cargo build --release --locked
.\target\release\n1fm.exe --version
.\target\release\n1fm.exe --about
```

In Explorer, verify the EXE icon and property details: **ProductName = N+1 FM**, **FileVersion from Cargo.toml**, **OriginalFilename = n1fm.exe**. Run the GUI and verify the window icon, logo and About dialog using both clicking and Alt+F1. Windowless egui tests cannot replace these native checks.

The installer needs PowerShell 7 and Inno Setup 7. The [Windows installer guide](WINDOWS-INSTALLER.md) describes building, tests and signing preparation:

```powershell
pwsh -File scripts/build-windows-installer.ps1
# With a configured signing certificate:
pwsh -File scripts/build-windows-installer.ps1 -Sign
```

The script creates an installer EXE, SHA-256 and build record in `dist/windows/`. It signs a staging application copy before packaging; Inno Setup signs its installer and uninstaller. Without `-Sign`, the build is unsigned. With `-SkipBuild -BinaryPath`, use a binary built from exactly these sources and the current Rust toolchain whose notices the script includes.

## Linux

Build Linux packages on Ubuntu 22.04 or another base with glibc no newer than 2.35. See [Linux distribution](LINUX-DISTRIBUTION.md) for steps and dependencies.

```sh
python3 scripts/build-linux-packages.py --source-archive
python3 tests/linux_integration.py
python3 tests/linux_packages.py --gui-smoke
```

The script creates DEB, RPM, AppImage and TAR.GZ in `dist/linux/`. All variants provide `n1fm`; the `n1fm` binary is stored in a private application folder. Verify menu and window icons and running window association on X11 and Wayland (`app_id` / `StartupWMClass` is `n1fm`). Portable formats bundle common graphical protocol libraries and their notices, but not system graphics drivers or glibc.

The script checks minimum glibc from required ELF versions (`Flags: none` in `readelf --version-info`); optional weak references do not set a newer minimum. Bundled libraries undergo the same check. Results and checksums are in `build-info.json` and `SHA256SUMS`.

## Distribution contents

After building both platforms locally, including source archives, prepare a complete distribution:

```sh
python3 scripts/prepare-release.py --tag v0.9.6
python3 scripts/prepare-release.py --verify dist/release
python3 scripts/prepare-release.py --export-public dist/release --output dist/release-public
python3 scripts/prepare-release.py --verify dist/release-public
```

A manual `Release Windows and Linux` workflow run prepares only a complete artifact. After successful tests, a tag also exports public assets and creates a draft GitHub Release. Publishing the draft is a separate step. The tag must match Cargo.toml, and both platform outputs and corresponding sources are required.

Attach only `dist/release-public/` contents to GitHub Release: Windows installer, Linux DEB, RPM, AppImage and TAR.GZ, source ZIP and TAR.GZ archives, and `SHA256SUMS`. Public checksums cover exactly these seven packages. Export checks completeness, including both source archives, and sizes and checksums against the build manifest. Internal JSON files and `RELEASE-NOTES.md` remain in the full `n1fm-release` CI artifact; the notes file is used only for the release description.

Include `README.md`, `README.cs.md`, `CHANGELOG.md`, `CHANGELOG.cs.md`, `docs/`, `LICENSE`, all of `notices/` and platform icons beside `n1fm` or `n1fm.exe`. Verify standard library notices against the **actual Rust toolchain used**: its source is `share/doc/rust/COPYRIGHT-library.html`. MinGW texts apply to that toolchain; include specific notices for any distributed runtime DLLs. Do not describe an MSVC build as containing the MinGW runtime.

Offer corresponding source archives from the same download location as binaries, including dependencies, licenses and build scripts. Prepare dependencies using `cargo vendor --locked vendor` and its printed source configuration. Append that configuration to `.cargo/config.toml` in the **source package**, preserving its existing settings. Verify `cargo build --release --locked --offline` from the prepared copy.

For network distribution, keep corresponding sources available with binaries under [GPL version 3, section 6](https://spdx.org/licenses/GPL-3.0-only.html). A link to a moving main branch does not identify a binary's exact source. Exclude private paths from test settings, `.git` and the `target/` build cache from archives.

The release description automatically links to both attached source archives for the exact version. These archives include Cargo libraries prepared by `cargo vendor`, licenses and build scripts. Keep them publicly available as long as the corresponding binaries are offered. Temporary CI artifacts and automatic GitHub source archives without bundled dependencies do not replace them.

Tags, release publication and pushing repository changes are separate steps. Local preparation of 0.9.6 does not perform them.
