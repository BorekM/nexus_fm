# N+1 FM 0.9.9

**English** | [Čeština](README.cs.md)

<img src="assets/n1fm.svg" width="96" height="96" alt="N+1 FM logo">

A multi-panel local file manager for Windows and Linux, available in English and Czech. One program provides a graphical window and a terminal mode. Both interfaces share file operations and most keyboard shortcuts.
Created with AI assistance.

[Quick user guide](docs/USER-GUIDE.md) · [License](LICENSE) · [Library licenses](notices/README.md) · [Identity and icons](docs/IDENTITY.md) · [Release procedure](docs/RELEASING.md)

The official name is **N+1 FM**, the graphical wordmark is **N+1FM**, and the full name is **N+1 File Manager**. Pronunciation: **En plus jedna ef em**. Run **`n1fm.exe`** on Windows or **`n1fm`** on Linux; terminal mode is **`n1fm --tui`**. The GitHub repository and Rust crate are named **`n1fm`**. Existing configuration and working filenames remain compatible.

## Language

English is the default. **F11 → General → Language / Jazyk** switches to **Čeština** immediately and saves the choice for future launches. In Czech, use **F11 → Obecné → Jazyk / Language** to switch back. `--lang en` or `--lang cs` overrides the saved language for one invocation, including command-line help, About and update checks:

```sh
n1fm --lang cs --tui
n1fm --lang en --help
# Windows: .\n1fm.exe --lang cs --gui
```

Every documentation page has **English | Čeština** links at the top. They work on GitHub and in local Markdown readers, independently of the application's language setting. Legal license texts remain in their original form.

## 0.9.6 – Updates and distribution

- [x] Shared workflow for Windows and Linux builds and tests, preparing a draft release from a tag.
- [x] Manual stable-version checks and optional startup notifications, disabled by default.
- [x] Download size and SHA-256 verification against GitHub Release.
- [x] Configuration backups and preference migration preserving original data.
- [x] [Change history – CHANGELOG](CHANGELOG.md).

Use **F11 → Updates** to check releases and open the release page. Create a backup with **F11 → Profiles → Back up configuration**. [Detailed update, integrity and configuration restore instructions](docs/UPDATES.md).

## 0.9.4 – Linux distribution

- [x] DEB for Debian, Ubuntu and Mint; RPM for Fedora and openSUSE.
- [x] AppImage and portable TAR.GZ for Linux x86-64 with glibc 2.35 or newer.
- [x] N+1 FM application menu entry and `n1fm` command.
- [x] Dolphin and Nemo context menus; user integration for Nautilus and Thunar.
- [x] Manage integration using `n1fm --integrate`, optionally `--thunar`, and `n1fm --unintegrate`.

[Installation, supported environments and Linux package builds](docs/LINUX-DISTRIBUTION.md). Build outputs, including checksums, are in `dist/linux/`. DEB/RPM installation preserves settings and does not change the default file manager.

## 0.9.3 – Windows installer

- [x] EXE wizard in Czech and English with folder selection.
- [x] Current-user installation without administrator rights.
- [x] Start menu shortcut and optional desktop shortcut.
- [x] Optional user PATH entry.
- [x] Optional **Open in N+1 FM** context menu for folders, drives and Explorer backgrounds.
- [x] Updates preserve settings and protect against overwriting a running application.
- [x] Uninstaller preserves user data.
- [x] Signing preparation for the application, installer and uninstaller using Windows SDK SignTool.

[Installing, building and signing Windows packages](docs/WINDOWS-INSTALLER.md). Normal installer builds are unsigned; signing needs an available certificate. A separate `Windows installer` workflow performs native installation checks.

## 0.9.2 – Application identity

