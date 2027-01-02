# N+1 FM 1.0.0

[English](README.md) | **Čeština**

<img src="assets/n1fm.svg" width="96" height="96" alt="Logo N+1 FM">

Český vícepanelový správce místních souborů pro Windows a Linux. Jeden program nabízí grafické okno i režim pro terminál. Obě rozhraní používají společné souborové operace a většinu klávesových zkratek.
Vytvořen s AI.

[Rychlá uživatelská příručka](docs/UZIVATELSKA-PRIRUCKA.md) · [Licence](LICENSE) · [Přehled licencí knihoven](notices/README.cs.md) · [Identita a ikony](docs/IDENTITA.md) · [Postup vydání](docs/VYDANI.md)

Oficiální název je **N+1 FM**, grafický zápis **N+1FM** a plný název **N+1 File Manager**. Výslovnost: **En plus jedna ef em**. Na Windows spouštěj **`n1fm.exe`**, na Linuxu **`n1fm`**; terminálový režim zapne **`n1fm --tui`**. Repozitář GitHub a Rust crate se jmenují **`n1fm`**. Dosavadní nastavení a pracovní soubory zůstávají kompatibilní.

## Jazyk

Výchozí je angličtina. **F11 → General → Language / Jazyk** přepne na **Češtinu** a uloží volbu pro příští spuštění. Zpět přepneš přes **F11 → Obecné → Jazyk / Language**. Parametr `--lang en` nebo `--lang cs` přepíše jazyk jen pro dané spuštění, včetně `--help`, `--about` a kontroly aktualizací. Volba je v souboru `language.v1` vedle ostatních nastavení a nepřenáší se profilem `.nfm`. V angličtině přesun do koše vyžaduje `YES`, v češtině dál `ANO`.

Dokumentace má nahoře odkazy **English | Čeština**, které fungují na GitHubu i v místní čtečce Markdown. Její jazyk se přepíná samostatně, bez vazby na nastavení aplikace. Původní právní texty licencí zůstávají beze změny.

## 0.9.6 – Aktualizace a distribuce

- [x] Společný workflow pro sestavení a testy Windows a Linuxu, příprava konceptu vydání z tagu.
- [x] Ruční kontrola nové stabilní verze a volitelné upozornění při spuštění, ve výchozím stavu vypnuté.
- [x] Ověřování velikosti a SHA-256 stažených souborů proti GitHub Release.
- [x] Zálohy konfigurace a migrace předvoleb se zachováním původních dat.
- [x] [Historie změn – CHANGELOG](CHANGELOG.cs.md).

Ve **F11 → Aktualizace** zkontroluješ vydání a otevřeš jeho stránku. Zálohu vytvoříš přes **F11 → Profily → Zálohovat konfiguraci**. [Podrobný postup aktualizace, integrity a obnovy konfigurace](docs/AKTUALIZACE.md).

## 0.9.4 – Distribuce pro Linux

- [x] DEB pro Debian, Ubuntu a Mint, RPM pro Fedoru a openSUSE.
- [x] AppImage a přenosný TAR.GZ pro Linux x86-64 s glibc 2.35 nebo novější.
- [x] Položka N+1 FM v nabídce aplikací a příkaz `n1fm`.
- [x] Kontextové nabídky Dolphin a Nemo; uživatelská integrace Nautilu a Thunaru.
- [x] Správa integrace pomocí `n1fm --integrate`, volitelně `--thunar`, a `n1fm --unintegrate`.

[Instalace, podporovaná prostředí a sestavení Linux balíčků](docs/DISTRIBUCE-LINUX.md). Výstupy sestavení jsou v `dist/linux/` včetně kontrolních součtů. Instalace DEB/RPM zachová nastavení a nemění výchozí správce souborů.

## 0.9.3 – Instalátor pro Windows

- [x] EXE průvodce v češtině a angličtině s výběrem adresáře.
- [x] Instalace pro aktuálního uživatele bez požadavku na administrátorská práva.
- [x] Zástupce v nabídce Start a volitelně na ploše.
- [x] Volitelné přidání do uživatelského PATH.
- [x] Volitelná kontextová nabídka **Otevřít v N+1 FM** pro složky, disky a pozadí Průzkumníka.
- [x] Aktualizace se zachováním nastavení a ochrana před přepsáním běžící aplikace.
- [x] Odinstalátor se zachováním uživatelských dat.
- [x] Příprava podepisování aplikace, instalátoru a odinstalátoru přes Windows SDK SignTool.

[Instalace, sestavení a podepisování Windows balíčku](docs/INSTALATOR-WINDOWS.md). Běžné sestavení instalátoru je nepodepsané; podepsání vyžaduje dostupný certifikát. Nativní ověření instalace provádí samostatný workflow `Windows installer`.

## 0.9.2 – Identita aplikace

