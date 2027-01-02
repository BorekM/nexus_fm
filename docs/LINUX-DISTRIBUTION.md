# N+1 FM distribution for Linux

**English** | [Čeština](DISTRIBUCE-LINUX.md)

Version 1.0.0 packages target **x86-64 with glibc 2.35 or newer**: for example Debian 12+, Ubuntu 22.04+ and Mint 21+. Fedora and openSUSE must meet the same glibc minimum. Pure Alpine/musl and other architectures are not covered by this build.

## Installing DEB and RPM

Debian, Ubuntu, Mint:

```sh
sudo apt install ./n1fm_1.0.0_amd64.deb
n1fm --version
n1fm --gui
```

Fedora:

```sh
sudo dnf install ./n1fm-1.0.0-1.x86_64.rpm
```

openSUSE:

```sh
sudo zypper install ./n1fm-1.0.0-1.x86_64.rpm
```

The package manager installs dependencies, icons, the application menu entry, and the `n1fm` and compatible `NFM` commands. Install newer packages with the same command. Remove using `sudo apt remove n1fm`, `sudo dnf remove n1fm` or `sudo zypper remove n1fm`. User settings in `$XDG_CONFIG_HOME/NFM` (usually `~/.config/NFM`) and local `.NFM-trash` folders are preserved. Default file managers and file associations are unchanged.

Local packages are not signed with a production distribution key. Builds include `SHA256SUMS`; use `sha256sum -c SHA256SUMS` to verify files from the same trusted source. Publishing a signed RPM repository requires your own distribution key and trust management.

## AppImage

```sh
chmod +x n1fm-1.0.0-x86_64.AppImage
./n1fm-1.0.0-x86_64.AppImage --gui
./n1fm-1.0.0-x86_64.AppImage --tui
```

AppImage does not require system installation. For application and user context menus, run:

```sh
./n1fm-1.0.0-x86_64.AppImage --integrate
# Optionally add Thunar actions:
./n1fm-1.0.0-x86_64.AppImage --integrate --thunar
```

Integration points to the actual AppImage file, rather than a temporary mount. Run integration again after moving or renaming the file. On systems without FUSE, the runtime supports execution by extraction:

```sh
APPIMAGE_EXTRACT_AND_RUN=1 ./n1fm-1.0.0-x86_64.AppImage --version
```

Before deleting the file, remove its menus with the same command using `--unintegrate`.

## Portable TAR.GZ and the n1fm command

```sh
tar -xzf n1fm-1.0.0-linux-x86_64.tar.gz
cd n1fm-1.0.0-linux-x86_64
./n1fm --gui "$HOME" /tmp
./n1fm --tui
./n1fm --integrate
```

Move the archive contents as a whole. To run `n1fm` from any folder, create a symlink in your PATH:

```sh
mkdir -p "$HOME/.local/bin"
ln -s -- "$PWD/n1fm" "$HOME/.local/bin/n1fm"
```

`$HOME/.local/bin` must be on your session PATH. The symlink may also point to an AppImage. Without `-f`, the command does not overwrite existing files. After relocating a portable version, update your symlink and rerun `--integrate`.

## Supported context menus

| Environment | Integration |
| --- | --- |
| Dolphin, KDE Frameworks 5.85+ / Plasma 6 | “Open in N+1 FM” for a local folder; DEB/RPM installs it system-wide |
| Nemo, Cinnamon | Selected folder and local folder background; DEB/RPM installs actions system-wide |
| Nautilus, GNOME Files | `n1fm --integrate` adds an action under the user's **Scripts** submenu |
| Thunar, Xfce | `n1fm --integrate --thunar` merges a custom action into `Thunar/uca.xml` |

Close Thunar before changing its configuration, then reopen it so it cannot overwrite the updated file with an older copy. Other actions are preserved. Integration does not overwrite unrelated existing `.desktop` files; removal keeps user-modified files. Manage menus with `n1fm --unintegrate`; if you added user integration, run this before uninstalling a system package.

`n1fm --open-here PATH_OR_FILE_URI` opens a local folder or the parent of a selected file. It supports spaces, accented characters and percent-encoded `file://` URIs. Remote schemes such as `sftp://` and `smb://` are not converted to local paths. Nautilus can pass up to two local items into two panels. The private `n1fm` binary does not implement these integration options; the `n1fm` launcher provides them.

