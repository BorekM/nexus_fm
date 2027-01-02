// Private to N+1 FM. One atomically replaced file per extension lets
// simultaneous GUI and TUI sessions update different extensions independently.
use crate::{chooser::Program, files::error};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub fn extension(path: &Path) -> Option<String> {
    path.extension()?
        .to_str()
        .filter(|s| !s.is_empty() && !s.chars().any(char::is_control))
        .map(str::to_lowercase)
}
pub struct Store(pub Option<PathBuf>);
impl Store {
    fn path(&self, ext: &str) -> io::Result<PathBuf> {
        let mut p = self
            .0
            .as_ref()
            .ok_or_else(|| error(crate::i18n::text("Chybí složka nastavení.")))?
            .join("associations");
        // Even a colon or slash in a key can never become a path component.
        let key: String = ext.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
        let mut part = key.as_str();
        while part.len() > 100 {
            p.push(&part[..100]);
            part = &part[100..];
        }
        Ok(p.join(format!("{part}.app")))
    }
    pub fn load(&self, ext: &str) -> io::Result<Option<Program>> {
        if self.0.is_none() {
            return Ok(None);
        }
        let raw = match crate::storage::read(&self.path(ext)?) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            r => r?,
        };
        let invalid = || {
            error(crate::i18n::text(
                "Neplatné přiřazení programu. Použij Otevřít v…",
            ))
        };
        let (kind, id) = raw.split_once('\n').ok_or_else(invalid)?;
        if id.is_empty() || id.contains('\0') {
            return Err(invalid());
        }
        match kind {
            "exe" if Path::new(id).is_absolute() => Ok(Some(Program::Executable(id.into()))),
            #[cfg(unix)]
            "desktop" if Path::new(id).is_absolute() && id.ends_with(".desktop") => {
                Ok(Some(Program::Desktop(id.into())))
            }
            #[cfg(windows)]
            "shell" => Ok(Some(Program::Handler(id.to_string()))),
            _ => Err(invalid()),
        }
    }
    pub fn save(&self, ext: &str, program: &Program) -> io::Result<()> {
        let (kind, id) = match program {
            Program::Executable(path) => ("exe", path.to_str()),
            #[cfg(unix)]
            Program::Desktop(path) => ("desktop", path.to_str()),
            #[cfg(windows)]
            Program::Handler(id) => ("shell", Some(id.as_str())),
        };
        let id = id.ok_or_else(|| error(crate::i18n::text("Název programu nelze uložit.")))?;
        let path = self.path(ext)?;
        crate::storage::write(&path, &format!("{kind}\n{id}"))
    }
    pub fn clear(&self, ext: &str) -> io::Result<()> {
        match fs::remove_file(self.path(ext)?) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            r => r,
        }
    }
}

impl Store {
    pub fn list(&self) -> Vec<(String, String)> {
        let mut items = vec![];
        if let Some(dir) = &self.0 {
            let mut queue = vec![(dir.join("associations"), String::new())];
            while let Some((folder, prefix)) = queue.pop() {
                let Ok(entries) = fs::read_dir(folder) else {
                    continue;
                };
                for entry in entries.flatten() {
                    let Some(name) = entry.file_name().to_str().map(String::from) else {
                        continue;
                    };
                    let Ok(kind) = entry.file_type() else {
                        continue;
                    };
                    if kind.is_dir()
                        && name.len() == 100
                        && prefix.len() < 1600
                        && name.bytes().all(|b| b.is_ascii_hexdigit())
                    {
                        queue.push((entry.path(), format!("{prefix}{name}")));
                    } else if kind.is_file() {
                        let Some(tail) = name.strip_suffix(".app") else {
                            continue;
                        };
                        let Ok(bytes) = crate::session::unhex(&format!("{prefix}{tail}")) else {
                            continue;
                        };
                        let Ok(ext) = String::from_utf8(bytes) else {
                            continue;
                        };
                        if self.path(&ext).ok().as_ref() != Some(&entry.path()) {
                            continue;
                        }
                        let title = self
                            .load(&ext)
                            .ok()
                            .flatten()
                            .map(|p| p.title())
                            .unwrap_or_else(|| crate::i18n::text("Neplatné přiřazení").into());
                        items.push((ext, title));
                    }
                }
            }
        }
        items.sort();
        items
    }
}
