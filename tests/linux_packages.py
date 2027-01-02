"""Verify built package payloads without installing anything on the host."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import select
import shutil
import stat
import subprocess
import tarfile
import tempfile
import time


def capture(args, **kwargs):
    return subprocess.check_output(list(map(str, args)), text=True, **kwargs).strip()


def extract_rpm(package, destination):
    data = subprocess.check_output(["rpm2cpio", str(package)])
    offset = 0
    while True:
        header = data[offset:offset + 110]
        assert header[:6] in (b"070701", b"070702")
        fields = [int(header[6 + i * 8:14 + i * 8], 16) for i in range(13)]
        mode, size, name_size = fields[1], fields[6], fields[11]
        name = os.fsdecode(data[offset + 110:offset + 110 + name_size - 1])
        offset = (offset + 110 + name_size + 3) & ~3
        content = data[offset:offset + size]
        offset = (offset + size + 3) & ~3
        if name == "TRAILER!!!":
            return
        path = Path(name)
        assert not path.is_absolute() and ".." not in path.parts
        target = destination / path
        if stat.S_ISDIR(mode):
            target.mkdir(parents=True, exist_ok=True)
        elif stat.S_ISLNK(mode):
            target.parent.mkdir(parents=True, exist_ok=True)
            link = os.fsdecode(content)
            assert not Path(link).is_absolute()
            resolved = (target.parent / link).resolve()
            assert destination.resolve() in resolved.parents
            target.symlink_to(link)
        elif stat.S_ISREG(mode):
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(content)
            target.chmod(mode & 0o777)
        else:
            raise AssertionError("Unexpected RPM payload file type: " + name)


def check_tree(tree, version, env):
    launcher = tree / "usr/bin/nexus"
    assert capture([launcher, "--version"], env=env) == "Nexus FM " + version
    assert capture([tree / "usr/bin/NFM", "--version"], env=env) == "Nexus FM " + version
    assert (tree / "usr/share/doc/nexus-fm/LICENSE").is_file()
    assert (tree / "usr/share/doc/nexus-fm/notices/crates.txt").is_file()
    assert (tree / "usr/share/doc/nexus-fm/docs/DISTRIBUCE-LINUX.md").is_file()
    for name in ("README.md", "README.cs.md", "CHANGELOG.md", "CHANGELOG.cs.md", "docs/USER-GUIDE.md"):
        assert (tree / "usr/share/doc/nexus-fm" / name).is_file()
    desktop = tree / "usr/share/applications/nexus-fm.desktop"
    subprocess.run(["desktop-file-validate", str(desktop)], check=True)
    assert "Exec=nexus --gui" in desktop.read_text()
    assert (tree / "usr/share/kio/servicemenus/nexus-fm.desktop").is_file()
    assert (tree / "usr/share/nemo/actions/nexus-fm.nemo_action").is_file()


def gui_smoke(launcher, directory, env):
    server = subprocess.Popen(["Xvfb", "-displayfd", "1", "-screen", "0", "1280x800x24", "-nolisten", "tcp"],
                              stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    app = None
    try:
        if not select.select([server.stdout], [], [], 10)[0]:
            raise AssertionError("Xvfb did not start")
        display = server.stdout.readline().strip()
        assert display.isdigit(), "Xvfb could not allocate a display"
        gui_env = dict(env, DISPLAY=":" + display, LIBGL_ALWAYS_SOFTWARE="1")
        gui_env.pop("WAYLAND_DISPLAY", None)
        gui_env.pop("XAUTHORITY", None)
        with (directory / "gui.log").open("w") as log:
            app = subprocess.Popen([str(launcher), "--gui", str(directory)], env=gui_env, stdout=log, stderr=log)
            deadline = time.monotonic() + 20
            while time.monotonic() < deadline:
                result = subprocess.run(["xdotool", "search", "--onlyvisible", "--name", "^Nexus FM$"],
                                        env=gui_env, capture_output=True, text=True)
                if result.returncode == 0:
                    window = result.stdout.splitlines()[0]
                    subprocess.run(["xdotool", "windowfocus", "--sync", window], env=gui_env, check=True)
                    time.sleep(0.3)
                    subprocess.run(["xdotool", "key", "F10"], env=gui_env, check=True)
                    assert app.wait(timeout=10) == 0
                    return
                if app.poll() is not None:
                    break
                time.sleep(0.1)
        raise AssertionError("GUI smoke failed: " + (directory / "gui.log").read_text())
    finally:
        if app is not None and app.poll() is None:
            app.terminate()
            app.wait(timeout=10)
        server.terminate()
        server.wait(timeout=10)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dist", type=Path, default=Path("dist/linux"))
    parser.add_argument("--gui-smoke", action="store_true")
    args = parser.parse_args()
    dist = args.dist.resolve()
    info = json.loads((dist / "build-info.json").read_text())
    version = info["version"]
    for name, metadata in info["artifacts"].items():
        assert Path(name).name == name
        assert hashlib.sha256((dist / name).read_bytes()).hexdigest() == metadata["sha256"]
    with tempfile.TemporaryDirectory(prefix="nexus-package-test-") as temporary:
        work = Path(temporary)
        env = dict(os.environ, XDG_CONFIG_HOME=str(work / "config"), XDG_DATA_HOME=str(work / "data"))
        deb = dist / f"nexus-fm_{version}_amd64.deb"
        fields = capture(["dpkg-deb", "-f", deb, "Package", "Version", "Architecture", "Depends"])
        assert "nexus-fm" in fields and version in fields and "amd64" in fields
        assert "libc6 (>= " in fields and "python3" in fields
        deb_root = work / "deb"
        subprocess.run(["dpkg-deb", "-x", str(deb), str(deb_root)], check=True)
        check_tree(deb_root, version, env)
        print("PASS: DEB metadata and extracted launcher")
        rpm = dist / f"nexus-fm-{version}-1.x86_64.rpm"
        assert capture(["rpm", "-qp", "--qf", "%{NAME} %{VERSION} %{ARCH}", rpm]) == f"nexus-fm {version} x86_64"
        owners = capture(["rpm", "-qp", "--qf", "[%{FILEUSERNAME}:%{FILEGROUPNAME}\n]", rpm]).splitlines()
        assert owners and set(owners) == {"root:root"}
        rpm_root = work / "rpm"
        extract_rpm(rpm, rpm_root)
        check_tree(rpm_root, version, env)
        print("PASS: RPM metadata, ownership and extracted launcher")
        portable = dist / f"NexusFM-{version}-linux-x86_64.tar.gz"
        with tarfile.open(portable) as archive:
            assert all(not Path(m.name).is_absolute() and ".." not in Path(m.name).parts for m in archive.getmembers())
        subprocess.run(["tar", "-xzf", str(portable), "-C", str(work)], check=True)
        tree = work / f"NexusFM-{version}-linux-x86_64"
        check_tree(tree, version, env)
        assert capture([tree / "nexus", "--version"], env=env) == "Nexus FM " + version
        print("PASS: TAR.GZ relocation and nexus command")
        appimage = dist / f"NexusFM-{version}-x86_64.AppImage"
        assert appimage.read_bytes()[8:11] == b"AI\x02"
        assert capture([appimage, "--version"], env=dict(env, APPIMAGE_EXTRACT_AND_RUN="1")) == "Nexus FM " + version
        print("PASS: AppImage extraction-and-run without FUSE")
        if args.gui_smoke:
            gui_smoke(tree / "nexus", work, env)
            print("PASS: portable X11 GUI, software OpenGL, clean F10 exit")


if __name__ == "__main__":
    main()
