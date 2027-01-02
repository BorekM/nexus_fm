# Aktualizace a distribuce Nexus FM 0.9.6

[English](UPDATES.md) | **Čeština**

## Kontrola nové verze

V okně i v terminálu otevři **F11 → Aktualizace → Zkontrolovat novou verzi**. Výsledek se zobrazí dole v nastavení. **Otevřít stránku vydání** předá stránku GitHub Releases výchozímu prohlížeči. Pokud je k dispozici novější stabilní verze, otevře přímo její stránku.

Volba **Upozorňovat na aktualizace** je ve výchozím stavu vypnutá. Po zapnutí aplikace od příštího spuštění jednou zkontroluje stabilní vydání a novou verzi oznámí ve stavovém řádku. Chyba sítě nebrání práci a neotevírá chybový dialog; výsledek najdeš v sekci Aktualizace. Volba je místní, nepřenáší se exportovaným profilem `.nfm`.

```sh
nexus --check-update
# Windows: .\NFM.exe --check-update
```

Kontrola používá veřejné GitHub API repozitáře `BorekM/nexus_fm` přes HTTPS s ověřováním certifikátů. Požadavek obsahuje název a verzi programu v User-Agent, neposílá cesty ani obsah konfigurace. Platí běžné síťové údaje požadavku, například IP adresa, a limity GitHub API. Odpověď je omezená na 512 KiB a požadavek na 15 sekund. Koncepty vydání a předběžné verze se nenabízejí. Chybějící vydání, limit požadavků nebo neplatná odpověď znamenají nedokončenou kontrolu.

Aplikace aktualizaci nestahuje ani sama neinstaluje. Před instalací zavři všechna její okna. Ve Windows spusť novější instalátor; u DEB/RPM použij správce balíčků. AppImage nahraď novým souborem, TAR.GZ rozbal do nové složky. Při změně cesty obnov příkazový odkaz a uživatelskou integraci podle [linuxové příručky](DISTRIBUCE-LINUX.md).

## Ověření staženého souboru

```sh
nexus --verify-download ./NexusFM-0.9.6-x86_64.AppImage
nexus --verify-download ./nexus-fm_0.9.6_amd64.deb
# Windows:
# .\NFM.exe --verify-download .\NexusFM-0.9.6-windows-x64-setup.exe
```

Ponech původní jméno souboru. Podle něj program vybere konkrétní stabilní vydání a ověří přesnou velikost i SHA-256 proti údaji `digest` v GitHub API. Soubory pouze čte. Neznámé jméno, chybějící součet, nesprávná verze nebo neshoda znamenají neúspěch a nenulový návratový kód. Příkaz funguje až pro **zveřejněné vydání** s nahranou přílohou a SHA-256 údajem; místní sestavení a neveřejný koncept tímto způsobem ověřit nelze.

Veřejné přílohy vydání obsahují instalační a přenosné balíčky, oba odpovídající zdrojové archivy a `SHA256SUMS`. Tento soubor zahrnuje pouze veřejné balíčky a zdroje. `release-manifest.json`, záznamy sestavení a soubor s poznámkami vydání zůstávají v úplném artifactu `NexusFM-release` v GitHub Actions. Poznámky se zobrazují přímo v popisu releasu spolu s odkazy na zdroje. Celou staženou složku veřejných příloh ze stejného důvěryhodného vydání lze ověřit bez sítě:

```sh
sha256sum -c SHA256SUMS
# Stejná kontrola v Pythonu funguje i ve Windows:
python3 scripts/prepare-release.py --verify CESTA_KE_SLOŽCE_VYDÁNÍ
```

SHA-256 zjišťuje změnu souboru vůči zvolenému zdroji metadat. Samostatný součet stažený spolu se souborem není podpis vydavatele. Síťová kontrola důvěřuje GitHubu a HTTPS; Windows Authenticode a podpisy RPM repozitáře jsou samostatné mechanismy popsané v platformních návodech.

## Záloha a migrace konfigurace

Nastavení zůstává v `%APPDATA%\NFM` nebo `$XDG_CONFIG_HOME/NFM` (obvykle `~/.config/NFM`). Existující starší složka `nexus-fm` je nadále podporovaná, pokud `NFM` ještě neexistuje.

