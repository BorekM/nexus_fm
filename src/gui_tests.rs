use super::*;
use crate::tests::Fixture;
use eg::{Event, Modifiers, PointerButton};
use std::fs;

#[test]
fn branding_opens_about_and_closes_without_changing_panels() {
    let f = Fixture::new();
    let mut d = Driver::new(&f);
    let before = d.desktop.app.pane().path.clone();
    d.click(85., 30.);
    assert_eq!(
        d.desktop.app.view.as_ref().unwrap().title,
        "O aplikaci Nexus FM"
    );
    d.key(Key::Escape);
    assert!(d.desktop.app.view.is_none());
    assert_eq!(d.desktop.app.pane().path, before);
    d.modified(Key::F1, Modifiers::ALT);
    assert!(d.desktop.app.view.is_some());
    d.key(Key::Enter);
    assert!(d.desktop.app.view.is_none());
}

#[test]
fn properties_render_all_rows_inside_the_viewport() {
    let f = Fixture::new();
    fs::write(f.0.join("L/záloha_flashky.img"), b"image").unwrap();
    let mut d = Driver::new(&f);
    d.modified(Key::Enter, Modifiers::ALT);
    let lines = d.desktop.app.view.as_ref().unwrap().lines.clone();
    assert_eq!(lines.len(), 4);
    let frame = d.frame(vec![]);
    let mut previous_bottom = 0.;
    for line in &lines {
        let shape = frame.shapes.iter().find_map(|s| match &s.shape {
            eg::Shape::Text(text) if text.galley.text() == clean(line) => {
                Some((s.clip_rect, text.visual_bounding_rect()))
            }
            _ => None,
        });
        let (clip, rect) = shape.unwrap_or_else(|| panic!("Chybí řádek: {line}"));
        assert!(
            clip.expand(1.).contains_rect(rect),
            "Oříznutý řádek {line}: {rect:?}, výřez {clip:?}"
        );
        assert!(rect.top() >= previous_bottom, "Překryté řádky: {line}");
        previous_bottom = rect.bottom();
    }
}

