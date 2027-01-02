"""Linux end-to-end check with a real, temporary text/plain desktop association.
Requires xdg-open and gio. Does not change the user's MIME associations.
"""
import fcntl
import os
from pathlib import Path
import pty
import select
import struct
import subprocess
import sys
import tempfile
import termios
import time

binary = Path(sys.argv[1] if len(sys.argv)>1 else 'target/release/n1fm').resolve()
with tempfile.TemporaryDirectory() as root:
    home = Path(root).resolve()
    apps = home / "data/applications"
    apps.mkdir(parents=True)
    (home / "config").mkdir()
    env = dict(os.environ, HOME=str(home), XDG_CONFIG_HOME=str(home / "config"),
               XDG_DATA_HOME=str(home / "data"), XDG_CURRENT_DESKTOP="GNOME",
               XDG_CACHE_HOME=str(home / "cache"), TERM="xterm-256color")
    viewer = home / "record"
    viewer.write_text('#!/bin/sh\nprintf "%s\\n" "$@" >> "$HOME/result"\n')
    viewer.chmod(0o700)
    env["PATH"] = str(home) + os.pathsep + env["PATH"]
    (apps / "fm-viewer.desktop").write_text(
        "[Desktop Entry]\nType=Application\nName=Test Viewer\n"
        "Exec=record %f\nMimeType=text/plain;\nTerminal=false\n")
    other = home / "alternate"
    other.write_text('#!/bin/sh\nprintf "%s\\n" "$@" >> "$HOME/other-result"\n')
    other.chmod(0o700)
    (apps / "fm-other.desktop").write_text(
        "[Desktop Entry]\nType=Application\nName=NFM Test Alternative\n"
        "Exec=alternate %f\nMimeType=text/plain;\nTerminal=false\n")
    (apps / "hidden.desktop").write_text(
        "[Desktop Entry]\nType=Application\nName=NFM Test Hidden\n"
        "NoDisplay=true\nExec=alternate %f\n")
    alternate_result = home / "other-result"
    manual = home / "Custom viewer"
    manual.write_text('#!/bin/sh\nprintf "%s\\n" "$@" >> "$HOME/manual-result"\n')
    manual.chmod(0o700)
    manual_result = home / "manual-result"
    (home / "config/mimeapps.list").write_text(
        "[Default Applications]\ntext/plain=fm-viewer.desktop;\n")
    default = subprocess.check_output(["gio", "mime", "text/plain"], env=env, text=True)
    assert "fm-viewer.desktop" in default.splitlines()[0], default
    docs = home / "Dokumenty"
    docs.mkdir()
    target = docs / "Český text & '$test'.txt"
    target.write_text("Obsah souboru")
    result = home / "result"
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH',24,100,0,0))
    proc = subprocess.Popen([binary, "--lang", "cs", "--tui", docs], start_new_session=True, stdin=slave, stdout=slave, stderr=slave, env=env)
    def check_result(path):
        for _ in range(100):
            if path.exists() and path.stat().st_size:
                break
            time.sleep(.04)
        assert path.read_text().splitlines() == [str(target)]
    def step(keys, expected):
        if keys:
            os.write(master, keys)
        end = time.monotonic() + 5
        data = bytearray()
        while time.monotonic() < end:
            if select.select([master],[],[],0.1)[0]:
                data.extend(os.read(master,65536))
                if expected.encode() in data:
                    return
        raise AssertionError((keys,expected,data[-800:]))
    try:
        step(b"", target.name)
        step(b"\x1bb", "▶ Domů")
        step(b"\x1b[B", "▶ Dokumenty")
        step(b"\r", "F5 Kopírovat")
        step(b" ", "Obsah souboru")
        step(b"\x1b", "F5 Kopírovat")
        assert not result.exists()
        step(b"\x0f", "Otevřít v…")
        step(b"NFM Test Hidden", "Žádná shoda")
        step(b"\x1b", "F5 Kopírovat")
        assert not alternate_result.exists()
        step(b"\x1bo", "Kontextová nabídka")
        step(b"\x1b[B", "› Otevřít v…")
        step(b"\r", "Hledej aplikaci")
        step(b"NFM Test Alternative", "› NFM Test Alternative")
        step(b"\r", "Otevírám")
        check_result(alternate_result)
        assert not result.exists()
        step(b"\x0f", "Hledej aplikaci")
        step(str(manual).encode() + b"\r", "Otevírám")
        check_result(manual_result)
        assert not result.exists()
        current = subprocess.check_output(["gio", "mime", "text/plain"], env=env, text=True)
        assert "fm-viewer.desktop" in current.splitlines()[0]
        step(b"\r", "Otevírám")
        for _ in range(100):
            if result.exists() and result.stat().st_size:
                break
            time.sleep(.04)
        assert result.read_text().splitlines() == [str(target)]
        alternate_result.unlink()
        step(b"\x0f", "Hledej aplikaci")
        step(b"\x1bOQ", "[x] Vždy používat tento program")
        step(b"NFM Test Alternative\r", "Uloženo pro .txt")
        check_result(alternate_result)
        step(b"q", "\x1b[?1049l")
        assert proc.wait(timeout=3)==0
        alternate_result.unlink()
        target = target.rename(docs / "Jiný soubor.TXT")
        proc = subprocess.Popen([binary, "--lang", "cs", "--tui", docs], start_new_session=True, stdin=slave, stdout=slave,
                                stderr=slave, env=env)
        step(b"", target.name)
        step(b"\r", "Otevírám")
        check_result(alternate_result)
        # One-time manual selection must not replace the saved program.
        manual_result.unlink()
        alternate_result.unlink()
        step(b"\x0f", "Zrušit přiřazení")
        step(str(manual).encode() + b"\r", "Otevírám")
        check_result(manual_result)
        step(b"\r", "Otevírám")
        check_result(alternate_result)
        step(b"\x0f", "Zrušit přiřazení")
        step(b"\x1bOS", "znovu použije")
        result.unlink()
        step(b"\r", "Otevírám")
        check_result(result)
        # Rebind the context menu, check persistence and restore the default.
        step(b"\x1b[23~", "Klávesové zkratky")
        step(b"\t","Enter Změnit")
        step(b"kontextova\r", "Stiskni novou zkratku")
        step(b"\x0f", "Vyměnit?")
        step(b"\x1b", "Enter Změnit")
        step(b"\r", "Stiskni novou zkratku")
        step(b"\x1bd", "Uložit změnu")
        step(b"\r", "Uloženo")
        step(b"\x1b", "F5 Kopírovat")
        config = home / "config/NFM/keys.txt"
        assert "Alt+D=Alt+O" in config.read_text().splitlines()
        step(b"q", "\x1b[?1049l")
        assert proc.wait(timeout=3)==0
        proc = subprocess.Popen([binary, "--lang", "cs", "--tui", docs], start_new_session=True, stdin=slave, stdout=slave,
                                stderr=slave, env=env)
        step(b"", target.name)
        step(b"\x1bd", "Kontextová nabídka")
        step(b"\x1b", "F5 Kopírovat")
        step(b"\x0b", "Příkazy a soubory")
        step(b">Nastaven\r", "Klávesové zkratky")
        step(b"\t", "Enter Změnit")
        step(b"\x1b[20~", "Obnovit všechny")
        step(b"\r", "Uloženo")
        step(b"\x1b", "F5 Kopírovat")
        assert not config.read_text().strip()
        step(b"\x1bo", "Kontextová nabídka")
        step(b"\x1b", "F5 Kopírovat")
        step(b"q", "\x1b[?1049l")
        assert proc.wait(timeout=3)==0
        print("PASS  F11 editor, conflicts, rebind, restart, palette, reset")
        print("PASS  sidebar, preview, Ctrl+O, cancel, Alt+O, alternate desktop application, executable with spaces, restart, case, one-shot override, reset, default preserved")
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait()
        os.close(slave)
        os.close(master)
