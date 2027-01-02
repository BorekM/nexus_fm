use crate::files::{self, error, Entry, Kind, Progress};
use crossterm::event::{KeyCode as K, KeyEvent, KeyModifiers as M};
use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
    sync::{atomic::Ordering, Arc},
    thread::{self, JoinHandle},
};

#[derive(Clone, Debug)]
pub struct Tab {
    pub path: PathBuf,
    pub grid: bool,
    back: Vec<PathBuf>,
    forward: Vec<PathBuf>,
}
impl Tab {
    pub(crate) fn new(path: PathBuf) -> Self {
        Self {
            path,
            grid: false,
            back: vec![],
            forward: vec![],
        }
    }
}
pub struct Pane {
    pub path: PathBuf,
    pub items: Vec<Entry>,
    pub index: usize,
    pub top: usize,
    pub marked: BTreeSet<usize>,
    pub anchor: usize,
    pub tabs: Vec<Tab>,
    pub tab: usize,
    closed: Vec<Tab>,
    pub hidden: bool,
    pub sort: u8,
}
impl Pane {
    pub fn open(path: &Path) -> io::Result<Self> {
        let path = fs::canonicalize(path)?;
        let mut p = Self::empty(path);
        p.load(p.path.clone())?;
        Ok(p)
    }
    pub(crate) fn empty(path: PathBuf) -> Self {
        Self {
            tabs: vec![Tab::new(path.clone())],
            tab: 0,
            closed: vec![],
            hidden: false,
            sort: 0,
            path,
            items: vec![],
            index: 0,
            top: 0,
            marked: BTreeSet::new(),
            anchor: 0,
        }
    }
    pub(crate) fn load(&mut self, path: PathBuf) -> io::Result<()> {
        let mut items = files::list(&path)?;
        if !self.hidden {
            items.retain(|e| !e.hidden);
        }
        match self.sort {
            1 => items.sort_by_key(|e| (e.kind, std::cmp::Reverse(e.size))),
            2 => items.sort_by_key(|e| (e.kind, std::cmp::Reverse(e.modified))),
            _ => (),
        }
        self.index = usize::from(items.len() > 1 && items[0].kind == Kind::Parent);
        self.anchor = self.index;
        self.top = 0;
        self.marked.clear();
        self.items = items;
        self.path = path;
        Ok(())
    }
    pub fn grid(&self) -> bool {
        self.tabs[self.tab].grid
    }
    pub fn navigate(&mut self, path: &Path) -> io::Result<()> {
        let dest = fs::canonicalize(path)?;
        let prev = self.path.clone();
        self.load(dest.clone())?;
        if prev.parent() == Some(&dest) {
            self.select(&prev)
        }
        let tab = &mut self.tabs[self.tab];
        if dest != prev {
            tab.back.push(prev);
            tab.forward.clear();
            tab.path = dest;
        }
        Ok(())
    }
    pub fn history(&mut self, back: bool) -> io::Result<()> {
        let t = &self.tabs[self.tab];
        let path = if back { &t.back } else { &t.forward }
            .last()
            .ok_or_else(|| error(crate::i18n::text("Žádná další složka v historii.")))?
            .clone();
        self.load(path.clone())?;
        let t = &mut self.tabs[self.tab];
        let old = std::mem::replace(&mut t.path, path);
        if back {
            t.back.pop();
            t.forward.push(old)
        } else {
            t.forward.pop();
            t.back.push(old)
        }
        Ok(())
    }
    pub fn new_tab(&mut self, path: &Path) -> io::Result<()> {
        self.load(fs::canonicalize(path)?)?;
        self.tab = self.tabs.len();
        self.tabs.push(Tab::new(self.path.clone()));
        Ok(())
    }
    pub fn switch(&mut self, i: usize) -> io::Result<()> {
        let t = self
            .tabs
            .get(i)
            .ok_or_else(|| error(crate::i18n::text("Záložka neexistuje.")))?;
        self.load(t.path.clone())?;
        self.tab = i;
        Ok(())
    }
    pub fn close(&mut self, i: usize) -> io::Result<()> {
        if self.tabs.len() <= 1 {
            return Err(error(crate::i18n::text("Poslední záložku nelze zavřít.")));
        }
        if self.tab == i {
            self.switch(if i == 0 { 1 } else { i - 1 })?
        }
        if i < self.tab {
            self.tab -= 1
        }
        self.closed.push(self.tabs.remove(i));
        Ok(())
    }
    fn reopen(&mut self) -> io::Result<()> {
        let t = self
            .closed
            .last()
            .ok_or_else(|| error(crate::i18n::text("Žádná zavřená záložka.")))?;
        self.load(t.path.clone())?;
        self.tab = self.tabs.len();
        self.tabs.push(self.closed.pop().unwrap());
        Ok(())
    }
    pub(crate) fn select(&mut self, path: &Path) {
        if let Some(i) = self
            .items
            .iter()
            .position(|e| Some(e.name.as_os_str()) == path.file_name())
        {
            self.index = i;
            self.anchor = i
        }
    }
    pub fn current(&self) -> Option<&Entry> {
        self.items.get(self.index)
    }
    fn selected(&self) -> io::Result<PathBuf> {
        let entry = self
            .current()
            .filter(|e| e.kind != Kind::Parent)
            .ok_or_else(|| error(crate::i18n::text("Vyber soubor nebo složku.")))?;
        Ok(self.path.join(&entry.name))
    }
    fn sources(&self) -> io::Result<Vec<PathBuf>> {
        if self.marked.is_empty() {
            return Ok(vec![self.selected()?]);
        }
        Ok(self
            .marked
            .iter()
            .map(|&i| self.path.join(&self.items[i].name))
            .collect())
    }
    pub fn mark(&mut self, i: usize, toggle: bool, range: bool) {
        if i >= self.items.len() {
            return;
        }
        self.index = i;
        if !toggle {
            self.marked.clear()
        }
        if range {
            for j in self.anchor.min(i)..=self.anchor.max(i) {
                if self.items[j].kind != Kind::Parent {
                    self.marked.insert(j);
                }
            }
        } else {
            self.anchor = i;
            if toggle && self.items[i].kind != Kind::Parent && !self.marked.remove(&i) {
                self.marked.insert(i);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Go,
    Rename,
    New,
    Copy,
    Move,
    Folder,
    Trash,
    Find,
    Palette,
    OpenWith,
    Context,
    Mask,
}
impl Action {
    pub fn has_choices(self) -> bool {
        matches!(self, Self::Palette | Self::Context | Self::OpenWith)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Go => crate::i18n::text("Přejít do složky"),
            Self::Rename => crate::i18n::text("Nový název"),
            Self::New => crate::i18n::text("Nový soubor"),
            Self::Copy => crate::i18n::text("Kopírovat do druhého panelu jako"),
            Self::Move => crate::i18n::text("Přesunout do druhého panelu jako"),
            Self::Folder => crate::i18n::text("Nová složka"),
            Self::Trash => crate::i18n::text("Přesunout do .NFM-trash? Napiš ANO"),
            Self::Find => crate::i18n::text("Najít v tomto panelu"),
            Self::OpenWith => crate::i18n::text("Otevřít v…"),
            Self::Context => crate::i18n::text("Kontextová nabídka"),
            Self::Palette => crate::i18n::text("Příkazy a soubory  ·  > příkaz   @ oblíbené"),
            Self::Mask => crate::i18n::text("Označit podle masky, např. *.jpg"),
        }
    }
}
pub struct Prompt {
    pub action: Action,
    pub input: String,
    pub sources: Vec<PathBuf>,
    pub dest: PathBuf,
    pub from_clip: bool,
    pub apps: Vec<crate::chooser::Application>,
    pub extension: Option<String>,
    pub remember: bool,
    pub saved: Option<String>,
}
pub struct View {
    pub title: String,
    pub lines: Vec<String>,
    pub offset: usize,
    pub file: Option<PathBuf>,
}
struct Job {
    progress: Arc<Progress>,
    handle: JoinHandle<io::Result<()>>,
    dest: PathBuf,
}
pub struct App {
    pub panes: Vec<Pane>,
    pub active: usize,
    pub prompt: Option<Prompt>,
    pub view: Option<View>,
    pub status: String,
    pub failed: bool,
    pub quit: bool,
    undo: Vec<(PathBuf, PathBuf, bool)>,
    job: Option<Job>,
    pub sidebar: bool,
    pub nav: crate::navigation::Navigation,
    pub opener: crate::opener::Opener,
    pub associations: crate::associations::Store,
    pub light: bool,
    pub layout: usize,
    pub palette_index: usize,
    pub bookmarks: Vec<PathBuf>,
    pub recent: Vec<PathBuf>,
    pub shell: bool,
    clip: Option<(Vec<PathBuf>, bool)>,
    pub shortcuts: crate::shortcuts::Bindings,
    pub settings_dir: Option<PathBuf>,
    pub prefs: crate::preferences::Prefs,
    pub restored: bool,
    pub options: Option<crate::preferences::Panel>,
    pub editor: Option<crate::shortcuts::Editor>,
    pub visual: bool,
    pub columns: usize,
    pub updates: crate::updates::State,
}
pub fn config() -> Option<PathBuf> {
    let root = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::home_dir().map(|p| p.join(".config")))
    };
    root.filter(|p| p.is_absolute()).map(|p| config_in(&p))
}

