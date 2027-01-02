// Only passive navigation state is persisted. Never restore a shell, pending
// operation, clipboard, marked group or command from a session file.
use crate::{
    app::{App, Pane, Tab},
    files::Kind,
    storage::{invalid, read, write},
};
use std::{
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
};

pub const FILE: &str = "session.v1";
pub fn encode(path: &Path) -> String {
    #[cfg(unix)]
    let bytes = {
        use std::os::unix::ffi::OsStrExt;
        path.as_os_str().as_bytes().iter().copied()
    };
    #[cfg(windows)]
    let bytes = {
        use std::os::windows::ffi::OsStrExt;
        path.as_os_str().encode_wide().flat_map(u16::to_le_bytes)
    };
    bytes.map(|b| format!("{b:02x}")).collect()
}
pub fn unhex(s: &str) -> io::Result<Vec<u8>> {
    if s.len() % 2 != 0 || !s.is_ascii() {
        return Err(invalid());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| invalid()))
        .collect()
}
pub fn decode(s: &str) -> io::Result<PathBuf> {
    let bytes = unhex(s)?;
    #[cfg(unix)]
    let os = {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(bytes)
    };
    #[cfg(windows)]
    let os = {
        use std::os::windows::ffi::OsStringExt;
        if bytes.len() % 2 != 0 {
            return Err(invalid());
        }
        let wide: Vec<_> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes)
            .collect();
        OsString::from_wide(&wide)
    };
    let p = PathBuf::from(os);
    if !p.is_absolute() {
        return Err(invalid());
    }
    Ok(p)
}
fn number(s: &str, max: usize) -> io::Result<usize> {
    s.parse().ok().filter(|n| *n <= max).ok_or_else(invalid)
}
fn flag(s: &str) -> io::Result<bool> {
    Ok(number(s, 1)? == 1)
}
impl App {
    pub fn startup(paths: &[PathBuf], dir: Option<PathBuf>) -> io::Result<Self> {
        use crate::preferences::Prefs;
        let backup = dir
            .as_deref()
            .map(crate::configuration::prepare)
            .transpose()?
            .flatten();
        let prefs = Prefs::load(dir.as_deref());
        let mut warning = prefs.is_err();
        let prefs = prefs.unwrap_or_default();
        let fallback =
            std::env::current_dir().or_else(|_| std::env::home_dir().ok_or_else(invalid))?;
        let mut initial = vec![];
        for i in 0..2 {
            let path = paths
                .get(i)
                .or_else(|| paths.first())
                .or_else(|| prefs.folders.get(i))
                .unwrap_or(&fallback);
            let pane = match Pane::open(path) {
                Ok(p) => p,
                Err(e) if !paths.is_empty() => return Err(e),
                Err(_) => {
                    warning = true;
                    Pane::open(&fallback)?
                }
            };
            initial.push(pane)
        }
        let mut app = App::from_panes(initial, dir);
        app.prefs = prefs;
        app.apply_defaults()?;
        if paths.is_empty() && app.prefs.restore {
            if let Some(dir) = &app.settings_dir {
                match read(&dir.join(FILE)) {
                    Ok(raw) => match app.restore_session(&raw) {
                        Ok(false) => (),
                        Ok(true) => {
                            app.failed = true;
                            app.status = crate::i18n::text(
                                "Některé složky nejsou dostupné. Ostatní záložky byly obnoveny.",
                            )
                            .into()
                        }
                        Err(_) => warning = true,
                    },
                    Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                    Err(_) => warning = true,
                }
            }
        }
        if warning {
            app.failed = true;
            app.status = crate::i18n::text(
                "Část nastavení nebo relace nebyla dostupná. Používám náhradní hodnoty.",
            )
            .into()
        } else if let Some(backup) = backup {
            app.status = crate::i18n::format!(
                "Konfigurace převedena. Záloha: {}",
                "Configuration migrated. Backup: {}",
                backup.display()
            );
        }
        #[cfg(not(test))]
        if app.prefs.update_notifications {
            app.updates.start(true);
        }
        Ok(app)
    }
    pub fn save_session(&self) -> io::Result<()> {
        let Some(dir) = &self.settings_dir else {
            return Ok(());
        };
        // An older window must not recreate a session disabled in another one.
        if !self.prefs.restore || !crate::preferences::Prefs::load(Some(dir))?.restore {
            return Ok(());
        }
        let mut data = format!(
            "NFM-SESSION1 {} {} {} {} {}\n",
            self.layout,
            self.active,
            self.light as u8,
            self.sidebar as u8,
            self.panes.len()
        );
        for p in &self.panes {
            let current = p
                .current()
                .filter(|e| e.kind != Kind::Parent)
                .map(|e| encode(&p.path.join(&e.name)))
                .unwrap_or_else(|| "-".into());
            data.push_str(&format!(
                "P {} {} {} {} {}\n",
                p.sort,
                p.hidden as u8,
                p.tab,
                p.tabs.len(),
                current
            ));
            for t in &p.tabs {
                data.push_str(&format!("T {} {}\n", t.grid as u8, encode(&t.path)))
            }
        }
        write(&dir.join(FILE), &data)
    }
    fn restore_session(&mut self, raw: &str) -> io::Result<bool> {
        let mut lines = raw
            .lines()
            .map(|l| l.split_ascii_whitespace().collect::<Vec<_>>());
        let head = lines.next().ok_or_else(invalid)?;
        let ["NFM-SESSION1" | "NEXUS1", layout, active, light, sidebar, len] = head.as_slice()
        else {
            return Err(invalid());
        };
        let layout = number(layout, 4)?;
        let len = number(len, 4)?;
        if layout == 0 || !matches!(len, 2 | 4) || layout == 4 && len != 4 {
            return Err(invalid());
        }
        let active = number(active, len - 1)?;
        let (light, sidebar) = (flag(light)?, flag(sidebar)?);
        if layout == 2 && active > 1 {
            return Err(invalid());
        }
        let mut panes = vec![];
        let mut missing = false;
        for i in 0..len {
            let line = lines.next().ok_or_else(invalid)?;
            let ["P", sort, hidden, index, count, cursor] = line.as_slice() else {
                return Err(invalid());
            };
            let count = number(count, 65536)?;
            if count == 0 {
                return Err(invalid());
            }
            let index = number(index, count - 1)?;
            let sort = number(sort, 2)? as u8;
            let hidden = flag(hidden)?;
            let cursor = if *cursor == "-" {
                None
            } else {
                Some(decode(cursor)?)
            };
            let mut tabs = Vec::new();
            let mut selected = 0;
            for j in 0..count {
                let t = lines.next().ok_or_else(invalid)?;
                let ["T", grid, path] = t.as_slice() else {
                    return Err(invalid());
                };
                let mut tab = Tab::new(decode(path)?);
                tab.grid = flag(grid)?;
                // Skip disconnected drives, removed and inaccessible directories.
                if fs::read_dir(&tab.path).is_err() {
                    missing = true;
                    continue;
                }
                if j <= index {
                    selected = tabs.len()
                }
                tabs.push(tab);
            }
            let fallback = &self.panes[i % self.panes.len()].path;
            let mut pane = Pane::empty(fallback.clone());
            pane.hidden = hidden;
            pane.sort = sort;
            loop {
                if tabs.is_empty() {
                    let mut tab = Tab::new(fallback.clone());
                    tab.grid = self.prefs.view == 2;
                    tabs.push(tab);
                    pane.load(fallback.clone())?;
                    break;
                }
                if pane.load(tabs[selected].path.clone()).is_ok() {
                    break;
                }
                missing = true;
                tabs.remove(selected);
                selected = selected.saturating_sub(1);
            }
            pane.tabs = tabs;
            pane.tab = selected;
            if let Some(path) = cursor.filter(|p| p.parent() == Some(&pane.path)) {
                pane.select(&path)
            }
            panes.push(pane)
        }
        if lines.next().is_some() {
            return Err(invalid());
        }
        self.panes = panes;
        self.active = active;
        self.layout = layout;
        self.light = light;
        self.sidebar = sidebar;
        self.restored = true;
        Ok(missing)
    }
}
