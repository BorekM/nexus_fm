use crate::{app::App, files::*, ui};
use crossterm::event::{KeyCode, KeyCode::*, KeyEvent, KeyModifiers};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

pub(crate) struct Fixture(pub PathBuf);
impl Fixture {
    pub fn new() -> Self {
        crate::i18n::set(crate::i18n::Language::Czech);
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "NFM-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::create_dir(path.join("L")).unwrap();
        fs::create_dir(path.join("R")).unwrap();
        Self(fs::canonicalize(path).unwrap())
    }
    pub fn app(&self) -> App {
        App::startup(
            &[self.0.join("L"), self.0.join("R")],
            Some(self.0.join("settings")),
        )
        .unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
fn press(a: &mut App, key: KeyCode) {
    a.key(KeyEvent::new(key, KeyModifiers::NONE), 10).unwrap()
}
fn type_in(a: &mut App, text: &str) {
    a.paste(text);
    press(a, Enter)
}

#[test]
fn validate_names() {
    for s in [
        "", "..", ".", "a/b", "a\\b", "a:", "B.", "B ", "NUL.txt", "aux", "com1", "LPT9", "ab\n",
    ] {
        assert!(valid_name(s).is_err(), "{s}")
    }
    for s in [".env", "léto 26", "žluťoučký", "🦊.txt", "company"] {
        assert!(valid_name(s).is_ok())
    }
}
#[test]
fn no_overwrite() {
    let f = Fixture::new();
    let src = f.0.join("first");
    let dst = f.0.join("second");
    fs::write(&src, "a").unwrap();
    fs::write(&dst, "b").unwrap();
    assert!(move_to(&src, &dst).is_err());
    assert!(copy(&src, &dst, &Progress::default()).is_err());
    assert_eq!(fs::read(&dst).unwrap(), b"b");
    assert_eq!(fs::read(&src).unwrap(), b"a");
}
#[test]
fn recursive_copy_and_move() {
    let f = Fixture::new();
    let src = f.0.join("L");
    let dst = f.0.join("R/nová");
    fs::create_dir(src.join("uvnitř")).unwrap();
    fs::write(src.join("uvnitř/řeka"), vec![1; 300000]).unwrap();
    let p = Progress::default();
    copy(&src, &dst, &p).unwrap();
    assert_eq!(p.bytes.load(Ordering::Relaxed), 300000);
    assert_eq!(fs::read(dst.join("uvnitř/řeka")).unwrap(), vec![1; 300000]);
    move_to(&dst, &f.0.join("done")).unwrap();
    assert!(!dst.exists());
    assert!(src.exists());
    assert!(copy(&src, &src.join("uvnitř/cíl"), &p).is_err());
}
#[test]
fn cancel_copy() {
    let f = Fixture::new();
    let p = Progress::default();
    p.cancel.store(true, Ordering::Relaxed);
    let dst = f.0.join("R/dst");
    assert!(copy(&f.0.join("L"), &dst, &p).is_err());
    assert!(!dst.exists())
}
#[test]
fn create_rename_and_move() {
    let f = Fixture::new();
    let mut a = f.app();
    press(&mut a, F(4));
    type_in(&mut a, "ř");
    press(&mut a, F(2));
    press(&mut a, Backspace);
    type_in(&mut a, "nový");
    press(&mut a, F(6));
    press(&mut a, Enter);
    assert!(f.0.join("R/nový").is_file());
    assert!(!f.0.join("L/nový").exists());
    press(&mut a, Tab);
    press(&mut a, F(7));
    type_in(&mut a, "složka");
    press(&mut a, Enter);
    assert!(a.panes[1].path.ends_with("složka"));
    press(&mut a, Backspace);
    assert_eq!(a.panes[1].path, f.0.join("R"));
}
#[test]
fn trash_confirmation_and_recovery() {
    let f = Fixture::new();
    let path = f.0.join("L/a");
    fs::write(&path, "data").unwrap();
    let mut a = f.app();
    press(&mut a, F(8));
    press(&mut a, Esc);
    assert!(path.exists());
    press(&mut a, F(8));
    type_in(&mut a, "ano");
    assert!(!path.exists());
    fs::write(&path, "new").unwrap();
    assert!(a.key(KeyEvent::new(F(9), KeyModifiers::NONE), 12).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"new");
    fs::remove_file(&path).unwrap();
    press(&mut a, F(9));
    assert_eq!(fs::read(&path).unwrap(), b"data");
}
#[test]
fn preview_limits_and_control_codes() {
    let f = Fixture::new();
    let path = f.0.join("L/a");
    fs::write(&path, b"a\0b").unwrap();
    assert!(preview(&path).is_err());
    fs::write(&path, vec![b'a'; 90000]).unwrap();
    assert_eq!(preview(&path).unwrap()[0].len(), 65536);
    assert!(!ui::clean("foo\x1b[2J").contains('\x1b'));
}
#[cfg(unix)]
#[test]
fn links_never_followed_by_copy_or_trash_bin() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    symlink(f.0.join("R"), f.0.join("L/.NFM-trash")).unwrap();
    let p = f.0.join("L/test");
    fs::write(&p, "hello").unwrap();
    assert!(trash(&p).is_err());
    assert!(copy(&f.0.join("L"), &f.0.join("new"), &Progress::default()).is_err());
    assert!(!f.0.join("new").exists());
    assert!(p.exists())
}
#[test]
fn draw_at_minimum_size() {
    let f = Fixture::new();
    let mut app = f.app();
    for (w, h) in [(0, 0), (1, 4), (53, 10), (54, 11), (80, 24), (120, 30)] {
        let mut out = Vec::new();
        ui::draw(&mut out, &mut app, w, h).unwrap();
        if w >= 54 {
            assert!(String::from_utf8_lossy(&out).contains(crate::identity::NAME))
        }
    }
}
#[test]
fn about_dialog_preserves_session_and_can_be_found_in_palette() {
    let f = Fixture::new();
    let mut app = f.app();
    let path = app.pane().path.clone();
    app.command("Ctrl+K", 20).unwrap();
    app.paste(">O aplikaci");
    assert_eq!(app.choices().len(), 1);
    press(&mut app, Enter);
    let view = app.view.as_ref().unwrap();
    assert_eq!(view.title, "O aplikaci Nexus FM");
    assert!(view
        .lines
        .iter()
        .any(|l| l.contains(crate::identity::VERSION)));
    assert!(view.lines.iter().any(|l| l.contains("GPL-3.0-only")));
    assert!(view.file.is_none());
    let mut screen = Vec::new();
    ui::draw(&mut screen, &mut app, 80, 24).unwrap();
    assert!(String::from_utf8_lossy(&screen).contains("O aplikaci Nexus FM"));
    press(&mut app, Esc);
    assert!(app.view.is_none());
    assert_eq!(app.pane().path, path);
    app.shortcut(crate::identity::ABOUT_KEY, 20).unwrap();
    assert!(app.view.is_some());
    press(&mut app, Enter);
    assert!(app.view.is_none());
    assert!(!app.quit);
}
#[test]
fn batch_copy_conflict() {
    let f = Fixture::new();
    for name in ["a", "b"] {
        fs::write(f.0.join("L").join(name), "data").unwrap()
    }
    fs::write(f.0.join("R/b"), "safe").unwrap();
    let mut a = f.app();
    a.command("Ctrl+A", 10).unwrap();
    press(&mut a, F(5));
    assert!(a.key(KeyEvent::new(Enter, KeyModifiers::NONE), 10).is_err());
    assert!(!f.0.join("R/a").exists());
    assert_eq!(fs::read(f.0.join("R/b")).unwrap(), b"safe");
}
#[test]
fn hidden_mask_move_undo() {
    let f = Fixture::new();
    for name in [".env", "pic.JPG", "info.txt"] {
        fs::write(f.0.join("L").join(name), "file").unwrap()
    }
    let mut a = f.app();
    assert_eq!(a.pane().items.len(), 3);
    for c in ["Ctrl+H", "Ctrl+M"] {
        a.command(c, 10).unwrap()
    }
    assert_eq!(a.pane().items.len(), 4);
    type_in(&mut a, "*.jpg");
    assert_eq!(a.pane().marked.len(), 1);
    for c in ["Ctrl+X", "Tab", "Ctrl+V"] {
        a.command(c, 10).unwrap()
    }
    press(&mut a, Enter);
    assert!(f.0.join("R/pic.JPG").exists());
    a.command("Ctrl+Z", 10).unwrap();
    assert!(f.0.join("L/pic.JPG").exists());
    a.command("Ctrl+4", 10).unwrap();
    for _ in 0..4 {
        press(&mut a, Tab);
        ui::draw(&mut Vec::new(), &mut a, 110, 30).unwrap()
    }
}

#[test]
fn tui_layouts_resize_and_shortcuts() {
    let f = Fixture::new();
    for i in 0..15 {
        fs::write(f.0.join(format!("L/{i}.txt")), "Text").unwrap()
    }
    let mut a = f.app();
    let mut screen = ui::Screen::default();
    for k in ['4', '2', '1', '3', '2'] {
        press(&mut a, Char(k));
        assert_eq!(a.layout, k.to_digit(10).unwrap() as usize);
        for (w, h) in [
            (144, 32),
            (54, 11),
            (105, 15),
            (106, 16),
            (55, 18),
            (86, 26),
        ] {
            for _ in 0..2 {
                let mut out = vec![];
                screen.draw(&mut out, &mut a, w, h).unwrap();
                assert_eq!(
                    String::from_utf8_lossy(&out).contains("RYCHLÝ PŘÍSTUP"),
                    w >= 106 && h >= 16
                );
                a.command("Ctrl+G", screen.page).unwrap();
            }
        }
    }
    for ch in ['j', 'm'] {
        a.key(KeyEvent::new(Char(ch), KeyModifiers::ALT), 12)
            .unwrap()
    }
    assert!(a.light);
    type_in(&mut a, "*.txt");
    assert_eq!(a.pane().marked.len(), 15);
    a.key(KeyEvent::new(Char('i'), KeyModifiers::ALT), 12)
        .unwrap();
    assert!(a.pane().marked.is_empty());
    a.command("Ctrl+G", 12).unwrap();
    screen.draw(&mut Vec::new(), &mut a, 100, 24).unwrap();
    press(&mut a, Down);
    assert_eq!(a.pane().index, 3);
    press(&mut a, Left);
    assert_eq!(a.pane().index, 2);
}
#[test]
fn tui_mouse_targets_and_modal() {
    use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
    let f = Fixture::new();
    fs::create_dir(f.0.join("L/Music")).unwrap();
    let mut a = f.app();
    let mut screen = ui::Screen::default();
    let mut click = |app: &mut App, x, y, button| {
        screen.draw(&mut Vec::new(), app, 100, 24).unwrap();
        screen
            .mouse(
                app,
                MouseEvent {
                    kind: MouseEventKind::Down(button),
                    column: x,
                    row: y,
                    modifiers: KeyModifiers::NONE,
                },
            )
            .unwrap()
    };
    click(&mut a, 5, 5, MouseButton::Middle);
    assert_eq!(a.pane().tabs.len(), 2);
    assert!(a.pane().path.ends_with("Music"));
    click(&mut a, 4, 1, MouseButton::Left);
    assert_eq!(a.pane().tab, 0);
    click(&mut a, 6, 5, MouseButton::Right);
    assert_eq!(a.pane().marked.len(), 1);
    click(&mut a, 50, 0, MouseButton::Left);
    assert_eq!(
        a.prompt.as_ref().unwrap().action,
        crate::app::Action::Palette
    );
    click(&mut a, 75, 5, MouseButton::Left);
    assert_eq!(a.active, 0);
    press(&mut a, Esc);
    click(&mut a, 75, 5, MouseButton::Left);
    assert_eq!(a.active, 1);
}
#[cfg(feature = "gui")]
#[test]
fn tui_live_preview_text_and_picture() {
    let f = Fixture::new();
    fs::write(f.0.join("L/a.txt"), "Obsah náhledu").unwrap();
    image::RgbImage::from_pixel(100, 50, image::Rgb([255, 255, 255]))
        .save(f.0.join("L/b.png"))
        .unwrap();
    let mut a = f.app();
    press(&mut a, Char('3'));
    let mut screen = ui::Screen::default();
    for target in [
        "Obsah náhledu",
        if crossterm::style::Colored::ansi_color_disabled() {
            "███"
        } else {
            "▀"
        },
    ] {
        let mut out = vec![];
        for _ in 0..150 {
            out.clear();
            screen.draw(&mut out, &mut a, 120, 23).unwrap();
            if !screen.preview.waiting {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5))
        }
        let mut vt = vt100::Parser::new(23, 120, 0);
        vt.process(&out);
        let text = vt.screen().contents();
        assert!(text.contains("NÁHLED") && text.contains(target), "{text}");
        press(&mut a, Down);
    }
}

