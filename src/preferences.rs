use crate::{
    app::{App, Pane},
    files::{error, Kind},
    session,
    storage::invalid,
};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

const FILE: &str = "preferences.v2";
const LEGACY: &str = "preferences.v1";
const PROFILE: &str = "NFM-profile.nfm";
pub const SECTIONS: [&str; 8] = [
    "Obecné",
    "Vzhled",
    "Panely",
    "Aplikace",
    "Terminál",
    "Operace",
    "Profily",
    "Aktualizace",
];
#[cfg(unix)]
const SHELLS: [&str; 4] = ["Výchozí", "/bin/sh", "/bin/bash", "/bin/zsh"];
#[cfg(windows)]
const SHELLS: [&str; 3] = ["Výchozí", "Windows PowerShell", "PowerShell 7"];
#[derive(Clone, Debug, PartialEq)]
pub struct Prefs {
    pub restore: bool,
    pub folders: Vec<PathBuf>,
    light: bool,
    sidebar: bool,
    pub view: u8,
    layout: usize,
    sort: u8,
    hidden: bool,
    pub date: bool,
    pub font: u8,
    pub compact: bool,
    shell: usize,
    pub number_copies: bool,
    pub protect_trash: bool,
    pub update_notifications: bool,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            restore: true,
            folders: vec![],
            light: false,
            sidebar: true,
            view: 0,
            layout: 2,
            sort: 0,
            hidden: false,
            date: true,
            font: 15,
            compact: false,
            shell: 0,
            number_copies: false,
            protect_trash: false,
            update_notifications: false,
        }
    }
}
impl Prefs {
    pub fn shell_name(&self) -> String {
        #[cfg(unix)]
        {
            if self.shell == 0 {
                std::env::var("SHELL").unwrap_or("/bin/sh".into())
            } else {
                SHELLS[self.shell].into()
            }
        }
        #[cfg(windows)]
        {
            let root = std::env::var_os("SystemRoot")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
            match self.shell {
                1 => root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
                2 => std::env::var_os("ProgramFiles")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from(r"C:\Program Files"))
                    .join(r"PowerShell\7\pwsh.exe"),
                _ => root.join(r"System32\cmd.exe"),
            }
            .to_string_lossy()
            .into_owned()
        }
    }
    // A transferable profile deliberately contains no commands, programs or paths.
    fn profile(&self) -> String {
        format!(
            "NFM1 {} {} {} {} {} {} {} {} {} {} {}\n",
            self.light as u8,
            self.sidebar as u8,
            self.view,
            self.layout,
            self.sort,
            self.hidden as u8,
            self.date as u8,
            self.font,
            self.compact as u8,
            self.number_copies as u8,
            self.protect_trash as u8
        )
    }
    fn import(&mut self, text: &str) -> io::Result<()> {
        let mut fields = text.split_ascii_whitespace();
        if fields.next() != Some("NFM1") {
            return Err(invalid());
        }
        let mut next = |min, max| {
            fields
                .next()
                .and_then(|s| s.parse::<u8>().ok())
                .filter(|v| (min..=max).contains(v))
                .ok_or_else(invalid)
        };
        self.light = next(0, 1)? != 0;
        self.sidebar = next(0, 1)? != 0;
        self.view = next(0, 2)?;
        self.layout = next(1, 4)? as usize;
        self.sort = next(0, 2)?;
        self.hidden = next(0, 1)? != 0;
        self.date = next(0, 1)? != 0;
        self.font = next(13, 19)?;
        self.compact = next(0, 1)? != 0;
        self.number_copies = next(0, 1)? != 0;
        self.protect_trash = next(0, 1)? != 0;
        if fields.next().is_some() {
            return Err(invalid());
        }
        Ok(())
    }
    fn save(&self, dir: &Path) -> io::Result<()> {
        let mut data = self.profile();
        data.push_str(&format!(
            "{} {} {}\n",
            self.restore as u8, self.shell, self.update_notifications as u8
        ));
        for p in &self.folders {
            data.push_str(&session::encode(p));
            data.push('\n');
        }
        crate::storage::write(&dir.join(FILE), &data)
    }
    pub fn load(dir: Option<&Path>) -> io::Result<Self> {
        let mut p = Self::default();
        let Some(dir) = dir else { return Ok(p) };
        let (data, legacy) = match crate::storage::read(&dir.join(FILE)) {
            Ok(data) => (data, false),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                match crate::storage::read(&dir.join(LEGACY)) {
                    Ok(data) => (data, true),
                    Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(p),
                    Err(e) => return Err(e),
                }
            }
            Err(e) => return Err(e),
        };
        let mut lines = data.lines();
        p.import(lines.next().ok_or_else(invalid)?)?;
        let options: Vec<_> = lines
            .next()
            .ok_or_else(invalid)?
            .split_ascii_whitespace()
            .collect();
        if options.len() != if legacy { 2 } else { 3 } {
            return Err(invalid());
        }
        let (restore, shell) = (options[0], options[1]);
        if !legacy {
            p.update_notifications = match options[2] {
                "0" => false,
                "1" => true,
                _ => return Err(invalid()),
            };
        }
        p.restore = match restore {
            "0" => false,
            "1" => true,
            _ => return Err(invalid()),
        };
        p.shell = shell
            .parse()
            .ok()
            .filter(|v: &usize| *v < SHELLS.len())
            .ok_or_else(invalid)?;
        p.folders = lines.map(session::decode).collect::<io::Result<_>>()?;
        if !matches!(p.folders.len(), 0 | 2) {
            return Err(invalid());
        }
        Ok(p)
    }
    pub fn migrate(dir: &Path) -> io::Result<()> {
        let prefs = Self::load(Some(dir))?;
        if !dir.join(FILE).try_exists()? && dir.join(LEGACY).try_exists()? {
            prefs.save(dir)?;
        }
        Ok(())
    }
}
pub fn free_name(dest: &Path, name: &str) -> io::Result<String> {
    let p = Path::new(name);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or(name);
    let ext = &name[stem.len()..];
    for i in 2..10002 {
        let suggestion = format!("{stem} ({i}){ext}");
        match fs::symlink_metadata(dest.join(&suggestion)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(suggestion),
            Err(e) => return Err(e),
            _ => (),
        }
    }
    Err(error(crate::i18n::text("Volný název se nepodařilo najít.")))
}
#[derive(Default)]
pub struct Panel {
    pub section: usize,
    pub index: usize,
    pub confirm: Option<String>,
    pub message: String,
    pub failed: bool,
    apps: Vec<(String, String)>,
}
#[derive(Clone, Copy, PartialEq)]
enum OptionId {
    Language,
    Restore,
    Folders,
    ClearFolders,
    Keys,
    Light,
    Font,
    Compact,
    Sidebar,
    Layout,
    View,
    Sort,
    Hidden,
    Date,
    Remove,
    Shell,
    Copies,
    Trash,
    Export,
    Import,
    Info,
    AutoUpdates,
    CheckUpdates,
    ReleasePage,
    Backup,
}
pub struct Row {
    id: OptionId,
    pub name: String,
    pub value: String,
    pub hint: String,
}
fn yes(b: bool) -> &'static str {
    if b {
        crate::i18n::text("Zapnuto")
    } else {
        crate::i18n::text("Vypnuto")
    }
}
impl App {
    pub fn open_preferences(&mut self) {
        self.options = Some(Panel::default());
    }
    pub fn pref_rows(&self) -> Vec<Row> {
        use OptionId::*;
        let panel = self.options.as_ref().unwrap();
        let p = &self.prefs;
        let mut rows = vec![];
        let mut row = |id, name: &str, value: &str, hint: &str| {
            rows.push(Row {
                id,
                name: name.into(),
                value: value.into(),
                hint: hint.into(),
            })
        };
        match panel.section {
            0 => {
                row(
                    Restore,
                    crate::i18n::text("Obnovit poslední relaci"),
                    yes(p.restore),
                    crate::i18n::text("Po ukončení uloží panely, záložky, kurzor a motiv."),
                );
                row(
                    Folders,
                    crate::i18n::text("Nastavit výchozí složky"),
                    crate::i18n::text("První dva panely"),
                    crate::i18n::text(
                        "Použijí se bez uložené relace a bez cest na příkazové řádce.",
                    ),
                );
                if !p.folders.is_empty() {
                    row(
                        ClearFolders,
                        crate::i18n::text("Zrušit výchozí složky"),
                        crate::i18n::text("Vrátit původní"),
                        &format!("{}  ·  {}", p.folders[0].display(), p.folders[1].display()),
                    )
                }
                row(
                    Keys,
                    crate::i18n::text("Klávesové zkratky"),
                    "Tab",
                    crate::i18n::text(
                        "Upravit zkratky, vyřešit konflikty a obnovit výchozí hodnoty.",
                    ),
                );
                row(
                    Language,
                    crate::i18n::text("Jazyk / Language"),
                    crate::i18n::current().name(),
                    crate::i18n::text(
                        "Změna platí ihned pro okno i terminál a uloží se pro příští spuštění.",
                    ),
                );
            }
            1 => {
                row(
                    Light,
                    crate::i18n::text("Barevný motiv"),
                    if self.light {
                        crate::i18n::text("Světlý")
                    } else {
                        crate::i18n::text("Tmavý")
                    },
                    crate::i18n::text("Platí i pro terminál."),
                );
                row(
                    Sidebar,
                    crate::i18n::text("Postranní panel"),
                    yes(self.sidebar),
                    crate::i18n::text("Na malé obrazovce zůstane dostupný přes klávesnici."),
                );
                row(
                    Font,
                    crate::i18n::text("Písmo názvů v okně"),
                    &format!("{} px", p.font),
                    crate::i18n::text("Velikost textu v terminálu určuje emulátor terminálu."),
                );
                row(
                    Compact,
                    crate::i18n::text("Hustota seznamu v okně"),
                    if p.compact {
                        crate::i18n::text("Kompaktní")
                    } else {
                        crate::i18n::text("Běžná")
                    },
                    crate::i18n::text("Menší mezery zobrazí více řádků."),
                );
            }
            2 => {
                let pane = self.pane();
                row(
                    Layout,
                    crate::i18n::text("Rozložení"),
                    [
                        "",
                        crate::i18n::text("Jeden panel"),
                        crate::i18n::text("Dva panely"),
                        crate::i18n::text("Panel a náhled"),
                        crate::i18n::text("Čtyři panely"),
                    ][self.layout],
                    crate::i18n::text("Změní rozložení a uloží ho jako výchozí."),
                );
                row(
                    View,
                    crate::i18n::text("Zobrazení záložky"),
                    [
                        crate::i18n::text("Automaticky"),
                        crate::i18n::text("Seznam"),
                        crate::i18n::text("Mřížka"),
                    ][p.view as usize],
                    crate::i18n::text(
                        "Pro aktuální a nové záložky. Automatika v okně rozpozná obrázky.",
                    ),
                );
                row(
                    Sort,
                    crate::i18n::text("Řadit podle"),
                    [
                        crate::i18n::text("Názvu"),
                        crate::i18n::text("Velikosti"),
                        crate::i18n::text("Data"),
                    ][pane.sort as usize],
                    crate::i18n::text("Změní aktivní panel a výchozí řazení."),
                );
                row(
                    Hidden,
                    crate::i18n::text("Skryté soubory"),
                    yes(pane.hidden),
                    crate::i18n::text("Změní aktivní panel a výchozí zobrazení."),
                );
                row(
                    Date,
                    crate::i18n::text("Sloupec s datem"),
                    yes(p.date),
                    crate::i18n::text("Datum se ukazuje v dostatečně širokém seznamu."),
                );
            }
            3 => {
                if panel.apps.is_empty() {
                    row(
                        Info,
                        crate::i18n::text("Žádná uložená přiřazení"),
                        "",
                        crate::i18n::text(
                            "U souboru zvol Otevřít v… a zaškrtni Vždy používat tento program.",
                        ),
                    )
                }
                for (ext, app) in &panel.apps {
                    row(
                        Remove,
                        &format!(".{ext}"),
                        app,
                        &crate::i18n::format!(
                            "{app}  ·  Enter zruší přiřazení v Nexus FM.",
                            "{app}  ·  Enter removes the association in Nexus FM."
                        ),
                    )
                }
            }
            4 => row(
                Shell,
                crate::i18n::text("Příkazový řádek"),
                crate::i18n::text(SHELLS[p.shell]),
                crate::i18n::text(
                    "Změna platí pro novou relaci shellu. Běžící shell nejdřív ukonči.",
                ),
            ),
            5 => {
                row(
                    Copies,
                    crate::i18n::text("Při shodě názvu kopie"),
                    if p.number_copies {
                        crate::i18n::text("Navrhnout číslo")
                    } else {
                        crate::i18n::text("Zastavit")
                    },
                    crate::i18n::text(
                        "U jedné kopie nabídne volný název. Existující soubory nepřepíše.",
                    ),
                );
                row(
                    Trash,
                    crate::i18n::text("Odložení do koše"),
                    if p.protect_trash {
                        crate::i18n::text("Blokováno")
                    } else {
                        crate::i18n::text("Potvrdit ANO")
                    },
                    crate::i18n::text(
                        "Blokování zakáže přesun do .NFM-trash. Obnovení zůstane dostupné.",
                    ),
                );
            }
            6 => {
                row(
                    Export,
                    crate::i18n::text("Exportovat předvolby"),
                    PROFILE,
                    crate::i18n::text("V aktivní složce vytvoří profil vzhledu, panelů a operací."),
                );
                row(
                    Import,
                    crate::i18n::text("Importovat předvolby"),
                    crate::i18n::text("Vybraný soubor .nfm"),
                    crate::i18n::text(
                        "Použije vzhled, panely a operace. Cesty, aplikace a klávesy nezmění.",
                    ),
                );
                row(
                    Backup,
                    crate::i18n::text("Zálohovat konfiguraci"),
                    crate::i18n::text("Vytvořit zálohu"),
                    crate::i18n::text("Uloží nastavení, klávesy, přiřazení a relaci do složky backups v konfiguraci."),
                );
            }
            _ => {
                row(AutoUpdates, crate::i18n::text("Upozorňovat na aktualizace"), yes(p.update_notifications), crate::i18n::text("Při spuštění ověří stabilní vydání na GitHubu. Odesílá jen běžný HTTPS požadavek bez cest či nastavení."));
                row(
                    CheckUpdates,
                    crate::i18n::text("Zkontrolovat novou verzi"),
                    if self.updates.pending() {
                        crate::i18n::text("Kontroluji…")
                    } else {
                        crate::i18n::text("Zkontrolovat nyní")
                    },
                    &self.updates.message,
                );
                row(
                    ReleasePage,
                    crate::i18n::text("Otevřít stránku vydání"),
                    crate::i18n::text("Webový prohlížeč"),
                    &self.updates.message,
                );
            }
        }
        rows
    }
    pub fn pref_section(&mut self, n: usize) {
        if let Some(panel) = self.options.as_mut() {
            if panel.confirm.is_some() {
                return;
            }
            *panel = Panel {
                section: n % SECTIONS.len(),
                ..Default::default()
            };
            if panel.section == 3 {
                panel.apps = self.associations.list();
            }
        }
    }
    pub fn preference_key(&mut self, key: &str, page: usize) {
        use OptionId::*;
        let rows = self.pref_rows();
        let panel = self.options.as_mut().unwrap();
        let i = panel.index.min(rows.len() - 1);
        let id = rows[i].id;
        if panel.confirm.is_some() && key != "Enter" {
            if key == "Esc" {
                panel.confirm = None;
            }
            return;
        }
        panel.message.clear();
        panel.failed = false;
        match key {
            "Esc" | "F11" => self.options = None,
            "Tab" | "Shift+Tab" => {
                self.options = None;
                self.open_settings()
            }
            "Up" => panel.index = i.saturating_sub(1),
            "Down" => panel.index = (i + 1).min(rows.len() - 1),
            "Home" => panel.index = 0,
            "End" => panel.index = rows.len() - 1,
            "PageDown" => panel.index = (i + page).min(rows.len() - 1),
            "PageUp" => panel.index = i.saturating_sub(page),
            "Left" | "Right" => {
                let next = panel.section + if key == "Left" { SECTIONS.len() - 1 } else { 1 };
                self.pref_section(next)
            }
            "Enter" | "Space" => {
                if id == CheckUpdates {
                    self.updates.start(false);
                    panel.message = self.updates.message.clone();
                    return;
                }
                if id == ReleasePage {
                    let url = self
                        .updates
                        .latest
                        .as_ref()
                        .map(|r| r.url())
                        .unwrap_or_else(|| crate::updates::RELEASES.into());
                    match self.opener.release_page(&url) {
                        Ok(()) => {
                            panel.message =
                                crate::i18n::text("Stránka vydání předána prohlížeči.").into()
                        }
                        Err(e) => {
                            panel.failed = true;
                            panel.message = e.to_string();
                        }
                    }
                    return;
                }
                if id == Backup {
                    let result = self
                        .settings_dir
                        .as_deref()
                        .ok_or_else(|| error(crate::i18n::text("Chybí složka nastavení.")))
                        .and_then(crate::configuration::backup);
                    match result {
                        Ok(path) => {
                            panel.message =
                                crate::i18n::format!("Záloha: {}", "Backup: {}", path.display())
                        }
                        Err(e) => {
                            panel.failed = true;
                            panel.message = e.to_string();
                        }
                    }
                    return;
                }
                if id == Keys {
                    self.options = None;
                    self.open_settings();
                    return;
                }
                if id == Info {
                    return;
                }
                if panel.confirm.take().is_none() {
                    panel.confirm = match id {
                        Restore if self.prefs.restore => Some(
                            crate::i18n::text("Vypnout obnovu a smazat uloženou relaci?").into(),
                        ),
                        ClearFolders => {
                            Some(crate::i18n::text("Vrátit spouštění v pracovní složce?").into())
                        }
                        Folders => Some(crate::i18n::format!(
                            "Uložit {} a {}?",
                            "Save {} and {}?",
                            self.panes[0].path.display(),
                            self.panes[1].path.display()
                        )),
                        Remove => Some(crate::i18n::format!(
                            "Zrušit přiřazení pro {}?",
                            "Remove the association for {}?",
                            rows[i].name
                        )),
                        Import => Some(
                            crate::i18n::text("Použít profil z vybraného souboru .nfm?").into(),
                        ),
                        Export => Some(crate::i18n::format!(
                            "Uložit {PROFILE} do {}?",
                            "Save {PROFILE} in {}?",
                            self.panes[self.active].path.display()
                        )),
                        _ => None,
                    };
                    if panel.confirm.is_some() {
                        return;
                    }
                }
                let result = self.change_preference(id, i);
                let last = self.pref_rows().len() - 1;
                let panel = self.options.as_mut().unwrap();
                panel.index = i.min(last);
                match result {
                    Ok(()) => panel.message = crate::i18n::text("Uloženo").into(),
                    Err(e) => {
                        panel.message = e.to_string();
                        panel.failed = true
                    }
                }
            }
            _ => (),
        }
    }
    pub fn apply_defaults(&mut self) -> io::Result<()> {
        self.light = self.prefs.light;
        self.sidebar = self.prefs.sidebar;
        self.set_layout(self.prefs.layout)?;
        for p in &mut self.panes {
            if p.sort != self.prefs.sort || p.hidden != self.prefs.hidden {
                p.sort = self.prefs.sort;
                p.hidden = self.prefs.hidden;
                p.load(p.path.clone())?;
            }
            p.tabs[p.tab].grid = self.prefs.grid(self.visual, p);
        }
        Ok(())
    }
    pub fn set_layout(&mut self, layout: usize) -> io::Result<()> {
        if layout == 4 && self.panes.len() == 2 {
            let mut additional = Vec::new();
            for pane in &self.panes {
                let mut new = Pane::empty(pane.path.clone());
                new.hidden = self.prefs.hidden;
                new.sort = self.prefs.sort;
                new.load(pane.path.clone())?;
                new.tabs[0].grid = self.prefs.grid(self.visual, &new);
                additional.push(new);
            }
            self.panes.extend(additional);
        }
        if layout == 2 {
            self.active %= 2;
        }
        self.layout = layout;
        Ok(())
    }
    fn change_preference(&mut self, id: OptionId, i: usize) -> io::Result<()> {
        use OptionId::*;
        let dir = self
            .settings_dir
            .clone()
            .ok_or_else(|| error(crate::i18n::text("Chybí složka nastavení.")))?;
        if id == Language {
            crate::i18n::save(&dir, crate::i18n::current().other())?;
            self.status.clear();
            self.updates = Default::default();
            return Ok(());
        }
        let mut p = self.prefs.clone();
        let active = self.pane();
        match id {
            Restore => p.restore = !p.restore,
            Folders => p.folders = self.panes[..2].iter().map(|p| p.path.clone()).collect(),
            ClearFolders => p.folders.clear(),
            Light => p.light = !self.light,
            Sidebar => p.sidebar = !self.sidebar,
            Font => p.font = if p.font >= 19 { 13 } else { p.font + 2 },
            Compact => p.compact = !p.compact,
            View => p.view = (p.view + 1) % 3,
            Layout => p.layout = self.layout % 4 + 1,
            Sort => p.sort = (active.sort + 1) % 3,
            Hidden => p.hidden = !active.hidden,
            Date => p.date = !p.date,
            Copies => p.number_copies = !p.number_copies,
            Trash => p.protect_trash = !p.protect_trash,
            AutoUpdates => p.update_notifications = !p.update_notifications,
            Shell => {
                for _ in 0..SHELLS.len() {
                    p.shell = (p.shell + 1) % SHELLS.len();
                    if p.shell == 0 || Path::new(&p.shell_name()).is_file() {
                        break;
                    }
                }
                if p.shell == self.prefs.shell {
                    return Err(error(crate::i18n::text(
                        "Žádný další podporovaný shell nebyl nalezen.",
                    )));
                }
            }
            Export => {
                let path = active.path.join(PROFILE);
                let mut file = fs::File::create_new(&path)?;
                let mut snapshot = p;
                snapshot.light = self.light;
                snapshot.layout = self.layout;
                snapshot.sidebar = self.sidebar;
                snapshot.sort = active.sort;
                snapshot.hidden = active.hidden;
                snapshot.view = if active.grid() { 2 } else { 1 };
                file.write_all(snapshot.profile().as_bytes())?;
                file.sync_all()?;
                self.refresh(Some(&path));
                return Ok(());
            }
            Import => {
                let e = active
                    .current()
                    .filter(|e| e.kind == Kind::File)
                    .ok_or_else(|| error(crate::i18n::text("Vyber soubor .nfm.")))?;
                let path = active.path.join(&e.name);
                if crate::associations::extension(&path).as_deref() != Some("nfm") {
                    return Err(error(crate::i18n::text("Vyber soubor .nfm.")));
                }
                p.import(&crate::storage::read(&path)?)?;
            }
            Remove => {
                let panel = self.options.as_mut().unwrap();
                self.associations.clear(&panel.apps[i].0)?;
                panel.apps.remove(i);
                return Ok(());
            }
            _ => return Ok(()),
        }
        if Prefs::load(Some(&dir)).is_ok_and(|stored| stored != self.prefs) {
            return Err(error(crate::i18n::text(
                "Nastavení změnilo jiné okno. Spusť Nexus FM znovu.",
            )));
        }
        p.save(&dir)?;
        self.prefs = p;
        match id {
            Restore if !self.prefs.restore => match fs::remove_file(dir.join(session::FILE)) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => (),
            },
            Light => self.light = self.prefs.light,
            Sidebar => self.sidebar = self.prefs.sidebar,
            Layout => self.set_layout(self.prefs.layout)?,
            View => {
                let pane = &mut self.panes[self.active];
                pane.tabs[pane.tab].grid = self.prefs.grid(self.visual, pane);
            }
            Sort | Hidden => {
                let pane = &mut self.panes[self.active];
                let old = pane.current().map(|e| pane.path.join(&e.name));
                if id == Sort {
                    pane.sort = self.prefs.sort
                } else {
                    pane.hidden = self.prefs.hidden
                }
                pane.load(pane.path.clone())?;
                if let Some(path) = old {
                    pane.select(&path)
                }
            }
            Import => self.apply_defaults()?,
            _ => (),
        }
        Ok(())
    }
}
impl Prefs {
    pub fn grid(&self, visual: bool, p: &Pane) -> bool {
        if self.view != 0 || !visual {
            return self.view == 2;
        }
        let images = p
            .items
            .iter()
            .filter(|e| crate::app::image_file(Path::new(&e.name)))
            .count();
        images > 0 && images * 2 >= p.items.len()
    }
}
