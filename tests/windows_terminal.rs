#![cfg(all(windows, feature = "gui"))]
use portable_pty::{CommandBuilder, PtySize};
use std::{
    fs,
    io::{Read, Write},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[test]
fn conpty_copy_and_exit() {
    let dir = std::env::temp_dir().join(format!("NFM-conpty-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let left = dir.join("levá");
    let right = dir.join("pravá");
    fs::create_dir(&left).unwrap();
    fs::create_dir(&right).unwrap();
    let name = "čaj.txt";
    fs::write(left.join(name), "Žluťoučký").unwrap();
    let pair = portable_pty::native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 100,
            ..Default::default()
        })
        .unwrap();
    let mut cmd = CommandBuilder::new(env!("CARGO_BIN_EXE_n1fm"));
    cmd.arg("--lang");
    cmd.arg("cs");
    cmd.arg("--tui");
    cmd.arg(&left);
    cmd.arg(&right);
    cmd.env("APPDATA", &dir);
    let mut writer = pair.master.take_writer().unwrap();
    let mut reader = pair.master.try_clone_reader().unwrap();
    let mut child = pair.slave.spawn_command(cmd).unwrap();
    drop(pair.slave);
    let (tx, rx) = mpsc::channel();
    let output = thread::spawn(move || {
        let mut buf = [0; 8192];
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                break;
            }
        }
    });
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut screen = vt100::Parser::new(24, 100, 0);
        for (expected, keys) in [
            (name, "\x1b[15~"),
            ("Kopírovat do druhého", "\r"),
            ("Zkopírováno", "q"),
        ] {
            let deadline = Instant::now() + Duration::from_secs(10);
            while !screen.screen().contents().contains(expected) {
                let data = rx
                    .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                    .unwrap_or_else(|_| {
                        panic!("Missing {expected} in {}", screen.screen().contents())
                    });
                if data == b"\x1b[6n" {
                    writer.write_all(b"\x1b[1;1R").unwrap();
                }
                screen.process(&data);
            }
            writer.write_all(keys.as_bytes()).unwrap();
            writer.flush().unwrap();
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                assert!(status.success());
                break;
            }
            assert!(Instant::now() < deadline, "NFM did not exit");
            thread::sleep(Duration::from_millis(25));
        }
        assert_eq!(fs::read_to_string(right.join(name)).unwrap(), "Žluťoučký");
    }));
    if outcome.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    drop(child);
    drop(writer);
    drop(pair.master);
    output.join().unwrap();
    fs::remove_dir_all(dir).unwrap();
    if let Err(e) = outcome {
        std::panic::resume_unwind(e);
    }
}