#[test]
fn keyboard_sidebar_overlay_and_return() {
    let f = Fixture::new();
    for name in ["a.txt", "b.txt"] {
        fs::write(f.0.join("L").join(name), "Hi").unwrap()
    }
    let mut a = f.app();
    a.bookmarks = (0..35).map(|i| f.0.join(format!("Place{i}"))).collect();
    a.bookmarks.push(f.0.join("R"));
    a.command("Ctrl+B", 12).unwrap();
    press(&mut a, Insert);
    let initial = (a.pane().index, a.pane().marked.clone());
    let alt_b = KeyEvent::new(Char('b'), KeyModifiers::ALT);
    a.key(alt_b, 12).unwrap();
    assert_eq!(a.nav.focus, Some(0));
    press(&mut a, Down);
    assert_eq!(a.nav.focus, Some(1));
    press(&mut a, End);
    let mut out = vec![];
    ui::draw(&mut out, &mut a, 54, 11).unwrap();
    assert!(String::from_utf8_lossy(&out).contains("▶ R"));
    press(&mut a, F(8));
    assert!(a.prompt.is_none());
    press(&mut a, Esc);
    assert!(a.nav.focus.is_none() && !a.sidebar);
    assert_eq!(initial, (a.pane().index, a.pane().marked.clone()));
    a.key(alt_b, 12).unwrap();
    press(&mut a, End);
    press(&mut a, Up);
    assert!(a.key(KeyEvent::new(Enter, KeyModifiers::NONE), 12).is_err());
    assert!(a.nav.focus.is_some());
    press(&mut a, Down);
    press(&mut a, Enter);
    assert_eq!(a.pane().path, f.0.join("R"));
    assert!(a.nav.focus.is_none() && a.view.is_none() && a.opener.requested.is_empty());
}

