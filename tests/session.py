"""Cross-process test of the actual TUI using isolated settings and folders."""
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
    root = Path(tmp)
    left, right, child = root / 'Left', root / 'Right', root / 'Left' / 'Záložka'
    right.mkdir()
    child.mkdir(parents=True)
    for folder, name in [(left, 'left-only.txt'), (right, 'right-only.txt'), (child, 'resumed.txt')]:
        (folder/name).write_text('content')
    env = dict(os.environ, XDG_CONFIG_HOME=str(root / 'config'), HOME=tmp, TERM='xterm-256color')
    session = root / 'config/NFM/session.v1'

    def run(paths, steps):
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH',24,134,0,0))
        proc = subprocess.Popen([binary, '--lang', 'cs', '--tui', *paths], cwd=root, env=env,
                                start_new_session=True, stdin=slave, stdout=slave, stderr=slave)
        try:
            for keys, expected in steps + [('q', '\x1b[?1049l')]:
                if keys:
                    os.write(master, keys.encode())
                buf = bytearray()
                deadline = time.monotonic()+5
                while time.monotonic()<deadline:
                    if select.select([master],[],[],.1)[0]:
                        buf.extend(os.read(master,65536))
                        if expected.encode() in buf:
                            break
                else:
                    raise AssertionError((keys,expected,buf[-500:]))
            assert proc.wait(timeout=4)==0
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait()
            os.close(slave)
            os.close(master)

    run([left,right],[('', 'left-only.txt'), ('\x14','F5 Kopírovat'), ('\r','resumed.txt'),
                      ('\x1bj','Tmavý'), ('4','Čtyři panely')])
    assert session.exists()
    run([], [('', 'resumed.txt'), ('\x1bn','left-only.txt'), ('\x1bn','resumed.txt')])
    child.joinpath('resumed.txt').unlink()
    child.rmdir()
    run([], [('', 'Některé složky nejsou dostupné')])
    run([right], [('', 'right-only.txt'), ('\x1b[23~','Obnovit poslední relaci'),
                   ('\r','Vypnout obnovu'), ('\r','Uloženo'), ('\x1b','F5 Kopírovat')])
    assert not session.exists()
    run([], [('', 'F5 Kopírovat')])
    assert not session.exists()
    print('PASS  session restart, two tabs, missing directory, paths on command line, disable and forget')
