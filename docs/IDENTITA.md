# Identita Nexus FM

[English](IDENTITY.md) | **Čeština**

Veřejný název je **Nexus FM**, zkratka **NFM**. „FM“ znamená file manager. Název v okně, terminálu, dialogu O aplikaci, výstupu `--version`, nabídce Linuxu a vlastnostech EXE je Nexus FM.

![Symbol Nexus FM](../assets/nexus-fm.svg)

Symbol tvoří dva panely propojené do písmene N. Mátová `#66e7c9` na tmavé `#142b29` navazuje na rozhraní aplikace. V malých velikostech se používá samotný symbol bez textu. Při doplnění názvu vedle symbolu používej přesný zápis **Nexus FM** a běžné bezpatkové písmo rozhraní. Symbol neroztahuj; kolem něj nech alespoň osminu jeho šířky volnou.

| Soubor | Použití |
| --- | --- |
| `assets/nexus-fm.svg` | Upravovatelný zdroj značky, škálovatelná ikona Linuxu |
| `assets/nexus-fm-{16,24,32,48,64,128,256,512}.png` | Rastrové ikony s průhledným okolím |
| `assets/nexus-fm.ico` | Ikona Windows, sedm velikostí 16–256 px |
| `packaging/linux/nexus-fm.desktop` | Položka nabídky Linuxu, ID aplikace `nexus-fm` |

PNG 256 px se vkládá přímo do programu a používá se pro ikonu okna i značku v záhlaví. Windows navíc vkládá ICO a `VERSIONINFO` do EXE přes `build.rs`. Soubor nevyžaduje externí ikonu při spuštění. Obnova rastrů z SVG vyžaduje ImageMagick 7:

```sh
sh scripts/generate-icons.sh
```

Verze má jediný zdroj v `Cargo.toml`. `src/identity.rs` z něj přebírá verzi a licenci. Číslo verze v titulku README a v popisu vydání aktualizuj při vydávání. `build.rs` generuje z verze číselné i textové vlastnosti Windows.

Pro kompatibilitu zůstává název balíčku Cargo a binárky `NFM`, konfigurace `NFM`, přípony `.nfm`, pracovní názvy `.NFM-trash` / `.NFM-part-…` a identifikátory uložených dat. Nejde o různé produkty. Při přejmenování viditelných textů tyto identifikátory neměň.

Nový symbol je součástí projektu pod GPL-3.0-only. Vestavěný font Lucide zůstává pod vlastní licencí, viz `notices/Lucide.txt`.
