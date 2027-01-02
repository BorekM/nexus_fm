# Instalátor Nexus FM pro Windows

[English](WINDOWS-INSTALLER.md) | **Čeština**

## Instalace a aktualizace

Spusť `NexusFM-0.9.6-windows-x64-setup.exe` na Windows 10 nebo 11, x64. Průvodce nabídne češtinu a angličtinu, zobrazí licenci a dovolí vybrat instalační adresář. Výchozí umístění je `%LOCALAPPDATA%\Programs\Nexus FM`. Vybraný adresář musí být zapisovatelný tvým účtem. Instalátor nežádá zvýšení oprávnění a používá pouze nastavení aktuálního uživatele.

| Volba | Výchozí stav | Výsledek |
| --- | --- | --- |
| Nabídka Start | Vždy | Zástupce `Nexus FM → Nexus FM` |
| Plocha | Vypnuto | Zástupce Nexus FM pro aktuálního uživatele |
| PATH | Vypnuto | `NFM --tui`, `NFM --gui`, `NFM --version` z nového terminálu |
| Nabídka Průzkumníka | Zapnuto | Otevření vybrané složky, disku nebo aktuální složky v Nexus FM |

PATH se mění pouze v uživatelské proměnné. Po instalaci otevři nové terminálové okno. Již existující ekvivalentní cesta se nepřidává podruhé. Pro tuto volbu nesmí instalační adresář obsahovat středník. Kontextová nabídka nemění výchozí správce ani asociace souborů. V systému Windows 11 ji můžeš najít pod **Zobrazit další možnosti**.

Aktualizaci proveď spuštěním novějšího instalátoru. Před instalací zavři běžící okna i terminálové instance Nexus FM; instalátor je sám násilně neukončuje. Použije původní adresář a zapamatuje si volby. Jejich vypnutí při další instalaci odstraní příslušnou integraci. Pro změnu instalačního adresáře nejprve program odinstaluj a pak znovu nainstaluj. Pokus o přepsání novější verze starší je odmítnut.

Předvolby, zkratky, oblíbené, přiřazení a relace zůstávají ve `%APPDATA%\NFM`, případně ve starší složce `%APPDATA%\nexus-fm`. Instalační balíček do nich nezapisuje. Soubory a místní koše `.NFM-trash` v pracovních složkách zůstávají zachované.

Odinstalaci spusť přes **Nastavení Windows → Aplikace → Nexus FM → Odinstalovat**. Odstraní program, své zástupce a kontextové nabídky. Z PATH odstraní pouze položku, kterou sám přidal; předem existující položku ponechá. Nastavení aplikace a dodatečně vytvořené soubory v instalačním adresáři zůstanou na místě. K úplnému odstranění nastavení můžeš po zavření programu ručně smazat jeho složku v AppData.

## Sestavení ze zdrojů

