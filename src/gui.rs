use crate::{
    app::{image_file, Action, App},
    files::{self, Kind},
    icons::glyph,
    photos::Photos,
    shell::Shell,
    ui::{clean, size},
};
use crossterm::event::{KeyCode as K, KeyEvent, KeyModifiers};
use eframe::egui::{
    self as eg, pos2, vec2, Align2, Color32 as C, Context, FontId, Key, Rect, RichText, Sense,
    Stroke, Ui,
};
use std::{
    io,
    path::{Path, PathBuf},
    time::Duration,
};

fn logo() -> eg::IconData {
    let image = image::load_from_memory(include_bytes!("../assets/nexus-fm-256.png"))
        .expect(crate::i18n::text(
            "Přibalená ikona Nexus FM musí být platný PNG",
        ))
        .into_rgba8();
    eg::IconData {
        width: image.width(),
        height: image.height(),
        rgba: image.into_raw(),
    }
}
pub fn run(app: App) -> io::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: eg::ViewportBuilder::default()
            .with_icon(logo())
            .with_app_id("nexus-fm")
            .with_inner_size([1410., 868.])
            .with_min_inner_size([840., 510.]),
        ..Default::default()
    };
    eframe::run_native(
        crate::identity::NAME,
        opts,
        Box::new(move |cc| {
            configure(&cc.egui_ctx);
            Ok(Box::new(Desktop::new(app)))
        }),
    )
    .map_err(|e| {
        files::error(&crate::i18n::format!(
            "Okno nelze otevřít. Zkus --tui. {e}",
            "Cannot open the window. Try --tui. {e}"
        ))
    })
}
fn configure(ctx: &Context) {
    let mut fonts = eg::FontDefinitions::default();
    fonts.font_data.insert(
        "lucide".into(),
        eg::FontData::from_static(include_bytes!("../assets/lucide.ttf")).into(),
    );
    fonts
        .families
        .insert(eg::FontFamily::Name("icons".into()), vec!["lucide".into()]);
    ctx.set_fonts(fonts);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = vec2(8., 8.);
        s.spacing.button_padding = vec2(14., 8.);
        s.text_styles
            .insert(eg::TextStyle::Body, FontId::proportional(15.));
    });
}
fn rgb(h: u32) -> C {
    C::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
}
#[derive(Clone, Copy)]
struct Theme {
    bg: C,
    bar: C,
    side: C,
    field: C,
    line: C,
    ink: C,
    muted: C,
    mint: C,
    sel: C,
    red: C,
    active: C,
}
fn theme(light: bool) -> Theme {
    let c = |a, b| rgb(if light { b } else { a });
    Theme {
        bg: c(0x15171d, 0xffffff),
        bar: c(0x191c23, 0xf8f9fb),
        side: c(0x111319, 0xf4f6f9),
        field: c(0x242832, 0xe9edf4),
        line: c(0x2d313c, 0xdce3ec),
        ink: c(0xf1f3f8, 0x172030),
        muted: c(0xa6afc0, 0x55647a),
        mint: c(0x61e5c3, 0x007762),
        sel: c(0x193b38, 0xd9f6ee),
        red: c(0xff9ca4, 0xc33b47),
        active: c(0x393e4a, 0xffffff),
    }
}
fn path_text(p: &Path) -> String {
    let s = p.to_string_lossy();
    if let Some(unc) = s.strip_prefix(r"\\?\UNC\") {
        return clean(&format!(r"\\{unc}"));
    }
    clean(s.strip_prefix(r"\\?\").unwrap_or(&s))
}
fn title(p: &Path) -> String {
    p.file_name()
        .map(|n| clean(&n.to_string_lossy()))
        .unwrap_or_else(|| path_text(p))
}
fn r(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w.max(0.), h.max(0.)))
}
fn fill(ui: &Ui, a: Rect, n: f32, c: C) {
    ui.painter().rect_filled(a, n, c);
}
fn edge(ui: &Ui, a: Rect, n: f32, c: C) {
    ui.painter()
        .rect_stroke(a, n, Stroke::new(1.5_f32, c), eg::StrokeKind::Inside);
}
fn txt(ui: &Ui, a: Rect, t: &str, pt: f32, c: C, align: Align2) {
    if a.width() < 2. {
        return;
    }
    let x = if align == L {
        a.left()
    } else if align == R {
        a.right()
    } else {
        a.center().x
    };
    ui.painter()
        .with_clip_rect(a.intersect(ui.clip_rect()))
        .text(pos2(x, a.center().y), align, t, FontId::proportional(pt), c);
}
const L: Align2 = Align2::LEFT_CENTER;
const R: Align2 = Align2::RIGHT_CENTER;
const MID: Align2 = Align2::CENTER_CENTER;
fn ic(ui: &Ui, a: Rect, t: &str, pt: f32, c: C) {
    ui.painter().text(
        a.center(),
        MID,
        glyph(t),
        FontId::new(pt, eg::FontFamily::Name("icons".into())),
        c,
    );
}
fn hit(ui: &mut Ui, a: Rect, hint: &str) -> eg::Response {
    let resp = ui
        .interact(
            a,
            ui.id().with((a.min.x as i32, a.min.y as i32, hint)),
            Sense::click(),
        )
        .on_hover_cursor(eg::CursorIcon::PointingHand);
    if !hint.is_empty() {
        resp.on_hover_text(hint)
    } else {
        resp
    }
}
fn btn(ui: &mut Ui, a: Rect, name: &str, hint: &str, c: C) -> bool {
    let resp = hit(ui, a, hint);
    if resp.hovered() {
        fill(ui, a, 6., c.gamma_multiply(0.14))
    }
    ic(ui, a, name, 17., c);
    resp.clicked()
}
fn file_icon(ui: &Ui, a: Rect, kind: Kind, name: &str, t: Theme) {
    let p = a.center();
    let (x, y) = (p.x, p.y);
    let f = a.width() / 24.;
    if kind == Kind::Dir {
        fill(
            ui,
            r(x - 11. * f, y - 9. * f, 10. * f, 7. * f),
            2.,
            rgb(0x658cf5),
        );
        fill(
            ui,
            r(x - 11. * f, y - 6. * f, 22. * f, 14. * f),
            2.,
            rgb(0x5577db),
        );
        fill(
            ui,
            r(x - 9. * f, y - 5. * f, 18. * f, 8. * f),
            1.,
            rgb(0xe4edff),
        );
        fill(
            ui,
            r(x - 11. * f, y - 3.5 * f, 22. * f, 12. * f),
            2.,
            rgb(0x82a7ff),
        );
        return;
    }
    let (icon, color) = match kind {
        Kind::Parent => ("arrow-up", t.muted),
        Kind::Link => ("link", t.muted),
        _ => match name
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str()
        {
            "png" | "gif" | "jpeg" | "jpg" | "webp" => ("file-image", rgb(0x9f87ec)),
            "pdf" => ("file-text", rgb(0xee656c)),
            "zip" | "tar" | "7z" | "gz" => ("archive", rgb(0xd79c50)),
            "xlsx" | "csv" | "ods" => ("file-spreadsheet", rgb(0x37b68b)),
            "pptx" | "odp" => ("presentation", rgb(0xf18a56)),
            "rs" | "toml" | "html" | "py" | "js" | "json" => ("file-code", t.mint),
            _ => ("file-text", rgb(0x719bee)),
        },
    };
    ic(ui, a, icon, 20. * f, color)
}
fn paint_image(ui: &Ui, area: Rect, tex: &eg::TextureHandle, crop: bool) {
    let sz = tex.size_vec2();
    let f = area.size() / sz;
    let (dest, uv) = if crop {
        let uv = f / f.x.max(f.y);
        (area, Rect::from_center_size(pos2(0.5, 0.5), uv))
    } else {
        (
            Rect::from_center_size(area.center(), sz * f.x.min(f.y)),
            r(0., 0., 1., 1.),
        )
    };
    eg::Image::new(tex)
        .corner_radius(8.)
        .uv(uv)
        .paint_at(ui, dest)
}
enum Cmd {
    Run(&'static str),
    Location(usize),
    Tab(usize),
    Close(usize),
    NewTab(PathBuf),
    Sort(u8),
    Select(usize, bool, bool, bool),
    Drag(usize),
    Menu(usize),
    Zoom(f32),
    At(usize, Box<Cmd>),
}
use Cmd::*;
struct Desktop {
    app: App,
    logo: Option<eg::TextureHandle>,
    photos: Photos,
    reveal: [bool; 4],
    offset: [f32; 4],
    rows: usize,
    grid_cols: usize,
    focus: bool,
    drag: Option<(usize, usize)>,
    zoom: f32,
    term: Option<Shell>,
    typing: bool,
    panel_menu: bool,
    paste_seen: bool,
    reset_view: bool,
    quick: Option<(
        PathBuf,
        Option<std::time::SystemTime>,
        String,
        crate::i18n::Language,
    )>,
}
fn shortcut(ctx: &Context) -> Option<String> {
    ctx.input(|i| {
        i.events.iter().find_map(|e| match e {
            eg::Event::Key {
                key: Key::V,
                modifiers,
                pressed: false,
                ..
            } if modifiers.ctrl => Some("Ctrl+V".into()),
            eg::Event::Copy => Some("Ctrl+C".into()),
            eg::Event::Cut => Some("Ctrl+X".into()),
            eg::Event::Paste(_) => Some("Ctrl+V".into()),
            eg::Event::Key {
                key,
                modifiers: m,
                pressed: true,
                repeat,
                ..
            } => {
                if *repeat
                    && !matches!(
                        key,
                        Key::ArrowUp | Key::ArrowDown | Key::PageUp | Key::PageDown
                    )
                {
                    return None;
                }
                let s = match key {
                    Key::Escape => "Esc",
                    Key::Slash => "/",
                    Key::Questionmark => return Some("?".into()),
                    k => k.name(),
                };
                Some(format!(
                    "{}{}{}{}",
                    if m.ctrl { "Ctrl+" } else { "" },
                    if m.alt { "Alt+" } else { "" },
                    if m.shift && s != "/" { "Shift+" } else { "" },
                    s
                ))
            }
            _ => None,
        })
    })
}
impl Desktop {
    fn new(mut app: App) -> Self {
        app.visual = true;
        if !app.failed {
            app.status.clear();
        }
        if !app.restored {
            for p in &mut app.panes {
                let grid = app.prefs.grid(true, p);
                p.tabs[p.tab].grid = grid;
            }
        }
        Self {
            app,
            logo: None,
            photos: Photos::new(),
            reveal: [true; 4],
            offset: [0.; 4],
            rows: 10,
            grid_cols: 1,
            focus: true,
            drag: None,
            zoom: 1.,
            term: None,
            typing: false,
            panel_menu: false,
            paste_seen: false,
            reset_view: true,
            quick: None,
        }
    }
    fn run_cmd(&mut self, cmd: Cmd) -> io::Result<()> {
        let a = self.app.active;
        let p = &mut self.app.panes[a];
        self.app.failed = false;
        self.app.status.clear();
        match cmd {
            At(i, cmd) => {
                self.app.active = i;
                return self.run_cmd(*cmd);
            }
            Location(i) => self.app.open_location(i)?,
            Tab(i) => p.switch(i)?,
            Close(i) => p.close(i)?,
            NewTab(path) => {
                p.new_tab(&path)?;
                p.tabs[p.tab].grid = self.app.prefs.grid(true, p);
            }
            Sort(n) => {
                p.sort = n;
                self.app.refresh(None)
            }
            Select(i, toggle, range, open) => {
                p.mark(i, toggle, range);
                if open {
                    self.app.command("Enter", self.rows)?
                }
            }
            Drag(i) => {
                if !p.marked.contains(&i) {
                    p.mark(i, false, false)
                }
                self.drag = Some((a, i))
            }
            Menu(i) => {
                if !p.marked.contains(&i) {
                    p.mark(i, false, false)
                } else {
                    p.index = i
                }
            }
            Zoom(z) => self.zoom = (self.zoom + z).clamp(0.65, 1.8),
            Run(k) => self.app.command(k, self.rows)?,
        }
        Ok(())
    }
    fn sidebar(&self, ui: &mut Ui, t: Theme, area: Rect) -> Option<Cmd> {
        let mut cmd = None;
        fill(ui, area, 0., t.side);
        fill(
            ui,
            r(area.right() - 1., area.top(), 1., area.height()),
            0.,
            t.line,
        );
        let w = area.width();
        ui.scope_builder(
            eg::UiBuilder::new()
                .max_rect(area.shrink2(vec2(1., 4.)))
                .id_salt("sidebar"),
            |ui| {
                eg::ScrollArea::vertical().id_salt("nav").show(ui, |ui| {
                    let mut y = ui.cursor().min.y + 7.;
                    let mut group = "";
                    for (i, dest) in self.app.locations().iter().enumerate() {
                        if dest.group != group {
                            group = dest.group;
                            txt(ui, r(22., y, w - 38., 36.), group, 11.5, t.muted, L);
                            y += 39.;
                        }
                        let height = if dest.space.is_some() { 68. } else { 36. };
                        let a = r(10., y, w - 21., height);
                        let name = clean(&dest.name);
                        let hint = dest.path.map(path_text).unwrap_or_else(|| name.clone());
                        let resp = hit(ui, a, &hint);
                        let focused = self.app.nav.focus == Some(i);
                        let selected = focused
                            || (self.app.nav.focus.is_none()
                                && dest.path.is_some_and(|p| p == self.app.pane().path));
                        if selected || resp.hovered() {
                            fill(ui, a, 7., if selected { t.sel } else { t.field })
                        }
                        if focused {
                            fill(ui, r(a.left(), y + 4., 3., height - 8.), 1., t.mint);
                            ui.scroll_to_rect(a, None);
                        }
                        ic(
                            ui,
                            r(21., y, 22., 35.),
                            dest.icon,
                            17.,
                            if selected { t.mint } else { t.muted },
                        );
                        txt(
                            ui,
                            r(54., y, w - 72., 35.),
                            &name,
                            15.,
                            if selected { t.mint } else { t.ink },
                            L,
                        );
                        if let Some((free, total)) = dest.space {
                            fill(ui, r(54., y + 35., w - 76., 5.), 3., t.line);
                            fill(
                                ui,
                                r(
                                    54.,
                                    y + 35.,
                                    (w - 76.)
                                        * (1. - free as f32 / total.max(1) as f32).clamp(0., 1.),
                                    5.,
                                ),
                                3.,
                                t.mint,
                            );
                            txt(
                                ui,
                                r(54., y + 44., w - 60., 22.),
                                &crate::i18n::format!("Volno  {}", "Free  {}", size(free)),
                                12.,
                                t.muted,
                                L,
                            );
                        }
                        if resp.clicked() {
                            cmd = Some(Location(i))
                        }
                        y += height + 3.;
                    }
                    ui.set_height(y - ui.cursor().min.y + 12.);
                });
            },
        );
        cmd
    }
    fn pane(&mut self, ui: &mut Ui, a: Rect, side: usize, t: Theme) -> Option<Cmd> {
        let p = &self.app.panes[side];
        let on = side == self.app.active;
        let mut cmd = None;
        let (x, y, w, h) = (a.left(), a.top(), a.width(), a.height());
        let end = a.right();
        let compact = h < 350.;
        let tabh = if compact { 32. } else { 46. };
        let navh = if compact { 34. } else { 51. };
        let has_date = self.app.prefs.date && w >= 490.;
        fill(ui, a, 0., t.bg);
        fill(ui, r(x, y, w, tabh), 0., t.side);
        let shown = (((w - 47.) / 130.) as usize).max(1).min(p.tabs.len());
        let first = (p.tab + 1).saturating_sub(shown);
        let tw = ((w - 48.) / shown as f32).min(168.);
        for n in 0..shown {
            let j = n + first;
            let left = x + 6. + tw * n as f32;
            let area = r(left, y + 4., tw - 2., tabh - 4.);
            let open = p.tab == j;
            if open {
                fill(ui, area, 6., t.bg);
                if on {
                    fill(ui, r(left + 5., y + 4., tw - 12., 2.5), 1., t.mint)
                }
            }
            let label = title(&p.tabs[j].path);
            let resp = hit(
                ui,
                r(left, y + 5., tw - 32., tabh - 6.),
                &path_text(&p.tabs[j].path),
            );
            if resp.clicked() {
                cmd = Some(Tab(j))
            }
            let cy = area.center().y;
            if p.tabs[j].grid {
                ic(ui, r(left + 8., cy - 10., 20., 20.), "images", 17., t.mint)
            } else {
                file_icon(ui, r(left + 8., cy - 9., 18., 18.), Kind::Dir, "", t)
            }
            txt(
                ui,
                r(left + 34., cy - 13., tw - 62., 26.),
                &label,
                14.5,
                if open { t.ink } else { t.muted },
                L,
            );
            if p.tabs.len() > 1
                && (btn(
                    ui,
                    r(left + tw - 29., cy - 12., 24., 24.),
                    "x",
                    crate::i18n::text("Zavřít záložku"),
                    t.muted,
                ) || resp.middle_clicked())
            {
                cmd = Some(Close(j))
            }
        }
        if btn(
            ui,
            r(x + 8. + tw * shown as f32, y + 4., 30., tabh - 5.),
            "plus",
            &crate::i18n::format!(
                "Nová záložka  {}",
                "New tab  {}",
                self.app.shortcuts.label("Ctrl+T")
            ),
            t.muted,
        ) {
            cmd = Some(Run("Ctrl+T"))
        }
        let cy = y + tabh + navh / 2.;
        if btn(
            ui,
            r(x + 6., cy - 15., 30., 30.),
            "arrow-up",
            crate::i18n::text("O úroveň výš"),
            t.ink,
        ) {
            cmd = Some(Run("Backspace"))
        }
        let path = path_text(&p.path);
        let address = r(x + 40., cy - 16., w - 155., 32.);
        let resp = hit(
            ui,
            address,
            &crate::i18n::format!(
                "{path}\nZadat cestu · {}",
                "{path}\nEnter path · {}",
                self.app.shortcuts.label("Ctrl+L")
            ),
        );
        let label = if let Some(parent) = p.path.parent() {
            format!("{}  /  {}", title(parent), title(&p.path))
        } else {
            path
        };
        let len = ui
            .painter()
            .layout_no_wrap(label.clone(), FontId::proportional(14.), t.ink)
            .size()
            .x;
        txt(
            ui,
            address,
            &label,
            14.,
            if resp.hovered() { t.mint } else { t.ink },
            if len > address.width() { R } else { L },
        );
        if resp.clicked() {
            cmd = Some(Run("Ctrl+L"))
        }
        let fav = self.app.bookmarks.contains(&p.path);
        if btn(
            ui,
            r(end - 112., cy - 14., 28., 28.),
            "star",
            &crate::i18n::format!(
                "Přepnout oblíbené  {}",
                "Toggle favorite  {}",
                self.app.shortcuts.label("Ctrl+D")
            ),
            if fav { rgb(0xe4ac48) } else { t.muted },
        ) {
            cmd = Some(Run("Ctrl+D"))
        }
        let grid = p.grid();
        fill(ui, r(end - 78., cy - 15., 68., 30.), 7., t.field);
        fill(
            ui,
            r(end - 76. + if grid { 32. } else { 0. }, cy - 13., 32., 26.),
            5.,
            t.active,
        );
        let list_click = btn(
            ui,
            r(end - 76., cy - 13., 32., 26.),
            "list",
            crate::i18n::text("Seznam"),
            if !grid { t.ink } else { t.muted },
        );
        let grid_click = btn(
            ui,
            r(end - 44., cy - 13., 32., 26.),
            "layout-grid",
            crate::i18n::text("Mřížka"),
            if grid { t.ink } else { t.muted },
        );
        if (list_click && grid) || (grid_click && !grid) {
            cmd = Some(Run("Ctrl+G"))
        }
        let head = y + tabh + navh;
        let barh = if compact { 0. } else { 35. };
        let footer = if compact { 26. } else { 39. };
        fill(ui, r(x, head, w, 1.), 0., t.line);
        let sizex = if has_date { end - 214. } else { end - 101. };
        if !compact {
            for (n, title, left, width) in [
                (0, crate::i18n::text("Název"), x + 16., 91.),
                (1, crate::i18n::text("Velikost"), sizex, 87.),
                (2, crate::i18n::text("Změněno"), end - 112., 107.),
            ] {
                if (n > 0 && grid) || (n == 2 && !has_date) {
                    continue;
                }
                let b = r(left, head, width, barh);
                if hit(ui, b, crate::i18n::text("Řadit")).clicked() {
                    cmd = Some(Sort(n))
                }
                txt(ui, b, title, 13., t.muted, L);
                if n == p.sort {
                    ic(
                        ui,
                        r(left + if n == 0 { 48. } else { 63. }, head, 16., barh),
                        if n == 0 { "arrow-up" } else { "arrow-down" },
                        13.,
                        t.muted,
                    )
                }
            }
            if grid
                && btn(
                    ui,
                    r(end - 41., head + 2., 30., 30.),
                    "arrow-up-down",
                    crate::i18n::text("Řazení podle názvu, velikosti nebo data"),
                    t.muted,
                )
            {
                cmd = Some(Sort((p.sort + 1) % 3))
            }
        }
        let body = r(
            x + 5.,
            head + barh + 1.,
            w - 10.,
            h - tabh - navh - barh - footer - 2.,
        );
        let cols = if grid {
            ((body.width() / (163. * self.zoom)) as usize).clamp(1, 8)
        } else {
            1
        };
        let cell = (body.width() - 10.) / cols as f32;
        let row = if grid {
            (cell * 0.68 + 38.).min(280.)
        } else if compact || self.app.prefs.compact {
            30.
        } else {
            38.
        };
        let skip = usize::from(grid && p.items.len() > 1 && p.items[0].kind == Kind::Parent);
        if on {
            self.grid_cols = cols;
            self.rows = (body.height() / row).max(1.) as usize * cols
        }
        let mut scroll = eg::ScrollArea::vertical()
            .id_salt(("list", side))
            .auto_shrink([false, false])
            .drag_to_scroll(false);
        if self.reveal[side] {
            let top = (p.index.saturating_sub(skip) / cols) as f32 * row;
            let off = self.offset[side].min(top).max(top + row - body.height());
            scroll = scroll.vertical_scroll_offset(off.max(0.));
            self.reveal[side] = false;
        }
        let count = p.items.len();
        let offset = ui
            .scope_builder(
                eg::UiBuilder::new().max_rect(body).id_salt(("pane", side)),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 0.;
                    scroll
                        .show_rows(ui, row, (count - skip).div_ceil(cols), |ui, range| {
                            for n in range {
                                let band = ui.allocate_space(vec2(body.width() - 10., row)).1;
                                for col in 0..cols {
                                    let i = n * cols + col + skip;
                                    if i >= count {
                                        break;
                                    }
                                    let e = &p.items[i];
                                    let name = clean(&e.name.to_string_lossy());
                                    let path = p.path.join(&e.name);
                                    let area =
                                        r(band.left() + cell * col as f32, band.top(), cell, row)
                                            .shrink2(vec2(2., 1.));
                                    let resp = ui.interact(
                                        area,
                                        ui.id().with(("row", side, i)),
                                        Sense::click_and_drag(),
                                    );
                                    let marked = p.marked.contains(&i);
                                    let cur = i == p.index && on;
                                    let highlight = marked || cur && p.marked.is_empty();
                                    if highlight || resp.hovered() {
                                        fill(ui, area, 7., if highlight { t.sel } else { t.field });
                                    }
                                    if cur && !p.marked.is_empty() {
                                        edge(ui, area, 7., t.mint)
                                    }
                                    let color = if highlight {
                                        t.mint
                                    } else if e.hidden {
                                        t.muted
                                    } else {
                                        t.ink
                                    };
                                    let photo = if e.kind == Kind::File && image_file(&path) {
                                        self.photos.get(ui.ctx(), path.clone(), e.modified, false)
                                    } else {
                                        None
                                    };
                                    if grid {
                                        let tile = r(
                                            area.left() + 7.,
                                            area.top() + 6.,
                                            area.width() - 14.,
                                            row - 39.,
                                        );
                                        if let Some(texture) = photo {
                                            paint_image(ui, tile, &texture, true)
                                        } else {
                                            file_icon(
                                                ui,
                                                Rect::from_center_size(
                                                    tile.center(),
                                                    vec2(54., 54.),
                                                ),
                                                e.kind,
                                                &name,
                                                t,
                                            )
                                        }
                                        if marked {
                                            fill(
                                                ui,
                                                r(tile.left() + 6., tile.top() + 6., 21., 21.),
                                                6.,
                                                rgb(0x61e5c3),
                                            );
                                            ic(
                                                ui,
                                                r(tile.left() + 6., tile.top() + 6., 21., 21.),
                                                "check",
                                                16.,
                                                rgb(0x153831),
                                            )
                                        }
                                        txt(
                                            ui,
                                            r(
                                                area.left() + 6.,
                                                area.bottom() - 29.,
                                                area.width() - 12.,
                                                25.,
                                            ),
                                            &name,
                                            self.app.prefs.font as f32 - 1.,
                                            color,
                                            MID,
                                        );
                                    } else {
                                        let cy = area.center().y;
                                        let ico = r(area.left() + 8., cy - 11., 22., 22.);
                                        if marked {
                                            ic(ui, ico, "circle-check", 19., t.mint)
                                        } else if let Some(texture) = photo {
                                            paint_image(ui, ico.expand(2.), &texture, true)
                                        } else {
                                            file_icon(ui, ico, e.kind, &name, t)
                                        }
                                        let label =
                                            if e.kind == Kind::Parent { ".." } else { &name };
                                        txt(
                                            ui,
                                            r(
                                                area.left() + 40.,
                                                area.top(),
                                                sizex - area.left() - 48.,
                                                area.height(),
                                            ),
                                            label,
                                            self.app.prefs.font as f32,
                                            color,
                                            L,
                                        );
                                        let tag = if e.kind == Kind::File {
                                            size(e.size)
                                        } else {
                                            "—".into()
                                        };
                                        txt(
                                            ui,
                                            r(sizex - 4., area.top(), 77., area.height()),
                                            &tag,
                                            13.,
                                            t.muted,
                                            R,
                                        );
                                        if has_date {
                                            let date = e
                                                .modified
                                                .map(|m| {
                                                    chrono::DateTime::<chrono::Local>::from(m)
                                                        .format("%d. %m. %Y")
                                                        .to_string()
                                                })
                                                .unwrap_or_default();
                                            txt(
                                                ui,
                                                r(end - 112., area.top(), 98., area.height()),
                                                &date,
                                                13.,
                                                t.muted,
                                                L,
                                            );
                                        }
                                    }
                                    if resp.clicked() {
                                        let m = ui.input(|s| s.modifiers);
                                        cmd = Some(Select(
                                            i,
                                            m.ctrl,
                                            m.shift,
                                            resp.double_clicked() && !m.ctrl && !m.shift,
                                        ))
                                    }
                                    if resp.middle_clicked()
                                        && matches!(e.kind, Kind::Dir | Kind::Parent)
                                    {
                                        cmd = Some(NewTab(path))
                                    }
                                    if resp.secondary_clicked() {
                                        cmd = Some(Menu(i))
                                    }
                                    resp.context_menu(|ui| {
                                        for &(label, k) in crate::app::CONTEXT_MENU {
                                            let enabled = k != crate::app::OPEN_WITH_KEY
                                                || matches!(e.kind, Kind::File | Kind::Link);
                                            let button = eg::Button::new(label).shortcut_text(
                                                match self.app.shortcuts.label(k) {
                                                    "Space" => crate::i18n::text("Mezerník"),
                                                    other => other,
                                                },
                                            );
                                            if ui.add_enabled(enabled, button).clicked() {
                                                cmd = Some(Run(k));
                                                ui.close_menu()
                                            }
                                        }
                                    });
                                    if resp.drag_started() && e.kind != Kind::Parent {
                                        cmd = Some(Drag(i))
                                    }
                                    resp.on_hover_text(name);
                                }
                            }
                        })
                        .state
                        .offset
                        .y
                },
            )
            .inner;
        self.offset[side] = offset;
        let by = a.bottom() - footer;
        fill(ui, r(x, by, w, 1.), 0., t.line);
        let total = count - usize::from(p.items.first().is_some_and(|e| e.kind == Kind::Parent));
        let msg = if p.marked.is_empty() {
            crate::i18n::format!("Položky   {total}", "Items   {total}")
        } else {
            let bytes = p
                .marked
                .iter()
                .map(|&i| p.items[i].size)
                .fold(0_u64, u64::saturating_add);
            crate::i18n::format!(
                "Vybráno {} z {total}   ·   {}",
                "Selected {} of {total}   ·   {}",
                p.marked.len(),
                size(bytes)
            )
        };
        txt(
            ui,
            r(x + 15., by, w - 96., footer),
            &msg,
            13.,
            if on { t.mint } else { t.muted },
            L,
        );
        if grid {
            if btn(
                ui,
                r(end - 73., by, 30., footer),
                "minus",
                crate::i18n::text("Zmenšit"),
                t.muted,
            ) {
                cmd = Some(Zoom(-0.15))
            }
            if btn(
                ui,
                r(end - 40., by, 30., footer),
                "plus",
                crate::i18n::text("Zvětšit"),
                t.muted,
            ) {
                cmd = Some(Zoom(0.15))
            }
        }
        if self.drag.is_some_and(|(s, _)| s ^ 1 == side)
            && ui.input(|i| i.pointer.hover_pos().is_some_and(|p| a.contains(p)))
        {
            edge(ui, a.shrink(2.), 4., t.mint)
        }
        cmd.map(|c| At(side, Box::new(c)))
    }
    fn terminal(&mut self, ui: &mut Ui, a: Rect, t: Theme) -> Option<Cmd> {
        let x = a.left();
        let y = a.top();
        let w = a.width();
        let mut cmd = None;
        let term_hint = crate::i18n::format!(
            "Terminál   ·   {} skrýt",
            "Terminal   ·   {} hide",
            self.app.shortcuts.label("Alt+T")
        );
        fill(ui, a, 0., t.side);
        fill(ui, r(x, y, w, 34.), 0., t.bar);
        ic(ui, r(x + 15., y, 24., 34.), "square-terminal", 18., t.mint);
        txt(
            ui,
            r(x + 46., y, w - 145., 34.),
            if self.typing {
                &term_hint
            } else {
                crate::i18n::text("Terminál   ·   kliknutím aktivovat")
            },
            14.,
            t.ink,
            L,
        );
        if btn(
            ui,
            r(a.right() - 39., y, 33., 33.),
            "minus",
            &crate::i18n::format!("Skrýt  {}", "Hide  {}", self.app.shortcuts.label("Alt+T")),
            t.muted,
        ) {
            cmd = Some(Run("Alt+T"))
        }
        if self.term.is_none() {
            match Shell::start(
                &self.app.pane().path,
                ui.ctx().clone(),
                self.app.prefs.shell_name(),
            ) {
                Ok(t) => {
                    self.term = Some(t);
                    self.typing = true
                }
                Err(e) => {
                    self.app.fail(e);
                    self.app.shell = false;
                    return None;
                }
            }
        }
        let term = self.term.as_mut().unwrap();
        let area = r(x + 13., y + 36., w - 26., a.height() - 39.);
        let font = FontId::monospace(14.);
        let cw = ui.fonts(|f| f.glyph_width(&font, 'M'));
        let rows = (area.height() / 18.).max(2.) as u16;
        let cols = (area.width() / cw).max(10.) as u16;
        term.resize(rows, cols);
        if term.child.try_wait().ok().flatten().is_some() {
            self.term = None;
            self.app.shell = false;
            self.typing = false;
            self.app.refresh(None);
            return None;
        }
        let resp = ui.interact(area, ui.id().with("pty"), Sense::click());
        if ui.input(|i| i.pointer.any_pressed()) {
            self.typing = resp.hovered();
            if self.typing {
                self.app.nav.focus = None;
            }
        }
        if let Ok(mut parser) = term.screen.lock() {
            if resp.hovered() {
                let delta = ui.input(|s| s.raw_scroll_delta.y);
                if delta != 0. {
                    let n =
                        (parser.screen().scrollback() as i32 + delta.signum() as i32 * 3).max(0);
                    parser.set_scrollback(n as usize);
                }
            }
            let screen = parser.screen();
            let p = ui.painter().with_clip_rect(area);
            for (i, line) in screen.rows(0, cols).enumerate() {
                p.text(
                    pos2(area.left(), area.top() + 18. * i as f32),
                    eg::Align2::LEFT_TOP,
                    line,
                    font.clone(),
                    t.ink,
                );
            }
            let (row, col) = screen.cursor_position();
            if self.typing && !screen.hide_cursor() && screen.scrollback() == 0 {
                fill(
                    ui,
                    r(
                        area.left() + col as f32 * cw,
                        area.top() + row as f32 * 18.,
                        cw,
                        16.,
                    ),
                    0.,
                    t.mint,
                )
            }
        }
        cmd
    }
    fn preview_panel(&mut self, ui: &mut Ui, a: Rect, t: Theme) {
        let p = self.app.pane();
        let Some(e) = p.current() else { return };
        let path = p.path.join(&e.name);
        fill(ui, a, 0., t.bar);
        txt(
            ui,
            r(a.left() + 18., a.top(), a.width() - 36., 46.),
            &clean(&e.name.to_string_lossy()),
            16.,
            t.ink,
            L,
        );
        let area = r(
            a.left() + 16.,
            a.top() + 50.,
            a.width() - 32.,
            a.height() - 68.,
        );
        if e.kind == Kind::File && image_file(&path) {
            if let Some(texture) = self.photos.get(ui.ctx(), path, e.modified, true) {
                paint_image(ui, area, &texture, false)
            } else {
                txt(
                    ui,
                    area,
                    crate::i18n::text("Náhled zatím není k dispozici."),
                    14.,
                    t.muted,
                    MID,
                )
            }
        } else {
            if self.quick.as_ref().is_none_or(|(q, m, _, language)| {
                q != &path || *m != e.modified || *language != crate::i18n::current()
            }) {
                let contents = if e.kind == Kind::Dir {
                    files::list(&path).map(|items| {
                        items
                            .iter()
                            .take(300)
                            .map(|i| clean(&i.name.to_string_lossy()))
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                } else {
                    files::preview(&path).map(|lines| {
                        lines
                            .iter()
                            .map(|l| clean(l))
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                };
                self.quick = Some((
                    path,
                    e.modified,
                    contents.unwrap_or_else(|e| e.to_string()),
                    crate::i18n::current(),
                ))
            }
            ui.scope_builder(eg::UiBuilder::new().max_rect(area), |ui| {
                eg::ScrollArea::vertical().id_salt("quick").show(ui, |ui| {
                    ui.monospace(&self.quick.as_ref().unwrap().2);
                });
            });
        }
    }
    fn main_area(&mut self, ui: &mut Ui, t: Theme) -> Option<Cmd> {
        let (w, h) = (ui.max_rect().width(), ui.max_rect().height());
        let mut cmd = None;
        let top = 62.;
        let bottom = 66.;
        fill(ui, r(0., 0., w, top), 0., t.side);
        fill(ui, r(0., top - 1., w, 1.), 0., t.line);
        let logo = self.logo.get_or_insert_with(|| {
            let icon = logo();
            ui.ctx().load_texture(
                "nexus-fm-logo",
                eg::ColorImage::from_rgba_unmultiplied(
                    [icon.width as usize, icon.height as usize],
                    &icon.rgba,
                ),
                eg::TextureOptions::LINEAR,
            )
        });
        ui.painter().image(
            logo.id(),
            r(16., 11., 40., 40.),
            r(0., 0., 1., 1.),
            C::WHITE,
        );
        txt(
            ui,
            r(61., 0., 105., top),
            crate::identity::NAME,
            20.,
            t.ink,
            L,
        );
        if hit(
            ui,
            r(16., 11., 147., 40.),
            crate::i18n::text("O aplikaci Nexus FM"),
        )
        .clicked()
        {
            cmd = Some(Run(crate::identity::ABOUT_KEY));
        }
        let sidebar_hint = crate::i18n::format!(
            "Postranní panel  {}   ·   Přejít do panelu  {}",
            "Sidebar  {}   ·   Focus sidebar  {}",
            self.app.shortcuts.label("Ctrl+B"),
            self.app.shortcuts.label("Alt+B")
        );
        for (x, name, label, key) in [
            (165., "panel-left", sidebar_hint.as_str(), "Ctrl+B"),
            (
                212.,
                "arrow-left",
                &crate::i18n::format!("Zpět  {}", "Back  {}", self.app.shortcuts.label("Alt+Left")),
                "Alt+Left",
            ),
            (
                246.,
                "arrow-right",
                &crate::i18n::format!(
                    "Vpřed  {}",
                    "Forward  {}",
                    self.app.shortcuts.label("Alt+Right")
                ),
                "Alt+Right",
            ),
            (
                281.,
                "rotate-cw",
                &crate::i18n::format!(
                    "Obnovit  {}",
                    "Refresh  {}",
                    self.app.shortcuts.label("Ctrl+R")
                ),
                "Ctrl+R",
            ),
        ] {
            if btn(ui, r(x, 14., 33., 34.), name, label, t.muted) {
                cmd = Some(Run(key))
            }
        }
        let bw = (w - 642.).clamp(182., 494.);
        let bx = ((w - bw) / 2.).max(323.);
        let search = r(bx, 12., bw, 38.);
        let shortcut_width =
            (self.app.shortcuts.label("Ctrl+K").len() as f32 * 7. + 10.).clamp(60., bw - 94.);
        fill(ui, search, 10., t.field);
        ic(ui, r(bx + 9., 12., 24., 38.), "search", 17., t.muted);
        txt(
            ui,
            r(bx + 39., 12., bw - 52. - shortcut_width, 38.),
            if bw < 300. {
                crate::i18n::text("Hledat")
            } else {
                crate::i18n::text("Hledat soubory a příkazy")
            },
            14.,
            t.muted,
            L,
        );
        fill(
            ui,
            r(bx + bw - shortcut_width - 9., 19., shortcut_width, 24.),
            5.,
            t.bg,
        );
        txt(
            ui,
            r(bx + bw - shortcut_width - 9., 19., shortcut_width, 24.),
            self.app.shortcuts.label("Ctrl+K"),
            12.,
            t.muted,
            MID,
        );
        if hit(ui, search, crate::i18n::text("Paleta příkazů")).clicked() {
            cmd = Some(Run("Ctrl+K"))
        }
        let term = r(w - 299., 13., 102., 36.);
        if self.app.shell {
            fill(ui, term, 8., t.sel)
        }
        ic(
            ui,
            r(term.left() + 6., 13., 22., 36.),
            "square-terminal",
            18.,
            t.mint,
        );
        txt(
            ui,
            r(term.left() + 35., 13., 70., 36.),
            crate::i18n::text("Terminál"),
            14.,
            t.ink,
            L,
        );
        if hit(
            ui,
            term,
            &crate::i18n::format!(
                "Terminál  {}",
                "Terminal  {}",
                self.app.shortcuts.label("Alt+T")
            ),
        )
        .clicked()
        {
            cmd = Some(Run("Alt+T"))
        }
        if btn(
            ui,
            r(w - 181., 14., 36., 34.),
            "columns-2",
            crate::i18n::text("Rozložení panelů"),
            t.mint,
        ) {
            self.panel_menu = !self.panel_menu
        }
        if btn(
            ui,
            r(w - 137., 14., 36., 34.),
            if self.app.light { "moon" } else { "sun" },
            crate::i18n::text("Změnit motiv"),
            t.muted,
        ) {
            cmd = Some(Run("Ctrl+J"))
        }
        if btn(
            ui,
            r(w - 94., 14., 36., 34.),
            "settings",
            crate::i18n::text("Nastavení  F11"),
            t.muted,
        ) {
            cmd = Some(Run(crate::shortcuts::SETTINGS))
        }
        if btn(
            ui,
            r(w - 51., 14., 36., 34.),
            "keyboard",
            &crate::i18n::format!("Nápověda  {}", "Help  {}", self.app.shortcuts.label("F1")),
            t.muted,
        ) {
            cmd = Some(Run("F1"))
        }
        let side = if self.app.sidebar || self.app.nav.focus.is_some() {
            (w * 0.153).clamp(176., 225.)
        } else {
            0.
        };
        let foot = h - bottom;
        if side > 0. {
            if let Some(action) = self.sidebar(ui, t, r(0., top, side, foot - top)) {
                cmd = Some(action)
            }
        }
        let shell_h = if self.app.shell {
            (h * 0.247).clamp(139., 270.)
        } else {
            0.
        };
        let status = if self.app.status.is_empty() { 0. } else { 30. };
        let height = foot - top - shell_h - status;
        let layout = self.app.layout;
        let pw = if layout == 1 {
            w - side
        } else {
            (w - side) * 0.5
        };
        let ph = if layout == 4 { height * 0.5 } else { height };
        let mut areas = vec![];
        for idx in 0..if layout == 4 {
            4
        } else if layout == 1 {
            1
        } else {
            2
        } {
            let area = r(
                side + pw * (idx % 2) as f32,
                top + ph * (idx / 2) as f32,
                pw,
                ph,
            );
            if layout == 3 && idx == 1 {
                self.preview_panel(ui, area, t);
                continue;
            }
            let n = if matches!(layout, 1 | 3) {
                self.app.active
            } else {
                idx
            };
            areas.push((n, area));
            if let Some(action) = self.pane(ui, area, n, t) {
                cmd = Some(action)
            }
            fill(
                ui,
                r(area.left(), area.top(), 1., area.height()),
                0.,
                t.line,
            );
        }
        if status > 0. {
            let a = r(side, top + height, w - side, status);
            fill(ui, a, 0., t.bar);
            txt(
                ui,
                a.shrink2(vec2(12., 0.)),
                &clean(&self.app.status),
                14.,
                if self.app.failed { t.red } else { t.mint },
                L,
            )
        }
        if self.app.shell {
            if let Some(c) = self.terminal(ui, r(side, foot - shell_h, w - side, shell_h), t) {
                cmd = Some(c)
            }
        }
        if let Some((from, _)) = self.drag {
            if let Some(pos) = ui.input(|i| i.pointer.hover_pos()) {
                let shift = ui.input(|i| i.modifiers.shift);
                if ui.input(|i| i.pointer.primary_released()) {
                    if areas.iter().any(|(n, a)| *n == from ^ 1 && a.contains(pos)) {
                        cmd = Some(Run(if shift { "F6" } else { "F5" }))
                    }
                } else {
                    let b = Rect::from_min_size(pos + vec2(12., 12.), vec2(145., 31.));
                    fill(ui, b, 6., t.sel);
                    txt(
                        ui,
                        b,
                        if shift {
                            crate::i18n::text("Přesunout")
                        } else {
                            crate::i18n::text("Kopírovat")
                        },
                        14.,
                        t.mint,
                        MID,
                    )
                }
            }
            if !ui.input(|i| i.pointer.primary_down()) {
                self.drag = None
            }
        }
        fill(ui, r(0., foot, w, bottom), 0., t.bar);
        fill(ui, r(0., foot, w, 1.), 0., t.line);
        let actions = [
            ("text-cursor-input", crate::i18n::text("Přejmenovat"), "F2"),
            ("eye", crate::i18n::text("Náhled"), "F3"),
            ("file-plus-2", crate::i18n::text("Nový soubor"), "F4"),
            ("copy", crate::i18n::text("Kopírovat"), "F5"),
            ("folder-input", crate::i18n::text("Přesunout"), "F6"),
            ("folder-plus", crate::i18n::text("Nová složka"), "F7"),
            ("trash-2", crate::i18n::text("Do koše"), "F8"),
            ("undo-2", crate::i18n::text("Vrátit"), "F9"),
        ];
        let unit = (w - 20.) / 8.;
        for (i, (ico, name, k)) in actions.into_iter().enumerate() {
            let a = r(10. + unit * i as f32, foot + 11., unit - 4., 44.);
            let shown = self.app.shortcuts.label(k);
            let resp = hit(ui, a, &format!("{name}  {shown}"));
            let big = unit > 164.;
            let c = if i == 3 {
                rgb(0x113731)
            } else if i == 6 {
                t.red
            } else {
                t.ink
            };
            if i == 3 || resp.hovered() {
                fill(ui, a, 9., if i == 3 { rgb(0x64e5c5) } else { t.field })
            }
            if big {
                ic(ui, r(a.left() + 8., a.top(), 20., 44.), ico, 17., c)
            }
            let text = if !big && i == 0 {
                crate::i18n::text("Název")
            } else if !big && i == 2 {
                crate::i18n::text("Soubor +")
            } else if !big && i == 5 {
                crate::i18n::text("Složka +")
            } else {
                name
            };
            let key_w = (shown.len() as f32 * 7. + 10.).clamp(28., unit - 24.);
            if key_w > unit - 68. {
                txt(ui, r(a.left(), a.top(), a.width(), 22.), text, 12., c, MID);
                txt(
                    ui,
                    r(a.left(), a.top() + 21., a.width(), 20.),
                    shown,
                    11.,
                    c,
                    MID,
                );
                if resp.clicked() {
                    cmd = Some(Run(k))
                }
                continue;
            }
            let keybox = r(a.right() - key_w - 6., a.top() + 10., key_w, 24.);
            fill(ui, keybox, 5., if i == 3 { rgb(0x9bf1db) } else { t.field });
            txt(ui, keybox, shown, 12., c, MID);
            let x = if big { a.left() + 34. } else { a.left() + 1. };
            txt(
                ui,
                r(x, a.top(), keybox.left() - x - 2., 44.),
                text,
                if unit < 130. { 12.5 } else { 14. },
                c,
                MID,
            );
            if resp.clicked() {
                cmd = Some(Run(k))
            }
        }
        cmd
    }
    fn dialog(&mut self, ctx: &Context, t: Theme) {
        let keys = shortcut(ctx).unwrap_or_default();
        let mut close = keys == "Esc";
        let mut submit = false;
        let modal = eg::Modal::new(eg::Id::new("dialog")).frame(
            eg::Frame::window(&ctx.style())
                .inner_margin(20)
                .corner_radius(12)
                .fill(t.bar),
        );
        if self.app.busy() {
            ctx.request_repaint_after(Duration::from_millis(80));
            modal.show(ctx, |ui| {
                ui.set_width(410.);
                ui.spinner();
                ui.heading(crate::i18n::text("Kopírování"));
                ui.label(&self.app.status);
                close |= ui.button(crate::i18n::text("Zastavit")).clicked();
            });
        } else if self.app.view.is_some() {
            if keys == "Left" || keys == "Right" {
                self.app.step_preview(keys == "Right");
                self.reset_view = true;
            }
            let view = self.app.view.as_ref().unwrap();
            let width = (ctx.screen_rect().width() * 0.8).min(1000.);
            let height = ctx.screen_rect().height() * 0.65;
            close |= matches!(keys.as_str(), "Space" | "Enter" | "F3" | "Q");
            let texture = view
                .file
                .as_ref()
                .filter(|path| image_file(path))
                .and_then(|path| {
                    self.photos.get(
                        ctx,
                        path.clone(),
                        self.app.pane().current().and_then(|e| e.modified),
                        true,
                    )
                });
            let mut next = None;
            let result = modal.show(ctx, |ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    if ui.button(crate::i18n::text("Zavřít   Esc")).clicked() {
                        close = true
                    }
                    if view.file.is_some() {
                        if ui.button(crate::i18n::text("Předchozí")).clicked() {
                            next = Some(false)
                        }
                        if ui.button(crate::i18n::text("Další")).clicked() {
                            next = Some(true)
                        }
                    }
                    ui.add(eg::Label::new(RichText::new(clean(&view.title)).size(17.)).truncate());
                });
                ui.separator();
                if let Some(texture) = texture {
                    let a = ui.allocate_space(vec2(width, height)).1;
                    paint_image(ui, a, &texture, false)
                } else {
                    let mut scroll = eg::ScrollArea::both()
                        .id_salt("viewer")
                        .max_height(height)
                        .auto_shrink([false, false]);
                    let id = eg::Id::new("viewer-offset");
                    let old = ctx.data(|d| d.get_temp::<f32>(id).unwrap_or_default());
                    if self.reset_view {
                        scroll = scroll.scroll_offset(eg::Vec2::ZERO);
                        self.reset_view = false;
                    } else if !keys.is_empty() {
                        let new = match keys.as_str() {
                            "Down" => old + 20.,
                            "Up" => old - 20.,
                            "PageDown" => old + height,
                            "PageUp" => old - height,
                            "Home" => 0.,
                            "End" => 1e7,
                            _ => old,
                        };
                        scroll = scroll.vertical_scroll_offset(new.max(0.));
                    }
                    ui.spacing_mut().item_spacing.y = 0.;
                    let output = scroll.show_rows(ui, 20., view.lines.len(), |ui, range| {
                        for i in range {
                            ui.allocate_ui_with_layout(
                                vec2(ui.available_width(), 20.),
                                eg::Layout::left_to_right(eg::Align::Center),
                                |ui| {
                                    ui.add(
                                        eg::Label::new(
                                            RichText::new(clean(&view.lines[i]))
                                                .monospace()
                                                .size(14.),
                                        )
                                        .extend(),
                                    );
                                },
                            );
                        }
                    });
                    ctx.data_mut(|d| d.insert_temp(id, output.state.offset.y));
                }
            });
            close |= result.backdrop_response.clicked();
            if let Some(dir) = next {
                self.app.step_preview(dir);
                self.reset_view = true;
                ctx.request_repaint();
            }
        } else if self.app.prompt.is_some() {
            use Action::*;
            let mut clear_binding = false;
            if self
                .app
                .prompt
                .as_ref()
                .is_some_and(|p| p.action == OpenWith)
                && matches!(keys.as_str(), "F2" | "F4")
            {
                let key = K::F(if keys == "F2" { 2 } else { 4 });
                if let Err(e) = self
                    .app
                    .key(KeyEvent::new(key, KeyModifiers::NONE), self.rows)
                {
                    self.app.fail(e)
                }
                self.focus = true;
                ctx.request_repaint();
                if self.app.prompt.is_none() {
                    return;
                }
            }
            let result = modal.show(ctx, |ui| {
                ui.set_width(510.);
                let p = self.app.prompt.as_mut().unwrap();
                let action = p.action;
                let name = match action {
                    Palette => crate::i18n::text("Příkazy a soubory"),
                    Trash => crate::i18n::text("Přesunout do koše"),
                    Copy => crate::i18n::text("Kopírovat"),
                    Move => crate::i18n::text("Přesunout"),
                    Rename => crate::i18n::text("Přejmenovat"),
                    _ => action.label(),
                };
                ui.heading(name);
                let many = p.sources.len() > 1;
                if !p.sources.is_empty() {
                    if action != OpenWith {
                        ui.label(crate::i18n::format!(
                            "Vybráno   {}",
                            "Selected   {}",
                            p.sources.len()
                        ));
                    }
                    eg::ScrollArea::vertical()
                        .id_salt("files")
                        .max_height(90.)
                        .show(ui, |ui| {
                            for path in p.sources.iter().take(50) {
                                ui.add(eg::Label::new(path_text(path)).truncate());
                            }
                        });
                }
                if matches!(action, Copy | Move | Folder | Rename | New) {
                    ui.colored_label(
                        t.muted,
                        crate::i18n::format!("Cíl   {}", "Destination   {}", path_text(&p.dest)),
                    );
                }
                if action == Trash {
                    ui.label(crate::i18n::text("Pro odložení do .NFM-trash napiš ANO."));
                }
                if action == OpenWith {
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(
                                p.extension.is_some(),
                                eg::Checkbox::new(
                                    &mut p.remember,
                                    crate::i18n::text("Vždy používat tento program"),
                                ),
                            )
                            .changed()
                        {
                            self.focus = true;
                        }
                        let hint = match &p.extension {
                            Some(ext) => crate::i18n::format!(
                                "F2   ·   pro .{ext} v Nexus FM",
                                "F2   ·   for .{ext} in Nexus FM"
                            ),
                            None => crate::i18n::text("Soubor nemá příponu").into(),
                        };
                        ui.add(eg::Label::new(RichText::new(hint).color(t.muted)).truncate());
                    });
                    if let Some(name) = &p.saved {
                        ui.horizontal(|ui| {
                            clear_binding = ui
                                .button(crate::i18n::text("Zrušit přiřazení   F4"))
                                .clicked();
                            ui.add(eg::Label::new(clean(name)).truncate());
                        });
                    }
                }
                if !many || action == Trash {
                    if keys == "Ctrl+U" {
                        p.input.clear();
                        self.app.palette_index = 0;
                    }
                    let edit = ui.add_sized(
                        [510., 36.],
                        eg::TextEdit::singleline(&mut p.input)
                            .char_limit(4096)
                            .hint_text(match action {
                                Go => crate::i18n::text("Cesta ke složce"),
                                Find => crate::i18n::text("Část názvu"),
                                OpenWith => crate::i18n::text(
                                    "Hledat aplikaci nebo zadat úplnou cestu k programu",
                                ),
                                Context => crate::i18n::text("Hledat akci"),
                                Palette => {
                                    crate::i18n::text("Hledej podle názvu, > příkaz, @ oblíbené")
                                }
                                Trash => crate::i18n::text("ANO"),
                                Mask => "*.jpg",
                                _ => crate::i18n::text("Název"),
                            }),
                    );
                    if self.focus {
                        edit.request_focus();
                        self.focus = false
                    }
                    if edit.changed() {
                        self.app.palette_index = 0;
                        self.app.failed = false;
                        self.app.status.clear()
                    }
                }
                if self.app.failed {
                    ui.colored_label(t.red, clean(&self.app.status));
                }
                if action.has_choices() {
                    let choices = self.app.choices();
                    let idx = &mut self.app.palette_index;
                    *idx = (*idx).min(choices.len().saturating_sub(1));
                    if keys == "Down" {
                        *idx = (*idx + 1).min(choices.len().saturating_sub(1))
                    }
                    if keys == "Up" {
                        *idx = idx.saturating_sub(1)
                    }
                    if choices.is_empty() {
                        ui.label(if action == OpenWith {
                            crate::i18n::text("Zadej úplnou cestu k programu.")
                        } else {
                            crate::i18n::text("Žádná shoda")
                        });
                    }
                    eg::ScrollArea::vertical()
                        .id_salt("choices")
                        .max_height(if action == OpenWith {
                            (ctx.screen_rect().height() - 330.).clamp(72., 240.)
                        } else {
                            264.
                        })
                        .show(ui, |ui| {
                            for (i, (name, _)) in choices.iter().enumerate() {
                                let resp = ui.add_sized(
                                    [510., 26.],
                                    eg::SelectableLabel::new(*idx == i, clean(name)),
                                );
                                if *idx == i && matches!(keys.as_str(), "Up" | "Down") {
                                    resp.scroll_to_me(None)
                                }
                                if resp.clicked() {
                                    *idx = i;
                                    submit = true
                                }
                            }
                        });
                    if action == OpenWith {
                        close |= ui.button(crate::i18n::text("Zrušit")).clicked();
                    }
                } else {
                    ui.horizontal(|ui| {
                        let label = match action {
                            Go => crate::i18n::text("Otevřít"),
                            Find => crate::i18n::text("Najít"),
                            Trash => crate::i18n::text("Do koše"),
                            New | Folder => crate::i18n::text("Vytvořit"),
                            Mask => crate::i18n::text("Označit"),
                            _ => name,
                        };
                        submit |= ui
                            .add(eg::Button::new(RichText::new(label).color(C::BLACK)).fill(
                                if action == Trash {
                                    rgb(0xff9ca4)
                                } else {
                                    rgb(0x64e5c5)
                                },
                            ))
                            .clicked();
                        close |= ui.button(crate::i18n::text("Zrušit")).clicked();
                    });
                }
            });
            if clear_binding {
                if let Err(e) = self
                    .app
                    .key(KeyEvent::new(K::F(4), KeyModifiers::NONE), self.rows)
                {
                    self.app.fail(e)
                }
                self.focus = true;
                ctx.request_repaint();
                return;
            }
            close |= result.backdrop_response.clicked();
            submit |= keys == "Enter";
        }
        if close || submit {
            let code = if close { K::Esc } else { K::Enter };
            if let Err(e) = self
                .app
                .key(KeyEvent::new(code, KeyModifiers::NONE), self.rows)
            {
                self.app.fail(e)
            }
            self.focus = true;
            self.reset_view = true;
            self.reveal = [true; 4];
            ctx.request_repaint();
        }
    }
    fn render(&mut self, ctx: &Context) {
        let t = theme(self.app.light);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        if ctx.style().visuals.dark_mode == self.app.light {
            ctx.set_visuals(if self.app.light {
                eg::Visuals::light()
            } else {
                eg::Visuals::dark()
            })
        }
        // egui-winit may deliver Paste followed by a Ctrl+V key release.
        // Keep the release fallback for an empty clipboard, but run a rebound action once.
        ctx.input_mut(|input| {
            input.events.retain(|e| {
                match e {
                    eg::Event::Paste(_)
                    | eg::Event::Key {
                        key: Key::V,
                        pressed: true,
                        ..
                    } => self.paste_seen = true,
                    eg::Event::Key {
                        key: Key::V,
                        pressed: false,
                        modifiers,
                        ..
                    } => {
                        let seen = std::mem::take(&mut self.paste_seen);
                        if seen && modifiers.ctrl {
                            return false;
                        }
                    }
                    _ => (),
                }
                true
            })
        });
        let copying = self.app.busy();
        self.app.poll();
        if self.app.opener.pending() || self.app.updates.pending() {
            ctx.request_repaint_after(Duration::from_millis(200))
        }
        if copying && !self.app.busy() {
            self.reveal = [true; 4]
        }
        if self.app.busy() && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(eg::ViewportCommand::CancelClose);
            let _ = self.app.command("Esc", 1);
        }
        let modal = self.app.options.is_some()
            || self.app.editor.is_some()
            || self.app.prompt.is_some()
            || self.app.view.is_some()
            || self.app.busy();
        let previously_open = self.app.shell;
        let pointer = eg::CentralPanel::default()
            .frame(eg::Frame::NONE.fill(t.bg))
            .show(ctx, |ui| {
                if modal || self.panel_menu {
                    ui.disable()
                }
                self.main_area(ui, t)
            })
            .inner;
        if self.app.options.is_some() {
            self.preferences(ctx, t);
            return;
        }
        if self.app.editor.is_some() {
            self.settings(ctx, t);
            return;
        }
        if modal {
            self.dialog(ctx, t);
            return;
        }
        if self.panel_menu {
            let mut choice = None;
            let res = eg::Modal::new(eg::Id::new("layout")).show(ctx, |ui| {
                ui.heading(crate::i18n::text("Rozložení"));
                for (i, label) in [
                    crate::i18n::text("Jeden panel"),
                    crate::i18n::text("Dva panely"),
                    crate::i18n::text("Panel a náhled"),
                    crate::i18n::text("Čtyři panely"),
                ]
                .into_iter()
                .enumerate()
                {
                    if ui
                        .add_sized(
                            [290., 33.],
                            eg::SelectableLabel::new(
                                i + 1 == self.app.layout,
                                format!(
                                    "{}    {label}",
                                    self.app.shortcuts.label(&format!("Ctrl+{}", i + 1))
                                ),
                            ),
                        )
                        .clicked()
                    {
                        choice = Some(format!("Ctrl+{}", i + 1))
                    }
                }
            });
            if res.should_close() || choice.is_some() {
                self.panel_menu = false;
                ctx.request_repaint()
            }
            if let Some(k) = choice {
                if let Err(e) = self.app.command(&k, self.rows) {
                    self.app.fail(e)
                }
            }
            return;
        }
        let k = if ctx.input(|i| i.pointer.button_clicked(eg::PointerButton::Extra1)) {
            "Alt+Left".into()
        } else if ctx.input(|i| i.pointer.button_clicked(eg::PointerButton::Extra2)) {
            "Alt+Right".into()
        } else {
            shortcut(ctx).unwrap_or_default()
        };
        if self.typing
            && self.app.shell
            && self.app.shortcuts.resolve(&k) != "Alt+T"
            && pointer.is_none()
        {
            if let Some(term) = &mut self.term {
                if let Err(e) = ctx.input(|i| term.input(&i.events)) {
                    self.app.fail(e);
                    self.typing = false
                }
            }
            return;
        }
        let zoom = ctx.input(|i| i.zoom_delta());
        if zoom != 1. {
            self.zoom = (self.zoom * zoom).clamp(0.65, 1.8);
            ctx.request_repaint()
        }
        let result = if let Some(action) = pointer {
            self.typing = false;
            self.app.nav.focus = None;
            self.run_cmd(action)
        } else if !k.is_empty() && self.drag.is_none() {
            if self.app.nav.focus.is_some() {
                self.app.shortcut(&k, self.rows)
            } else if matches!(
                k.as_str(),
                "Ctrl+Plus"
                    | "Ctrl+Shift+Plus"
                    | "Ctrl+Equals"
                    | "Ctrl+Shift+Equals"
                    | "Ctrl+Minus"
                    | "Ctrl+0"
            ) {
                self.zoom = match k.as_str() {
                    "Ctrl+0" => 1.,
                    "Ctrl+Minus" => (self.zoom - 0.15).max(0.65),
                    _ => (self.zoom + 0.15).min(1.8),
                };
                Ok(())
            } else if self.app.pane().grid()
                && matches!(
                    k.as_str(),
                    "Right"
                        | "Left"
                        | "Up"
                        | "Down"
                        | "Home"
                        | "Shift+Right"
                        | "Shift+Left"
                        | "Shift+Up"
                        | "Shift+Down"
                )
            {
                let p = &mut self.app.panes[self.app.active];
                let lo = usize::from(p.items.len() > 1 && p.items[0].kind == Kind::Parent);
                let idx = match k.trim_start_matches("Shift+") {
                    "Home" => lo,
                    "Right" => p.index + 1,
                    "Left" => p.index.saturating_sub(1),
                    "Up" => p.index.saturating_sub(self.grid_cols),
                    _ => p.index + self.grid_cols,
                }
                .max(lo)
                .min(p.items.len().saturating_sub(1));
                if k.starts_with("Shift") {
                    p.mark(idx, false, true)
                } else {
                    p.index = idx;
                    p.anchor = idx
                }
                Ok(())
            } else {
                self.app.shortcut(&k, self.rows)
            }
        } else {
            return;
        };
        if let Err(e) = result {
            self.app.fail(e)
        }
        if self.app.shell && !previously_open {
            self.typing = true
        }
        if !self.app.shell {
            self.typing = false
        }
        if self.app.quit {
            ctx.send_viewport_cmd(eg::ViewportCommand::Close)
        }
        self.focus = true;
        self.reset_view = true;
        self.reveal[self.app.active] = true;
        ctx.request_repaint();
    }
}
impl eframe::App for Desktop {
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        if let Err(e) = self.app.save_session() {
            eprintln!(
                "{}",
                crate::i18n::format!(
                    "Nexus FM – Relaci se nepodařilo uložit. {e}",
                    "Nexus FM – Could not save the session. {e}"
                )
            );
        }
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.render(ctx)
    }
}
#[cfg(test)]
#[path = "gui_tests.rs"]
mod gui_tests;