- [x] Logo N+1 FM a společná ikona okna i záhlaví.
- [x] Ikony Windows ICO a Linux SVG/PNG včetně souboru `.desktop`.
- [x] Dialog **O aplikaci N+1 FM** přes Alt+F1, kliknutí na značku nebo paletu příkazů. Pro příkazový řádek slouží `--about`.
- [x] Vlastní kód, dokumentace a nové logo pod licencí **GPL-3.0-only**, úplný text v `LICENSE`.
- [x] Inventář a kontrola deklarovaných licencí používaných knihoven pro Linux a Windows; postup a rozsah v `notices/README.md`.
- [x] Verze 0.9.2, společný zobrazovaný název a metadata Windows odvozená z Cargo.toml.
- [x] Česká uživatelská příručka a dokumentovaný postup sestavení a vydání.

Nativní ověření ikony a vlastností EXE na Windows je součástí [postupu vydání](docs/VYDANI.md). Tato verze nemění formát uložených dat.

Copyright (C) 2026–2027 přispěvatelé N+1 FM. Program můžeš šířit a upravovat podle GPL verze 3. Je poskytován bez záruky. Knihovny a fonty si zachovávají své vlastní licence uvedené v `notices/`.

## Spuštění

Rozbal archiv pro svůj systém. Hotový program nepotřebuje Rust ani oprávnění správce. Při prvním spuštění si vyzkoušej kopírování na testovací složce.

### Windows 10 nebo 11, x64

Spusť `n1fm-1.0.0-windows-x64-setup.exe`. Průvodce předvolí `%LOCALAPPDATA%\Programs\N+1 FM`, dovolí vybrat jiný dostupný adresář a nevyžaduje správce. Zástupce najdeš v nabídce Start; plocha, PATH a nabídka složek jsou volby průvodce. Novější instalátor spouštěj přes existující instalaci. Odinstalaci najdeš v Nastavení Windows → Aplikace; nastavení N+1 FM se zachová.

U přenosného archivu otevřeš grafické okno dvojklikem na n1fm.exe. Spolu s ním se může zobrazit konzole, kterou nech otevřenou. V PowerShellu můžeš použít jeden z příkazů

```powershell
.\n1fm.exe --gui "$HOME" "$HOME"
.\n1fm.exe --tui
```

Program není digitálně podepsaný. Pokud máš vypnutou podporu OpenGL nebo spouštíš program na serveru, použij terminálový režim.

### Linux, x86-64 s glibc

Pro Debian, Ubuntu a Mint nainstaluj DEB; pro Fedoru nebo openSUSE použij RPM. Po instalaci spusť aplikaci z nabídky nebo příkazem `n1fm`. Podrobný postup je v [linuxové příručce](docs/DISTRIBUCE-LINUX.md).

Přenosný archiv rozbal, otevři v něm terminál a spusť:

```sh
./n1fm --gui "$HOME" /tmp
./n1fm --tui
```

Pro práci přes SSH použij `n1fm --tui`. Grafické okno vyžaduje X11 nebo Wayland a funkční OpenGL. DEB/RPM zajistí knihovny přes správce balíčků; AppImage a TAR.GZ přibalují společné knihovny X11, Wayland a xkbcommon. Grafické ovladače zůstávají systémové. Bez parametrů program zvolí grafické rozhraní, pokud je nastavená proměnná DISPLAY nebo WAYLAND_DISPLAY, jinak terminálový režim. Balíčky 1.0.0 vyžadují glibc 2.35 nebo novější; nejsou určeny pro čistý musl.

### Volba složek a režimu

Bez zadaných cest se obnoví poslední relace, případně výchozí složky. Při prvním spuštění se otevře aktuální složka. S jedním argumentem se oba otevřou v zadané složce. Můžeš také uvést dvě různé existující složky. Například `.\n1fm.exe --gui "C:\Prace" "D:\Zalohy"`. K dispozici jsou i přepínače `--help`, `--version` a `--about`. Pro terminál použij alespoň 54 sloupců a 11 řádků.

## Otevřít v…

1. Vyber soubor a stiskni **Ctrl+O**. V grafickém okně můžeš také kliknout na soubor pravým tlačítkem a vybrat **Otevřít v…**. V obou režimech otevře **Alt+O** kontextovou nabídku vybrané položky. Najdeš v ní také **Otevřít v…**. Stejnou akci můžeš vyhledat v paletě příkazů přes Ctrl+K.
2. Pro trvalé přiřazení zaškrtni před výběrem aplikace **Vždy používat tento program**. V terminálu i v okně políčko přepneš klávesou **F2** nebo kliknutím. Bez zaškrtnutí se program použije jen jednou a případná starší volba zůstane uložená.
3. Začni psát název programu, vyber ho šipkami a potvrď Enterem. Kliknutím na program ho spustíš přímo. Esc zavře nabídku beze změny. Při vícenásobném výběru se otevře jen soubor pod kurzorem.