#[test]
fn update_preferences_fit_the_minimum_window_and_toggle_notifications() {
    let f = Fixture::new();
    let mut d = Driver::new(&f);
    d.screen_size = vec2(840., 510.);
    d.key(Key::F11);
    for _ in 0..7 {
        d.key(Key::ArrowRight);
    }
    assert_eq!(d.desktop.app.options.as_ref().unwrap().section, 7);
    let frame = d.frame(vec![]);
    for label in [
        "Aktualizace",
        "Upozorňovat na aktualizace",
        "Zkontrolovat novou verzi",
        "Otevřít stránku vydání",
    ] {
        let text = frame
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                eg::Shape::Text(text) if text.galley.text() == label => {
                    Some((s.clip_rect, text.visual_bounding_rect()))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Chybí {label}"));
        assert!(
            text.0.expand(1.).contains_rect(text.1),
            "Oříznuté {label}: {text:?}"
        );
        assert!(Rect::from_min_size(eg::Pos2::ZERO, d.screen_size).contains_rect(text.1));
    }
    d.key(Key::Enter);
    assert!(d.desktop.app.prefs.update_notifications);
    d.key(Key::Escape);
    assert!(f.app().prefs.update_notifications);
}

struct Driver {
    ctx: Context,
    desktop: Desktop,
    time: f64,
    screen_size: eg::Vec2,
}
impl Driver {
    fn new(f: &Fixture) -> Self {
        let ctx = Context::default();
        configure(&ctx);
        let mut d = Driver {
            ctx,
            desktop: Desktop::new(f.app()),
            time: 0.,
            screen_size: vec2(1130., 700.),
        };
        d.frame(vec![]);
        d.frame(vec![]);
        d
    }
    fn frame(&mut self, events: Vec<Event>) -> eg::FullOutput {
        self.time += 0.03;
        let input = eg::RawInput {
            screen_rect: Some(Rect::from_min_size(eg::Pos2::ZERO, self.screen_size)),
            events,
            time: Some(self.time),
            ..Default::default()
        };
        self.ctx.run(input, |ctx| self.desktop.render(ctx))
    }
    fn mouse(&mut self, x: f32, y: f32, pressed: bool) {
        let pos = pos2(x, y);
        self.frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    fn click(&mut self, x: f32, y: f32) {
        self.mouse(x, y, true);
        self.mouse(x, y, false);
        self.idle();
    }
    fn idle(&mut self) {
        for _ in 0..3 {
            self.frame(vec![]);
        }
    }
    fn key(&mut self, key: Key) {
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.idle();
    }
    fn type_text(&mut self, s: &str) {
        self.frame(vec![Event::Text(s.to_owned())]);
        self.key(Key::Enter);
    }
}
#[test]
fn file_keys_match_terminal() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let f = Fixture::new();
    fs::write(f.0.join("L/čaj.txt"), "Čaj").unwrap();
    let mut d = Driver::new(&f);
    let mut tui = f.app();
    for (key, code) in [
        (Key::End, KeyCode::End),
        (Key::F2, KeyCode::F(2)),
        (Key::F3, KeyCode::F(3)),
        (Key::F4, KeyCode::F(4)),
        (Key::F5, KeyCode::F(5)),
        (Key::F6, KeyCode::F(6)),
        (Key::F7, KeyCode::F(7)),
        (Key::F8, KeyCode::F(8)),
        (Key::Tab, KeyCode::Tab),
    ] {
        d.key(key);
        tui.key(KeyEvent::new(code, KeyModifiers::NONE), 10)
            .unwrap();
        let gui = &d.desktop.app;
        assert_eq!(gui.active, tui.active, "{key:?}");
        assert_eq!(gui.pane().index, tui.pane().index, "{key:?}");
        assert_eq!(
            gui.prompt.as_ref().map(|p| p.action),
            tui.prompt.as_ref().map(|p| p.action),
            "{key:?}"
        );
        assert_eq!(gui.view.is_some(), tui.view.is_some(), "{key:?}");
        if tui.prompt.is_some() || tui.view.is_some() {
            d.key(Key::Escape);
            tui.key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE), 10)
                .unwrap();
        }
    }
}
#[test]
fn desktop_create_and_trash() {
    let f = Fixture::new();
    let mut d = Driver::new(&f);
    d.click(774., 666.);
    assert_eq!(
        d.desktop.app.prompt.as_ref().unwrap().action,
        Action::Folder
    );
    d.type_text("Přílohy");
    let path = f.0.join("L/Přílohy");
    assert!(path.is_dir());
    d.key(Key::F8);
    d.type_text("ne");
    assert!(path.exists());
    assert!(d.desktop.app.failed);
    d.key(Key::Escape);
    d.key(Key::F8);
    d.type_text("ANO");
    assert!(!path.exists());
    d.key(Key::F9);
    assert!(path.exists());
    d.key(Key::Tab);
    assert_eq!(d.desktop.app.active, 1);
}
#[test]
fn desktop_drag_to_copy() {
    let f = Fixture::new();
    fs::write(f.0.join("L/čaj.txt"), "Čaj").unwrap();
    let mut d = Driver::new(&f);
    d.mouse(290., 251., true);
    d.frame(vec![Event::PointerMoved(pos2(440., 253.))]);
    d.frame(vec![Event::PointerMoved(pos2(833., 255.))]);
    d.mouse(833., 255., false);
    d.idle();
    assert_eq!(d.desktop.app.prompt.as_ref().unwrap().action, Action::Copy);
    assert!(!f.0.join("R/čaj.txt").exists());
    d.key(Key::Enter);
    for _ in 0..100 {
        if !d.desktop.app.busy() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
        d.idle();
    }
    assert_eq!(fs::read_to_string(f.0.join("R/čaj.txt")).unwrap(), "Čaj");
    assert!(f.0.join("L/čaj.txt").exists());
}
#[test]
fn desktop_double_click_and_view() {
    let f = Fixture::new();
    fs::write(f.0.join("R/a.txt"), "Obsah").unwrap();
    let mut d = Driver::new(&f);
    d.click(735., 251.);
    assert_eq!(d.desktop.app.active, 1);
    d.click(735., 251.);
    assert_eq!(d.desktop.app.opener.requested, vec![f.0.join("R/a.txt")]);
    assert!(d.desktop.app.view.is_none());
    d.key(Key::F3);
    assert_eq!(d.desktop.app.view.as_ref().unwrap().lines[0], "Obsah");
    d.key(Key::Escape);
    assert!(d.desktop.app.view.is_none());
    d.click(1090., 30.);
    assert_eq!(d.desktop.app.view.as_ref().unwrap().title, "Nápověda");
}
#[test]
fn desktop_path_find_and_conflict() {
    let f = Fixture::new();
    fs::create_dir(f.0.join("L/doklady")).unwrap();
    fs::write(f.0.join("L/rok.txt"), "2026").unwrap();
    let mut d = Driver::new(&f);
    d.click(280., 133.);
    d.type_text("doklady");
    assert_eq!(d.desktop.app.panes[0].path, f.0.join("L/doklady"));
    d.click(197., 133.);
    assert_eq!(d.desktop.app.panes[0].path, f.0.join("L"));
    d.key(Key::Slash);
    d.type_text("ROK");
    assert_eq!(d.desktop.app.panes[0].current().unwrap().name, "rok.txt");
    d.key(Key::F4);
    d.type_text("rok.txt");
    assert!(d.desktop.app.failed);
    assert_eq!(fs::read_to_string(f.0.join("L/rok.txt")).unwrap(), "2026");
}
impl Driver {
    fn modified(&mut self, key: Key, modifiers: Modifiers) {
        self.frame(vec![Event::Key {
            key,
            modifiers,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
        }]);
        self.frame(vec![Event::Key {
            key,
            modifiers,
            physical_key: Some(key),
            pressed: false,
            repeat: false,
        }]);
        self.idle()
    }
}
#[test]
fn shortcuts_and_palette() {
    let f = Fixture::new();
    let mut d = Driver::new(&f);
    d.modified(Key::T, Modifiers::CTRL);
    assert_eq!(d.desktop.app.pane().tabs.len(), 2);
    d.modified(Key::W, Modifiers::CTRL);
    assert_eq!(d.desktop.app.pane().tabs.len(), 1);
    d.modified(Key::T, Modifiers::CTRL | Modifiers::SHIFT);
    assert_eq!(d.desktop.app.pane().tabs.len(), 2);
    d.modified(Key::Tab, Modifiers::CTRL);
    assert_eq!(d.desktop.app.pane().tab, 0);
    d.modified(Key::K, Modifiers::CTRL);
    d.type_text(">Nová složka");
    assert_eq!(
        d.desktop.app.prompt.as_ref().unwrap().action,
        Action::Folder
    );
    d.type_text("Adresář");
    assert!(f.0.join("L/Adresář").exists());
    d.modified(Key::J, Modifiers::CTRL);
    assert!(d.desktop.app.light);
    d.modified(Key::B, Modifiers::CTRL);
    assert!(!d.desktop.app.sidebar);
    for (n, key) in [
        (4, Key::Num4),
        (1, Key::Num1),
        (3, Key::Num3),
        (2, Key::Num2),
    ] {
        d.modified(key, Modifiers::CTRL);
        assert_eq!(d.desktop.app.layout, n)
    }
}
#[test]
fn clipboard_and_multi() {
    let f = Fixture::new();
    for name in ["a.txt", "b.jpg"] {
        fs::write(f.0.join("L").join(name), "Hi").unwrap()
    }
    let mut d = Driver::new(&f);
    d.modified(Key::A, Modifiers::CTRL);
    assert_eq!(d.desktop.app.pane().marked.len(), 2);
    d.frame(vec![Event::Copy]);
    assert!(!d.desktop.app.quit);
    d.key(Key::Tab);
    d.frame(vec![Event::Paste("external".into())]);
    d.idle();
    assert_eq!(d.desktop.app.prompt.as_ref().unwrap().sources.len(), 2);
    d.key(Key::Enter);
    for _ in 0..100 {
        if !d.desktop.app.busy() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
        d.idle();
    }
    for name in ["a.txt", "b.jpg"] {
        assert_eq!(fs::read_to_string(f.0.join("R").join(name)).unwrap(), "Hi")
    }
}
#[test]
fn actual_thumbnail_and_preview() {
    let f = Fixture::new();
    for name in ["a.png", "b.png"] {
        image::RgbaImage::new(32, 20)
            .save(f.0.join("L").join(name))
            .unwrap();
    }
    let mut d = Driver::new(&f);
    assert!(d.desktop.app.pane().grid());
    d.modified(Key::Plus, Modifiers::CTRL);
    assert!(d.desktop.zoom > 1.);
    d.modified(Key::Num0, Modifiers::CTRL);
    assert_eq!(d.desktop.zoom, 1.);
    d.key(Key::ArrowRight);
    assert_eq!(d.desktop.app.pane().index, 2);
    d.key(Key::Space);
    assert_eq!(d.desktop.app.view.as_ref().unwrap().title, "b.png");
    d.key(Key::ArrowLeft);
    assert_eq!(d.desktop.app.view.as_ref().unwrap().title, "a.png");
    let path = f.0.join("L/a.png");
    let md = fs::metadata(&path).unwrap().modified().ok();
    for _ in 0..80 {
        if d.desktop
            .photos
            .get(&d.ctx, path.clone(), md, true)
            .is_some()
        {
            d.key(Key::Space);
            assert!(d.desktop.app.view.is_none());
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
        d.idle();
    }
    panic!("Chybí textura")
}
#[test]
fn terminal_focus() {
    let f = Fixture::new();
    let mut d = Driver::new(&f);
    d.modified(Key::T, Modifiers::ALT);
    assert!(
        d.desktop.typing && d.desktop.term.is_some(),
        "{}",
        d.desktop.app.status
    );
    d.key(Key::Q);
    assert!(!d.desktop.app.quit);
    #[cfg(windows)]
    let command = "set /a 111+111";
    #[cfg(unix)]
    let command = "echo $((111+111))";
    d.frame(vec![Event::Text(command.into())]);
    d.key(Key::Enter);
    for _ in 0..500 {
        std::thread::sleep(Duration::from_millis(10));
        let text = d
            .desktop
            .term
            .as_ref()
            .unwrap()
            .screen
            .lock()
            .unwrap()
            .screen()
            .contents();
        if text.lines().any(|line| line.trim() == "222") {
            d.modified(Key::T, Modifiers::ALT);
            assert!(!d.desktop.app.shell);
            return;
        }
    }
    panic!("Terminál neodpověděl");
}

#[test]
fn sidebar_focus_from_grid_and_enter() {
    let f = Fixture::new();
    fs::write(f.0.join("L/a.txt"), "A").unwrap();
    let mut d = Driver::new(&f);
    d.desktop.app.bookmarks = vec![f.0.join("R")];
    d.modified(Key::G, Modifiers::CTRL);
    d.modified(Key::B, Modifiers::CTRL);
    d.modified(Key::B, Modifiers::ALT);
    assert_eq!(d.desktop.app.nav.focus, Some(0));
    d.key(Key::ArrowDown);
    assert_eq!(d.desktop.app.nav.focus, Some(1));
    d.key(Key::Escape);
    assert!(d.desktop.app.nav.focus.is_none() && !d.desktop.app.sidebar);
    d.key(Key::Enter);
    assert_eq!(d.desktop.app.opener.requested, vec![f.0.join("L/a.txt")]);
    assert!(d.desktop.app.view.is_none());
    d.modified(Key::B, Modifiers::ALT);
    d.key(Key::End);
    d.key(Key::Enter);
    assert_eq!(d.desktop.app.pane().path, f.0.join("R"));
    assert!(d.desktop.app.nav.focus.is_none());
    assert_eq!(d.desktop.app.opener.requested.len(), 1);
}

#[test]
#[cfg(unix)]
fn right_click_open_with_on_other_pane() {
    let f = Fixture::new();
    fs::write(f.0.join("L/a.txt"), "L").unwrap();
    let target = f.0.join("R/b.txt");
    fs::write(&target, "R").unwrap();
    let mut d = Driver::new(&f);
    let pos = pos2(735., 251.);
    for pressed in [true, false] {
        d.frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]);
    }
    d.idle();
    let frame = d.frame(vec![]);
    let rect = frame
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            eg::Shape::Text(txt) if txt.galley.text() == "Otevřít v…" => {
                Some(txt.visual_bounding_rect())
            }
            _ => None,
        })
        .expect("Volba Otevřít v… v kontextové nabídce");
    d.click(rect.center().x, rect.center().y);
    let prompt = d.desktop.app.prompt.as_ref().unwrap();
    assert_eq!(prompt.action, Action::OpenWith);
    assert_eq!(prompt.sources, vec![target.clone()]);
    d.key(Key::Escape);
    assert!(d.desktop.app.opener.alternate.is_empty());
    assert!(d.desktop.app.prompt.is_none());
    d.modified(Key::O, Modifiers::CTRL);
    d.type_text("/bin/true");
    assert_eq!(d.desktop.app.opener.alternate[0].0, target);
    assert!(d.desktop.app.opener.requested.is_empty());
}