impl Desktop {
    fn settings(&mut self, ctx: &Context, t: Theme) {
        let input = shortcut(ctx).unwrap_or_default();
        let height = (ctx.screen_rect().height() - 272.).clamp(145., 414.);
        let rows = (height / 36.) as usize;
        let mut reveal = !input.is_empty();
        if !(input.is_empty()
            || input == "Backspace" && self.app.editor.as_ref().unwrap().browsing())
        {
            self.app.edit_key(&input, rows);
            ctx.request_repaint();
            if self.app.editor.is_none() {
                self.focus = true;
                return;
            }
        }
        let ed = self.app.editor.as_mut().unwrap();
        let keys = &self.app.shortcuts;
        let mut click = None;
        let response = eg::Modal::new(eg::Id::new("shortcut_settings"))
            .frame(
                eg::Frame::window(&ctx.style())
                    .inner_margin(20)
                    .corner_radius(14)
                    .fill(t.bar),
            )
            .show(ctx, |ui| {
                ui.set_width(650.);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            ed.browsing(),
                            eg::Button::new(crate::i18n::text("Nastavení   Tab")),
                        )
                        .clicked()
                    {
                        click = Some("Tab");
                    }
                    ui.heading(crate::i18n::text("Klávesové zkratky"));
                    ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| {
                        if ui
                            .button(if ed.browsing() {
                                crate::i18n::text("Zavřít   Esc")
                            } else {
                                crate::i18n::text("Zrušit   Esc")
                            })
                            .clicked()
                        {
                            click = Some("Esc");
                        }
                    });
                });
                ui.add_space(8.);
                if ed.browsing() {
                    ui.horizontal(|ui| {
                        let search = ui.add_sized(
                            [542., 32.],
                            eg::TextEdit::singleline(&mut ed.query)
                                .char_limit(64)
                                .hint_text(crate::i18n::text("Hledat akci nebo zkratku")),
                        );
                        search.request_focus();
                        if search.changed() {
                            ed.index = 0;
                            ed.message.clear();
                            reveal = true;
                        }
                        if ui.button(crate::i18n::text("Vyčistit  Ctrl+U")).clicked() {
                            click = Some("Ctrl+U");
                        }
                    });
                } else {
                    let (area, _) = ui.allocate_exact_size(vec2(650., 32.), Sense::hover());
                    fill(ui, area, 6., t.sel);
                    txt(
                        ui,
                        area,
                        if ed.capture {
                            crate::i18n::text("Stiskni novou zkratku")
                        } else {
                            crate::i18n::text("Potvrď změnu nebo ji zruš klávesou Esc")
                        },
                        15.,
                        t.mint,
                        MID,
                    );
                }
                ui.add_space(6.);
                let list = ed.entries(keys);
                let (header, _) = ui.allocate_exact_size(vec2(634., 24.), Sense::hover());
                for (dx, label) in [
                    (12., crate::i18n::text("Akce")),
                    (355., crate::i18n::text("Zkratka")),
                    (508., crate::i18n::text("Výchozí")),
                ] {
                    txt(
                        ui,
                        r(header.left() + dx, header.top(), 110., 24.),
                        label,
                        13.,
                        t.muted,
                        L,
                    );
                }
                eg::ScrollArea::vertical()
                    .id_salt("shortcuts")
                    .auto_shrink([false, false])
                    .max_height(height)
                    .show(ui, |ui| {
                        if list.is_empty() {
                            ui.label(crate::i18n::text(
                                "Žádná shoda. Zkus jiný název nebo vyčisti hledání.",
                            ));
                        }
                        for (i, &(name, id)) in list.iter().enumerate() {
                            let current = keys.label(id);
                            let on = i == ed.index;
                            let shown = if on && !ed.candidate.is_empty() {
                                ed.candidate.as_str()
                            } else {
                                current
                            };
                            let (area, resp) = ui.allocate_exact_size(
                                vec2(634., 33.),
                                if ed.browsing() {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                },
                            );
                            if on && reveal {
                                resp.scroll_to_me(None);
                            }
                            if on || resp.hovered() {
                                fill(ui, area, 6., if on { t.sel } else { t.field });
                            }
                            let col = |x, w| r(area.left() + x, area.top(), w, 33.);
                            txt(
                                ui,
                                col(12., 330.),
                                name,
                                14.,
                                if on { t.mint } else { t.ink },
                                L,
                            );
                            let chip = col(348., 145.).shrink2(vec2(0., 4.));
                            fill(ui, chip, 5., if on { t.side } else { t.field });
                            txt(
                                ui,
                                chip,
                                shown,
                                13.,
                                if shown != id { t.mint } else { t.ink },
                                MID,
                            );
                            txt(ui, col(508., 124.), id, 13., t.muted, L);
                            if ed.browsing() && resp.clicked() {
                                ed.index = i;
                                click = Some("Enter");
                            }
                        }
                    });
                ui.separator();
                ui.add(
                    eg::Label::new(
                        RichText::new(if ed.message.is_empty() {
                            if ed.capture {
                                crate::i18n::text("Esc zruší změnu.")
                            } else {
                                crate::i18n::text(
                                    "Zkratky platí pro okno i terminál. Změnu uložíš potvrzením.",
                                )
                            }
                        } else {
                            &ed.message
                        })
                        .color(if ed.warning { t.red } else { t.mint }),
                    )
                    .wrap(),
                );
                ui.add_space(5.);
                ui.horizontal(|ui| {
                    if ed.browsing() {
                        for (key, label) in [
                            ("Enter", crate::i18n::text("Změnit   Enter")),
                            ("Delete", crate::i18n::text("Odebrat   Del")),
                            ("F2", crate::i18n::text("Výchozí   F2")),
                            ("F9", crate::i18n::text("Obnovit vše   F9")),
                        ] {
                            if ui
                                .add_enabled(
                                    !list.is_empty() || key == "F9",
                                    eg::Button::new(label).min_size(vec2(122., 30.)),
                                )
                                .clicked()
                            {
                                click = Some(key);
                            }
                        }
                    } else {
                        if ed.confirming()
                            && ui
                                .add(
                                    eg::Button::new(
                                        RichText::new(crate::i18n::text("Potvrdit   Enter"))
                                            .color(C::BLACK),
                                    )
                                    .fill(rgb(0x64e5c5))
                                    .min_size(vec2(134., 30.)),
                                )
                                .clicked()
                        {
                            click = Some("Enter");
                        }
                        if ui
                            .add(
                                eg::Button::new(crate::i18n::text("Zrušit   Esc"))
                                    .min_size(vec2(106., 30.)),
                            )
                            .clicked()
                        {
                            click = Some("Esc");
                        }
                    }
                });
            });
        if response.backdrop_response.clicked() {
            click = Some("Esc");
        }
        if let Some(key) = click {
            self.app.edit_key(key, rows);
            self.focus = true;
            ctx.request_repaint();
        }
    }
}

