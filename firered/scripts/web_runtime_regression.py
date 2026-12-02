#!/usr/bin/env python3
"""End-to-end Browser/WASM Runtime Regression Suite for `firered-web` (`w01`–`w06`).

Builds the real `wasm32-unknown-unknown` bundle and drives headless muted Chromium
(`--mute-audio`) via Playwright against a local ephemeral HTTP server to verify:
  w01  Kanto WASM boot, `#loading` completion, non-blank WebGL/2D `#game-canvas`, & `?debug=1` `window.__fireredState`
  w02  WebAudio `#game-audio-toggle` mute/unmute state & `localStorage["firered.audio.muted"]` persistence
  w03  Default `click-navigation` OFF (`#click-controls.hidden`, canvas pointer tap does not move player)
  w04  Kanto `CONTINUE`, keyboard `ArrowDown` walk, Start Menu `SAVE` -> `localStorage["firered.save"]`, & cold `page.reload()` resume
  w05  Johto `?mode=johto&debug=1` WASM entry & zero `console.error` / `pageerror`
  w06  Isolated `--features click-navigation` WASM build in `tmp/` -> `#click-controls` visible & canvas tap-to-walk advances `(x, y)`
"""

from __future__ import annotations

import argparse
import gzip
import http.server
import json
import os
import shutil
import socketserver
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
FIRERED_ROOT = SCRIPT_DIR.parent
REPO_ROOT = FIRERED_ROOT.parent
WEB_CRATE_DIR = FIRERED_ROOT / "crates" / "firered-web"
WEB_DIR = WEB_CRATE_DIR / "web"
DEFAULT_PKG_DIR = WEB_DIR / "pkg"
TMP_ROOT = REPO_ROOT / "tmp"

DEFAULT_PLAYWRIGHT_CANDIDATES = [
    os.environ.get("PLAYWRIGHT_MODULE", ""),
    "/home/jerry/develop/word-atlas/node_modules/playwright",
    "/home/jerry/develop/open-pokered/node_modules/playwright",
]


def resolve_playwright_module() -> str:
    for cand in DEFAULT_PLAYWRIGHT_CANDIDATES:
        if cand and Path(cand).exists():
            return cand
    return "playwright"


def resolve_chromium_executable() -> str:
    env_bin = os.environ.get("CHROMIUM_EXECUTABLE", "")
    if env_bin and Path(env_bin).is_file():
        return env_bin
    cache_root = Path.home() / ".cache" / "ms-playwright"
    if cache_root.is_dir():
        patterns = [
            "chromium_headless_shell-*/chrome-headless-shell-linux64/chrome-headless-shell",
            "chromium-*/chrome-linux*/chrome",
        ]
        matches: list[Path] = []
        for pat in patterns:
            matches.extend(p for p in cache_root.glob(pat) if p.is_file())
        if matches:
            matches.sort(reverse=True)
            return str(matches[0])
    return ""


class QuietStaticHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, format: str, *args) -> None:  # noqa: A002
        pass


class ReusableTCPServer(socketserver.ThreadingMixIn, socketserver.TCPServer):
    allow_reuse_address = True
    daemon_threads = True

    def handle_error(self, request, client_address) -> None:
        exc = sys.exc_info()[1]
        if isinstance(exc, (BrokenPipeError, ConnectionResetError)):
            return
        super().handle_error(request, client_address)


def serve_directory(directory: Path):
    def handler(*args, **kwargs):
        return QuietStaticHandler(*args, directory=str(directory), **kwargs)

    srv = ReusableTCPServer(("127.0.0.1", 0), handler)
    port = srv.server_address[1]
    t = threading.Thread(target=srv.serve_forever, daemon=True)
    t.start()
    return srv, port


def build_default_web_pkg() -> None:
    subprocess.run(
        ["bash", str(WEB_CRATE_DIR / "build-web.sh"), "release"],
        cwd=WEB_CRATE_DIR,
        check=True,
        capture_output=True,
        text=True,
    )


