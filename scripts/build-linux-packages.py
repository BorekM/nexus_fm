#!/usr/bin/env python3
"""Build DEB, RPM, AppImage and TAR.GZ for x86-64 on a glibc 2.35 baseline."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import struct
import subprocess
import tarfile
import tempfile
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[1]
LINUX = ROOT / "packaging/linux"
GUI_LIBRARIES = (
    "libX11.so.6", "libX11-xcb.so.1", "libXcursor.so.1", "libXrandr.so.2", "libXi.so.6",
    "libxkbcommon.so.0", "libxkbcommon-x11.so.0", "libwayland-client.so.0",
    "libwayland-cursor.so.0", "libwayland-egl.so.1",
)
HOST_LIBRARIES = re.compile(r"^(libc\.|libm\.|libdl\.|libpthread\.|librt\.|ld-linux|libgcc_s\.|libstdc\+\+\.|libGL|libEGL|libGLES|libdrm|libvulkan)")


def run(args, **kwargs):
    return subprocess.run(list(map(str, args)), check=True, text=True, **kwargs)


def capture(args, **kwargs):
    return subprocess.check_output(list(map(str, args)), text=True, **kwargs).strip()


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.sha256(stream.read()).hexdigest()


def glibc_requirement(path):
    text = capture(["readelf", "--version-info", path], env=dict(os.environ, LC_ALL="C"))
    versions = re.findall(r"Name: GLIBC_(\d+(?:\.\d+)+)\s+Flags: none", text)
    return max(versions, key=lambda value: tuple(map(int, value.split("."))), default="2.17")


def check_elf(path, maximum):
    with path.open("rb") as stream:
        header = stream.read(20)
    if header[:5] != b"\x7fELF\x02" or struct.unpack_from("<H", header, 18)[0] != 62:
        raise ValueError("Je vyžadováno x86-64 Linux ELF: " + str(path))
    required = glibc_requirement(path)
    if tuple(map(int, required.split("."))) > tuple(map(int, maximum.split("."))):
        raise ValueError(f"{path.name} vyžaduje glibc {required}; sestav na základě s glibc {maximum} nebo starší.")
    return required


def copy(source, destination, mode=None):
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, destination)
    destination.chmod(mode if mode is not None else (source.stat().st_mode & 0o777))


def stage_system(payload, binary, version):
    usr = payload / "usr"
    copy(binary, usr / "lib/nexus-fm/NFM", 0o755)
    copy(LINUX / "nexus", usr / "bin/nexus", 0o755)
    (usr / "bin/NFM").symlink_to("nexus")
    copy(LINUX / "integrate.py", usr / "share/nexus-fm/integrate.py", 0o644)
    copy(LINUX / "nexus-fm.desktop", usr / "share/applications/nexus-fm.desktop", 0o644)
    for name in ("nexus-fm-dolphin.desktop", "nexus-fm.nemo_action", "nexus-fm-background.nemo_action"):
        copy(LINUX / name, usr / "share/nexus-fm/integrations" / name, 0o644)
    copy(LINUX / "nexus-fm-dolphin.desktop", usr / "share/kio/servicemenus/nexus-fm.desktop", 0o644)
    for name in ("nexus-fm.nemo_action", "nexus-fm-background.nemo_action"):
        copy(LINUX / name, usr / "share/nemo/actions" / name, 0o644)
    for size in (16, 24, 32, 48, 64, 128, 256, 512):
        copy(ROOT / f"assets/nexus-fm-{size}.png", usr / f"share/icons/hicolor/{size}x{size}/apps/nexus-fm.png", 0o644)
    copy(ROOT / "assets/nexus-fm.svg", usr / "share/icons/hicolor/scalable/apps/nexus-fm.svg", 0o644)
    doc = usr / "share/doc/nexus-fm"
    for name in ("README.md", "README.cs.md", "CHANGELOG.md", "CHANGELOG.cs.md", "LICENSE"):
        copy(ROOT / name, doc / name, 0o644)
    for name in ("docs", "notices"):
        shutil.copytree(ROOT / name, doc / name)
    copy(ROOT / "LICENSE", doc / "copyright", 0o644)
    copy(ROOT / "assets/nexus-fm.svg", doc / "assets/nexus-fm.svg", 0o644)
    sysroot = Path(capture(["rustc", "--print", "sysroot"]))
    notices = sysroot / "share/doc/rust/COPYRIGHT-library.html"
    if not notices.exists():
        raise ValueError("Chybí oznámení Rustu; doplň komponentu rust-docs.")
    copy(notices, doc / "notices/COPYRIGHT-library.html", 0o644)
    (doc / "notices/RUST-TOOLCHAIN.txt").write_text(capture(["rustc", "--version"]) + "\n")
    for path in payload.rglob("*"):
        if path.is_dir():
            path.chmod(0o755)
    run(["desktop-file-validate", usr / "share/applications/nexus-fm.desktop"])


def build_deb(payload, output, version, glibc):
    control = payload / "DEBIAN"
    control.mkdir()
    size = sum(path.stat().st_size for path in (payload / "usr").rglob("*") if path.is_file())
    text = (LINUX / "control.in").read_text().replace("@VERSION@", version).replace("@GLIBC@", glibc).replace("@SIZE@", str((size + 1023) // 1024))
    (control / "control").write_text(text)
    for name in ("postinst", "postrm"):
        copy(LINUX / "update-caches.sh", control / name, 0o755)
    target = output / f"nexus-fm_{version}_amd64.deb"
    run(["dpkg-deb", "--root-owner-group", "-Zxz", "--build", payload, target])
    shutil.rmtree(control)
    return target


def build_rpm(payload, work, output, version, glibc):
    top = work / "rpmbuild"
    for name in ("BUILD", "BUILDROOT", "RPMS", "SOURCES", "SPECS", "SRPMS"):
        (top / name).mkdir(parents=True)
    # RPM expands percent signs, including those in paths.
    text = (LINUX / "nexus-fm.spec.in").read_text().replace("@VERSION@", version).replace("@GLIBC@", glibc).replace("@PAYLOAD@", shlex.quote(str(payload) + "/.").replace("%", "%%"))
    spec = top / "SPECS/nexus-fm.spec"
    spec.write_text(text)
    run(["rpmbuild", "-bb", "--define", "_topdir " + str(top), spec])
    found = list((top / "RPMS").rglob("*.rpm"))
    if len(found) != 1:
        raise ValueError("rpmbuild nevytvořil právě jeden balíček.")
    target = output / found[0].name
    shutil.copyfile(found[0], target)
    return target


def library_paths():
    cache = capture(["ldconfig", "-p"])
    return {match[0]: Path(match[1]) for match in re.findall(r"^\s*(\S+) .*x86-64.* => (\S+)$", cache, re.M)}


def bundle_gui(appdir, maximum):
    paths = library_paths()
    pending = list(GUI_LIBRARIES)
    bundled = {}
    destination = appdir / "usr/lib/nexus-fm/runtime"
    doc = appdir / "usr/share/doc/nexus-fm/notices/linux-libraries"
    while pending:
        name = pending.pop()
        if name in bundled or HOST_LIBRARIES.match(name):
            continue
        if name not in paths:
            raise ValueError("Chybí knihovna pro přenosné GUI: " + name)
        origin = paths[name].resolve()
        check_elf(origin, maximum)
        target = destination / name
        copy(origin, target, 0o644)
        package = None
        for candidate in (origin, Path(str(origin).replace("/usr/lib/", "/lib/"))):
            query = subprocess.run(["dpkg-query", "-S", str(candidate)], text=True, capture_output=True)
            if query.returncode == 0:
                package = query.stdout.split(": ", 1)[0].split(":", 1)[0]
                break
        if not package:
            raise ValueError("Nelze určit licenci přibalené knihovny: " + str(origin))
        copyright_path = Path("/usr/share/doc") / package / "copyright"
        if not copyright_path.is_file():
            raise ValueError("Chybí oznámení knihovny: " + package)
        copy(copyright_path, doc / (package + ".txt"), 0o644)
        run(["patchelf", "--set-rpath", "$ORIGIN", target])
        bundled[name] = {"package": package, "version": capture(["dpkg-query", "-W", "-f=${Version}", package]), "sha256": sha256(target)}
        pending.extend(re.findall(r"\(NEEDED\).*\[(.*?)\]", capture(["readelf", "-d", origin])))
    # RUNPATH is private to the application. Do not contaminate external programs' LD_LIBRARY_PATH.
    run(["patchelf", "--set-rpath", "$ORIGIN/runtime", appdir / "usr/lib/nexus-fm/NFM"])
    (doc / "manifest.json").write_text(json.dumps(bundled, indent=2) + "\n")


def portable_tree(payload, work, maximum):
    appdir = work / "NexusFM.AppDir"
    shutil.copytree(payload, appdir, symlinks=True)
    bundle_gui(appdir, maximum)
    copy(LINUX / "AppRun", appdir / "AppRun", 0o755)
    copy(LINUX / "nexus-fm.desktop", appdir / "nexus-fm.desktop", 0o644)
    copy(ROOT / "assets/nexus-fm-256.png", appdir / "nexus-fm.png", 0o644)
    (appdir / ".DirIcon").symlink_to("nexus-fm.png")
    for name in ("nexus", "NFM"):
        (appdir / name).symlink_to("usr/bin/nexus")
    return appdir


def fetch_tools(cache):
    tools = json.loads((LINUX / "tools.json").read_text())
    cache.mkdir(parents=True, exist_ok=True)
    result = {}
    for name, tool in tools.items():
        path = cache / tool["filename"]
        if not path.exists():
            temporary = path.with_suffix(path.suffix + ".download")
            with urlopen(tool["url"], timeout=120) as source, temporary.open("wb") as target:
                shutil.copyfileobj(source, target)
            temporary.replace(path)
        if sha256(path) != tool["sha256"]:
            raise ValueError("Nesouhlasí kontrolní součet nástroje " + name)
        path.chmod(0o755)
        result[name] = path
    return result


def build_appimage(appdir, output, version, cache):
    tools = fetch_tools(cache)
    target = output / f"NexusFM-{version}-x86_64.AppImage"
    run([tools["appimagetool"], "--runtime-file", tools["runtime"],
         "--mksquashfs-opt=-processors", "--mksquashfs-opt=2", appdir, target],
        env=dict(os.environ, ARCH="x86_64", APPIMAGE_EXTRACT_AND_RUN="1", VERSION=version))
    target.chmod(0o755)
    return target


def archive_tree(tree, target, name):
    with tarfile.open(target, "w:gz", format=tarfile.PAX_FORMAT) as archive:
        def metadata(info):
            info.uid = info.gid = 0
            info.uname = info.gname = "root"
            return info
        archive.add(tree, arcname=name, filter=metadata)
    return target


def source_archive(work, output, version):
    source = work / f"NexusFM-{version}-source"
    source.mkdir()
    for name in ("Cargo.toml", "Cargo.lock", "build.rs", "src", "assets", "scripts", "packaging", ".cargo", ".github", ".gitattributes", "tests", "docs", "README.md", "README.cs.md", "CHANGELOG.md", "CHANGELOG.cs.md", "LICENSE", "notices"):
        origin = ROOT / name
        if origin.is_dir():
            shutil.copytree(origin, source / name, ignore=shutil.ignore_patterns("__pycache__", "*.pyc"))
        else:
            copy(origin, source / name)
    vendor = capture(["cargo", "vendor", "--locked", "vendor"], cwd=source)
    with (source / ".cargo/config.toml").open("a") as config:
        config.write("\n" + vendor + "\n")
    run(["cargo", "metadata", "--locked", "--offline", "--format-version", "1", "--filter-platform", "x86_64-unknown-linux-gnu"], cwd=source, stdout=subprocess.DEVNULL)
    return archive_tree(source, output / f"NexusFM-{version}-source.tar.gz", source.name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--skip-build", action="store_true")
    parser.add_argument("--formats", nargs="+", choices=("deb", "rpm", "appimage", "tar"), default=["deb", "rpm", "appimage", "tar"])
    parser.add_argument("--output", type=Path, default=ROOT / "dist/linux")
    parser.add_argument("--tool-cache", type=Path, default=ROOT / "target/linux-tools")
    parser.add_argument("--max-glibc", default="2.35")
    parser.add_argument("--source-archive", action="store_true")
    args = parser.parse_args()
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        parser.error("Sestavení vyžaduje Linux x86-64.")
    metadata = json.loads(capture(["cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"], cwd=ROOT))
    package = next(p for p in metadata["packages"] if p["name"] == "NFM")
    version = package["version"]
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        parser.error("Balíčky vyžadují číselnou verzi major.minor.patch.")
    if not args.skip_build:
        run(["cargo", "build", "--release", "--locked"], cwd=ROOT)
    target_dir = Path(os.environ.get("CARGO_TARGET_DIR", str(ROOT / "target")))
    binary = (args.binary or target_dir / "release/NFM").resolve(strict=True)
    required = check_elf(binary, args.max_glibc)
    if capture([binary, "--version"]) != "Nexus FM " + version:
        raise ValueError("Verze binárky neodpovídá Cargo.toml.")
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    (ROOT / "target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="nexus-linux-packages-", dir="/tmp") as temporary:
        work = Path(temporary)
        payload = work / "payload"
        stage_system(payload, binary, version)
        artifacts = []
        if "deb" in args.formats:
            artifacts.append(build_deb(payload, output, version, required))
        if "rpm" in args.formats:
            artifacts.append(build_rpm(payload, work, output, version, required))
        if {"appimage", "tar"}.intersection(args.formats):
            appdir = portable_tree(payload, work, args.max_glibc)
            if "tar" in args.formats:
                artifacts.append(archive_tree(appdir, output / f"NexusFM-{version}-linux-x86_64.tar.gz", f"NexusFM-{version}-linux-x86_64"))
            if "appimage" in args.formats:
                artifacts.append(build_appimage(appdir, output, version, args.tool_cache.resolve()))
        if args.source_archive:
            artifacts.append(source_archive(work, output, version))
        report = {"version": version, "architecture": "x86_64", "minimum_glibc": args.max_glibc,
                  "binary_minimum_glibc": required,
                  "rust": capture(["rustc", "--version"]), "artifacts": {}}
        for artifact in artifacts:
            report["artifacts"][artifact.name] = {"sha256": sha256(artifact), "bytes": artifact.stat().st_size}
        (output / "SHA256SUMS").write_text("".join(f"{item['sha256']}  {name}\n" for name, item in report["artifacts"].items()))
        (output / "build-info.json").write_text(json.dumps(report, indent=2) + "\n")
        print("Vytvořené balíčky:\n" + "\n".join(map(str, artifacts)))


if __name__ == "__main__":
    main()
