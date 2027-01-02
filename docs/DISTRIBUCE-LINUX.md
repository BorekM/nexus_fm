# Distribuce Nexus FM pro Linux

[English](LINUX-DISTRIBUTION.md) | **Čeština**

Balíčky 0.9.6 jsou pro **x86-64 s glibc 2.35 nebo novější**: například Debian 12+, Ubuntu 22.04+ a Mint 21+. Fedora a openSUSE musí splňovat stejné minimum glibc. Čistý Alpine/musl a jiné architektury nejsou tímto sestavením pokryté.

## Instalace DEB a RPM

Debian, Ubuntu, Mint:

```sh
sudo apt install ./nexus-fm_0.9.6_amd64.deb
nexus --version
nexus --gui
```

Fedora:

```sh
sudo dnf install ./nexus-fm-0.9.6-1.x86_64.rpm
```

openSUSE:

```sh
sudo zypper install ./nexus-fm-0.9.6-1.x86_64.rpm
```

Správce balíčků zajistí závislosti, ikony, nabídku aplikací a příkazy `nexus` i kompatibilní `NFM`. Novější balíček instaluj stejným příkazem. Odstranění provede `sudo apt remove nexus-fm`, `sudo dnf remove nexus-fm` nebo `sudo zypper remove nexus-fm`. Uživatelská nastavení v `$XDG_CONFIG_HOME/NFM` (obvykle `~/.config/NFM`) i místní koše `.NFM-trash` zůstanou zachované. Výchozí správce a asociace souborů se nemění.

Lokální balíčky nejsou podepsané produkčním distribučním klíčem. Součástí sestavení je `SHA256SUMS`; ověření souborů ze stejného důvěryhodného zdroje provede `sha256sum -c SHA256SUMS`. Pro vydávání podepsaného RPM repozitáře je potřeba vlastní distribuční klíč a správa jeho důvěry.

## AppImage

```sh
chmod +x NexusFM-0.9.6-x86_64.AppImage
./NexusFM-0.9.6-x86_64.AppImage --gui
./NexusFM-0.9.6-x86_64.AppImage --tui
```

AppImage nevyžaduje instalaci do systému. Pro nabídku aplikací a uživatelské kontextové nabídky spusť:

```sh
./NexusFM-0.9.6-x86_64.AppImage --integrate
# Volitelně také akce pro Thunar:
./NexusFM-0.9.6-x86_64.AppImage --integrate --thunar
```

Integrace odkazuje na skutečný soubor AppImage, nikoliv na dočasný připojený adresář. Pokud soubor přesuneš nebo přejmenuješ, spusť integraci znovu. Když systém neumožňuje FUSE, podporuje runtime spuštění přes rozbalení:

```sh
APPIMAGE_EXTRACT_AND_RUN=1 ./NexusFM-0.9.6-x86_64.AppImage --version
```

Před odstraněním souboru můžeš odebrat jeho nabídky stejným příkazem s `--unintegrate`.

## Přenosný TAR.GZ a příkaz nexus

```sh
tar -xzf NexusFM-0.9.6-linux-x86_64.tar.gz
cd NexusFM-0.9.6-linux-x86_64
./nexus --gui "$HOME" /tmp
./nexus --tui
./nexus --integrate
```

Archiv lze přesunout celý. Pro příkaz `nexus` z libovolné složky vytvoř odkaz do svého PATH:

```sh
mkdir -p "$HOME/.local/bin"
ln -s -- "$PWD/nexus" "$HOME/.local/bin/nexus"
```

`$HOME/.local/bin` musí být v PATH tvé relace. Stejný odkaz může směřovat také na AppImage. Příkaz bez `-f` nepřepíše existující soubor. Při změně umístění přenosné verze aktualizuj vlastní odkaz a spusť znovu `--integrate`.

## Podporované kontextové nabídky

| Prostředí | Integrace |
| --- | --- |
| Dolphin, KDE Frameworks 5.85+ / Plasma 6 | „Otevřít v Nexus FM“ pro místní složku; DEB/RPM ji instalují systémově |
| Nemo, Cinnamon | Vybraná složka i pozadí místní složky; DEB/RPM instalují akce systémově |
| Nautilus, GNOME Files | `nexus --integrate` přidá akci do uživatelské podnabídky **Skripty** |
| Thunar, Xfce | `nexus --integrate --thunar` sloučí vlastní akci do `Thunar/uca.xml` |

U Thunaru ho před změnou zavři a pak znovu otevři, aby později nepřepsal upravený soubor svou starší kopií. Ostatní akce zůstanou zachované. Při integraci se nepřepisuje cizí existující `.desktop` soubor; při odebrání se ponechají soubory upravené uživatelem. Nabídky spravuje `nexus --unintegrate`; při odinstalování systémového balíčku ho spusť před odebráním programu, pokud sis uživatelské integrace přidal.

Příkaz `nexus --open-here CESTA_NEBO_FILE_URI` otevře místní složku, případně složku vybraného souboru. Podporuje mezery, diakritiku a percent-encoded `file://` URI. Vzdálená schémata typu `sftp://` a `smb://` nepřevádí na místní cesty. Nautilus může předat až dvě místní položky do dvou panelů. Přímá binárka `NFM` tyto integrační přepínače neobsluhuje; poskytuje je spouštěč `nexus`.

## Jazyk integrace