impl Desktop {
    fn preferences(&mut self, ctx: &Context, t: Theme) {
        use crate::preferences::SECTIONS;
        let input = shortcut(ctx).unwrap_or_default();
        let height = (ctx.screen_rect().height() - 224.).clamp(265., 370.);
        let page = (height / 46.) as usize;
        if !input.is_empty() {
            self.app.preference_key(&input, page);
            self.reveal = [true; 4];
            self.focus = true;
            ctx.request_repaint();
        }
        let Some(panel) = &self.app.options else {
            return;
        };
        let rows = self.app.pref_rows();
        let mut clicked = None;
        let mut section = None;
        let mut selected = None;
        let confirm = panel.confirm.is_some();
        let res = eg::Modal::new(eg::Id::new("preferences"))
            .frame(
                eg::Frame::window(&ctx.style())
                    .inner_margin(20)
                    .corner_radius(14)
                    .fill(t.bar),
            )
            .show(ctx, |ui| {
                ui.set_width(694.);
                ui.horizontal(|ui| {
                    ui.heading(crate::i18n::text("Nastavení"));
                    ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| {
                        if ui
                            .button(if confirm {
                                crate::i18n::text("Zrušit   Esc")
                            } else {
                                crate::i18n::text("Zavřít   Esc")
                            })
                            .clicked()
                        {
                            clicked = Some("Esc");
                        }
                        if ui
                            .add_enabled(
                                !confirm,
                                eg::Button::new(crate::i18n::text("Klávesové zkratky   Tab")),
                            )
                            .clicked()
                        {
                            clicked = Some("Tab");
                        }
                    });
                });
                ui.add_space(12.);
                ui.add_enabled_ui(!confirm, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(142.);
                            ui.spacing_mut().item_spacing.y = 4.;
                            for (i, name) in SECTIONS.iter().enumerate() {
                                let name = crate::i18n::text(name);
                                let (area, resp) =
                                    ui.allocate_exact_size(vec2(142., 28.), Sense::click());
                                let on = panel.section == i;
                                if on || resp.hovered() {
                                    fill(ui, area, 7., if on { t.sel } else { t.field });
                                }
                                txt(
                                    ui,
                                    area.shrink2(vec2(12., 0.)),
                                    name,
                                    15.,
                                    if on { t.mint } else { t.ink },
                                    L,
                                );
                                if resp.clicked() {
                                    section = Some(i);
                                }
                            }
                        });
                        ui.add_space(9.);
                        ui.vertical(|ui| {
                            ui.set_width(516.);
                            eg::ScrollArea::vertical()
                                .id_salt(("prefs", panel.section))
                                .max_height(height)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    for (i, row) in rows.iter().enumerate() {
                                        let (area, resp) =
                                            ui.allocate_exact_size(vec2(498., 42.), Sense::click());
                                        let on = panel.index == i;
                                        if on && !input.is_empty() {
                                            resp.scroll_to_me(None);
                                        }
                                        fill(
                                            ui,
                                            area,
                                            7.,
                                            if on {
                                                t.sel
                                            } else if resp.hovered() {
                                                t.field
                                            } else {
                                                t.side
                                            },
                                        );
                                        txt(
                                            ui,
                                            r(area.left() + 10., area.top(), 238., area.height()),
                                            &row.name,
                                            14.,
                                            t.ink,
                                            L,
                                        );
                                        txt(
                                            ui,
                                            r(area.left() + 253., area.top(), 230., area.height()),
                                            &clean(&row.value),
                                            14.,
                                            t.mint,
                                            R,
                                        );
                                        if resp.clicked() {
                                            selected = Some(i);
                                        }
                                        resp.on_hover_text(clean(&row.hint));
                                    }
                                });
                        });
                    });
                });
                ui.separator();
                let hint = if let Some(text) = &panel.confirm {
                    text
                } else if !panel.message.is_empty() {
                    &panel.message
                } else {
                    &rows[panel.index].hint
                };
                let label = clean(hint);
                ui.add(
                    eg::Label::new(RichText::new(&label).color(if panel.failed || confirm {
                        t.red
                    } else {
                        t.muted
                    }))
                    .truncate(),
                )
                .on_hover_text(label);
                ui.horizontal(|ui| {
                    let title = if confirm {
                        crate::i18n::text("Potvrdit   Enter")
                    } else {
                        crate::i18n::text("Změnit   Enter")
                    };
                    if ui
                        .add(
                            eg::Button::new(RichText::new(title).color(C::BLACK))
                                .fill(rgb(0x64e5c5))
                                .min_size(vec2(134., 30.)),
                        )
                        .clicked()
                    {
                        clicked = Some("Enter");
                    }
                    if !confirm {
                        ui.colored_label(
                            t.muted,
                            crate::i18n::text(
                                "Vlevo a vpravo   ·   Sekce       Nahoru a dolů   ·   Položky",
                            ),
                        );
                    }
                });
            });
        if res.backdrop_response.clicked() {
            clicked = Some("Esc");
        }
        if let Some(i) = section {
            self.app.pref_section(i);
            ctx.request_repaint();
        }
        if let Some(i) = selected {
            self.app.options.as_mut().unwrap().index = i;
            clicked = Some("Enter");
        }
        if let Some(k) = clicked {
            self.app.preference_key(k, page);
            self.focus = true;
            self.reveal = [true; 4];
            ctx.request_repaint();
        }
    }
}
