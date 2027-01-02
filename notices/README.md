# Licenses and dependency checks

**English** | [Čeština](README.cs.md)

Original code, documentation and the new Nexus FM branding are under **GPL-3.0-only**. Copyright (C) 2026–2027 Nexus FM contributors. The complete, unmodified GPL version 3 text is in [LICENSE](../LICENSE). The choice is GPL version 3 only, rather than automatically including later versions. The [SPDX identifier](https://spdx.org/licenses/GPL-3.0-only.html) distinguishes these options.

The program may be redistributed and modified under this license and comes without warranty. When distributing binaries, also provide corresponding sources and build instructions. Distribution terms are set out particularly in GPL section 6; see the project's [release procedure](../docs/RELEASING.md).

## Scope of the 0.9.6 review

The [dependencies.json](dependencies.json) inventory records **232 distinct library/version combinations** in the enabled normal and build dependency trees:

| Build with default features | Libraries |
| --- | ---: |
| Linux x86-64, GNU | 179 |
| Windows x86-64, MSVC | 150 |
| Windows x86-64, GNU | 151 |

Each record includes the version, declared license expression and target platforms. The inventory includes a `Cargo.lock` fingerprint. Default builds also include the libraries used by terminal builds without default features. Disabled optional libraries and Android, macOS and web platforms are outside this overview. `cargo metadata` includes them even with platform filtering, so the script restricts results using the actual `cargo tree`.

No missing license declarations or unknown expressions outside the reviewed list were found in the checked tree. Dependencies use permissive licenses and separate font licenses. The original overview covered active Linux dependencies; `windows_x86_64_msvc 0.52.6` was added for Windows MSVC. This checks declarations and bundled notice coverage; it is not legal certification or a vulnerability audit.

## Included texts and obligations

| Material | Text / note |
| --- | --- |
| Rust libraries | `crates.txt`; preserve license and copyright notices |
| Lucide font in `assets/lucide.ttf` | `Lucide.txt`, ISC and Feather attribution |
| Default egui fonts | `epaint_default_fonts` section in `crates.txt`: Hack and Bitstream Vera, Noto Emoji under OFL-1.1, Ubuntu under Ubuntu-font-1.0, emoji-icon-font under MIT |
| Unicode data | `Unicode-3.0` and combined expressions in `crates.txt` |
| Rust standard library | `COPYRIGHT-library.html`, provenance in `RUST-TOOLCHAIN.txt`; verify against the actual release toolchain |
| MinGW build runtime | `mingw.txt`, `gcc-mingw.txt`; assess against the actual linker and bundled DLLs |
| Windows installer and uninstaller | Inno Setup 7.1.1, separate license in `InnoSetup.txt`; not a Cargo dependency |
| AppImage runtime | `AppImage-runtime.txt`, version and fingerprint in `packaging/linux/tools.json` |
| Bundled portable Linux libraries | `linux-libraries/*.txt` and `manifest.json` in the resulting AppImage/TAR.GZ notices; not Cargo dependencies |

Fonts are not relicensed under GPL; their own licenses remain. For `A OR B`, one alternative may be chosen; `A AND B` requires both. The older `MIT/Apache-2.0` notation is preserved from upstream metadata. Preserve any NOTICE files for Apache-2.0 as well. `crates.txt` may retain redundant original records; their presence does not mean those libraries are embedded in the program.

## Repeating the check

Python 3 and Cargo, with no additional Python packages:

```sh
python3 scripts/audit-licenses.py --check
# Once required packages are downloaded, work offline:
python3 scripts/audit-licenses.py --check --offline
```

This also runs in CI. A dependency version, tree or `Cargo.lock` change requires refreshing the inventory. A new license expression requires manual review and an update to `REVIEWED` in the script. After reviewing upstream licenses, run:

```sh
python3 scripts/audit-licenses.py --write
```

Release preparation automatically performs both refresh and verification with `python3 scripts/prepare-version.py VERSION --notes "- Changes." --notes-cs "- Popis změn."`. Without a version, it synchronizes current files. The inventory hashes all of `Cargo.lock`, so even an application-only version bump requires refreshing it. See the [release guide](../docs/RELEASING.md).

The command refreshes the inventory and appends upstream LICENSE / COPYING / COPYRIGHT / NOTICE files for missing entries. Existing texts are not removed. If a source package lacks a license text, it stops and requests manual addition. Before release, review the diff and update this overview when counts or terms change. Original third-party legal texts remain unchanged in both documentation languages.