**Enter a dvojklik** příště použijí uložený program pro stejnou příponu ve všech složkách. Rozhoduje poslední přípona bez ohledu na velikost písmen. Například .txt a .TXT se počítají stejně, u souboru archiv.tar.gz rozhoduje .gz. Soubory bez přípony lze otevřít v jiném programu pouze jednorázově.

Přiřazení platí jen v N+1 FM a zůstane uložené i po restartu. Okno i terminál sdílejí podsložku associations v nastavení uživatele. Výchozí aplikace operačního systému se nezmění. Uloženou aplikaci uvidíš na prvním místě. Pro změnu znovu použij **Ctrl+O**, zaškrtni políčko a vyber jiný program. Pro návrat k systémové volbě stiskni v nabídce **F4** nebo klikni na **Zrušit přiřazení**. Tím se soubor neotevře.

Na Windows nabídka zobrazuje programy registrované pro příponu. Položka **Další aplikace ve Windows…** otevře systémový dialog pro jednorázový výběr. Na Linuxu se aplikace vyhledávají pomocí gio a souborů .desktop. V obou systémech můžeš zadat úplnou cestu k programu bez uvozovek a parametrů, i když obsahuje mezery. Vybraný soubor se předá jako jediný argument.

V terminálu otevře kontextovou nabídku také Alt s pravým tlačítkem myši, pokud terminál tuto kombinaci předá. Samotné pravé tlačítko dál mění označení položky.

## Postranní panel a výchozí aplikace

- **Alt+B** přesune ovládání do postranního panelu v grafickém okně i v terminálu. Skrytý panel se ukáže dočasně. V malém terminálu překryje část výpisu. **Ctrl+B** dál přepíná jeho trvalé zobrazení.
- Šipkami ↑ a ↓ vyber umístění. Home a End přejdou na začátek a konec, PgUp a PgDn přeskočí několik řádků. Enter otevře vybranou složku v aktivním panelu. Položka Oblíbené otevře výběr uložených cest. Esc, Tab, → nebo opětovné Alt+B vrátí ovládání ke stejnému výběru souborů.
- Pokud terminál zachytí Alt+B, stiskni Ctrl+K nebo F12, vyhledej příkaz „Přejít do postranního panelu“ a potvrď ho. Když je v okně aktivní příkazový řádek, nejprve se vrať do správce pomocí Alt+T.
- **Enter** a dvojklik otevřou vybraný soubor v uložené aplikaci pro danou příponu, jinak ve výchozí aplikaci systému. Složky se stále otevírají přímo ve správci. Při vícenásobném výběru se otevře jen položka pod kurzorem. U spustitelných souborů může systém program spustit. Pro rychlý náhled souboru v N+1 FM použij **F3** nebo **mezerník**.
- Pro systémové přiřazení se na Windows používá ShellExecuteW a na Linuxu xdg-open. Pokud tento nástroj chybí, zkusí se gio open. Při práci přes SSH se aplikace spouští na počítači, kde běží N+1 FM. Grafické aplikace potřebují přístup ke grafickému prostředí. Otevření souboru nemění jeho přiřazení.

## Terminálové rozhraní

Ve složce s rozbaleným programem spusť v PowerShellu `.\n1fm.exe --tui` nebo v Linuxu `./n1fm --tui`. Oba režimy jsou součástí jednoho programu.

- Stiskni **3** a pohybuj se šipkami. Vedle výpisu uvidíš obsah složky, začátek textu nebo obrázek vykreslený barevnými znaky. Mezerník otevře větší náhled, Esc jej zavře a **2** vrátí dva panely. **1** zobrazí jediný panel a **4** čtyři panely. Při výšce pod 18 řádků se ze čtyř zobrazuje jen aktivní panel.
- Záložky v každém panelu mají názvy. Ctrl+T vytvoří další, Alt+N a Alt+P mezi nimi přepínají. Ctrl+W záložku zavře a Alt+R ji obnoví.
- Ctrl+G přepíná seznam a kompaktní mřížku názvů. V mřížce slouží šipky k pohybu, Enter otevře položku a Backspace přejde výš. Alt+S cyklicky řadí podle názvu, velikosti nebo data. Datum se vypisuje od šířky panelu 61 znaků.
- Od rozměrů 106 × 16 znaků se ve výchozím nastavení zobrazí postranní panel. Ctrl+B ho přepíná. Ctrl+D uloží oblíbenou složku. Přes Ctrl+K a znak @ se k ní dostaneš i v menším okně. Pro běžnou práci doporučujeme rozměry alespoň 120 × 30 znaků.
- Ctrl+J nebo Alt+J přepne světlý a tmavý motiv. Terminál by měl používat UTF-8 a podporovat 256 barev. Při nastaveném COLORTERM=truecolor nebo 24bit a na Windows používají náhledy plné RGB barvy. Při nastavené neprázdné proměnné NO_COLOR se místo barev použije šrafování. Rozlišení obrázku závisí na počtu znaků.
- Kliknutím aktivuješ položku a dvojklikem ji otevřeš. Pravé tlačítko nebo Ctrl s kliknutím přepne označení, Shift s kliknutím vybere rozsah. Prostřední tlačítko otevře složku v nové záložce nebo zavře záložku pod kurzorem. Kolečko mění výběr po třech řádcích. Klikat lze i na cestu, záhlaví, postranní panel a spodní příkazy. Podpora závisí na tom, zda terminál předává události myši.
- Pokud terminál zachytí Ctrl+K, otevři paletu příkazů přes F12. Alt+H, Alt+I a Alt+M zastupují Ctrl+H, Ctrl+I a Ctrl+M. Vlastní zkratky upravíš přes F11 a potom Tab.