#[test]
fn open_is_separate_from_preview_and_prompts() {
    let f = Fixture::new();
    let path = f.0.join("L/Žlutá & bílá.txt");
    fs::write(&path, "Obsah").unwrap();
    let mut a = f.app();
    for key in [Char(' '), F(3)] {
        press(&mut a, key);
        assert!(a.view.is_some());
        press(&mut a, Esc);
    }
    press(&mut a, F(2));
    press(&mut a, Esc);
    assert!(a.opener.requested.is_empty());
    press(&mut a, Enter);
    assert!(a.view.is_none());
    assert_eq!(a.opener.requested, vec![path.clone()]);
    fs::remove_file(&path).unwrap();
    assert!(a.key(KeyEvent::new(Enter, KeyModifiers::NONE), 12).is_err());
    assert_eq!(a.opener.requested.len(), 1);
}

#[test]
fn open_with_rejects_directory() {
    let f = Fixture::new();
    fs::create_dir(f.0.join("L/photos")).unwrap();
    let mut a = f.app();
    assert!(a.command("Ctrl+O", 12).is_err());
    a.command("Alt+O", 12).unwrap();
    assert!(!a.choices().iter().any(|(s, _)| s.contains("Ctrl+O")));
    assert!(a.opener.alternate.is_empty());
}
#[test]
#[cfg(unix)]
fn open_with_uses_cursor_not_marks_and_retries() {
    use crate::chooser::{Application, Program};
    let f = Fixture::new();
    for file in ["a.txt", "b.txt"] {
        fs::write(f.0.join("L").join(file), "demo").unwrap()
    }
    let mut a = f.app();
    press(&mut a, Insert);
    a.key(KeyEvent::new(Char('o'), KeyModifiers::CONTROL), 10)
        .unwrap();
    a.paste("/missing/NFM/test");
    assert!(a.key(KeyEvent::new(Enter, KeyModifiers::NONE), 10).is_err());
    assert!(a.prompt.is_some() && a.opener.alternate.is_empty());
    let p = a.prompt.as_mut().unwrap();
    p.input.clear();
    p.apps = vec![Application {
        name: "Editor".into(),
        program: Program::Desktop("/tmp/unit-test.desktop".into()),
    }];
    type_in(&mut a, "eDiT");
    assert!(a.prompt.is_none());
    assert!(a.opener.requested.is_empty());
    assert_eq!(a.pane().marked.len(), 1);
    let (path, program) = &a.opener.alternate[0];
    assert_eq!(path, &f.0.join("L/b.txt"));
    assert!(matches!(program,Program::Desktop(d) if d.ends_with("unit-test.desktop")));
}