- [x] N+1 FM logo and shared window and header icon.
- [x] Windows ICO and Linux SVG/PNG icons, including `.desktop` file.
- [x] **About N+1 FM** dialog using Alt+F1, clicking the logo or the command palette. Command-line equivalent: `--about`.
- [x] Original code, documentation and new logo under **GPL-3.0-only**, full text in `LICENSE`.
- [x] Inventory and declared license checks for libraries used on Linux and Windows; procedure and scope in `notices/README.md`.
- [x] Version 0.9.2, shared display name and Windows metadata derived from Cargo.toml.
- [x] Czech user guide and documented build and release procedure.

Native Windows icon and EXE property verification is part of the [release procedure](docs/RELEASING.md). This version does not change persisted data formats.

Copyright (C) 2026–2027 N+1 FM contributors. You may redistribute and modify the program under GPL version 3. It comes without warranty. Libraries and fonts retain their own licenses listed in `notices/`.

## Starting

Extract the archive for your system. The built program requires neither Rust nor administrator rights. On first launch, try copying in a test folder.

### Windows 10 or 11, x64

Run `n1fm-0.9.6-windows-x64-setup.exe`. The wizard defaults to `%LOCALAPPDATA%\Programs\N+1 FM`, lets you choose another writable folder and does not require administrator rights. A Start menu shortcut is created; desktop, PATH and folder menus are wizard options. Run newer installers over the existing installation. Uninstall using Windows Settings → Apps; N+1 FM settings are preserved.

For a portable archive, double click n1fm.exe to open the graphical window. A console may appear alongside it; leave it open. In PowerShell, use either command:

```powershell
.\n1fm.exe --gui "$HOME" "$HOME"
.\n1fm.exe --tui
```

The program is not digitally signed. Use terminal mode if OpenGL support is disabled or you run on a server.

### Linux, x86-64 with glibc

Install DEB on Debian, Ubuntu and Mint, or RPM on Fedora or openSUSE. Launch from the application menu or with `n1fm`. See the [Linux guide](docs/LINUX-DISTRIBUTION.md) for details.

Extract the portable archive, open a terminal there and run:

```sh
./n1fm --gui "$HOME" /tmp
./n1fm --tui
```

Use `n1fm --tui` over SSH. The graphical window needs X11 or Wayland and working OpenGL. DEB/RPM installs libraries through the package manager; AppImage and TAR.GZ bundle common X11, Wayland and xkbcommon libraries. Graphics drivers remain system-provided. Without a mode option, the program selects the graphical interface when DISPLAY or WAYLAND_DISPLAY is set, otherwise terminal mode. Version 0.9.6 packages require glibc 2.35 or newer and do not target pure musl.

### Choosing folders and mode

Without paths, the last session or default folders are restored. On first launch, the current folder opens. One argument opens that folder in both panels. You may also supply two different existing folders, for example `.\n1fm.exe --gui "C:\Work" "D:\Backups"`. Other options include `--help`, `--version`, `--about` and `--lang en|cs`. Terminal mode requires at least 54 columns and 11 rows.

## Open with…

1. Select a file and press **Ctrl+O**. In the graphical window, you can also right click it and choose **Open with…**. In both modes, **Alt+O** opens the selected item's context menu, which also includes **Open with…**. Find the same action in the Ctrl+K command palette.
2. For a permanent association, select **Always use this program** before choosing the application. In the window or terminal, toggle the checkbox with **F2** or a click. Without it, the choice applies only once and any previous saved choice remains.
3. Type the program name, select it using arrows and confirm with Enter. Clicking a program launches it directly. Esc closes without changes. With multiple selected items, only the file under the cursor opens.

**Enter and double click** subsequently use the saved program for that extension in all folders. Only the last extension matters, case-insensitively: .txt and .TXT are equivalent; for archive.tar.gz, .gz applies. Files without extensions can use another program only once.

Associations apply only inside N+1 FM and survive restarts. The window and terminal share the `associations` subfolder in user settings. Operating system defaults are unchanged. The saved application appears first. To change it, use **Ctrl+O** again, enable the checkbox and choose a different program. To return to the system default, press **F4** in the menu or click **Remove association**. This does not open the file.