def build_click_nav_temp_pkg(out_dir: Path) -> None:
    subprocess.run(
        [
            "cargo", "build", "--locked",
            "-p", "firered-web",
            "--target", "wasm32-unknown-unknown",
            "--release",
            "--features", "click-navigation",
            "--manifest-path", str(FIRERED_ROOT / "Cargo.toml"),
        ],
        check=True,
        capture_output=True,
        text=True,
    )
    wasm_bin = FIRERED_ROOT / "target" / "wasm32-unknown-unknown" / "release" / "firered_web.wasm"
    subprocess.run(
        [
            "wasm-bindgen",
            "--target", "web",
            "--no-typescript",
            "--out-dir", str(out_dir),
            str(wasm_bin),
        ],
        check=True,
        capture_output=True,
        text=True,
    )
    bg_wasm = out_dir / "firered_web_bg.wasm"
    with bg_wasm.open("rb") as raw, (out_dir / "firered_web_bg.wasm.gz").open("wb") as gz_out:
        with gzip.GzipFile(filename="", mode="wb", fileobj=gz_out, compresslevel=9, mtime=0) as gz:
            shutil.copyfileobj(raw, gz)
    for asset in ("index.html", "navigation-pointer.js", "game-audio.js"):
        shutil.copyfile(WEB_DIR / asset, out_dir / asset)


