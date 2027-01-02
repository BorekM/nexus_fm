# Sestavení a vydání Nexus FM

[English](RELEASING.md) | **Čeština**

Zdrojové vydání musí obsahovat `Cargo.toml`, `Cargo.lock`, `build.rs`, `src/`, `assets/`, `scripts/`, `packaging/`, `.cargo/`, testy, dokumentaci, `LICENSE` a `notices/`. Základní postup sestavení je v [README](../README.cs.md).

## Kontrola změn

Verze 0.9.6 přidává [společný workflow vydání a pravidla aktualizací](AKTUALIZACE.md). Každé vydání musí mít vlastní oddíl `## [VERZE]` v [CHANGELOG](../CHANGELOG.cs.md); text tohoto oddílu se použije jako poznámky vydání. Zdrojové i binární balíčky přibalují CHANGELOG.

Novou verzi připrav jedním příkazem (Python 3 a Cargo, bez dalších Python balíčků):

```sh
python3 scripts/prepare-version.py 0.9.9 --notes "- Changes in the new release." --notes-cs "- Popis změn nového vydání."
```

Skript nastaví verzi v `Cargo.toml` a titulku README, doplní oddíl CHANGELOG z `--notes`, obnoví `Cargo.lock` přes Cargo metadata a automaticky obnoví i ověří licenční inventář. Použije stávající uzamčené verze závislostí; neprovádí hromadný `cargo update`. Pokud už máš pro tuto verzi napsaný CHANGELOG, vynech odpovídající volbu `--notes` nebo `--notes-cs`. Při jeho uvedení se text daného oddílu nahradí. Starší oddíly a historická čísla verzí v dokumentaci zůstávají zachovaná.

Po ruční změně `Cargo.toml` nebo závislostí můžeš stejné soubory synchronizovat bez zvýšení verze:

```sh
python3 scripts/prepare-version.py
# Po stažení závislostí lze přípravu provést i bez sítě:
python3 scripts/prepare-version.py --offline
# Rychlá kontrola verze, lockfilu, hashe inventáře, CHANGELOG a titulku README:
python3 scripts/prepare-version.py --check
```

Příprava obnovuje inventář i při samotné změně verze aplikace, protože obsahuje SHA-256 celého `Cargo.lock`. Zachovává kontrolu schválených licenčních výrazů a pokrytí notices; neznámá licence nebo chybějící licenční text přípravu zastaví. Při chybě se spravované soubory vrátí do původního stavu. Rychlá kontrola `--check` nic nemění, nepotřebuje síť a běží také na začátku CI; úplná kontrola závislostí a licencí zůstává součástí přípravy a následných CI testů.

