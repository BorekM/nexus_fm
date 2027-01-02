#[cfg(windows)]
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Program {
    #[cfg(unix)]
    Desktop(PathBuf),
    #[cfg(windows)]
    Handler(String),
    Executable(PathBuf),
}

#[derive(Clone)]
pub struct Application {
    pub name: String,
    pub program: Program,
}

// The Windows dialog both selects and opens. Returning None also covers cancel.
#[cfg(windows)]
pub fn native_once(file: &Path) -> io::Result<()> {
    #[repr(C)]
    struct OpenAsInfo {
        file: *const u16,
        class: *const u16,
        flags: i32,
    }
    #[link(name = "shell32")]
    extern "system" {
        fn SHOpenWithDialog(parent: isize, info: *const OpenAsInfo) -> i32;
    }
    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(reserved: *mut std::ffi::c_void, flags: u32) -> i32;
        fn CoUninitialize();
    }
    let name = crate::opener::shell_path(file);
    // Give Shell its own STA even when a windowing backend has set the
    // main thread's apartment to MTA. Both pointers live through the call.
    let result = std::thread::Builder::new()
        .spawn(move || {
            const OAIF_EXEC: i32 = 0x4;
            const OAIF_HIDE_REGISTRATION: i32 = 0x20;
            let info = OpenAsInfo {
                file: name.as_ptr(),
                class: std::ptr::null(),
                flags: OAIF_EXEC | OAIF_HIDE_REGISTRATION,
            };
            unsafe {
                let init = CoInitializeEx(std::ptr::null_mut(), 2);
                if init < 0 {
                    return init;
                }
                let hr = SHOpenWithDialog(0, &info);
                CoUninitialize();
                hr
            }
        })?
        .join()
        .map_err(|_| io::Error::other(crate::i18n::text("Výběr aplikace selhal.")))?;
    if result < 0 && !matches!(result as u32, 0x800704c7 | 0x80004004) {
        return Err(io::Error::other(crate::i18n::format!(
            "Výběr aplikace selhal (0x{result:08X}).",
            "Application selection failed (0x{result:08X})."
        )));
    }
    Ok(())
}

pub fn choose(file: &Path) -> Vec<Application> {
    #[cfg(unix)]
    {
        linux::installed(file)
    }
    #[cfg(windows)]
    {
        crate::windows_apps::installed(file)
    }
}

#[cfg(unix)]
mod linux {
    use super::*;
    use std::{collections::HashSet, env, fs, process::Command};

    fn gio(args: &[&str], path: Option<&Path>) -> Option<String> {
        let mut cmd = Command::new("gio");
        cmd.env("LC_ALL", "C.UTF-8").args(args);
        if let Some(p) = path {
            cmd.arg(p);
        }
        let output = cmd.output().ok()?;
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
    }
    fn associations(path: &Path) -> Option<HashSet<String>> {
        let info = gio(&["info", "-a", "standard::content-type"], Some(path))?;
        let Some(mime) = info
            .lines()
            .find_map(|s| s.trim().strip_prefix("standard::content-type: "))
        else {
            return Some(HashSet::new());
        };
        let apps = gio(&["mime", mime], None).unwrap_or_default();
        Some(
            apps.lines()
                .filter_map(|s| {
                    let id = s.rsplit_once(": ").map_or(s, |v| v.1).trim();
                    id.ends_with(".desktop").then(|| id.to_owned())
                })
                .collect(),
        )
    }
    fn roots() -> Vec<PathBuf> {
        let mut roots = vec![];
        if let Some(home) = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::home_dir().map(|p| p.join(".local/share")))
        {
            roots.push(home)
        }
        let system = env::var_os("XDG_DATA_DIRS")
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        roots.extend(env::split_paths(&system).filter(|p| p.is_absolute()));
        roots
    }
    fn entry(path: &Path) -> Option<String> {
        let meta = fs::metadata(path).ok()?;
        if !meta.is_file() || meta.len() > 1024 * 1024 {
            return None;
        }
        let data = fs::read_to_string(path).ok()?;
        let mut name = None;
        let mut local = None;
        let mut app = false;
        let mut exec = false;
        let mut section = false;
        for raw in data.lines() {
            let line = raw.trim();
            if line.starts_with('[') {
                section = line == "[Desktop Entry]";
                continue;
            }
            if !section {
                continue;
            }
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            match key.trim() {
                "Hidden" | "NoDisplay" if val.trim().eq_ignore_ascii_case("true") => return None,
                "Type" => app = val.trim() == "Application",
                "Exec" => exec = ["%f", "%F", "%u", "%U"].iter().any(|key| val.contains(key)),
                "Name" => name = Some(val.trim()),
                "Name[cs]" | "Name[cs_CZ]"
                    if crate::i18n::current() == crate::i18n::Language::Czech =>
                {
                    local = Some(val.trim())
                }
                _ => (),
            }
        }
        if !app || !exec {
            return None;
        }
        local
            .or(name)
            .filter(|s| !s.is_empty())
            .map(crate::ui::clean)
    }
    pub(super) fn installed(file: &Path) -> Vec<Application> {
        let Some(recommended) = associations(file) else {
            return Vec::new();
        };
        let mut seen = HashSet::new();
        let mut apps = vec![];
        for root in roots() {
            let Ok(entries) = fs::read_dir(root.join("applications")) else {
                continue;
            };
            for d in entries.flatten() {
                let id = d.file_name().to_string_lossy().into_owned();
                if !id.ends_with(".desktop") || !seen.insert(id.clone()) {
                    continue;
                }
                let path = d.path();
                let Some(name) = entry(&path) else { continue };
                apps.push((!recommended.contains(&id), name, path));
            }
        }
        apps.sort_by_cached_key(|(other, name, path)| (*other, name.to_lowercase(), path.clone()));
        apps.into_iter()
            .map(|(other, name, path)| Application {
                name: if other {
                    name
                } else {
                    crate::i18n::format!(
                        "{name}    ·    pro tento typ",
                        "{name}    ·    for this file type"
                    )
                },
                program: Program::Desktop(path),
            })
            .collect()
    }
}

impl Program {
    pub fn title(&self) -> String {
        match self {
            Self::Executable(p) => p.display().to_string(),
            #[cfg(unix)]
            Self::Desktop(p) => p
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            #[cfg(windows)]
            Self::Handler(id) => id.clone(),
        }
    }
}
