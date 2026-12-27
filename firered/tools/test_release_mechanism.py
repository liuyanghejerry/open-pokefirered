#!/usr/bin/env python3
"""Unit tests for firered/scripts/release.py version alignment, bumping, notes, and checksums."""
from __future__ import annotations

import importlib.util
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest import mock
from zipfile import ZipFile


REPO_ROOT = Path(__file__).resolve().parents[2]
RELEASE_SCRIPT = REPO_ROOT / "firered/scripts/release.py"

spec = importlib.util.spec_from_file_location("firered_release", RELEASE_SCRIPT)
assert spec and spec.loader
release = importlib.util.module_from_spec(spec)
spec.loader.exec_module(release)


class ReleaseMechanismTests(unittest.TestCase):
    def test_web_zip_has_one_wasm_copy_and_all_music(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            pkg = root / "crates/firered-web/web/pkg"
            (pkg / "snippets/bgm").mkdir(parents=True)
            names = ["index.html", "firered_web_bg.wasm.gz", "snippets/bgm/track.gz"]
            for name in [*names, "firered_web_bg.wasm"]:
                (pkg / name).write_bytes(b"fixture")
            with mock.patch.object(release, "GAME", root), mock.patch.object(release, "run") as run:
                release.web(root)
                run.assert_called_once_with("make", "deploy-check", cwd=pkg.parents[1])
            with ZipFile(root / release.ASSETS["web"][0]) as package:
                self.assertCountEqual(package.namelist(), names)

    def _copy_manifests(self, dst_root: Path) -> None:
        for path in release.manifest_paths(REPO_ROOT).values():
            rel = path.relative_to(REPO_ROOT)
            target = dst_root / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(path, target)

    def test_live_repository_manifests_and_current_changelog_align(self) -> None:
        version, code = release.check_version_alignment(REPO_ROOT)
        version2, code2 = release.check_version_alignment(REPO_ROOT, f"v{version}")
        self.assertEqual((version, code), (version2, code2))
        notes = release.extract_release_notes(REPO_ROOT, f"v{version}")
        self.assertIn(f"Downloadable Release Packages (v{version})", notes)
        self.assertIn("SHA256SUMS", notes)

    def test_tag_mismatch_and_missing_changelog_are_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self._copy_manifests(root)
            with self.assertRaisesRegex(ValueError, "does not match manifest version"):
                release.check_version_alignment(root, "v9.9.9")

            release.bump_version(root, "0.2.0", new_code=2)
            with self.assertRaisesRegex(ValueError, r"CHANGELOG\.md has no '## \[0\.2\.0\]'"):
                release.check_version_alignment(root, "v0.2.0")

            cl = root / "CHANGELOG.md"
            cl.write_text(
                cl.read_text(encoding="utf-8") + "\n## [0.2.0] - 2026-12-31\n\n- Next milestone.\n",
                encoding="utf-8",
            )
            self.assertEqual(release.check_version_alignment(root, "refs/tags/v0.2.0"), ("0.2.0", 2))

    def test_manifest_drift_is_detected(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self._copy_manifests(root)
            gradle = root / "firered/mobile/android/app/build.gradle"
            gradle.write_text(
                gradle.read_text(encoding="utf-8").replace("0.1.0", "0.9.9"),
                encoding="utf-8",
            )
            with self.assertRaisesRegex(ValueError, "Version mismatch across manifests"):
                release.check_version_alignment(root)

    def test_checksums_enforces_complete_nine_asset_bundle(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            expected = [name for names in release.ASSETS.values() for name in names]
            self.assertEqual(len(expected), 9)
            for name in expected[:-1]:
                (out / name).write_bytes(b"non-empty")
            with self.assertRaisesRegex(ValueError, "Missing"):
                release.checksums(out)
            (out / expected[-1]).write_bytes(b"non-empty")
            release.checksums(out)
            sums = (out / "SHA256SUMS").read_text(encoding="ascii").strip().splitlines()
            self.assertEqual(len(sums), 9)


if __name__ == "__main__":
    unittest.main()
