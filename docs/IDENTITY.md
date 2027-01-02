# Nexus FM identity

**English** | [Čeština](IDENTITA.md)

The public name is **Nexus FM**, abbreviated **NFM**. “FM” stands for file manager. The window, terminal, About dialog, `--version` output, Linux menu and EXE properties all display Nexus FM.

![Nexus FM symbol](../assets/nexus-fm.svg)

The symbol consists of two panels connected to form the letter N. Mint `#66e7c9` on dark `#142b29` matches the application interface. At small sizes, use the symbol without text. When adding the name beside it, use the exact spelling **Nexus FM** and a regular sans-serif interface font. Do not stretch the symbol; leave clear space around it of at least one eighth of its width.

| File | Use |
| --- | --- |
| `assets/nexus-fm.svg` | Editable brand source and scalable Linux icon |
| `assets/nexus-fm-{16,24,32,48,64,128,256,512}.png` | Raster icons with transparent backgrounds |
| `assets/nexus-fm.ico` | Windows icon, seven sizes from 16 to 256 px |
| `packaging/linux/nexus-fm.desktop` | Linux menu entry, application ID `nexus-fm` |

The 256 px PNG is embedded in the program for the window icon and header logo. Windows also embeds the ICO and `VERSIONINFO` in the EXE using `build.rs`. No external icon is needed at runtime. Regenerating raster images from SVG requires ImageMagick 7:

```sh
sh scripts/generate-icons.sh
```

`Cargo.toml` is the single source of the version. `src/identity.rs` reads the version and license from it. Update the version in both README headings and release notes when releasing. `build.rs` generates numeric and text Windows properties from the version.

For compatibility, the Cargo package and binary remain `NFM`, configuration remains `NFM`, extensions remain `.nfm`, working names remain `.NFM-trash` / `.NFM-part-…`, and persisted data identifiers remain unchanged. These are all the same product. Do not change these identifiers when renaming visible text.

The new symbol is part of the project under GPL-3.0-only. The embedded Lucide font retains its own license; see `notices/Lucide.txt`.
