mod app;
mod associations;
mod chooser;
mod configuration;
mod files;
#[cfg(feature = "gui")]
mod gui;
mod i18n;
#[cfg(feature = "gui")]
mod icons;
mod identity;
mod navigation;
mod opener;
mod peek;
#[cfg(feature = "gui")]
mod photos;
mod preferences;
mod session;
#[cfg(feature = "gui")]
mod shell;
mod shortcuts;
#[cfg(test)]
mod stability_tests;
mod storage;
#[cfg(test)]
mod tests;
mod ui;
mod updates;
#[cfg(windows)]
mod windows_apps;
#[cfg(windows)]
mod windows_instance;

use app::App;
use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyEventKind},
    execute,
    style::ResetColor,
    terminal::{self, DisableLineWrap, EnableLineWrap, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::{
    env,
    io::{self, IsTerminal},
    path::PathBuf,
    time::Duration,
};

struct Terminal;
impl Drop for Terminal {
    fn drop(&mut self) {
        restore()
    }
}
fn restore() {
    #[cfg(unix)]
    let _ = execute!(io::stdout(), event::DisableBracketedPaste);
    let _ = execute!(
        io::stdout(),
        event::DisableMouseCapture,
        ResetColor,
        EnableLineWrap,
        Show,
        LeaveAlternateScreen
    );
    let _ = terminal::disable_raw_mode();
}

fn run(mut app: App) -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(files::error(crate::i18n::text(
            "Spusť Nexus FM v interaktivním terminálu.",
        )));
    }
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore();
        previous(info)
    }));
    terminal::enable_raw_mode()?;
    let _terminal = Terminal;
    let mut stdout = io::stdout();
    execute!(
        stdout,
        EnterAlternateScreen,
        Hide,
        DisableLineWrap,
        event::EnableMouseCapture
    )?;
    #[cfg(unix)]
    execute!(stdout, event::EnableBracketedPaste)?;
    let mut screen = ui::Screen::default();
    let mut redraw = true;
    while !app.quit {
        let failed_open = app.poll();
        redraw |= failed_open;
        if app.shell {
            app.shell = false;
            restore();
            let shell = app.prefs.shell_name();
            let result = std::process::Command::new(shell)
                .current_dir(&app.pane().path)
                .status();
            terminal::enable_raw_mode()?;
            execute!(
                stdout,
                EnterAlternateScreen,
                Hide,
                DisableLineWrap,
                event::EnableMouseCapture
            )?;
            #[cfg(unix)]
            execute!(stdout, event::EnableBracketedPaste)?;
            screen.preview.reset();
            app.refresh(None);
            if let Err(e) = result {
                app.fail(e)
            }
        }
        let (w, h) = terminal::size()?;
        if redraw || app.busy() || screen.preview.waiting {
            let mut out = io::BufWriter::with_capacity(65536, stdout.lock());
            screen.draw(&mut out, &mut app, w.into(), h.into())?;
        }
        redraw = true;
        if (app.busy() || screen.preview.waiting) && !event::poll(Duration::from_millis(50))? {
            continue;
        }
        if (app.opener.pending() || app.updates.pending())
            && !app.busy()
            && !screen.preview.waiting
            && !event::poll(Duration::from_millis(200))?
        {
            redraw = false;
            continue;
        }
        match event::read()? {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                if w < 54 || h < 11 {
                    if !app.busy()
                        && key.modifiers.is_empty()
                        && matches!(key.code, event::KeyCode::Char('q') | event::KeyCode::F(10))
                    {
                        app.quit = true
                    }
                    continue;
                }
                screen.last_click_reset();
                if app.editor.is_none() && app.shortcuts.resolve(&app::chord(key)) == "Ctrl+R" {
                    screen.preview.reset()
                }
                if let Err(e) = app.key(key, screen.page) {
                    app.fail(e)
                }
            }
            Event::Mouse(m) => {
                if matches!(
                    m.kind,
                    event::MouseEventKind::Down(_)
                        | event::MouseEventKind::ScrollUp
                        | event::MouseEventKind::ScrollDown
                ) {
                    if let Err(e) = screen.mouse(&mut app, m) {
                        app.fail(e)
                    }
                } else {
                    redraw = false
                }
            }
            Event::Paste(text) => app.paste(&text),
            _ => (),
        }
    }
    app.save_session()
}
fn start() -> io::Result<()> {
    i18n::set(i18n::load(app::config().as_deref())?);
    let args = i18n::arguments(env::args_os().skip(1).collect())?;
    if args.first().is_some_and(|s| s == "--check-update") && args.len() == 1 {
        println!("{}", updates::fetch(None)?.message());
        return Ok(());
    }
    if args.first().is_some_and(|s| s == "--verify-download") && args.len() == 2 {
        updates::verify_download(std::path::Path::new(&args[1]))?;
        println!(
            "{}",
            crate::i18n::text("OK: SHA-256 a velikost souhlasí s přílohou GitHub Release.")
        );
        return Ok(());
    }
    if args.first().is_some_and(|s| s == "--backup-config") && args.len() == 1 {
        let dir = app::config()
            .ok_or_else(|| files::error(crate::i18n::text("Chybí složka nastavení.")))?;
        println!("{}", configuration::backup(&dir)?.display());
        return Ok(());
    }
    let mut paths = Vec::new();
    let mut flags = true;
    let mut mode = None;
    for arg in args {
        if flags {
            if arg == "--" {
                flags = false;
                continue;
            }
            if arg == "--tui" || arg == "--gui" {
                if mode.is_some() {
                    return Err(files::error(crate::i18n::text("Zadej jen jeden režim.")));
                }
                mode = Some(arg == "--gui");
                continue;
            }
            if arg == "--help" || arg == "-h" {
                println!(
                    "{}",
                    crate::i18n::format!(
                        "{} {}\n{} [--gui | --tui] [LEVÁ_SLOŽKA [PRAVÁ_SLOŽKA]]\n\n{}",
                        "{} {}\n{} [--gui | --tui] [LEFT_FOLDER [RIGHT_FOLDER]]\n\n{}",
                        identity::NAME,
                        identity::VERSION,
                        if cfg!(target_os = "linux") {
                            "nexus"
                        } else {
                            "NFM"
                        },
                        i18n::help()
                    )
                );
                return Ok(());
            }
            if arg == "--version" || arg == "-V" {
                println!("{} {}", identity::NAME, identity::VERSION);
                return Ok(());
            }
            if arg == "--about" {
                println!("{}", identity::about().join("\n"));
                return Ok(());
            }
            if arg.to_string_lossy().starts_with('-') {
                return Err(files::error(crate::i18n::text(
                    "Neznámý parametr. Použij --help.",
                )));
            }
        }
        paths.push(PathBuf::from(arg));
    }
    if paths.len() > 2 {
        return Err(files::error(crate::i18n::text("Zadej nejvýše dvě složky.")));
    }
    #[cfg(windows)]
    let _running = windows_instance::Running::new()?;
    let app = App::startup(&paths, app::config())?;
    let desktop = cfg!(windows)
        || ["DISPLAY", "WAYLAND_DISPLAY"]
            .iter()
            .any(|k| env::var_os(k).is_some_and(|s| !s.is_empty()));
    if mode.unwrap_or(cfg!(feature = "gui") && desktop) {
        #[cfg(feature = "gui")]
        return gui::run(app);
        #[cfg(not(feature = "gui"))]
        return Err(files::error(crate::i18n::text(
            "Toto sestavení obsahuje pouze terminálový režim.",
        )));
    }
    run(app)
}
fn main() {
    if let Err(e) = start() {
        eprintln!("Nexus FM – {}", ui::clean(&e.to_string()));
        std::process::exit(1)
    }
}