#[test]
fn gui_open_with_click_and_function_keys() {
    let f = Fixture::new();
    fs::write(f.0.join("L/a.txt"), "x").unwrap();
    let mut d = Driver::new(&f);
    d.modified(Key::O, Modifiers::CTRL);
    d.idle();
    let frame = d.frame(vec![]);
    let rect = frame
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            eg::Shape::Text(txt) if txt.galley.text().contains("Vždy používat tento program") => {
                Some(txt.visual_bounding_rect())
            }
            _ => None,
        })
        .expect("checkbox");
    d.click(rect.center().x, rect.center().y);
    assert!(d.desktop.app.prompt.as_ref().unwrap().remember);
    d.key(Key::F2);
    assert!(!d.desktop.app.prompt.as_ref().unwrap().remember);
    d.key(Key::F2);
    d.type_text(std::env::current_exe().unwrap().to_str().unwrap());
    assert!(d.desktop.app.associations.load("txt").unwrap().is_some());
    d.modified(Key::O, Modifiers::CTRL);
    d.key(Key::F4);
    assert!(d.desktop.app.associations.load("txt").unwrap().is_none());
    assert!(d.desktop.app.prompt.is_none());
}

#[test]
fn desktop_context_and_open_with_shortcuts() {
    let f = Fixture::new();
    fs::write(f.0.join("L/a.txt"), "test").unwrap();
    let mut d = Driver::new(&f);
    d.modified(Key::F10, Modifiers::SHIFT);
    assert!(!d.desktop.app.quit && d.desktop.app.prompt.is_none());
    d.modified(Key::O, Modifiers::ALT);
    assert_eq!(
        d.desktop.app.prompt.as_ref().unwrap().action,
        Action::Context
    );
    assert!(d
        .desktop
        .app
        .choices()
        .iter()
        .any(|(s, _)| s.starts_with("Otevřít v…") && s.ends_with("Ctrl+O")));
    d.key(Key::ArrowDown);
    d.key(Key::Enter);
    assert_eq!(
        d.desktop.app.prompt.as_ref().unwrap().action,
        Action::OpenWith
    );
    d.key(Key::Escape);
    d.modified(Key::O, Modifiers::CTRL);
    assert_eq!(
        d.desktop.app.prompt.as_ref().unwrap().action,
        Action::OpenWith
    );
    assert!(d.desktop.app.opener.alternate.is_empty());
}