#[test]
fn association_store_and_extension_rules() {
    use crate::{associations::extension, chooser::Program};
    let f = Fixture::new();
    let a = f.app();
    for name in ["README", ".bashrc", "file."] {
        assert!(extension(std::path::Path::new(name)).is_none());
    }
    assert_eq!(
        extension(std::path::Path::new("x.tar.GZ")).as_deref(),
        Some("gz")
    );
    let program = Program::Executable(std::env::current_exe().unwrap());
    a.associations.save("txt", &program).unwrap();
    assert_eq!(f.app().associations.load("txt").unwrap(), Some(program));
    assert_eq!(f.app().associations.load("md").unwrap(), None);
    a.associations.clear("txt").unwrap();
    assert!(f.app().associations.load("txt").unwrap().is_none());
}
#[test]
fn open_with_remembers_only_after_success_and_can_reset() {
    use crate::chooser::Program;
    let f = Fixture::new();
    fs::write(f.0.join("L/a.TxT"), "L").unwrap();
    let path = f.0.join("R/b.TXT");
    fs::write(&path, "R").unwrap();
    let mut a = f.app();
    a.key(KeyEvent::new(F(10), KeyModifiers::SHIFT), 12)
        .unwrap();
    assert!(a.prompt.is_none());
    a.command("Ctrl+O", 12).unwrap();
    press(&mut a, F(2));
    press(&mut a, Esc);
    assert_eq!(a.associations.load("txt").unwrap(), None);
    a.command("Ctrl+O", 12).unwrap();
    assert!(!a.prompt.as_ref().unwrap().remember);
    press(&mut a, F(2));
    a.paste(f.0.join("missing").to_str().unwrap());
    assert!(a.key(KeyEvent::new(Enter, KeyModifiers::NONE), 12).is_err());
    assert_eq!(a.associations.load("txt").unwrap(), None);
    a.prompt.as_mut().unwrap().input.clear();
    let exe = std::env::current_exe().unwrap();
    type_in(&mut a, exe.to_str().unwrap());
    let mut b = f.app();
    press(&mut b, Tab);
    press(&mut b, Enter);
    assert_eq!(
        b.opener.alternate,
        vec![(path.clone(), Program::Executable(exe))]
    );
    b.command("Ctrl+O", 12).unwrap();
    let p = b.prompt.as_ref().unwrap();
    assert!(p.saved.is_some() && !p.remember);
    press(&mut b, F(4));
    assert!(b.prompt.is_none() && b.opener.alternate.len() == 1);
    press(&mut b, Enter);
    assert_eq!(b.opener.requested, vec![path]);
}
#[test]
fn extensionless_open_with_is_one_shot() {
    let f = Fixture::new();
    fs::write(f.0.join("L/README"), "x").unwrap();
    let mut a = f.app();
    a.command("Ctrl+O", 12).unwrap();
    press(&mut a, F(2));
    assert!(!a.prompt.as_ref().unwrap().remember);
    type_in(&mut a, std::env::current_exe().unwrap().to_str().unwrap());
    press(&mut a, Enter);
    assert_eq!(a.opener.requested.len(), 1);
    assert_eq!(a.opener.alternate.len(), 1);
}
#[test]
fn tui_open_with_toggle_and_reset_at_minimum_size() {
    use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
    let f = Fixture::new();
    fs::write(f.0.join("L/a.txt"), "x").unwrap();
    let mut a = f.app();
    let mut screen = ui::Screen::default();
    let mut click = |app: &mut App| {
        screen.draw(&mut Vec::new(), app, 54, 11).unwrap();
        screen
            .mouse(
                app,
                MouseEvent {
                    kind: MouseEventKind::Down(MouseButton::Left),
                    column: 10,
                    row: 7,
                    modifiers: KeyModifiers::NONE,
                },
            )
            .unwrap();
    };
    a.command("Ctrl+O", 12).unwrap();
    click(&mut a);
    assert!(a.prompt.as_ref().unwrap().remember);
    type_in(&mut a, std::env::current_exe().unwrap().to_str().unwrap());
    a.command("Ctrl+O", 12).unwrap();
    click(&mut a);
    assert!(a.prompt.is_none() && a.associations.load("txt").unwrap().is_none());
}

