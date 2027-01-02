use std::{
    ffi::{OsStr, OsString},
    fs::{self, File, Metadata},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
pub const BIN: &str = ".NFM-trash";
const LEGACY_BIN: &str = ".nexus-trash";

pub fn trash_location(parent: &Path) -> PathBuf {
    let current = parent.join(BIN);
    let legacy = parent.join(LEGACY_BIN);
    if matches!(current.try_exists(), Ok(false))
        && fs::symlink_metadata(&legacy).is_ok_and(|m| classify(&m) == Kind::Dir)
    {
        legacy
    } else {
        current
    }
}
pub fn error(msg: &str) -> io::Error {
    io::Error::other(msg)
}

#[derive(PartialEq, Eq, Debug, Clone, Copy, PartialOrd, Ord)]
pub enum Kind {
    Parent,
    Dir,
    File,
    Link,
    Other,
}
pub fn classify(m: &Metadata) -> Kind {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return Kind::Link;
        }
    }
    if m.is_symlink() {
        Kind::Link
    } else if m.is_dir() {
        Kind::Dir
    } else if m.is_file() {
        Kind::File
    } else {
        Kind::Other
    }
}
pub struct Entry {
    pub name: OsString,
    pub kind: Kind,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub hidden: bool,
}
pub fn list(path: &Path) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    if path.parent().is_some() {
        entries.push(Entry {
            name: "..".into(),
            kind: Kind::Parent,
            size: 0,
            modified: None,
            hidden: false,
        })
    }
    for item in fs::read_dir(path)? {
        let item = item?;
        let meta = item.metadata();
        let name = item.file_name();
        let hidden = name.to_string_lossy().starts_with('.');
        #[cfg(windows)]
        let hidden = hidden || {
            use std::os::windows::fs::MetadataExt;
            meta.as_ref().is_ok_and(|m| m.file_attributes() & 2 != 0)
        };
        let modified = meta.as_ref().ok().and_then(|m| m.modified().ok());
        let (kind, size) = meta
            .map(|m| (classify(&m), m.len()))
            .unwrap_or((Kind::Other, 0));
        entries.push(Entry {
            name,
            kind,
            size,
            modified,
            hidden,
        });
    }
    entries.sort_by_cached_key(|e| (e.kind, e.name.to_string_lossy().to_lowercase()));
    Ok(entries)
}
pub fn valid_name(s: &str) -> io::Result<&OsStr> {
    if s.trim().is_empty()
        || s.ends_with(['.', ' '])
        || s.chars()
            .any(|c| c.is_control() || r#"\/:*?"<>|"#.contains(c))
    {
        return Err(error(crate::i18n::text(
            "Zadej jeden platný název bez cesty.",
        )));
    }
    let base = s
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    if matches!(
        base.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || (base.starts_with("COM") || base.starts_with("LPT"))
        && matches!(
            &base[3..],
            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
        )
    {
        return Err(error(crate::i18n::text(
            "Tento název je ve Windows vyhrazen.",
        )));
    }
    Ok(s.as_ref())
}
pub fn unused(p: &Path) -> io::Result<()> {
    match fs::symlink_metadata(p) {
        Ok(_) => Err(error(crate::i18n::text(
            "Cíl už existuje. Zvol jiný název.",
        ))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}
#[cfg(target_os = "linux")]
fn exclusive_rename(src: &Path, dst: &Path) -> io::Result<()> {
    use rustix::fs::{renameat_with, RenameFlags, CWD};
    Ok(renameat_with(CWD, src, CWD, dst, RenameFlags::NOREPLACE)?)
}
#[cfg(windows)]
fn exclusive_rename(src: &Path, dst: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
    }
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let (a, b) = (wide(src), wide(dst));
    // Both buffers are live and NUL-terminated. Zero flags forbid overwrite and cross-volume copy.
    if unsafe { MoveFileExW(a.as_ptr(), b.as_ptr(), 0) } == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
pub fn move_to(src: &Path, dst: &Path) -> io::Result<()> {
    unused(dst)?;
    exclusive_rename(src, dst).map_err(|e| {
        if e.kind() == io::ErrorKind::CrossesDevices {
            error(crate::i18n::text(
                "Mezi disky použij F5 a po kontrole kopie F8.",
            ))
        } else {
            e
        }
    })
}

#[derive(Default)]
pub struct Progress {
    pub bytes: AtomicU64,
    pub cancel: AtomicBool,
}
impl Progress {
    fn check(&self) -> io::Result<()> {
        if self.cancel.load(Ordering::Relaxed) {
            Err(error(crate::i18n::text("Kopírování zrušeno.")))
        } else {
            Ok(())
        }
    }
}
// Refuse final-component links even if the entry changes between listing and opening.
pub fn open_regular(path: &Path) -> io::Result<File> {
    let mut options = File::options();
    options.read(true);
    #[cfg(target_os = "linux")]
    {
        use rustix::fs::OFlags;
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits() as i32);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let file = options.open(path)?;
    if classify(&file.metadata()?) != Kind::File {
        return Err(error(crate::i18n::text("Položka není běžný soubor.")));
    }
    Ok(file)
}
pub fn copy(src: &Path, dst: &Path, progress: &Progress) -> io::Result<()> {
    unused(dst)?;
    let parent = dst
        .parent()
        .ok_or_else(|| error(crate::i18n::text("Chybí cílová složka.")))?;
    if fs::canonicalize(parent)?.starts_with(fs::canonicalize(src)?) {
        return Err(error(crate::i18n::text("Složku nelze kopírovat do sebe.")));
    }
    progress.check()?;
    // Only expose a completed copy under the requested name.
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let partial = parent.join(format!(".NFM-part-{}-{id}", std::process::id()));
    let mut buf = vec![0; 128 * 1024];
    copy_item(src, &partial, progress, 0, &mut buf)
        .and_then(|_| progress.check())
        .and_then(|_| move_to(&partial, dst))
        .map_err(|e| {
            if partial.exists() {
                error(&crate::i18n::format!(
                    "{e} Zůstala pracovní kopie .NFM-part-…",
                    "{e} A temporary copy .NFM-part-… remains."
                ))
            } else {
                e
            }
        })
}
fn copy_item(
    src: &Path,
    dst: &Path,
    progress: &Progress,
    depth: usize,
    buf: &mut [u8],
) -> io::Result<()> {
    progress.check()?;
    if depth > 96 {
        return Err(error(crate::i18n::text("Příliš hluboká struktura složek.")));
    }
    let meta = fs::symlink_metadata(src)?;
    #[cfg(unix)]
    let permissions = {
        use std::os::unix::fs::PermissionsExt;
        fs::Permissions::from_mode(meta.permissions().mode() & 0o777)
    };
    match classify(&meta) {
        Kind::Dir => {
            private_dir(dst)?;
            #[cfg(unix)]
            let directory = {
                use rustix::fs::OFlags;
                use std::os::unix::fs::OpenOptionsExt;
                File::options()
                    .read(true)
                    .custom_flags((OFlags::DIRECTORY | OFlags::NOFOLLOW).bits() as i32)
                    .open(dst)?
            };
            for child in fs::read_dir(src)? {
                let child = child?;
                copy_item(
                    &child.path(),
                    &dst.join(child.file_name()),
                    progress,
                    depth + 1,
                    buf,
                )?;
            }
            #[cfg(unix)]
            directory.set_permissions(permissions)?;
        }
        Kind::File => {
            let mut input = open_regular(src)?;
            let mut remaining = meta.len();
            let mut options = File::options();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut out = options.open(dst)?;
            loop {
                progress.check()?;
                let count = input.read(buf)?;
                if count as u64 > remaining || (count == 0 && remaining != 0) {
                    return Err(error(crate::i18n::text(
                        "Velikost zdroje se během kopírování změnila.",
                    )));
                }
                if count == 0 {
                    break;
                }
                out.write_all(&buf[..count])?;
                remaining -= count as u64;
                progress.bytes.fetch_add(count as u64, Ordering::Relaxed);
            }
            #[cfg(unix)]
            out.set_permissions(permissions)?;
            out.sync_all()?;
        }
        _ => {
            return Err(error(crate::i18n::text(
                "Odkazy a speciální soubory nelze kopírovat.",
            )))
        }
    }
    Ok(())
}

fn private_dir(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(path)
    }
    #[cfg(windows)]
    fs::create_dir(path)
}
pub fn trash(src: &Path) -> io::Result<PathBuf> {
    let bin = src
        .parent()
        .ok_or_else(|| error(crate::i18n::text("Chybí nadřazená složka.")))?
        .join(BIN);
    if src.components().any(|c| {
        [BIN, LEGACY_BIN]
            .iter()
            .any(|name| c.as_os_str().eq_ignore_ascii_case(name))
    }) {
        return Err(error(crate::i18n::text(
            "Položky koše nelze znovu odložit.",
        )));
    }
    match private_dir(&bin) {
        Ok(()) => (),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e),
    }
    if classify(&fs::symlink_metadata(&bin)?) != Kind::Dir {
        return Err(error(crate::i18n::text("Neplatná složka koše.")));
    }
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let slot = bin.join(format!("{}-{}", id, std::process::id()));
    private_dir(&slot)?;
    let dest = slot.join(
        src.file_name()
            .ok_or_else(|| error(crate::i18n::text("Neplatný název.")))?,
    );
    if let Err(e) = move_to(src, &dest) {
        let _ = fs::remove_dir(slot);
        return Err(e);
    }
    Ok(dest)
}

pub fn preview(path: &Path) -> io::Result<Vec<String>> {
    preview_in(path, crate::i18n::current())
}
pub fn preview_in(path: &Path, language: crate::i18n::Language) -> io::Result<Vec<String>> {
    if classify(&fs::symlink_metadata(path)?) != Kind::File {
        return Err(error(crate::i18n::text_for(
            language,
            "Náhled je jen pro běžné soubory.",
        )));
    }
    let mut data = Vec::new();
    open_regular(path)?.take(65537).read_to_end(&mut data)?;
    let truncated = data.len() > 65536;
    data.truncate(65536);
    if truncated {
        if let Err(e) = std::str::from_utf8(&data) {
            if e.error_len().is_none() {
                data.truncate(e.valid_up_to());
            }
        }
    }
    if data.contains(&0) {
        return Err(error(crate::i18n::text_for(
            language,
            "Binární soubor bez textového náhledu.",
        )));
    }
    let mut lines: Vec<_> = String::from_utf8_lossy(&data)
        .lines()
        .map(|s| s.replace('\t', "    "))
        .collect();
    if lines.is_empty() {
        lines.push(crate::i18n::text_for(language, "(prázdný soubor)").into())
    }
    if truncated {
        lines.push(crate::i18n::text_for(language, "… další obsah přesahuje 64 KiB").into())
    }
    Ok(lines)
}
