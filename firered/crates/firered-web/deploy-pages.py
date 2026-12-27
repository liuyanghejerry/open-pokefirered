#!/usr/bin/env python3
"""Build and publish the current working tree to the existing GitHub Pages site."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import gzip
import hashlib
import json
import posixpath
import re
import shutil
import subprocess
import tempfile
import time
import urllib.error
import urllib.request
import zlib
from datetime import datetime, timezone
from pathlib import Path

CRATE = Path(__file__).resolve().parent
REPO = "liuyanghejerry/open-pokefirered"
SITE = "https://liuyanghejerry.github.io/open-pokefirered/"
BRANCH = "gh-pages"
FILES = ("index.html", "firered_web.js", "firered_web_bg.wasm.gz", "navigation-pointer.js", "game-audio.js")
LEGACY_WASM = "firered_web_bg.wasm"
MAX_STARTUP_BYTES = 24 * 1024 * 1024
# wasm-bindgen emits static ES-module imports, including crate-local snippets.
LOCAL_IMPORT = re.compile(
    r"""^\s*(?:import\s+(?:[^;'\"]+?\s+from\s+)?|export\s+[^;'\"]+?\s+from\s+)(['\"])(\.[^'\"]+)\1""",
    re.MULTILINE,
)


def run(*args, cwd=CRATE, capture=False):
    result = subprocess.run(args, cwd=cwd, check=True, text=True,
                            stdout=subprocess.PIPE if capture else None)
    return result.stdout.strip() if capture else None


def api(path, method="GET", data=None):
    args = ["gh", "api", f"repos/{REPO}/{path}", "--method", method]
    if data is not None:
        args += ["--input", "-"]
    result = subprocess.run(args, text=True, capture_output=True,
                            input=json.dumps(data) if data is not None else None)
    if result.returncode:
        raise RuntimeError(f"GitHub API {method} {path}: {result.stderr.strip()}")
    return json.loads(result.stdout) if result.stdout.strip() else None


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def download(name, revision):
    request = urllib.request.Request(
        f"{SITE}{name}?deploy={revision}", headers={"Cache-Control": "no-cache"})
    with urllib.request.urlopen(request, timeout=45) as response:
        return response.read()


def collect_package(package):
    """Collect the entry files and the complete wasm-bindgen snippets tree."""
    names = list(FILES)
    names.extend(path.relative_to(package).as_posix()
                 for path in sorted((package / "snippets").rglob("*")) if path.is_file())
    blobs = {name: (package / name).read_bytes() for name in names}
    if any(not data for data in blobs.values()):
        raise RuntimeError("Empty build artifact")
    startup = sum(len(data) for name, data in blobs.items() if not name.startswith("snippets/bgm/"))
    if startup > MAX_STARTUP_BYTES:
        raise RuntimeError(f"Web startup exceeds budget: {startup} > {MAX_STARTUP_BYTES} bytes")
    try:
        wasm = gzip.decompress(blobs["firered_web_bg.wasm.gz"])
    except (OSError, EOFError, zlib.error) as error:
        raise RuntimeError(f"Invalid compressed WebAssembly: {error}") from error
    if not wasm.startswith(b"\x00asm\x01\x00\x00\x00"):
        raise RuntimeError("Invalid WebAssembly header")
    if b"./firered_web.js" not in blobs["index.html"]:
        raise RuntimeError("HTML must load relative JS for the Pages subpath")
    if b"./firered_web_bg.wasm.gz" not in blobs["index.html"]:
        raise RuntimeError("HTML must load compressed WASM for Pages")
    if b"firered_web_bg.wasm" not in blobs["firered_web.js"]:
        raise RuntimeError("JS does not reference the expected WASM")
    for name, data in blobs.items():
        if not name.endswith(".js"):
            continue
        for match in LOCAL_IMPORT.finditer(data.decode("utf-8")):
            target = posixpath.normpath(posixpath.join(posixpath.dirname(name), match[2]))
            if target not in blobs:
                raise RuntimeError(f"Missing local JS module: {name} imports {match[2]}")
    # GitHub rejects ordinary git blobs >=100 MiB.
    if any(len(data) >= 100 * 1024 * 1024 for data in blobs.values()):
        raise RuntimeError("Artifact exceeds GitHub's per-file limit")
    return blobs


def stage_package(stage, blobs, metadata):
    """Replace only generated artifacts in the temporary gh-pages clone."""
    tracked = run("git", "ls-files", "--", "snippets", LEGACY_WASM,
                  cwd=stage, capture=True).splitlines()
    snippets = stage / "snippets"
    if snippets.exists():
        shutil.rmtree(snippets)
    (stage / LEGACY_WASM).unlink(missing_ok=True)
    for name, data in blobs.items():
        path = stage / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    (stage / ".nojekyll").touch()
    (stage / "deployment.json").write_text(json.dumps(metadata, indent=2) + "\n")
    paths = [*FILES, ".nojekyll", "deployment.json"]
    if any(name.startswith("snippets/") for name in tracked) or snippets.exists():
        paths.append("snippets")
    if LEGACY_WASM in tracked:
        paths.append(LEGACY_WASM)
    run("git", "add", "-A", "--", *paths, cwd=stage)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dry-run", action="store_true",
                        help="build and validate locally without publishing")
    parser.add_argument("--timeout", type=int, default=600,
                        help="maximum wait for Pages and online verification (seconds)")
    options = parser.parse_args()
    if options.timeout <= 0:
        parser.error("--timeout must be positive")
    for command in ("git", "python3", "cargo", "rustup", "wasm-bindgen", "node"):
        if not shutil.which(command):
            raise RuntimeError(f"Missing prerequisite: {command}")
    if not options.dry_run:
        if not shutil.which("gh"):
            raise RuntimeError("Install GitHub CLI and run gh auth login first")
        run("gh", "auth", "status")
        pages = api("pages")
        if (pages["build_type"] != "legacy"
                or pages["source"] != {"branch": BRANCH, "path": "/"}
                or pages["html_url"] != SITE):
            raise RuntimeError("Pages configuration differs from README; inspect before publishing")

    source_commit = run("git", "rev-parse", "HEAD", capture=True)
    # Keep provenance truthful when deploying changes that have not been committed.
    source_dirty = bool(run("git", "status", "--porcelain", capture=True))
    run(str(CRATE / "build-web.sh"), "release")
    package = CRATE / "web" / "pkg"
    blobs = collect_package(package)
    # Both Pages and the release ZIP must pass the same check on the built game.
    run("python3", "-B", "../../scripts/web_runtime_regression.py", "--skip-build", "--audio-only")
    hashes = {name: sha256(data) for name, data in blobs.items()}
    print(json.dumps({"site": SITE, "source_commit": source_commit,
                      "source_dirty": source_dirty, "sha256": hashes}, indent=2), flush=True)
    if options.dry_run:
        print("Dry run passed; nothing published.")
        return

    with tempfile.TemporaryDirectory(prefix="firered-pages-") as temporary:
        stage = Path(temporary)
        # Preserve deployment history and use a normal push: concurrent changes
        # cause rejection instead of being overwritten. Never touch the source tree.
        run("git", "clone", "--single-branch", "--branch", BRANCH,
            f"git@github.com:{REPO}.git", str(stage))
        for command in (("user.name", "FireRed Pages deploy"),
                        ("user.email", "firered-pages@users.noreply.github.com")):
            run("git", "config", *command, cwd=stage)
        metadata = {"source_commit": source_commit, "source_dirty": source_dirty,
                    "built_at": datetime.now(timezone.utc).isoformat(), "sha256": hashes}
        stage_package(stage, blobs, metadata)
        run("git", "commit", "-m", f"Deploy FireRed web from {source_commit[:12]}"
            + (" (working tree)" if source_dirty else ""), cwd=stage)
        revision = run("git", "rev-parse", "HEAD", cwd=stage, capture=True)
        run("git", "push", "origin", BRANCH, cwd=stage)

    # Branch pushes trigger Pages automatically; do not queue a duplicate build.
    deadline = time.monotonic() + options.timeout
    print(f"Waiting for Pages revision {revision[:12]}...", flush=True)
    while time.monotonic() < deadline:
        builds = api("pages/builds")
        build = next((b for b in builds if b.get("commit") == revision), None)
        if build and build["status"] == "errored":
            raise RuntimeError(f"Pages build failed: {build.get('error')}")
        if build and build["status"] == "built":
            try:
                live = json.loads(download("deployment.json", revision))
                if live != metadata:
                    raise ValueError("Deployment metadata not yet updated")
                def verify(name):
                    expected = hashes[name]
                    if sha256(download(name, revision)) != expected:
                        raise ValueError(f"Online artifact differs: {name}")
                with ThreadPoolExecutor(max_workers=5) as pool:
                    list(pool.map(verify, hashes))
                print(f"Published and verified all {len(hashes)} artifacts: {SITE}")
                print(f"Deployment commit: {revision}")
                return
            except (urllib.error.URLError, TimeoutError, ValueError) as error:
                print(f"Waiting for online artifacts: {error}", flush=True)
        time.sleep(10)
    raise RuntimeError(f"Deployment verification timed out; inspect {SITE} and GitHub Pages builds")


if __name__ == "__main__":
    try:
        main()
    except (RuntimeError, subprocess.CalledProcessError, OSError) as error:
        raise SystemExit(f"Deployment failed: {error}")