#[test]
fn tui_keyboard_and_mouse_context_shortcuts() {
    use crate::app::Action;
    use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
    let f = Fixture::new();
    fs::write(f.0.join("L/a.txt"), "test").unwrap();
    let mut a = f.app();
    a.key(KeyEvent::new(Char('o'), KeyModifiers::ALT), 12)
        .unwrap();
    assert_eq!(a.prompt.as_ref().unwrap().action, Action::Context);
    press(&mut a, Esc);
    let mut screen = ui::Screen::default();
    screen.draw(&mut Vec::new(), &mut a, 100, 24).unwrap();
    screen
        .mouse(
            &mut a,
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Right),
                column: 6,
                row: 5,
                modifiers: KeyModifiers::ALT,
            },
        )
        .unwrap();
    assert_eq!(a.prompt.as_ref().unwrap().action, Action::Context);
    press(&mut a, Down);
    press(&mut a, Enter);
    assert_eq!(a.prompt.as_ref().unwrap().action, Action::OpenWith);
    assert!(a.opener.alternate.is_empty());
}

#[test]
fn shortcut_swap_is_explicit_and_resettable() {
    let f = Fixture::new();
    fs::write(f.0.join("L/a.txt"), "test").unwrap();
    let mut a = f.app();
    press(&mut a, F(11));
    press(&mut a, Tab);
    type_in(&mut a, "kontextova");
    a.key(KeyEvent::new(Char('o'), KeyModifiers::CONTROL), 10)
        .unwrap();
    assert!(a.editor.as_ref().unwrap().warning);
    assert_eq!(a.shortcuts.label("Alt+O"), "Alt+O");
    press(&mut a, Enter);
    press(&mut a, Esc);
    let mut b = f.app();
    assert_eq!(b.shortcuts.label("Alt+O"), "Ctrl+O");
    assert_eq!(b.shortcuts.label("Ctrl+O"), "Alt+O");
    b.key(KeyEvent::new(Char('o'), KeyModifiers::CONTROL), 10)
        .unwrap();
    assert_eq!(
        b.prompt.as_ref().unwrap().action,
        crate::app::Action::Context
    );
    assert!(b
        .choices()
        .iter()
        .any(|(s, _)| s.starts_with("Otevřít v…") && s.ends_with("Alt+O")));
    press(&mut b, Down);
    press(&mut b, Enter);
    assert_eq!(
        b.prompt.as_ref().unwrap().action,
        crate::app::Action::OpenWith
    );
    press(&mut b, Esc);
    press(&mut b, F(11));
    press(&mut b, Tab);
    b.paste("kontextova");
    press(&mut b, F(2));
    press(&mut b, Enter);
    assert_eq!(f.app().shortcuts.label("Ctrl+O"), "Ctrl+O");
    assert_eq!(f.app().shortcuts.label("Alt+O"), "Alt+O");
}

