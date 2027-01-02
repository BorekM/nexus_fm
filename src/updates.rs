//! Read-only release checks. No executable is downloaded or run by this module.
use crate::{files::error, identity};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    io::{self, Read},
    path::Path,
    sync::mpsc::{self, Receiver},
    time::Duration,
};

pub const RELEASES: &str = "https://github.com/BorekM/nexus_fm/releases";
const API: &str = "https://api.github.com/repos/BorekM/nexus_fm/releases";

#[derive(Clone, Debug, Deserialize)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub digest: Option<String>,
}
#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[derive(Clone, Debug)]
pub struct Release {
    pub version: Version,
    pub assets: Vec<Asset>,
}
impl Release {
    pub fn url(&self) -> String {
        format!("{RELEASES}/tag/v{}", self.version)
    }
    pub fn newer(&self) -> bool {
        self.version > Version::parse(identity::VERSION).expect("Cargo version")
    }
    pub fn message(&self) -> String {
        if self.newer() {
            crate::i18n::format!(
                "Je dostupný Nexus FM {}. {}",
                "Nexus FM {} is available. {}",
                self.version,
                self.url()
            )
        } else {
            crate::i18n::format!(
                "Nexus FM {} je aktuální. Poslední stabilní vydání: {}.",
                "Nexus FM {} is up to date. Latest stable release: {}.",
                identity::VERSION,
                self.version
            )
        }
    }
}
fn stable_version(text: &str) -> io::Result<Version> {
    let v = Version::parse(text).map_err(|_| error(crate::i18n::text("Neplatná verze vydání.")))?;
    if !v.pre.is_empty() || !v.build.is_empty() {
        return Err(error(crate::i18n::text(
            "Je vyžadováno stabilní vydání major.minor.patch.",
        )));
    }
    Ok(v)
}
fn parse_release(text: &str) -> io::Result<Release> {
    let data: ApiRelease = serde_json::from_str(text).map_err(|_| {
        error(crate::i18n::text(
            "Server vrátil neplatné informace o vydání.",
        ))
    })?;
    if data.draft || data.prerelease || data.assets.len() > 128 {
        return Err(error(crate::i18n::text(
            "Vydání není veřejná stabilní verze.",
        )));
    }
    let version = stable_version(data.tag_name.strip_prefix('v').unwrap_or(""))?;
    let mut names = std::collections::HashSet::new();
    if data.assets.iter().any(|a| !names.insert(&a.name)) {
        return Err(error(crate::i18n::text(
            "Vydání obsahuje duplicitní soubory.",
        )));
    }
    Ok(Release {
        version,
        assets: data.assets,
    })
}
pub fn fetch(version: Option<&Version>) -> io::Result<Release> {
    // rustls uses the established ring provider and its normal certificate checks.
    #[allow(deprecated)] // Keep the provider compatible with both MSVC and MinGW builds.
    let _ = rustls::crypto::ring::default_provider().install_default();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(15)))
        .timeout_connect(Some(Duration::from_secs(5)))
        .max_redirects(3)
        .build()
        .into();
    let endpoint = match version {
        Some(v) => format!("{API}/tags/v{v}"),
        None => format!("{API}/latest"),
    };
    let mut response = agent
        .get(&endpoint)
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", &format!("NexusFM/{}", identity::VERSION))
        .header("X-GitHub-Api-Version", "2022-11-28")
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(404) => {
                error(crate::i18n::text("Zveřejněné vydání nebylo nalezeno."))
            }
            ureq::Error::StatusCode(403 | 429) => error(crate::i18n::text(
                "GitHub dočasně omezil počet kontrol. Zkus to později.",
            )),
            _ => error(crate::i18n::text(
                "Kontrola vydání selhala. Zkontroluj připojení, certifikáty a zkus to později.",
            )),
        })?;
    let body = response
        .body_mut()
        .with_config()
        .limit(512 * 1024)
        .read_to_string()
        .map_err(|_| error(crate::i18n::text("Informace o vydání nelze přečíst.")))?;
    let release = parse_release(&body)?;
    if version.is_some_and(|v| v != &release.version) {
        return Err(error(crate::i18n::text(
            "Verze odpovědi nesouhlasí s požadovaným vydáním.",
        )));
    }
    Ok(release)
}