#[test]
fn desktop_shortcut_settings_and_tui_share_bindings() {
    let f = Fixture::new();
    let mut d = Driver::new(&f);
    d.click(1050., 30.);
    assert!(d.desktop.app.options.is_some());
    d.key(Key::Tab);
    assert!(d.desktop.app.editor.is_some());
    d.type_text("kontextova");
    assert!(d.desktop.app.editor.as_ref().unwrap().capture);
    d.modified(Key::D, Modifiers::ALT);
    assert!(d.desktop.app.editor.as_ref().unwrap().confirming());
    d.key(Key::Enter);
    d.key(Key::Escape);
    assert!(d.desktop.app.editor.is_none());
    d.modified(Key::O, Modifiers::ALT);
    assert!(d.desktop.app.prompt.is_none());
    d.modified(Key::D, Modifiers::ALT);
    assert_eq!(
        d.desktop.app.prompt.as_ref().unwrap().action,
        Action::Context
    );
    let mut tui = f.app();
    tui.key(KeyEvent::new(K::Char('d'), KeyModifiers::ALT), 10)
        .unwrap();
    assert_eq!(tui.prompt.as_ref().unwrap().action, Action::Context);
}

#[test]
fn desktop_shortcut_capture_does_not_run_action() {
    let f = Fixture::new();
    let mut d = Driver::new(&f);
    d.key(Key::F11);
    d.key(Key::Tab);
    d.key(Key::Enter);
    d.key(Key::F10);
    assert!(!d.desktop.app.quit);
    assert!(d.desktop.app.editor.as_ref().unwrap().warning);
    d.key(Key::Escape);
    d.key(Key::Escape);
    assert!(d.desktop.app.editor.is_none());
    assert_eq!(d.desktop.app.shortcuts.label("F5"), "F5");
    assert!(!f.0.join("settings/keys.txt").exists());
}

