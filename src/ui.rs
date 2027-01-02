use crate::{
    app::{App, Pane},
    files::Kind,
};
use crossterm::{
    cursor::MoveTo,
    queue,
    style::{
        Color::AnsiValue as C, Print, ResetColor, SetBackgroundColor as Bg,
        SetForegroundColor as Fg,
    },
};
use std::io::{self, Write};
use unicode_width::UnicodeWidthChar;

pub fn clean(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}') {
                '�'
            } else {
                c
            }
        })
        .collect()
}
fn fit(text: &str, w: usize, tail: bool) -> String {
    let s = clean(text);
    let mut chars: Vec<_> = s.chars().collect();
    if tail {
        chars.reverse()
    }
    let mut out = String::new();
    let mut width = 0;
    for c in chars {
        let n = c.width().unwrap_or(0);
        if width + n > w {
            while width >= w && !out.is_empty() {
                width -= out.pop().unwrap().width().unwrap_or(0)
            }
            if w > 0 {
                out.push('…');
                width += 1
            }
            break;
        }
        out.push(c);
        width += n;
    }
    if tail {
        out = out.chars().rev().collect()
    }
    out.push_str(&" ".repeat(w - width));
    out
}
fn block(
    out: &mut impl Write,
    x: usize,
    y: usize,
    w: usize,
    fg: u8,
    bg: u8,
    text: &str,
) -> io::Result<()> {
    queue!(
        out,
        MoveTo(x as u16, y as u16),
        Fg(C(fg)),
        Bg(C(bg)),
        Print(fit(text, w, false))
    )
}
pub fn size(n: u64) -> String {
    let mut scaled = n as f64;
    let mut unit = "B";
    for u in ["KiB", "MiB", "GiB", "TiB", "PiB"] {
        if scaled < 1024.0 {
            break;
        }
        unit = u;
        scaled /= 1024.0;
    }
    if unit == "B" {
        format!("{n} B")
    } else {
        format!("{scaled:.1} {unit}")
    }
}
use crate::app::Action;
use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind as Mouse};
use std::{path::Path, time::Instant};
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy)]
struct Theme {
    bg: u8,
    bar: u8,
    side: u8,
    fg: u8,
    muted: u8,
    accent: u8,
    selected: u8,
    marked: u8,
    dir: u8,
    warn: u8,
    rule: u8,
    purple: u8,
}
const DARK: Theme = Theme {
    bg: 234,
    bar: 236,
    side: 233,
    fg: 255,
    muted: 248,
    accent: 79,
    selected: 23,
    marked: 24,
    dir: 111,
    warn: 210,
    rule: 239,
    purple: 183,
};
const LIGHT: Theme = Theme {
    bg: 231,
    bar: 254,
    side: 255,
    fg: 234,
    muted: 240,
    accent: 29,
    selected: 159,
    marked: 153,
    dir: 25,
    warn: 124,
    rule: 248,
    purple: 91,
};
fn label(p: &Path) -> String {
    p.file_name()
        .unwrap_or(p.as_os_str())
        .to_string_lossy()
        .into_owned()
}
fn display(p: &Path) -> String {
    let s = p.to_string_lossy();
    s.strip_prefix(r"\\?\")
        .filter(|v| !v.starts_with("UNC"))
        .unwrap_or(&s)
        .to_string()
}

#[derive(Clone)]
enum Target {
    Key(&'static str),
    Tab(usize, usize),
    Item(usize, usize),
    Panel(usize, &'static str),
    Location(usize),
    Choice(usize),
    PromptKey(u8),
    Binding(usize),
    Setting(usize),
}
#[derive(Default)]
pub struct Screen {
    hits: Vec<(usize, usize, usize, Target)>,
    last: Option<(usize, usize, Instant)>,
    pub page: usize,
    hide_date: bool,
    columns: [usize; 4],
    pub preview: crate::peek::Cache,
}
impl Screen {
    pub fn last_click_reset(&mut self) {
        self.last = None;
    }
    fn hit(&mut self, x: usize, y: usize, w: usize, target: Target) {
        self.hits.push((x, y, w, target))
    }
    pub fn mouse(&mut self, a: &mut App, m: MouseEvent) -> io::Result<()> {
        if a.busy() || self.hits.is_empty() && a.view.is_none() && a.prompt.is_none() {
            return Ok(());
        }
        let (x, y) = (m.column as usize, m.row as usize);
        let hit = self
            .hits
            .iter()
            .rev()
            .find(|(left, row, w, _)| y == *row && x >= *left && x < left + w)
            .map(|h| h.3.clone());
        let previous = self.last.take();
        if let Some(panel) = a.options.as_mut() {
            match (m.kind, hit) {
                (Mouse::Down(MouseButton::Left), Some(Target::Key(k))) => {
                    a.preference_key(k, self.page)
                }
                (Mouse::Down(MouseButton::Left), Some(Target::Setting(i)))
                    if panel.confirm.is_none() =>
                {
                    panel.index = i;
                    a.preference_key("Enter", self.page)
                }
                (Mouse::ScrollUp | Mouse::ScrollDown, _) => a.preference_key(
                    if m.kind == Mouse::ScrollUp {
                        "Up"
                    } else {
                        "Down"
                    },
                    self.page,
                ),
                _ => (),
            }
            return Ok(());
        }
        if let Some(editor) = a.editor.as_mut() {
            match (m.kind, hit) {
                (Mouse::Down(MouseButton::Left), Some(Target::Key(key))) => {
                    a.edit_key(key, self.page)
                }
                (Mouse::Down(MouseButton::Left), Some(Target::Binding(i))) if editor.browsing() => {
                    editor.index = i;
                    a.edit_key("Enter", self.page)
                }
                (Mouse::ScrollUp | Mouse::ScrollDown, _) if editor.browsing() => a.edit_key(
                    if m.kind == Mouse::ScrollUp {
                        "Up"
                    } else {
                        "Down"
                    },
                    self.page,
                ),
                _ => (),
            }
            return Ok(());
        }
        if matches!(m.kind, Mouse::ScrollUp | Mouse::ScrollDown) {
            let up = m.kind == Mouse::ScrollUp;
            if a.prompt.is_some() {
                if a.prompt.as_ref().is_some_and(|p| p.action.has_choices()) {
                    let last = a.choices().len().saturating_sub(1);
                    a.palette_index = if up {
                        a.palette_index.saturating_sub(1)
                    } else {
                        (a.palette_index + 1).min(last)
                    };
                }
                return Ok(());
            }
            if a.nav.focus.is_some() {
                return a.command(if up { "Up" } else { "Down" }, self.page);
            }
            if let Some(Target::Item(n, _) | Target::Panel(n, _)) = hit {
                a.active = n;
                a.columns = self.columns[n];
            }
            for _ in 0..3 {
                a.command(if up { "Up" } else { "Down" }, self.page)?
            }
            return Ok(());
        }
        let Mouse::Down(button) = m.kind else {
            return Ok(());
        };
        if a.prompt.is_some() {
            if let Some(Target::PromptKey(n)) = hit {
                if button == MouseButton::Left {
                    return a.key(
                        crossterm::event::KeyEvent::new(
                            crossterm::event::KeyCode::F(n),
                            KeyModifiers::NONE,
                        ),
                        self.page,
                    );
                }
            }
            if let Some(Target::Choice(i)) = hit {
                if button == MouseButton::Left {
                    a.palette_index = i;
                    if a.prompt
                        .as_ref()
                        .is_some_and(|p| matches!(p.action, Action::OpenWith | Action::Context))
                    {
                        return a.key(
                            crossterm::event::KeyEvent::new(
                                crossterm::event::KeyCode::Enter,
                                KeyModifiers::NONE,
                            ),
                            self.page,
                        );
                    }
                }
            }
            return Ok(());
        }
        if a.nav.focus.take().is_some() {
            a.status.clear();
            a.failed = false;
        }
        if button == MouseButton::Left {
            match hit {
                Some(Target::Key(k)) => a.command(k, self.page)?,
                Some(Target::Panel(n, k)) => {
                    a.active = n;
                    a.command(k, self.page)?
                }
                Some(Target::Location(i)) => a.open_location(i)?,
                Some(Target::Tab(n, i)) => {
                    a.active = n;
                    a.panes[n].switch(i)?
                }
                _ => (),
            }
        } else if let Some(Target::Tab(n, i)) = hit {
            if button == MouseButton::Middle {
                a.active = n;
                a.panes[n].close(i)?
            }
        }
        if let Some(Target::Item(n, i)) = hit {
            a.active = n;
            let p = &mut a.panes[n];
            if button == MouseButton::Middle {
                if matches!(p.items[i].kind, Kind::Dir | Kind::Parent) {
                    p.new_tab(&p.path.join(&p.items[i].name))?;
                    p.tabs[p.tab].grid = a.prefs.grid(false, p);
                }
                return Ok(());
            }
            if button == MouseButton::Right && m.modifiers.contains(KeyModifiers::ALT) {
                if p.marked.contains(&i) {
                    p.index = i
                } else {
                    p.mark(i, false, false)
                }
                return a.command(crate::app::CONTEXT_KEY, self.page);
            }
            let toggle =
                button == MouseButton::Right || m.modifiers.contains(KeyModifiers::CONTROL);
            let range = m.modifiers.contains(KeyModifiers::SHIFT);
            p.mark(i, toggle, range);
            a.failed = false;
            a.status.clear();
            if !toggle && !range {
                if previous
                    .is_some_and(|(s, j, t)| s == n && j == i && t.elapsed().as_millis() < 420)
                {
                    a.command("Enter", self.page)?
                } else {
                    self.last = Some((n, i, Instant::now()))
                }
            }
        }
        Ok(())
    }
}
#[derive(Clone, Copy)]
struct Rect {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

fn pane(
    out: &mut impl Write,
    s: &mut Screen,
    p: &mut Pane,
    n: usize,
    a: Rect,
    active: bool,
    t: Theme,
) -> io::Result<()> {
    let Rect { x, y, w, h } = a;
    let accent = if active { t.accent } else { t.muted };
    let compact = h < 8;
    let rows = h - if compact { 3 } else { 4 };
    let cols = if p.grid() { (w / 21).clamp(2, 6) } else { 1 };
    if active {
        s.page = rows * cols
    }
    s.columns[n] = cols;
    let current = p.index / cols;
    let top = (p.top / cols)
        .min(current)
        .max((current + 1).saturating_sub(rows));
    p.top = top * cols;
    let visible = ((w - 5) / 17).max(1).min(p.tabs.len());
    let first = (p.tab + 1).saturating_sub(visible);
    let tw = ((w - 5) / visible).min(23);
    block(out, x, y, w, t.fg, t.side, "")?;
    for j in 0..visible {
        let i = first + j;
        let here = i == p.tab;
        let (fg, bg) = if here && active {
            (t.bg, t.accent)
        } else if here {
            (t.fg, t.bar)
        } else {
            (t.muted, t.side)
        };
        let name = label(&p.tabs[i].path);
        block(
            out,
            x + j * tw,
            y,
            tw - 1,
            fg,
            bg,
            &format!(
                "{}{}  {}",
                if here && active { "›" } else { " " },
                i + 1,
                name
            ),
        )?;
        s.hit(x + j * tw, y, tw - 1, Target::Tab(n, i))
    }
    block(out, x + visible * tw, y, 4, t.muted, t.side, " + ")?;
    s.hit(x + visible * tw, y, 4, Target::Panel(n, "Ctrl+T"));
    block(out, x, y + 1, 4, accent, t.bar, " ↑  ")?;
    let address = std::env::home_dir()
        .and_then(|home| {
            p.path
                .strip_prefix(home)
                .ok()
                .map(|sub| Path::new("~").join(sub))
        })
        .unwrap_or_else(|| p.path.clone());
    block(
        out,
        x + 4,
        y + 1,
        w - 8,
        t.fg,
        t.bar,
        &fit(&display(&address), w - 8, true),
    )?;
    block(
        out,
        x + w - 4,
        y + 1,
        4,
        accent,
        t.bar,
        if p.grid() { " ▦ " } else { " ≡ " },
    )?;
    s.hit(x, y + 1, 4, Target::Panel(n, "Backspace"));
    s.hit(x + 4, y + 1, w - 8, Target::Panel(n, "Ctrl+L"));
    s.hit(x + w - 4, y + 1, 4, Target::Panel(n, "Ctrl+G"));
    let date = !s.hide_date && cfg!(feature = "gui") && w >= 61;
    let extra = if date { 13 } else { 0 };
    if !compact {
        let title = if p.grid() {
            [
                crate::i18n::text(" Mřížka   ·   Název ↑"),
                crate::i18n::text(" Mřížka   ·   Velikost ↓"),
                crate::i18n::text(" Mřížka   ·   Datum ↓"),
            ][p.sort as usize]
                .into()
        } else {
            let end = if !date {
                ""
            } else if p.sort == 2 {
                crate::i18n::text("   Změněno ↓ ")
            } else {
                crate::i18n::text("   Změněno   ")
            };
            format!(
                "{}{:>11} {end}",
                fit(
                    if p.sort == 0 {
                        crate::i18n::text("    Název ↑")
                    } else if p.sort == 2 && !date {
                        crate::i18n::text("    Datum ↓")
                    } else {
                        crate::i18n::text("    Název")
                    },
                    w - 12 - extra,
                    false
                ),
                if p.sort == 1 {
                    crate::i18n::text("Velikost ↓")
                } else {
                    crate::i18n::text("Velikost")
                }
            )
        };
        block(out, x, y + 2, w, t.muted, t.bg, &title)?;
        s.hit(x, y + 2, w, Target::Panel(n, "Alt+S"));
    }
    for i in 0..rows * cols {
        let idx = p.top + i;
        let j = i % cols;
        let left = x + j * w / cols;
        let width = (j + 1) * w / cols - j * w / cols;
        let line = y + h - 1 - rows + i / cols;
        s.hit(left, line, width, Target::Panel(n, ""));
        let Some(e) = p.items.get(idx) else {
            block(out, left, line, width, t.fg, t.bg, "")?;
            continue;
        };
        s.hit(left, line, width, Target::Item(n, idx));
        let cursor = p.index == idx;
        let marked = p.marked.contains(&idx);
        let bg = if cursor && active {
            t.selected
        } else if marked {
            t.marked
        } else if cursor {
            t.bar
        } else {
            t.bg
        };
        let name = e.name.to_string_lossy();
        let image = crate::app::image_file(Path::new(&e.name));
        let (symbol, ink, tag) = match e.kind {
            Kind::Dir => ("▸", t.dir, crate::i18n::text("složka").into()),
            Kind::Parent => ("↑", t.muted, crate::i18n::text("výš").into()),
            Kind::File if image => ("◇", t.purple, size(e.size)),
            Kind::File => ("·", t.fg, size(e.size)),
            Kind::Link => ("@", t.purple, crate::i18n::text("odkaz").into()),
            _ => ("?", t.muted, crate::i18n::text("jiné").into()),
        };
        let fg = if marked {
            t.accent
        } else if cursor && active {
            t.fg
        } else {
            ink
        };
        let prefix = if cursor && active { "›" } else { " " };
        let symbol = if marked { "✓" } else { symbol };
        if p.grid() {
            block(
                out,
                left,
                line,
                width,
                fg,
                bg,
                &format!("{prefix} {symbol} {name}"),
            )?;
        } else {
            block(
                out,
                left,
                line,
                width - 12 - extra,
                fg,
                bg,
                &format!("{prefix} {symbol} {name}"),
            )?;
            let meta = format!("{tag:>11} ");
            #[cfg(feature = "gui")]
            let meta = if date {
                let time = e
                    .modified
                    .map(|m| {
                        chrono::DateTime::<chrono::Local>::from(m)
                            .format("%d.%m.%Y")
                            .to_string()
                    })
                    .unwrap_or_default();
                format!("{meta}  {time:10} ")
            } else {
                meta
            };
            block(
                out,
                left + width - 12 - extra,
                line,
                12 + extra,
                if cursor && active { t.fg } else { t.muted },
                bg,
                &meta,
            )?;
        }
    }
    let count =
        p.items.len() - usize::from(p.items.first().is_some_and(|e| e.kind == Kind::Parent));
    let msg = if p.marked.is_empty() {
        crate::i18n::format!(
            " Položky  {count}    {}{}",
            " Items  {count}    {}{}",
            if p.hidden {
                crate::i18n::text("včetně skrytých  ")
            } else {
                ""
            },
            if w > 41 && active {
                crate::i18n::text("·  aktivní")
            } else {
                ""
            }
        )
    } else {
        let bytes = p
            .marked
            .iter()
            .filter_map(|i| p.items.get(*i))
            .filter(|e| e.kind == Kind::File)
            .map(|e| e.size)
            .fold(0u64, u64::saturating_add);
        crate::i18n::format!(
            " ✓ {} z {count}   ·   {}",
            " ✓ {} of {count}   ·   {}",
            p.marked.len(),
            size(bytes)
        )
    };
    block(out, x, y + h - 1, w, accent, t.bar, &msg)
}
fn preview(
    out: &mut impl Write,
    s: &mut Screen,
    app: &App,
    area: Rect,
    t: Theme,
) -> io::Result<()> {
    use crate::peek::{Content, Request};
    let Rect { x, y, w, h } = area;
    let p = app.pane();
    let item = p.current().filter(|e| e.kind != Kind::Parent);
    let name = item.map(|e| e.name.to_string_lossy()).unwrap_or_default();
    block(
        out,
        x,
        y,
        w,
        t.accent,
        t.side,
        &crate::i18n::format!("  NÁHLED   {name}", "  PREVIEW   {name}"),
    )?;
    for j in 1..h - 1 {
        block(out, x, y + j, w, t.fg, t.bg, "")?
    }
    let mut footer = crate::i18n::text("  Mezerník  celý náhled    2  dva panely").to_string();
    if item.is_none() {
        footer.clear()
    }
    if let Some(e) = item {
        let req = Request {
            path: p.path.join(&e.name),
            modified: e.modified,
            w: w - 2,
            h: h - 2,
            hidden: p.hidden,
            language: crate::i18n::current(),
        };
        match s.preview.get(req) {
            Some(Content::Lines(lines)) => {
                for (i, line) in lines.iter().take(h - 2).enumerate() {
                    block(out, x + 1, y + 1 + i, w - 2, t.fg, t.bg, line)?
                }
            }
            #[cfg(feature = "gui")]
            Some(Content::Picture(img)) => {
                use crossterm::style::Color;
                let rgb = std::env::var("COLORTERM")
                    .is_ok_and(|v| matches!(v.as_str(), "truecolor" | "24bit"))
                    || cfg!(windows);
                let color = |[r, g, b]: [u8; 3]| {
                    let channel = |v: u8| {
                        if v < 48 {
                            0
                        } else if v < 115 {
                            1
                        } else {
                            (v - 35) / 40
                        }
                    };
                    if rgb {
                        Color::Rgb { r, g, b }
                    } else {
                        C(16 + 36 * channel(r) + 6 * channel(g) + channel(b))
                    }
                };
                let mono = crossterm::style::Colored::ansi_color_disabled();
                let pad = (w - img.width() as usize) / 2;
                let dy = 1 + (h - 2 - (img.height() as usize).div_ceil(2)) / 2;
                for line in (0..img.height()).step_by(2) {
                    queue!(
                        out,
                        MoveTo((x + pad) as u16, (y + dy) as u16 + (line / 2) as u16)
                    )?;
                    let mut last = None;
                    for col in 0..img.width() {
                        if mono {
                            let [r, g, b] = img.get_pixel(col, line).0.map(usize::from);
                            let l = (3 * r + 6 * g + b) / 10;
                            queue!(out, Print([' ', '·', '░', '▒', '▓', '█'][l * 6 / 256]))?;
                            continue;
                        }
                        let fg = color(img.get_pixel(col, line).0);
                        let bg = if line + 1 < img.height() {
                            color(img.get_pixel(col, line + 1).0)
                        } else {
                            C(t.bg)
                        };
                        if last != Some((fg, bg)) {
                            queue!(out, Fg(fg), Bg(bg))?;
                            last = Some((fg, bg))
                        }
                        queue!(out, Print('▀'))?
                    }
                }
                footer = crate::i18n::format!(
                    "  {}   ·   {}   ·   2  dva panely",
                    "  {}   ·   {}   ·   2  two panels",
                    name,
                    size(e.size)
                )
            }
            None => block(
                out,
                x + 1,
                y + 1,
                w - 2,
                t.muted,
                t.bg,
                crate::i18n::text("Načítám…"),
            )?,
        }
    } else {
        block(
            out,
            x + 1,
            y + 1,
            w - 2,
            t.muted,
            t.bg,
            crate::i18n::text("Vyber položku."),
        )?
    }
    block(out, x, y + h - 1, w, t.muted, t.bar, &footer)
}
fn sidebar(
    out: &mut impl Write,
    s: &mut Screen,
    app: &App,
    w: usize,
    h: usize,
    t: Theme,
) -> io::Result<()> {
    let places = app.locations();
    let mut group = "";
    let mut rows = Vec::new();
    let mut selected = 0;
    for (i, place) in places.iter().enumerate() {
        if group != place.group {
            group = place.group;
            rows.push((group, None));
        }
        if app.nav.focus == Some(i) {
            selected = rows.len()
        }
        rows.push((&place.name, Some(i)));
    }
    let top = (selected + 1).saturating_sub(h);
    for y in 1..=h {
        let (name, index) = rows.get(top + y - 1).copied().unwrap_or(("", None));
        if let Some(i) = index {
            let focused = app.nav.focus == Some(i);
            let current =
                app.nav.focus.is_none() && places[i].path == Some(app.pane().path.as_path());
            let (fg, bg, prefix) = if focused {
                (t.bg, t.accent, " ▶ ")
            } else if current {
                (t.accent, t.selected, " › ")
            } else {
                (t.fg, t.side, " · ")
            };
            block(out, 0, y, w - 1, fg, bg, &format!("{prefix}{name}"))?;
            s.hit(0, y, w - 1, Target::Location(i));
        } else {
            block(out, 0, y, w - 1, t.muted, t.side, &format!("  {name}"))?;
        }
        block(out, w - 1, y, 1, t.rule, t.side, "│")?;
    }
    Ok(())
}
fn footer(
    out: &mut impl Write,
    s: &mut Screen,
    a: &App,
    w: usize,
    h: usize,
    t: Theme,
) -> io::Result<()> {
    let info = if !a.status.is_empty() {
        a.status.clone()
    } else {
        crate::i18n::format!(
            " {}   ·   {}   ·   {} řazení   ·   {} zobrazení   ·   {} do lišty",
            " {}   ·   {}   ·   {} sort   ·   {} view   ·   {} sidebar",
            [
                "",
                crate::i18n::text("Jeden panel"),
                crate::i18n::text("Dva panely"),
                crate::i18n::text("Panel a náhled"),
                crate::i18n::text("Čtyři panely")
            ][a.layout],
            if a.pane().grid() {
                crate::i18n::text("Mřížka")
            } else {
                crate::i18n::text("Seznam")
            },
            a.shortcuts.label("Alt+S"),
            a.shortcuts.label("Ctrl+G"),
            a.shortcuts.label("Alt+B")
        )
    };
    block(
        out,
        0,
        h - 3,
        w,
        if a.failed { t.warn } else { t.accent },
        t.side,
        &format!(" {info}"),
    )?;
    let actions = [
        (
            "F2",
            crate::i18n::text("F2 Přejmenovat"),
            crate::i18n::text("F2 Název"),
        ),
        (
            "F3",
            crate::i18n::text("F3 Náhled"),
            crate::i18n::text("F3 Číst"),
        ),
        (
            "F4",
            crate::i18n::text("F4 Soubor"),
            crate::i18n::text("F4 Nový"),
        ),
        (
            "F5",
            crate::i18n::text("F5 Kopírovat"),
            crate::i18n::text("F5 Kopie"),
        ),
        (
            "F6",
            crate::i18n::text("F6 Přesunout"),
            crate::i18n::text("F6 Přesun"),
        ),
        (
            "F7",
            crate::i18n::text("F7 Složka"),
            crate::i18n::text("F7 Složka"),
        ),
        (
            "F8",
            crate::i18n::text("F8 Koš"),
            crate::i18n::text("F8 Koš"),
        ),
        (
            "F9",
            crate::i18n::text("F9 Vrátit"),
            crate::i18n::text("F9 Zpět"),
        ),
        ("Tab", "Tab Panel", "Tab Panel"),
        (
            "Space",
            crate::i18n::text("Mezerník Náhled"),
            crate::i18n::text("Mez Náhled"),
        ),
        (
            "Ctrl+L",
            crate::i18n::text("Ctrl+L Cesta"),
            crate::i18n::text("^L Cesta"),
        ),
        ("Alt+T", "Alt+T Shell", "Alt+T Shell"),
        (
            "Q",
            crate::i18n::text("Q Konec"),
            crate::i18n::text("Q Konec"),
        ),
    ];
    let split = if w >= 111 {
        8
    } else if w >= 86 {
        6
    } else {
        5
    };
    for line in 0..2 {
        let y = h - 2 + line;
        let mut x = 1;
        block(out, 0, y, w, t.muted, t.bar, "")?;
        for &(key, long, short) in if line == 0 {
            &actions[..split]
        } else {
            &actions[split..]
        } {
            if w < 86 && matches!(key, "Space" | "Ctrl+L" | "Alt+T") {
                continue;
            }
            let text = if w >= 86 { long } else { short };
            let current = a.shortcuts.label(key);
            let custom;
            let text = if current != key {
                custom = format!("{} {}", current, text.split_once(' ').unwrap().1);
                &custom
            } else {
                text
            };
            let width = text.width() + 2;
            if x + width > w {
                continue;
            }
            let (fg, bg) = match key {
                "F5" => (t.bg, t.accent),
                "F8" => (t.warn, t.bar),
                _ => (t.fg, t.bar),
            };
            block(out, x, y, width, fg, bg, &format!(" {text}"))?;
            s.hit(x, y, width, Target::Key(key));
            x += width + usize::from(w >= 123);
        }
    }
    Ok(())
}
impl Screen {
    pub fn draw(
        &mut self,
        out: &mut impl Write,
        app: &mut App,
        w: usize,
        h: usize,
    ) -> io::Result<()> {
        self.preview.waiting = false;
        self.hide_date = !app.prefs.date;
        self.hits.clear();
        let t = if app.light { LIGHT } else { DARK };
        if w < 54 || h < 11 {
            for y in 0..h {
                block(
                    out,
                    0,
                    y,
                    w,
                    t.fg,
                    t.bg,
                    if y == 0 {
                        crate::i18n::text(" Zvětši okno na 54 × 11. Q ukončí program.")
                    } else {
                        ""
                    },
                )?;
            }
            queue!(out, ResetColor)?;
            return out.flush();
        }
        if app.options.is_some() {
            self.preferences(out, app, w, h, t)?;
            queue!(out, ResetColor)?;
            return out.flush();
        }
        if app.editor.is_some() {
            self.settings(out, app, w, h, t)?;
            queue!(out, ResetColor)?;
            return out.flush();
        }
        let title = if w >= 86 {
            format!(
                "  {}   {}  ",
                crate::identity::WORDMARK,
                crate::identity::VERSION
            )
        } else {
            format!("  {}  ", crate::identity::WORDMARK)
        };
        let brand = title.len();
        block(out, 0, 0, w, t.muted, t.side, "")?;
        block(out, 0, 0, brand, t.bg, t.accent, &title)?;
        self.hit(0, 0, brand, Target::Key(crate::identity::ABOUT_KEY));
        let palette = app.shortcuts.label("Ctrl+K");
        let text = if w >= 132 {
            crate::i18n::format!(
                "  Hledat soubory a příkazy   {palette}  ",
                "  Search files and commands   {palette}  "
            )
        } else if w >= 106 {
            crate::i18n::format!(
                "  Hledat příkazy   {palette}  ",
                "  Search commands   {palette}  "
            )
        } else {
            crate::i18n::format!("  {palette} Příkazy  ", "  {palette} Commands  ")
        };
        let field = fit(&text, (w - brand - 16).min(text.width()), true);
        let field = field.as_str();
        let left = ((w - field.width()) / 2)
            .max(brand + 1)
            .min(w - field.width() - 16);
        block(out, left, 0, field.width(), t.fg, t.bar, field)?;
        self.hit(left, 0, field.width(), Target::Key("Ctrl+K"));
        let mut end = w;
        for (k, name) in [
            (
                crate::shortcuts::SETTINGS,
                crate::i18n::text(" F11 Nastavení "),
            ),
            (
                "F1",
                &crate::i18n::format!(" {} Pomoc ", " {} Help ", app.shortcuts.label("F1")),
            ),
            (
                "Ctrl+J",
                if app.light {
                    crate::i18n::text(" Tmavý ")
                } else {
                    crate::i18n::text(" Světlý ")
                },
            ),
            (
                "Alt+T",
                &format!(" {} Shell ", app.shortcuts.label("Alt+T")),
            ),
        ] {
            if end < name.width() + left + field.width() + 1 {
                break;
            }
            end -= name.width();
            block(out, end, 0, name.width(), t.accent, t.side, name)?;
            self.hit(end, 0, name.width(), Target::Key(k));
        }
        if let Some(v) = &mut app.view {
            self.hits.clear();
            self.page = h - 3;
            v.offset = v.offset.min(v.lines.len().saturating_sub(self.page));
            if v.file.as_ref().is_some_and(|p| crate::app::image_file(p)) {
                preview(
                    out,
                    self,
                    app,
                    Rect {
                        x: 0,
                        y: 1,
                        w,
                        h: h - 1,
                    },
                    t,
                )?;
            } else {
                block(out, 0, 1, w, t.fg, t.selected, &format!("  {}", v.title))?;
                for i in 0..self.page {
                    let text = v.lines.get(v.offset + i).map(String::as_str).unwrap_or("");
                    block(out, 0, 2 + i, w, t.fg, t.bg, &format!("  {text}"))?;
                }
            }
            block(
                out,
                0,
                h - 1,
                w,
                t.accent,
                t.bar,
                crate::i18n::text("  Esc zpět     ↑ ↓ posun     ← → další soubor"),
            )?;
            self.hit(0, h - 1, w, Target::Key("Esc"));
        } else {
            let height = h - 4;
            let side = if (app.sidebar || app.nav.focus.is_some()) && w >= 106 && h >= 16 {
                (w / 6).clamp(20, 27)
            } else {
                0
            };
            if side > 0 {
                sidebar(out, self, app, side, height, t)?
            }
            let quad = app.layout == 4 && h >= 18;
            let single = app.layout == 1 || app.layout == 4 && !quad;
            let left = if single { w - side } else { (w - side - 1) / 2 };
            if !single {
                for y in 1..=height {
                    block(out, side + left, y, 1, t.rule, t.side, "│")?
                }
            }
            for i in 0..if quad {
                4
            } else if single {
                1
            } else {
                2
            } {
                let (x, width) = if i % 2 == 0 {
                    (side, left)
                } else {
                    (side + left + 1, w - side - left - 1)
                };
                let (y, ph) = if !quad {
                    (1, height)
                } else if i < 2 {
                    (1, height / 2)
                } else {
                    (1 + height / 2, height - height / 2)
                };
                let a = Rect {
                    x,
                    y,
                    w: width,
                    h: ph,
                };
                if app.layout == 3 && i == 1 {
                    preview(out, self, app, a, t)?;
                    continue;
                }
                let n = if single || app.layout == 3 {
                    app.active
                } else {
                    i
                };
                pane(out, self, &mut app.panes[n], n, a, n == app.active, t)?;
            }
            app.columns = self.columns[app.active];
            if app.nav.focus.is_some() && side == 0 {
                let overlay = (w / 2).clamp(26, 38);
                self.hits.retain(|(x, y, _, _)| *y == 0 || *x >= overlay);
                sidebar(out, self, app, overlay, height, t)?;
            }
            if let Some(p) = &app.prompt {
                self.hits.clear();
                let palette = p.action.has_choices();
                let many = p.sources.len() > 1 && p.action != Action::Trash;
                if palette {
                    let choices = app.choices();
                    let extra =
                        usize::from(p.action == Action::OpenWith) + usize::from(p.saved.is_some());
                    let n = (h - 6 - extra).min(9);
                    let start = (app.palette_index + 1).saturating_sub(n);
                    let width = (w - 4).min(72);
                    let x = (w - width) / 2;
                    let top = h - 4 - n - extra;
                    if p.action == Action::OpenWith {
                        let row = h - 3 - extra;
                        if let Some(ext) = &p.extension {
                            let mark = if p.remember { "x" } else { " " };
                            block(
                                out,
                                x,
                                row,
                                width,
                                t.accent,
                                t.bar,
                                &crate::i18n::format!(
                                    " F2  [{mark}] Vždy používat tento program  .{ext}",
                                    " F2  [{mark}] Always use this program  .{ext}"
                                ),
                            )?;
                            self.hit(x, row, width, Target::PromptKey(2));
                        } else {
                            block(
                                out,
                                x,
                                row,
                                width,
                                t.muted,
                                t.bar,
                                crate::i18n::text(" Bez přípony · pouze jednorázově"),
                            )?;
                        }
                        if let Some(name) = &p.saved {
                            block(
                                out,
                                x,
                                row + 1,
                                width,
                                t.fg,
                                t.bar,
                                &crate::i18n::format!(
                                    " F4  Zrušit přiřazení  ·  {name}",
                                    " F4  Remove association  ·  {name}"
                                ),
                            )?;
                            self.hit(x, row + 1, width, Target::PromptKey(4));
                        }
                    }
                    block(
                        out,
                        x,
                        top,
                        width,
                        t.bg,
                        t.accent,
                        &match p.action {
                            Action::OpenWith => crate::i18n::format!(
                                "  Otevřít v…    {}",
                                "  Open with…    {}",
                                label(&p.sources[0])
                            ),
                            Action::Context => crate::i18n::text("  Kontextová nabídka").into(),
                            _ => {
                                crate::i18n::text("  Příkazy a soubory    > příkazy    @ oblíbené")
                                    .into()
                            }
                        },
                    )?;
                    for j in 0..n {
                        let idx = start + j;
                        let on = idx == app.palette_index && !choices.is_empty();
                        let name = choices.get(idx).map(|v| v.0.as_str()).unwrap_or(
                            if choices.is_empty() && j == 0 {
                                crate::i18n::text("Žádná shoda")
                            } else {
                                ""
                            },
                        );
                        block(
                            out,
                            x,
                            top + 1 + j,
                            width,
                            if on { t.accent } else { t.fg },
                            if on { t.selected } else { t.bar },
                            &format!(" {} {name}", if on { "›" } else { " " }),
                        )?;
                        if idx < choices.len() {
                            self.hit(x, top + 1 + j, width, Target::Choice(idx))
                        }
                    }
                }
                let message = if p.action == Action::OpenWith {
                    crate::i18n::text("Hledej aplikaci nebo zadej úplnou cestu k programu")
                        .to_string()
                } else if many || p.from_clip {
                    format!(
                        "{} · {} · {}",
                        if p.action == Action::Copy {
                            crate::i18n::text("Kopírovat")
                        } else {
                            crate::i18n::text("Přesunout")
                        },
                        p.sources.len(),
                        display(&p.dest)
                    )
                } else if p.action == Action::Trash {
                    format!("{}  ·  {}", p.action.label(), p.sources.len())
                } else if matches!(p.action, Action::Copy | Action::Move) {
                    format!("{}   ·   {}", p.action.label(), display(&p.dest))
                } else {
                    p.action.label().to_string()
                };
                block(
                    out,
                    0,
                    h - 3,
                    w,
                    if p.action == Action::Trash {
                        t.warn
                    } else {
                        t.accent
                    },
                    t.side,
                    &format!(" {message}"),
                )?;
                let input = if many {
                    fit(&display(&p.dest), w - 4, true)
                } else {
                    fit(&format!("{}_", p.input), w - 4, true)
                };
                block(out, 0, h - 2, w, t.fg, t.selected, &format!(" > {input}"))?;
                block(
                    out,
                    0,
                    h - 1,
                    w,
                    if app.failed { t.warn } else { t.muted },
                    t.bar,
                    if app.failed {
                        &app.status
                    } else if many {
                        crate::i18n::text(" Enter potvrdit     Esc zrušit")
                    } else {
                        crate::i18n::text(" Enter potvrdit     Ctrl+U vyčistit     Esc zrušit")
                    },
                )?;
            } else {
                footer(out, self, app, w, h, t)?
            }
        }
        queue!(out, ResetColor)?;
        out.flush()
    }
}
#[cfg(test)]
pub fn draw(out: &mut impl Write, app: &mut App, w: usize, h: usize) -> io::Result<()> {
    Screen::default().draw(out, app, w, h)
}
#[test]
fn clipping() {
    assert_eq!(fit("abcdef", 4, true), "…def");
    assert_eq!(fit("🐈🐈🐈", 4, false), "🐈… ");
    assert_eq!(fit("a\nb", 3, false), "a�b");
}

impl Screen {
    fn settings(
        &mut self,
        out: &mut impl Write,
        app: &App,
        w: usize,
        h: usize,
        t: Theme,
    ) -> io::Result<()> {
        let ed = app.editor.as_ref().unwrap();
        let list = ed.entries(&app.shortcuts);
        self.page = h - 6;
        let width = w.min(104);
        let x = (w - width) / 2;
        let key_w = if width < 68 { 16 } else { 20 };
        let second = if width >= 76 { key_w } else { 0 };
        let title_w = width - key_w - second;
        for y in 0..h {
            block(out, 0, y, w, t.fg, t.bg, "")?;
        }
        block(
            out,
            x,
            0,
            width,
            t.bg,
            t.accent,
            crate::i18n::text("  Nastavení   /   Klávesové zkratky"),
        )?;
        block(
            out,
            x + width - 10,
            0,
            10,
            t.bg,
            t.accent,
            crate::i18n::text(" Esc zpět"),
        )?;
        self.hit(x + width - 10, 0, 10, Target::Key("Esc"));
        if ed.browsing() {
            block(
                out,
                x,
                0,
                15,
                t.bg,
                t.accent,
                crate::i18n::text(" Tab Nastavení"),
            )?;
            self.hit(x, 0, 15, Target::Key("Tab"));
        }
        let query = if ed.query.is_empty() {
            crate::i18n::text("Piš název akce nebo zkratku")
        } else {
            &ed.query
        };
        block(
            out,
            x,
            1,
            width,
            t.fg,
            t.bar,
            &crate::i18n::format!("  Hledat   {query}", "  Search   {query}"),
        )?;
        block(
            out,
            x,
            2,
            title_w,
            t.muted,
            t.side,
            &crate::i18n::format!("  Akce   ·   {}", "  Action   ·   {}", list.len()),
        )?;
        block(
            out,
            x + title_w,
            2,
            key_w,
            t.muted,
            t.side,
            crate::i18n::text("Zkratka"),
        )?;
        if second > 0 {
            block(
                out,
                x + title_w + key_w,
                2,
                second,
                t.muted,
                t.side,
                crate::i18n::text("Výchozí"),
            )?;
        }
        let start = ed
            .index
            .saturating_sub(self.page / 2)
            .min(list.len().saturating_sub(self.page));
        if list.is_empty() {
            block(
                out,
                x,
                3,
                width,
                t.muted,
                t.bg,
                crate::i18n::text("  Žádná shoda   ·   Ctrl+U vyčistit"),
            )?;
        }
        for (i, &(name, id)) in list.iter().enumerate().skip(start).take(self.page) {
            let y = 3 + i - start;
            let on = i == ed.index;
            let bg = if on { t.selected } else { t.bg };
            let key = app.shortcuts.label(id);
            let shown = if on && !ed.candidate.is_empty() {
                ed.candidate.as_str()
            } else {
                key
            };
            let fg = if on { t.accent } else { t.fg };
            block(
                out,
                x,
                y,
                title_w,
                fg,
                bg,
                &format!("{} {name}", if on { "›" } else { " " }),
            )?;
            block(
                out,
                x + title_w,
                y,
                key_w,
                if shown != id { t.accent } else { fg },
                bg,
                shown,
            )?;
            if second > 0 {
                block(out, x + title_w + key_w, y, second, t.muted, bg, id)?;
            }
            if ed.browsing() {
                self.hit(x, y, width, Target::Binding(i));
            }
        }
        let hint = if !ed.message.is_empty() {
            ed.message.as_str()
        } else if ed.capture {
            crate::i18n::text("Stiskni novou zkratku")
        } else {
            crate::i18n::text("↑ ↓ vybrat    •    Ctrl+U vyčistit hledání")
        };
        block(
            out,
            x,
            h - 3,
            width,
            if ed.warning { t.warn } else { t.accent },
            t.side,
            &format!(" {hint}"),
        )?;
        if ed.capture && !ed.message.is_empty() {
            block(
                out,
                x,
                h - 2,
                width,
                t.fg,
                t.bar,
                crate::i18n::text(" Stiskni novou zkratku"),
            )?;
        }
        let buttons: &[(&str, &str, usize)] = if ed.confirming() {
            &[
                ("Enter", crate::i18n::text("Enter Potvrdit"), 0),
                ("Esc", crate::i18n::text("Esc Zrušit"), 0),
            ]
        } else if ed.capture {
            &[("Esc", crate::i18n::text("Esc Zrušit"), 1)]
        } else {
            &[
                ("Enter", crate::i18n::text("Enter Změnit"), 0),
                ("Delete", crate::i18n::text("Del Odebrat"), 0),
                ("F2", crate::i18n::text("F2 Výchozí"), 0),
                ("F9", crate::i18n::text("F9 Obnovit vše"), 1),
                ("Esc", crate::i18n::text("Esc Zavřít"), 1),
            ]
        };
        let mut offsets = [x, x];
        for &(key, name, line) in buttons {
            let span = name.width() + 3;
            let y = h - 2 + line;
            block(
                out,
                offsets[line],
                y,
                span,
                t.fg,
                t.bar,
                &format!(" {name}"),
            )?;
            self.hit(offsets[line], y, span, Target::Key(key));
            offsets[line] += span;
        }
        Ok(())
    }
}

impl Screen {
    fn preferences(
        &mut self,
        out: &mut impl Write,
        app: &App,
        w: usize,
        h: usize,
        t: Theme,
    ) -> io::Result<()> {
        use crate::preferences::SECTIONS;
        let panel = app.options.as_ref().unwrap();
        let rows = app.pref_rows();
        let width = w.min(104);
        let x = (w - width) / 2;
        for y in 0..h {
            block(out, 0, y, w, t.fg, t.bg, "")?;
        }
        block(
            out,
            x,
            0,
            width,
            t.bg,
            t.accent,
            crate::i18n::text("  Nastavení"),
        )?;
        block(
            out,
            x + width - 24,
            0,
            24,
            t.bg,
            t.accent,
            crate::i18n::text(" Tab  Klávesové zkratky"),
        )?;
        self.hit(x + width - 24, 0, 24, Target::Key("Tab"));
        block(
            out,
            x,
            1,
            width,
            t.accent,
            t.bar,
            &format!(
                "  ←    {}   ·   {} / {}",
                crate::i18n::text(SECTIONS[panel.section]),
                panel.section + 1,
                SECTIONS.len()
            ),
        )?;
        block(
            out,
            x + width - 13,
            1,
            13,
            t.accent,
            t.bar,
            crate::i18n::text("  Další   →"),
        )?;
        self.hit(x, 1, 6, Target::Key("Left"));
        self.hit(x + width - 13, 1, 13, Target::Key("Right"));
        self.page = h - 6;
        let start = panel
            .index
            .saturating_sub(self.page / 2)
            .min(rows.len().saturating_sub(self.page));
        let split = width * 55 / 100;
        for (i, row) in rows.iter().enumerate().skip(start).take(self.page) {
            let on = i == panel.index;
            let y = 3 + i - start;
            let bg = if on { t.selected } else { t.bg };
            block(
                out,
                x,
                y,
                split,
                if on { t.accent } else { t.fg },
                bg,
                &format!("{} {}", if on { "›" } else { " " }, row.name),
            )?;
            block(out, x + split, y, width - split, t.accent, bg, &row.value)?;
            if panel.confirm.is_none() {
                self.hit(x, y, width, Target::Setting(i))
            }
        }
        let hint = if let Some(text) = &panel.confirm {
            text
        } else if !panel.message.is_empty() {
            &panel.message
        } else {
            &rows[panel.index].hint
        };
        let lines = clean(hint).chars().collect::<Vec<_>>();
        let mut offset = 0;
        for y in h - 3..h - 1 {
            let end = (offset + width - 2).min(lines.len());
            block(
                out,
                x,
                y,
                width,
                if panel.failed || panel.confirm.is_some() {
                    t.warn
                } else {
                    t.muted
                },
                t.side,
                &format!(" {}", lines[offset..end].iter().collect::<String>()),
            )?;
            offset = end;
        }
        let confirm = panel.confirm.is_some();
        block(
            out,
            x,
            h - 1,
            width,
            t.fg,
            t.bar,
            if confirm {
                crate::i18n::text(" Enter Potvrdit     Esc Zrušit")
            } else {
                crate::i18n::text(" Enter Změnit      Esc Zavřít     ← → Sekce")
            },
        )?;
        self.hit(x, h - 1, 16, Target::Key("Enter"));
        self.hit(x + 17, h - 1, 15, Target::Key("Esc"));
        Ok(())
    }
}
