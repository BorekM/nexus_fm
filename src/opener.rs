use crate::files::error;
use std::{
    io,
    path::{Path, PathBuf},
    process::Child,
};

#[derive(Default)]
pub struct Opener {
    pending: Vec<(PathBuf, Child)>,
    #[cfg(test)]
    pub requested: Vec<PathBuf>,
    #[cfg(test)]
    pub alternate: Vec<(PathBuf, crate::chooser::Program)>,
}
impl Opener {
    pub fn release_page(&mut self, url: &str) -> io::Result<()> {
        if url != crate::updates::RELEASES
            && !url.strip_prefix(crate::updates::RELEASES).is_some_and(|s| {
                s.starts_with("/tag/v") && s[6..].bytes().all(|b| b.is_ascii_digit() || b == b'.')
            })
        {
            return Err(error(crate::i18n::text("Neplatná stránka vydání.")));
        }
        #[cfg(test)]
        {
            self.requested.push(PathBuf::from(url));
        }
        #[cfg(not(test))]
        if let Some(child) = start(Path::new(url))? {
            self.pending.push((PathBuf::from(url), child));
        }
        Ok(())
    }
    pub fn open(&mut self, path: &Path) -> io::Result<()> {
        if !std::fs::metadata(path)?.is_file() {
            return Err(error(crate::i18n::text("Otevřít lze jen běžný soubor.")));
        }
        // Unit tests must not start a desktop application. The actual OS
        // handoff is exercised separately against a temporary file association.
        #[cfg(test)]
        {
            self.requested.push(path.to_owned());
            Ok(())
        }
        #[cfg(not(test))]
        {
            if let Some(child) = start(path)? {
                self.pending.push((path.to_owned(), child));
            }
            Ok(())
        }
    }
    pub fn open_with(
        &mut self,
        path: &Path,
        program: crate::chooser::Program,
        remember: bool,
    ) -> io::Result<()> {
        #[cfg(any(test, windows))]
        let _ = remember;
        use crate::chooser::Program;
        if !std::fs::metadata(path)?.is_file() {
            return Err(error(crate::i18n::text("Vyber běžný soubor.")));
        }
        if let Program::Executable(exe) = &program {
            if !exe.is_absolute() || !exe.is_file() {
                return Err(error(crate::i18n::text(
                    "Zadej úplnou cestu k programu bez parametrů.",
                )));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if std::fs::metadata(exe)?.permissions().mode() & 0o111 == 0 {
                    return Err(error(crate::i18n::text(
                        "Vybraný program nemá právo spuštění.",
                    )));
                }
            }
        }
        #[cfg(test)]
        {
            self.alternate.push((path.to_owned(), program));
        }
        #[cfg(not(test))]
        {
            use std::process::{Command, Stdio};
            #[cfg(unix)]
            let wait_for_launcher = remember && matches!(program, Program::Desktop(_));
            let mut command = match program {
                #[cfg(windows)]
                Program::Handler(id) => return crate::windows_apps::invoke(path, id),
                Program::Executable(exe) => Command::new(exe),
                #[cfg(unix)]
                Program::Desktop(desktop) => {
                    if !desktop.is_file() {
                        return Err(error(crate::i18n::text(
                            "Aplikace již není dostupná. Použij Otevřít v…",
                        )));
                    }
                    let mut gio = Command::new("gio");
                    gio.arg("launch").arg(desktop);
                    gio
                }
            };
            let child = command
                .arg(path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| {
                    error(&crate::i18n::format!(
                        "Zvolenou aplikaci nelze spustit. {e}",
                        "Cannot start the selected application. {e}"
                    ))
                })?;
            // gio exits once it has handed off the document. Do not wait on
            // manually selected executables, which may stay open indefinitely.
            #[cfg(unix)]
            if wait_for_launcher {
                let mut launcher = child;
                if !launcher.wait()?.success() {
                    return Err(error(crate::i18n::text(
                        "Aplikaci nelze spustit. Přiřazení se nezměnilo.",
                    )));
                }
                return Ok(());
            }
            self.pending.push((path.to_owned(), child));
        }
        Ok(())
    }
    pub fn pending(&self) -> bool {
        !self.pending.is_empty()
    }
    pub fn poll(&mut self) -> Option<io::Error> {
        let mut failure = None;
        self.pending.retain_mut(|(path, child)| {
            match child.try_wait() {
                Ok(None) => return true,
                Ok(Some(status)) if status.success() => (),
                _ => {
                    failure = Some(error(&crate::i18n::format!("Soubor {} nelze otevřít. Zkontroluj aplikaci a grafické prostředí. Zkus Otevřít v…", "Cannot open file {}. Check the application and graphical environment. Try Open with…",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    )))
                }
            }
            false
        });
        failure
    }
}
#[cfg(all(unix, not(test)))]
fn start(path: &Path) -> io::Result<Option<Child>> {
    use std::process::{Command, Stdio};
    // Pass the absolute path as a single argument, never as a shell command.
    let launch = |tool: &str, args: &[&str]| {
        Command::new(tool)
            .args(args)
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    };
    match launch("xdg-open", &[]) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => launch("gio", &["open"]),
        result => result,
    }
    .map(Some)
    .map_err(|e| {
        error(&crate::i18n::format!(
            "Nelze spustit výchozí aplikaci přes xdg-open ani gio. {e}",
            "Cannot start the default application using xdg-open or gio. {e}"
        ))
    })
}

#[cfg(all(windows, not(test)))]
fn start(path: &Path) -> io::Result<Option<Child>> {
    use std::ptr::null;
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: isize,
            operation: *const u16,
            file: *const u16,
            args: *const u16,
            dir: *const u16,
            show: i32,
        ) -> isize;
    }
    let name = shell_path(path);
    // SAFETY: name is a live NUL-terminated UTF-16 buffer, all optional
    // arguments are null. A null operation requests the registered default verb.
    let result = unsafe { ShellExecuteW(0, null(), name.as_ptr(), null(), null(), 1) };
    match result {
        33.. => Ok(None),
        31 | 27 => Err(error(crate::i18n::text(
            "Pro tento typ souboru není nastavená výchozí aplikace.",
        ))),
        5 => Err(error(crate::i18n::text("Přístup k souboru byl odepřen."))),
        code => Err(error(&crate::i18n::format!(
            "Windows nemůže soubor otevřít (kód {code}).",
            "Windows cannot open the file (code {code})."
        ))),
    }
}

#[cfg(windows)]
pub fn shell_path(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    // Normal shell paths work with more applications than canonical verbatim paths.
    // Keep UTF-16 intact, including non-Unicode names and UNC paths.
    let mut name = path.as_os_str().encode_wide().collect::<Vec<_>>();
    if name.len() < 260 {
        let unc = r"\\?\UNC\".encode_utf16().collect::<Vec<_>>();
        let drive = r"\\?\".encode_utf16().collect::<Vec<_>>();
        if name.starts_with(&unc) {
            name.splice(..unc.len(), r"\\".encode_utf16());
        } else if name.starts_with(&drive) && name.get(5) == Some(&(b':' as u16)) {
            name.drain(..4);
        }
    }
    name.push(0);
    name
}
