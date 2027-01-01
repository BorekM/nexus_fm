# Sestavení a vydání Nexus FM

Zdrojové vydání musí obsahovat `Cargo.toml`, `Cargo.lock`, `build.rs`, `src/`, `assets/`, `scripts/`, `packaging/`, `.cargo/`, testy, dokumentaci, `LICENSE` a `notices/`. Základní postup sestavení je v [README](../README.md).

## Kontrola změn

Verzi změň v `Cargo.toml`, obnov `Cargo.lock` přes `cargo check` a aktualizuj titulek a popis vydání v README. Kód i Windows prostředky přebírají verzi automaticky. Při změně SVG obnov ikony příkazem `sh scripts/generate-icons.sh` (ImageMagick 7), prohlédni 16px i 256px variantu a ulož všechny výstupy do zdrojů.

```sh
cargo fmt --check
cargo test --locked
cargo test --locked --no-default-features
python3 scripts/audit-licenses.py --check
cargo build --release --locked
```

Na Linuxu ještě spusť `python3 tests/terminal.py`, `python3 tests/session.py` a `python3 tests/association.py`. Když se změní `Cargo.lock`, obnov po kontrole licencí inventář přes `python3 scripts/audit-licenses.py --write` a znovu spusť kontrolu.

## Windows

Pro MSVC je potřeba Rust a Visual Studio Build Tools s Windows SDK. `build.rs` najde `rc.exe` v SDK nebo v PATH; cestu lze zadat proměnnou `RC`. Pro GNU je potřeba odpovídající MinGW linker a `windres`; jeho cestu lze zadat proměnnou `WINDRES`. Chybějící kompilátor prostředků je chybou sestavení, aby se nevydalo EXE bez ikony a metadat.

```powershell
cargo build --release --locked
.\target\release\NFM.exe --version
.\target\release\NFM.exe --about
```

V Průzkumníku ověř ikonu EXE a ve vlastnostech podrobnosti **ProductName = Nexus FM**, **FileVersion = 0.9.2**, **OriginalFilename = NFM.exe**. Spusť GUI a ověř ikonu okna, značku a dialog O aplikaci přes kliknutí i Alt+F1. Tyto nativní kontroly nelze nahradit testy egui bez okna. Program zůstává nepodepsaný, dokud není samostatně zaveden podpis vydání.

## Linux

Použij sestavení pro `x86_64-unknown-linux-gnu`. Vedle programu přibal složky `assets/` a `packaging/linux/` pro volitelnou instalaci ikony podle [uživatelské příručky](UZIVATELSKA-PRIRUCKA.md). `nexus-fm.desktop` spouští `NFM --gui` z PATH. Ověř ikonu nabídky i okna a přiřazení běžícího okna k položce nabídky na X11 a Waylandu (`app_id` / `StartupWMClass` je `nexus-fm`).

Neodvozuj minimální glibc od staršího vydání. Pro konkrétní sestavení ji zjisti například pomocí `objdump -T target/release/NFM` a zkontroluj symboly `GLIBC_*`; výsledek uveď do poznámek balíčku.

## Obsah distribučního balíčku

Vedle `NFM` nebo `NFM.exe` přibal `README.md`, `docs/`, `LICENSE`, celé `notices/` a platformní ikony. Zkontroluj oznámení standardní knihovny podle **skutečně použitého Rust toolchainu**: zdroj je v jeho `share/doc/rust/COPYRIGHT-library.html`. MinGW texty platí pro příslušný toolchain; při distribuci runtime DLL doplň jejich konkrétní oznámení. MSVC sestavení nevydávej s tvrzením, že obsahuje MinGW runtime.

Ke stažení binárního balíčku nabídni ze stejného místa také archiv odpovídajících zdrojů včetně použitých závislostí, licencí a skriptů pro sestavení. Závislosti lze připravit příkazem `cargo vendor --locked vendor` a konfigurací zdrojů, kterou příkaz vypíše. Konfiguraci připoj k `.cargo/config.toml` ve **zdrojovém balíčku**; zachovej jeho dosavadní nastavení. Z takto připravené kopie ověř `cargo build --release --locked --offline`.

Při distribuci přes síť udržuj odpovídající zdroje dostupné spolu s binárkou podle [GPL verze 3, oddílu 6](https://spdx.org/licenses/GPL-3.0-only.html). Pouhý odkaz na pohyblivou hlavní větev neoznačuje zdroje konkrétní binárky. Archiv neplň soukromými cestami z testovacího nastavení, adresářem `.git` ani build cache `target/`.

Tag, publikování vydání a odeslání změn do repozitáře jsou samostatné kroky. Lokální příprava 0.9.2 je sama neprovádí.