#[test]
fn shortcut_editor_palette_legacy_disable_and_reset() {
    let f = Fixture::new();
    let file = f.0.join("settings/keys.txt");
    fs::create_dir(file.parent().unwrap()).unwrap();
    fs::write(&file, "# moje zkratky\nAlt+F=Ctrl+F\ncustom=unknown\n").unwrap();
    let mut a = f.app();
    a.command("Ctrl+K", 10).unwrap();
    type_in(&mut a, ">Nastavení");
    press(&mut a, Tab);
    assert!(a.editor.is_some());
    press(&mut a, Delete);
    press(&mut a, Enter);
    assert_eq!(a.shortcuts.label("F5"), "—");
    assert!(fs::read_to_string(&file).unwrap().contains("Alt+F=Ctrl+F"));
    press(&mut a, Esc);
    press(&mut a, F(5));
    assert!(a.prompt.is_none());
    press(&mut a, F(11));
    press(&mut a, Tab);
    press(&mut a, F(9));
    press(&mut a, Esc);
    assert_eq!(a.shortcuts.label("F5"), "—");
    press(&mut a, F(9));
    press(&mut a, Enter);
    assert_eq!(f.app().shortcuts.label("F5"), "F5");
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "# moje zkratky\ncustom=unknown\n"
    );
}

#[test]
fn shortcut_external_change_is_not_overwritten() {
    let f = Fixture::new();
    let mut a = f.app();
    let file = f.0.join("settings/keys.txt");
    press(&mut a, F(11));
    press(&mut a, Tab);
    press(&mut a, Enter);
    press(&mut a, F(11));
    assert!(a.editor.as_ref().unwrap().warning);
    a.key(KeyEvent::new(Char('d'), KeyModifiers::ALT), 10)
        .unwrap();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "Alt+D=Ctrl+F\n").unwrap();
    press(&mut a, Enter);
    assert!(a.editor.as_ref().unwrap().warning);
    assert_eq!(a.shortcuts.label("F5"), "F5");
    assert_eq!(fs::read_to_string(file).unwrap(), "Alt+D=Ctrl+F\n");
}

#[test]
fn tui_settings_minimum_size_mouse_and_navigation() {
    use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
    let f = Fixture::new();
    let mut a = f.app();
    let mut screen = ui::Screen::default();
    let mut click = |app: &mut App, x, y| {
        let mut buf = vec![];
        screen.draw(&mut buf, app, 54, 11).unwrap();
        screen
            .mouse(
                app,
                MouseEvent {
                    kind: MouseEventKind::Down(MouseButton::Left),
                    column: x,
                    row: y,
                    modifiers: KeyModifiers::NONE,
                },
            )
            .unwrap();
    };
    click(&mut a, 49, 0);
    assert!(a.options.is_some());
    click(&mut a, 49, 0);
    assert!(a.editor.is_some());
    click(&mut a, 6, 3);
    assert!(a.editor.as_ref().unwrap().capture);
    a.key(KeyEvent::new(Char('y'), KeyModifiers::CONTROL), 10)
        .unwrap();
    click(&mut a, 4, 9);
    assert_eq!(a.shortcuts.label("F5"), "Ctrl+Y");
    press(&mut a, End);
    ui::draw(&mut Vec::new(), &mut a, 54, 11).unwrap();
    press(&mut a, Esc);
    assert!(a.editor.is_none());
}

