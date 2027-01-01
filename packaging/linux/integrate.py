#!/usr/bin/env python3
"""Per-user desktop integration. Never set the default directory handler."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
from urllib.parse import unquote_to_bytes, urlsplit
import xml.etree.ElementTree as ET

ACTION_ID = "nexus-fm-open-here-v1"


def desktop_word(value):
    # Desktop Exec quoting is not shell quoting. Literal % needs its own escape.
    escaped = []
    for char in str(value):
        if char == "\\":
            escaped.append("\\\\\\\\")
        elif char in '\"`$':
            escaped.append("\\\\" + char)
        else:
            escaped.append({"%": "%%", "\n": "\\n", "\r": "\\r", "\t": "\\t"}.get(char, char))
    return '"' + "".join(escaped) + '"'


def desktop_value(value):
    return str(value).replace("\\", "\\\\").replace("\n", "\\n").replace("\r", "\\r")


def local_path(value):
    if value.startswith("file:"):
        uri = urlsplit(value)
        if uri.netloc not in ("", "localhost") or uri.query or uri.fragment:
            raise ValueError("Podporována jsou pouze místní umístění file://.")
        value = os.fsdecode(unquote_to_bytes(uri.path))
    elif "://" in value:
        raise ValueError("Nexus FM otevírá místní soubory a složky.")
    path = Path(value)
    if not path.is_absolute():
        raise ValueError("Umístění musí být absolutní cesta.")
    if path.is_file():
        path = path.parent
    if not path.is_dir():
        raise ValueError("Složka není dostupná: " + str(path))
    return path


def open_here(launcher, values, nautilus=False):
    if nautilus:
        selected = os.environ.get("NAUTILUS_SCRIPT_SELECTED_URIS", "")
        if selected:
            values = selected.splitlines()
        elif os.environ.get("NAUTILUS_SCRIPT_CURRENT_URI"):
            values = [os.environ["NAUTILUS_SCRIPT_CURRENT_URI"]]
        else:
            values = [os.getcwd()]
    paths = [local_path(value) for value in values[:2]]
    if not paths:
        paths = [Path.cwd()]
    # No shell: quotes, percent signs, dollar signs and newlines remain literal.
    subprocess.Popen([str(launcher), "--gui", "--", *map(str, paths)],
                     start_new_session=True, close_fds=True)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def write_atomic(path, data, mode=0o644):
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, temporary = tempfile.mkstemp(prefix=".nexus-fm-", dir=path.parent)
    try:
        with os.fdopen(fd, "wb") as stream:
            stream.write(data)
            stream.flush()
            os.fsync(stream.fileno())
        os.chmod(temporary, mode)
        os.replace(temporary, path)
    finally:
        if os.path.exists(temporary):
            os.unlink(temporary)


def thunar_action(path, launcher, remove=False):
    if path.is_symlink():
        raise ValueError("Nastavení Thunaru je symbolický odkaz; soubor nebyl změněn.")
    original = path.read_bytes() if path.exists() else None
    parser = ET.XMLParser(target=ET.TreeBuilder(insert_comments=True))
    root = ET.fromstring(original, parser=parser) if original else ET.Element("actions")
    if root.tag != "actions":
        raise ValueError("Neznámý formát nastavení Thunaru; soubor nebyl změněn.")
    for action in list(root):
        if action.findtext("unique-id") == ACTION_ID:
            root.remove(action)
    if not remove:
        action = ET.SubElement(root, "action")
        for key, value in {
            "icon": "nexus-fm", "name": "Otevřít v Nexus FM",
            "unique-id": ACTION_ID, "command": "/usr/bin/env -- " + shlex.quote(str(launcher).replace("%", "%%")) + " --open-here %f",
            "description": "Otevřít vybranou místní složku", "patterns": "*",
            "directories": "", "startup-notify": "",
        }.items():
            ET.SubElement(action, key).text = value
    if (path.read_bytes() if path.exists() else None) != original:
        raise ValueError("Nastavení Thunaru se změnilo. Zavři Thunar a zkus to znovu.")
    if original is not None or not remove:
        write_atomic(path, ET.tostring(root, encoding="utf-8", xml_declaration=True))


def integrate(prefix, launcher, remove=False, thunar=False):
    data = Path(os.environ.get("XDG_DATA_HOME", str(Path.home() / ".local/share")))
    config = Path(os.environ.get("XDG_CONFIG_HOME", str(Path.home() / ".config")))
    if not data.is_absolute() or not config.is_absolute():
        raise ValueError("XDG_DATA_HOME a XDG_CONFIG_HOME musí být absolutní cesty.")
    state_path = data / "nexus-fm/integration.json"
    old = json.loads(state_path.read_text()) if state_path.exists() else {"files": {}}
    if not isinstance(old.get("files"), dict):
        raise ValueError("Neplatný záznam integrace.")
    for name in old["files"]:
        path = Path(name)
        if not path.is_absolute() or data.resolve() not in path.resolve().parents:
            raise ValueError("Neplatná cesta v záznamu integrace.")
    source = prefix / "share/nexus-fm/integrations"
    files = {}
    if not remove:
        # GIO checks the executable before expanding %% field codes. Keep its
        # first token fixed so portable paths containing '%' can still launch.
        quoted = "/usr/bin/env -- " + desktop_word(launcher)
        files[data / "applications/nexus-fm.desktop"] = (
            (prefix / "share/applications/nexus-fm.desktop").read_text()
            .replace("Exec=nexus ", "Exec=" + quoted + " ")
            .replace("TryExec=nexus", "TryExec=" + desktop_value(launcher)), 0o644)
        for name, target in [
            ("nexus-fm-dolphin.desktop", "kio/servicemenus/nexus-fm.desktop"),
            ("nexus-fm.nemo_action", "nemo/actions/nexus-fm.nemo_action"),
            ("nexus-fm-background.nemo_action", "nemo/actions/nexus-fm-background.nemo_action"),
        ]:
            text = (source / name).read_text().replace("Exec=nexus ", "Exec=" + quoted + " ")
            text = text.replace("Dependencies=nexus;\n", "")
            files[data / target] = (text, 0o755 if name.endswith(".desktop") else 0o644)
        # Native script menus are per-user in Nautilus; no writes to other homes.
        files[data / "nautilus/scripts/Otevřít v Nexus FM"] = (
            "#!/bin/sh\nexec " + shlex.quote(str(launcher)) + " --nautilus\n", 0o755)
        svg = prefix / "share/icons/hicolor/scalable/apps/nexus-fm.svg"
        files[data / "icons/hicolor/scalable/apps/nexus-fm.svg"] = (svg.read_text(), 0o644)
    # Preflight before writing anything. Do not overwrite another installation's files.
    for path in files:
        if path.is_symlink() or (path.exists() and old["files"].get(str(path)) != digest(path.read_bytes())):
            raise ValueError("Integrace nepřepsala existující nebo upravený soubor: " + str(path))
    use_thunar = thunar or old.get("thunar", False)
    if use_thunar:
        thunar_action(config / "Thunar/uca.xml", launcher, remove=remove)
    for name, expected in old["files"].items():
        path = Path(name)
        if path not in files and path.is_file() and not path.is_symlink():
            if digest(path.read_bytes()) == expected:
                path.unlink()
            else:
                print("Ponechávám upravený soubor: " + name, file=sys.stderr)
    if remove:
        state_path.unlink(missing_ok=True)
    else:
        state = {"files": {}, "thunar": use_thunar}
        for path, (text, mode) in files.items():
            content = text.encode("utf-8")
            write_atomic(path, content, mode)
            state["files"][str(path)] = digest(content)
        write_atomic(state_path, (json.dumps(state, indent=2) + "\n").encode())
    cache = subprocess.run(["sh", "-c", 'command -v update-desktop-database'],
                           capture_output=True, text=True)
    if cache.returncode == 0:
        subprocess.run([cache.stdout.strip(), str(data / "applications")], check=False)
    print("Integrace Nexus FM odebrána." if remove else "Integrace Nexus FM přidána. Znovu otevři správce souborů.")


def main():
    # The shell launcher consumes these options; paths are never interpreted as options.
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["integrate", "unintegrate", "open-here", "nautilus"])
    parser.add_argument("--launcher", required=True, type=Path)
    parser.add_argument("--prefix", required=True, type=Path)
    parser.add_argument("--thunar", action="store_true", help="sloučit vlastní akci do Thunar/uca.xml")
    parser.add_argument("paths", nargs="*")
    # A leading --action is a value here, not an argparse option.
    action = sys.argv[1].removeprefix("--") if len(sys.argv) > 1 else ""
    args = parser.parse_intermixed_args([action, *sys.argv[2:]])
    if action in ("open-here", "nautilus"):
        open_here(args.launcher, args.paths, nautilus=action == "nautilus")
    else:
        integrate(args.prefix, args.launcher, remove=action == "unintegrate", thunar=args.thunar)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, ET.ParseError) as error:
        print("Nexus FM: " + str(error), file=sys.stderr)
        sys.exit(1)
