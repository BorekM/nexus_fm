#!/usr/bin/env python3
"""Per-user desktop integration. Never set the default directory handler."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shlex
import stat
import subprocess
import sys
import tempfile
from urllib.parse import unquote_to_bytes, urlsplit
import xml.etree.ElementTree as ET

ACTION_ID = "nexus-fm-open-here-v1"


# Integration commands share the application's saved choice. Desktop formats
# with localized fields continue to follow the desktop session's own locale.
LANGUAGE = "en"


def saved_language():
    root = Path(os.environ.get("XDG_CONFIG_HOME", str(Path.home() / ".config")))
    if not root.is_absolute():
        return "en"
    current, legacy = root / "NFM", root / "nexus-fm"
    directory = legacy if not current.exists() and legacy.is_dir() else current
    try:
        descriptor = os.open(directory / "language.v1", os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW)
        with os.fdopen(descriptor, "rb") as stream:
            if not stat.S_ISREG(os.fstat(stream.fileno()).st_mode):
                return "en"
            value = stream.read(16).strip()
        return "cs" if value == b"cs" else "en"
    except OSError:
        return "en"


def tr(cs, en):
    return cs if LANGUAGE == "cs" else en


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
            raise ValueError(tr("Podporována jsou pouze místní umístění file://.", "Only local file:// locations are supported."))
        value = os.fsdecode(unquote_to_bytes(uri.path))
    elif "://" in value:
        raise ValueError(tr("Nexus FM otevírá místní soubory a složky.", "Nexus FM opens local files and folders."))
    path = Path(value)
    if not path.is_absolute():
        raise ValueError(tr("Umístění musí být absolutní cesta.", "Location must be an absolute path."))
    if path.is_file():
        path = path.parent
    if not path.is_dir():
        raise ValueError(tr("Složka není dostupná: ", "Folder is not available: ") + str(path))
    return path


def open_here(launcher, values, nautilus=False, language=None):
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
    subprocess.Popen([str(launcher), *(["--lang", language] if language else []), "--gui", "--", *map(str, paths)],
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
        raise ValueError(tr("Nastavení Thunaru je symbolický odkaz; soubor nebyl změněn.", "Thunar settings are a symbolic link; the file was not changed."))
    original = path.read_bytes() if path.exists() else None
    parser = ET.XMLParser(target=ET.TreeBuilder(insert_comments=True))
    root = ET.fromstring(original, parser=parser) if original else ET.Element("actions")
    if root.tag != "actions":
        raise ValueError(tr("Neznámý formát nastavení Thunaru; soubor nebyl změněn.", "Unknown Thunar settings format; the file was not changed."))
    for action in list(root):
        if action.findtext("unique-id") == ACTION_ID:
            root.remove(action)
    if not remove:
        action = ET.SubElement(root, "action")
        for key, value in {
            "icon": "nexus-fm", "name": tr("Otevřít v Nexus FM", "Open in Nexus FM"),
            "unique-id": ACTION_ID, "command": "/usr/bin/env -- " + shlex.quote(str(launcher).replace("%", "%%")) + " --open-here %f",
            "description": tr("Otevřít vybranou místní složku", "Open the selected local folder"), "patterns": "*",
            "directories": "", "startup-notify": "",
        }.items():
            ET.SubElement(action, key).text = value
    if (path.read_bytes() if path.exists() else None) != original:
        raise ValueError(tr("Nastavení Thunaru se změnilo. Zavři Thunar a zkus to znovu.", "Thunar settings changed. Close Thunar and try again."))
    if original is not None or not remove:
        write_atomic(path, ET.tostring(root, encoding="utf-8", xml_declaration=True))


def integrate(prefix, launcher, remove=False, thunar=False):
    data = Path(os.environ.get("XDG_DATA_HOME", str(Path.home() / ".local/share")))
    config = Path(os.environ.get("XDG_CONFIG_HOME", str(Path.home() / ".config")))
    if not data.is_absolute() or not config.is_absolute():
        raise ValueError(tr("XDG_DATA_HOME a XDG_CONFIG_HOME musí být absolutní cesty.", "XDG_DATA_HOME and XDG_CONFIG_HOME must be absolute paths."))
    state_path = data / "nexus-fm/integration.json"
    old = json.loads(state_path.read_text()) if state_path.exists() else {"files": {}}
    if not isinstance(old.get("files"), dict):
        raise ValueError(tr("Neplatný záznam integrace.", "Invalid integration record."))
    for name in old["files"]:
        path = Path(name)
        if not path.is_absolute() or data.resolve() not in path.resolve().parents:
            raise ValueError(tr("Neplatná cesta v záznamu integrace.", "Invalid path in integration record."))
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
        files[data / "nautilus/scripts" / tr("Otevřít v Nexus FM", "Open in Nexus FM")] = (
            "#!/bin/sh\nexec " + shlex.quote(str(launcher)) + " --nautilus\n", 0o755)
        svg = prefix / "share/icons/hicolor/scalable/apps/nexus-fm.svg"
        files[data / "icons/hicolor/scalable/apps/nexus-fm.svg"] = (svg.read_text(), 0o644)
    # Preflight before writing anything. Do not overwrite another installation's files.
    for path in files:
        if path.is_symlink() or (path.exists() and old["files"].get(str(path)) != digest(path.read_bytes())):
            raise ValueError(tr("Integrace nepřepsala existující nebo upravený soubor: ", "Integration did not overwrite an existing or modified file: ") + str(path))
    use_thunar = thunar or old.get("thunar", False)
    if use_thunar:
        thunar_action(config / "Thunar/uca.xml", launcher, remove=remove)
    for name, expected in old["files"].items():
        path = Path(name)
        if path not in files and path.is_file() and not path.is_symlink():
            if digest(path.read_bytes()) == expected:
                path.unlink()
            else:
                print(tr("Ponechávám upravený soubor: ", "Keeping modified file: ") + name, file=sys.stderr)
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
    print(tr("Integrace Nexus FM odebrána.", "Nexus FM integration removed.") if remove else tr("Integrace Nexus FM přidána. Znovu otevři správce souborů.", "Nexus FM integration added. Reopen your file manager."))


def main():
    global LANGUAGE
    LANGUAGE = saved_language()
    # The shell launcher consumes these options; paths are never interpreted as options.
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["integrate", "unintegrate", "open-here", "nautilus"])
    parser.add_argument("--launcher", required=True, type=Path)
    parser.add_argument("--prefix", required=True, type=Path)
    parser.add_argument("--lang", choices=["en", "cs"], help="language / jazyk")
    parser.add_argument("--thunar", action="store_true", help=tr("sloučit vlastní akci do Thunar/uca.xml", "merge a custom action into Thunar/uca.xml"))
    parser.add_argument("paths", nargs="*")
    # A leading --action is a value here, not an argparse option.
    action = sys.argv[1].removeprefix("--") if len(sys.argv) > 1 else ""
    args = parser.parse_intermixed_args([action, *sys.argv[2:]])
    if args.lang:
        LANGUAGE = args.lang
    if action in ("open-here", "nautilus"):
        open_here(args.launcher, args.paths, nautilus=action == "nautilus", language=args.lang)
    else:
        integrate(args.prefix, args.launcher, remove=action == "unintegrate", thunar=args.thunar)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, ET.ParseError) as error:
        print("Nexus FM: " + str(error), file=sys.stderr)
        sys.exit(1)