pub fn asset_version(name: &str) -> io::Result<Version> {
    let patterns = [
        ("NexusFM-", "-windows-x64-setup.exe"),
        ("NexusFM-", "-x86_64.AppImage"),
        ("NexusFM-", "-linux-x86_64.tar.gz"),
        ("NexusFM-", "-source.tar.gz"),
        ("NexusFM-", "-source.zip"),
        ("nexus-fm_", "_amd64.deb"),
        ("nexus-fm-", "-1.x86_64.rpm"),
    ];
    for (prefix, suffix) in patterns {
        if let Some(v) = name
            .strip_prefix(prefix)
            .and_then(|s| s.strip_suffix(suffix))
        {
            return stable_version(v);
        }
    }
    Err(error(crate::i18n::text(
        "Neznámý název distribučního souboru Nexus FM.",
    )))
}
pub fn hash_file(path: &Path) -> io::Result<(u64, String)> {
    let mut file = crate::files::open_regular(path)?;
    let mut hasher = Sha256::new();
    let mut bytes = 0;
    let mut buffer = [0; 65536];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        hasher.update(&buffer[..n]);
    }
    Ok((bytes, format!("{:x}", hasher.finalize())))
}
fn verify_asset(path: &Path, release: &Release) -> io::Result<()> {
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if asset_version(name)? != release.version {
        return Err(error(crate::i18n::text("Soubor nepatří k tomuto vydání.")));
    }
    let asset = release
        .assets
        .iter()
        .find(|a| a.name == name)
        .ok_or_else(|| {
            error(crate::i18n::text(
                "Soubor nebyl nalezen mezi přílohami vydání.",
            ))
        })?;
    let digest = asset
        .digest
        .as_deref()
        .and_then(|s| s.strip_prefix("sha256:"))
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| {
            error(crate::i18n::text(
                "GitHub neposkytl SHA-256 součet. Soubor nebyl ověřen.",
            ))
        })?;
    let (size, actual) = hash_file(path)?;
    if size != asset.size || !actual.eq_ignore_ascii_case(digest) {
        return Err(error(crate::i18n::text(
            "Kontrola integrity SELHALA. Soubor nepoužívej a stáhni ho znovu.",
        )));
    }
    Ok(())
}
pub fn verify_download(path: &Path) -> io::Result<()> {
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let release = fetch(Some(&asset_version(name)?))?;
    verify_asset(path, &release)
}

pub struct State {
    task: Option<Receiver<Result<Release, String>>>,
    pub message: String,
    pub latest: Option<Release>,
    pub failed: bool,
    notify: bool,
    notice: Option<String>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            task: None,
            message: crate::i18n::text("Dosud nekontrolováno").into(),
            latest: None,
            notify: false,
            notice: None,
            failed: false,
        }
    }
}
impl State {
    pub fn pending(&self) -> bool {
        self.task.is_some()
    }
    pub fn start(&mut self, notify: bool) {
        self.start_with(notify, || fetch(None).map_err(|e| e.to_string()));
    }
    fn start_with(
        &mut self,
        notify: bool,
        check: impl FnOnce() -> Result<Release, String> + Send + 'static,
    ) {
        if self.pending() {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        self.task = Some(receiver);
        self.notify = notify;
        self.failed = false;
        self.message = crate::i18n::text("Kontroluji dostupnost nové verze…").into();
        std::thread::spawn(move || {
            let _ = sender.send(check());
        });
    }
    pub fn poll(&mut self) -> bool {
        let Some(task) = &self.task else {
            return false;
        };
        let result = match task.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(_) => Err(crate::i18n::text("Kontrola aktualizace byla přerušena.").into()),
        };
        self.task = None;
        match result {
            Ok(release) => {
                self.message = release.message();
                if self.notify && release.newer() {
                    self.notice = Some(self.message.clone());
                }
                self.latest = Some(release);
            }
            Err(message) => {
                self.message = message;
                self.latest = None;
                self.failed = true;
            }
        }
        true
    }
    pub fn take_notice(&mut self) -> Option<String> {
        self.notice.take()
    }
}

#[cfg(test)]
#[path = "updates_tests.rs"]
mod tests;
