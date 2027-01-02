#!/usr/bin/env python3
"""Prepare version files and license inventory without creating commits or tags."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
VERSION = r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"
FILES = ("Cargo.toml", "Cargo.lock", "CHANGELOG.md", "CHANGELOG.cs.md", "README.md", "README.cs.md",
         "notices/dependencies.json", "notices/crates.txt")


def version_numbers(version):
    if not re.fullmatch(VERSION, version):
        raise ValueError("Použij stabilní verzi ve tvaru 0.9.9, bez předpony v.")
    return tuple(map(int, version.split(".")))


def package_version(text):
    package = re.search(r"(?ms)^\[package\][^\n]*\n(.*?)(?=^\[|\Z)", text)
    field = re.search(r'(?m)^version[ \t]*=[ \t]*"([^"\r\n]+)"', package[1]) if package else None
    if not field:
        raise ValueError("V Cargo.toml chybí verze balíčku.")
    version_numbers(field[1])
    start, end = field.span(1)
    return field[1], (package.start(1) + start, package.start(1) + end)


def changelog_section(text, version):
    return re.search(r"(?ms)^## \[" + re.escape(version) + r"\][^\n]*\n(.*?)(?=^## |\Z)", text)


def update_changelog(text, version, notes):
    section = changelog_section(text, version)
    if notes is None:
        if not section or not section[1].strip():
            raise ValueError(f"Doplň oddíl ## [{version}] do CHANGELOG.md nebo použij --notes.")
        return text
    if not notes.strip():
        raise ValueError("Poznámky k vydání nesmějí být prázdné.")
    newline = "\r\n" if "\r\n" in text else "\n"
    body = notes.strip().replace("\r\n", "\n").replace("\n", newline)
    entry = f"## [{version}]{newline}{newline}{body}{newline}{newline}"
    if section:
        return text[:section.start()] + entry + text[section.end():]
    first = re.search(r"(?m)^## ", text)
    if first:
        return text[:first.start()] + entry + text[first.start():]
    return text.rstrip() + newline + newline + entry


def readme_version(text):
    match = re.search(r"(?m)^# Nexus FM (" + VERSION + r")[ \t]*\r?$", text)
    if not match:
        raise ValueError("V README.md chybí titulek # Nexus FM VERZE.")
    return match


def check(root, expected=None):
    version, _ = package_version((root / "Cargo.toml").read_text(encoding="utf-8"))
    if expected is not None and version != expected:
        raise ValueError(f"Očekávaná verze {expected} neodpovídá Cargo.toml ({version}).")
    lock_bytes = (root / "Cargo.lock").read_bytes()
    packages = re.split(r"(?m)^\[\[package\]\][^\n]*\n", lock_bytes.decode("utf-8"))[1:]
    own = [entry for entry in packages if re.search(r'(?m)^name = "NFM"\r?$', entry)]
    if len(own) != 1 or not re.search(r'(?m)^version = "' + re.escape(version) + r'"\r?$', own[0]):
        raise ValueError("Cargo.lock neodpovídá verzi aplikace. Spusť scripts/prepare-version.py.")
    inventory = json.loads((root / "notices/dependencies.json").read_text(encoding="utf-8"))
    if inventory.get("cargo_lock_sha256") != hashlib.sha256(lock_bytes).hexdigest():
        raise ValueError("Licenční inventář neodpovídá Cargo.lock. Spusť scripts/prepare-version.py.")
    update_changelog((root / "CHANGELOG.md").read_text(encoding="utf-8"), version, None)
    update_changelog((root / "CHANGELOG.cs.md").read_text(encoding="utf-8"), version, None)
    for name in ("README.md", "README.cs.md"):
        if readme_version((root / name).read_text(encoding="utf-8"))[1] != version:
            raise ValueError(f"Version in {name} does not match Cargo.toml.")
    return version


def run(command, root, quiet=False):
    # Child Python tools inherit the same UTF-8 output contract as this CLI.
    environment = dict(os.environ, PYTHONUTF8="1", PYTHONIOENCODING="utf-8")
    subprocess.run(command, cwd=root, check=True, env=environment,
                   stdout=subprocess.DEVNULL if quiet else None)


def prepare(root, version=None, notes=None, offline=False, notes_cs=None):
    before = {name: (root / name).read_bytes() if (root / name).exists() else None for name in FILES}
    manifest = before["Cargo.toml"].decode("utf-8")
    current, (start, end) = package_version(manifest)
    version = version or current
    if version_numbers(version) < version_numbers(current):
        raise ValueError(f"Nová verze {version} nesmí být nižší než {current}.")
    changes = {"Cargo.toml": manifest[:start] + version + manifest[end:]}
    for name, body in (("CHANGELOG.md", notes), ("CHANGELOG.cs.md", notes_cs)):
        changes[name] = update_changelog(before[name].decode("utf-8"), version, body)
    for name in ("README.md", "README.cs.md"):
        readme = before[name].decode("utf-8")
        heading = readme_version(readme)
        changes[name] = readme[:heading.start(1)] + version + readme[heading.end(1):]
    try:
        for name, text in changes.items():
            (root / name).write_bytes(text.encode("utf-8"))
        flags = ["--offline"] if offline else []
        print(f"Obnovuji Cargo.lock pro verzi {version}…", flush=True)
        # Metadata refreshes the lockfile without upgrading all dependencies or
        # requiring native GUI build tools. Keep --locked for subsequent checks.
        run(["cargo", "metadata", "--format-version", "1", *flags], root, quiet=True)
        audit = [sys.executable, str(root / "scripts/audit-licenses.py")]
        run([*audit, "--write", *flags], root)
        run([*audit, "--check", *flags], root)
        run(["cargo", "metadata", "--format-version", "1", "--locked", *flags], root, quiet=True)
        check(root, version)
    except BaseException:
        for name, data in before.items():
            path = root / name
            if data is None:
                path.unlink(missing_ok=True)
            elif not path.exists() or path.read_bytes() != data:
                path.write_bytes(data)
        raise
    return version


def main():
    # Redirected Windows output may otherwise use cp1252, which cannot encode
    # Czech diagnostics. Configure both streams before argparse or error output.
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version", nargs="?", help="nová verze; bez argumentu opraví současnou verzi")
    parser.add_argument("--notes", help="English CHANGELOG section for this version")
    parser.add_argument("--notes-cs", help="Czech CHANGELOG section for this version")
    parser.add_argument("--offline", action="store_true", help="použít místní Cargo cache")
    parser.add_argument("--check", action="store_true", help="rychlá kontrola souborů beze změn a bez sítě")
    args = parser.parse_args()
    if args.check:
        if args.notes is not None or args.notes_cs is not None:
            parser.error("--notes and --notes-cs cannot be used with --check")
        version = check(ROOT, args.version)
        print(f"OK: verze {version}, Cargo.lock, hash inventáře, CHANGELOG a README.")
    else:
        version = prepare(ROOT, args.version, args.notes, args.offline, args.notes_cs)
        print(f"Připraveno: {version}. Projdi git diff, commitni změny a pak vytvoř tag v{version}.")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f"Příprava verze selhala: {error}", file=sys.stderr)
        sys.exit(1)
