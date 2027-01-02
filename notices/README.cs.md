# Licence a kontrola závislostí

[English](README.md) | **Čeština**

Vlastní kód, dokumentace a nová značka Nexus FM jsou pod **GPL-3.0-only**. Copyright (C) 2026–2027 přispěvatelé Nexus FM. Úplný nezměněný text GPL verze 3 je v [LICENSE](../LICENSE). Zvolen je pouze GPL verze 3, nikoliv automaticky novější verze. [Identifikátor SPDX](https://spdx.org/licenses/GPL-3.0-only.html) rozlišuje tyto dvě volby.

Program lze šířit a upravovat za podmínek této licence a je poskytován bez záruky. Při vydávání binárního balíčku zpřístupni také odpovídající zdroje a postup sestavení. Konkrétní podmínky distribuce stanoví zejména oddíl 6 GPL; postup projektu je v [dokumentu o vydání](../docs/VYDANI.md).

## Rozsah kontroly pro 0.9.6

Inventář [dependencies.json](dependencies.json) zachycuje **232 různých kombinací knihovny a verze** v zapnutém stromu běžných a sestavovacích závislostí:

| Sestavení s výchozími funkcemi | Počet knihoven |
| --- | ---: |
| Linux x86-64, GNU | 179 |
| Windows x86-64, MSVC | 150 |
| Windows x86-64, GNU | 151 |

Každý záznam obsahuje verzi, deklarovaný licenční výraz a cílové platformy. Inventář obsahuje otisk `Cargo.lock`. Výchozí sestavení zahrnuje i knihovny terminálové varianty bez výchozích funkcí. Nezapnuté volitelné knihovny a platformy Android, macOS nebo web nejsou předmětem tohoto přehledu. Samotné `cargo metadata` je obsahuje i při filtrování platformy; skript proto výsledek omezuje podle skutečného `cargo tree`.

U kontrolovaného stromu nebyla nalezena chybějící deklarace licence ani neznámý výraz mimo seznam zkontrolovaných licencí. Závislosti používají permisivní licence a samostatné licence fontů. Původní přehled pokrýval aktivní Linux; pro Windows MSVC byl doplněn balíček `windows_x86_64_msvc 0.52.6`. Toto je kontrola deklarací a pokrytí přibalenými notices, nikoliv právní certifikace nebo kontrola zranitelností.

## Přibalené texty a povinnosti

| Materiál | Text / poznámka |
| --- | --- |
| Rust knihovny | `crates.txt`, zachovat licenční a autorská oznámení |
| Font Lucide v `assets/lucide.ttf` | `Lucide.txt`, ISC a informace o původu Feather |
| Výchozí fonty egui | Sekce `epaint_default_fonts` v `crates.txt`: Hack a Bitstream Vera, Noto Emoji pod OFL-1.1, Ubuntu pod Ubuntu-font-1.0, emoji-icon-font pod MIT |
| Unicode data | `Unicode-3.0` a kombinované výrazy v `crates.txt` |
| Standardní knihovna Rust | `COPYRIGHT-library.html`, původ zaznamenává `RUST-TOOLCHAIN.txt`; při vydání ověřit podle použitého toolchainu |
| Runtime sestavení MinGW | `mingw.txt`, `gcc-mingw.txt`; posuzovat podle skutečně použitého linkeru a přibalených DLL |
| Windows instalátor a odinstalátor | Inno Setup 7.1.1, vlastní licence v `InnoSetup.txt`; nejde o Cargo závislost |
| AppImage runtime | `AppImage-runtime.txt`, verze a otisk v `packaging/linux/tools.json` |
| Přibalené knihovny přenosného Linuxu | `linux-libraries/*.txt` a `manifest.json` v notices výsledného AppImage/TAR.GZ; nejde o Cargo závislosti |

Fonty se nepřelicencovávají na GPL: jejich vlastní licence zůstávají zachované. U výrazů `A OR B` lze zvolit jednu alternativu, u `A AND B` platí obě části. Starší zápis `MIT/Apache-2.0` je v inventáři zachován podle upstream metadat. U Apache-2.0 zachovej také případné soubory NOTICE. Přehled v `crates.txt` může obsahovat i původní nadbytečné záznamy; to neznamená, že jsou tyto knihovny vloženy do programu.

## Opakování kontroly

Python 3 a Cargo, bez dalších Python balíčků:

```sh
python3 scripts/audit-licenses.py --check
# Po stažení potřebných balíčků lze pracovat bez sítě:
python3 scripts/audit-licenses.py --check --offline
```

Kontrola běží také v CI. Nová verze závislosti, změna stromu nebo `Cargo.lock` vyžaduje obnovu inventáře. Nový licenční výraz vyžaduje ruční posouzení a úpravu seznamu `REVIEWED` ve skriptu. Po kontrole upstream licencí spusť:

```sh
python3 scripts/audit-licenses.py --write
```

Při přípravě vydání tuto obnovu i následnou kontrolu provede automaticky `python3 scripts/prepare-version.py VERZE --notes "- Changes." --notes-cs "- Popis změn."`. Bez čísla verze synchronizuje současný stav. Inventář obsahuje hash celého `Cargo.lock`, proto je obnova potřeba i při samotném zvýšení verze aplikace. Postup je v [příručce vydání](../docs/VYDANI.md).

Příkaz obnoví inventář a u chybějících záznamů připojí nalezené upstream soubory LICENSE / COPYING / COPYRIGHT / NOTICE. Existující texty neodstraňuje. Pokud zdrojový balíček licenční text neobsahuje, zastaví se a vyžádá ruční doplnění. Před vydáním projdi diff a aktualizuj tento přehled při změně počtů nebo podmínek.