Při prvním spuštění nové verze aplikace před převodem vytvoří `backups/VERZE-ČAS-ID/`. Obsah je v podadresáři `files/`, seznam velikostí a SHA-256 v `backup.json`. Záloha zahrnuje předvolby, relaci, oblíbené, zkratky, přiřazení a další běžné soubory konfigurace. Nezahrnuje starší zálohy ani pracovní zámek. Při opakovaném spuštění stejné verze automaticky další kopie nevznikají.

Verze 0.9.6 převede `preferences.v1` na `preferences.v2`, která přidává volbu upozornění na aktualizace. Původní soubor i záloha zůstanou zachované; ostatní formáty se nemění. Soubor `configuration.json` eviduje schéma a verzi aplikace. Konfiguraci z novější verze tento program odmítne, aby ji nepřepsal starším formátem.

Poškozené předvolby při prvním převodu, neúspěšná záloha nebo souběžná migrace spuštění přeruší s chybou. Původní data se nenahradí výchozími hodnotami. Pro zálohy platí limit 2048 souborů / 64 MiB a 16 úrovní složek; odkazy a zvláštní soubory se odmítají. Na Linuxu mají nové složky záloh práva 0700 a soubory 0600. Na Windows platí oprávnění uživatelského profilu. Před aktualizací zavři ostatní instance, aby současně neměnily nastavení.

Ruční záloha je dostupná přes **F11 → Profily → Zálohovat konfiguraci** nebo:

```sh
nexus --backup-config
```

Příkaz vypíše skutečnou cestu k vytvořené záloze. Ruční záloha zachycuje aktuálně uložené soubory; pro poslední polohu panelů nejprve program běžně ukonči. Zálohy obsahují osobní cesty a mohou obsahovat přiřazené programy, proto je nesdílej veřejně. Starší zálohy se automaticky nemažou.

Obnova je ruční, se zavřenou aplikací:

1. Zkopíruj celý obsah vybrané zálohy `files/` do nové prázdné složky mimo současnou konfiguraci. Zachovej i případné skryté soubory. V `backup.json` jsou kontrolní součty pro porovnání obnovených souborů.
2. Současnou složku `NFM` přejmenuj například na `NFM-pred-obnovou`; tím zachováš i všechny původní zálohy.
3. Připravenou obnovenou složku přejmenuj na `NFM` v původním umístění a spusť odpovídající verzi aplikace. Pokud je záloha ze starší verze, novější program ji znovu zazálohuje a převede.

## Automatizované vydání

Workflow [Release Windows and Linux](../.github/workflows/release.yml) spouští společné testy, sestavení Windows MSVC instalátoru a Linux balíčků v Ubuntu 22.04. Linux workflow zahrnuje instalační matici Ubuntu, Debian, Fedora a openSUSE. Zdrojové archivy obsahují uzamčené knihovny Cargo, skripty, licence i CHANGELOG.

Po úspěchu všech částí skript `scripts/prepare-release.py` ověří verze, kontrolní součty sestavení, odpovídající zdroje a poznámky v CHANGELOG. Vytvoří úplnou složku vydání pro CI. Před vytvořením konceptu se z ní exportuje pouze sedm veřejných balíčků včetně obou zdrojových archivů a nový `SHA256SUMS`. Chybějící platforma, zdrojový archiv nebo neshoda vytvoření zastaví. Existující složky ani již existující GitHub Release se nepřepisují.

Ruční spuštění workflow připraví pouze artifact `NexusFM-release`. Push tagu `v0.9.6` odpovídajícího `Cargo.toml` navíc založí **koncept** GitHub Release se všemi přílohami. Koncept po nativním ověření a případném podepsání zveřejňuje správce repozitáře; do té doby ho veřejná kontrola aktualizací nenabízí. Podpisové certifikáty nejsou potřebné pro nepodepsané zkušební sestavení.

Lokální sestavení a úprava workflow nevytvářejí tag a nic neposílají na GitHub. Přesný postup a požadované kontroly jsou v [postupu vydání](VYDANI.md).
