#!/usr/bin/env python3
"""Exercise release assembly with isolated fake build outputs, never a network."""
import importlib.util
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest
import zipfile

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("prepare_release", ROOT / "scripts/prepare-release.py")
release = importlib.util.module_from_spec(spec)
spec.loader.exec_module(release)


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="nexus-release-test-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        for name in ("Cargo.toml", "Cargo.lock", "CHANGELOG.md"):
            (self.root / name).write_bytes((ROOT / name).read_bytes())
        self.version = release.version_from_cargo(self.root / "Cargo.toml")
        self.linux = self.root / "linux"
        self.windows = self.root / "windows"
        self.output = self.root / "output"
        self.linux.mkdir()
        self.windows.mkdir()
        v = self.version
        names = [f"nexus-fm_{v}_amd64.deb", f"nexus-fm-{v}-1.x86_64.rpm",
                 f"NexusFM-{v}-x86_64.AppImage", f"NexusFM-{v}-linux-x86_64.tar.gz"]
        for name in names:
            (self.linux / name).write_bytes((name + " test binary").encode())
        archive_name = f"NexusFM-{v}-source.tar.gz"
        with tarfile.open(self.linux / archive_name, "w:gz") as archive:
            for name in ("Cargo.toml", "Cargo.lock", "CHANGELOG.md"):
                data = (self.root / name).read_bytes()
                info = tarfile.TarInfo(f"NexusFM-{v}-source/{name}")
                info.size = len(data)
                archive.addfile(info, io.BytesIO(data))
        names.append(archive_name)
        self.info = {"version": v, "artifacts": {name: {"sha256": release.digest(self.linux / name),
            "bytes": (self.linux / name).stat().st_size} for name in names}}
        (self.linux / "build-info.json").write_text(json.dumps(self.info))
        exe = self.windows / f"NexusFM-{v}-windows-x64-setup.exe"
        exe.write_bytes(b"test installer")
        (self.windows / (exe.name + ".json")).write_text(json.dumps({"version": v, "sha256": release.digest(exe)}))
        with zipfile.ZipFile(self.windows / f"NexusFM-{v}-source.zip", "w") as archive:
            for name in ("Cargo.toml", "Cargo.lock", "CHANGELOG.md"):
                archive.write(self.root / name, f"NexusFM-{v}-source/{name}")

    def prepare(self, **kwargs):
        return release.prepare(self.linux, self.windows, self.output, root=self.root, **kwargs)

    def test_complete_release_and_every_checksum(self):
        self.prepare(tag="v" + self.version)
        release.verify(self.output)
        manifest = json.loads((self.output / "release-manifest.json").read_text())
        self.assertEqual(len(manifest["artifacts"]), 7)
        self.assertEqual(manifest["version"], self.version)
        self.assertIn("Nexus FM " + self.version, (self.output / "RELEASE-NOTES.md").read_text(encoding="utf-8"))
        with self.assertRaises(ValueError):
            self.prepare()

    def test_modified_build_file_prevents_assembly(self):
        next(self.linux.glob("*.deb")).write_bytes(b"modified")
        with self.assertRaises(ValueError):
            self.prepare()
        self.assertFalse(self.output.exists())

    def test_missing_platform_and_wrong_tag_prevent_assembly(self):
        with self.assertRaises(ValueError):
            self.prepare(tag="v99.0.0")
        next(self.windows.glob("*-setup.exe")).unlink()
        with self.assertRaises(ValueError):
            self.prepare()
        self.assertFalse(self.output.exists())

    def test_source_archive_must_match_the_release(self):
        (self.root / "Cargo.lock").write_text("different source lock")
        with self.assertRaises(ValueError):
            self.prepare()
        self.assertFalse(self.output.exists())

    def test_tampering_and_unlisted_files_fail_verification(self):
        self.prepare()
        extra = self.output / "extra.exe"
        extra.write_bytes(b"unlisted")
        with self.assertRaises(ValueError):
            release.verify(self.output)
        extra.unlink()
        next(self.output.glob("*.deb")).write_bytes(b"modified")
        with self.assertRaises(ValueError):
            release.verify(self.output)

    def test_checksum_manifest_cannot_reference_paths_outside_release(self):
        self.prepare()
        (self.output / "SHA256SUMS").write_text("0" * 64 + "  ../Cargo.toml\n")
        with self.assertRaises(ValueError):
            release.verify(self.output)


if __name__ == "__main__":
    unittest.main()