## Rychlá prohlídka

1. V levém panelu přejdi přes Ctrl+L do složky se soubory. Pomocí Tab přejdi doprava a otevři jinou cílovou složku. Klávesou Tab se vrať.
2. Vyber soubor a mezerníkem otevři náhled. Mezi položkami se pohybuj pomocí ← a →. Stiskni Esc.
3. Pro výběr více souborů použij Insert, Shift se šipkami nebo Ctrl+M a masku `*.jpg`. Ve správci můžeš použít i Ctrl s kliknutím a Shift s kliknutím.
4. Stiskni F5 a potvrď kopii klávesou Enter. Stejnou operaci můžeš provést přes Ctrl+C, Tab a Ctrl+V. U jediné položky můžeš při potvrzení změnit jméno. Existující soubor se nepřepíše.
5. Otevři Ctrl+K. Zadej třeba `>Nová složka`, šipkami vyber příkaz a potvrď jej. Pro oblíbené zadej `@`. Bez předpony hledáš v příkazech, jejich zkratkách, oblíbených a názvech v aktuální složce.

## Grafické okno

- Aktivní záložku poznáš podle mátového proužku. Dvojklik otevře složku nebo předá soubor výchozí aplikaci. Prostřední tlačítko otevře složku na nové záložce nebo zavře záložku. Pravým tlačítkem otevřeš nabídku akcí.
- Levá lišta obsahuje dostupné běžné složky, úložiště, oblíbené a nedávná umístění. Kliknutím na cestu zadáš jinou složku. Hvězdička uloží nebo odebere aktuální složku. Rozložení okna, motiv a záložky platí pro aktuální spuštění.
- Ctrl+G přepíná seznam a mřížku pro každou záložku. Ve složkách s převahou obrázků se mřížka může zapnout automaticky. V seznamu klikni na záhlaví pro řazení podle jména, velikosti nebo data. V mřížce slouží šipky k pohybu, Enter otevře položku.
- Miniatury a větší náhledy podporují JPEG, PNG, WebP a GIF jako statický obrázek. Limit je 64 MiB a 12 000 bodů na stranu, velké obrázky může dále omezit paměť dekodéru. Textový náhled zobrazí nejvýše 64 KiB v UTF-8. PDF a kancelářské formáty nemají vlastní prohlížeč.
- Přetažením do protějšího panelu připravíš kopírování, s přidrženým Shift přesun. Cílem je otevřená složka panelu i při puštění nad podsložkou. Ve čtyřech panelech spolu pracují vždy dva sousedé v jednom řádku.
- Ctrl+3 zobrazí vedle aktivního panelu náhled. Ctrl+2 vrátí dvoupanelové rozložení. Pro pohodlnou práci se čtyřmi panely a terminálem doporučujeme alespoň 1100 × 750 bodů.

## Příkazový řádek

Alt+T v okně otevře příkazový řádek v aktivní složce. Ve výchozím nastavení používá cmd.exe na Windows a proměnnou SHELL nebo /bin/sh na Linuxu. Po otevření přijímá klávesy shell. Ctrl+C v něm přeruší běžící příkaz. Kliknutím na panel souborů se vrátíš k ovládání správce. Alt+T terminál skryje a znovu zobrazí, příkaz `exit` relaci ukončí. Při změně složky v panelu se adresář již spuštěného shellu nemění. Výstup je základní jednobarevný text, pro náročné celoobrazovkové aplikace použij samostatný terminál.

V režimu --tui spustí Alt+T shell přímo v terminálu. Pomocí `exit` se vrátíš do správce. Některé terminály zachytí Ctrl+Tab nebo nerozliší Ctrl+H od Backspace, Ctrl+I od Tab či Ctrl+M od Enter. Příslušnou akci můžeš vybrat přes Ctrl+K. Na notebooku mohou funkční klávesy vyžadovat Fn.

## Výchozí klávesy

