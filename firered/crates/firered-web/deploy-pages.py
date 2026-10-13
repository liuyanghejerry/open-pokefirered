#!/usr/bin/env python3
"""Build and publish the current working tree to the existing GitHub Pages site."""
import argparse
import hashlib
import json
import shutil
import subprocess
import tempfile
import time
import urllib.error
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

CRATE = Path(__file__).resolve().parent
REPO = "liuyanghejerry/open-pokefirered"
SITE = "https://liuyanghejerry.github.io/open-pokefirered/"
BRANCH = "gh-pages"
FILES = ("index.html", "firered_web.js", "firered_web_bg.wasm", "navigation-pointer.js")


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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dry-run", action="store_true",
                        help="build and validate locally without publishing")
    parser.add_argument("--timeout", type=int, default=600,
                        help="maximum wait for Pages and online verification (seconds)")
    options = parser.parse_args()
    if options.timeout <= 0:
        parser.error("--timeout must be positive")
    for command in ("git", "python3", "cargo", "rustup", "wasm-bindgen"):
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
    blobs = {name: (package / name).read_bytes() for name in FILES}
    if any(not data for data in blobs.values()):
        raise RuntimeError("Empty build artifact")
    if not blobs["firered_web_bg.wasm"].startswith(b"\x00asm\x01\x00\x00\x00"):
        raise RuntimeError("Invalid WebAssembly header")
    if b"./firered_web.js" not in blobs["index.html"]:
        raise RuntimeError("HTML must load relative JS for the Pages subpath")
    if b"firered_web_bg.wasm" not in blobs["firered_web.js"]:
        raise RuntimeError("JS does not reference the expected WASM")
    # GitHub rejects ordinary git blobs >=100 MiB.
    if any(len(data) >= 100 * 1024 * 1024 for data in blobs.values()):
        raise RuntimeError("Artifact exceeds GitHub's per-file limit")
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
        for name, data in blobs.items():
            (stage / name).write_bytes(data)
        (stage / ".nojekyll").touch()
        metadata = {"source_commit": source_commit, "source_dirty": source_dirty,
                    "built_at": datetime.now(timezone.utc).isoformat(), "sha256": hashes}
        (stage / "deployment.json").write_text(json.dumps(metadata, indent=2) + "\n")
        run("git", "add", "--", *FILES, ".nojekyll", "deployment.json", cwd=stage)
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
                for name, expected in hashes.items():
                    if sha256(download(name, revision)) != expected:
                        raise ValueError(f"Online artifact differs: {name}")
                print(f"Published and verified all artifacts: {SITE}")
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