On Windows, the menu shows programs registered for the extension. **More Windows applications…** opens the system dialog for a one-time choice. On Linux, programs are discovered using gio and .desktop files. On both systems, enter a full program path without quotes or arguments, even if it contains spaces. The selected file is passed as the only argument.

In terminal mode, Alt with right click also opens the context menu if the terminal passes the combination through. Right click alone continues to toggle item selection.

## Sidebar and default applications

- **Alt+B** focuses the sidebar in both interfaces. A hidden sidebar appears temporarily. In a small terminal, it overlays part of the listing. **Ctrl+B** continues to toggle persistent visibility.
- Select locations using ↑ and ↓. Home and End go to the start and end; PgUp and PgDn skip several rows. Enter opens the selected folder in the active panel. Favorites opens the saved path picker. Esc, Tab, → or Alt+B again returns to the same file selection.
- If the terminal intercepts Alt+B, press Ctrl+K or F12, find “Focus sidebar” and confirm. When the window's command line has focus, return to the manager with Alt+T first.
- **Enter** and double click open the selected file using its saved extension association, otherwise the system default. Folders still open inside the manager. With multiple selections, only the item under the cursor opens. The system may execute executable files. Use **F3** or **Space** for a quick N+1 FM preview.
- System associations use ShellExecuteW on Windows and xdg-open on Linux, falling back to gio open if unavailable. Over SSH, applications start on the machine running N+1 FM. Graphical applications need access to a graphical environment. Opening files does not change their associations.

## Terminal interface

From the extracted program folder, run `.\n1fm.exe --tui` in PowerShell or `./n1fm --tui` on Linux. Both modes are part of the same program.

- Press **3** and navigate using arrows. Beside the listing, see folder contents, the start of text or an image rendered with colored characters. Space opens a larger preview, Esc closes it and **2** returns to two panels. **1** shows one panel and **4** shows four. Below 18 rows, four-panel mode shows only the active panel.
- Tabs in each panel have names. Ctrl+T creates another, Alt+N and Alt+P switch between them. Ctrl+W closes a tab and Alt+R restores it.
- Ctrl+G toggles list and compact filename grid. In the grid, arrows navigate, Enter opens and Backspace goes up. Alt+S cycles sorting by name, size and date. Dates appear from a panel width of 61 characters.
- The sidebar appears by default from 106 × 16 characters. Ctrl+B toggles it. Ctrl+D saves a favorite folder. Ctrl+K followed by @ reaches favorites in smaller windows too. At least 120 × 30 characters is recommended for regular use.
- The top bar opens the palette and help or changes the theme. The bottom bar shows function key actions. Click an action with the left mouse button. F12 opens the palette; Alt+J changes the theme. Alt+M opens pattern selection, Alt+I inverts selection and Alt+H toggles hidden files.

## Getting started

1. Open a source folder in the left panel and destination in the right using Ctrl+L. Tab switches the active panel. The destination for copying is shown before confirmation.
2. Select a file using arrows and press F5. Enter confirms copying. The status bar reports progress. Existing files are never overwritten.
3. Insert selects multiple items. Ctrl+A selects all and Ctrl+I inverts selection. F5 and F6 operate on the selected group; without a group, on the item under the cursor. In the window, Ctrl with a click toggles selection and Shift selects a range.
4. F6 moves within one filesystem. F8 trashes items only after typing YES (ANO in Czech). F9 restores the last trashed item in this session. F2 renames the item under the cursor. F4 creates an empty file and F7 creates a folder. Existing files are never overwritten.
5. Open Ctrl+K. Enter, for example, `>New folder`, select the command with arrows and confirm. Enter `@` for favorites. Without a prefix, search commands, shortcuts, favorites and names in the current folder.

## Graphical window

