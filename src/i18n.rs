//! Application language. Translate only application-owned text, never filenames,
//! file contents, shell output or operating-system error messages.
#[cfg(not(test))]
use std::sync::atomic::{AtomicU8, Ordering};
use std::{ffi::OsString, io, path::Path};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    English,
    Czech,
}
impl Language {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "en" => Some(Self::English),
            "cs" => Some(Self::Czech),
            _ => None,
        }
    }
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Czech => "cs",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Czech => "Čeština",
        }
    }
    pub fn other(self) -> Self {
        match self {
            Self::English => Self::Czech,
            Self::Czech => Self::English,
        }
    }
}
#[cfg(not(test))]
static LANGUAGE: AtomicU8 = AtomicU8::new(0);
// Tests use thread-local state so bilingual tests do not affect concurrent tests.
#[cfg(test)]
thread_local! { static LANGUAGE: std::cell::Cell<Language> = const { std::cell::Cell::new(Language::English) }; }

pub fn current() -> Language {
    #[cfg(not(test))]
    {
        if LANGUAGE.load(Ordering::Relaxed) == 1 {
            Language::Czech
        } else {
            Language::English
        }
    }
    #[cfg(test)]
    {
        LANGUAGE.with(|value| value.get())
    }
}
pub fn set(language: Language) {
    #[cfg(not(test))]
    LANGUAGE.store(u8::from(language == Language::Czech), Ordering::Relaxed);
    #[cfg(test)]
    LANGUAGE.with(|value| value.set(language));
}
const FILE: &str = "language.v1";
pub fn load(dir: Option<&Path>) -> io::Result<Language> {
    let Some(dir) = dir else {
        return Ok(Language::default());
    };
    match crate::storage::read(&dir.join(FILE)) {
        Ok(value) => Language::parse(value.trim()).ok_or_else(crate::storage::invalid),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Language::default()),
        Err(e) => Err(e),
    }
}
pub fn save(dir: &Path, language: Language) -> io::Result<()> {
    crate::storage::write(&dir.join(FILE), &std::format!("{}\n", language.code()))?;
    set(language);
    Ok(())
}
/// Extract language options before other CLI actions, respecting the `--` boundary.
/// A command-line override applies only to this invocation.
pub fn arguments(args: Vec<OsString>) -> io::Result<Vec<OsString>> {
    let mut result = Vec::new();
    let mut args = args.into_iter();
    let mut selected = false;
    while let Some(arg) = args.next() {
        if arg == "--" {
            result.push(arg);
            result.extend(args);
            break;
        }
        if arg == "--lang" || arg.to_str().is_some_and(|s| s.starts_with("--lang=")) {
            if selected {
                return Err(crate::files::error(text("Jazyk zadej jen jednou.")));
            }
            let value = if arg == "--lang" {
                args.next()
            } else {
                arg.to_str()
                    .and_then(|s| s.strip_prefix("--lang="))
                    .map(OsString::from)
            };
            let language = value
                .as_deref()
                .and_then(|s| s.to_str())
                .and_then(Language::parse)
                .ok_or_else(|| crate::files::error(text("Použij --lang en nebo --lang cs.")))?;
            set(language);
            selected = true;
        } else {
            result.push(arg);
        }
    }
    Ok(result)
}
pub fn help() -> &'static str {
    match current() {
        Language::English => include_str!("help.en.txt"),
        Language::Czech => include_str!("help.txt"),
    }
}
/// Both templates are literals, so Rust checks formatting arguments in both languages.
macro_rules! localized_format {
    ($cs:literal, $en:literal $(, $($args:tt)*)?) => {
        $crate::i18n::format!($crate::i18n::current(); $cs, $en $(, $($args)*)?)
    };
    ($language:expr; $cs:literal, $en:literal $(, $($args:tt)*)?) => {
        if $language == $crate::i18n::Language::English {
            ::std::format!($en $(, $($args)*)?)
        } else {
            ::std::format!($cs $(, $($args)*)?)
        }
    };
}
pub(crate) use localized_format as format;

