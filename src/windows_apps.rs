// Keep COM interfaces on the apartment where they were created. Only the
// shell's application identifiers and UI names leave the worker thread.
use crate::chooser::{Application, Program};
use std::{io, path::Path};
use windows::{
    core::{PCWSTR, PWSTR},
    Win32::{
        System::Com::{
            CoInitializeEx, CoTaskMemFree, CoUninitialize, IDataObject, COINIT_APARTMENTTHREADED,
        },
        UI::Shell::{
            BHID_DataObject, IShellItem, SHAssocEnumHandlers, SHCreateItemFromParsingName,
            ASSOC_FILTER_NONE,
        },
    },
};

unsafe fn take_string(s: PWSTR) -> Option<String> {
    if s.is_null() {
        return None;
    }
    let text = s.to_string().ok();
    CoTaskMemFree(Some(s.0.cast()));
    text.filter(|v| !v.is_empty())
}
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
fn handlers(path: &Path, wanted: Option<String>) -> io::Result<Vec<Application>> {
    let ext = crate::associations::extension(path).unwrap_or_default();
    let name = crate::opener::shell_path(path);
    std::thread::Builder::new()
        .spawn(move || unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                .ok()
                .map_err(io::Error::other)?;
            let _apartment = Apartment;
            let extra: Vec<_> = format!(".{ext}").encode_utf16().chain([0]).collect();
            let list = SHAssocEnumHandlers(PCWSTR(extra.as_ptr()), ASSOC_FILTER_NONE)
                .map_err(io::Error::other)?;
            let mut apps = Vec::new();
            loop {
                let mut slot = [None];
                let mut count = 0;
                list.Next(&mut slot, Some(&mut count))
                    .map_err(io::Error::other)?;
                let Some(handler) = slot[0].take() else { break };
                let Some(id) = handler.GetName().ok().and_then(|s| take_string(s)) else {
                    continue;
                };
                if let Some(target) = &wanted {
                    if &id != target {
                        continue;
                    }
                    let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(name.as_ptr()), None)
                        .map_err(io::Error::other)?;
                    let data: IDataObject = item
                        .BindToHandler(None, &BHID_DataObject)
                        .map_err(io::Error::other)?;
                    handler.Invoke(&data).map_err(io::Error::other)?;
                    return Ok(vec![]);
                }
                let title = handler
                    .GetUIName()
                    .ok()
                    .and_then(|s| take_string(s))
                    .unwrap_or_else(|| id.clone());
                apps.push(Application {
                    name: title,
                    program: Program::Handler(id),
                });
            }
            if wanted.is_some() {
                return Err(io::Error::other(crate::i18n::text(
                    "Aplikace již není dostupná. Použij Otevřít v…",
                )));
            }
            Ok(apps)
        })?
        .join()
        .map_err(|_| io::Error::other(crate::i18n::text("Výběr aplikace selhal.")))?
}
pub fn installed(file: &Path) -> Vec<Application> {
    handlers(file, None).unwrap_or_default()
}
#[cfg(not(test))]
pub fn invoke(path: &Path, id: String) -> io::Result<()> {
    handlers(path, Some(id)).map(|_| ())
}
