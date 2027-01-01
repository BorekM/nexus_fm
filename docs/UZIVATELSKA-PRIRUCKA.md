# Nexus FM – uživatelská příručka

Nexus FM spravuje místní soubory v jednom až čtyřech panelech. Stejný program umí grafické okno i terminál a sdílí mezi nimi nastavení. Nejdřív si operace vyzkoušej ve složce s kopiemi souborů.

## Spuštění

Na Windows rozbal celý distribuční archiv a spusť `NFM.exe`. V PowerShellu:

```powershell
.\NFM.exe --gui "$HOME" "$HOME"
.\NFM.exe --tui
```

Na Linuxu rozbal archiv pro x86-64 s glibc:

```sh
chmod +x ./NFM
./NFM --gui "$HOME" /tmp
./NFM --tui
```

Grafický režim potřebuje OpenGL a X11 nebo Wayland. Bez grafického prostředí použij `--tui`. Program nepotřebuje oprávnění správce. Bez cest obnoví poslední relaci; jedna cesta otevře stejnou složku v obou panelech, dvě cesty otevřou každou zvlášť. `--help` zobrazí klávesy, `--version` verzi a `--about` údaje o aplikaci a licenci.

## První kopírování

1. Přes **Ctrl+L** otevři zdrojovou složku. Šipkami vyber soubor.
2. Přes **Tab** přepni do druhého panelu a Ctrl+L otevři cílovou složku.
3. Vrať se Tab do zdroje, stiskni **F5** a potvrď Enterem. Existující soubor se nepřepíše.
4. Pro více položek použij **Insert**, Shift se šipkami nebo Ctrl s kliknutím. F5 zkopíruje označené položky.
5. **F6** přesouvá v rámci jednoho souborového systému. Mezi disky nejdřív kopíruj, ověř obsah a potom odlož původní soubory do koše.

## Běžné úkony

| Úkon | Ovládání |
| --- | --- |
| Otevřít složku / soubor ve výchozí aplikaci | Enter nebo dvojklik |
| Vybrat jinou aplikaci | Ctrl+O |
| Náhled souboru | F3 nebo mezerník; Esc zavře |
| Přejmenovat / vytvořit složku | F2 / F7 |
| Vyhledat název v aktuální složce | Ctrl+F |
| Hledat příkaz nebo oblíbené | Ctrl+K, případně F12 |
| Přejít do postranního panelu | Alt+B; šipky, Enter, Esc |
| Nová / zavřená záložka | Ctrl+T / Ctrl+W |
| Zobrazit skryté soubory | Ctrl+H |
| Nastavení a vlastní zkratky | F11; Tab přepne do editoru zkratek |
| Nápověda / O aplikaci | F1 / Alt+F1 |
| Ukončit | F10 nebo q na hlavní obrazovce |

V paletě Ctrl+K zadej `>O aplikaci` pro údaje o verzi a licenci. Stejný dialog otevře kliknutí na značku Nexus FM vlevo nahoře. Zkratky platí na hlavní obrazovce. Pokud klávesu zachytí terminál nebo správce oken, vyhledej příkaz v paletě.

**Alt+T** otevře shell. V grafickém okně se vrátíš k souborům kliknutím na panel; Alt+T shell skryje. V terminálovém režimu napiš `exit` pro návrat do správce.

## Koš a obnova

**F8 / Delete** po zadání **ANO** přesune položku do skryté podsložky `.NFM-trash` vedle původního souboru. Koš není systémový a zabírá místo. **F9** vrátí poslední odložení v aktuální relaci. **Ctrl+Z** vrací poslední přesun, přejmenování nebo odložení po jednotlivých položkách; nevrací kopírování ani vytvoření souboru.

Po restartu zobraz skryté soubory přes Ctrl+H a otevři `.NFM-trash`. Ve složce s číselným identifikátorem najdeš odloženou položku, kterou můžeš přesunout zpět pomocí F6. Při práci s důležitými daty měj samostatnou zálohu.

## Nastavení

Na Windows jsou soubory obvykle v `%APPDATA%\NFM`, na Linuxu v `$XDG_CONFIG_HOME/NFM`, obvykle `~/.config/NFM`. Nastavení otevře F11. Ukládají se předvolby, oblíbené, přiřazení aplikací a při běžném ukončení také relace. Cesty a názvy v relaci jsou čitelné bez šifrování.

Při problému s obnovou spusť program s explicitními cestami a přes F11 vypni **Obnovit poslední relaci**. Před ručními změnami nastavení ukonči všechny instance a složku nastavení zálohuj. Odinstalování programu samo o sobě neodstraní nastavení ani lokální koše.

## Ikona v nabídce Linuxu

Ze zdrojové složky po sestavení lze nainstalovat program a značku pro aktuálního uživatele:

```sh
install -Dm755 target/release/NFM "$HOME/.local/bin/NFM"
install -Dm644 packaging/linux/nexus-fm.desktop "${XDG_DATA_HOME:-$HOME/.local/share}/applications/nexus-fm.desktop"
install -Dm644 assets/nexus-fm.svg "${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/scalable/apps/nexus-fm.svg"
for size in 16 24 32 48 64 128 256 512; do
    install -Dm644 "assets/nexus-fm-$size.png" "${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/${size}x${size}/apps/nexus-fm.png"
done
```

`$HOME/.local/bin` musí být v `PATH` grafické relace. Pokud se položka nezobrazí hned, odhlas se a přihlas. Nainstalovanou kopii používej spolu s dostupnou dokumentací, licencí a notices z původního balíčku.

## Řešení problémů a hlášení chyb

- Při chybě grafického okna zkus `--tui` a uveď, zda používáš X11 nebo Wayland.
- Pro TUI použij alespoň 54 × 11 znaků, pro běžnou práci 120 × 30. Některé klávesy vyžadují Fn nebo alternativu přes paletu příkazů.
- Při chybě kopírování zkontroluj volné místo, oprávnění a existenci cíle. Přerušená kopie může zanechat pracovní soubor `.NFM-part-…`.
- Náhledy podporují text UTF-8 a JPEG, PNG, WebP, GIF; PDF a kancelářské dokumenty se otevírají externě.

Chybu nahlas v [repozitáři Nexus FM](https://github.com/BorekM/nexus_fm/issues). Přilož výstup `NFM --version`, systém, režim GUI/TUI, kroky k zopakování a přesné chybové hlášení. Soukromé cesty a názvy souborů před zveřejněním nahraď příkladem.

Úplný přehled funkcí, omezení kopírování a ukládání dat je v [README](../README.md). Podmínky použití jsou v [LICENSE](../LICENSE), licence knihoven a fontů v [notices](../notices/README.md).