- A mint stripe marks the active tab. Double click opens a folder or sends a file to its default application. Middle click opens a folder in a new tab or closes a tab. Right click opens an action menu.
- The left sidebar contains available common folders, storage, favorites and recent locations. Click a path to enter another folder. The star saves or removes the current folder. Window layout, theme and tabs apply to the current run.
- Ctrl+G switches list and grid per tab. Folders dominated by images can enable the grid automatically. In list mode, click headers to sort by name, size or date. In the grid, arrows navigate and Enter opens.
- Thumbnails and larger previews support JPEG, PNG, WebP and GIF as static images. Limits are 64 MiB and 12,000 pixels per side; decoder memory can further limit large images. Text previews display up to 64 KiB of UTF-8. PDF and office formats have no built-in viewer.
- Drag to the opposite panel to prepare copying; hold Shift for moving. The destination is the panel's open folder even when dropping over a subfolder. In four-panel mode, neighboring panels in each row work as a pair.
- Ctrl+3 displays a preview beside the active panel. Ctrl+2 restores two panels. At least 1100 × 750 pixels is recommended for comfortable use of four panels and a terminal.

## Command line

Alt+T in the window opens a command line in the active folder. It defaults to cmd.exe on Windows and SHELL or /bin/sh on Linux. Once open, the shell receives keys. Ctrl+C interrupts a running command. Click a file panel to control the manager again. Alt+T hides and shows the terminal; `exit` ends the session. Navigating panels does not change an already-running shell's directory. Output is basic single-color text; use a separate terminal for demanding full-screen applications.

In --tui mode, Alt+T starts a shell directly in the terminal. Use `exit` to return. Some terminals intercept Ctrl+Tab or cannot distinguish Ctrl+H from Backspace, Ctrl+I from Tab or Ctrl+M from Enter. Choose the corresponding action using Ctrl+K. Function keys on laptops may require Fn.

## Default keys

```text
QUICK ACCESS
Ctrl+K          Commands, files and favorites
                > commands only, @ favorites only
Ctrl+F or /     Find a name in the current folder
Ctrl+L          Enter a path (~ is your home folder)
Alt+B           Focus the sidebar
                ↑ ↓ select, Enter open, Esc back
Ctrl+D          Add or remove a favorite folder
Ctrl+H          Show or hide hidden files
Ctrl+R          Refresh listings
Alt+T           Terminal (exit ends the shell)
F1 or ?         Help
Alt+F1          About N+1 FM (also click the title)
                Command line: --help, --version, --about
F11             Settings · Session and preferences
q or F10        Quit from the main screen

NAVIGATION AND TABS
Tab / Shift+Tab Next / previous panel
Ctrl+1, 2, 4    One, two or four panels
Ctrl+3          Preview beside the list
Ctrl+T / Ctrl+W New tab / close tab
Ctrl+Shift+T    Restore a closed tab
Ctrl+Tab        Next tab (also Alt+N)
Ctrl+Shift+Tab  Previous tab
Alt+← / Alt+→   Back / forward
↑ ↓ or k j      Move through the listing
Home / End      First / last
PgUp / PgDn     One page
Enter           Open a folder or file in the default application
Ctrl+O          Open with… (choose an application)
                F2  Always use this program in N+1 FM
                    Applies to the same extension after restarting.
                F4  Remove the saved association for the extension
                Without the checkbox, applies only once.
Alt+O           Context menu for the selected item
F3 / Space      File preview, ← → browse files
Backspace       Up one level (also Alt+↑)
Alt+Enter       Properties

SELECTION AND FILES
Insert          Toggle selection and move on
Shift+↑ / ↓     Select a range
Ctrl+A / Ctrl+I Select all / invert selection
Ctrl+M          Select by pattern, e.g. *.jpg
Ctrl+C / Ctrl+X Copy / cut in N+1 FM
Ctrl+V          Paste into the active folder after confirmation
Ctrl+Z          Undo move, rename or trash, one item at a time
F2              Rename one item
F4              New empty file
F5 / F6         Copy / move to the opposite panel
F7              New folder (also Ctrl+Shift+N)
F8 or Delete    Move to .NFM-trash after typing YES
F9              Restore the last trashed item in this session
Esc             Clear selection and the N+1 FM clipboard

VIEW
Alt+S           Sort by name, size or date
Ctrl+G          List / grid
Ctrl+J          Light / dark theme
Ctrl+B          Show or hide sidebar

GRAPHICAL WINDOW
Ctrl + wheel    Change tile size (also Ctrl +/−)
Ctrl+0          Default tile size

TERMINAL
1 / 2 / 3 / 4   Panels, as with Ctrl+1 through Ctrl+4
F12             Command palette (also Ctrl+K)
Alt+J           Switch light and dark themes
Alt+M / I / H   Pattern / invert selection / hidden files
Alt+N / P / R   Next / previous / restore tab
Right click     Select or deselect an item
Alt + right     Context menu
Double click    Open an item
Wheel           Scroll three rows
Persistent sidebar from 106 × 16; Alt+B also works in smaller windows.

SETTINGS   F11
← →             Change section
↑ ↓             Select an item
Enter           Change or confirm
Tab             Switch to the shortcut editor and back
Esc             Cancel confirmation or close
General         Restore last session, default folders, Language / Jazyk
Appearance      Theme, sidebar, font and window density
Panels          Layout, grid, sorting, date column
Applications    View and remove saved associations
Terminal        Choose the shell for the next launch
Operations      Copy names and trash protection
Profiles        Transfer preferences (.nfm), configuration backup
Updates         Version check, optional notification, release page

COMMAND-LINE UPDATES AND BACKUPS
--check-update           Check the published stable release
--verify-download FILE   Verify SHA-256 and size using GitHub Release
--backup-config          Back up configuration and print its path
--lang en|cs             Language for this launch (also --lang=en)
Default language: English. F11 → General → Language / Jazyk saves your choice.

SHORTCUT SETTINGS   F11 then Tab
Type an action name or shortcut. Ctrl+U clears the search.
↑ ↓             Select an action
Enter           Start editing, then press a new combination
Enter / Esc     Save / cancel the proposal
F2 / Delete     Restore default / remove shortcut
F9              Restore all after confirmation
Esc             Close settings

DIALOGS
Ctrl+U          Clear input
Enter / Esc     Confirm / cancel
Esc while copying  Stop; a temporary copy may remain

If the terminal intercepts a shortcut, find the action using Ctrl+K.
```