pub(crate) fn config_in(root: &Path) -> PathBuf {
    let current = root.join("NFM");
    let legacy = root.join("nexus-fm");
    if matches!(current.try_exists(), Ok(false)) && legacy.is_dir() {
        legacy
    } else {
        current
    }
}
pub const OPEN_WITH_KEY: &str = "Ctrl+O";
pub const CONTEXT_KEY: &str = "Alt+O";
pub const CONTEXT_MENU: &[(&str, &str)] = &[
    ("Otevřít", "Enter"),
    ("Otevřít v…", OPEN_WITH_KEY),
    ("Náhled", "Space"),
    ("Kopírovat", "Ctrl+C"),
    ("Vyjmout", "Ctrl+X"),
    ("Vložit", "Ctrl+V"),
    ("Přejmenovat", "F2"),
    ("Do koše", "F8"),
    ("Vlastnosti", "Alt+Enter"),
];
pub const COMMANDS: &[(&str, &str)] = &[
    ("Kopírovat", "F5"),
    ("Přesunout", "F6"),
    ("Přejmenovat", "F2"),
    ("Náhled", "Space"),
    ("Otevřít", "Enter"),
    ("Otevřít v…", OPEN_WITH_KEY),
    ("Kontextová nabídka", CONTEXT_KEY),
    ("Nová složka", "F7"),
    ("Nový soubor", "F4"),
    ("Do koše", "F8"),
    ("Vrátit z koše", "F9"),
    ("Vrátit poslední přesun nebo přejmenování", "Ctrl+Z"),
    ("Hledat soubor", "Ctrl+F"),
    ("Zadat cestu", "Ctrl+L"),
    ("Vlastnosti", "Alt+Enter"),
    ("Nová záložka", "Ctrl+T"),
    ("Další záložka", "Ctrl+Tab"),
    ("Zavřít záložku", "Ctrl+W"),
    ("Obnovit záložku", "Ctrl+Shift+T"),
    ("Označit vše", "Ctrl+A"),
    ("Obrátit výběr", "Ctrl+I"),
    ("Výběr podle masky", "Ctrl+M"),
    ("Kopírovat do schránky", "Ctrl+C"),
    ("Vyjmout", "Ctrl+X"),
    ("Vložit", "Ctrl+V"),
    ("Oblíbené – přidat / odebrat", "Ctrl+D"),
    ("Skryté soubory", "Ctrl+H"),
    ("Obnovit panely", "Ctrl+R"),
    ("Terminál", "Alt+T"),
    ("Jeden panel", "Ctrl+1"),
    ("Dva panely", "Ctrl+2"),
    ("Panel a náhled", "Ctrl+3"),
    ("Čtyři panely", "Ctrl+4"),
    ("Přejít do postranního panelu", "Alt+B"),
    ("Zobrazit nebo skrýt postranní panel", "Ctrl+B"),
    ("Světlý / tmavý motiv", "Ctrl+J"),
    ("Mřížka / seznam", "Ctrl+G"),
    ("Řazení podle názvu, velikosti nebo data", "Alt+S"),
    ("Předchozí záložka", "Ctrl+Shift+Tab"),
    ("Nápověda", "F1"),
    ("O aplikaci Nexus FM", crate::identity::ABOUT_KEY),
    ("Nastavení · Relace a předvolby", crate::shortcuts::SETTINGS),
    ("Paleta příkazů", "Ctrl+K"),
    ("Zpět", "Alt+Left"),
    ("Vpřed", "Alt+Right"),
    ("O úroveň výš", "Backspace"),
    ("Další panel", "Tab"),
    ("Předchozí panel", "Shift+Tab"),
    ("Označit položku", "Insert"),
    ("Náhled souboru", "F3"),
    ("Ukončit Nexus FM", "F10"),
    ("Ukončit Nexus FM (další zkratka)", "Q"),
    ("Do koše (další zkratka)", "Delete"),
    ("Nová složka (další zkratka)", "Ctrl+Shift+N"),
    ("Hledat soubor (další zkratka)", "/"),
    ("Nápověda (další zkratka)", "?"),
    ("O úroveň výš (další zkratka)", "Alt+Up"),
];

