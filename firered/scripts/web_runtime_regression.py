#!/usr/bin/env python3
"""End-to-end Browser/WASM Runtime Regression Suite for `firered-web` (`w01`–`w09`).

Use --audio-only to test PCM continuity and resampling on the default Web bundle.

Builds the real `wasm32-unknown-unknown` bundle and drives headless muted Chromium
(`--mute-audio`) via Playwright against a local ephemeral HTTP server to verify:
  w01  Kanto WASM boot, `#loading` completion, non-blank WebGL/2D `#game-canvas`, & `?debug=1` `window.__fireredState`
  w02  WebAudio `#game-audio-toggle` mute/unmute state & `localStorage["firered.audio.muted"]` persistence
  w03  Default `click-navigation` OFF (`#click-controls.hidden`, canvas pointer tap does not move player)
  w04  Kanto `CONTINUE`, keyboard `ArrowDown` walk, Start Menu `SAVE` -> `localStorage["firered.save"]`, & cold `page.reload()` resume
  w05  Legacy `?mode=johto&debug=1` URL boots FireRed with zero `console.error` / `pageerror`
  w06  Isolated `--features click-navigation` WASM build in `tmp/` -> `#click-controls` visible & canvas tap-to-walk advances `(x, y)`
  w07  Retail 128 KiB GBA `.sav` import -> soft-reset to Title -> `CONTINUE` (`PalletTown (6,8)`, `money=3000`) -> walk & `SAVE` -> export `firered.sav` dual-slot checksums
  w08  Corrupt 128-byte `.sav` rejection, rich `CHARIZARD` Lv.50 `.sav` export/clear/re-import roundtrip, legacy-mode FireRed toolbar & `?studio=1` toolbar isolation
  w09  Canvas fits wrapper, naming space keys stay visible, & HTML B / canvas BACK both delete via ordinary B input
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
const fs = require("fs");
const path = require("path");
const { chromium } = require(process.env.PW_MOD);

const SECTOR_SIZE = 4096;
const SECTOR_SIGNATURE = 0x08012025;
const SECTOR_PAYLOAD_SIZES = [
  0x0F24,
  0x0F80, 0x0F80, 0x0F80, 0x0EE8,
  0x0F80, 0x0F80, 0x0F80, 0x0F80, 0x0F80, 0x0F80, 0x0F80, 0x0F80, 0x07D0
];

function sectorChecksum(buf, offset, payloadLen) {
  let sum = 0;
  for (let i = 0; i < payloadLen; i += 4) {
    sum = (sum + buf.readUInt32LE(offset + i)) >>> 0;
  }
  return (((sum >>> 16) + (sum & 0xFFFF)) & 0xFFFF) >>> 0;
}

function verifySlotSectors(buf, slotIdx, expectedCounter) {
  const byLogical = new Map();
  for (let phys = slotIdx * 14; phys < (slotIdx + 1) * 14; phys++) {
    const base = phys * SECTOR_SIZE;
    const sid = buf.readUInt16LE(base + 0xFF4);
    const csum = buf.readUInt16LE(base + 0xFF6);
    const sig = buf.readUInt32LE(base + 0xFF8);
    const ctr = buf.readUInt32LE(base + 0xFFC);
    if (sig !== SECTOR_SIGNATURE) {
      throw new Error(`Slot ${slotIdx} phys ${phys} bad signature 0x${sig.toString(16)}`);
    }
    if (sid >= 14 || byLogical.has(sid)) {
      throw new Error(`Slot ${slotIdx} phys ${phys} invalid/duplicate sector id ${sid}`);
    }
    const wantCsum = sectorChecksum(buf, base, SECTOR_PAYLOAD_SIZES[sid]);
    if (csum !== wantCsum) {
      throw new Error(`Slot ${slotIdx} sector ${sid} checksum 0x${csum.toString(16)} != 0x${wantCsum.toString(16)}`);
    }
    if (ctr !== expectedCounter) {
      throw new Error(`Slot ${slotIdx} sector ${sid} counter ${ctr} != ${expectedCounter}`);
    }
    byLogical.set(sid, base);
  }
  if (byLogical.size !== 14) {
    throw new Error(`Slot ${slotIdx} incomplete logical sectors: ${byLogical.size}`);
  }
  return byLogical;
}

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

async function enterContinueOverworld(page, { dismissQuestLog = false } = {}) {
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
  if (dismissQuestLog) {
    for (let i = 0; i < 30; i++) {
      const qlState = await page.evaluate(() => {
        const g = window.__fireredState && window.__fireredState.game;
        if (!g) return { ready: false, recap: false };
        const recap = Boolean(g.quest_log_playback && g.quest_log_playback.controller);
        return { ready: !g.locked && !recap, recap };
      });
      if (qlState.ready) break;
      if (qlState.recap) {
        await tapKey(page, "KeyX", 90, 260);
      } else {
        await page.waitForTimeout(200);
      }
    }
  }
  // Wait for overworld fade-in / unlock before sending movement keys:
  await page.waitForFunction(
    () => window.__fireredState && window.__fireredState.game && !window.__fireredState.game.locked
      && (!window.__fireredState.game.quest_log_playback || !window.__fireredState.game.quest_log_playback.controller),
    null,
    { timeout: 12000 }
  );
}

async function saveViaStartMenuDynamic(page, expectedY) {
  for (let i = 0; i < 6; i++) {
    const open = await page.evaluate(() => {
      const m = window.__fireredState?.game?.menu;
      return Boolean(m && m.state === "root" && !m.locked && Array.isArray(m.root_items));
    });
    if (open) break;
    await tapKey(page, "Enter", 90, 260);
  }
  const menuInfo = await page.evaluate(() => {
    const m = window.__fireredState?.game?.menu;
    return m ? { items: m.root_items, cursor: m.cursor } : null;
  });
  if (!menuInfo || !Array.isArray(menuInfo.items)) {
    throw new Error("Start Menu failed to open");
  }
  const saveIdx = menuInfo.items.indexOf("SAVE");
  if (saveIdx < 0) {
    throw new Error("SAVE not found in menu.root_items: " + JSON.stringify(menuInfo.items));
  }
  for (let step = 0; step < menuInfo.items.length + 2; step++) {
    const cur = await page.evaluate(() => window.__fireredState?.game?.menu?.cursor);
    if (cur === saveIdx) break;
    await tapKey(page, "ArrowDown", 70, 160);
  }
  for (let i = 0; i < 8; i++) {
    await tapKey(page, "KeyZ", 90, 650);
    const savedY = await page.evaluate(() => {
      try { return JSON.parse(localStorage.getItem("firered.save") || "{}").y || 0; } catch { return 0; }
    });
    if (savedY === expectedY) break;
  }
  for (let i = 0; i < 6; i++) {
    const unlocked = await page.evaluate(() => {
      const g = window.__fireredState?.game;
      return Boolean(g && !g.menu && !g.locked);
    });
    if (unlocked) break;
    await page.waitForTimeout(250);
  }
}

(async () => {
  const defaultUrl = process.env.DEFAULT_BASE_URL;
  const clickUrl = process.env.CLICK_BASE_URL;
  const retailSavPath = process.env.RETAIL_SAV_PATH;
  const tmpWorkDir = process.env.TMP_WORK_DIR;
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
    // The game defaults to English even on browsers with a different locale.
    const context = await browser.newContext({ locale: "zh-CN", viewport: { width: 960, height: 720 }, acceptDownloads: true });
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
    const english = await page.evaluate(() => ({
      lang: document.documentElement.lang,
      mode: document.getElementById("firered-mode").textContent,
      importButton: document.getElementById("sav-import-btn").textContent,
      exportButton: document.getElementById("sav-export-btn").textContent,
      sound: document.getElementById("game-audio-toggle").getAttribute("aria-label"),
    }));
    if (english.lang !== "en" || english.mode !== "FireRed" || english.importButton !== "Import .sav"
        || english.exportButton !== "Export .sav" || english.sound !== "Game sound") {
      throw new Error("w01 expected English controls: " + JSON.stringify(english));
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

    if (process.env.SPLIT_BGM === "1") {
      // Pallet Town should fetch its own continuation only, with no
      // dependency on the rest of the library or an earlier Studio preload.
      const downloads = () => performance.getEntriesByType("resource")
        .filter(entry => entry.name.includes("/snippets/bgm/")).length;
      await page.waitForFunction(downloads, null, {timeout: 10000});
      const count = await page.evaluate(downloads);
      if (count !== 1) throw new Error(`Expected one Pallet Town music download, got ${count}`);
    }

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

    // w05: Retired Johto URLs fall back to the ordinary FireRed title screen.
    t0 = Date.now();
    await page.goto(`${defaultUrl}/?mode=johto&debug=1`, { waitUntil: "domcontentloaded" });
    await waitForTitleReady(page);
    const legacyMode = await page.evaluate(() => ({
      scene: window.__fireredState?.scene,
      johtoEntry: document.getElementById("johto-mode") !== null
    }));
    if (legacyMode.scene !== "title" || legacyMode.johtoEntry) {
      throw new Error("w05 retired mode did not fall back to FireRed: " + JSON.stringify(legacyMode));
    }
    if (errors.length > 0) {
      throw new Error("w05 console/page errors: " + errors.join(" | "));
    }
    results.push({ id: "w05-legacy-mode-falls-back-to-firered-with-zero-console-errors", ms: Date.now() - t0 });

    // w07: Retail GBA .sav import -> soft-reset to title (no reload) -> CONTINUE -> walk & SAVE -> export 128 KiB .sav
    t0 = Date.now();
    await page.goto(`${defaultUrl}/?debug=1`, { waitUntil: "domcontentloaded" });
    await waitForTitleReady(page);
    // Advance into Main Menu first and attach an in-memory sentinel on `window` to prove soft-reset does NOT reload!
    for (let i = 0; i < 8; i++) {
      const st = await page.evaluate(() => window.__fireredState);
      if (st && st.main_menu) break;
      await tapKey(page, "Enter", 90, 220);
    }
    await page.waitForFunction(() => window.__fireredState && window.__fireredState.main_menu === true, null, { timeout: 12000 });
    const toolbarVisibleKanto = await page.evaluate(() => {
      window.__noReloadSentinel = "kanto-live-session";
      return !document.getElementById("sav-toolbar")?.classList.contains("hidden");
    });
    if (!toolbarVisibleKanto) {
      throw new Error("w07 failed: #sav-toolbar must be visible in normal FireRed Kanto mode");
    }

    await page.setInputFiles("#sav-import-input", retailSavPath);
    await page.waitForFunction(
      () => window.__noReloadSentinel === "kanto-live-session"
        && document.getElementById("sav-status")?.dataset.error !== "true"
        && document.getElementById("sav-status")?.textContent.startsWith("Imported save for ")
        && window.__fireredState
        && window.__fireredState.scene === "title"
        && window.__fireredState.main_menu === false
        && window.__fireredState.started === false,
      null,
      { timeout: 10000 }
    );
    const activeAfterImport = await page.evaluate(() => document.activeElement?.id || "");
    if (activeAfterImport !== "game-canvas") {
      throw new Error("w07 failed: #game-canvas not refocused after .sav import, active=" + activeAfterImport);
    }

    await enterContinueOverworld(page, { dismissQuestLog: true });
    const w07Loaded = await page.evaluate(() => ({
      noReload: window.__noReloadSentinel,
      map: window.__fireredState.game.map,
      x: window.__fireredState.game.x,
      y: window.__fireredState.game.y,
      money: window.__fireredState.game.money
    }));
    if (w07Loaded.noReload !== "kanto-live-session" || w07Loaded.map !== "PalletTown" || w07Loaded.x !== 6 || w07Loaded.y !== 8 || w07Loaded.money !== 3000) {
      throw new Error("w07 retail CONTINUE state mismatch: " + JSON.stringify(w07Loaded));
    }

    for (let attempt = 0; attempt < 5; attempt++) {
      const yNow = await page.evaluate(() => window.__fireredState.game.y);
      if (yNow > 8) break;
      await tapKey(page, "ArrowDown", 240, 260);
    }
    const w07WalkedY = await page.evaluate(() => window.__fireredState.game.y);
    if (!(w07WalkedY > 8)) {
      throw new Error("w07 walk south failed, y=" + w07WalkedY);
    }

    await saveViaStartMenuDynamic(page, w07WalkedY);
    const w07SavedJson = await page.evaluate(() => JSON.parse(localStorage.getItem("firered.save") || "{}"));
    if (w07SavedJson.y !== w07WalkedY) {
      throw new Error("w07 Start Menu SAVE did not persist walkedY: " + JSON.stringify({ savedY: w07SavedJson.y, w07WalkedY }));
    }

    const [w07Download] = await Promise.all([
      page.waitForEvent("download"),
      page.click("#sav-export-btn")
    ]);
    if (w07Download.suggestedFilename() !== "firered.sav") {
      throw new Error("w07 unexpected download filename: " + w07Download.suggestedFilename());
    }
    const exportStatus = await page.locator("#sav-status").textContent();
    if (exportStatus !== "Exported firered.sav (131072 bytes)") {
      throw new Error("w07 unexpected export message: " + exportStatus);
    }
    const w07ExportPath = path.join(tmpWorkDir, "w07_exported.sav");
    await w07Download.saveAs(w07ExportPath);
    const activeAfterExport = await page.evaluate(() => document.activeElement?.id || "");
    if (activeAfterExport !== "game-canvas") {
      throw new Error("w07 failed: #game-canvas not refocused after .sav export, active=" + activeAfterExport);
    }
    const w07SavBuf = fs.readFileSync(w07ExportPath);
    if (w07SavBuf.length !== 131072) {
      throw new Error("w07 exported .sav length != 131072: " + w07SavBuf.length);
    }
    // Backup Slot 1 must retain counter == 1, active Slot 0 must advance to counter == 2 with walked SaveBlock1 y!
    verifySlotSectors(w07SavBuf, 1, 1);
    const w07Slot0 = verifySlotSectors(w07SavBuf, 0, 2);
    const sb1SecBase = w07Slot0.get(1);
    const sb1X = w07SavBuf.readInt16LE(sb1SecBase + 0);
    const sb1Y = w07SavBuf.readInt16LE(sb1SecBase + 2);
    if (sb1X !== 6 || sb1Y !== w07WalkedY) {
      throw new Error(`w07 exported SaveBlock1 coords (${sb1X}, ${sb1Y}) != (6, ${w07WalkedY})`);
    }
    results.push({ id: "w07-retail-gba-sav-import-continue-save-and-export-checksum", ms: Date.now() - t0 });

    // w08: Corrupt .sav rejection, rich CHARIZARD roundtrip, legacy-mode fallback and Studio toolbar isolation
    t0 = Date.now();
    const seededBeforeCorrupt = await page.evaluate(s => {
      const raw = JSON.stringify(s);
      localStorage.setItem("firered.save", raw);
      return localStorage.getItem("firered.save");
    }, SEED_SAVE);
    const corruptSavPath = path.join(tmpWorkDir, "corrupt_128b.sav");
    fs.writeFileSync(corruptSavPath, Buffer.alloc(128, 0x42));
    await page.setInputFiles("#sav-import-input", corruptSavPath);
    await page.waitForFunction(
      () => document.getElementById("sav-status")?.dataset.error === "true",
      null,
      { timeout: 5000 }
    );
    const corruptCheck = await page.evaluate(() => ({
      statusText: document.getElementById("sav-status")?.textContent || "",
      lsAfter: localStorage.getItem("firered.save"),
      activeId: document.activeElement?.id || ""
    }));
    if (!corruptCheck.statusText.startsWith("Import failed.") || corruptCheck.lsAfter !== seededBeforeCorrupt || corruptCheck.activeId !== "game-canvas") {
      throw new Error("w08 corrupt .sav check failed: " + JSON.stringify({ statusText: corruptCheck.statusText, intact: corruptCheck.lsAfter === seededBeforeCorrupt, activeId: corruptCheck.activeId }));
    }
    if (errors.length > 0) {
      throw new Error("w08 pageerror/console.error after corrupt .sav: " + errors.join(" | "));
    }

    // Export rich save (CHARIZARD Lv.50, POTION x 5, money = 54321), clear localStorage, re-import .sav & CONTINUE!
    const [w08Download] = await Promise.all([
      page.waitForEvent("download"),
      page.click("#sav-export-btn")
    ]);
    const w08RichSavPath = path.join(tmpWorkDir, "w08_rich.sav");
    await w08Download.saveAs(w08RichSavPath);
    const w08RichBuf = fs.readFileSync(w08RichSavPath);
    if (w08RichBuf.length !== 131072) {
      throw new Error("w08 rich .sav length != 131072: " + w08RichBuf.length);
    }
    verifySlotSectors(w08RichBuf, 1, 1);

    await page.evaluate(() => {
      localStorage.removeItem("firered.save");
      window.__w08Sentinel = "rich-roundtrip";
    });
    const clearedCheck = await page.evaluate(() => localStorage.getItem("firered.save"));
    if (clearedCheck !== null) {
      throw new Error("w08 failed to clear localStorage['firered.save']");
    }

    await page.setInputFiles("#sav-import-input", w08RichSavPath);
    await page.waitForFunction(
      () => window.__w08Sentinel === "rich-roundtrip"
        && document.getElementById("sav-status")?.dataset.error !== "true"
        && document.getElementById("sav-status")?.textContent.startsWith("Imported save for ")
        && window.__fireredState
        && window.__fireredState.scene === "title"
        && window.__fireredState.started === false,
      null,
      { timeout: 10000 }
    );
    await enterContinueOverworld(page, { dismissQuestLog: true });
    const w08Resumed = await page.evaluate(() => ({
      money: window.__fireredState.game.money,
      party: window.__fireredState.game.party,
      bag: window.__fireredState.game.bag
    }));
    if (
      w08Resumed.money !== 54321
      || !Array.isArray(w08Resumed.party)
      || w08Resumed.party.length !== 1
      || w08Resumed.party[0].sp !== "CHARIZARD"
      || w08Resumed.party[0].lv !== 50
      || !Array.isArray(w08Resumed.bag)
      || !w08Resumed.bag.includes("POTIONx5")
    ) {
      throw new Error("w08 rich roundtrip state mismatch: " + JSON.stringify(w08Resumed));
    }

    // A retired mode query is ordinary FireRed and retains .sav import/export.
    await page.goto(`${defaultUrl}/?mode=johto&debug=1`, { waitUntil: "domcontentloaded" });
    await waitForTitleReady(page);
    const visibleInLegacyMode = await page.evaluate(() => document.getElementById("sav-toolbar")?.classList.contains("hidden") === false);
    if (!visibleInLegacyMode) {
      throw new Error("w08 failed: legacy mode query must expose the ordinary FireRed .sav toolbar");
    }

    // Studio preview remains isolated from the player's .sav toolbar.

    await page.goto(`${defaultUrl}/?studio=1&debug=1`, { waitUntil: "domcontentloaded" });
    await waitForTitleReady(page);
    const hiddenInStudio = await page.evaluate(() => document.getElementById("sav-toolbar")?.classList.contains("hidden") === true);
    if (!hiddenInStudio) {
      throw new Error("w08 failed: #sav-toolbar must remain .hidden in /?studio=1&debug=1");
    }
    if (errors.length > 0) {
      throw new Error("w08 console/page errors: " + errors.join(" | "));
    }
    results.push({ id: "w08-corrupt-sav-rejection-rich-roundtrip-and-mode-isolation", ms: Date.now() - t0 });

    // w09: Canvas fits its wrapper, space keys stay visible, and both B click routes emit normal B input.
    t0 = Date.now();
    await page.evaluate(() => localStorage.clear());
    await page.goto(`${defaultUrl}/?debug=1`, { waitUntil: "domcontentloaded" });
    await waitForTitleReady(page);
    for (let i = 0; i < 8; i++) {
      const st = await page.evaluate(() => window.__fireredState);
      if (st && (st.cry || st.main_menu)) break;
      await tapKey(page, "Enter", 90, 350);
    }
    await page.waitForFunction(() => window.__fireredState?.main_menu === true, null, { timeout: 15000 });
    let namingReady = false;
    for (let i = 0; i < 240; i++) {
      const st = await page.evaluate(() => window.__fireredState);
      if (st?.game?.name?.ready) { namingReady = true; break; }
      await tapKey(page, "KeyZ", 80, 260);
    }
    if (!namingReady) {
      throw new Error("w09 naming screen not reached: " + JSON.stringify(await page.evaluate(() => window.__fireredState)));
    }
    const canvasLayout = await page.evaluate(() => {
      const wrapper = document.querySelector(".game-wrapper");
      const canvas = document.getElementById("game-canvas");
      const wr = wrapper.getBoundingClientRect();
      const cr = canvas.getBoundingClientRect();
      const cs = getComputedStyle(wrapper);
      const left = wr.left + parseFloat(cs.paddingLeft);
      const right = wr.right - parseFloat(cs.paddingRight);
      return { left, right, canvasLeft: cr.left, canvasRight: cr.right, inlineWidth: canvas.style.width, computedWidth: getComputedStyle(canvas).width };
    });
    if (canvasLayout.canvasLeft < canvasLayout.left - 0.5 || canvasLayout.canvasRight > canvasLayout.right + 0.5) {
      throw new Error("w09 canvas overflows wrapper: " + JSON.stringify(canvasLayout));
    }

    async function actUntil(action, pred, label, { arg = null, tries = 10, waitMs = 1500 } = {}) {
      for (let i = 0; i < tries; i++) {
        await action();
        try {
          await page.waitForFunction(pred, arg, { timeout: waitMs });
          return;
        } catch (_) {
          // Retry if a slow CI software-rendered rAF frame missed the edge press.
        }
      }
      throw new Error(`w09 ${label} timed out: ` + JSON.stringify(await page.evaluate(() => window.__fireredState)));
    }

    // The intro KeyZ mash loop can land one KeyZ right as naming becomes ready,
    // typing "A" at (0, 0). Clear any stray character so the F / B checks start clean.
    for (let i = 0; i < 8; i++) {
      const curName = await page.evaluate(() => window.__fireredState?.game?.name?.name || "");
      if (curName === "") break;
      await actUntil(
        () => tapKey(page, "KeyX", 110, 140),
        prevLen => (window.__fireredState?.game?.name?.name || "").length < prevLen,
        `clear stray intro char (${curName})`,
        { arg: curName.length }
      );
    }

    for (let i = 0; i < 6; i++) {
      const targetX = i + 1;
      await actUntil(() => tapKey(page, "ArrowRight", 110, 140), x => window.__fireredState?.game?.name?.x === x, `move to x=${targetX}`, { arg: targetX });
    }
    const spaceKey = await page.evaluate(() => window.__fireredState.game.name);
    if (spaceKey.x !== 6 || spaceKey.y !== 0) {
      throw new Error("w09 space key is not reachable: " + JSON.stringify(spaceKey));
    }
    await actUntil(() => tapKey(page, "ArrowLeft", 110, 140), () => window.__fireredState?.game?.name?.x === 5, "ArrowLeft to F");
    await actUntil(() => tapKey(page, "KeyZ", 120, 180), () => window.__fireredState?.game?.name?.name === "F", "KeyZ enter F (1)");
    await actUntil(() => page.click("#control-b"), () => window.__fireredState?.game?.name?.name === "", "#control-b delete F");

    await actUntil(() => tapKey(page, "KeyZ", 120, 180), () => window.__fireredState?.game?.name?.name === "F", "KeyZ enter F (2)");
    const backPoint = await page.evaluate(() => {
      const canvas = document.getElementById("game-canvas");
      const rect = canvas.getBoundingClientRect();
      const { width, height } = canvas;
      const scale = Math.max(1, Math.floor(Math.min(width / 240, height / 160)));
      return {
        x: rect.left + (204 * scale + (width - 240 * scale) / 2) * rect.width / width,
        y: rect.top + (116 * scale + (height - 160 * scale) / 2) * rect.height / height
      };
    });
    await actUntil(() => page.mouse.click(backPoint.x, backPoint.y, { delay: 110 }), () => window.__fireredState?.game?.name?.name === "", "canvas BACK delete F");
    if (errors.length > 0) {
      throw new Error("w09 console/page errors: " + errors.join(" | "));
    }
    results.push({ id: "w09-canvas-layout-space-key-label-and-b-pointer-inputs", ms: Date.now() - t0 });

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


def check_web_audio(port: int, work: Path) -> int:
    env = dict(os.environ, FIRERED_WEB_URL=f"http://127.0.0.1:{port}/", FIRERED_CHECK_MUSIC="1",
               PLAYWRIGHT_MODULE=resolve_playwright_module(), TMPDIR=str(work))
    chromium = resolve_chromium_executable()
    if chromium:
        env["CHROMIUM_EXECUTABLE"] = chromium
    print("[web_audio] Checking WASM output, scheduling, mute and resampling...", flush=True)
    test = FIRERED_ROOT / "tools/tests/test_web_audio_game_browser.cjs"
    result = subprocess.run(["node", str(test)], env=env, timeout=150)
    return result.returncode


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--skip-build", action="store_true", help="Reuse existing web/pkg without rebuilding default WASM")
    parser.add_argument("--skip-click-nav", action="store_true", help="Skip isolated --features click-navigation build")
    parser.add_argument("--audio-only", action="store_true", help="Run the Web Audio gate on the default game only")
    args = parser.parse_args(argv)

    t_start = time.time()
    TMP_ROOT.mkdir(parents=True, exist_ok=True)
    built = (DEFAULT_PKG_DIR / "firered_web_bg.wasm.gz").is_file()
    if args.audio_only and args.skip_build and not built:
        parser.error("Missing web/pkg/firered_web_bg.wasm.gz for the audio check")
    if not args.skip_build or not built:
        print("[web_runtime] Building default firered-web release bundle (click-navigation OFF)...", flush=True)
        build_default_web_pkg()

    click_pkg_dir: Path | None = None
    sav_work_dir: Path | None = None
    default_srv = None
    click_srv = None
    js_file: Path | None = None
    try:
        default_srv, default_port = serve_directory(DEFAULT_PKG_DIR)
        if args.audio_only:
            with tempfile.TemporaryDirectory(prefix="web-audio-", dir=TMP_ROOT) as work:
                return check_web_audio(default_port, Path(work))
        sav_work_dir = Path(tempfile.mkdtemp(prefix="web-sav-e2e-", dir=TMP_ROOT))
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
        env["PW_MOD"] = resolve_playwright_module()
        env["SPLIT_BGM"] = "1" if (DEFAULT_PKG_DIR / "snippets/bgm").is_dir() else "0"
        env["CHROMIUM_EXEC_PATH"] = resolve_chromium_executable()
        env["DEFAULT_BASE_URL"] = f"http://127.0.0.1:{default_port}"
        env["CLICK_BASE_URL"] = click_url
        env["RETAIL_SAV_PATH"] = str(FIRERED_ROOT / "assets" / "1636 - Pokemon Fire Red (U)(Squirrels).sav")
        env["TMP_WORK_DIR"] = str(sav_work_dir)

        proc = subprocess.run(["node", str(js_file)], env=env, capture_output=True, text=True, timeout=300)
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
        if sav_work_dir is not None:
            shutil.rmtree(sav_work_dir, ignore_errors=True)


if __name__ == "__main__":
    raise SystemExit(main())