PLAYWRIGHT_DRIVER_JS = r"""
const { chromium } = require(process.env.PW_MOD);

const SEED_SAVE = {
  map: "PalletTown",
  x: 6,
  y: 8,
  facing: 0,
  player_name: "RED",
  rival_name: "BLUE",
  trainer_id: 424242,
  money: 54321,
  text_speed: 2,
  start_menu_opened: true,
  flags: [
    "FLAG_SYS_POKEMON_GET",
    "FLAG_SYS_POKEDEX_GET",
    "FLAG_OPENED_START_MENU",
    "FLAG_SYS_SAW_HELP_SYSTEM_INTRO"
  ],
  bag: { slots: [["POTION", 5]] },
  party: [{
    species: "CHARIZARD",
    level: 50,
    hp: 153,
    max_hp: 153,
    attack: 104,
    defense: 98,
    speed: 120,
    sp_atk: 129,
    sp_def: 105,
    type_ids: [10, 2],
    moves: [["FLAMETHROWER", 15], ["SLASH", 20]],
    exp: 125000
  }]
};

async function tapKey(page, code, holdMs = 80, gapMs = 140) {
  await page.keyboard.down(code);
  await page.waitForTimeout(holdMs);
  await page.keyboard.up(code);
  await page.waitForTimeout(gapMs);
}

async function waitForTitleReady(page, timeoutMs = 25000) {
  await page.waitForFunction(
    () => window.__fireredState && window.__fireredState.scene === "title" && window.__fireredState.title_running === true,
    null,
    { timeout: timeoutMs }
  );
  await page.evaluate(() => {
    const c = document.getElementById("game-canvas");
    if (c) { c.tabIndex = 0; c.focus(); }
  });
}

async function enterContinueOverworld(page) {
  await waitForTitleReady(page);
  for (let i = 0; i < 8; i++) {
    const st = await page.evaluate(() => window.__fireredState);
    if (st && (st.cry || st.main_menu)) break;
    await tapKey(page, "Enter", 90, 220);
  }
  await page.waitForFunction(
    () => window.__fireredState && window.__fireredState.main_menu === true,
    null,
    { timeout: 12000 }
  );
  await page.waitForTimeout(700);
  for (let i = 0; i < 10; i++) {
    const st = await page.evaluate(() => window.__fireredState);
    if (st && st.started && st.game && st.game.map === "PalletTown") break;
    await tapKey(page, "KeyZ", 90, 350);
  }
  await page.waitForFunction(
    () => window.__fireredState && window.__fireredState.started === true && window.__fireredState.game && window.__fireredState.game.map === "PalletTown",
    null,
    { timeout: 15000 }
  );
  // Wait for overworld fade-in / unlock before sending movement keys:
  await page.waitForFunction(
    () => window.__fireredState && window.__fireredState.game && !window.__fireredState.game.locked,
    null,
    { timeout: 10000 }
  );
}

(async () => {
  const defaultUrl = process.env.DEFAULT_BASE_URL;
  const clickUrl = process.env.CLICK_BASE_URL;
  const execPath = process.env.CHROMIUM_EXEC_PATH || undefined;
  const results = [];
  const browser = await chromium.launch({
    headless: true,
    executablePath: execPath,
    args: [
      "--mute-audio",
      "--autoplay-policy=no-user-gesture-required",
      "--use-gl=angle",
      "--use-angle=swiftshader"
    ]
  });

  try {
    const context = await browser.newContext({ viewport: { width: 960, height: 720 } });
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", err => errors.push("pageerror: " + String(err)));
    page.on("console", msg => {
      if (msg.type() === "error") {
        const txt = msg.text();
        const loc = msg.location()?.url || "";
        if (loc.includes("/api/editor/projects") || loc.includes("favicon.ico") || txt.includes("/api/editor/projects")) return;
        errors.push("console.error: " + txt + (loc ? ` (${loc})` : ""));
      }
    });

    // w01: Kanto boot + title + non-blank canvas + __fireredState
    let t0 = Date.now();
    await page.goto(`${defaultUrl}/?debug=1`, { waitUntil: "domcontentloaded" });
    await waitForTitleReady(page);
    const w01Check = await page.evaluate(() => {
      const c = document.getElementById("game-canvas");
      const errHidden = document.getElementById("error")?.classList.contains("hidden");
      return {
        width: c ? c.width : 0,
        height: c ? c.height : 0,
        errHidden,
        scene: window.__fireredState?.scene,
        visibleLit: window.__fireredState?.visible_lit
      };
    });
    if (!w01Check.errHidden || w01Check.width < 240 || w01Check.height < 160 || !w01Check.visibleLit) {
      throw new Error("w01 failed: " + JSON.stringify(w01Check));
    }
    results.push({ id: "w01-kanto-wasm-boot-and-title-state", ms: Date.now() - t0 });

    // w02: WebAudio toggle button (click 1 unlocks AudioContext, click 2 mutes, click 3 unmutes)
    t0 = Date.now();
    const audioBefore = await page.getAttribute("#game-audio-toggle", "aria-pressed");
    await page.click("#game-audio-toggle");
    await page.waitForTimeout(150);
    const afterFirstClick = await page.getAttribute("#game-audio-toggle", "aria-pressed");
    if (afterFirstClick === "true") {
      // Context was freshly unlocked; second click toggles muted=true
      await page.click("#game-audio-toggle");
      await page.waitForTimeout(80);
    }
    const audioMuted = await page.evaluate(() => ({
      pressed: document.getElementById("game-audio-toggle")?.getAttribute("aria-pressed"),
      ls: localStorage.getItem("firered.audio.muted")
    }));
    await page.click("#game-audio-toggle");
    await page.waitForTimeout(80);
    const audioUnmuted = await page.evaluate(() => ({
      pressed: document.getElementById("game-audio-toggle")?.getAttribute("aria-pressed"),
      ls: localStorage.getItem("firered.audio.muted")
    }));
    if (audioBefore !== "true" || audioMuted.pressed !== "false" || audioMuted.ls !== "true" || audioUnmuted.pressed !== "true" || audioUnmuted.ls !== "false") {
      throw new Error("w02 failed: " + JSON.stringify({ audioBefore, audioMuted, audioUnmuted }));
    }
    results.push({ id: "w02-webaudio-toggle-and-mute-persistence", ms: Date.now() - t0 });

    // w03 + w04: Seed localStorage["firered.save"], verify click-nav OFF, walk, Start Menu SAVE, & cold reload resume
    t0 = Date.now();
    await page.evaluate(s => localStorage.setItem("firered.save", JSON.stringify(s)), SEED_SAVE);
    await page.reload({ waitUntil: "domcontentloaded" });
    await enterContinueOverworld(page);

    const clickHidden = await page.evaluate(() => document.getElementById("click-controls")?.classList.contains("hidden"));
    if (!clickHidden) {
      throw new Error("w03 failed: #click-controls must stay hidden in default build");
    }
    const box = await page.locator("#game-canvas").boundingBox();
    await page.mouse.click(box.x + box.width * 0.5, box.y + box.height * 0.78);
    await page.waitForTimeout(450);
    const posAfterClickOff = await page.evaluate(() => ({
      x: window.__fireredState.game.x,
      y: window.__fireredState.game.y
    }));
    if (posAfterClickOff.x !== 6 || posAfterClickOff.y !== 8) {
      throw new Error("w03 failed: click-navigation OFF moved player: " + JSON.stringify(posAfterClickOff));
    }
    results.push({ id: "w03-default-click-navigation-disabled-guard", ms: Date.now() - t0 });

    t0 = Date.now();
    for (let attempt = 0; attempt < 5; attempt++) {
      const yNow = await page.evaluate(() => window.__fireredState.game.y);
      if (yNow > 8) break;
      await tapKey(page, "ArrowDown", 240, 260);
    }
    const walkedY = await page.evaluate(() => window.__fireredState.game.y);
    if (!(walkedY > 8)) {
      throw new Error("w04 walk failed, y=" + walkedY);
    }

    // Open Start Menu -> 4 downs to SAVE -> KeyZ confirmations until localStorage["firered.save"] updates y > 8!
    await tapKey(page, "Enter", 90, 260);
    for (let i = 0; i < 4; i++) {
      await tapKey(page, "ArrowDown", 70, 160);
    }
    for (let i = 0; i < 7; i++) {
      await tapKey(page, "KeyZ", 90, 650);
      const savedY = await page.evaluate(() => {
        try { return JSON.parse(localStorage.getItem("firered.save") || "{}").y || 0; } catch { return 0; }
      });
      if (savedY > 8) break;
    }
    const persistedSave = await page.evaluate(() => JSON.parse(localStorage.getItem("firered.save") || "{}"));
    if (!(persistedSave.y > 8)) {
      throw new Error("w04 Start Menu SAVE did not update localStorage['firered.save']: " + JSON.stringify({ x: persistedSave.x, y: persistedSave.y }));
    }

    // Cold reload and CONTINUE from persisted localStorage["firered.save"]!
    await page.reload({ waitUntil: "domcontentloaded" });
    await enterContinueOverworld(page);
    const resumedPos = await page.evaluate(() => ({
      map: window.__fireredState.game.map,
      x: window.__fireredState.game.x,
      y: window.__fireredState.game.y
    }));
    if (resumedPos.map !== "PalletTown" || resumedPos.y !== persistedSave.y) {
      throw new Error("w04 cold reload CONTINUE mismatch: " + JSON.stringify({ resumedPos, expectedY: persistedSave.y }));
    }
    results.push({ id: "w04-kanto-keyboard-walk-save-and-cold-reload-continue", ms: Date.now() - t0 });

    // w05: Johto mode boot & zero console/page errors
    t0 = Date.now();
    await page.goto(`${defaultUrl}/?mode=johto&debug=1`, { waitUntil: "domcontentloaded" });
    await page.waitForFunction(
      () => window.__fireredState && window.__fireredState.scene === "johto",
      null,
      { timeout: 20000 }
    );
    if (errors.length > 0) {
      throw new Error("w05 console/page errors: " + errors.join(" | "));
    }
    results.push({ id: "w05-johto-mode-boot-and-zero-console-errors", ms: Date.now() - t0 });
    await context.close();

    // w06: Isolated --features click-navigation bundle tap-to-walk
    if (clickUrl) {
      t0 = Date.now();
      const ctx2 = await browser.newContext({ viewport: { width: 960, height: 720 } });
      const p2 = await ctx2.newPage();
      const errs2 = [];
      p2.on("pageerror", err => errs2.push(String(err)));
      await p2.goto(`${clickUrl}/?debug=1`, { waitUntil: "domcontentloaded" });
      await p2.evaluate(s => localStorage.setItem("firered.save", JSON.stringify(s)), SEED_SAVE);
      await p2.reload({ waitUntil: "domcontentloaded" });
      await enterContinueOverworld(p2);

      const clickVisible = await p2.evaluate(() => !document.getElementById("click-controls")?.classList.contains("hidden"));
      if (!clickVisible) {
        throw new Error("w06 failed: #click-controls should be visible when click-navigation is enabled");
      }
      // Compute exact client coordinates for GBA framebuffer (120, 96) = 1 tile below player (6, 8) -> (6, 9):
      const tapPt = await p2.evaluate(() => {
        const canvas = document.getElementById("game-canvas");
        const rect = canvas.getBoundingClientRect();
        const { width, height } = canvas;
        const scale = Math.max(1, Math.floor(Math.min(width / 240, height / 160)));
        const gx = 120;
        const gy = 96;
        return {
          x: rect.left + ((gx * scale + (width - 240 * scale) / 2) * rect.width / width),
          y: rect.top + ((gy * scale + (height - 160 * scale) / 2) * rect.height / height)
        };
      });
      await p2.mouse.click(tapPt.x, tapPt.y, { delay: 60 });
      await p2.waitForFunction(
        () => window.__fireredState && window.__fireredState.game && window.__fireredState.game.y > 8,
        null,
        { timeout: 8000 }
      );
      if (errs2.length > 0) {
        throw new Error("w06 pageerror: " + errs2.join(" | "));
      }
      results.push({ id: "w06-isolated-click-navigation-feature-tap-to-walk", ms: Date.now() - t0 });
      await ctx2.close();
    }

    console.log(JSON.stringify({ ok: true, results }));
  } finally {
    await browser.close();
  }
})().catch(err => {
  console.error(err && err.stack ? err.stack : String(err));
  process.exit(1);
});
"""


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--skip-build", action="store_true", help="Reuse existing web/pkg without rebuilding default WASM")
    parser.add_argument("--skip-click-nav", action="store_true", help="Skip isolated --features click-navigation build")
    args = parser.parse_args(argv)

    t_start = time.time()
    TMP_ROOT.mkdir(parents=True, exist_ok=True)
    pw_mod = resolve_playwright_module()

    if not args.skip_build or not (DEFAULT_PKG_DIR / "firered_web_bg.wasm.gz").is_file():
        print("[web_runtime] Building default firered-web release bundle (click-navigation OFF)...", flush=True)
        build_default_web_pkg()

    click_pkg_dir: Path | None = None
    default_srv = None
    click_srv = None
    js_file: Path | None = None
    try:
        default_srv, default_port = serve_directory(DEFAULT_PKG_DIR)
        click_url = ""
        if not args.skip_click_nav:
            click_pkg_dir = Path(tempfile.mkdtemp(prefix="web-click-nav-", dir=TMP_ROOT))
            print("[web_runtime] Building isolated click-navigation WASM bundle in tmp/...", flush=True)
            build_click_nav_temp_pkg(click_pkg_dir)
            click_srv, click_port = serve_directory(click_pkg_dir)
            click_url = f"http://127.0.0.1:{click_port}"

        with tempfile.NamedTemporaryFile("w", suffix=".js", dir=TMP_ROOT, delete=False) as tf:
            tf.write(PLAYWRIGHT_DRIVER_JS)
            js_file = Path(tf.name)

        env = os.environ.copy()
        env["PW_MOD"] = pw_mod
        env["CHROMIUM_EXEC_PATH"] = resolve_chromium_executable()
        env["DEFAULT_BASE_URL"] = f"http://127.0.0.1:{default_port}"
        env["CLICK_BASE_URL"] = click_url

        proc = subprocess.run(["node", str(js_file)], env=env, capture_output=True, text=True, timeout=180)
        if proc.returncode != 0:
            print(proc.stdout, file=sys.stderr)
            print(proc.stderr, file=sys.stderr)
            return 1

        payload = json.loads(proc.stdout.strip().splitlines()[-1])
        for row in payload["results"]:
            print(f"  [PASS] {row['id']} ({row['ms'] / 1000.0:.2f}s)", flush=True)
        n = len(payload["results"])
        print(f"\nSUMMARY: {n}/{n} Web Runtime E2E cases passed in {time.time() - t_start:.2f}s.", flush=True)
        return 0
    finally:
        if default_srv is not None:
            default_srv.shutdown()
            default_srv.server_close()
        if click_srv is not None:
            click_srv.shutdown()
            click_srv.server_close()
        if js_file is not None:
            js_file.unlink(missing_ok=True)
        if click_pkg_dir is not None:
            shutil.rmtree(click_pkg_dir, ignore_errors=True)


if __name__ == "__main__":
    raise SystemExit(main())