## Settings and session restoration

**F11** opens settings in the graphical window and terminal. In the window, also click the gear at the top right. In the terminal, **Settings** is in the same corner. If the terminal intercepts F11, use the Ctrl+K or F12 palette and search for “Settings”.

Left and right arrows change sections; up and down select an item. Enter or a click changes a value. If a confirmation appears, Enter accepts and Esc cancels. Normal preferences save immediately. Esc closes settings.

### General

**Language / Jazyk** switches English and Czech immediately. The choice is saved in `language.v1`; `--lang en|cs` overrides it for one launch. Language is a local setting and is not included in exported `.nfm` appearance profiles.

Session restoration starts enabled. Normal exit using F10, q or closing the window saves folders and tab order, including each panel's active tab, list/grid mode, sorting, hidden files, active-tab cursor in each panel, layout, active panel, theme and sidebar. The window and terminal on the same account share the last saved session. With concurrent instances, the last normal exit wins. Crashes or forced termination may not save the new session.

Paths provided at launch take precedence over the session. Unavailable tabs are skipped. If none remain for a panel, its default folder or working directory is used. **Set default folders** remembers the first two panels after confirmation.

**F11 → General → Restore last session** disables restoration. Confirmation deletes the saved session. Default folders can be cleared separately. `session.v1` contains local paths and selected names without encryption. It contains no file contents, clipboard, selected groups, dialogs, shell history or pending operations. Preferences are saved in `preferences.v2` beside `keys.txt`.

### Other sections