```text
RYCHLÝ PŘÍSTUP
Ctrl+K          Příkazy, soubory a oblíbené
                > jen příkazy, @ jen oblíbené
Ctrl+F nebo /   Najít název v aktuální složce
Ctrl+L          Zadat cestu (~ je domovská složka)
Alt+B           Přejít do postranního panelu
                ↑ ↓ vybrat, Enter otevřít, Esc zpět
Ctrl+D          Přidat nebo odebrat oblíbenou složku
Ctrl+H          Zobrazit nebo skrýt skryté soubory
Ctrl+R          Obnovit výpisy
Alt+T           Terminál (exit ukončí shell)
F1 nebo ?       Nápověda
Alt+F1          O aplikaci N+1 FM (také kliknutí na název)
                Příkazový řádek: --help, --version, --about
F11             Nastavení · Relace a předvolby
q nebo F10      Ukončit správce z hlavní obrazovky

POHYB A ZÁLOŽKY
Tab / Shift+Tab Další / předchozí panel
Ctrl+1, 2, 4    Jeden, dva nebo čtyři panely
Ctrl+3          Náhled vedle seznamu
Ctrl+T / Ctrl+W Nová záložka / zavřít záložku
Ctrl+Shift+T    Obnovit zavřenou záložku
Ctrl+Tab        Další záložka (také Alt+N)
Ctrl+Shift+Tab  Předchozí záložka
Alt+← / Alt+→   Zpět / vpřed
↑ ↓ nebo k j    Pohyb ve výpisu
Home / End      První / poslední
PgUp / PgDn     O stránku
Enter           Otevřít složku nebo soubor ve výchozí aplikaci
Ctrl+O          Otevřít v… (vybrat aplikaci)
                F2  Vždy používat tento program v N+1 FM
                    Platí pro stejnou příponu i po restartu.
                F4  Zrušit uložené přiřazení pro příponu
                Bez zaškrtnutí platí volba jen jednou.
Alt+O           Kontextová nabídka vybrané položky
F3 / mezerník   Náhled souboru, ← → procházejí soubory
Backspace       O úroveň výš (také Alt+↑)
Alt+Enter       Vlastnosti

VÝBĚR A SOUBORY
Insert          Přepnout označení a přejít dál
Shift+↑ / ↓     Označit rozsah
Ctrl+A / Ctrl+I Označit vše / obrátit výběr
Ctrl+M          Vybrat podle masky, např. *.jpg
Ctrl+C / Ctrl+X Kopírovat / vyjmout v N+1 FM
Ctrl+V          Vložit do aktivní složky po potvrzení
Ctrl+Z          Vrátit přesun, přejmenování či koš po jedné položce
F2              Přejmenovat jednu položku
F4              Nový prázdný soubor
F5 / F6         Kopírovat / přesunout do protějšího panelu
F7              Nová složka (také Ctrl+Shift+N)
F8 nebo Delete  Do .NFM-trash po zadání ANO
F9              Vrátit poslední odložení v této relaci
Esc             Zrušit výběr a vyčistit schránku N+1 FM

ZOBRAZENÍ
Alt+S           Řadit podle názvu, velikosti nebo data
Ctrl+G          Seznam / mřížka
Ctrl+J          Světlý / tmavý motiv
Ctrl+B          Skrýt nebo zobrazit postranní panel

GRAFICKÉ OKNO
Ctrl + kolečko  Změnit velikost dlaždic (také Ctrl +/−)
Ctrl+0          Výchozí velikost dlaždic

TERMINÁL
1 / 2 / 3 / 4   Panely jako u Ctrl+1 až Ctrl+4
F12             Paleta příkazů (také Ctrl+K)
Alt+J           Přepnout světlý a tmavý motiv
Alt+M / I / H   Maska / obrátit výběr / skryté soubory
Alt+N / P / R   Další / předchozí / obnovit záložku
Pravé tlačítko  Označit nebo odznačit položku
Alt + pravé     Kontextová nabídka
Dvojklik        Otevřít položku
Kolečko         Pohyb po třech řádcích
Stálá lišta od 106 × 16, Alt+B funguje i v menším okně.

NASTAVENÍ   F11
← →             Změnit sekci
↑ ↓             Vybrat položku
Enter           Změnit nebo potvrdit
Tab             Přejít do editoru zkratek a zpět
Esc             Zrušit potvrzení nebo zavřít
Obecné          Obnovit poslední relaci, výchozí složky, Jazyk / Language
Vzhled          Motiv, lišta, písmo a hustota v okně
Panely          Rozložení, mřížka, řazení, sloupec data
Aplikace        Zobrazit a zrušit uložená přiřazení
Terminál        Vybrat shell pro příští spuštění
Operace         Název kopie a ochrana koše
Profily         Přenos předvoleb (.nfm), záloha konfigurace
Aktualizace     Kontrola verze, volitelné upozornění, stránka vydání

AKTUALIZACE A ZÁLOHY Z PŘÍKAZOVÉ ŘÁDKY
--check-update           Zkontrolovat zveřejněnou stabilní verzi
--verify-download SOUBOR Ověřit SHA-256 a velikost přes GitHub Release
--backup-config          Vytvořit zálohu konfigurace a vypsat její cestu
--lang en|cs             Jazyk pro toto spuštění (také --lang=cs)
Výchozí jazyk: angličtina. F11 → Obecné → Jazyk / Language uloží volbu.

NASTAVENÍ ZKRATEK   F11 a potom Tab
Piš název akce nebo zkratku. Ctrl+U vyčistí hledání.
↑ ↓             Vybrat akci
Enter           Začít změnu, stiskni novou kombinaci
Enter / Esc     Uložit / zrušit návrh
F2 / Delete     Obnovit výchozí / odebrat zkratku
F9              Obnovit vše po potvrzení
Esc             Zavřít nastavení

DIALOGY
Ctrl+U          Vyčistit vstup
Enter / Esc     Potvrdit / zrušit
Esc při kopii   Zastavit, pracovní kopie může zůstat

Pokud terminál zachytí zkratku, vyhledej akci přes Ctrl+K.
```