#[test]
fn remapped_paste_fires_once() {
    let f = Fixture::new();
    let mut d = Driver::new(&f);
    d.key(Key::F11);
    d.key(Key::Tab);
    d.type_text("motiv");
    d.frame(vec![Event::Paste("x".into())]);
    assert!(d.desktop.app.editor.as_ref().unwrap().confirming());
    d.key(Key::Enter);
    d.key(Key::Escape);
    d.frame(vec![Event::Paste("x".into())]);
    d.frame(vec![Event::Key {
        key: Key::V,
        physical_key: Some(Key::V),
        modifiers: Modifiers::CTRL,
        pressed: false,
        repeat: false,
    }]);
    assert!(d.desktop.app.light);
}

#[test]
fn preferences_theme_and_session_grid_survive_desktop_start() {
    let f = Fixture::new();
    fs::write(f.0.join("L/photo.png"), "x").unwrap();
    let mut d = Driver::new(&f);
    assert!(d.desktop.app.pane().grid());
    d.modified(Key::G, Modifiers::CTRL);
    d.key(Key::F11);
    assert!(d.desktop.app.options.is_some());
    d.key(Key::ArrowRight);
    d.key(Key::Enter);
    assert!(d.desktop.app.light);
    d.key(Key::Escape);
    d.desktop.app.save_session().unwrap();
    let desktop = Desktop::new(f.resume());
    assert!(desktop.app.light && !desktop.app.pane().grid());
}

