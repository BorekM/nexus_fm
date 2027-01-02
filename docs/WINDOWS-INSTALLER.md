# Nexus FM installer for Windows

**English** | [Čeština](INSTALATOR-WINDOWS.md)

## Installation and updates

Run `NexusFM-0.9.6-windows-x64-setup.exe` on Windows 10 or 11, x64. The wizard offers Czech and English, displays the license and lets you select an installation folder. The default is `%LOCALAPPDATA%\Programs\Nexus FM`. Your account must be able to write to the selected folder. The installer does not request elevation and only uses current-user settings. The wizard language and application language are separate: switch the application under **F11 → General → Language / Jazyk**.

| Option | Default | Result |
| --- | --- | --- |
| Start menu | Always | `Nexus FM → Nexus FM` shortcut |
| Desktop | Off | Nexus FM shortcut for the current user |
| PATH | Off | `NFM --tui`, `NFM --gui`, `NFM --version` from a new terminal |
| Explorer menu | On | Open a selected folder, drive or current folder in Nexus FM |

Only the user PATH variable is changed. Open a new terminal after installation. An equivalent existing path is not added twice. The installation folder must not contain a semicolon for this option. Context menus do not change default handlers or file associations. On Windows 11, they may appear under **Show more options**.

Update by running the newer installer. Close running Nexus FM windows and terminal instances first; the installer does not forcibly terminate them. It reuses the original folder and remembers options. Disabling an option on a later installation removes that integration. To change the installation folder, uninstall first and then reinstall. Overwriting a newer version with an older one is rejected.

Preferences, shortcuts, favorites, associations and sessions remain in `%APPDATA%\NFM`, or the legacy `%APPDATA%\nexus-fm` folder. The installer does not write to them. Files and local `.NFM-trash` folders in working directories are preserved.

Uninstall through **Windows Settings → Apps → Nexus FM → Uninstall**. This removes the program and its shortcuts and context menus. Only a PATH entry added by the installer is removed; preexisting entries remain. Application settings and additional files created in the installation folder are kept. To remove settings completely, close the program and manually delete its AppData folder.

## Building from source

You need Windows, Rust with the `x86_64-pc-windows-msvc` target and `rust-docs` component (for license notices), Visual Studio Build Tools and Windows SDK, PowerShell 7 and [Inno Setup 7](https://jrsoftware.org/inno-setup/downloads). CI uses **7.1.1** with a verified SHA-256 checksum. For a minimal Rust toolchain, add `rustup component add rust-docs`.

```powershell
pwsh -File scripts/build-windows-installer.ps1
# If ISCC.exe is neither on PATH nor in the usual installation folder:
pwsh -File scripts/build-windows-installer.ps1 -IsccPath 'C:\Tools\Inno Setup 7\ISCC.exe'
# Your own already-built binary of the same version:
pwsh -File scripts/build-windows-installer.ps1 -SkipBuild -BinaryPath target\release\NFM.exe
```

The script reads the version from Cargo metadata. The default MSVC build uses a static C runtime (`+crt-static`) so installation does not need a separate administrator-level VC runtime installer. It verifies an x64 Windows EXE with the correct name and version. A staging folder holds the application, icons, documentation, license and notices, including the standard library from the actual Rust toolchain. Inno Setup packages this copy and staging files are removed afterward. Signing does not change the original binary in `target/`.

Outputs in `dist/windows/`:

- `NexusFM-0.9.6-windows-x64-setup.exe` — installer.
- The same name with `.sha256` — checksum.
- The same name with `.json` — version, architecture, toolchain and signature information.

The permanent `AppId` in `packaging/windows/nexus-fm.iss` identifies the installation across versions. Do not change it for releases. `PrivilegesRequired=lowest` specifies installation without elevation; the [Inno Setup documentation](https://jrsoftware.org/inno-setup/documentation/topic_setup_privilegesrequired.htm) describes its behavior. Custom registry entries are only under HKCU. A single `[Files]` block copies the staged payload; uninstall uses the installed file list and does not recursively delete the entire user directory.

The installer and uninstaller use Inno Setup by Jordan Russell and Martijn Laan. Its original license is included as `notices/InnoSetup.txt` and is not replaced by the license for Nexus FM's original code.

## Preparing digital signatures

Normal builds are **unsigned**. A signed release requires a real signing certificate and private key available in `CurrentUser\My`, possibly through a supported token and driver. Scripts do not store keys or passwords in the repository.

```powershell
$env:NEXUS_SIGN_CERT_SHA1 = 'CERTIFICATE_THUMBPRINT_40_HEXADECIMAL_CHARACTERS'
$env:NEXUS_SIGNTOOL = 'C:\path\to\Windows SDK\x64\signtool.exe'
$env:NEXUS_TIMESTAMP_URL = 'https://rfc3161-service-address-from-your-certificate-provider'
pwsh -File scripts/build-windows-installer.ps1 -Sign
```

The thumbprint identifies the certificate; the signature and RFC 3161 timestamp use SHA-256. `packaging/windows/Sign.ps1` invokes the standard [Windows SDK SignTool](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool), checks exit codes and verifies the signature. A missing certificate, inaccessible key, signing error or timestamp error stops the build.

The staging copy of `NFM.exe` is signed first. Inno Setup's signing hook then signs the generated uninstaller, helper copies and final installer EXE. This is why the build uses [Inno Setup SignTool integration](https://jrsoftware.org/inno-setup/documentation/topic_setup_signtool.htm) instead of only signing the final file afterward. A signature alone does not guarantee SmartScreen reputation.

## Verification and CI

`.github/workflows/windows-installer.yml` builds the unsigned MSVC version, creates the installer, tests it in a disposable Windows CI account with a temporary installation folder, and saves the installer as an artifact. It also includes corresponding sources with `cargo vendor` libraries and verifies offline dependency resolution. This workflow does not use signing keys. The artifact is not an automatically published release.

`tests/windows_installer.ps1` refuses an existing Nexus FM installation or profile. In CI, it verifies installation to a custom folder with spaces and accented characters, blocking while the application is running, shortcuts, context menu commands, reinstallation of the same version as an update scenario, enabling and disabling tasks, and uninstall. It checks preservation of settings, unrelated files and unrelated PATH entries, including preexisting equivalent paths. The original user PATH is restored even on failure.

```powershell
# Only in an isolated Windows CI account:
pwsh -File tests/windows_installer.ps1 -InstallerPath dist\windows\NexusFM-0.9.6-windows-x64-setup.exe
```

Before a public release, manually verify the wizard in a normal account without administrator rights, both languages, actual Explorer folder opening, and upgrades from the previous released installer. Signed releases also require checking the publisher and timestamp on both the final EXE and uninstaller. Provide corresponding sources with the binary following the [release procedure](RELEASING.md).

## Local verification of 0.9.3

On Linux, 59 standard tests, 40 tests without GUI, license checks and formatting passed. The Windows GNU application was compiled and its `--version` ran in Wine. The installer was compiled with Inno Setup 7.1.1; x64 format, the `asInvoker` manifest and bundled file integrity were verified. A signing hook failure test confirmed that signed builds stop on failure.

A full installation cycle was not verified locally: the Wine profile lacked the x86/WOW64 support required by Inno Setup 7 even for its x64 wizard. Native Windows tests are prepared in CI and are required before release. The local EXE is an unsigned GNU build; the workflow builds the MSVC variant.