Projdi diff v `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `CHANGELOG.cs.md`, `README.md`, `README.cs.md`, `notices/dependencies.json` a případně `notices/crates.txt`. Skript nevytváří commit ani tag a nic neposílá na GitHub. Společně commitni připravené soubory a tag vytvoř až na commitu, který prošel níže uvedenými kontrolami. Kód i Windows prostředky přebírají verzi automaticky. Při změně SVG obnov ikony příkazem `sh scripts/generate-icons.sh` (ImageMagick 7), prohlédni 16px i 256px variantu a ulož všechny výstupy do zdrojů.

```sh
cargo fmt --check
cargo test --locked
cargo test --locked --no-default-features
python3 scripts/prepare-version.py --check
python3 scripts/audit-licenses.py --check
python3 tests/version.py
python3 tests/release.py
python3 tests/documentation.py
cargo build --release --locked
```

Na Linuxu ještě spusť `python3 tests/terminal.py`, `python3 tests/session.py` a `python3 tests/association.py` i `python3 tests/language.py`. Když se změní `Cargo.lock`, obnov po kontrole licencí inventář přes `python3 scripts/audit-licenses.py --write` a znovu spusť kontrolu.

## Windows

Pro MSVC je potřeba Rust a Visual Studio Build Tools s Windows SDK. `build.rs` najde `rc.exe` v SDK nebo v PATH; cestu lze zadat proměnnou `RC`. Pro GNU je potřeba odpovídající MinGW linker a `windres`; jeho cestu lze zadat proměnnou `WINDRES`. Chybějící kompilátor prostředků je chybou sestavení, aby se nevydalo EXE bez ikony a metadat.

```powershell
cargo build --release --locked
.\target\release\NFM.exe --version
.\target\release\NFM.exe --about
```

V Průzkumníku ověř ikonu EXE a ve vlastnostech podrobnosti **ProductName = Nexus FM**, **FileVersion podle Cargo.toml**, **OriginalFilename = NFM.exe**. Spusť GUI a ověř ikonu okna, značku a dialog O aplikaci přes kliknutí i Alt+F1. Tyto nativní kontroly nelze nahradit testy egui bez okna.

Pro instalátor potřebuješ PowerShell 7 a Inno Setup 7. Sestavení, testy a přípravu podpisů popisuje [Instalátor pro Windows](INSTALATOR-WINDOWS.md):

```powershell
pwsh -File scripts/build-windows-installer.ps1
# S nakonfigurovaným podpisovým certifikátem:
pwsh -File scripts/build-windows-installer.ps1 -Sign
```

Skript vytvoří instalační EXE, SHA-256 součet a záznam o sestavení v `dist/windows/`. Před zabalením podepisuje pracovní kopii aplikace; Inno Setup podepisuje svůj instalátor i odinstalátor. Bez `-Sign` vznikne nepodepsané sestavení. Při `-SkipBuild -BinaryPath` používej binárku sestavenou právě z těchto zdrojů a aktuálním Rust toolchainem, jehož oznámení skript přibaluje.

## Linux

Linuxové balíčky sestavuj na Ubuntu 22.04 nebo jiném základě s glibc nejvýše 2.35. Postup a závislosti jsou v [Distribuci pro Linux](DISTRIBUCE-LINUX.md).

```sh
python3 scripts/build-linux-packages.py --source-archive
python3 tests/linux_integration.py
python3 tests/linux_packages.py --gui-smoke
```

Skript vytvoří DEB, RPM, AppImage a TAR.GZ v `dist/linux/`. Ve všech variantách poskytuje příkaz `nexus`; binárka `NFM` zůstává v soukromé složce aplikace. Ověř ikonu nabídky i okna a přiřazení běžícího okna na X11 a Waylandu (`app_id` / `StartupWMClass` je `nexus-fm`). Přenosné formáty přibalují knihovny běžných grafických protokolů a jejich oznámení, systémové grafické ovladače a glibc se nepřibalují.

Skript ověřuje minimální glibc z povinných ELF verzí (`Flags: none` v `readelf --version-info`); nepovinné slabé odkazy novější minimum neurčují. Přibalené knihovny kontroluje stejným způsobem. Výsledek a kontrolní součty jsou v `build-info.json` a `SHA256SUMS`.

## Obsah distribučního balíčku

Po lokálním sestavení obou platforem včetně zdrojových archivů lze připravit úplnou distribuci:

```sh
python3 scripts/prepare-release.py --tag v0.9.6
python3 scripts/prepare-release.py --verify dist/release
python3 scripts/prepare-release.py --export-public dist/release --output dist/release-public
python3 scripts/prepare-release.py --verify dist/release-public
```

Workflow `Release Windows and Linux` při ručním běhu připraví pouze úplný artifact. Tag po úspěšných testech navíc exportuje veřejné přílohy a vytvoří koncept GitHub Release. Zveřejnění konceptu je samostatný krok. Podmínkou je shoda tagu s Cargo.toml, oba platformní výstupy a odpovídající zdroje.

Do GitHub Release se přikládá pouze obsah `dist/release-public/`: Windows instalátor, Linux DEB, RPM, AppImage a TAR.GZ, zdrojové archivy ZIP a TAR.GZ a `SHA256SUMS`. Veřejné součty zahrnují přesně těchto sedm balíčků. Export ověřuje úplnost seznamu včetně obou zdrojových archivů a shodu velikostí i součtů s manifestem sestavení. Interní JSON soubory a `RELEASE-NOTES.md` zůstávají v úplném CI artifactu `NexusFM-release`; soubor s poznámkami se použije pouze jako text popisu vydání.

Vedle `NFM` nebo `NFM.exe` přibal `README.md`, `README.cs.md`, `CHANGELOG.md`, `CHANGELOG.cs.md`, `docs/`, `LICENSE`, celé `notices/` a platformní ikony. Zkontroluj oznámení standardní knihovny podle **skutečně použitého Rust toolchainu**: zdroj je v jeho `share/doc/rust/COPYRIGHT-library.html`. MinGW texty platí pro příslušný toolchain; při distribuci runtime DLL doplň jejich konkrétní oznámení. MSVC sestavení nevydávej s tvrzením, že obsahuje MinGW runtime.

Ke stažení binárního balíčku nabídni ze stejného místa také archiv odpovídajících zdrojů včetně použitých závislostí, licencí a skriptů pro sestavení. Závislosti lze připravit příkazem `cargo vendor --locked vendor` a konfigurací zdrojů, kterou příkaz vypíše. Konfiguraci připoj k `.cargo/config.toml` ve **zdrojovém balíčku**; zachovej jeho dosavadní nastavení. Z takto připravené kopie ověř `cargo build --release --locked --offline`.

Při distribuci přes síť udržuj odpovídající zdroje dostupné spolu s binárkou podle [GPL verze 3, oddílu 6](https://spdx.org/licenses/GPL-3.0-only.html). Pouhý odkaz na pohyblivou hlavní větev neoznačuje zdroje konkrétní binárky. Archiv neplň soukromými cestami z testovacího nastavení, adresářem `.git` ani build cache `target/`.

Popis releasu automaticky odkazuje na oba přiložené zdrojové archivy konkrétní verze. Tyto archivy obsahují i knihovny Cargo připravené přes `cargo vendor`, licence a skripty sestavení. Zachovej je veřejně dostupné po celou dobu, kdy nabízíš příslušné binární balíčky. Dočasné CI artifacty ani samotné automatické archivy GitHubu bez přibalených závislostí je nenahrazují.

Tag, publikování vydání a odeslání změn do repozitáře jsou samostatné kroky. Lokální příprava 0.9.6 je sama neprovádí.