## Nastavení a obnova relace

**F11** otevře nastavení v grafickém okně i v terminálu. V okně můžeš také kliknout na ozubené kolečko vpravo nahoře. V terminálu najdeš ve stejném rohu **Nastavení**. Pokud F11 zachytí terminál, použij paletu příkazů přes Ctrl+K nebo F12 a vyhledej „Nastavení“.

Šipky vlevo a vpravo mění sekci, nahoru a dolů vybírají položku. Enter nebo kliknutí změní hodnotu. Pokud se zobrazí dotaz, Enter ho potvrdí a Esc zruší. Běžné předvolby se ukládají hned. Esc zavře nastavení.

### Obecné

Obnova relace je při prvním spuštění zapnutá. Při běžném ukončení přes F10, q nebo zavření grafického okna se uloží složky a pořadí záložek včetně aktivní záložky každého panelu, režim seznamu či mřížky, řazení, skryté soubory, kurzor aktivní záložky v každém panelu, rozložení, aktivní panel, motiv a postranní lišta. Okno i terminál na stejném účtu sdílejí poslední uloženou relaci. Při souběžném používání rozhoduje poslední běžně ukončená instance. Po pádu ani vynuceném ukončení se nová relace nemusí uložit.

Při spuštění s jednou nebo dvěma cestami mají zadané složky přednost před relací. Nedostupné záložky se přeskočí. Pokud pro panel žádná nezbývá, použije se jeho výchozí složka nebo pracovní adresář. Volba **Nastavit výchozí složky** si po potvrzení zapamatuje první dva panely.

**F11 → Obecné → Obnovit poslední relaci** umožní obnovu vypnout. Po potvrzení se odstraní uložená relace. Výchozí složky lze smazat zvlášť. Soubor session.v1 obsahuje místní cesty a názvy vybraných položek v nešifrované podobě. Neobsahuje obsah souborů, schránku, označené skupiny, dialogy, historii shellu ani rozpracované operace. Předvolby se ukládají do preferences.v2 ve stejné složce jako keys.txt.

### Další sekce

- **Vzhled** přepíná světlý a tmavý motiv, postranní lištu, velikost písma názvů a hustotu řádků v grafickém okně. Velikost písma a rozteč v terminálu řídí jeho emulátor.
- **Panely** mění rozložení, zobrazení aktuální a nových záložek, řazení, skryté soubory a viditelnost data. Uložená relace má při spuštění přednost před výchozími hodnotami.
- **Aplikace** zobrazuje uložená přiřazení podle přípony. Enter nabídne odstranění přiřazení. Nový program vyber u souboru pomocí Ctrl+O.
- **Terminál** přepíná dostupné shelly. Vedle výchozího shellu se na Windows nabízí Windows PowerShell a PowerShell 7, na Linuxu sh, bash a zsh ze složky /bin. Změna se projeví při dalším spuštění shellu.
- **Operace** mohou při kopírování jedné položky navrhnout volný název s číslem. Existující soubory se nepřepisují. Přesun do koše vyžaduje ANO nebo jej lze úplně zablokovat.
- **Profily** exportují vzhled, aktuální nastavení panelů a volby operací do nového souboru NFM-profile.nfm v aktivní složce. Pro import nejprve vyber soubor .nfm v seznamu a pak v nastavení potvrď import. Profil neobsahuje cesty, relaci, zkratky, shell ani přiřazené aplikace.

### Nastavení klávesových zkratek

Po otevření nastavení stiskni **Tab** nebo klikni na **Klávesové zkratky**. Tab v seznamu zkratek se vrátí na hlavní stránku nastavení.