Potřebuješ Windows, Rust s cílem `x86_64-pc-windows-msvc` a komponentou `rust-docs` (kvůli licenčním oznámením), Visual Studio Build Tools a Windows SDK, PowerShell 7 a [Inno Setup 7](https://jrsoftware.org/inno-setup/downloads). CI používá verzi **7.1.1** s ověřeným SHA-256 součtem. Pokud používáš minimální Rust toolchain, doplň `rustup component add rust-docs`.

```powershell
pwsh -File scripts/build-windows-installer.ps1
# Pokud ISCC.exe není v PATH ani v obvyklé instalační složce:
pwsh -File scripts/build-windows-installer.ps1 -IsccPath 'C:\Tools\Inno Setup 7\ISCC.exe'
# Vlastní již sestavená binárka stejné verze:
pwsh -File scripts/build-windows-installer.ps1 -SkipBuild -BinaryPath target\release\NFM.exe
```

Verzi čte skript z Cargo metadat. Výchozí MSVC sestavení používá statický C runtime (`+crt-static`), aby instalace nevyžadovala dodatečný instalátor VC runtime s oprávněním správce. Ověří, že binárka je x64 Windows EXE se správným názvem a verzí. V pracovní složce připraví aplikaci, ikony, dokumentaci, licenci a notices včetně standardní knihovny skutečně použitého Rust toolchainu. Tuto kopii zabalí Inno Setup a pracovní soubory pak odstraní. Původní binárka v `target/` se při podepisování nemění.

Výsledky v `dist/windows/`:

- `NexusFM-0.9.6-windows-x64-setup.exe` – instalátor.
- Stejný název s příponou `.sha256` – kontrolní součet.
- Stejný název s příponou `.json` – verze, architektura, toolchain a údaj o podpisu.

Stálé `AppId` ve `packaging/windows/nexus-fm.iss` identifikuje instalaci mezi verzemi. Neměň je při vydávání. `PrivilegesRequired=lowest` určuje instalaci bez požadavku na zvýšení oprávnění; [dokumentace Inno Setup](https://jrsoftware.org/inno-setup/documentation/topic_setup_privilegesrequired.htm) popisuje jeho chování. Vlastní registry jsou jen pod HKCU. Jediný blok `[Files]` kopíruje připravený payload; odinstalace používá seznam instalovaných souborů a nemaže rekurzivně celý uživatelský adresář.

Instalační průvodce a odinstalátor používají Inno Setup od Jordan Russell a Martijn Laan. Jeho původní licence je přiložena v `notices/InnoSetup.txt` a není nahrazena licencí vlastního kódu Nexus FM.

## Příprava digitálního podpisu

Běžné sestavení je **nepodepsané**. Pro podepsané vydání musí být v `CurrentUser\My` dostupný skutečný podpisový certifikát a jeho privátní klíč, případně prostřednictvím podporovaného tokenu a jeho ovladače. Skripty klíče ani hesla neukládají do repozitáře.

```powershell
$env:NEXUS_SIGN_CERT_SHA1 = 'OTISK_CERTIFIKATU_40_HEXADECIMALNICH_ZNAKU'
$env:NEXUS_SIGNTOOL = 'C:\cesta\k\Windows SDK\x64\signtool.exe'
$env:NEXUS_TIMESTAMP_URL = 'https://adresa-rfc3161-sluzby-od-vydavatele-certifikatu'
pwsh -File scripts/build-windows-installer.ps1 -Sign
```

Otisk identifikuje certifikát; samotný podpis a RFC 3161 časové razítko používají SHA-256. `packaging/windows/Sign.ps1` vyvolává standardní [Windows SDK SignTool](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool), kontroluje návratové kódy a ověřuje podpis. Chybějící certifikát, nedostupný klíč, chyba podpisu nebo razítka sestavení zastaví.

Nejprve se podepíše pracovní kopie `NFM.exe`. Podpisový hook Inno Setup pak podepíše i generovaný odinstalátor, pomocné kopie a finální instalační EXE. To je důvod, proč se používá [SignTool integrace Inno Setup](https://jrsoftware.org/inno-setup/documentation/topic_setup_signtool.htm) namísto pouhého dodatečného podepsání finálního souboru. Podpis sám o sobě nezaručuje reputaci u SmartScreen.

## Ověření a CI

Workflow `.github/workflows/windows-installer.yml` sestaví nepodepsanou MSVC verzi, vytvoří instalátor, provede test v jednorázovém účtu Windows CI s dočasným instalačním adresářem a uloží instalátor jako artifact. Přiloží také archiv odpovídajících zdrojů s knihovnami z `cargo vendor` a ověří jejich rozlišení bez sítě. Podpisové klíče tento workflow nepoužívá. Artefakt není automaticky publikované vydání.

Test `tests/windows_installer.ps1` odmítne existující instalaci nebo profil Nexus FM. V účtu CI ověřuje instalaci do vlastní složky s mezerami a diakritikou, blokování při běžící aplikaci, zástupce, příkazy kontextové nabídky, opakovanou instalaci stejné verze jako aktualizační scénář, zapínání a vypínání úloh a odinstalaci. Kontroluje zachování nastavení, cizích souborů a cizích položek PATH, včetně předem existující ekvivalentní cesty. Původní uživatelský PATH obnoví i při chybě.

```powershell
# Pouze v izolovaném účtu Windows CI:
pwsh -File tests/windows_installer.ps1 -InstallerPath dist\windows\NexusFM-0.9.6-windows-x64-setup.exe
```

Před veřejným vydáním ověř průvodce ručně v běžném účtu bez administrátorských práv, české texty, skutečné otevření složky z Průzkumníka a aktualizaci z předchozího vydaného instalátoru. Podepsané vydání vyžaduje také kontrolu vydavatele a časového razítka finálního EXE i odinstalátoru. Odpovídající zdroje poskytni společně s binárkou podle [postupu vydání](VYDANI.md).

## Lokální ověření 0.9.3

Na Linuxu prošlo 59 standardních testů, 40 testů bez GUI, kontrola licencí a formátování. Windows GNU aplikace byla přeložena a její `--version` spuštěno ve Wine. Instalátor byl skutečně zkompilován pomocí Inno Setup 7.1.1; ověřen byl x64 formát, manifest `asInvoker` a integrita přibalených souborů. Test chyby podpisového hooku potvrdil zastavení podepisovaného sestavení.

Plný instalační cyklus zde nebyl ověřen: místní Wine profil nemá podporu x86/WOW64, kterou Inno Setup 7 vyžaduje i pro x64 průvodce. Test na nativních Windows je připraven v CI a je nutný před vydáním. Lokální EXE je nepodepsané GNU sestavení; workflow sestavuje MSVC variantu.