#[test]
fn terminal_fallback_collision_warns_and_can_be_reversed() {
    let f = Fixture::new();
    let mut a = f.app();
    press(&mut a, F(11));
    press(&mut a, Tab);
    type_in(&mut a, "kontextova");
    let alt_j = KeyEvent::new(Char('j'), KeyModifiers::ALT);
    a.key(alt_j, 10).unwrap();
    let editor = a.editor.as_ref().unwrap();
    assert!(editor.warning && editor.message.contains("motiv"));
    press(&mut a, Enter);
    press(&mut a, Esc);
    a.key(alt_j, 10).unwrap();
    assert_eq!(
        a.prompt.as_ref().unwrap().action,
        crate::app::Action::Context
    );
    press(&mut a, Esc);
    press(&mut a, F(11));
    press(&mut a, Tab);
    a.paste("kontextova");
    press(&mut a, F(2));
    press(&mut a, Enter);
    press(&mut a, Esc);
    a.key(alt_j, 10).unwrap();
    assert!(a.light);
}

impl Fixture {
    pub fn resume(&self) -> App {
        App::startup(&[], Some(self.0.join("settings"))).unwrap()
    }
}
#[test]
fn renamed_app_preserves_previous_data() {
    let f = Fixture::new();
    let current = f.0.join("NFM");
    let old = f.0.join("nexus-fm");
    assert_eq!(crate::app::config_in(&f.0), current);
    fs::create_dir(&old).unwrap();
    assert_eq!(crate::app::config_in(&f.0), old);
    fs::create_dir(&current).unwrap();
    assert_eq!(crate::app::config_in(&f.0), current);

    f.app().save_session().unwrap();
    let path = f.0.join("settings/session.v1");
    let saved = fs::read_to_string(&path).unwrap();
    assert!(saved.starts_with("NFM-SESSION1 "));
    fs::write(path, saved.replacen("NFM-SESSION1", "NEXUS1", 1)).unwrap();
    assert!(f.resume().restored);

    let legacy = f.0.join(".nexus-trash");
    fs::create_dir(&legacy).unwrap();
    assert_eq!(trash_location(&f.0), legacy);
    let item = legacy.join("file");
    fs::write(&item, "data").unwrap();
    assert!(trash(&item).is_err());
    assert!(item.exists());
    fs::create_dir(f.0.join(BIN)).unwrap();
    assert_eq!(trash_location(&f.0), f.0.join(BIN));
}
#[test]
fn session_restores_four_panes_tabs_and_cursor_not_operations() {
    let f = Fixture::new();
    let dir = f.0.join("L/Žluťoučký kůň");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("a"), "A").unwrap();
    fs::write(dir.join("b"), "BB").unwrap();
    let mut a = f.app();
    for k in ["Ctrl+4", "Ctrl+J", "Ctrl+B", "Tab", "Tab", "Tab", "Ctrl+T"] {
        a.command(k, 12).unwrap()
    }
    a.go(&dir).unwrap();
    for k in [
        "Ctrl+G", "Alt+S", "Ctrl+H", "Home", "Insert", "Ctrl+C", "F2",
    ] {
        a.command(k, 12).unwrap()
    }
    let cursor = a.pane().current().unwrap().name.clone();
    a.save_session().unwrap();
    let b = f.resume();
    assert!(b.restored && b.light && !b.sidebar);
    assert_eq!((b.panes.len(), b.layout, b.active), (4, 4, 3));
    assert_eq!((b.pane().tabs.len(), b.pane().tab), (2, 1));
    assert!(b.pane().grid() && b.pane().hidden && b.pane().sort == 1);
    assert_eq!(b.pane().current().unwrap().name, cursor);
    assert_eq!(b.pane().path, dir);
    assert_eq!(b.pane().tabs[0].path, f.0.join("R"));
    assert!(b.pane().marked.is_empty() && b.prompt.is_none() && !b.shell && b.view.is_none());
    let c = f.app();
    assert!(!c.restored);
    assert_eq!(c.pane().path, f.0.join("L"));
}
#[test]
fn session_missing_directory_and_corruption_are_recoverable() {
    let f = Fixture::new();
    let mut a = f.app();
    let missing = f.0.join("L/lost");
    fs::create_dir(&missing).unwrap();
    a.panes[0].new_tab(&missing).unwrap();
    a.panes[0].new_tab(&f.0.join("R")).unwrap();
    a.panes[0].switch(1).unwrap();
    a.save_session().unwrap();
    fs::remove_dir(&missing).unwrap();
    let b = f.resume();
    assert!(b.restored);
    assert_eq!(b.pane().tabs.len(), 2);
    assert_eq!(b.pane().path, f.0.join("L"));
    assert!(b.status.contains("dostupné"));
    fs::write(f.0.join("settings/session.v1"), "NFM-SESSION1 4 99 0 0 2\n").unwrap();
    let c = f.resume();
    assert!(!c.restored);
    assert_eq!(c.layout, 2);
    assert_eq!(c.panes.len(), 2);
}
#[test]
fn session_disable_forgets_paths_and_honors_default_folders() {
    let f = Fixture::new();
    let mut a = f.app();
    a.save_session().unwrap();
    let older = f.resume();
    let path = f.0.join("settings/session.v1");
    press(&mut a, F(11));
    press(&mut a, Enter);
    press(&mut a, Esc);
    assert!(a.prefs.restore && path.is_file());
    press(&mut a, Enter);
    press(&mut a, Enter);
    assert!(!a.prefs.restore && !path.exists());
    press(&mut a, Down);
    press(&mut a, Enter);
    press(&mut a, Enter);
    press(&mut a, Esc);
    a.go(&f.0).unwrap();
    a.save_session().unwrap();
    older.save_session().unwrap();
    assert!(!path.exists());
    let b = f.resume();
    assert!(!b.restored);
    assert_eq!(b.panes[0].path, f.0.join("L"));
    assert_eq!(b.panes[1].path, f.0.join("R"));
}
#[cfg(unix)]
#[test]
fn session_roundtrip_non_unicode_path() {
    use std::os::unix::ffi::OsStringExt;
    let f = Fixture::new();
    let path =
        f.0.join(std::ffi::OsString::from_vec(b"test\n\xff".to_vec()));
    fs::create_dir(&path).unwrap();
    let mut a = f.app();
    a.go(&path).unwrap();
    a.save_session().unwrap();
    assert_eq!(f.resume().pane().path, path);
}