- **Appearance** controls light/dark theme, sidebar, filename font size and row density in the window. Terminal font size and spacing are controlled by its emulator.
- **Panels** controls layout, current and new tab views, sorting, hidden files and date visibility. A saved session takes precedence over defaults at startup.
- **Applications** lists saved associations by extension. Enter offers removal. Choose a new program using Ctrl+O on a file.
- **Terminal** cycles available shells. Besides the default, Windows offers Windows PowerShell and PowerShell 7; Linux offers sh, bash and zsh from /bin. Changes apply when the next shell starts.
- **Operations** can suggest an available numbered name for a single copy. Existing files are never overwritten. Trashing requires YES (ANO in Czech) or can be blocked entirely.
- **Profiles** exports appearance, current panel settings and operation options into a new `NFM-profile.nfm` in the active folder. To import, select an .nfm file in the list and confirm import in settings. Profiles contain no paths, session, shortcuts, language, shell or associated applications.

### Keyboard shortcut settings

After opening settings, press **Tab** or click **Keyboard shortcuts**. Tab in the shortcut list returns to main settings.

1. Type an action name or shortcut. Names can be searched without accents, for example “otevrit v” in Czech. Ctrl+U clears the search.
2. Select a row with arrows and press **Enter**, or click it.
3. Press a new combination. For example, to swap context menu and Open with… shortcuts, select Context menu and press Ctrl+O.
4. Review the proposal. An occupied shortcut also shows the other action. **Enter** saves and **Esc** cancels. Another Esc returns to files.

Use **F2** to restore the selected action's default shortcut, **Delete** to remove it and **F9** to restore all defaults. Confirm each change with Enter. Restoring all shortcuts also removes manually added alternatives for the listed actions. Other settings and application associations remain.

Shortcuts apply on the main manager screen. Dialogs and an active command line have their own controls. F11, Esc and some navigation keys are reserved. Settings capture combinations as delivered by the system or terminal; check the displayed key before confirming. F1 help lists modified shortcuts before default controls.

Changes apply immediately in the current instance. If another window or terminal is open, reopen its settings to reload changes. If someone changes the shortcut file in the meantime, the manager warns you and does not overwrite their changes.

### Storing settings

Settings are in `%APPDATA%\NFM` on Windows or `$XDG_CONFIG_HOME/NFM` on Linux (usually `~/.config/NFM`). Favorites are in `favorites.txt`. The editor stores shortcuts in `keys.txt` in the same folder, in UTF-8. Put the new combination on the left and the command's original key on the right, matching case. Manual changes load when opening settings or starting the program.

```text
Alt+F=Ctrl+F
Alt+M=Ctrl+M
Alt+H=Ctrl+H
```

This adds alternatives for search, pattern selection and hidden files. An empty right side disables the original key. Menus display the action's primary shortcut.

## What happens to your data

- Try operations on copies first. The program does not lock sources against changes by other processes. Work in trusted folders and do not change contents during copying.
- Ctrl+C, Ctrl+X and Ctrl+V use N+1 FM's internal file clipboard. Cutting moves items only after confirming paste. Bulk copying and moving validates destination names first. If a later batch error occurs, completed items remain in place.
- Ctrl+Z undoes move, rename or trash operations one item at a time in the current run only. It does not undo copying or creation. History uses paths, so do not use it after another program replaces files.
- F8 moves an item into a `.NFM-trash` subfolder of the same folder. This is separate from system trash and consumes disk space. After restarting, show hidden files with Ctrl+H, open `.NFM-trash`, select a folder with a numeric identifier and move the item back using F6. Automatic emptying is not enabled.
- Copies are first written to `.NFM-part-…` in the destination folder. Errors or cancellation may leave a temporary copy. A completed copy receives the chosen name only on success. During operations, only cancellation is available; it takes effect after the current read or write finishes.
- F6 moves within one filesystem. Between drives, use F5 and trash originals only after checking the copy. Writing requires rename support without replacing the destination.
- Copying does not preserve all metadata, ACLs or timestamps. Symbolic links, special files and structures deeper than 96 levels stop copying. New names follow rules shared by both systems.
- Settings, shortcuts, favorites and associations are read only from regular files up to 8 MiB. `src/storage.rs` writes changes to a temporary file in the same folder and renames the completed file. Symbolic links in place of configuration files are rejected on read.

