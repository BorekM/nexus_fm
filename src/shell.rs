use eframe::egui::{self as eg, Key};
use portable_pty::{Child, CommandBuilder, MasterPty, PtySize};
use std::{
    io::{self, Read, Write},
    path::Path,
    sync::{Arc, Mutex},
    thread,
};

pub struct Shell {
    pub screen: Arc<Mutex<vt100::Parser>>,
    pub child: Box<dyn Child + Send + Sync>,
    master: Box<dyn MasterPty + Send>,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
}
fn err<T: ToString>(e: T) -> io::Error {
    io::Error::other(e.to_string())
}
impl Shell {
    pub fn start(dir: &Path, ctx: eg::Context, shell: String) -> io::Result<Self> {
        let pair = portable_pty::native_pty_system()
            .openpty(PtySize {
                rows: 8,
                cols: 100,
                ..Default::default()
            })
            .map_err(err)?;
        let mut cmd = CommandBuilder::new(shell);
        cmd.cwd(dir);
        cmd.env("TERM", "xterm-256color");
        let writer = Arc::new(Mutex::new(pair.master.take_writer().map_err(err)?));
        #[cfg(windows)]
        let startup_writer = Arc::downgrade(&writer);
        let mut reader = pair.master.try_clone_reader().map_err(err)?;
        let child = pair.slave.spawn_command(cmd).map_err(err)?;
        drop(pair.slave);
        let screen = Arc::new(Mutex::new(vt100::Parser::new(8, 100, 1000)));
        let copy = screen.clone();
        thread::spawn(move || {
            let mut buf = [0; 8192];
            #[cfg(windows)]
            let mut query = &b"\x1b[6n"[..];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 {
                    break;
                }
                // ConPTY with INHERIT_CURSOR waits for a position before launching
                // the shell. Only answer the initial request, even across reads.
                #[cfg(windows)]
                if !query.is_empty() {
                    let matched = query == &buf[..n];
                    query = query.strip_prefix(&buf[..n]).unwrap_or_default();
                    if matched {
                        let Some(writer) = startup_writer.upgrade() else {
                            break;
                        };
                        let Ok(mut writer) = writer.lock() else { break };
                        if writer.write_all(b"\x1b[1;1R").is_err() {
                            break;
                        }
                    }
                }
                if let Ok(mut parser) = copy.lock() {
                    parser.process(&buf[..n]);
                }
                ctx.request_repaint()
            }
            ctx.request_repaint()
        });
        Ok(Self {
            child,
            master: pair.master,
            writer,
            screen,
        })
    }
    pub fn resize(&self, rows: u16, cols: u16) {
        if let Ok(mut screen) = self.screen.lock() {
            if screen.screen().size() != (rows, cols) {
                let _ = self.master.resize(PtySize {
                    rows,
                    cols,
                    ..Default::default()
                });
                screen.set_size(rows, cols);
            }
        }
    }
    pub fn input(&mut self, events: &[eg::Event]) -> io::Result<()> {
        let mut data = String::new();
        for event in events {
            match event {
                eg::Event::Text(s) => data.push_str(s),
                eg::Event::Paste(s) => data.extend(s.chars().filter(|c| !c.is_control())),
                eg::Event::Copy => data.push('\x03'),
                eg::Event::Key {
                    key,
                    modifiers,
                    pressed: true,
                    ..
                } => {
                    if modifiers.alt {
                        continue;
                    }
                    if modifiers.ctrl {
                        if let [v @ b'A'..=b'Z'] = key.name().as_bytes() {
                            data.push((v - 64) as char)
                        }
                        continue;
                    }
                    data.push_str(match key {
                        Key::Enter => "\r",
                        Key::Backspace => "\x7f",
                        Key::Tab => "\t",
                        Key::ArrowUp => "\x1b[A",
                        Key::ArrowDown => "\x1b[B",
                        Key::ArrowRight => "\x1b[C",
                        Key::ArrowLeft => "\x1b[D",
                        Key::Home => "\x1b[H",
                        Key::End => "\x1b[F",
                        Key::Delete => "\x1b[3~",
                        Key::Escape => "\x1b",
                        _ => "",
                    });
                }
                _ => (),
            }
        }
        if !data.is_empty() {
            if let Ok(mut screen) = self.screen.lock() {
                screen.set_scrollback(0)
            }
            let mut writer = self.writer.lock().map_err(err)?;
            writer.write_all(data.as_bytes())?;
            writer.flush()?
        }
        Ok(())
    }
}
impl Drop for Shell {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
