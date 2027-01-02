#!/usr/bin/env python3
"""Exercise language changes, persistence and CLI overrides in the actual Linux TUI."""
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

binary = Path(sys.argv[1] if len(sys.argv) > 1 else "target/release/n1fm").resolve()
with tempfile.TemporaryDirectory(prefix="n1fm-language-") as temporary:
    root = Path(temporary)
    folder = root / "česká složka"
    folder.mkdir()
    filename = folder / "Příliš žluťoučký.txt"
    filename.write_text("Obsah souboru zůstává česky.", encoding="utf-8")
    env = dict(os.environ, XDG_CONFIG_HOME=str(root / "config"), TERM="xterm-256color")

    def cli(*args, expected, success=True):
        result = subprocess.run([binary, *args], env=env, capture_output=True, encoding="utf-8", timeout=10)
        assert (result.returncode == 0) == success, result
        assert expected in result.stdout + result.stderr, result

    cli("--help", expected="QUICK ACCESS")
    cli("--lang", "cs", "--help", expected="RYCHLÝ PŘÍSTUP")
    cli("--lang=en", "--about", expected="File manager for Windows and Linux")
    cli("--lang=cs", "--about", expected="Správce souborů pro Windows a Linux")
    cli("--lang", "de", expected="Use --lang en or --lang cs.", success=False)
    cli("--lang", expected="Use --lang en or --lang cs.", success=False)
    cli("--lang=cs", "--bogus", expected="Neznámý parametr", success=False)
    assert not (root / "config/NFM/language.v1").exists()

    def session(extra, switch=False):
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 120, 0, 0))
        process = subprocess.Popen([binary, *extra, "--tui", folder], stdin=slave, stdout=slave,
                                   stderr=slave, env=env, start_new_session=True)

        def step(keys, expected):
            if keys:
                os.write(master, keys.encode())
            output = bytearray()
            deadline = time.monotonic() + 8
            while time.monotonic() < deadline:
                if select.select([master], [], [], 0.1)[0]:
                    output.extend(os.read(master, 65536))
                    if expected.encode() in output:
                        return
                elif process.poll() is not None:
                    break
            raise AssertionError((keys, expected, output[-2000:]))

        try:
            step("", "F5 Copy" if extra or switch else "F5 Kopírovat")
            if switch:
                step("\x1b[23~", "Language / Jazyk")  # F11
                step("\x1b[F", "English")  # End selects language
                step("\r", "Čeština")
                assert (root / "config/NFM/language.v1").read_text() == "cs\n"
                step("\x1b", "F5 Kopírovat")
            step("q", "\x1b[?1049l")
            assert process.wait(timeout=5) == 0
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)

    session([], switch=True)
    cli("--help", expected="RYCHLÝ PŘÍSTUP")
    cli("--lang", "en", "--help", expected="QUICK ACCESS")
    assert (root / "config/NFM/language.v1").read_text() == "cs\n"
    session([])
    session(["--lang", "en"])
    assert filename.read_text(encoding="utf-8") == "Obsah souboru zůstává česky."
    assert (root / "config/NFM/language.v1").read_text() == "cs\n"
print("PASS  English default, Czech/English CLI, validation, live TUI switching, persistence, override, Unicode filenames and content")