#[test]
fn language_switch_updates_visible_gui_labels_at_minimum_size() {
    let fixture = Fixture::new();
    let mut driver = Driver::new(&fixture);
    driver.screen_size = vec2(840., 510.);
    crate::i18n::set(crate::i18n::Language::English);
    driver.key(Key::F11);
    driver.key(Key::End);
    let frame = driver.frame(vec![]);
    for label in ["Settings", "General", "Language / Jazyk", "English"] {
        let text = frame
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                eg::Shape::Text(text) if text.galley.text() == label => {
                    Some((shape.clip_rect, text.visual_bounding_rect()))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Missing English label: {label}"));
        assert!(
            text.0.expand(1.).contains_rect(text.1),
            "Clipped {label}: {text:?}"
        );
    }
    driver.key(Key::Enter);
    assert_eq!(crate::i18n::current(), crate::i18n::Language::Czech);
    let frame = driver.frame(vec![]);
    for label in ["Nastavení", "Obecné", "Jazyk / Language", "Čeština"] {
        assert!(
            frame.shapes.iter().any(|shape| matches!(&shape.shape,
            eg::Shape::Text(text) if text.galley.text() == label)),
            "Missing Czech label: {label}"
        );
    }
    driver.key(Key::Enter);
    assert_eq!(crate::i18n::current(), crate::i18n::Language::English);
}

#[test]
fn cached_graphical_preview_changes_language_without_changing_selection() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("L/empty.txt"), "").unwrap();
    let mut driver = Driver::new(&fixture);
    driver.modified(Key::Num3, Modifiers::CTRL);
    assert!(driver
        .desktop
        .quick
        .as_ref()
        .unwrap()
        .2
        .contains("prázdný soubor"));
    crate::i18n::set(crate::i18n::Language::English);
    driver.frame(vec![]);
    assert_eq!(driver.desktop.quick.as_ref().unwrap().2, "(empty file)");
}