1. Začni psát název akce nebo zkratku. Názvy můžeš hledat i bez diakritiky, například „otevrit v“. Ctrl+U vyčistí hledání.
2. Vyber řádek šipkami a stiskni **Enter** nebo na řádek klikni.
3. Stiskni novou kombinaci. Třeba pro výměnu zkratek kontextové nabídky a „Otevřít v…“ vyber kontextovou nabídku a stiskni Ctrl+O.
4. Zkontroluj návrh. U obsazené zkratky se zobrazí i druhá akce. **Enter** změnu uloží, **Esc** ji zruší. Dalším Esc se vrátíš k souborům.

V seznamu použij **F2** pro návrat k výchozí zkratce vybrané akce, **Delete** pro odebrání zkratky a **F9** pro obnovení všech výchozích zkratek. Každou z těchto změn potvrď Enterem. Obnovení všech zkratek odstraní také ručně přidané alternativy k uvedeným akcím. Ostatní nastavení a přiřazení aplikací zůstanou zachovaná.

Zkratky platí pro hlavní obrazovku správce. Dialogy a aktivní příkazový řádek mají vlastní ovládání. F11, Esc a některé navigační klávesy jsou vyhrazené. Nastavení zachytí kombinaci tak, jak ji předá systém nebo terminál. Před potvrzením vždy zkontroluj zobrazenou klávesu. Nápověda F1 uvádí upravené zkratky před přehledem výchozích kláves.

Změny se projeví okamžitě v aktuální instanci. Pokud máš současně otevřené další okno nebo terminál, otevři v něm nastavení znovu, aby načetlo změny. Když někdo mezitím změní soubor se zkratkami, správce tě upozorní a změny nepřepíše.

### Uložení nastavení

Nastavení je ve složce `%APPDATA%\NFM` na Windows nebo `$XDG_CONFIG_HOME/NFM` na Linuxu (obvykle `~/.config/NFM`). Oblíbené složky se ukládají do `favorites.txt`. Editor ukládá zkratky ve stejné složce do souboru `keys.txt` v UTF-8. Na levé straně uveď novou kombinaci a na pravé výchozí klávesu příkazu. Dodrž velikost písmen. Ruční změny se načtou při otevření nastavení nebo při spuštění.

```text
Alt+F=Ctrl+F
Alt+M=Ctrl+M
Alt+H=Ctrl+H
```

Tím přidáš alternativy pro hledání, výběr podle masky a zobrazení skrytých souborů. Prázdná pravá strana vypíná původní klávesu. Nabídky ukazují hlavní zkratku akce.

## Co se děje s daty

- Nejdřív vyzkoušej operace na kopiích. Program nezamyká zdroj proti změnám jinými procesy. Pracuj v důvěryhodných složkách a během kopírování obsah neměň.
- Ctrl+C, Ctrl+X a Ctrl+V pracují s interní schránkou souborů N+1 FM. Vyjmutí přesune položky až po potvrzení vložení. Při hromadném kopírování a přesunu se předem ověří cílová jména. Při další chybě během dávky zůstávají dokončené položky na místě.
- Ctrl+Z vrací přesun, přejmenování nebo odložení do koše vždy po jedné položce a pouze v aktuálním spuštění. Kopírování ani vytvoření souboru nevrací. Historie používá cesty, proto ji nepoužívej po výměně souborů jiným programem.
- F8 přesune položku do podsložky `.NFM-trash` ve stejné složce. Tento koš je oddělený od systémového koše a zabírá místo na disku. Po ukončení můžeš pomocí Ctrl+H zobrazit a otevřít `.NFM-trash`, vybrat složku s číselným identifikátorem a přesunout položku zpět klávesou F6. Automatické vyprazdňování není zapnuté.
- Kopie se nejprve ukládá do `.NFM-part-…` v cílové složce. Po chybě nebo přerušení tam může zůstat pracovní kopie. Hotová kopie získá zvolené jméno až po úspěšném dokončení. Během operace je dostupné jen zrušení, které se projeví po dokončení aktuálního čtení či zápisu.
- F6 podporuje přesun v rámci jednoho souborového systému. Mezi disky použij F5 a původní položku odlož až po kontrole kopie. Zápis vyžaduje podporu přejmenování bez přepsání cíle.
- Kopírování nezachovává všechna metadata, oprávnění ACL ani časové značky. Symbolické odkazy, speciální soubory a struktury hlubší než 96 úrovní kopírování zastaví. Pro nové názvy se používají pravidla společná oběma systémům.
- Nastavení, zkratky, oblíbené složky a přiřazení programů se čtou jen z běžných souborů do 8 MiB. Modul `src/storage.rs` zapisuje změny do dočasného souboru ve stejné složce a hotový soubor přejmenuje. Symbolický odkaz místo konfiguračního souboru se při čtení odmítne.

## 0.9.1 – Stabilizace a kontrola kódu

Program se nyní jmenuje **N+1 FM**. Pokud ještě neexistuje složka nastavení `NFM`, program použije původní složku a načte i starší relaci. Nové soubory odkládá do `.NFM-trash`. Pokud existuje jen původní koš, otevře ho i tlačítko koše. Jsou-li ve složce oba, původní koš najdeš po zobrazení skrytých položek přes Ctrl+H.

