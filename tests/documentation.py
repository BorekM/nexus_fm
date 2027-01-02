#!/usr/bin/env python3
"""Check bilingual documentation navigation, headings and local links."""
from pathlib import Path
import re
import unittest
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[1]
PAIRS = [
    ("README.md", "README.cs.md"),
    ("CHANGELOG.md", "CHANGELOG.cs.md"),
    ("notices/README.md", "notices/README.cs.md"),
    ("docs/USER-GUIDE.md", "docs/UZIVATELSKA-PRIRUCKA.md"),
    ("docs/UPDATES.md", "docs/AKTUALIZACE.md"),
    ("docs/IDENTITY.md", "docs/IDENTITA.md"),
    ("docs/RELEASING.md", "docs/VYDANI.md"),
    ("docs/LINUX-DISTRIBUTION.md", "docs/DISTRIBUCE-LINUX.md"),
    ("docs/WINDOWS-INSTALLER.md", "docs/INSTALATOR-WINDOWS.md"),
]


class DocumentationTests(unittest.TestCase):
    def test_each_page_has_a_reciprocal_language_link(self):
        for en, cs in PAIRS:
            english, czech = ROOT / en, ROOT / cs
            self.assertIn(f"[Čeština]({czech.name})", english.read_text(encoding="utf-8").splitlines()[2])
            self.assertIn(f"[English]({english.name})", czech.read_text(encoding="utf-8").splitlines()[2])

    def test_local_links_resolve(self):
        for pair in PAIRS:
            for name in pair:
                path = ROOT / name
                for link in re.findall(r"\]\(([^)]+)\)", path.read_text(encoding="utf-8")):
                    if "://" in link or link.startswith("#"):
                        continue
                    target = unquote(link.split("#")[0])
                    self.assertTrue((path.parent / target).exists(), f"{name}: {link}")

    def test_readme_versions_and_changelog_releases_match(self):
        en = (ROOT / "README.md").read_text(encoding="utf-8")
        cs = (ROOT / "README.cs.md").read_text(encoding="utf-8")
        self.assertEqual(en.splitlines()[0], cs.splitlines()[0])
        headings = [re.findall(r"^## \[([^]]+)\]", (ROOT / name).read_text(encoding="utf-8"), re.M)
                    for name in ("CHANGELOG.md", "CHANGELOG.cs.md")]
        self.assertEqual(*headings)
        help_en = (ROOT / "src/help.en.txt").read_text(encoding="utf-8")
        self.assertIn(help_en.strip(), en)
        self.assertIn((ROOT / "src/help.txt").read_text(encoding="utf-8").strip(), cs)
        # Every documented default shortcut must exist in both help translations.
        shortcuts = lambda text: re.findall(r"^(Ctrl\+\S+|Alt\+\S+|F\d+)", text, re.M)
        self.assertEqual(shortcuts(help_en), shortcuts((ROOT / "src/help.txt").read_text(encoding="utf-8")))


if __name__ == "__main__":
    unittest.main()
