#!/usr/bin/env python3
"""Assemble tested build outputs; never publish or modify a GitHub release."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import tarfile
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
DOWNLOADS = "https://github.com/BorekM/nexus_fm/releases/download"


def artifact_names(version):
    return {
        "linux-x86_64": [f"nexus-fm_{version}_amd64.deb", f"nexus-fm-{version}-1.x86_64.rpm",
                         f"NexusFM-{version}-x86_64.AppImage", f"NexusFM-{version}-linux-x86_64.tar.gz",
                         f"NexusFM-{version}-source.tar.gz"],
        "windows-x64": [f"NexusFM-{version}-windows-x64-setup.exe", f"NexusFM-{version}-source.zip"],
    }


def write_checksums(directory):
    files = sorted(path for path in directory.iterdir() if path.name != "SHA256SUMS")
    (directory / "SHA256SUMS").write_text(
        "".join(f"{digest(path)}  {path.name}\n" for path in files), encoding="ascii")


def version_from_cargo(path):
    package = path.read_text(encoding="utf-8").split("[package]", 1)[1].split("\n[", 1)[0]
    match = re.search(r'^version\s*=\s*"(\d+\.\d+\.\d+)"\s*$', package, re.M)
    if not match:
        raise ValueError("Cargo.toml must contain a stable numeric version")
    return match[1]


def digest(path):
    result = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            result.update(chunk)
    return result.hexdigest()


def release_notes(changelog, version):
    text = changelog.read_text(encoding="utf-8")
    match = re.search(r"^## \[" + re.escape(version) + r"\][^\n]*\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    if not match or not match[1].strip():
        raise ValueError("CHANGELOG is missing release notes for " + version)
    downloads = f"{DOWNLOADS}/v{version}"
    return (f"# Nexus FM {version}\n\n" + match[1].strip() + "\n\n"
            "## Zdrojový kód\n\n"
            "Odpovídající zdroje tohoto vydání včetně knihoven Cargo, licencí a skriptů sestavení:\n\n"
            f"- [Windows – zdrojový archiv ZIP]({downloads}/NexusFM-{version}-source.zip)\n"
            f"- [Linux – zdrojový archiv TAR.GZ]({downloads}/NexusFM-{version}-source.tar.gz)\n\n"
            f"[Kontrolní součty všech balíčků a zdrojů]({downloads}/SHA256SUMS)\n")


def validate_source(path, version, root):
    prefix = f"NexusFM-{version}-source/"
    wanted = ("Cargo.toml", "Cargo.lock", "CHANGELOG.md")
    if path.suffix == ".zip":
        with zipfile.ZipFile(path) as archive:
            for name in wanted:
                if archive.read(prefix + name) != (root / name).read_bytes():
                    raise ValueError("Source archive does not match checkout: " + name)
    else:
        with tarfile.open(path, "r:gz") as archive:
            for name in wanted:
                member = archive.extractfile(prefix + name)
                if member is None or member.read() != (root / name).read_bytes():
                    raise ValueError("Source archive does not match checkout: " + name)


def prepare(linux, windows, output, root=ROOT, tag=None):
    version = version_from_cargo(root / "Cargo.toml")
    if tag is not None and tag != "v" + version:
        raise ValueError("Tag does not match Cargo.toml: " + tag)
    names_by_platform = artifact_names(version)
    installer = f"NexusFM-{version}-windows-x64-setup.exe"
    linux_info = json.loads((linux / "build-info.json").read_text())
    windows_info = json.loads((windows / (installer + ".json")).read_text())
    if linux_info["version"] != version or windows_info["version"] != version:
        raise ValueError("Build output version differs from Cargo.toml")
    entries = []
    sources = []
    for platform, directory in [("linux-x86_64", linux), ("windows-x64", windows)]:
        names = names_by_platform[platform]
        for name in names:
            path = directory / name
            if not path.is_file() or path.is_symlink():
                raise ValueError("Missing regular release file: " + str(path))
            sha = digest(path)
            size = path.stat().st_size
            if platform == "linux-x86_64":
                recorded = linux_info["artifacts"][name]
                if recorded["sha256"] != sha or recorded["bytes"] != size:
                    raise ValueError("Linux build checksum mismatch: " + name)
            elif name == installer and windows_info["sha256"] != sha:
                raise ValueError("Windows build checksum mismatch")
            if "-source." in name:
                validate_source(path, version, root)
            entries.append({"name": name, "platform": platform, "bytes": size, "sha256": sha})
            sources.append(path)
    # Validate everything before creating reviewable output; never overwrite a release directory.
    notes = release_notes(root / "CHANGELOG.md", version)
    if output.exists():
        raise ValueError("Release output already exists; choose an empty destination")
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="nexus-release-", dir=output.parent) as tmp:
        stage = Path(tmp) / "release"
        stage.mkdir()
        for path, entry in zip(sources, entries):
            shutil.copyfile(path, stage / path.name)
            if digest(stage / path.name) != entry["sha256"]:
                raise ValueError("Build file changed during assembly: " + path.name)
        for name, info in [("linux-build-info.json", linux_info), ("windows-build-info.json", windows_info)]:
            (stage / name).write_text(json.dumps(info, indent=2) + "\n", encoding="utf-8")
        (stage / "RELEASE-NOTES.md").write_text(notes, encoding="utf-8")
        (stage / "release-manifest.json").write_text(json.dumps({"schema": 1, "product": "Nexus FM",
            "version": version, "tag": "v" + version, "artifacts": entries}, indent=2) + "\n", encoding="utf-8")
        write_checksums(stage)
        stage.rename(output)
    verify(output)
    return output


def export_public(directory, output):
    """Export only downloads and their checksums from a verified CI bundle."""
    verify(directory)
    manifest = json.loads((directory / "release-manifest.json").read_text(encoding="utf-8"))
    version = manifest["version"]
    if not isinstance(version, str) or not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise ValueError("Invalid release version")
    expected = sorted(name for names in artifact_names(version).values() for name in names)
    entries = manifest["artifacts"]
    if sorted(entry["name"] for entry in entries) != expected:
        raise ValueError("Release manifest must include all packages and both corresponding source archives")
    if output.exists():
        raise ValueError("Public output already exists; choose an empty destination")
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="nexus-downloads-", dir=output.parent) as tmp:
        stage = Path(tmp) / "downloads"
        stage.mkdir()
        for entry in entries:
            path = stage / entry["name"]
            shutil.copyfile(directory / path.name, path)
            if path.stat().st_size != entry["bytes"] or digest(path) != entry["sha256"]:
                raise ValueError("Release file differs from manifest: " + path.name)
        write_checksums(stage)
        verify(stage)
        stage.rename(output)
    return output


def verify(directory):
    entries = (directory / "SHA256SUMS").read_text(encoding="ascii").splitlines()
    if not entries:
        raise ValueError("Empty checksum manifest")
    names = set()
    for entry in entries:
        match = re.fullmatch(r"([0-9a-f]{64})  ([A-Za-z0-9_.-]+)", entry)
        if not match or match[2] in names or match[2] == "SHA256SUMS":
            raise ValueError("Invalid or duplicated checksum entry")
        sha, name = match.groups()
        names.add(name)
        path = directory / name
        if path.is_symlink() or not path.is_file() or digest(path) != sha:
            raise ValueError("Checksum mismatch: " + name)
    actual = {p.name for p in directory.iterdir()}
    if actual != names | {"SHA256SUMS"}:
        raise ValueError("Release directory contains unlisted files")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--linux", type=Path, default=ROOT / "dist/linux")
    parser.add_argument("--windows", type=Path, default=ROOT / "dist/windows")
    parser.add_argument("--output", type=Path)
    parser.add_argument("--tag")
    parser.add_argument("--verify", type=Path)
    parser.add_argument("--export-public", type=Path, help="Export downloads from a verified release bundle")
    parser.add_argument("--print-version", action="store_true")
    args = parser.parse_args()
    if args.print_version:
        print(version_from_cargo(ROOT / "Cargo.toml"))
    elif args.verify:
        verify(args.verify)
        print("OK: all release checksums")
    elif args.export_public:
        output = args.output or ROOT / "dist/release-public"
        print(export_public(args.export_public, output))
    else:
        print(prepare(args.linux, args.windows, args.output or ROOT / "dist/release", tag=args.tag))


if __name__ == "__main__":
    main()
