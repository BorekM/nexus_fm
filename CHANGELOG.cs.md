# Historie změn N+1 FM

[English](CHANGELOG.md) | **Čeština**

## [1.0.0]

- První vydání řady 1.0 pod názvem N+1 FM, s grafickým zápisem N+1FM a plným názvem N+1 File Manager.
- Jednotný název `n1fm` pro binárku, Rust crate, balíčky Linuxu, soubory vydání a odkazy GitHub. Windows používá `n1fm.exe`; terminálový režim spouští `n1fm --tui`.
- Zachovaná kompatibilita dosavadního nastavení, profilů, relací a místních košů.

## [0.9.9]

- Anglické a české rozhraní s okamžitým, uloženým přepnutím jazyka a `--lang en|cs`.
- Úplná dvojjazyčná dokumentace s přepínacími odkazy, přibalená ve všech formátech balíčků.
- Příprava verze synchronizuje oba README a vyžaduje poznámky vydání v obou jazycích.

## [0.9.8]

- Test

## [0.9.6]

### Přidáno

- Společné automatizované sestavení a testování Windows a Linux balíčků. Tag odpovídající verzi připraví koncept GitHub Release s binárkami, zdroji, historií změn a kontrolními součty.
- Ruční kontrola stabilní verze v Nastavení → Aktualizace a příkazem `--check-update`.
- Volitelné upozornění na novou verzi při spuštění, ve výchozím stavu vypnuté. Síťová kontrola běží na pozadí s časovým i velikostním limitem.
- Ověření velikosti a SHA-256 staženého distribučního souboru proti údajům GitHub Release pomocí `--verify-download SOUBOR`.
- Automatická záloha konfigurace před přechodem na jinou verzi a migrace `preferences.v1` na `preferences.v2`. Ruční záloha v Nastavení → Profily nebo přes `--backup-config`.
- Inventář zálohy s kontrolními součty, ochrana před souběžnou migrací a odmítnutí konfigurace z novější verze.

### Opraveno

- Oříznuté řádky v grafickém dialogu vlastností a textových náhledech; regresní test ověřuje viditelnost všech údajů.

## [0.9.4]

- Distribuce Linux x86-64: DEB, RPM, AppImage a přenosný TAR.GZ s minimem glibc 2.35.
- Příkaz `n1fm`, integrace do nabídky aplikací a kontextové nabídky Dolphin, Nemo, Nautilus a Thunar.
- Kontroly balíčků a zkušební spuštění GUI v Xvfb.

## [0.9.3]

- Windows EXE instalátor pro aktuálního uživatele s výběrem složky, zástupci a odinstalátorem.
- Volitelné PATH a kontextové nabídky Průzkumníka; zachování uživatelských dat při aktualizaci a odebrání.
- Příprava digitálního podepisování přes SignTool a test instalace v CI.

## [0.9.2]

- Identita N+1 FM, ikony Windows a Linux, dialog O aplikaci a společná metadata verze.
- Licence GPL-3.0-only pro vlastní kód, inventář licencí závislostí a česká uživatelská příručka.

Starší změny tato historie zpětně nerozepisuje.
