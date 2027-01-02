# N+1 FM changelog

**English** | [Čeština](CHANGELOG.cs.md)

## [1.0.0]

- First 1.0 release under the N+1 FM identity, with the N+1FM wordmark and full name N+1 File Manager.
- Unified `n1fm` executable, Rust crate, Linux packages, release artifacts and GitHub references. Windows uses `n1fm.exe`; terminal mode starts with `n1fm --tui`.
- Existing configuration, profiles, sessions and local trash remain compatible.

## [0.9.9]

- English and Czech interfaces with an immediate, saved language switch and `--lang en|cs`.
- Complete bilingual documentation with reciprocal language links, included in all package formats.
- Version preparation synchronizes both README files and requires release notes in both languages.

## [0.9.8]

- Test

## [0.9.6]

### Added

- Shared automated Windows and Linux package builds and tests. A tag matching the version prepares a draft GitHub Release with binaries, sources, change history and checksums.
- Manual stable-version checks in Settings → Updates and using `--check-update`.
- Optional startup notifications for new versions, disabled by default. Network checks run in the background with time and size limits.
- Downloaded distribution size and SHA-256 verification against GitHub Release metadata using `--verify-download FILE`.
- Automatic configuration backups before switching versions and migration from `preferences.v1` to `preferences.v2`. Manual backups in Settings → Profiles or using `--backup-config`.
- Backup inventory with checksums, protection against concurrent migration and rejection of configuration from newer versions.

### Fixed

- Clipped lines in graphical property dialogs and text previews; regression tests verify all information is visible.

## [0.9.4]

- Linux x86-64 distribution: DEB, RPM, AppImage and portable TAR.GZ requiring glibc 2.35 or newer.
- `n1fm` command, application menu integration and Dolphin, Nemo, Nautilus and Thunar context menus.
- Package checks and GUI smoke tests in Xvfb.

## [0.9.3]

- Current-user Windows EXE installer with folder selection, shortcuts and uninstaller.
- Optional PATH and Explorer context menus; user data preserved during updates and removal.
- Digital signing preparation using SignTool and CI installation tests.

## [0.9.2]

- N+1 FM identity, Windows and Linux icons, About dialog and shared version metadata.
- GPL-3.0-only for original code, dependency license inventory and Czech user guide.

This history does not retrospectively detail older changes.
