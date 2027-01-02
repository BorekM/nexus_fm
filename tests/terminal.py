"""End-to-end check of the built binary in a Linux pseudoterminal."""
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
with tempfile.TemporaryDirectory() as tmp:
    left, right = Path(tmp)/"levá", Path(tmp)/"pravá"
    left.mkdir()
    right.mkdir()
    name = "Příliš žluťoučký.txt"
    (left/name).write_text("Náhled souboru", encoding="utf-8")
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH',24,100,0,0))
    before = termios.tcgetattr(slave)
    proc = subprocess.Popen([binary, "--lang", "cs", "--tui", left, right], start_new_session=True, stdin=slave, stdout=slave, stderr=slave,env=dict(os.environ,TERM="xterm-256color", XDG_CONFIG_HOME=tmp+"/config"))

    def step(keys, expected):
        if keys:
            os.write(master, keys.encode())
        data = bytearray()
        end = time.monotonic()+4
        while time.monotonic() < end:
            if select.select([master],[],[],0.1)[0]:
                data.extend(os.read(master,65536))
                if expected.encode() in data:
                    return
            elif proc.poll() is not None:
                break
        raise AssertionError((keys,expected,data[-1200:]))

    try:
        step("",name)
        step("3","Náhled souboru")
        step("4","Čtyři panely")
        step("1","Jeden panel")
        step("2","Dva panely")
        step("\x07","Mřížka")
        step("\x07","Seznam")
        step("\x1bj","Tmavý")
        step("\x1bj","Světlý")
        step("\x1b[24~","Příkazy a soubory")
        step("\x1b","F5 Kopírovat")
        step("\x1b[<2;6;6M","✓ 1 z 1")
        step("\x1b[<2;6;6M","Položky  1")
        step("\x1bs","Řazení")
        step("\x1bOR","Náhled souboru")
        step("\r","F5 Kopírovat")
        step("\x1b[15~","Kopírovat do druhého")
        step("\r","Zkopírováno")
        assert (right/name).read_bytes() == (left/name).read_bytes()
        step("\t","F5 Kopírovat")
        step("\x1b[19~","Napiš ANO")
        step("ano\r","Odloženo do")
        assert not (right/name).exists() and (left/name).exists()
        step("\x1b[20~","Obnoveno")
        assert (right/name).read_bytes() == (left/name).read_bytes()
        step("\x1b[18~","Nová složka")
        step("Červen\r","Hotovo")
        assert (right/"Červen").is_dir()
        step("\x03","ve schránce")
        step("\t","F5 Kopírovat")
        step("\x16","Kopírovat · 1")
        step("\r","Zkopírováno")
        assert (left/"Červen").is_dir()
        step("\x0b","Příkazy a soubory")
        step(">Přejmenovat\r","Nový název")
        step("\x15Leden\r","Hotovo")
        assert (left/"Leden").is_dir()
        step("\x1a","Obnoveno")
        assert not (left/"Leden").exists() and (left/"Červen").is_dir()
        step("q","\x1b[?1049l")
        assert proc.wait(timeout=3)==0 and termios.tcgetattr(slave)==before
        print("PASS  layouts, theme, grid, palette, mouse, sort, preview, copy, panel switch, trash, restore, mkdir, clipboard, palette, rename, undo, exit, terminal cleanup")
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait()
        os.close(slave)
        os.close(master)