#[test]
fn preference_pages_copy_safety_and_profiles() {
    let f = Fixture::new();
    for file in ["L/a.txt", "R/a.txt", "R/a (2).txt"] {
        fs::write(f.0.join(file), "test").unwrap()
    }
    let mut a = f.app();
    press(&mut a, F(11));
    for n in 0..crate::preferences::SECTIONS.len() {
        a.pref_section(n);
        ui::draw(&mut Vec::new(), &mut a, 54, 11).unwrap();
    }
    a.pref_section(5);
    press(&mut a, Enter);
    press(&mut a, Down);
    press(&mut a, Enter);
    press(&mut a, Esc);
    let mut a = f.app();
    assert!(a.command("F8", 12).is_err());
    press(&mut a, F(5));
    assert_eq!(a.prompt.as_ref().unwrap().input, "a (3).txt");
    press(&mut a, Esc);
    a.open_preferences();
    a.pref_section(1);
    press(&mut a, Enter);
    assert!(a.light);
    a.pref_section(6);
    press(&mut a, Enter);
    press(&mut a, Enter);
    let profile = f.0.join("L/NFM-profile.nfm");
    assert!(profile.exists());
    a.pref_section(1);
    press(&mut a, Enter);
    assert!(!a.light);
    a.pref_section(6);
    press(&mut a, Down);
    press(&mut a, Enter);
    press(&mut a, Enter);
    assert!(a.light);
    assert!(f.app().light);
    fs::write(profile, "NFM1 1 32 999").unwrap();
    press(&mut a, Enter);
    press(&mut a, Enter);
    assert!(a.options.as_ref().unwrap().failed);
    assert!(f.app().light);
}

#[test]
fn preferences_associations_clear_only_on_confirmation() {
    let f = Fixture::new();
    let mut a = f.app();
    let exe = crate::chooser::Program::Executable(std::env::current_exe().unwrap());
    for ext in ["txt", "md"] {
        a.associations.save(ext, &exe).unwrap()
    }
    a.open_preferences();
    a.pref_section(3);
    assert_eq!(a.pref_rows()[0].name, ".md");
    press(&mut a, Enter);
    press(&mut a, Esc);
    assert!(a.associations.load("md").unwrap().is_some());
    press(&mut a, Enter);
    press(&mut a, Enter);
    assert!(a.associations.load("md").unwrap().is_none());
    assert!(a.associations.load("txt").unwrap().is_some());
}
