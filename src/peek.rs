// The terminal only needs the latest selection. Keep at most one worker alive,
// and never block input while a previous image is being decoded.
use crate::{
    app::image_file,
    files::{self, Kind},
};
use std::{
    path::PathBuf,
    thread::{self, JoinHandle},
    time::SystemTime,
};

#[derive(PartialEq, Clone)]
pub struct Request {
    pub path: PathBuf,
    pub modified: Option<SystemTime>,
    pub w: usize,
    pub h: usize,
    pub hidden: bool,
}

pub enum Content {
    Lines(Vec<String>),
    #[cfg(feature = "gui")]
    Picture(image::RgbImage),
}
fn read(req: Request) -> Content {
    let path = &req.path;
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return Content::Lines(vec!["Položka není dostupná.".into()]);
    };
    let text = match files::classify(&meta) {
        Kind::Dir => match files::list(path) {
            Ok(mut entries) => {
                entries.retain(|e| e.kind != Kind::Parent && (req.hidden || !e.hidden));
                let mut lines = vec![format!("Položky  {}", entries.len()), String::new()];
                lines.extend(entries.iter().take(req.h).map(|e| {
                    format!(
                        "{} {}",
                        if e.kind == Kind::Dir { "▸" } else { "·" },
                        e.name.to_string_lossy()
                    )
                }));
                lines
            }
            Err(e) => vec![e.to_string()],
        },
        Kind::File if image_file(path) => {
            #[cfg(feature = "gui")]
            if let Some(img) = crate::photos::decode(path) {
                return Content::Picture(
                    img.thumbnail(req.w.min(320) as u32, (req.h * 2).min(320) as u32)
                        .to_rgb8(),
                );
            }
            vec![
                format!("Obrázek   {}", crate::ui::size(meta.len())),
                "Náhled není k dispozici.".into(),
            ]
        }
        Kind::File => files::preview(path).unwrap_or_else(|_| {
            vec![
                format!("Soubor   {}", crate::ui::size(meta.len())),
                "Bez textového náhledu".into(),
            ]
        }),
        _ => vec!["Odkaz nebo zvláštní soubor".into()],
    };
    Content::Lines(text)
}
#[derive(Default)]
pub struct Cache {
    job: Option<(Request, JoinHandle<Content>)>,
    last: Option<(Request, Content)>,
    pub waiting: bool,
}
impl Cache {
    pub fn reset(&mut self) {
        self.last = None;
        if let Some((id, _)) = &mut self.job {
            id.w = 0
        }
    }
    pub fn get(&mut self, id: Request) -> Option<&Content> {
        if self.job.as_ref().is_some_and(|(_, h)| h.is_finished()) {
            let (done, h) = self.job.take().unwrap();
            self.last = h.join().ok().map(|v| (done, v))
        }
        if let Some((_, data)) = self.last.as_ref().filter(|(k, _)| *k == id) {
            return Some(data);
        }
        self.waiting = true;
        if self.job.is_none() {
            let q = id.clone();
            self.job = Some((id, thread::spawn(move || read(q))));
        }
        None
    }
}