Integrační příkazy používají uložený jazyk aplikace. Jednorázově ho změní `nexus --lang cs --integrate` nebo `nexus --integrate --lang en`. Po změně jazyka spusť integraci znovu pro přejmenování skriptu Nautilu a akce Thunaru. Položky s lokalizovanými poli se řídí jazykem desktopové relace. Rozhraní samotné aplikace se přepíná ihned přes F11.

## Běhové závislosti

Grafický režim vyžaduje X11 nebo Wayland a funkční systémové OpenGL/EGL ovladače. AppImage a TAR.GZ přibalují X11, Wayland, xkbcommon a jejich společné pomocné knihovny. Nepřibalují glibc, grafické ovladače ani globálně nenastavují `LD_LIBRARY_PATH`; soukromé knihovny hledají přes ELF RUNPATH. Oznámení a verze přibalených knihoven jsou v `usr/share/doc/nexus-fm/notices/linux-libraries/`.

Pro integrační příkazy přenosné verze je potřeba Python 3.9+. Pro samotné `--gui` a `--tui` Python potřeba není. U DEB/RPM je Python součástí deklarovaných závislostí. Přenosné balíčky se ukládají do `dist/linux/`, která je ignorovaná Gitem.

## Sestavení

Použij Ubuntu 22.04 nebo kompatibilní prostředí se starší glibc. Příklad závislostí na Ubuntu:

```sh
sudo apt install build-essential pkg-config python3 rpm patchelf desktop-file-utils squashfs-tools file \
  libx11-6 libx11-xcb1 libxcursor1 libxrandr2 libxi6 libxkbcommon0 libxkbcommon-x11-0 \
  libwayland-client0 libwayland-cursor0 libwayland-egl1 libgl1 libegl1 xdg-utils
rustup component add rust-docs
python3 scripts/build-linux-packages.py
```

Skript přečte verzi z Cargo, sestaví aplikaci, zkontroluje x86-64 ELF, verzi a povinné symboly glibc. Vyšší požadavek než 2.35 odmítne. Pro každý formát připraví kompletní dokumentaci a licence. Přenosné knihovny se berou z Debian/Ubuntu základu, včetně jejich copyright souborů. AppImage nástroje mají pevné verze a SHA-256 v `packaging/linux/tools.json` (appimagetool 1.9.1 a runtime 20251108).

Výsledky jsou `nexus-fm_0.9.6_amd64.deb`, `nexus-fm-0.9.6-1.x86_64.rpm`, `NexusFM-0.9.6-x86_64.AppImage`, `NexusFM-0.9.6-linux-x86_64.tar.gz`, `SHA256SUMS` a `build-info.json`. Pro vlastní odpovídající binárku lze použít `--skip-build --binary CESTA`; jednotlivé formáty vybere `--formats deb rpm`, případně `tar appimage`.

Volba `--source-archive` navíc připraví vlastní zdroje, skripty a knihovny Cargo ve `NexusFM-0.9.6-source.tar.gz` a ověří jejich rozlišení bez sítě. Při veřejném vydání udržuj odpovídající zdroje dostupné vedle binárek podle [postupu vydání](VYDANI.md); zkontroluj také podmínky samostatného AppImage runtime a přibalených systémových knihoven.

## Ověření a CI

```sh
python3 tests/linux_integration.py
python3 tests/linux_packages.py
# S virtuálním displejem a softwarovým OpenGL navíc:
sudo apt install xvfb xauth xdotool libgl1-mesa-dri
python3 tests/linux_packages.py --gui-smoke
```

První test používá izolované XDG složky a ověřuje i skutečný parser GIO pro cesty se zvláštními znaky. Druhý kontroluje metadata a payload DEB/RPM, vlastníka RPM souborů, přesun přenosného archivu, příkaz `nexus`, kontrolní součty a AppImage bez FUSE. Grafický test otevře přenosný program v samostatném Xvfb a ukončí jej F10.

Test parseru GIO vyžaduje příkaz `gio` (na Ubuntu balíček `libglib2.0-bin`); bez něj je tento jediný test přeskočen. CI ho instaluje výslovně.

Workflow `Linux packages` sestavuje všechny formáty v Ubuntu 22.04, přikládá zdrojový archiv a připravuje instalaci/odebrání v kontejnerech Ubuntu, Debian, Fedora a openSUSE. RPM instalační test si vytváří vlastní jednorázový podpisový klíč; tento podpis ani klíč se nepoužívají pro veřejné vydání. Plné zobrazení kontextových nabídek v jednotlivých desktopových relacích a Wayland ověř před vydáním také ručně.

## Lokální ověření 0.9.4

Všechny čtyři distribuční soubory byly skutečně sestaveny v izolovaném Ubuntu 22.04. Prošly kontroly metadat, rozbalených spouštěčů, kontrolních součtů, vlastníků RPM souborů a spuštění AppImage bez FUSE. Přenosné GUI se otevřelo v Xvfb se softwarovým OpenGL a běžně skončilo přes F10. DEB byl v tomto Ubuntu nainstalován, znovu nainstalován jako aktualizace a odebrán při zachování testovacích dat.

Prošly také testy aplikace s GUI i bez GUI a testy izolované uživatelské integrace včetně GIO. Nativní instalace RPM ve Fedoře/openSUSE, skutečné nabídky kompletních desktopových relací a Wayland zde zatím ověřeny nebyly; pro distribuční instalace je připravena matice CI.
