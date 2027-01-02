#!/usr/bin/env python3
"""Exercise version preparation with real offline Cargo in temporary projects."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("prepare_version", ROOT / "scripts/prepare-version.py")
version_tool = importlib.util.module_from_spec(spec)
spec.loader.exec_module(version_tool)


class VersionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="nexus-version-test-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        for directory in ("src", "scripts", "notices", "dep/src"):
            (self.root / directory).mkdir(parents=True)
        (self.root / "Cargo.toml").write_text(
            '[package]\nname = "NFM"\nversion = "1.0.0" # keep comment\nedition = "2021"\n'
            '[dependencies]\nfixture-dep = { path = "dep", version = "2.0.0" }\n')
        (self.root / "Cargo.lock").write_text(
            'version = 3\n\n[[package]]\nname = "NFM"\nversion = "1.0.0"\n'
            'dependencies = ["fixture-dep"]\n\n[[package]]\nname = "fixture-dep"\nversion = "2.0.0"\n')
        (self.root / "src/main.rs").write_text('fn main() {}\n')
        (self.root / "dep/Cargo.toml").write_text(
            '[package]\nname = "fixture-dep"\nversion = "2.0.0"\nedition = "2021"\n')
        (self.root / "dep/src/lib.rs").write_text('pub fn fixture() {}\n')
        (self.root / "README.md").write_text('# Nexus FM 1.0.0\n\n## 0.9.0 - History\n')
        shutil.copyfile(self.root / "README.md", self.root / "README.cs.md")
        self.history = '# History\n\n## [1.0.0]\n\n- Previous release.\n'
        (self.root / "CHANGELOG.md").write_text(self.history)
        (self.root / "CHANGELOG.cs.md").write_text(self.history)
        (self.root / "notices/crates.txt").write_text('Preserve existing notices.\n')
        (self.root / "notices/dependencies.json").write_text('{}\n')
        for name in ("audit-licenses.py", "prepare-version.py"):
            shutil.copyfile(ROOT / "scripts" / name, self.root / "scripts" / name)

    def snapshot(self):
        return {name: (self.root / name).read_bytes() for name in version_tool.FILES}

    def prepare(self, version=None, notes=None):
        return version_tool.prepare(self.root, version, notes, offline=True, notes_cs=notes)

    def test_prepares_all_version_files_and_preserves_dependency_versions_and_history(self):
        self.assertEqual(self.prepare("1.0.1", "- New release."), "1.0.1")
        self.assertEqual(version_tool.check(self.root, "1.0.1"), "1.0.1")
        manifest = (self.root / "Cargo.toml").read_text(encoding="utf-8")
        self.assertIn('version = "1.0.1" # keep comment', manifest)
        lock = (self.root / "Cargo.lock").read_text(encoding="utf-8")
        self.assertIn('name = "fixture-dep"\nversion = "2.0.0"', lock)
        inventory = json.loads((self.root / "notices/dependencies.json").read_text(encoding="utf-8"))
        self.assertEqual(inventory["cargo_lock_sha256"], hashlib.sha256((self.root / "Cargo.lock").read_bytes()).hexdigest())
        self.assertEqual(inventory["packages"], [])
        changelog = (self.root / "CHANGELOG.md").read_text(encoding="utf-8")
        self.assertIn('## [1.0.1]\n\n- New release.\n\n## [1.0.0]', changelog)
        self.assertTrue(changelog.endswith(self.history.split('## [1.0.0]')[1]))
        self.assertEqual((self.root / "README.md").read_text(encoding="utf-8"), '# Nexus FM 1.0.1\n\n## 0.9.0 - History\n')
        self.assertEqual((self.root / "notices/crates.txt").read_text(encoding="utf-8"), 'Preserve existing notices.\n')
        before = self.snapshot()
        self.prepare()
        self.assertEqual(self.snapshot(), before)

    def test_bilingual_notes_and_headings_are_required_and_roll_back_together(self):
        before = self.snapshot()
        with self.assertRaises(ValueError):
            version_tool.prepare(self.root, "1.0.1", "- English only.", offline=True)
        self.assertEqual(self.snapshot(), before)
        version_tool.prepare(self.root, "1.0.1", "- English changes.", offline=True,
                             notes_cs="- České změny.")
        self.assertIn("- English changes.", (self.root / "CHANGELOG.md").read_text(encoding="utf-8"))
        self.assertIn("- České změny.", (self.root / "CHANGELOG.cs.md").read_text(encoding="utf-8"))
        self.assertTrue((self.root / "README.cs.md").read_text(encoding="utf-8").startswith("# Nexus FM 1.0.1"))
        self.assertEqual(version_tool.check(self.root), "1.0.1")
        (self.root / "README.cs.md").write_text("# Nexus FM 0.9.9\n")
        with self.assertRaises(ValueError):
            version_tool.check(self.root)

    def test_repairs_a_manually_bumped_version_without_requiring_notes_again(self):
        path = self.root / "Cargo.toml"
        path.write_text(path.read_text(encoding="utf-8").replace('version = "1.0.0"', 'version = "1.0.1"'))
        (self.root / "CHANGELOG.md").write_text('# History\n\n## [1.0.1]\n\n- Ready.\n')
        (self.root / "CHANGELOG.cs.md").write_text('# History\n\n## [1.0.1]\n\n- Připraveno.\n', encoding="utf-8")
        self.prepare()
        self.assertEqual(version_tool.check(self.root), "1.0.1")

    def test_rejects_bad_versions_downgrades_and_missing_notes_without_writing(self):
        before = self.snapshot()
        for version in ("v1.0.1", "01.0.1", "1.0", "1.0.1-beta", "0.9.9", "1.0.1"):
            with self.subTest(version=version), mock.patch.object(version_tool, "run") as runner:
                with self.assertRaises(ValueError):
                    self.prepare(version)
                runner.assert_not_called()
                self.assertEqual(self.snapshot(), before)
        with self.assertRaises(ValueError):
            self.prepare("1.0.1", " ")
        self.assertEqual(self.snapshot(), before)

    def test_restores_all_managed_files_if_license_check_fails_after_write(self):
        before = self.snapshot()
        original_run = version_tool.run

        def fail_check(command, root, quiet=False):
            if "--check" in command:
                (root / "notices/crates.txt").write_text('Partial notice change.\n')
                raise subprocess.CalledProcessError(1, command)
            return original_run(command, root, quiet)

        with mock.patch.object(version_tool, "run", side_effect=fail_check):
            with self.assertRaises(subprocess.CalledProcessError):
                self.prepare("1.0.1", "- New release.")
        self.assertEqual(self.snapshot(), before)

    def test_check_is_read_only_and_detects_stale_lock_and_inventory(self):
        self.prepare()
        valid = self.snapshot()
        for filename, data in (
            ("Cargo.lock", valid["Cargo.lock"].replace(b'version = "1.0.0"', b'version = "0.9.9"')),
            ("notices/dependencies.json", b'{"cargo_lock_sha256": "stale"}\n'),
            ("README.md", b'# Nexus FM 0.9.9\n'),
            ("CHANGELOG.md", b'# History\n\n## [1.0.0]\n\n'),
        ):
            with self.subTest(filename=filename):
                (self.root / filename).write_bytes(data)
                before = self.snapshot()
                with self.assertRaises(ValueError), mock.patch.object(version_tool, "run") as runner:
                    version_tool.check(self.root)
                runner.assert_not_called()
                self.assertEqual(self.snapshot(), before)
                (self.root / filename).write_bytes(valid[filename])

    def test_preserves_crlf_in_edited_text_files(self):
        names = ("Cargo.toml", "CHANGELOG.md", "CHANGELOG.cs.md", "README.md", "README.cs.md")
        originals = {name: (self.root / name).read_text(encoding="utf-8").encode("utf-8")
                     for name in names}
        # Exercise both native fixture formats on every OS. Windows write_text
        # already produces CRLF, so adding CR before every LF would make CRCRLF.
        for initial_newline in (b'\n', b'\r\n'):
            with self.subTest(initial_newline=initial_newline):
                for name, data in originals.items():
                    path = self.root / name
                    path.write_bytes(data.replace(b'\n', initial_newline))
                    data = path.read_bytes().replace(b'\r\n', b'\n')
                    path.write_bytes(data.replace(b'\n', b'\r\n'))
                self.prepare("1.0.1", "- New release.")
                for name in names:
                    data = (self.root / name).read_bytes()
                    self.assertIn(b'\r\n', data)
                    remainder = data.replace(b'\r\n', b'')
                    self.assertNotIn(b'\n', remainder)
                    self.assertNotIn(b'\r', remainder)

    def test_cli_preparation_and_offline_read_only_check(self):
        command = [sys.executable, str(self.root / "scripts/prepare-version.py")]
        options = dict(capture_output=True, encoding="utf-8", env=dict(os.environ, PYTHONIOENCODING="utf-8"))
        result = subprocess.run([*command, "1.0.1", "--notes", "- CLI release.", "--notes-cs", "- České vydání.", "--offline"],
                                **options)
        self.assertEqual(result.returncode, 0, result.stderr)
        before = self.snapshot()
        result = subprocess.run([*command, "--check", "1.0.1"], **options)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.snapshot(), before)
        result = subprocess.run([*command, "--check", "1.0.2"], **options)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(self.snapshot(), before)

    def test_cli_uses_utf8_with_legacy_console_encodings_and_child_tools(self):
        self.prepare()
        before = self.snapshot()
        command = [sys.executable, str(self.root / "scripts/prepare-version.py")]
        for encoding in ("cp1252", "ascii"):
            with self.subTest(encoding=encoding):
                options = dict(capture_output=True, encoding="utf-8",
                               env=dict(os.environ, PYTHONUTF8="0",
                                        PYTHONIOENCODING=encoding + ":strict"))
                result = subprocess.run([*command, "--check"], **options)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertIn("hash inventáře", result.stdout)

                result = subprocess.run([*command, "--check", "1.0.1"], **options)
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertIn("Příprava verze selhala: Očekávaná verze", result.stderr)
                self.assertNotIn("UnicodeEncodeError", result.stderr)

                result = subprocess.run([*command, "--help"], **options)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertIn("použít místní Cargo cache", result.stdout)

                result = subprocess.run([*command, "--offline"], **options)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertIn("Připraveno: 1.0.0", result.stdout)
                self.assertIn("cílové platformy", result.stdout)
                self.assertEqual(self.snapshot(), before)


if __name__ == "__main__":
    unittest.main()
