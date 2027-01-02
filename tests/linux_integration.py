"""Exercise the shipped launcher and desktop integration in isolated XDG folders."""
import json
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
import unittest
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]


class Integration(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="nexus-integration-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.prefix = self.root / "Nexus žluť '%$`\\\"" / "usr"
        self.data = self.root / "data"
        self.config = self.root / "config"
        self.log = self.root / "args.json"
        self.env = dict(os.environ, XDG_DATA_HOME=str(self.data),
                        XDG_CONFIG_HOME=str(self.config), NEXUS_TEST_ARGS=str(self.log))
        source = ROOT / "packaging/linux"
        for origin, target in [
            (source / "nexus", self.prefix / "bin/nexus"),
            (source / "integrate.py", self.prefix / "share/nexus-fm/integrate.py"),
            (source / "nexus-fm.desktop", self.prefix / "share/applications/nexus-fm.desktop"),
            (ROOT / "assets/nexus-fm.svg", self.prefix / "share/icons/hicolor/scalable/apps/nexus-fm.svg"),
        ]:
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(origin, target)
        for name in ("nexus-fm-dolphin.desktop", "nexus-fm.nemo_action", "nexus-fm-background.nemo_action"):
            target = self.prefix / "share/nexus-fm/integrations" / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source / name, target)
        self.launcher = self.prefix / "bin/nexus"
        self.launcher.chmod(0o755)
        binary = self.prefix / "lib/nexus-fm/NFM"
        binary.parent.mkdir(parents=True)
        binary.write_text("#!/usr/bin/env python3\nimport os,sys,json\n"
                          "from pathlib import Path\n"
                          "Path(os.environ['NEXUS_TEST_ARGS']).write_text(json.dumps(sys.argv[1:]))\n")
        binary.chmod(0o755)

    def command(self, *args, success=True, env=None):
        result = subprocess.run([str(self.launcher), *args], env=env or self.env,
                                text=True, capture_output=True)
        self.assertEqual(result.returncode == 0, success, result.stderr)
        return result

    def arguments(self):
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            if self.log.exists():
                try:
                    return json.loads(self.log.read_text())
                except json.JSONDecodeError:
                    pass
            time.sleep(0.01)
        self.fail("The payload was not invoked")

    def test_launcher_resolves_symlink_and_forwards_arguments(self):
        link = self.root / "nexus"
        link.symlink_to(self.launcher)
        subprocess.run([str(link), "--tui", "--", "/tmp/a b", "/tmp/žluť"], env=self.env, check=True)
        self.assertEqual(self.arguments(), ["--tui", "--", "/tmp/a b", "/tmp/žluť"])

    def test_uri_and_nautilus_keep_special_characters_literal(self):
        directory = self.root / 'žluť\n$() ` % " folder'
        directory.mkdir()
        self.command("--open-here", directory.as_uri())
        self.assertEqual(self.arguments(), ["--gui", "--", str(directory)])
        self.log.unlink()
        file = directory / "soubor.txt"
        file.write_text("data")
        env = dict(self.env, NAUTILUS_SCRIPT_SELECTED_URIS=file.as_uri() + "\n")
        self.command("--nautilus", env=env)
        self.assertEqual(self.arguments(), ["--gui", "--", str(directory)])

    def test_remote_uri_is_rejected(self):
        self.command("--open-here", "sftp://server/private", success=False)
        self.assertFalse(self.log.exists())
        self.command("--open-here", "file://remotehost/tmp", success=False)
        self.assertFalse(self.log.exists())

    def test_integration_update_and_removal_preserve_other_settings(self):
        thunar = self.config / "Thunar/uca.xml"
        thunar.parent.mkdir(parents=True)
        thunar.write_text('<actions><action><unique-id>other</unique-id><command>keep %f</command></action></actions>')
        prefs = self.config / "NFM/preferences.v1"
        prefs.parent.mkdir(parents=True)
        prefs.write_text("Keep my settings")
        self.command("--integrate", "--thunar")
        self.command("--integrate")
        self.assertEqual(len(ET.parse(thunar).getroot().findall("action")), 2)
        desktop = self.data / "applications/nexus-fm.desktop"
        subprocess.run(["desktop-file-validate", str(desktop)], check=True)
        other = self.data / "applications/other.desktop"
        other.write_text("Keep my launcher")
        desktop.write_text(desktop.read_text() + "\n# user modification\n")
        self.command("--unintegrate")
        self.assertTrue(desktop.exists())
        self.assertEqual(other.read_text(), "Keep my launcher")
        self.assertEqual(prefs.read_text(), "Keep my settings")
        actions = ET.parse(thunar).getroot().findall("action")
        self.assertEqual([a.findtext("unique-id") for a in actions], ["other"])
        self.assertFalse((self.data / "nautilus/scripts/Otevřít v Nexus FM").exists())

    def test_saved_language_and_one_time_override_localize_integration(self):
        language = self.config / "NFM/language.v1"
        language.parent.mkdir(parents=True)
        language.write_text("cs\n")
        result = self.command("--integrate", "--thunar")
        self.assertIn("Integrace Nexus FM přidána", result.stdout)
        self.assertTrue((self.data / "nautilus/scripts/Otevřít v Nexus FM").is_file())
        thunar = self.config / "Thunar/uca.xml"
        self.assertIn("Otevřít v Nexus FM", thunar.read_text())
        result = self.command("--lang", "en", "--integrate")
        self.assertIn("Nexus FM integration added", result.stdout)
        self.assertTrue((self.data / "nautilus/scripts/Open in Nexus FM").is_file())
        self.assertFalse((self.data / "nautilus/scripts/Otevřít v Nexus FM").exists())
        self.assertIn("Open in Nexus FM", thunar.read_text())
        self.assertEqual(language.read_text(), "cs\n")
        directory = self.root / "folder"
        directory.mkdir()
        self.command("--lang=en", "--open-here", str(directory))
        self.assertEqual(self.arguments(), ["--lang", "en", "--gui", "--", str(directory)])
        self.command("--unintegrate")
        self.assertFalse((self.data / "nautilus/scripts/Open in Nexus FM").exists())

    def test_existing_unowned_desktop_is_not_overwritten(self):
        desktop = self.data / "applications/nexus-fm.desktop"
        desktop.parent.mkdir(parents=True)
        desktop.write_text("This belongs to the user")
        self.command("--integrate", success=False)
        self.assertEqual(desktop.read_text(), "This belongs to the user")
        self.assertFalse((self.data / "nemo/actions/nexus-fm.nemo_action").exists())

    def test_invalid_manifest_cannot_remove_files_outside_data(self):
        self.command("--integrate")
        outside = self.root / "outside.txt"
        outside.write_text("Keep this file")
        path = self.data / "nexus-fm/integration.json"
        state = json.loads(path.read_text())
        state["files"][str(self.data / "../outside.txt")] = hashlib.sha256(outside.read_bytes()).hexdigest()
        path.write_text(json.dumps(state))
        self.command("--unintegrate", success=False)
        self.assertEqual(outside.read_text(), "Keep this file")
        self.assertTrue((self.data / "applications/nexus-fm.desktop").exists())

    @unittest.skipUnless(shutil.which("gio"), "gio is unavailable")
    def test_generated_desktop_exec_is_parsed_by_gio(self):
        self.command("--integrate")
        desktop = self.data / "applications/nexus-fm.desktop"
        result = subprocess.run(["gio", "launch", str(desktop)], env=self.env,
                                text=True, capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.arguments(), ["--gui"])


if __name__ == "__main__":
    unittest.main()
