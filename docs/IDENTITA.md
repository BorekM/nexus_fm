# Identita N+1 FM

[English](IDENTITY.md) | **Čeština**

Oficiální název je **N+1 FM**. Pro grafický zápis používej **N+1FM**, plný název je **N+1 File Manager**. Titulek okna, dialog O aplikaci, výstup `--version`, nabídka Linuxu a vlastnosti EXE zobrazují N+1 FM; záhlaví GUI a TUI používá N+1FM.

| Položka | Identita |
| --- | --- |
| Oficiální název | **N+1 FM** |
| Grafický zápis | **N+1FM** |
| Plný název | N+1 File Manager |
| Výslovnost | En plus jedna ef em |
| Windows | `n1fm.exe` |
| Linux | `n1fm` |
| Terminál | `n1fm --tui` |
| GitHub | `n1fm` |
| Rust crate | `n1fm` |

![Symbol N+1 FM](../assets/n1fm.svg)

Symbol tvoří dva panely propojené do písmene N. Mátová `#66e7c9` na tmavé `#142b29` navazuje na rozhraní aplikace. V malých velikostech se používá samotný symbol bez textu. Při doplnění názvu vedle symbolu používej přesný zápis **N+1FM** a běžné bezpatkové písmo rozhraní. Symbol neroztahuj; kolem něj nech alespoň osminu jeho šířky volnou.

| Soubor | Použití |
| --- | --- |
| `assets/n1fm.svg` | Upravovatelný zdroj značky, škálovatelná ikona Linuxu |
| `assets/n1fm-{16,24,32,48,64,128,256,512}.png` | Rastrové ikony s průhledným okolím |
| `assets/n1fm.ico` | Ikona Windows, sedm velikostí 16–256 px |
| `packaging/linux/n1fm.desktop` | Položka nabídky Linuxu, ID aplikace `n1fm` |

PNG 256 px se vkládá přímo do programu a používá se pro ikonu okna i značku v záhlaví. Windows navíc vkládá ICO a `VERSIONINFO` do EXE přes `build.rs`. Soubor nevyžaduje externí ikonu při spuštění. Obnova rastrů z SVG vyžaduje ImageMagick 7:

```sh
sh scripts/generate-icons.sh
```

Verze má jediný zdroj v `Cargo.toml`. `src/identity.rs` z něj přebírá verzi a licenci. Číslo verze v titulku README a v popisu vydání aktualizuj při vydávání. `build.rs` generuje z verze číselné i textové vlastnosti Windows.

Balíček Cargo, binárka, balíček Linuxu, ID aplikace a repozitář GitHub se jmenují `n1fm`. Windows vytváří `n1fm.exe`. Kvůli kompatibilitě s dosavadními daty zůstává konfigurace `NFM` (s podporou původní složky `nexus-fm`), přípony `.nfm`, pracovní názvy `.NFM-trash` / `.NFM-part-…` a identifikátory uložených dat. Balíček Linuxu poskytuje také původní příkaz `NFM` jako alias pro `n1fm`.

Nový symbol je součástí projektu pod GPL-3.0-only. Vestavěný font Lucide zůstává pod vlastní licencí, viz `notices/Lucide.txt`.
