#!/usr/bin/env python3
"""Offline fixtures for Pages packaging; no WASM build or network calls."""
import importlib.util
import gzip
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("deploy_pages", Path(__file__).with_name("deploy-pages.py"))
deploy = importlib.util.module_from_spec(spec)
spec.loader.exec_module(deploy)


class PackageTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="firered-pages-fixture-")
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.package = self.root / "pkg"
        self.package.mkdir()
        self.write("index.html", b'<script type="module" src="./firered_web.js"></script>\n'
                   b'<script>fetch("./firered_web_bg.wasm.gz")</script>')
        self.write("firered_web_bg.wasm.gz", gzip.compress(b"\x00asm\x01\x00\x00\x00", mtime=0))
        self.write("navigation-pointer.js", b"export function installNavigationPointer() {}\n")
        self.write("game-audio.js", b"export function installGameAudio() {}\n")
        self.write("firered_web.js", b"""import { play } from './snippets/app-hash/src/web_audio.js';
import * as debug from './snippets/web-hash/inline0.js';
const wasm = new URL('firered_web_bg.wasm', import.meta.url);
""")
        self.write("snippets/app-hash/src/web_audio.js", b"""export { mix } from './dsp/mix.js';
export function play() {}
""")
        self.write("snippets/app-hash/src/dsp/mix.js", b"export function mix() {}\n")
        self.write("snippets/web-hash/inline0.js", b"export function debug() {}\n")

    def write(self, name, data):
        path = self.package / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)

    def git(self, stage, *args):
        return subprocess.check_output(["git", *args], cwd=stage, text=True).strip()

    def stage(self):
        stage = self.root / "stage"
        stage.mkdir()
        self.git(stage, "init", "--quiet")
        (stage / "snippets/old-hash").mkdir(parents=True)
        (stage / "snippets/old-hash/inline0.js").write_text("old module\n")
        (stage / deploy.LEGACY_WASM).write_bytes(b"old raw WASM")
        (stage / "keep.txt").write_text("unrelated published file\n")
        self.git(stage, "add", ".")
        self.git(stage, "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
                 "commit", "--quiet", "--no-verify", "-m", "Previous package")
        return stage

    def test_collects_nested_modules_and_all_snippet_payloads(self):
        self.write("snippets/app-hash/data/payload.bin", b"opaque generated payload")
        blobs = deploy.collect_package(self.package)
        self.assertEqual(len(blobs), 9)
        self.assertEqual(blobs["snippets/app-hash/src/dsp/mix.js"], b"export function mix() {}\n")
        self.assertEqual(blobs["snippets/app-hash/data/payload.bin"], b"opaque generated payload")

    def test_rejects_missing_entry_module(self):
        (self.package / "snippets/app-hash/src/web_audio.js").unlink()
        with self.assertRaisesRegex(RuntimeError, "Missing local JS module: firered_web.js"):
            deploy.collect_package(self.package)

    def test_startup_budget_excludes_only_on_demand_music(self):
        size = sum(map(len, deploy.collect_package(self.package).values()))
        with mock.patch.object(deploy, "MAX_STARTUP_BYTES", size):
            self.write("snippets/bgm/track.gz", gzip.compress(b"test continuation"))
            self.assertIn("snippets/bgm/track.gz", deploy.collect_package(self.package))
            self.write("snippets/bootstrap.js", b"export const bootstrap = true;")
            with self.assertRaisesRegex(RuntimeError, "startup exceeds budget"):
                deploy.collect_package(self.package)

    def test_rejects_missing_nested_module(self):
        (self.package / "snippets/app-hash/src/dsp/mix.js").unlink()
        with self.assertRaisesRegex(RuntimeError, "web_audio.js imports ./dsp/mix.js"):
            deploy.collect_package(self.package)

    def test_rejects_corrupt_gzip(self):
        self.write("firered_web_bg.wasm.gz", b"not a gzip stream")
        with self.assertRaisesRegex(RuntimeError, "Invalid compressed WebAssembly"):
            deploy.collect_package(self.package)

    def test_audio_failure_blocks_dry_run_and_publish_before_staging(self):
        pages = {"build_type": "legacy", "source": {"branch": deploy.BRANCH, "path": "/"},
                 "html_url": deploy.SITE}

        def run(*cmd, **kwargs):
            if "--audio-only" in cmd:
                self.assertIn("--skip-build", cmd)
                self.assertIn("../../scripts/web_runtime_regression.py", cmd)
                raise subprocess.CalledProcessError(1, cmd)
            self.assertNotIn(cmd[:2], [("git", "clone"), ("git", "push")])
            return ""

        for args in (["--dry-run"], []):
            with (self.subTest(args=args),
                  mock.patch.object(sys, "argv", ["deploy-pages.py", *args]),
                  mock.patch.object(deploy.shutil, "which", return_value="installed"),
                  mock.patch.object(deploy, "api", return_value=pages),
                  mock.patch.object(deploy, "run", side_effect=run),
                  mock.patch.object(deploy, "collect_package", return_value=deploy.collect_package(self.package)),
                  self.assertRaises(subprocess.CalledProcessError)):
                deploy.main()

    def test_stages_new_nested_files_old_deletions_and_all_hashes(self):
        stage = self.stage()
        blobs = deploy.collect_package(self.package)
        hashes = {name: deploy.sha256(data) for name, data in blobs.items()}
        deploy.stage_package(stage, blobs, {"sha256": hashes})
        self.assertFalse((stage / "snippets/old-hash").exists())
        self.assertFalse((stage / deploy.LEGACY_WASM).exists())
        self.assertEqual((stage / "keep.txt").read_text(), "unrelated published file\n")
        deleted = self.git(stage, "diff", "--cached", "--name-only", "--diff-filter=D").splitlines()
        self.assertEqual(deleted, [deploy.LEGACY_WASM, "snippets/old-hash/inline0.js"])
        for name, expected in hashes.items():
            self.assertEqual(deploy.sha256((stage / name).read_bytes()), expected)
            indexed = subprocess.check_output(["git", "show", ":" + name], cwd=stage)
            self.assertEqual(deploy.sha256(indexed), expected)
        self.assertEqual(json.loads((stage / "deployment.json").read_text())["sha256"], hashes)
        self.assertNotIn("keep.txt", self.git(stage, "diff", "--cached", "--name-only").splitlines())

    def test_stages_deletion_when_new_package_has_no_snippets(self):
        stage = self.stage()
        blobs = {name: (self.package / name).read_bytes() for name in deploy.FILES}
        deploy.stage_package(stage, blobs, {"sha256": {name: deploy.sha256(data) for name, data in blobs.items()}})
        self.assertFalse((stage / "snippets").exists())
        self.assertIn("snippets/old-hash/inline0.js",
                      self.git(stage, "diff", "--cached", "--name-only", "--diff-filter=D").splitlines())


if __name__ == "__main__":
    unittest.main()
