use crate::{
    app::{Action, App},
    files,
};
use std::{
    io,
    path::{Path, PathBuf},
};

pub struct Location<'a> {
    pub group: &'static str,
    pub name: String,
    #[cfg_attr(not(feature = "gui"), allow(dead_code))]
    pub icon: &'static str,
    pub path: Option<&'a Path>,
    #[cfg_attr(not(feature = "gui"), allow(dead_code))]
    pub space: Option<(u64, u64)>,
}

pub struct Navigation {
    places: Vec<(&'static str, &'static str, PathBuf)>,
    disks: Vec<(PathBuf, Option<(u64, u64)>)>,
    pub focus: Option<usize>,
}
impl Navigation {
    pub fn new() -> Self {
        let mut places = vec![];
        if let Some(home) = std::env::home_dir() {
            places.push(("Domů", "house", home.clone()));
            for (name, key, icon) in [
                ("Plocha", "Desktop", "monitor"),
                ("Dokumenty", "Documents", "file-text"),
                ("Stažené", "Downloads", "download"),
                ("Obrázky", "Pictures", "image"),
            ] {
                if let Some(dir) = [home.join(key), home.join(name)]
                    .into_iter()
                    .find(|p| p.is_dir())
                {
                    places.push((name, icon, dir));
                }
            }
        }
        #[cfg(unix)]
        let roots = vec![PathBuf::from("/")];
        #[cfg(windows)]
        let roots = ('C'..='Z')
            .map(|c| PathBuf::from(format!("{c}:\\")))
            .filter(|d| d.is_dir())
            .collect::<Vec<_>>();
        let disks = roots
            .into_iter()
            .map(|dir| {
                #[cfg(feature = "gui")]
                let space = fs2::available_space(&dir)
                    .ok()
                    .zip(fs2::total_space(&dir).ok());
                #[cfg(not(feature = "gui"))]
                let space = None;
                (dir, space)
            })
            .collect();
        Self {
            places,
            disks,
            focus: None,
        }
    }
}
impl App {
    // The same ordered destinations drive mouse hit testing, drawing and keyboard navigation.
    pub fn locations(&self) -> Vec<Location<'_>> {
        let mut result = Vec::new();
        let quick = crate::i18n::text("RYCHLÝ PŘÍSTUP");
        for (name, icon, path) in &self.nav.places {
            result.push(Location {
                group: quick,
                name: crate::i18n::text(name).to_string(),
                icon,
                path: Some(path),
                space: None,
            })
        }
        result.push(Location {
            group: quick,
            name: crate::i18n::text("Oblíbené").into(),
            icon: "star",
            path: None,
            space: None,
        });
        result.push(Location {
            group: quick,
            name: crate::i18n::text("Místní koš").into(),
            icon: "trash-2",
            path: None,
            space: None,
        });
        for (dir, space) in &self.nav.disks {
            result.push(Location {
                group: crate::i18n::text("ÚLOŽIŠTĚ"),
                name: crate::i18n::format!("Disk {}", "Drive {}", dir.display()),
                icon: "hard-drive",
                path: Some(dir),
                space: *space,
            })
        }
        for (group, icon, dirs) in [
            (crate::i18n::text("OBLÍBENÉ"), "star", &self.bookmarks),
            (crate::i18n::text("NEDÁVNÉ"), "history", &self.recent),
        ] {
            for dir in dirs {
                result.push(Location {
                    group,
                    name: dir
                        .file_name()
                        .unwrap_or(dir.as_os_str())
                        .to_string_lossy()
                        .into_owned(),
                    icon,
                    path: Some(dir),
                    space: None,
                })
            }
        }
        result
    }
    pub fn open_location(&mut self, i: usize) -> io::Result<()> {
        let list = self.locations();
        let dest = list
            .get(i)
            .ok_or_else(|| files::error(crate::i18n::text("Umístění není dostupné.")))?;
        let path = match dest.path {
            Some(p) => Some(p.to_owned()),
            None if dest.icon == "trash-2" => Some(files::trash_location(&self.pane().path)),
            None => None,
        };
        if let Some(path) = path {
            self.go(&path)?;
        } else {
            self.ask(Action::Palette)?;
            self.paste("@");
        }
        self.nav.focus = None;
        self.status.clear();
        self.failed = false;
        Ok(())
    }
    pub fn nav_key(&mut self, k: &str) -> io::Result<()> {
        let i = self.nav.focus.unwrap_or(0);
        let last = self.locations().len().saturating_sub(1);
        let next = match k {
            "Esc" | "Alt+B" | "Tab" | "Shift+Tab" | "Right" => {
                self.nav.focus = None;
                return Ok(());
            }
            "Ctrl+B" => {
                self.nav.focus = None;
                self.sidebar = false;
                return Ok(());
            }
            "Enter" => return self.open_location(i),
            "Home" => 0,
            "End" => last,
            "Up" | "K" => i.saturating_sub(1),
            "Down" | "J" => (i + 1).min(last),
            "PageDown" => (i + 6).min(last),
            "PageUp" => i.saturating_sub(6),
            _ => i,
        };
        self.nav.focus = Some(next);
        self.status = crate::i18n::text("↑ ↓ vybrat   ·   Enter otevřít   ·   Esc zpět").into();
        Ok(())
    }
}