## 0.9.1 – Stabilization and code review

The program is now called **N+1 FM**. If the `NFM` settings folder does not yet exist, the program uses the original folder and can load older sessions. New trash items go into `.NFM-trash`. If only the original trash exists, the trash button opens it. If both exist, reveal hidden items using Ctrl+H to find the original.

This version fixes favorites being written to the wrong profile, Czech characters split at the 64 KiB preview boundary and the embedded Windows terminal waiting for the initial cursor position. Copying uses one 128 KiB buffer for the whole tree and checks bytes read before publishing a copy. The queue of completed images awaiting rendering holds at most two results.

| Local check | Windows x64, build 26300 | Ubuntu 24.04, WSL 2 |
| --- | ---: | ---: |
| Rust | 1.101.0 | 1.88.0 |
| Default tests including GUI | 53 + 1 in ConPTY | 56 |
| Tests without default features | 36 | 38 |
| 128 MiB copy including synchronization | 157 ms | 320 ms |
| Listing and sorting 10,000 files | 14 ms | 49 ms |
| Peak resident memory in stress test | 11.0 MiB | 9.4 MiB |

Earlier Windows tests covered the previous application identity and data compatibility. Repeat the native Windows release checks for N+1 FM.

Times are indicative results from one run in the test profile on local temporary filesystems. The separate stress test verifies full copied contents and excludes graphical window memory. Run it with `cargo test --locked large_file_and_directory -- --ignored --nocapture`. Allow approximately 256 MiB of free space and 10,000 small files.

- Tests covered Czech names and paths longer than 260 characters, including trash and restore. Windows tests verified access denial for a file opened without sharing; Linux verified mode 000 and removal of setuid and setgid bits from copies.
- Shared GUI and terminal tests compare selection, active panel, dialogs and preview after End, F2 through F8 and Tab. Copying and exit passed using ConPTY on Windows; all three pseudoterminal scenarios passed on Linux. Native windows ran on Windows and through WSLg using Wayland and X11.
- Linux installations outside WSL, extensive Windows ACL combinations and long-term GUI memory use remain unverified. Link checks do not protect against concurrent parent-folder replacement. Byte counts cannot detect content changes that preserve length.

## Developing from a source package

Install Rust 1.88 or newer with Cargo and a system linker. The first build downloads dependencies. In the folder containing Cargo.toml, run:

```sh
cargo test --locked
cargo build --release --locked
cargo run --release --locked -- --gui
cargo run --release --locked -- --tui
```

Build a lighter terminal variant without image loading or date columns with `cargo build --release --locked --no-default-features`. The program is in `target/release`. On Linux, also run `python3 tests/terminal.py` after building. `python3 tests/session.py` checks restoration after restart and disabling sessions. `python3 tests/association.py` checks default and one-time opening, saved choices, another file after restart and returning to system associations. It also checks shortcut changes, reloading after restart and restoring defaults. It needs xdg-open and gio and temporarily registers a text-file application in an isolated directory. GitHub Actions configuration for Windows and Linux is included. At the time of the original documentation, it had not been run on GitHub.

`src/files.rs` implements file operations; `src/app.rs` controls panels and keys; `src/gui.rs` renders the egui window; `src/ui.rs` renders the terminal interface; `src/main.rs` runs the terminal; `src/shell.rs` provides the command line; and `src/photos.rs` loads images. `shortcuts` edits and stores shortcuts. `chooser`, `windows_apps` and `opener` select and launch applications. `associations` stores application associations. `i18n` provides the shared language setting and translations. Dependency license notices are in `notices`.

Prepare a new version using `python3 scripts/prepare-version.py 0.9.9 --notes "- Changes." --notes-cs "- Popis změn."`. It updates the version, lockfile, license inventory, both README headings and both CHANGELOG files and verifies consistency. Without a version, it synchronizes current files. See the [release guide](docs/RELEASING.md) for checks and tag creation.