## Language for integration

Integration commands use the application's saved language. Override it once with `n1fm --lang cs --integrate` or `n1fm --integrate --lang en`. Reintegrate after changing language to rename the Nautilus script and Thunar action. Desktop entries with localized fields follow the desktop session language. The application itself switches immediately under F11.

## Runtime dependencies

Graphical mode requires X11 or Wayland and working system OpenGL/EGL drivers. AppImage and TAR.GZ bundle X11, Wayland, xkbcommon and their shared support libraries. They do not bundle glibc or graphics drivers or set `LD_LIBRARY_PATH` globally; private libraries are found using ELF RUNPATH. Bundled library notices and versions are under `usr/share/doc/n1fm/notices/linux-libraries/`.

Portable integration commands require Python 3.9+. Running `--gui` and `--tui` does not require Python. DEB/RPM declares Python as a dependency. Portable packages go into `dist/linux/`, which Git ignores.

## Building

Use Ubuntu 22.04 or a compatible environment with an older glibc. Example dependencies on Ubuntu:

```sh
sudo apt install build-essential pkg-config python3 rpm patchelf desktop-file-utils squashfs-tools file \
  libx11-6 libx11-xcb1 libxcursor1 libxrandr2 libxi6 libxkbcommon0 libxkbcommon-x11-0 \
  libwayland-client0 libwayland-cursor0 libwayland-egl1 libgl1 libegl1 xdg-utils
rustup component add rust-docs
python3 scripts/build-linux-packages.py
```

The script reads the Cargo version, builds the application and checks x86-64 ELF, the version and required glibc symbols. Requirements above 2.35 are rejected. Each format includes complete documentation and licenses. Portable libraries come from the Debian/Ubuntu base, including their copyright files. AppImage tools have pinned versions and SHA-256 in `packaging/linux/tools.json` (appimagetool 1.9.1 and runtime 20251108).

Outputs are `n1fm_1.0.0_amd64.deb`, `n1fm-1.0.0-1.x86_64.rpm`, `n1fm-1.0.0-x86_64.AppImage`, `n1fm-1.0.0-linux-x86_64.tar.gz`, `SHA256SUMS` and `build-info.json`. Supply your own matching binary using `--skip-build --binary PATH`; select formats with `--formats deb rpm` or `tar appimage`.

`--source-archive` also prepares original sources, scripts and Cargo libraries in `n1fm-1.0.0-source.tar.gz` and verifies offline dependency resolution. For public releases, keep corresponding sources available beside binaries following the [release procedure](RELEASING.md); also check the separate AppImage runtime and bundled system library terms.

## Verification and CI

```sh
python3 tests/linux_integration.py
python3 tests/linux_packages.py
# With a virtual display and software OpenGL:
sudo apt install xvfb xauth xdotool libgl1-mesa-dri
python3 tests/linux_packages.py --gui-smoke
```

The first test uses isolated XDG folders and also exercises the real GIO parser with paths containing special characters. The second checks DEB/RPM metadata and payloads, RPM file ownership, portable archive relocation, the `n1fm` command, checksums and AppImage without FUSE. The graphical test opens the portable program in a separate Xvfb instance and exits using F10.

The GIO parser test requires `gio` (`libglib2.0-bin` on Ubuntu); only this test is skipped if it is unavailable. CI installs it explicitly.

The `Linux packages` workflow builds all formats on Ubuntu 22.04, attaches a source archive and prepares installation/removal in Ubuntu, Debian, Fedora and openSUSE containers. RPM installation tests create a temporary signing key; neither this signature nor the key is used for public releases. Also check complete desktop context menus and Wayland manually before releasing.

## Local verification of 0.9.4

All four distribution files were built in an isolated Ubuntu 22.04 environment. Checks passed for metadata, extracted launchers, checksums, RPM ownership and AppImage execution without FUSE. The portable GUI opened in Xvfb with software OpenGL and exited normally using F10. The DEB was installed, reinstalled as an update and removed on this Ubuntu system while preserving test data.

Application tests with and without GUI and isolated user integration tests, including GIO, also passed. Native RPM installation on Fedora/openSUSE, actual menus in full desktop sessions and Wayland were not verified locally; a CI matrix is prepared for distribution installations.