#[derive(Clone)]
pub enum Choice {
    Run(&'static str),
    File(usize),
    Place(PathBuf),
    Program(crate::chooser::Program),
    #[cfg(windows)]
    NativeOnce,
}
impl App {
    pub(crate) fn from_panes(panes: Vec<Pane>, dir: Option<PathBuf>) -> Self {
        let mut a = Self {
            panes,
            active: 0,
            prompt: None,
            view: None,
            status: String::new(),
            failed: false,
            quit: false,
            undo: vec![],
            job: None,
            sidebar: true,
            nav: crate::navigation::Navigation::new(),
            opener: Default::default(),
            associations: crate::associations::Store(dir.clone()),
            light: false,
            layout: 2,
            palette_index: 0,
            bookmarks: vec![],
            recent: vec![],
            shell: false,
            clip: None,
            shortcuts: crate::shortcuts::Bindings::load(dir.clone()),
            settings_dir: dir.clone(),
            prefs: Default::default(),
            restored: false,
            options: None,
            editor: None,
            visual: false,
            columns: 1,
            updates: Default::default(),
        };
        if let Some(dir) = dir {
            if let Ok(data) = crate::storage::read(&dir.join("favorites.txt")) {
                a.bookmarks = data
                    .lines()
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
                    .collect()
            }
        }
        a.status = crate::i18n::format!(
            "1–4 rozložení   ·   {} panel   ·   {} mřížka   ·   {} do lišty   ·   {} řazení",
            "1–4 layout   ·   {} panel   ·   {} grid   ·   {} sidebar   ·   {} sort",
            a.shortcuts.label("Tab"),
            a.shortcuts.label("Ctrl+G"),
            a.shortcuts.label("Alt+B"),
            a.shortcuts.label("Alt+S")
        );
        a
    }
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }
    pub fn pane(&self) -> &Pane {
        &self.panes[self.active]
    }
    pub fn go(&mut self, path: &Path) -> io::Result<()> {
        self.panes[self.active].navigate(path)?;
        let dir = self.pane().path.clone();
        self.recent.retain(|p| p != &dir);
        self.recent.insert(0, dir);
        self.recent.truncate(20);
        Ok(())
    }
    pub fn refresh(&mut self, focus: Option<&Path>) {
        for p in &mut self.panes {
            let old = p.selected().ok();
            let path = p.path.clone();
            if let Err(e) = p.load(path) {
                p.items.clear();
                p.index = 0;
                p.top = 0;
                p.marked.clear();
                p.anchor = 0;
                self.failed = true;
                self.status =
                    crate::i18n::format!("Panel nelze obnovit – {e}", "Cannot refresh panel – {e}");
                continue;
            }
            if let Some(f) = focus
                .filter(|v| v.parent() == Some(&p.path))
                .or(old.as_deref())
            {
                p.select(f)
            }
        }
    }
    pub fn fail(&mut self, e: io::Error) {
        self.failed = true;
        self.status = e.to_string()
    }
    pub fn poll(&mut self) -> bool {
        let update_changed = self.updates.poll();
        if update_changed {
            if let Some(panel) = self.options.as_mut().filter(|p| p.section == 7) {
                panel.message = self.updates.message.clone();
                panel.failed = self.updates.failed;
            }
        }
        if !self.busy() && !self.failed {
            if let Some(notice) = self.updates.take_notice() {
                if self.prefs.update_notifications {
                    self.status = notice;
                }
            }
        }
        if let Some(j) = &self.job {
            if !j.handle.is_finished() {
                self.status = crate::i18n::format!(
                    "Kopíruji  {} KiB    ·    Esc zruší kopírování",
                    "Copying  {} KiB    ·    Esc cancels copying",
                    j.progress.bytes.load(Ordering::Relaxed) / 1024
                );
                return false;
            }
            let j = self.job.take().unwrap();
            match j
                .handle
                .join()
                .unwrap_or_else(|_| Err(error(crate::i18n::text("Vlákno kopírování selhalo."))))
            {
                Ok(()) => self.status = crate::i18n::text("Zkopírováno.").into(),
                Err(e) => self.fail(e),
            }
            self.refresh(Some(&j.dest))
        }
        if let Some(e) = self.opener.poll() {
            self.fail(e);
            return true;
        }
        update_changed
    }
    pub fn ask(&mut self, action: Action) -> io::Result<()> {
        use Action::*;
        if action == Trash && self.prefs.protect_trash {
            return Err(error(crate::i18n::text(
                "Odložení do koše je vypnuto v nastavení operací.",
            )));
        }
        let moving = matches!(action, Copy | Move);
        if moving && matches!(self.layout, 1 | 3) {
            return Err(error(crate::i18n::text(
                "Otevři dva panely (Ctrl+2), nebo použij Ctrl+C/X a Ctrl+V.",
            )));
        }
        let sources = if matches!(action, Copy | Move | Rename | Trash) {
            self.pane().sources()?
        } else {
            vec![]
        };
        if action == Rename && sources.len() > 1 {
            return Err(error(crate::i18n::text(
                "Pro přejmenování vyber jedinou položku.",
            )));
        }
        let dest = self.panes[if moving { self.active ^ 1 } else { self.active }]
            .path
            .clone();
        self.make_prompt(action, sources, dest, false)
    }
    fn make_prompt(
        &mut self,
        action: Action,
        sources: Vec<PathBuf>,
        dest: PathBuf,
        from_clip: bool,
    ) -> io::Result<()> {
        use Action::*;
        for src in &sources {
            if matches!(action, Move | Rename | Trash)
                && self.panes.iter().any(|p| p.path.starts_with(src))
            {
                return Err(error(crate::i18n::text(
                    "Nejprve opusť vybranou složku v ostatních panelech.",
                )));
            }
            if matches!(action, Move | Copy) && dest.starts_with(src) {
                return Err(error(crate::i18n::text("Nelze vložit složku do sebe.")));
            }
        }
        let mut input = if sources.len() == 1 && !matches!(action, Trash | OpenWith) {
            sources[0]
                .file_name()
                .and_then(|x| x.to_str())
                .ok_or_else(|| error(crate::i18n::text("Neplatný název.")))?
                .into()
        } else {
            String::new()
        };
        self.palette_index = 0;
        if action == Copy
            && self.prefs.number_copies
            && sources.len() == 1
            && fs::symlink_metadata(dest.join(&input)).is_ok()
        {
            input = crate::preferences::free_name(&dest, &input)?;
        }
        self.prompt = Some(Prompt {
            action,
            input,
            sources,
            dest,
            from_clip,
            apps: vec![],
            extension: None,
            remember: false,
            saved: None,
        });
        Ok(())
    }
    fn choose_program(&mut self) -> io::Result<()> {
        let path = self.pane().selected()?;
        if !fs::metadata(&path)?.is_file() {
            return Err(error(crate::i18n::text(
                "Pro volbu Otevřít v… vyber soubor.",
            )));
        }
        let extension = crate::associations::extension(&path);
        let mut apps = crate::chooser::choose(&path);
        let saved = if let Some(ext) = extension.as_deref() {
            match self.associations.load(ext) {
                Ok(Some(program)) => {
                    let mut current =
                        if let Some(i) = apps.iter().position(|a| a.program == program) {
                            apps.remove(i)
                        } else {
                            crate::chooser::Application {
                                name: program.title(),
                                program,
                            }
                        };
                    let name = current.name.clone();
                    current.name = crate::i18n::format!(
                        "{}    ·    uloženo pro .{ext}",
                        "{}    ·    saved for .{ext}",
                        current.name
                    );
                    apps.insert(0, current);
                    Some(name)
                }
                Ok(None) => None,
                Err(_) => Some(crate::i18n::text("Nelze načíst přiřazení").into()),
            }
        } else {
            None
        };
        self.make_prompt(
            Action::OpenWith,
            vec![path],
            self.pane().path.clone(),
            false,
        )?;
        let prompt = self.prompt.as_mut().unwrap();
        prompt.apps = apps;
        prompt.extension = extension;
        prompt.saved = saved;
        Ok(())
    }
    fn clear_association(&mut self) -> io::Result<()> {
        let Some(p) = self
            .prompt
            .as_ref()
            .filter(|p| p.action == Action::OpenWith && p.saved.is_some())
        else {
            return Ok(());
        };
        let Some(ext) = p.extension.as_deref() else {
            return Ok(());
        };
        self.associations.clear(ext)?;
        self.status = crate::i18n::format!(
            "Pro .{ext} se znovu použije výchozí aplikace systému.",
            "The system default application will be used for .{ext} again."
        );
        self.prompt = None;
        Ok(())
    }
    pub fn choices(&self) -> Vec<(String, Choice)> {
        let Some(p) = &self.prompt else { return vec![] };
        let text = p.input.trim_start();
        if p.action == Action::OpenWith {
            if Path::new(text).is_absolute() {
                return vec![(
                    crate::i18n::format!("Spustit   {text}", "Run   {text}"),
                    Choice::Program(crate::chooser::Program::Executable(PathBuf::from(text))),
                )];
            }
            let needle = text.to_lowercase();
            let mut rows = Vec::new();
            rows.extend(
                p.apps
                    .iter()
                    .filter(|a| a.name.to_lowercase().contains(&needle))
                    .map(|a| (a.name.clone(), Choice::Program(a.program.clone()))),
            );
            #[cfg(windows)]
            if !p.remember && needle.is_empty() {
                rows.push((
                    crate::i18n::text("Další aplikace ve Windows…   ·   jednorázově").into(),
                    Choice::NativeOnce,
                ))
            }
            return rows;
        }
        if p.action == Action::Context {
            let needle = text.to_lowercase();
            let file = self
                .pane()
                .current()
                .is_some_and(|e| matches!(e.kind, Kind::File | Kind::Link));
            return CONTEXT_MENU
                .iter()
                .map(|&(name, key)| (crate::i18n::text(name), key))
                .filter(|&(name, key)| {
                    (file || key != OPEN_WITH_KEY)
                        && (name.to_lowercase().contains(&needle)
                            || self.shortcuts.label(key).to_lowercase().contains(&needle))
                })
                .map(|(name, key)| {
                    (
                        format!("{name}    {}", self.shortcuts.label(key)),
                        Choice::Run(key),
                    )
                })
                .collect();
        }
        let q = text
            .trim_start_matches(['>', '@', ':'])
            .trim()
            .to_lowercase();
        let mut out = vec![];
        if !text.starts_with('@') {
            for &(name, k) in COMMANDS {
                let name = crate::i18n::text(name);
                if name.to_lowercase().contains(&q)
                    || self.shortcuts.label(k).to_lowercase().contains(&q)
                {
                    out.push((
                        format!("{name}    {}", self.shortcuts.label(k)),
                        Choice::Run(k),
                    ))
                }
            }
        }
        if !text.starts_with(['>', ':']) {
            for dir in &self.bookmarks {
                if dir.to_string_lossy().to_lowercase().contains(&q) {
                    out.push((format!("★  {}", dir.display()), Choice::Place(dir.clone())))
                }
            }
            if !text.starts_with('@') && !q.is_empty() {
                for (i, e) in self.pane().items.iter().enumerate() {
                    if e.name.to_string_lossy().to_lowercase().contains(&q) {
                        out.push((e.name.to_string_lossy().into(), Choice::File(i)));
                        if out.len() > 150 {
                            break;
                        }
                    }
                }
            }
        }
        out
    }
    fn submit(&mut self) -> io::Result<()> {
        use Action::*;
        let prompt = self.prompt.as_ref().unwrap();
        let text = prompt.input.clone();
        let action = prompt.action;
        let dest = prompt.dest.clone();
        let clipboard = prompt.from_clip;
        let sources = prompt.sources.clone();
        match action {
            Palette | Context | OpenWith => {
                let selected = self
                    .choices()
                    .get(self.palette_index)
                    .cloned()
                    .ok_or_else(|| error("Nenalezeno."))?
                    .1;
                match selected {
                    Choice::Program(program) => {
                        let path = sources
                            .first()
                            .ok_or_else(|| error(crate::i18n::text("Vyber soubor.")))?;
                        let ext = prompt.extension.as_deref().filter(|_| prompt.remember);
                        self.opener
                            .open_with(path, program.clone(), ext.is_some())?;
                        self.status = crate::i18n::format!(
                            "Otevírám   {}",
                            "Opening   {}",
                            path.file_name().unwrap_or_default().to_string_lossy()
                        );
                        if let Some(ext) = ext {
                            match self.associations.save(ext, &program) {
                                Ok(()) => self.status.push_str(&crate::i18n::format!(
                                    "   ·   Uloženo pro .{ext}",
                                    "   ·   Saved for .{ext}"
                                )),
                                Err(e) => self.fail(error(&crate::i18n::format!(
                                    "Program spuštěn, ale přiřazení se neuložilo. {e}",
                                    "Program started, but the association could not be saved. {e}"
                                ))),
                            }
                        }
                    }
                    #[cfg(windows)]
                    Choice::NativeOnce => crate::chooser::native_once(&sources[0])?,
                    Choice::Run(k) => {
                        self.prompt = None;
                        return self.command(k, 12);
                    }
                    Choice::File(i) => self.panes[self.active].mark(i, false, false),
                    Choice::Place(path) => self.go(&path)?,
                }
            }
            Go => {
                let input = Path::new(&text);
                if let Ok(rel) = input.strip_prefix("~") {
                    let home = std::env::home_dir().ok_or_else(|| {
                        error(crate::i18n::text("Domovská složka není dostupná."))
                    })?;
                    self.go(&home.join(rel))?
                } else {
                    self.go(&dest.join(input))?
                }
            }
            Find => {
                let p = self.pane();
                let q = text.to_lowercase();
                let i = (1..=p.items.len())
                    .map(|d| (p.index + d) % p.items.len())
                    .find(|&i| {
                        p.items[i]
                            .name
                            .to_string_lossy()
                            .to_lowercase()
                            .contains(&q)
                    })
                    .ok_or_else(|| error("Nenalezeno."))?;
                self.panes[self.active].mark(i, false, false)
            }
            Mask => {
                let q = text.to_lowercase();
                let p = &mut self.panes[self.active];
                p.marked = p
                    .items
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| {
                        e.kind != Kind::Parent
                            && wildcard(&q, &e.name.to_string_lossy().to_lowercase())
                    })
                    .map(|(i, _)| i)
                    .collect();
                self.status = crate::i18n::format!("Vybráno {}", "Selected {}", p.marked.len());
            }
            New | Folder => {
                let path = dest.join(files::valid_name(&text)?);
                if action == New {
                    fs::File::create_new(&path)?;
                } else {
                    fs::create_dir(&path)?;
                }
                self.status = crate::i18n::format!("Hotovo   ·   {text}", "Done   ·   {text}");
                self.refresh(Some(&path))
            }
            Trash => {
                if !text.eq_ignore_ascii_case(
                    if crate::i18n::current() == crate::i18n::Language::English {
                        "YES"
                    } else {
                        crate::i18n::text("ANO")
                    },
                ) {
                    return Err(error(crate::i18n::text("Pro potvrzení napiš ANO.")));
                }
                self.prompt = None;
                for (i, src) in sources.iter().enumerate() {
                    match files::trash(src) {
                        Ok(path) => self.undo.push((path, src.clone(), true)),
                        Err(e) => {
                            self.refresh(None);
                            return Err(error(&crate::i18n::format!(
                                "Odloženo {i} z {}. {e}",
                                "Trashed {i} of {}. {e}",
                                sources.len()
                            )));
                        }
                    }
                }
                self.status = crate::i18n::format!(
                    "Odloženo do .NFM-trash ({})   ·   F9 vrátí poslední položku",
                    "Moved to .NFM-trash ({})   ·   F9 restores the last item",
                    sources.len()
                );
                self.refresh(None)
            }
            Copy | Move | Rename => {
                let mut pairs = vec![];
                for src in &sources {
                    let target = if sources.len() == 1 {
                        dest.join(files::valid_name(&text)?)
                    } else {
                        dest.join(src.file_name().unwrap())
                    };
                    files::unused(&target)?;
                    fs::symlink_metadata(src)?;
                    pairs.push((src.clone(), target))
                }
                let focus = pairs[0].1.clone();
                if action == Copy {
                    let progress = Arc::new(Progress::default());
                    let monitor = progress.clone();
                    let handle = thread::Builder::new().spawn(move || {
                        for (i, (src, to)) in pairs.iter().enumerate() {
                            files::copy(src, to, &monitor).map_err(|e| {
                                error(&crate::i18n::format!(
                                    "Hotovo {i} z {}. {e}",
                                    "Completed {i} of {}. {e}",
                                    pairs.len()
                                ))
                            })?;
                        }
                        Ok(())
                    })?;
                    self.job = Some(Job {
                        progress,
                        handle,
                        dest: focus,
                    });
                } else {
                    self.prompt = None;
                    if clipboard {
                        self.clip = None
                    }
                    for (i, (src, to)) in pairs.iter().enumerate() {
                        if let Err(e) = files::move_to(src, to) {
                            self.refresh(None);
                            return Err(error(&crate::i18n::format!(
                                "Přesunuto {i} z {}. {e}",
                                "Moved {i} of {}. {e}",
                                pairs.len()
                            )));
                        }
                        self.undo.push((to.clone(), src.clone(), false));
                    }
                    self.status =
                        crate::i18n::format!("Hotovo   ·   {}", "Done   ·   {}", pairs.len());
                    self.refresh(Some(&focus))
                }
            }
        }
        self.prompt = None;
        Ok(())
    }
    fn restore(&mut self, trash_only: bool) -> io::Result<()> {
        let i = self
            .undo
            .iter()
            .rposition(|(_, _, trash)| !trash_only || *trash)
            .ok_or_else(|| error(crate::i18n::text("V tomto spuštění není co vrátit.")))?;
        let (src, dst, trash) = &self.undo[i];
        if self.panes.iter().any(|p| p.path.starts_with(src)) {
            return Err(error(crate::i18n::text(
                "Nejprve opusť přesouvanou složku.",
            )));
        }
        files::move_to(src, dst)?;
        if *trash {
            if let Some(slot) = src.parent() {
                let _ = fs::remove_dir(slot);
            }
        }
        let (_, dest, _) = self.undo.remove(i);
        self.status =
            crate::i18n::format!("Obnoveno   ·   {}", "Restored   ·   {}", dest.display());
        self.refresh(Some(&dest));
        Ok(())
    }
    pub fn paste(&mut self, s: &str) {
        if let Some(editor) = self.editor.as_mut() {
            editor.text(s);
            return;
        }
        if let Some(p) = &mut self.prompt {
            p.input.extend(
                s.chars()
                    .filter(|c| !c.is_control())
                    .take(4096usize.saturating_sub(p.input.len())),
            );
            self.palette_index = 0;
        }
    }
    fn preview(&mut self, properties: bool) -> io::Result<()> {
        let p = self.pane();
        let path = p.selected()?;
        let e = p.current().unwrap();
        let mut file = None;
        let lines = if properties || e.kind != Kind::File || image_file(&path) {
            let m = fs::symlink_metadata(&path)?;
            let mut lines = vec![
                path.display().to_string(),
                crate::i18n::format!(
                    "Typ    {}",
                    "Type    {}",
                    match e.kind {
                        Kind::Dir => crate::i18n::text("Složka"),
                        Kind::File => crate::i18n::text("Soubor"),
                        Kind::Link => crate::i18n::text("Odkaz"),
                        _ => crate::i18n::text("Jiné"),
                    }
                ),
                crate::i18n::format!("Velikost    {} B", "Size    {} B", m.len()),
                crate::i18n::format!(
                    "Jen ke čtení    {}",
                    "Read-only    {}",
                    if m.permissions().readonly() {
                        crate::i18n::text("Ano")
                    } else {
                        crate::i18n::text("Ne")
                    }
                ),
            ];
            if e.kind == Kind::Dir {
                lines.push(crate::i18n::format!(
                    "Položky    {}",
                    "Items    {}",
                    fs::read_dir(&path)?.count()
                ))
            }
            if !properties && e.kind == Kind::File {
                file = Some(path)
            }
            lines
        } else {
            file = Some(path.clone());
            files::preview(&path)?
        };
        self.view = Some(View {
            title: e.name.to_string_lossy().into(),
            lines,
            offset: 0,
            file,
        });
        Ok(())
    }
    pub fn step_preview(&mut self, next: bool) {
        if self.view.as_ref().is_none_or(|v| v.file.is_none()) {
            return;
        }
        let old = self.pane().index;
        let len = self.pane().items.len();
        for d in 1..len {
            let i = if next {
                (old + d) % len
            } else {
                (old + len - d) % len
            };
            if self.pane().items[i].kind != Kind::File {
                continue;
            }
            self.panes[self.active].index = i;
            if self.preview(false).is_ok() {
                return;
            }
        }
        self.panes[self.active].index = old;
    }
    pub fn key(&mut self, key: KeyEvent, rows: usize) -> io::Result<()> {
        let ctrl = key.modifiers.contains(M::CONTROL);
        let code = key.code;
        if self.options.is_some() {
            if key.kind != crossterm::event::KeyEventKind::Repeat || matches!(code, K::Up | K::Down)
            {
                self.preference_key(&chord(key), rows);
            }
            return Ok(());
        }
        if let Some(editor) = self.editor.as_mut() {
            if let K::Char(c) = code {
                if editor.browsing() && !key.modifiers.intersects(M::CONTROL | M::ALT) {
                    editor.text(&c.to_string());
                    return Ok(());
                }
            }
            if key.kind != crossterm::event::KeyEventKind::Repeat
                || matches!(code, K::Up | K::Down | K::Backspace)
            {
                self.edit_key(&chord(key), rows);
            }
            return Ok(());
        }
        if self.busy() {
            return self.command(if code == K::Esc { "Esc" } else { "" }, rows);
        }
        if self.view.is_some() {
            return self.command(&chord(key), rows);
        }
        if let Some(p) = &mut self.prompt {
            self.failed = false;
            self.status.clear();
            match code {
                K::Esc => self.prompt = None,
                K::F(2) if p.action == Action::OpenWith && p.extension.is_some() => {
                    p.remember = !p.remember;
                    self.palette_index = self
                        .palette_index
                        .min(self.choices().len().saturating_sub(1));
                }
                K::F(4) if p.action == Action::OpenWith => self.clear_association()?,
                K::Enter => self.submit()?,
                K::Up => self.palette_index = self.palette_index.saturating_sub(1),
                K::Down => {
                    self.palette_index =
                        (self.palette_index + 1).min(self.choices().len().saturating_sub(1))
                }
                K::Backspace => {
                    p.input.pop();
                    self.palette_index = 0;
                }
                K::Char('u') if ctrl => {
                    p.input.clear();
                    self.palette_index = 0;
                }
                K::Char(c)
                    if !c.is_control()
                        && (!ctrl || key.modifiers.contains(M::ALT))
                        && p.input.len() < 4096 =>
                {
                    p.input.push(c);
                    self.palette_index = 0;
                }
                _ => (),
            }
            return Ok(());
        }
        let key = chord(key);
        if !self.visual && !self.shortcuts.overrides(&key) {
            if let Some(id) = crate::shortcuts::terminal_alias(&key) {
                return self.command(id, rows);
            }
        }
        self.shortcut(&key, rows)
    }
    pub fn shortcut(&mut self, k: &str, rows: usize) -> io::Result<()> {
        let key = self.shortcuts.resolve(k).to_owned();
        self.command(&key, rows)
    }
    pub fn command(&mut self, k: &str, rows: usize) -> io::Result<()> {
        use Action::*;
        if let Some(job) = &self.job {
            if k == "Esc" {
                job.progress.cancel.store(true, Ordering::Relaxed)
            }
            return Ok(());
        }
        if let Some(v) = &mut self.view {
            match k {
                "Left" | "Right" => {
                    self.step_preview(k == "Right");
                    return Ok(());
                }
                "Down" => v.offset += 1,
                "Up" => v.offset = v.offset.saturating_sub(1),
                "PageDown" => v.offset += rows,
                "PageUp" => v.offset = v.offset.saturating_sub(rows),
                "Home" => v.offset = 0,
                "End" => v.offset = v.lines.len(),
                "Esc" | "Q" | "F3" | "Enter" | "Space" => {
                    self.view = None;
                    return Ok(());
                }
                _ => (),
            }
            v.offset = v.offset.min(v.lines.len().saturating_sub(rows));
            return Ok(());
        }
        if self.prompt.is_some() || self.editor.is_some() || self.options.is_some() {
            return Ok(());
        }
        self.failed = false;
        self.status.clear();
        if k == crate::shortcuts::SETTINGS {
            self.open_preferences();
            return Ok(());
        }
        if self.nav.focus.is_some() || k == "Alt+B" {
            if self.nav.focus.is_none() {
                return self.nav_key("Home");
            }
            return self.nav_key(k);
        }
        let a = self.active;
        let p = &mut self.panes[a];
        let i = p.index;
        let count = p.items.len();
        let last = count.saturating_sub(1);
        match k {
            "Q" | "F10" => self.quit = true,
            "Ctrl+K" => self.ask(Palette)?,
            OPEN_WITH_KEY => self.choose_program()?,
            CONTEXT_KEY | "Menu" => self.ask(Context)?,
            "Ctrl+L" => self.ask(Go)?,
            "Ctrl+F" | "/" => self.ask(Find)?,
            "Ctrl+R" => self.refresh(None),
            "Ctrl+T" => {
                p.new_tab(&p.path.clone())?;
                p.tabs[p.tab].grid = self.prefs.grid(self.visual, p);
            }
            "Ctrl+W" => p.close(p.tab)?,
            "Ctrl+Shift+T" => p.reopen()?,
            "Ctrl+Tab" | "Alt+N" => p.switch((p.tab + 1) % p.tabs.len())?,
            "Ctrl+Shift+Tab" => p.switch((p.tab + p.tabs.len() - 1) % p.tabs.len())?,
            "Ctrl+H" => {
                p.hidden = !p.hidden;
                p.load(p.path.clone())?;
                self.status = crate::i18n::format!(
                    "Skryté položky   {}",
                    "Hidden items   {}",
                    if p.hidden { "zobrazeny" } else { "skryty" }
                )
            }
            "Ctrl+D" => {
                let mut list = self.bookmarks.clone();
                if let Some(j) = list.iter().position(|v| v == &p.path) {
                    list.remove(j);
                    self.status = crate::i18n::text("Odebráno z oblíbených.").into()
                } else {
                    list.push(p.path.clone());
                    self.status = crate::i18n::text("Přidáno do oblíbených.").into()
                }
                let data = list
                    .iter()
                    .map(|p| {
                        p.to_str()
                            .filter(|s| !s.contains(['\n', '\r']))
                            .ok_or_else(|| error(crate::i18n::text("Cestu nelze uložit.")))
                    })
                    .collect::<io::Result<Vec<_>>>()?
                    .join("\n");
                let dir = self
                    .settings_dir
                    .as_ref()
                    .ok_or_else(|| error(crate::i18n::text("Chybí složka nastavení.")))?;
                crate::storage::write(&dir.join("favorites.txt"), &data)?;
                self.bookmarks = list;
            }
            "Ctrl+A" | "Ctrl+I" => {
                p.marked = (0..count)
                    .filter(|&j| {
                        p.items[j].kind != Kind::Parent && (k == "Ctrl+A" || !p.marked.contains(&j))
                    })
                    .collect();
            }
            "Ctrl+M" => self.ask(Mask)?,
            "Insert" => {
                p.mark(i, true, false);
                p.index = (i + 1).min(last);
            }
            "Esc" => {
                p.marked.clear();
                self.clip = None;
            }
            "Ctrl+C" | "Ctrl+X" => {
                let items = p.sources()?;
                self.status = crate::i18n::format!(
                    "{} ve schránce   ·   Ctrl+V {} ",
                    "{} in clipboard   ·   Ctrl+V {} ",
                    items.len(),
                    if k == "Ctrl+X" {
                        crate::i18n::text("přesune")
                    } else {
                        crate::i18n::text("zkopíruje")
                    }
                );
                self.clip = Some((items, k == "Ctrl+X"));
            }
            "Ctrl+V" => {
                let (sources, cut) = self
                    .clip
                    .clone()
                    .ok_or_else(|| error(crate::i18n::text("Schránka Nexus FM je prázdná.")))?;
                let dest = p.path.clone();
                self.make_prompt(if cut { Move } else { Copy }, sources, dest, true)?
            }
            "Ctrl+Z" | "F9" => self.restore(k == "F9")?,
            "Ctrl+B" => {
                self.sidebar = !self.sidebar;
                if !self.visual {
                    self.status = if self.sidebar {
                        crate::i18n::text("Postranní panel zapnutý od 106 × 16")
                    } else {
                        crate::i18n::text("Postranní panel skrytý")
                    }
                    .into()
                }
            }
            "Ctrl+J" => self.light = !self.light,
            "Ctrl+G" => p.tabs[p.tab].grid = !p.tabs[p.tab].grid,
            "Alt+S" => {
                let old = p.selected().ok();
                let previous = p.sort;
                p.sort = (previous + 1) % 3;
                if let Err(e) = p.load(p.path.clone()) {
                    p.sort = previous;
                    return Err(e);
                }
                if let Some(path) = old {
                    p.select(&path)
                }
                self.status = crate::i18n::format!(
                    "Řazení   {}",
                    "Sorting   {}",
                    [
                        crate::i18n::text("název ↑"),
                        crate::i18n::text("velikost ↓"),
                        crate::i18n::text("datum změny ↓")
                    ][p.sort as usize]
                );
            }
            "Alt+T" => self.shell = !self.shell,
            "Alt+Left" | "Alt+Right" => p.history(k == "Alt+Left")?,
            "Ctrl+1" | "Ctrl+2" | "Ctrl+3" | "Ctrl+4" => {
                let layout = k.as_bytes()[5] as usize - 48;
                self.set_layout(layout)?;
                if !self.visual {
                    self.status = crate::i18n::format!(
                        "{}   ·   1 jeden panel   2 dva   3 náhled   4 čtyři",
                        "{}   ·   1 one panel   2 two   3 preview   4 four",
                        [
                            "",
                            crate::i18n::text("Jeden panel"),
                            crate::i18n::text("Dva panely"),
                            crate::i18n::text("Panel a náhled"),
                            crate::i18n::text("Čtyři panely")
                        ][layout]
                    );
                }
            }
            "Tab" | "Shift+Tab" => {
                let n = if self.layout == 4 { 4 } else { 2 };
                self.active = (a + if k == "Tab" { 1 } else { n - 1 }) % n;
            }
            "Left" | "Right" | "Shift+Left" | "Shift+Right" if !self.visual && p.grid() => {
                let n = if k.ends_with("Left") {
                    i.saturating_sub(1)
                } else {
                    (i + 1).min(last)
                };
                if k.starts_with("Shift") {
                    p.mark(n, false, true)
                } else {
                    p.index = n;
                    p.anchor = n;
                }
            }
            "Up" | "K" | "Down" | "J" | "PageDown" | "PageUp" | "Home" | "End" | "Shift+Up"
            | "Shift+Down" => {
                let step = if !self.visual && p.grid() {
                    self.columns.max(1)
                } else {
                    1
                };
                let n = match k {
                    "Up" | "K" | "Shift+Up" => i.saturating_sub(step),
                    "Down" | "J" | "Shift+Down" => (i + step).min(last),
                    "PageDown" => (i + rows).min(last),
                    "PageUp" => i.saturating_sub(rows),
                    "Home" => 0,
                    _ => last,
                };
                if k.starts_with("Shift") {
                    p.mark(n, false, true)
                } else {
                    p.index = n;
                    p.anchor = n;
                }
            }
            "Backspace" | "Left" | "Alt+Up" => {
                let dest = p.path.join("..");
                self.go(&dest)?
            }
            "Enter" | "Right" | "F3" => {
                let e = p
                    .current()
                    .ok_or_else(|| error(crate::i18n::text("Prázdný panel.")))?;
                if matches!(e.kind, Kind::Parent | Kind::Dir) {
                    let dest = p.path.join(&e.name);
                    self.go(&dest)?
                } else if k == "Enter" {
                    let path = p.selected()?;
                    if e.kind == Kind::Link && path.is_dir() {
                        self.go(&path)?
                    } else {
                        let preferred = crate::associations::extension(&path)
                            .map(|ext| self.associations.load(&ext))
                            .transpose()?
                            .flatten();
                        if let Some(program) = preferred {
                            self.opener.open_with(&path, program, false).map_err(|e| {
                                error(&crate::i18n::format!(
                                    "Změň aplikaci přes Otevřít v… {e}",
                                    "Change the application using Open with… {e}"
                                ))
                            })?
                        } else {
                            self.opener.open(&path)?
                        }
                        self.status = crate::i18n::format!(
                            "Otevírám   {}",
                            "Opening   {}",
                            e.name.to_string_lossy()
                        );
                    }
                } else {
                    self.preview(false)?
                }
            }
            "Space" | "Alt+Enter" => self.preview(k == "Alt+Enter")?,
            "F1" | "?" => {
                self.view = Some(View {
                    title: crate::i18n::text("Nápověda").into(),
                    lines: self.shortcuts.help(),
                    offset: 0,
                    file: None,
                })
            }
            crate::identity::ABOUT_KEY => {
                self.view = Some(View {
                    title: crate::i18n::text("O aplikaci Nexus FM").into(),
                    lines: crate::identity::about(),
                    offset: 0,
                    file: None,
                })
            }
            "F2" => self.ask(Rename)?,
            "F4" => self.ask(New)?,
            "F5" => self.ask(Copy)?,
            "F6" => self.ask(Move)?,
            "F7" | "Ctrl+Shift+N" => self.ask(Folder)?,
            "F8" | "Delete" => self.ask(Trash)?,
            _ => (),
        }
        Ok(())
    }
}
pub fn image_file(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "gif"
    )
}
pub fn chord(key: KeyEvent) -> String {
    let k = match key.code {
        K::Char(' ') => "Space".to_string(),
        K::Char(c) => c.to_ascii_uppercase().to_string(),
        K::F(n) => format!("F{n}"),
        K::BackTab => return "Shift+Tab".into(),
        v => format!("{v:?}"),
    };
    let mut prefix = String::new();
    for (flag, s) in [
        (M::CONTROL, "Ctrl+"),
        (M::ALT, "Alt+"),
        (M::SHIFT, "Shift+"),
    ] {
        if key.modifiers.contains(flag) && !(flag == M::SHIFT && matches!(k.as_str(), "?" | "/")) {
            prefix.push_str(s)
        }
    }
    prefix + &k
}
fn wildcard(mask: &str, name: &str) -> bool {
    let pat = mask.chars().collect::<Vec<_>>();
    let val = name.chars().collect::<Vec<_>>();
    let (mut i, mut j, mut star, mut start) = (0, 0, None, 0);
    while j < val.len() {
        if pat.get(i) == Some(&'*') {
            star = Some(i);
            i += 1;
            start = j
        } else if i < pat.len() && (pat[i] == '?' || pat[i] == val[j]) {
            i += 1;
            j += 1
        } else if let Some(pos) = star {
            start += 1;
            j = start;
            i = pos + 1
        } else {
            return false;
        }
    }
    pat[i..].iter().all(|c| *c == '*')
}
