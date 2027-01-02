use eframe::egui::{self as eg, TextureHandle};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, SyncSender},
    time::SystemTime,
};
type Id = (PathBuf, Option<SystemTime>, bool);
pub struct Photos {
    cache: HashMap<Id, Option<TextureHandle>>,
    tx: SyncSender<(Id, eg::Context)>,
    rx: Receiver<(Id, Option<eg::ColorImage>)>,
}
pub fn decode(path: &Path) -> Option<image::DynamicImage> {
    let m = fs::symlink_metadata(path).ok()?;
    if !m.is_file() || m.len() > 64 * 1024 * 1024 {
        return None;
    }
    let file = crate::files::open_regular(path).ok()?;
    let mut reader = image::ImageReader::new(std::io::BufReader::new(file))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(160 * 1024 * 1024);
    limits.max_image_width = Some(12000);
    limits.max_image_height = Some(12000);
    reader.limits(limits);
    reader.decode().ok()
}
fn read(path: &Path, big: bool) -> Option<eg::ColorImage> {
    let img = decode(path)?;
    let n = if big { 1800 } else { 360 };
    let img = if img.width() > n || img.height() > n {
        img.thumbnail(n, n)
    } else {
        img
    };
    Some(eg::ColorImage::from_rgba_unmultiplied(
        [img.width() as usize, img.height() as usize],
        img.to_rgba8().as_raw(),
    ))
}
impl Photos {
    pub fn new() -> Self {
        let (tx, queue) = mpsc::sync_channel::<(Id, eg::Context)>(32);
        let (finished, rx) = mpsc::sync_channel(2);
        std::thread::spawn(move || {
            while let Ok((id, ctx)) = queue.recv() {
                let bytes = read(&id.0, id.2);
                if finished.send((id, bytes)).is_err() {
                    break;
                }
                ctx.request_repaint()
            }
        });
        Self {
            tx,
            rx,
            cache: HashMap::new(),
        }
    }
    pub fn get(
        &mut self,
        ctx: &eg::Context,
        path: PathBuf,
        modified: Option<SystemTime>,
        big: bool,
    ) -> Option<TextureHandle> {
        while let Ok((key, value)) = self.rx.try_recv() {
            let tex = value.map(|img| {
                ctx.load_texture(crate::i18n::text("Náhled"), img, eg::TextureOptions::LINEAR)
            });
            self.cache.insert(key, tex);
        }
        let id = (path, modified, big);
        if let Some(t) = self.cache.get(&id) {
            return t.clone();
        }
        let limit = if big { 4 } else { 180 };
        if self.cache.keys().filter(|k| k.2 == big).count() >= limit {
            self.cache.retain(|k, _| k.2 != big);
        }
        if self.tx.try_send((id.clone(), ctx.clone())).is_ok() {
            self.cache.insert(id, None);
        }
        None
    }
}
