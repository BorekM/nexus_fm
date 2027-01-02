//! Versioned configuration migration with complete, bounded snapshots.
use crate::{files::error, identity, storage};
use fs2::FileExt;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
const MARKER: &str = "configuration.json";
const LOCK: &str = ".migration.lock";
const SCHEMA: u32 = 2;
const MAX_BYTES: u64 = 64 * 1024 * 1024;
const MAX_FILES: usize = 2048;

#[derive(Serialize, Deserialize)]
struct Marker {
    schema: u32,
    version: String,
}
#[derive(Serialize)]
struct Entry {
    path: String,
    path_hex: String,
    bytes: u64,
    sha256: String,
}
#[derive(Default)]
struct Budget {
    bytes: u64,
    nodes: usize,
}

fn private_dir(path: &Path) -> io::Result<()> {
    #[allow(unused_mut)] // Unix permissions use the mutable builder below.
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    match builder.create(path) {
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            let m = fs::symlink_metadata(path)?;
            if m.is_dir() && !m.file_type().is_symlink() {
                Ok(())
            } else {
                Err(error(crate::i18n::text(
                    "Složka konfigurace nebo záloh není běžný adresář.",
                )))
            }
        }
        result => result,
    }
}
fn lock(dir: &Path) -> io::Result<File> {
    if let Some(parent) = dir.parent() {
        fs::create_dir_all(parent)?;
    }
    private_dir(dir)?;
    let path = dir.join(LOCK);
    if fs::symlink_metadata(&path).is_ok_and(|m| !m.is_file() || m.file_type().is_symlink()) {
        return Err(error(crate::i18n::text("Neplatný zámek konfigurace.")));
    }
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options
            .mode(0o600)
            .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32);
    }
    let file = options.open(path)?;
    file.try_lock_exclusive().map_err(|_| {
        error(crate::i18n::text(
            "Konfiguraci právě zálohuje nebo převádí jiné okno. Zkus to znovu.",
        ))
    })?;
    Ok(file)
}

fn copy_tree(
    source: &Path,
    target: &Path,
    root: &Path,
    depth: usize,
    entries: &mut Vec<Entry>,
    budget: &mut Budget,
) -> io::Result<()> {
    if depth > 16 {
        return Err(error(crate::i18n::text(
            "Konfigurace má příliš mnoho vnořených složek.",
        )));
    }
    for item in fs::read_dir(source)? {
        let item = item?;
        if depth == 0 && (item.file_name() == "backups" || item.file_name() == LOCK) {
            continue;
        }
        budget.nodes += 1;
        if budget.nodes > 4096 {
            return Err(error(crate::i18n::text(
                "Konfigurace obsahuje příliš mnoho položek pro zálohu.",
            )));
        }
        let path = item.path();
        let dest = target.join(item.file_name());
        let m = fs::symlink_metadata(&path)?;
        if m.file_type().is_symlink() || !(m.is_file() || m.is_dir()) {
            return Err(error(crate::i18n::text(
                "Záloha konfigurace odmítla odkaz nebo zvláštní soubor.",
            )));
        }
        if m.is_dir() {
            private_dir(&dest)?;
            copy_tree(&path, &dest, root, depth + 1, entries, budget)?;
            continue;
        }
        if entries.len() >= MAX_FILES || m.len() > MAX_BYTES.saturating_sub(budget.bytes) {
            return Err(error(crate::i18n::text(
                "Konfigurace překročila limit zálohy: 2048 souborů / 64 MiB.",
            )));
        }
        let mut input = crate::files::open_regular(&path)?;
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut output = options.open(&dest)?;
        let bytes = io::copy(
            &mut Read::by_ref(&mut input).take(MAX_BYTES.saturating_sub(budget.bytes) + 1),
            &mut output,
        )?;
        if bytes != m.len() {
            return Err(error(crate::i18n::text(
                "Konfigurace se během zálohy změnila.",
            )));
        }
        output.flush()?;
        output.sync_all()?;
        let (size, sha256) = crate::updates::hash_file(&dest)?;
        if crate::updates::hash_file(&path)? != (size, sha256.clone()) {
            return Err(error(crate::i18n::text(
                "Konfigurace se během zálohy změnila. Zavři ostatní okna a zkus to znovu.",
            )));
        }
        budget.bytes += bytes;
        let relative = path.strip_prefix(root).map_err(|_| storage::invalid())?;
        entries.push(Entry {
            path: relative.to_string_lossy().into(),
            path_hex: crate::session::encode(relative),
            bytes,
            sha256,
        });
    }
    Ok(())
}
fn snapshot(dir: &Path) -> io::Result<PathBuf> {
    let backups = dir.join("backups");
    private_dir(&backups)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| storage::invalid())?
        .as_nanos();
    let name = format!("{}-{stamp}-{}", identity::VERSION, std::process::id());
    let pending = backups.join(format!(".pending-{name}"));
    private_dir(&pending)?;
    let result = (|| {
        let mut entries = vec![];
        let mut budget = Budget::default();
        let files = pending.join("files");
        private_dir(&files)?;
        copy_tree(dir, &files, dir, 0, &mut entries, &mut budget)?;
        entries.sort_by(|a, b| a.path_hex.cmp(&b.path_hex));
        let manifest = serde_json::json!({"schema": 1, "application": identity::NAME,
            "version": identity::VERSION, "path_encoding": if cfg!(windows) { "utf16le" } else { "unix-bytes" },
            "files": entries});
        storage::write(
            &pending.join("backup.json"),
            &serde_json::to_string_pretty(&manifest)?,
        )?;
        let destination = backups.join(name);
        fs::rename(&pending, &destination)?;
        Ok(destination)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&pending);
    }
    result
}
pub fn backup(dir: &Path) -> io::Result<PathBuf> {
    let _guard = lock(dir)?;
    snapshot(dir)
}
pub fn prepare(dir: &Path) -> io::Result<Option<PathBuf>> {
    let _guard = lock(dir)?;
    let previous = match storage::read(&dir.join(MARKER)) {
        Ok(text) => Some(serde_json::from_str::<Marker>(&text).map_err(|_| storage::invalid())?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    if let Some(previous) = &previous {
        let old = Version::parse(&previous.version).map_err(|_| storage::invalid())?;
        let current = Version::parse(identity::VERSION).map_err(|_| storage::invalid())?;
        if previous.schema == 0 || previous.schema > SCHEMA || old > current {
            return Err(error(crate::i18n::text("Konfigurace pochází z novější verze. Použij odpovídající Nexus FM nebo obnov zálohu do jiné složky.")));
        }
        if previous.schema == SCHEMA && old == current {
            return Ok(None);
        }
    }
    let mut has_data = false;
    for entry in fs::read_dir(dir)? {
        let name = entry?.file_name();
        has_data |= name != LOCK && name != "backups";
    }
    let backup = if has_data { Some(snapshot(dir)?) } else { None };
    // Validate before creating a new file. Legacy preferences remain in the snapshot
    // and in place; a failed migration never replaces them with defaults.
    crate::preferences::Prefs::migrate(dir)?;
    let marker = Marker {
        schema: SCHEMA,
        version: identity::VERSION.into(),
    };
    storage::write(&dir.join(MARKER), &serde_json::to_string_pretty(&marker)?)?;
    Ok(backup)
}

#[cfg(test)]
#[path = "configuration_tests.rs"]
mod tests;
