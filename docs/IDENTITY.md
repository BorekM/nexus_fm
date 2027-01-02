# N+1 FM identity

**English** | [Čeština](IDENTITA.md)

The official name is **N+1 FM**. Use **N+1FM** for the graphical wordmark and **N+1 File Manager** for the full name. The window title, About dialog, `--version` output, Linux menu and EXE properties display N+1 FM; GUI and TUI headers use N+1FM.

| Item | Identity |
| --- | --- |
| Official name | **N+1 FM** |
| Graphical wordmark | **N+1FM** |
| Full name | N+1 File Manager |
| Pronunciation | En plus jedna ef em |
| Windows | `n1fm.exe` |
| Linux | `n1fm` |
| Terminal | `n1fm --tui` |
| GitHub | `n1fm` |
| Rust crate | `n1fm` |

![N+1 FM symbol](../assets/n1fm.svg)

The symbol consists of two panels connected to form the letter N. Mint `#66e7c9` on dark `#142b29` matches the application interface. At small sizes, use the symbol without text. When adding the name beside it, use the exact spelling **N+1FM** and a regular sans-serif interface font. Do not stretch the symbol; leave clear space around it of at least one eighth of its width.

| File | Use |
| --- | --- |
| `assets/n1fm.svg` | Editable brand source and scalable Linux icon |
| `assets/n1fm-{16,24,32,48,64,128,256,512}.png` | Raster icons with transparent backgrounds |
| `assets/n1fm.ico` | Windows icon, seven sizes from 16 to 256 px |
| `packaging/linux/n1fm.desktop` | Linux menu entry, application ID `n1fm` |

The 256 px PNG is embedded in the program for the window icon and header logo. Windows also embeds the ICO and `VERSIONINFO` in the EXE using `build.rs`. No external icon is needed at runtime. Regenerating raster images from SVG requires ImageMagick 7:

```sh
sh scripts/generate-icons.sh
```

`Cargo.toml` is the single source of the version. `src/identity.rs` reads the version and license from it. Update the version in both README headings and release notes when releasing. `build.rs` generates numeric and text Windows properties from the version.

The Cargo package, binary, Linux package, application ID and GitHub repository are named `n1fm`. Windows produces `n1fm.exe`. For compatibility with existing user data, configuration remains `NFM` (with the legacy `nexus-fm` fallback), extensions remain `.nfm`, working names remain `.NFM-trash` / `.NFM-part-…`, and persisted data identifiers remain unchanged. The Linux package also provides the legacy `NFM` command as an alias for `n1fm`.

The new symbol is part of the project under GPL-3.0-only. The embedded Lucide font retains its own license; see `notices/Lucide.txt`.
