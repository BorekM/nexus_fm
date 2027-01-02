//! Bounded reads and atomic replacement for N+1 FM configuration files.
use crate::files::open_regular;
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
};

const LIMIT: u64 = 8 * 1024 * 1024;
pub fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        crate::i18n::text("Neplatný obsah uloženého nastavení nebo relace."),
    )
}
pub fn read(path: &Path) -> io::Result<String> {
    let f = open_regular(path)?;
    if f.metadata()?.len() > LIMIT {
        return Err(invalid());
    }
    let mut s = String::new();
    f.take(LIMIT + 1).read_to_string(&mut s)?;
    if s.len() as u64 > LIMIT {
        return Err(invalid());
    }
    Ok(s)
}
pub fn write(path: &Path, data: &str) -> io::Result<()> {
    write_checked(path, data, || Ok(()))
}
pub fn write_checked(
    path: &Path,
    data: &str,
    check: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    if data.len() as u64 > LIMIT {
        return Err(invalid());
    }
    let dir = path.parent().ok_or_else(invalid)?;
    fs::create_dir_all(dir)?;
    let tmp = path.with_extension(format!(
        "tmp-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut opts = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.write(true).create_new(true).open(&tmp)?;
    let result = (|| {
        f.write_all(data.as_bytes())?;
        f.sync_all()?;
        drop(f);
        check()?;
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
