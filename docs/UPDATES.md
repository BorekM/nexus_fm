# Updates and distribution in Nexus FM 0.9.6

**English** | [Čeština](AKTUALIZACE.md)

## Checking for a new version

In the window or terminal, open **F11 → Updates → Check for a new version**. The result appears at the bottom of settings. **Open release page** sends GitHub Releases to your default browser. If a newer stable version is available, it opens that release directly.

**Notify about updates** is disabled by default. Once enabled, the application checks stable releases once on the next launch and announces a new version in the status bar. Network errors do not interrupt work or open error dialogs; results appear in Updates. This is a local option and is not included in exported `.nfm` profiles.

```sh
nexus --check-update
# Windows: .\NFM.exe --check-update
```

The check uses the public GitHub API for `BorekM/nexus_fm` over HTTPS with certificate validation. The User-Agent contains the program name and version; paths and configuration contents are not sent. Normal request metadata, such as your IP address, and GitHub API limits apply. Responses are limited to 512 KiB and requests to 15 seconds. Drafts and prereleases are excluded. A missing release, rate limit or invalid response means the check was not completed.

The application does not download or install updates itself. Close all windows before installation. On Windows, run the newer installer; for DEB/RPM, use your package manager. Replace an AppImage with the new file and extract TAR.GZ into a new folder. If its path changes, update the command symlink and user integration following the [Linux guide](LINUX-DISTRIBUTION.md).

## Verifying a downloaded file

```sh
nexus --verify-download ./NexusFM-0.9.6-x86_64.AppImage
nexus --verify-download ./nexus-fm_0.9.6_amd64.deb
# Windows:
# .\NFM.exe --verify-download .\NexusFM-0.9.6-windows-x64-setup.exe
```

Keep the original filename. It identifies the stable release used to verify the exact size and SHA-256 against the GitHub API `digest`. Files are only read. An unknown name, missing checksum, wrong version or mismatch causes failure and a nonzero exit code. This works only for a **published release** with the uploaded asset and SHA-256 metadata; it cannot verify local builds or private drafts.

Public release assets contain installer and portable packages, both corresponding source archives and `SHA256SUMS`. The checksum file covers only public packages and sources. `release-manifest.json`, build records and the release notes file remain in the complete `NexusFM-release` GitHub Actions artifact. Notes appear in the release description with source links. You can verify a whole downloaded folder of public assets from the same trusted release offline:

```sh
sha256sum -c SHA256SUMS
# The equivalent Python check also works on Windows:
python3 scripts/prepare-release.py --verify PATH_TO_RELEASE_FOLDER
```

SHA-256 detects changes relative to the chosen metadata source. A separate checksum downloaded beside a file is not a publisher signature. Network verification trusts GitHub and HTTPS; Windows Authenticode and RPM repository signatures are separate mechanisms described in the platform guides.

## Configuration backup and migration

Settings remain in `%APPDATA%\NFM` or `$XDG_CONFIG_HOME/NFM` (usually `~/.config/NFM`). An existing legacy `nexus-fm` folder is still supported if `NFM` does not yet exist.

On the first launch of a new version, the application creates `backups/VERSION-TIME-ID/` before conversion. Contents are under `files/`, with sizes and SHA-256 listed in `backup.json`. The backup includes preferences, session, favorites, shortcuts, associations and other regular configuration files, including the saved `language.v1` choice when present. It excludes older backups and the working lock. Repeated launches of the same version do not create more automatic copies.

Version 0.9.6 migrates `preferences.v1` to `preferences.v2`, adding the update notification option. Both the original and backup remain; other formats are unchanged. `configuration.json` records the schema and application version. Configuration from a newer version is rejected to avoid overwriting it with an older format.

Corrupt preferences during the first conversion, a failed backup or concurrent migration stops startup with an error. Original data is not replaced with defaults. Backups are limited to 2048 files / 64 MiB and 16 folder levels; links and special files are rejected. On Linux, new backup directories have mode 0700 and files 0600. On Windows, user profile permissions apply. Close other instances before updating so they cannot change settings concurrently.

Manual backups are available under **F11 → Profiles → Back up configuration** or:

```sh
nexus --backup-config
```

The command prints the actual backup path. Manual backups capture currently saved files; exit the application normally first to capture the latest panel positions. Backups contain personal paths and may contain associated programs, so do not share them publicly. Old backups are not removed automatically.

Restoration is manual, with the application closed:

1. Copy the full contents of the chosen backup's `files/` into a new empty folder outside the current configuration. Include any hidden files. `backup.json` contains checksums for comparison.
2. Rename the current `NFM` folder, for example to `NFM-before-restore`, preserving its original backups as well.
3. Rename the prepared restored folder to `NFM` in the original location and run the matching application version. A newer program will back up and migrate an older backup again.

## Automated release

The [Release Windows and Linux workflow](../.github/workflows/release.yml) runs shared tests, builds the Windows MSVC installer and Linux packages on Ubuntu 22.04. Linux workflow testing covers Ubuntu, Debian, Fedora and openSUSE. Source archives include locked Cargo libraries, scripts, licenses and CHANGELOG.

After all stages succeed, `scripts/prepare-release.py` verifies versions, build checksums, corresponding sources and CHANGELOG notes. It creates a complete release folder for CI. Before creating a draft, it exports only the seven public packages, including both source archives, and a new `SHA256SUMS`. A missing platform, source archive or mismatch stops creation. Existing folders and GitHub Releases are not overwritten.

A manual workflow run prepares only the `NexusFM-release` artifact. Pushing a `v0.9.6` tag matching `Cargo.toml` also creates a **draft** GitHub Release with all assets. The repository maintainer publishes the draft after native testing and any signing; public update checks exclude it until then. Signing certificates are not needed for unsigned test builds.

Building locally and editing workflows do not create tags or send anything to GitHub. See the [release procedure](RELEASING.md) for exact steps and required checks.
