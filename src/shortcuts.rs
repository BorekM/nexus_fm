// Bindings map physical chords to stable command IDs (the original shortcuts).
// Menus and mouse actions dispatch IDs directly, never through this map.
use crate::{
    app::{App, COMMANDS},
    files::error,
};
use std::{collections::BTreeMap, io, path::PathBuf};

type Map = BTreeMap<String, String>;
pub const SETTINGS: &str = "F11";
fn action(id: &str) -> Option<&'static str> {
    COMMANDS
        .iter()
        .find(|(_, key)| *key == id)
        .map(|(name, _)| crate::i18n::text(name))
}
fn parse(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    if line.starts_with(['#', ';']) {
        return None;
    }
    let (from, to) = line.split_once('=')?;
    Some((from.trim(), to.trim()))
}
pub struct Bindings {
    file: Option<PathBuf>,
    raw: String,
    map: Map,
}
impl Bindings {
    pub fn load(dir: Option<PathBuf>) -> Self {
        let file = dir.map(|p| p.join("keys.txt"));
        let raw = file
            .as_ref()
            .and_then(|p| crate::storage::read(p).ok())
            .unwrap_or_default();
        let map = raw
            .lines()
            .filter_map(parse)
            .map(|(a, b)| (a.into(), b.into()))
            .collect();
        Self { file, raw, map }
    }
    pub fn resolve<'a>(&'a self, key: &'a str) -> &'a str {
        if key == SETTINGS || key == "Esc" {
            return key;
        }
        self.map.get(key).map_or(key, String::as_str)
    }
    pub fn overrides(&self, key: &str) -> bool {
        self.map.contains_key(key)
    }
    pub fn label<'a>(&'a self, id: &'a str) -> &'a str {
        if self.resolve(id) == id {
            return id;
        }
        self.map
            .iter()
            .find(|(k, v)| v.as_str() == id && self.resolve(k) == id)
            .map_or("—", |(k, _)| k.as_str())
    }
    fn save(&mut self, map: Map) -> io::Result<()> {
        let path = self
            .file
            .as_ref()
            .ok_or_else(|| error(crate::i18n::text("Chybí složka nastavení.")))?;
        // Preserve comments, manual aliases and unknown entries in older keys.txt files.
        let mut raw = String::new();
        for line in self.raw.split_inclusive('\n') {
            if let Some((key, _)) = parse(line) {
                if self.map.get(key) != map.get(key) {
                    continue;
                }
            }
            raw.push_str(line);
        }
        for (k, v) in &map {
            if self.map.get(k) == Some(v) {
                continue;
            }
            if !raw.is_empty() && !raw.ends_with('\n') {
                raw.push('\n')
            }
            raw.push_str(&format!("{k}={v}\n"));
        }
        crate::storage::write_checked(path, &raw, || {
            let current = match crate::storage::read(path) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
                r => r?,
            };
            if current != self.raw {
                return Err(error(crate::i18n::text(
                    "Zkratky se změnily jinde. Zavři a znovu otevři nastavení.",
                )));
            }
            Ok(())
        })?;
        self.map = map;
        self.raw = raw;
        Ok(())
    }
    fn plan(&self, id: &str, key: &str) -> Result<(Map, String, bool), String> {
        let mut map = self.map.clone();
        let old = self.label(id);
        if key.is_empty() && old == "—" {
            return Err(crate::i18n::text("Akce už nemá přiřazenou zkratku.").into());
        }
        if key == old {
            return Err(crate::i18n::text("Tuto zkratku už používáš.").into());
        }
        let mut other = None;
        if !key.is_empty() {
            if !supported(key) {
                return Err(crate::i18n::text("Vyhrazená nebo nepodporovaná zkratka.").into());
            }
            let owner = self.resolve(key);
            if owner != id && !owner.is_empty() {
                if let Some(name) = action(owner) {
                    if old == "—" {
                        return Err(crate::i18n::format!(
                            "Obsazeno · {name}. Nejdřív zkratku uvolni.",
                            "In use · {name}. Free the shortcut first."
                        ));
                    }
                    other = Some((owner, name));
                } else if self.overrides(key) || reserved(key) {
                    return Err(
                        crate::i18n::text("Vyhrazená zkratka. Zkus jinou kombinaci.").into(),
                    );
                }
            }
        }
        // An empty target suppresses the built-in shortcut. No recursive lookup:
        // swapping two shortcuts is a single, reversible update.
        let mut bind = |from: &str, to: &str| {
            if from == to || (to.is_empty() && action(from).is_none()) {
                map.remove(from);
            } else {
                map.insert(from.into(), to.into());
            }
        };
        if old != "—" {
            bind(old, other.map_or("", |(owner, _)| owner))
        }
        if !key.is_empty() {
            bind(key, id)
        }
        let alias = terminal_alias(key).filter(|_| !self.overrides(key));
        let message = if let Some((_, name)) = other {
            crate::i18n::format!("Vyměnit? {name} → {old}", "Swap? {name} → {old}")
        } else if let Some(name) = alias.and_then(action) {
            crate::i18n::format!(
                "Přepsat {key} v terminálu? Původně · {name}",
                "Override {key} in the terminal? Previously · {name}"
            )
        } else if key.is_empty() {
            crate::i18n::format!("Odebrat zkratku {old}?", "Remove shortcut {old}?")
        } else {
            crate::i18n::format!(
                "Uložit změnu   {old} → {key}?",
                "Save change   {old} → {key}?"
            )
        };
        Ok((map, message, other.is_some() || alias.is_some()))
    }
}
// These are fallbacks only when no explicit binding exists.
pub fn terminal_alias(k: &str) -> Option<&'static str> {
    Some(match k {
        "1" => "Ctrl+1",
        "2" => "Ctrl+2",
        "3" => "Ctrl+3",
        "4" => "Ctrl+4",
        "Alt+H" => "Ctrl+H",
        "Alt+I" => "Ctrl+I",
        "Alt+M" => "Ctrl+M",
        "Alt+J" => "Ctrl+J",
        "Alt+P" => "Ctrl+Shift+Tab",
        "Alt+N" => "Ctrl+Tab",
        "Alt+R" => "Ctrl+Shift+T",
        "F12" => "Ctrl+K",
        _ => return None,
    })
}
fn reserved(k: &str) -> bool {
    matches!(
        k,
        "Up" | "Down"
            | "Left"
            | "Right"
            | "Home"
            | "End"
            | "PageUp"
            | "PageDown"
            | "Shift+Up"
            | "Shift+Down"
            | "Shift+Left"
            | "Shift+Right"
            | "J"
            | "K"
            | "Ctrl+0"
            | "Alt+F4"
    )
}
fn supported(k: &str) -> bool {
    if k == SETTINGS || k == "Esc" {
        return false;
    }
    let base = k.rsplit('+').next().unwrap_or("");
    (base.len() == 1 && base.as_bytes()[0].is_ascii_alphanumeric())
        || matches!(
            base,
            "Space"
                | "Enter"
                | "Insert"
                | "Delete"
                | "Backspace"
                | "Tab"
                | "Left"
                | "Right"
                | "Up"
                | "Down"
                | "Home"
                | "End"
                | "PageUp"
                | "PageDown"
                | "/"
                | "?"
        )
        || base
            .strip_prefix('F')
            .and_then(|n| n.parse::<u8>().ok())
            .is_some_and(|n| (1..=24).contains(&n))
}
fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'č' => 'c',
            'ď' => 'd',
            'é' | 'ě' => 'e',
            'í' => 'i',
            'ň' => 'n',
            'ó' => 'o',
            'ř' => 'r',
            'š' => 's',
            'ť' => 't',
            'ú' | 'ů' => 'u',
            'ý' => 'y',
            'ž' => 'z',
            other => other,
        })
        .collect()
}
#[derive(Default)]
pub struct Editor {
    pub query: String,
    pub index: usize,
    pub capture: bool,
    pending: Option<Map>,
    pub message: String,
    pub warning: bool,
    pub candidate: String,
}
impl Editor {
    pub fn confirming(&self) -> bool {
        self.pending.is_some()
    }
    pub fn browsing(&self) -> bool {
        !self.capture && !self.confirming()
    }
    pub fn entries(&self, keys: &Bindings) -> Vec<(&'static str, &'static str)> {
        let q = fold(&self.query);
        COMMANDS
            .iter()
            .map(|&(name, id)| (crate::i18n::text(name), id))
            .filter(|(name, id)| {
                *id != SETTINGS
                    && (q.is_empty()
                        || fold(&format!("{name} {id} {}", keys.label(id))).contains(&q))
            })
            .collect()
    }
    fn cancel(&mut self) {
        self.capture = false;
        self.pending = None;
        self.candidate.clear();
        self.warning = false;
        self.message.clear();
    }
    fn propose(&mut self, keys: &Bindings, id: &str, key: &str) {
        match keys.plan(id, key) {
            Ok((map, text, warn)) => {
                self.warning = warn;
                self.message = text;
                self.pending = Some(map);
                self.capture = false;
                self.candidate = if key.is_empty() {
                    "—".into()
                } else {
                    key.into()
                };
            }
            Err(text) => {
                self.warning = true;
                self.message = text;
            }
        }
    }
    // Returns true only when the editor itself should close.
    fn input(&mut self, keys: &mut Bindings, key: &str, rows: usize) -> bool {
        if key == "Esc" {
            if self.browsing() {
                return true;
            }
            self.cancel();
            return false;
        }
        if self.confirming() {
            if key == "Enter" {
                let map = self.pending.take().unwrap();
                self.cancel();
                match keys.save(map) {
                    Ok(()) => {
                        self.message = crate::i18n::text("Uloženo").into();
                        self.index = self.index.min(self.entries(keys).len().saturating_sub(1));
                    }
                    Err(e) => {
                        self.warning = true;
                        self.message =
                            crate::i18n::format!("Nelze uložit · {e}", "Cannot save · {e}")
                    }
                }
            }
            return false;
        }
        let entries = self.entries(keys);
        let last = entries.len().saturating_sub(1);
        let id = entries.get(self.index).map(|(_, id)| *id);
        if self.capture {
            if let Some(id) = id {
                self.propose(keys, id, key)
            }
            return false;
        }
        self.cancel();
        match key {
            "Up" => self.index = self.index.saturating_sub(1),
            "Down" => self.index = (self.index + 1).min(last),
            "PageDown" => self.index = (self.index + rows).min(last),
            "PageUp" => self.index = self.index.saturating_sub(rows),
            "Home" => self.index = 0,
            "End" => self.index = last,
            "Enter" => self.capture = id.is_some(),
            "F2" => {
                if let Some(id) = id {
                    self.propose(keys, id, id)
                }
            }
            "Delete" => {
                if let Some(id) = id {
                    self.propose(keys, id, "")
                }
            }
            "F9" => {
                let mut next = keys.map.clone();
                next.retain(|k, v| action(k).is_none() && action(v).is_none());
                self.pending = Some(next);
                self.message = crate::i18n::text("Obnovit všechny výchozí zkratky?").into();
                self.warning = true;
            }
            "Backspace" => {
                self.query.pop();
                self.index = 0;
            }
            "Ctrl+U" => {
                self.query.clear();
                self.index = 0;
            }
            _ => (),
        }
        false
    }
    pub fn text(&mut self, text: &str) {
        if self.browsing() {
            self.cancel();
            self.query.extend(
                text.chars()
                    .filter(|c| !c.is_control())
                    .take(64usize.saturating_sub(self.query.chars().count())),
            );
            self.index = 0;
        }
    }
}
impl App {
    pub fn open_settings(&mut self) {
        self.shortcuts = Bindings::load(self.settings_dir.clone());
        self.editor = Some(Editor::default());
    }
    pub fn edit_key(&mut self, key: &str, rows: usize) {
        if let Some(ed) = self.editor.as_mut() {
            if ed.browsing() && matches!(key, "Tab" | "Shift+Tab") {
                self.editor = None;
                self.open_preferences();
                return;
            }
            if ed.input(&mut self.shortcuts, key, rows) {
                self.editor = None;
            }
        }
    }
}

impl Bindings {
    pub fn help(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for &(name, id) in COMMANDS {
            let name = crate::i18n::text(name);
            let key = self.label(id);
            if key != id {
                if lines.is_empty() {
                    lines.push(crate::i18n::text("VLASTNÍ ZKRATKY   ·   F11 Nastavení").into());
                }
                lines.push(format!("{key:16}{name}"));
            }
        }
        if !lines.is_empty() {
            lines.extend([String::new(), crate::i18n::text("VÝCHOZÍ OVLÁDÁNÍ").into()]);
        }
        lines.extend(crate::i18n::help().lines().map(String::from));
        lines
    }
}