pub fn text(source: &str) -> &str {
    text_for(current(), source)
}
/// A background preview keeps the language captured when it was requested.
pub fn text_for(language: Language, source: &str) -> &str {
    if language == Language::Czech {
        return source;
    }
    match source {
        "    Název" => "    Name",
        "    Název ↑" => "    Name ↑",
        "   Změněno   " => "   Modified   ",
        "   Změněno ↓ " => "   Modified ↓ ",
        "  Další   →" => "  Next   →",
        "  Esc zpět     ↑ ↓ posun     ← → další soubor" => "  Esc back     ↑ ↓ scroll     ← → next file",
        "  Kontextová nabídka" => "  Context menu",
        "  Mezerník  celý náhled    2  dva panely" => "  Space  full preview    2  two panels",
        "  Nastavení" => "  Settings",
        "  Nastavení   /   Klávesové zkratky" => "  Settings   /   Keyboard shortcuts",
        "  Příkazy a soubory    > příkazy    @ oblíbené" => "  Commands and files    > commands    @ favorites",
        "  Žádná shoda   ·   Ctrl+U vyčistit" => "  No match   ·   Ctrl+U clear",
        " Bez přípony · pouze jednorázově" => " No extension · once only",
        " Enter Potvrdit     Esc Zrušit" => " Enter Confirm     Esc Cancel",
        " Enter Změnit      Esc Zavřít     ← → Sekce" => " Enter Change      Esc Close     ← → Sections",
        " Enter potvrdit     Ctrl+U vyčistit     Esc zrušit" => " Enter confirm     Ctrl+U clear     Esc cancel",
        " Enter potvrdit     Esc zrušit" => " Enter confirm     Esc cancel",
        " Esc zpět" => " Esc back",
        " F11 Nastavení " => " F11 Settings ",
        " Mřížka   ·   Datum ↓" => " Grid   ·   Date ↓",
        " Mřížka   ·   Název ↑" => " Grid   ·   Name ↑",
        " Mřížka   ·   Velikost ↓" => " Grid   ·   Size ↓",
        " Stiskni novou zkratku" => " Press a new shortcut",
        " Světlý " => " Light ",
        " Tab  Klávesové zkratky" => " Tab  Keyboard shortcuts",
        " Tab Nastavení" => " Tab Settings",
        " Tmavý " => " Dark ",
        " Zvětši okno na 54 × 11. Q ukončí program." => " Enlarge the window to 54 × 11. Q quits.",
        "(prázdný soubor)" => "(empty file)",
        "Akce" => "Action",
        "Akce už nemá přiřazenou zkratku." => "The action no longer has a shortcut.",
        "Aktualizace" => "Updates",
        "Ano" => "Yes",
        "Aplikace" => "Applications",
        "Aplikace již není dostupná. Použij Otevřít v…" => "The application is no longer available. Use Open with…",
        "Aplikaci nelze spustit. Přiřazení se nezměnilo." => "Cannot start the application. The association has not changed.",
        "Automaticky" => "Automatic",
        "Barevný motiv" => "Color theme",
        "Bez textového náhledu" => "No text preview",
        "Binární soubor bez textového náhledu." => "Binary file without a text preview.",
        "Blokováno" => "Blocked",
        "Blokování zakáže přesun do .NFM-trash. Obnovení zůstane dostupné." => "Blocks moves to .NFM-trash. Restore remains available.",
        "Běžná" => "Normal",
        "Cesta ke složce" => "Folder path",
        "Cestu nelze uložit." => "Cannot save the path.",
        "Chybí cílová složka." => "Destination folder is missing.",
        "Chybí nadřazená složka." => "Parent folder is missing.",
        "Chybí složka nastavení." => "Settings folder is missing.",
        "Copyright (C) 2026–2027 přispěvatelé Nexus FM" => "Copyright (C) 2026–2027 Nexus FM contributors",
        "Cíl už existuje. Zvol jiný název." => "The destination already exists. Choose another name.",
        "Další" => "Next",
        "Další aplikace ve Windows…   ·   jednorázově" => "More Windows applications…   ·   once only",
        "Další panel" => "Next panel",
        "Další záložka" => "Next tab",
        "Data" => "Date",
        "Datum se ukazuje v dostatečně širokém seznamu." => "The date is shown when the list is wide enough.",
        "Del Odebrat" => "Del Remove",
        "Do koše" => "Trash",
        "Do koše (další zkratka)" => "Trash (alternative)",
        "Dokumenty" => "Documents",
        "Domovská složka není dostupná." => "Home folder is not available.",
        "Domů" => "Home",
        "Dosud nekontrolováno" => "Not checked yet",
        "Dva panely" => "Two panels",
        "Enter Potvrdit" => "Enter Confirm",
        "Enter Změnit" => "Enter Change",
        "Esc Zavřít" => "Esc Close",
        "Esc Zrušit" => "Esc Cancel",
        "Esc zruší změnu." => "Esc cancels the change.",
        "Exportovat předvolby" => "Export preferences",
        "F2 Název" => "F2 Name",
        "F2 Přejmenovat" => "F2 Rename",
        "F2 Výchozí" => "F2 Default",
        "F3 Náhled" => "F3 Preview",
        "F3 Číst" => "F3 Read",
        "F4 Nový" => "F4 New",
        "F4 Soubor" => "F4 File",
        "F5 Kopie" => "F5 Copy",
        "F5 Kopírovat" => "F5 Copy",
        "F6 Přesun" => "F6 Move",
        "F6 Přesunout" => "F6 Move",
        "F7 Složka" => "F7 Folder",
        "F8 Koš" => "F8 Trash",
        "F9 Obnovit vše" => "F9 Restore all",
        "F9 Vrátit" => "F9 Undo",
        "F9 Zpět" => "F9 Back",
        "GitHub dočasně omezil počet kontrol. Zkus to později." => "GitHub temporarily limited update checks. Try again later.",
        "GitHub neposkytl SHA-256 součet. Soubor nebyl ověřen." => "GitHub did not provide a SHA-256 checksum. The file was not verified.",
        "Grafické i terminálové rozhraní v jednom programu." => "Graphical and terminal interfaces in one program.",
        "Hledat akci" => "Find action",
        "Hledat akci nebo zkratku" => "Find action or shortcut",
        "Hledat aplikaci nebo zadat úplnou cestu k programu" => "Find an application or enter the full program path",
        "Hledat soubor" => "Find file",
        "Hledat soubor (další zkratka)" => "Find file (alternative)",
        "Hledat soubory a příkazy" => "Search files and commands",
        "Hledej aplikaci nebo zadej úplnou cestu k programu" => "Find an application or enter the full program path",
        "Hledej podle názvu, > příkaz, @ oblíbené" => "Search by name, > command, @ favorites",
        "Hustota seznamu v okně" => "Window list density",
        "Importovat předvolby" => "Import preferences",
        "Informace o vydání nelze přečíst." => "Cannot read release information.",
        "Jazyk / Language" => "Language / Jazyk",
        "Jazyk zadej jen jednou." => "Specify the language only once.",
        "Je vyžadováno stabilní vydání major.minor.patch." => "A stable major.minor.patch release is required.",
        "Jeden panel" => "One panel",
        "Jejich texty a přehled najdeš ve složce notices/." => "Their license texts and inventory are in notices/.",
        "Jiné" => "Other",
        "Klávesové zkratky" => "Keyboard shortcuts",
        "Klávesové zkratky   Tab" => "Keyboard shortcuts   Tab",
        "Kompaktní" => "Compact",
        "Konfigurace má příliš mnoho vnořených složek." => "The configuration has too many nested folders.",
        "Konfigurace obsahuje příliš mnoho položek pro zálohu." => "The configuration contains too many items to back up.",
        "Konfigurace pochází z novější verze. Použij odpovídající Nexus FM nebo obnov zálohu do jiné složky." => "The configuration is from a newer version. Use the matching Nexus FM version or restore a backup to another folder.",
        "Konfigurace překročila limit zálohy: 2048 souborů / 64 MiB." => "Configuration exceeds the backup limit: 2048 files / 64 MiB.",
        "Konfigurace se během zálohy změnila." => "The configuration changed during backup.",
        "Konfigurace se během zálohy změnila. Zavři ostatní okna a zkus to znovu." => "The configuration changed during backup. Close other windows and try again.",
        "Konfiguraci právě zálohuje nebo převádí jiné okno. Zkus to znovu." => "Another window is backing up or migrating the configuration. Try again.",
        "Kontextová nabídka" => "Context menu",
        "Kontrola aktualizace byla přerušena." => "Update check was interrupted.",
        "Kontrola integrity SELHALA. Soubor nepoužívej a stáhni ho znovu." => "Integrity check FAILED. Do not use the file; download it again.",
        "Kontrola vydání selhala. Zkontroluj připojení, certifikáty a zkus to později." => "Release check failed. Check your connection and certificates and try again later.",
        "Kontroluji dostupnost nové verze…" => "Checking for a new version…",
        "Kopírovat" => "Copy",
        "Kopírovat do druhého panelu jako" => "Copy to the other panel as",
        "Kopírovat do schránky" => "Copy to clipboard",
        "Kopírování" => "Copying",
        "Kopírování zrušeno." => "Copying canceled.",
        "Menší mezery zobrazí více řádků." => "Smaller gaps show more rows.",
        "Mez Náhled" => "Spc Preview",
        "Mezerník" => "Space",
        "Mezerník Náhled" => "Space Preview",
        "Mezi disky použij F5 a po kontrole kopie F8." => "Use F5 between drives, then F8 after checking the copy.",
        "Místní koš" => "Local trash",
        "Mřížka" => "Grid",
        "Mřížka / seznam" => "Grid / list",
        "NEDÁVNÉ" => "RECENT",
        "Na malé obrazovce zůstane dostupný přes klávesnici." => "Remains accessible from the keyboard on small screens.",
        "Najít" => "Find",
        "Najít v tomto panelu" => "Find in this panel",
        "Nastavení" => "Settings",
        "Nastavení   Tab" => "Settings   Tab",
        "Nastavení  F11" => "Settings  F11",
        "Nastavení změnilo jiné okno. Spusť Nexus FM znovu." => "Another window changed the settings. Restart Nexus FM.",
        "Nastavení · Relace a předvolby" => "Settings · Session and preferences",
        "Nastavit výchozí složky" => "Set default folders",
        "Navrhnout číslo" => "Suggest a number",
        "Načítám…" => "Loading…",
        "Ne" => "No",
        "Nejprve opusť přesouvanou složku." => "Leave the folder being moved first.",
        "Nejprve opusť vybranou složku v ostatních panelech." => "Leave the selected folder in the other panels first.",
        "Nelze načíst přiřazení" => "Cannot load association",
        "Nelze vložit složku do sebe." => "Cannot paste a folder into itself.",
        "Neplatná složka koše." => "Invalid trash folder.",
        "Neplatná stránka vydání." => "Invalid release page.",
        "Neplatná verze vydání." => "Invalid release version.",
        "Neplatné přiřazení" => "Invalid association",
        "Neplatné přiřazení programu. Použij Otevřít v…" => "Invalid program association. Use Open with…",
        "Neplatný název." => "Invalid name.",
        "Neplatný obsah uloženého nastavení nebo relace." => "Invalid saved settings or session data.",
        "Neplatný zámek konfigurace." => "Invalid configuration lock.",
        "Neznámý název distribučního souboru Nexus FM." => "Unknown Nexus FM distribution filename.",
        "Neznámý parametr. Použij --help." => "Unknown option. Use --help.",
        "Nová složka" => "New folder",
        "Nová složka (další zkratka)" => "New folder (alternative)",
        "Nová záložka" => "New tab",
        "Nový název" => "New name",
        "Nový soubor" => "New file",
        "Náhled" => "Preview",
        "Náhled je jen pro běžné soubory." => "Preview is only available for regular files.",
        "Náhled není k dispozici." => "Preview is not available.",
        "Náhled souboru" => "File preview",
        "Náhled zatím není k dispozici." => "Preview is not available yet.",
        "Nápověda" => "Help",
        "Nápověda (další zkratka)" => "Help (alternative)",
        "Návod: README.cs.md · docs/UZIVATELSKA-PRIRUCKA.md" => "Guide: README.md · docs/USER-GUIDE.md",
        "Název" => "Name",
        "Název programu nelze uložit." => "Cannot save the program name.",
        "Názvu" => "Name",
        "Některé složky nejsou dostupné. Ostatní záložky byly obnoveny." => "Some folders are unavailable. Other tabs were restored.",
        "O aplikaci Nexus FM" => "About Nexus FM",
        "O úroveň výš" => "Up one level",
        "O úroveň výš (další zkratka)" => "Up one level (alternative)",
        "OBLÍBENÉ" => "FAVORITES",
        "OK: SHA-256 a velikost souhlasí s přílohou GitHub Release." => "OK: SHA-256 and size match the GitHub Release asset.",
        "Obecné" => "General",
        "Oblíbené" => "Favorites",
        "Oblíbené – přidat / odebrat" => "Favorites – add / remove",
        "Obnovit panely" => "Refresh panels",
        "Obnovit poslední relaci" => "Restore last session",
        "Obnovit vše   F9" => "Restore all   F9",
        "Obnovit všechny výchozí zkratky?" => "Restore all default shortcuts?",
        "Obnovit záložku" => "Restore tab",
        "Obrátit výběr" => "Invert selection",
        "Obrázky" => "Pictures",
        "Odebrat   Del" => "Remove   Del",
        "Odebráno z oblíbených." => "Removed from favorites.",
        "Odkaz" => "Link",
        "Odkaz nebo zvláštní soubor" => "Link or special file",
        "Odkazy a speciální soubory nelze kopírovat." => "Links and special files cannot be copied.",
        "Odložení do koše" => "Move to trash",
        "Odložení do koše je vypnuto v nastavení operací." => "Moving to trash is disabled in operation settings.",
        "Operace" => "Operations",
        "Otevři dva panely (Ctrl+2), nebo použij Ctrl+C/X a Ctrl+V." => "Open two panels (Ctrl+2), or use Ctrl+C/X and Ctrl+V.",
        "Otevřít" => "Open",
        "Otevřít lze jen běžný soubor." => "Only regular files can be opened.",
        "Otevřít stránku vydání" => "Open release page",
        "Otevřít v…" => "Open with…",
        "Označit" => "Select",
        "Označit podle masky, např. *.jpg" => "Select by pattern, e.g. *.jpg",
        "Označit položku" => "Select item",
        "Označit vše" => "Select all",
        "Paleta příkazů" => "Command palette",
        "Panel a náhled" => "Panel and preview",
        "Panely" => "Panels",
        "Piš název akce nebo zkratku" => "Type an action name or shortcut",
        "Platí i pro terminál." => "Also applies to the terminal.",
        "Plocha" => "Desktop",
        "Po ukončení uloží panely, záložky, kurzor a motiv." => "Saves panels, tabs, cursor and theme on exit.",
        "Pokračovat" => "Continue",
        "Položka není běžný soubor." => "The item is not a regular file.",
        "Položka není dostupná." => "Item is not available.",
        "Položky koše nelze znovu odložit." => "Items in trash cannot be trashed again.",
        "Poslední záložku nelze zavřít." => "Cannot close the last tab.",
        "Postranní panel" => "Sidebar",
        "Postranní panel skrytý" => "Sidebar hidden",
        "Postranní panel zapnutý od 106 × 16" => "Sidebar available from 106 × 16",
        "Potvrdit" => "Confirm",
        "Potvrdit   Enter" => "Confirm   Enter",
        "Potvrdit ANO" => "Confirm YES",
        "Potvrď změnu nebo ji zruš klávesou Esc" => "Confirm the change or cancel with Esc",
        "Použij --lang en nebo --lang cs." => "Use --lang en or --lang cs.",
        "Použije vzhled, panely a operace. Cesty, aplikace a klávesy nezmění." => "Applies appearance, panels and operations. Leaves paths, applications and keys unchanged.",
        "Použijí se bez uložené relace a bez cest na příkazové řádce." => "Used when there is no saved session or command-line path.",
        "Použité knihovny a fonty mají vlastní licence." => "Included libraries and fonts have their own licenses.",
        "Použít profil z vybraného souboru .nfm?" => "Apply the profile from the selected .nfm file?",
        "Povolit" => "Allow",
        "Pro aktuální a nové záložky. Automatika v okně rozpozná obrázky." => "For current and new tabs. Automatic mode detects images in the window.",
        "Pro odložení do .NFM-trash napiš ANO." => "Type YES to move to .NFM-trash.",
        "Pro potvrzení napiš ANO." => "Type YES to confirm.",
        "Pro přejmenování vyber jedinou položku." => "Select a single item to rename.",
        "Pro tento typ souboru není nastavená výchozí aplikace." => "No default application is set for this file type.",
        "Pro volbu Otevřít v… vyber soubor." => "Select a file for Open with…",
        "Profily" => "Profiles",
        "Program je poskytován bez záruky." => "This program comes without warranty.",
        "Program můžeš šířit a upravovat podle GPL verze 3." => "You may redistribute and modify this program under GPL version 3.",
        "První dva panely" => "First two panels",
        "Prázdný panel." => "Empty panel.",
        "Písmo názvů v okně" => "Filename font size",
        "Předchozí" => "Previous",
        "Předchozí panel" => "Previous panel",
        "Předchozí záložka" => "Previous tab",
        "Přejmenovat" => "Rename",
        "Přejít do postranního panelu" => "Focus sidebar",
        "Přejít do složky" => "Go to folder",
        "Přesunout" => "Move",
        "Přesunout do .NFM-trash? Napiš ANO" => "Move to .NFM-trash? Type YES",
        "Přesunout do druhého panelu jako" => "Move to the other panel as",
        "Přesunout do koše" => "Move to trash",
        "Při shodě názvu kopie" => "When a copy name exists",
        "Při spuštění ověří stabilní vydání na GitHubu. Odesílá jen běžný HTTPS požadavek bez cest či nastavení." => "Checks stable GitHub releases on startup. Sends only a standard HTTPS request without paths or settings.",
        "Přibalená ikona Nexus FM musí být platný PNG" => "The bundled Nexus FM icon must be a valid PNG",
        "Přidáno do oblíbených." => "Added to favorites.",
        "Příkazový řádek" => "Command line",
        "Příkazy a soubory" => "Commands and files",
        "Příkazy a soubory  ·  > příkaz   @ oblíbené" => "Commands and files  ·  > command   @ favorites",
        "Příliš hluboká struktura složek." => "Folder structure is too deep.",
        "Přístup k souboru byl odepřen." => "Access to the file was denied.",
        "RYCHLÝ PŘÍSTUP" => "QUICK ACCESS",
        "Rozložení" => "Layout",
        "Rozložení panelů" => "Panel layout",
        "Schránka Nexus FM je prázdná." => "The Nexus FM clipboard is empty.",
        "Server vrátil neplatné informace o vydání." => "The server returned invalid release information.",
        "Seznam" => "List",
        "Skryté soubory" => "Hidden files",
        "Sloupec data" => "Date column",
        "Složka" => "Folder",
        "Složka +" => "Folder +",
        "Složka konfigurace nebo záloh není běžný adresář." => "The configuration or backup folder is not a regular directory.",
        "Složku nelze kopírovat do sebe." => "Cannot copy a folder into itself.",
        "Soubor" => "File",
        "Soubor nebyl nalezen mezi přílohami vydání." => "The file was not found among the release assets.",
        "Soubor nemá příponu" => "The file has no extension",
        "Soubor nepatří k tomuto vydání." => "The file does not belong to this release.",
        "Správce souborů pro Windows a Linux" => "File manager for Windows and Linux",
        "Spusť Nexus FM v interaktivním terminálu." => "Run Nexus FM in an interactive terminal.",
        "Stažené" => "Downloads",
        "Stiskni novou zkratku" => "Press a new shortcut",
        "Stránka vydání předána prohlížeči." => "Release page sent to the browser.",
        "Světlý" => "Light",
        "Světlý / tmavý motiv" => "Light / dark theme",
        "Tento název je ve Windows vyhrazen." => "This name is reserved on Windows.",
        "Terminál" => "Terminal",
        "Terminál   ·   kliknutím aktivovat" => "Terminal   ·   click to focus",
        "Tmavý" => "Dark",
        "Toto sestavení obsahuje pouze terminálový režim." => "This build only includes terminal mode.",
        "Tuto zkratku už používáš." => "You already use this shortcut.",
        "U jedné kopie nabídne volný název. Existující soubory nepřepíše." => "Suggests an available name for a single copy. Never overwrites existing files.",
        "U souboru zvol Otevřít v… a zaškrtni Vždy používat tento program." => "Choose Open with… for a file and select Always use this program.",
        "Ukončit Nexus FM" => "Quit Nexus FM",
        "Ukončit Nexus FM (další zkratka)" => "Quit Nexus FM (alternative)",
        "Uloženo" => "Saved",
        "Uloží nastavení, klávesy, přiřazení a relaci do složky backups v konfiguraci." => "Saves settings, keys, associations and session in the configuration backups folder.",
        "Umístění není dostupné." => "Location is not available.",
        "Upozorňovat na aktualizace" => "Notify about updates",
        "Upravit zkratky, vyřešit konflikty a obnovit výchozí hodnoty." => "Edit shortcuts, resolve conflicts and restore defaults.",
        "V aktivní složce vytvoří profil vzhledu, panelů a operací." => "Creates an appearance, panel and operations profile in the active folder.",
        "V tomto spuštění není co vrátit." => "Nothing to undo in this session.",
        "VLASTNÍ ZKRATKY   ·   F11 Nastavení" => "CUSTOM SHORTCUTS   ·   F11 Settings",
        "Velikost textu v terminálu určuje emulátor terminálu." => "Terminal text size is controlled by your terminal emulator.",
        "Velikost zdroje se během kopírování změnila." => "Source size changed during copying.",
        "Velikosti" => "Size",
        "Verze odpovědi nesouhlasí s požadovaným vydáním." => "The response version does not match the requested release.",
        "Vlastnosti" => "Properties",
        "Vlevo a vpravo   ·   Sekce       Nahoru a dolů   ·   Položky" => "Left and right   ·   Sections       Up and down   ·   Items",
        "Vložit" => "Paste",
        "Vlákno kopírování selhalo." => "Copy thread failed.",
        "Volný název se nepodařilo najít." => "Could not find an available name.",
        "Vpřed" => "Forward",
        "Vrátit" => "Undo",
        "Vrátit poslední přesun nebo přejmenování" => "Undo last move or rename",
        "Vrátit původní" => "Reset",
        "Vrátit spouštění v pracovní složce?" => "Start in the working folder again?",
        "Vrátit z koše" => "Restore from trash",
        "Vyber běžný soubor." => "Select a regular file.",
        "Vyber položku." => "Select an item.",
        "Vyber soubor .nfm." => "Select an .nfm file.",
        "Vyber soubor nebo složku." => "Select a file or folder.",
        "Vyber soubor." => "Select a file.",
        "Vybraný program nemá právo spuštění." => "The selected program is not executable.",
        "Vybraný soubor .nfm" => "Selected .nfm file",
        "Vydání není veřejná stabilní verze." => "The release is not a public stable version.",
        "Vydání obsahuje duplicitní soubory." => "The release contains duplicate files.",
        "Vyhrazená nebo nepodporovaná zkratka." => "Reserved or unsupported shortcut.",
        "Vyhrazená zkratka. Zkus jinou kombinaci." => "Reserved shortcut. Try another combination.",
        "Vyjmout" => "Cut",
        "Vypnout obnovu a smazat uloženou relaci?" => "Disable restore and delete the saved session?",
        "Vypnuto" => "Off",
        "Vytvořeno s pomocí AI." => "Created with AI assistance.",
        "Vytvořit" => "Create",
        "Vytvořit zálohu" => "Create backup",
        "Vyčistit  Ctrl+U" => "Clear  Ctrl+U",
        "Vzhled" => "Appearance",
        "VÝCHOZÍ OVLÁDÁNÍ" => "DEFAULT CONTROLS",
        "Výběr aplikace selhal." => "Application selection failed.",
        "Výběr podle masky" => "Select by pattern",
        "Výchozí" => "Default",
        "Výchozí   F2" => "Default   F2",
        "Vždy používat tento program" => "Always use this program",
        "Webový prohlížeč" => "Web browser",
        "Zadat cestu" => "Enter path",
        "Zadej jeden platný název bez cesty." => "Enter one valid name without a path.",
        "Zadej jen jeden režim." => "Specify only one mode.",
        "Zadej nejvýše dvě složky." => "Specify at most two folders.",
        "Zadej úplnou cestu k programu bez parametrů." => "Enter the full program path without arguments.",
        "Zadej úplnou cestu k programu." => "Enter the full program path.",
        "Zapnuto" => "On",
        "Zavřít   Esc" => "Close   Esc",
        "Zavřít záložku" => "Close tab",
        "Zkontrolovat novou verzi" => "Check for a new version",
        "Zkontrolovat nyní" => "Check now",
        "Zkopírováno." => "Copied.",
        "Zkratka" => "Shortcut",
        "Zkratky platí pro okno i terminál. Změnu uložíš potvrzením." => "Shortcuts apply to the window and terminal. Confirm to save the change.",
        "Zkratky se změnily jinde. Zavři a znovu otevři nastavení." => "Shortcuts were changed elsewhere. Close and reopen settings.",
        "Zmenšit" => "Zoom out",
        "Změna platí ihned pro okno i terminál a uloží se pro příští spuštění." => "Changes immediately in the window and terminal and is saved for the next launch.",
        "Změna platí pro novou relaci shellu. Běžící shell nejdřív ukonči." => "Applies to a new shell session. Exit the running shell first.",
        "Změnit   Enter" => "Change   Enter",
        "Změnit motiv" => "Change theme",
        "Změní aktivní panel a výchozí zobrazení." => "Changes the active panel and default view.",
        "Změní aktivní panel a výchozí řazení." => "Changes the active panel and default sorting.",
        "Změní rozložení a uloží ho jako výchozí." => "Changes the layout and saves it as the default.",
        "Změněno" => "Modified",
        "Zobrazení záložky" => "Tab view",
        "Zobrazit nebo skrýt postranní panel" => "Show or hide sidebar",
        "Zpět" => "Back",
        "Zrušit" => "Cancel",
        "Zrušit   Esc" => "Cancel   Esc",
        "Zrušit přiřazení   F4" => "Remove association   F4",
        "Zrušit výchozí složky" => "Clear default folders",
        "Zveřejněné vydání nebylo nalezeno." => "Published release not found.",
        "Zvětšit" => "Zoom in",
        "Záloha konfigurace odmítla odkaz nebo zvláštní soubor." => "Configuration backup rejected a link or special file.",
        "Zálohovat konfiguraci" => "Back up configuration",
        "Záložka neexistuje." => "Tab does not exist.",
        "datum změny ↓" => "modified ↓",
        "jiné" => "other",
        "název ↑" => "name ↑",
        "odkaz" => "link",
        "přesune" => "moves",
        "složka" => "folder",
        "velikost ↓" => "size ↓",
        "výš" => "up",
        "včetně skrytých  " => "including hidden  ",
        "zkopíruje" => "copies",
        "·  aktivní" => "·  active",
        "ÚLOŽIŠTĚ" => "STORAGE",
        "Úplné podmínky jsou v souboru LICENSE." => "See LICENSE for the complete terms.",
        "Čtyři panely" => "Four panels",
        "Část nastavení nebo relace nebyla dostupná. Používám náhradní hodnoty." => "Some settings or session data were unavailable. Using fallback values.",
        "Část názvu" => "Part of name",
        "Řadit" => "Sort",
        "Řadit podle" => "Sort by",
        "Řazení podle názvu, velikosti nebo data" => "Sort by name, size or date",
        "Žádná další složka v historii." => "No more folders in history.",
        "Žádná shoda" => "No match",
        "Žádná shoda. Zkus jiný název nebo vyčisti hledání." => "No match. Try another name or clear the search.",
        "Žádná uložená přiřazení" => "No saved associations",
        "Žádná zavřená záložka." => "No closed tab to restore.",
        "Žádný další podporovaný shell nebyl nalezen." => "No other supported shell was found.",
        "… další obsah přesahuje 64 KiB" => "… more content beyond 64 KiB",
        "↑ ↓ vybrat    •    Ctrl+U vyčistit hledání" => "↑ ↓ select    •    Ctrl+U clear search",
        "↑ ↓ vybrat   ·   Enter otevřít   ·   Esc zpět" => "↑ ↓ select   ·   Enter open   ·   Esc back",
        "Sloupec s datem" => "Date column",
        "Zastavit" => "Stop",
        "Kontroluji…" => "Checking…",
        "Aktualizace: F11 → Aktualizace · Historie: CHANGELOG.cs.md" => "Updates: F11 → Updates · History: CHANGELOG.md",
        "Hotovo." => "Done.",
        "Hotovo" => "Done",
        "Obnoveno." => "Restored.",
        "Obnoveno" => "Restored",
        "Velikost" => "Size",
        "Hledat" => "Search",
        "Soubor +" => "File +",
        "ANO" => "YES",
        "    Datum ↓" => "    Date ↓",
        "Velikost ↓" => "Size ↓",
        "Datum" => "Date",
        "Neznámá chyba" => "Unknown error",
        "Ctrl+L Cesta" => "Ctrl+L Path",
        "^L Cesta" => "^L Path",
        "Q Konec" => "Q Quit",
        _ => source,
    }
}

#[cfg(test)]
#[path = "i18n_tests.rs"]
mod tests;
