#!/usr/bin/env python3
"""Check declared licenses and notice coverage of the shipped feature set.

Uses cargo tree to exclude unused optional dependencies from cargo metadata.
No third-party Python modules are needed. This is not a vulnerability scanner
or a substitute for reviewing upstream license texts when dependencies change.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
TARGETS = (
    "x86_64-unknown-linux-gnu",
    "x86_64-pc-windows-msvc",
    "x86_64-pc-windows-gnu",
)
# Expressions reviewed for 0.9.2. A new expression requires manual review.
# AND obligations apply together; OR alternatives are not all mandatory.
REVIEWED = {
    "MIT", "Apache-2.0", "MIT OR Apache-2.0", "Apache-2.0 OR MIT",
    "MIT/Apache-2.0", "Apache-2.0/MIT", "Apache-2.0 AND MIT",
    "MIT OR Apache-2.0 OR Zlib", "MIT OR Zlib OR Apache-2.0",
    "Zlib OR Apache-2.0 OR MIT", "0BSD OR MIT OR Apache-2.0",
    "BSD-2-Clause OR Apache-2.0", "BSD-2-Clause OR Apache-2.0 OR MIT",
    "BSD-3-Clause OR Apache-2.0", "Unlicense OR MIT", "ISC", "BSL-1.0",
    "Unicode-3.0",
    # 0.9.6: ring, rustls, subtle and the Mozilla root certificate data.
    "Apache-2.0 AND ISC", "Apache-2.0 OR ISC OR MIT", "BSD-3-Clause", "CDLA-Permissive-2.0",
    "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT",
    "(MIT OR Apache-2.0) AND Unicode-3.0",
    "(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0",
}


def cargo(args, offline):
    return subprocess.check_output(
        ["cargo", *args, "--locked", *(["--offline"] if offline else [])],
        cwd=ROOT, text=True, encoding="utf-8",
    )


def inventory(offline):
    packages = {}
    sources = {}
    for target in TARGETS:
        metadata = json.loads(cargo([
            "metadata", "--format-version", "1", "--filter-platform", target,
        ], offline))
        tree = cargo([
            "tree", "--target", target, "--prefix", "none", "--format", "{p}",
            "--edges", "normal,build",
        ], offline)
        active = set(re.findall(r"^([\w-]+) v([^\s]+)", tree, re.MULTILINE))
        for package in metadata["packages"]:
            key = (package["name"], package["version"])
            if not package["source"] or key not in active:
                continue
            expression = package["license"]
            if expression not in REVIEWED:
                raise ValueError(f"Ručně zkontroluj licenci {key}: {expression!r}")
            item = packages.setdefault(key, {
                "name": key[0], "version": key[1], "license": expression, "targets": [],
            })
            item["targets"].append(target)
            sources[key] = package
    result = {
        "schema": 1,
        "cargo_lock_sha256": hashlib.sha256((ROOT / "Cargo.lock").read_bytes()).hexdigest(),
        "features": "default (includes the dependencies of --no-default-features)",
        "targets": list(TARGETS),
        "packages": [packages[key] for key in sorted(packages)],
    }
    return result, sources


def notice_missing(text, item):
    header = re.escape(item["name"] + " " + item["version"])
    return not re.search(r"^" + header + r"\s", text, re.MULTILINE)


def append_notice(text, package):
    root = Path(package["manifest_path"]).parent
    files = sorted(path for path in root.rglob("*") if path.is_file() and
                   path.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE")))
    if not files:
        raise ValueError(f"Doplň licenční texty ručně: {package['name']} {package['version']}")
    text += f"\n\n{package['name']} {package['version']}   {package['license']}\n"
    text += "\n".join(package["authors"]) + "\n" + (package["repository"] or "") + "\n"
    for path in files:
        text += f"\n--- {path.relative_to(root).as_posix()} ---\n"
        text += path.read_text(encoding="utf-8").rstrip() + "\n"
    return text


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--check", action="store_true", help="ověřit beze změny souborů (výchozí)")
    modes.add_argument("--write", action="store_true", help="obnovit inventář a doplnit chybějící notices")
    parser.add_argument("--offline", action="store_true", help="použít jen místní Cargo cache")
    args = parser.parse_args()
    result, sources = inventory(args.offline)
    notice_path = ROOT / "notices/crates.txt"
    text = notice_path.read_text(encoding="utf-8")
    missing = [item for item in result["packages"] if notice_missing(text, item)]
    audit_path = ROOT / "notices/dependencies.json"
    if args.write:
        for item in missing:
            text = append_notice(text, sources[(item["name"], item["version"])])
        notice_path.write_text(text, encoding="utf-8")
        audit_path.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    else:
        if missing:
            raise ValueError("Chybí notices: " + ", ".join(i["name"] + " " + i["version"] for i in missing))
        if not audit_path.exists() or json.loads(audit_path.read_text(encoding="utf-8")) != result:
            raise ValueError("Inventář neodpovídá závislostem. Zkontroluj změny a spusť --write.")
    print(f"OK: {len(result['packages'])} knihoven, {len(TARGETS)} cílové platformy; licence a notices.")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, subprocess.CalledProcessError) as error:
        print(f"Kontrola licencí selhala: {error}", file=sys.stderr)
        sys.exit(1)
