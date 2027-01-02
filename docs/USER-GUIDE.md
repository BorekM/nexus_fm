# Nexus FM user guide

**English** | [Čeština](UZIVATELSKA-PRIRUCKA.md)

**F11 → Updates** offers a manual version check, a release link and optional startup notifications. Notifications are initially disabled. **F11 → Profiles → Back up configuration** creates a manual backup; a backup is created automatically before migration to a new version. [Detailed instructions for verifying downloads and restoring configuration](UPDATES.md).

Nexus FM manages local files in one to four panels. The same program provides a graphical window and a terminal interface with shared settings. Try operations in a folder containing copies of your files first.

## Language

English is the default. Use **F11 → General → Language / Jazyk** to switch to **Čeština**. The change applies immediately and is saved for future launches in `language.v1` beside the other settings. In Czech, use **F11 → Obecné → Jazyk / Language** to switch back. `--lang en` or `--lang cs` overrides the saved choice for one launch, including `--help`, `--about` and update commands. Documentation has an **English | Čeština** link at the top of each page; Markdown readers do not share the application's language setting.

## Starting

On Windows, run the installer EXE. It installs Nexus FM for your account without administrator rights. You can change the destination folder and enable a desktop shortcut, user PATH or the **Open in Nexus FM** menu. A Start menu shortcut is created automatically. In Windows 11, the context menu may be under **Show more options**. [Installation and update details](WINDOWS-INSTALLER.md).

For a portable archive, extract it and run `NFM.exe`. In PowerShell:

```powershell
.\NFM.exe --gui "$HOME" "$HOME"
.\NFM.exe --tui
```

On Linux, install the DEB or RPM and run `nexus`. The portable x86-64 archive for glibc 2.35+ can run immediately after extraction:

```sh
./nexus --gui "$HOME" /tmp
./nexus --tui
```

Graphical mode needs OpenGL and X11 or Wayland. Use `--tui` without a graphical environment. Administrator rights are not required. Without paths, the last session is restored; one path opens the same folder in both panels, and two paths open them separately. `--help` shows keys, `--version` shows the version and `--about` shows application and license information.

## Your first copy

1. Open the source folder with **Ctrl+L**. Select a file using the arrow keys.
2. Switch to the other panel with **Tab** and open the destination using Ctrl+L.
3. Tab back to the source, press **F5** and confirm with Enter. Existing files are never overwritten.
4. For multiple items, use **Insert**, Shift with arrows or Ctrl with a click. F5 copies the selected items.
5. **F6** moves within one filesystem. Between drives, copy first, verify the contents and then trash the originals.

## Common tasks

| Task | Control |
| --- | --- |
| Open a folder / file in the default application | Enter or double click |
| Choose another application | Ctrl+O |
| Preview a file | F3 or Space; Esc closes |
| Rename / create a folder | F2 / F7 |
| Find a name in the current folder | Ctrl+F |
| Find a command or favorite | Ctrl+K or F12 |
| Focus the sidebar | Alt+B; arrows, Enter, Esc |
| New / close tab | Ctrl+T / Ctrl+W |
| Show hidden files | Ctrl+H |
| Settings and custom shortcuts | F11; Tab switches to the shortcut editor |
| Change language | F11 → General → Language / Jazyk |
| Help / About | F1 / Alt+F1 |
| Quit | F10 or q on the main screen |

In the Ctrl+K palette, enter `>About` for version and license information. Clicking the Nexus FM logo at the top left opens the same dialog. Shortcuts apply on the main screen. If the terminal or window manager intercepts a key, find the command in the palette.

**Alt+T** opens a shell. In the graphical window, click a file panel to return to files; Alt+T hides the shell. In terminal mode, type `exit` to return to the manager.

## Trash and restore

**F8 / Delete**, after typing **YES** (**ANO** in Czech), moves an item to a hidden `.NFM-trash` subfolder beside the original file. This is separate from the system trash and takes up disk space. **F9** restores the last trashed item in the current session. **Ctrl+Z** undoes the last move, rename or trash operation one item at a time; it does not undo copying or file creation.

After restarting, show hidden files using Ctrl+H and open `.NFM-trash`. A folder with a numeric identifier contains the trashed item, which you can move back using F6. Keep a separate backup for important data.

## Settings

On Windows, files are usually in `%APPDATA%\NFM`; on Linux, in `$XDG_CONFIG_HOME/NFM`, usually `~/.config/NFM`. F11 opens settings. Preferences, favorites and application associations are saved, along with the session on normal exit. Session paths and names are stored without encryption.

If session restoration causes trouble, start with explicit paths and disable **Restore last session** using F11. Before editing settings manually, close all instances and back up the settings folder. Uninstalling the program does not remove settings or local trash folders.

## Linux application and context menus

DEB/RPM adds the application menu entry, the `nexus` command, and folder menus in Dolphin and Nemo. For a portable archive, run `./nexus --integrate`; for AppImage, use `./NexusFM-0.9.6-x86_64.AppImage --integrate`. In Nautilus, the action appears under **Scripts**. Add Thunar using `--integrate --thunar`; close it before the change and reopen it afterward.

`nexus --unintegrate` removes user integration (use the corresponding program path for portable versions). Modified files are kept. Application settings and other Thunar actions are preserved. [Detailed instructions for each format](LINUX-DISTRIBUTION.md).

## Troubleshooting and bug reports

- If the graphical window fails, try `--tui` and report whether you use X11 or Wayland.
- TUI requires at least 54 × 11 characters; 120 × 30 is recommended. Some keys need Fn or an alternative through the command palette.
- On copy errors, check free space, permissions and whether the destination exists. An interrupted copy may leave a temporary `.NFM-part-…` file.
- Previews support UTF-8 text and JPEG, PNG, WebP and GIF; PDF and office documents open externally.

Report bugs in the [Nexus FM repository](https://github.com/BorekM/nexus_fm/issues). Include `NFM --version` output, operating system, GUI/TUI mode, reproduction steps and the exact error message. Replace private paths and filenames with examples before posting.

For the full feature list, copy limitations and data storage behavior, see [README](../README.md). Terms of use are in [LICENSE](../LICENSE), and library and font licenses are in [notices](../notices/README.md).