Verze opravuje zápis oblíbených do nesprávného profilu, rozdělení českého znaku na hranici 64 KiB náhledu a čekání vestavěného terminálu Windows na úvodní polohu kurzoru. Kopírování používá jeden 128KiB blok pro celý strom a kontroluje počet přečtených bajtů před zveřejněním kopie. Fronta hotových obrázků čekajících na vykreslení pojme nejvýše dva výsledky.

| Lokální kontrola | Windows x64, sestavení 26300 | Ubuntu 24.04, WSL 2 |
| --- | ---: | ---: |
| Rust | 1.101.0 | 1.88.0 |
| Výchozí testy včetně GUI | 53 + 1 v ConPTY | 56 |
| Testy bez výchozích funkcí | 36 | 38 |
| Kopie 128 MiB včetně synchronizace | 157 ms | 320 ms |
| Výpis a řazení 10 000 souborů | 14 ms | 49 ms |
| Špičková rezidentní paměť zátěžového testu | 11,0 MiB | 9,4 MiB |

Dřívější testy Windows pokrývaly původní identitu a kompatibilitu dat. Pro N+1 FM zopakuj nativní kontroly vydání Windows.

Časy jsou orientační výsledky jednoho běhu v testovacím profilu na místních dočasných souborových systémech. Zátěžový test běží samostatně, ověřuje celý obsah kopie a nezahrnuje paměť grafického okna. Spustíš ho příkazem `cargo test --locked large_file_and_directory -- --ignored --nocapture`. Počítej s přibližně 256 MiB volného místa a 10 000 malými soubory.

- Testy pokryly české názvy a cesty delší než 260 znaků včetně přesunu do koše a obnovy. Na Windows ověřily odmítnutí přístupu k souboru otevřenému bez sdílení, na Linuxu režim 000 a odstranění bitů setuid a setgid z kopie.
- Společný test GUI a terminálu porovnává výběr, aktivní panel, dialogy a náhled po End, F2 až F8 a Tab. Na Windows prošlo kopírování a ukončení přes ConPTY, na Linuxu všechny tři scénáře v pseudoterminálu. Nativní okno bylo spuštěno na Windows a přes WSLg na Waylandu i X11.
- Samostatná instalace Linuxu mimo WSL, rozsáhlé kombinace Windows ACL a dlouhodobá spotřeba paměti GUI zůstávají neověřené. Kontroly odkazů nechrání před souběžnou výměnou nadřazené složky. Změnu obsahu při zachování délky nelze z počtu bajtů poznat.

## Vývoj ze zdrojového balíčku

Nainstaluj Rust 1.88 nebo novější s Cargo a systémovým linkerem. První sestavení stáhne závislosti. Ve složce s Cargo.toml spusť

```sh
cargo test --locked
cargo build --release --locked
cargo run --release --locked -- --gui
cargo run --release --locked -- --tui
```

Odlehčenou terminálovou variantu bez načítání obrázků a bez sloupce s datem lze sestavit přes `cargo build --release --locked --no-default-features`. Hotový program najdeš v `target/release`. Na Linuxu lze po sestavení spustit i `python3 tests/terminal.py`. Obnovu po restartu a vypnutí relace prověří příkaz python3 tests/session.py. Příkaz python3 tests/association.py ověří výchozí aplikaci, jednorázové otevření, uložení volby, otevření jiného souboru po restartu i návrat k systémovému přiřazení. Také zkontroluje změnu zkratek, jejich načtení po restartu a návrat k výchozím hodnotám. Vyžaduje xdg-open a gio a používá dočasnou registraci aplikace pro textové soubory v izolovaném adresáři. Součástí je konfigurace GitHub Actions pro Windows a Linux. V tomto projektu zatím nebyla na GitHubu spuštěna.

Soubor `src/files.rs` obsahuje operace se soubory, `src/app.rs` řídí panely a klávesy, `src/gui.rs` vykresluje okno pomocí egui, `src/ui.rs` vykresluje terminálové rozhraní, `src/main.rs` obsluhuje terminál, `src/shell.rs` zajišťuje příkazový řádek a `src/photos.rs` načítá obrázky. Editor a ukládání zkratek zajišťuje modul shortcuts. Výběr aplikace řeší moduly chooser, windows_apps a opener. Přiřazení ukládá modul associations. Přehled licencí závislostí je ve složce notices.

Novou verzi připravíš příkazem `python3 scripts/prepare-version.py 1.0.0 --notes "- Changes." --notes-cs "- Popis změn."`. Aktualizuje číslo verze, lockfile, licenční inventář, oba titulky README a obě verze CHANGELOG a ověří jejich konzistenci. Bez čísla verze synchronizuje současné soubory. Podrobný postup včetně kontrol a vytvoření tagu je v [příručce vydání](docs/VYDANI.md).
