#!/usr/bin/env python3
"""Closed-loop session for the firered debug server: process management,
closed-loop navigation, battle handling and dialogue capture.

Modeled on open-pokered's playthrough.py. Python stdlib only.
"""
import json
import shutil
import socket
import subprocess
import tempfile
import time
from pathlib import Path

from debug_drive import DebugClient

ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "firered-app"
TAP_GAP = 12

# Grid characters that block BFS pathing (from debug_map_snapshot).
NAV_BLOCKED = set("#lwa~")

_built_this_run = False


def _bin_sha():
    import hashlib
    return hashlib.sha256(BIN.read_bytes()).hexdigest()[:16]


def ensure_binary():
    """Build the debug binary when it may not be the feature build: a
    stamp file records the sha256 of the last KNOWN-GOOD
    debug-server binary, so a plain `cargo build --release` (no feature)
    clobbering it is detected by hash mismatch and self-heals. Also
    rebuilds when any crate source is newer — a stale binary silently
    replays yesterday's behavior (the trap this harness exists to catch)."""
    global _built_this_run
    if _built_this_run:
        return
    _built_this_run = True
    stamp = ROOT / "scripts" / ".debug-binary-sha"
    expected = stamp.read_text().strip() if stamp.exists() else None
    stale = not BIN.exists() or expected != _bin_sha()
    if not stale:
        bin_mtime = BIN.stat().st_mtime
        sources = list((ROOT / "crates").rglob("*.rs"))
        sources += (ROOT / "crates").rglob("Cargo.toml")
        sources.append(ROOT / "Cargo.toml")
        # Assets are compiled in (include_bytes!/include_str!), so a
        # regenerated sheet or table makes the binary just as stale as a
        # source edit — the converter rewrites them under assets/.
        sources += [q for q in (ROOT / "assets").rglob("*") if q.is_file()]
        stale = any(p.stat().st_mtime > bin_mtime for p in sources)
    if stale:
        print("[ensure_binary] (re)building debug-server binary...",
              flush=True)
        subprocess.run(
            ["cargo", "build", "--release", "--features", "debug-server",
             "-p", "firered-app"],
            cwd=str(ROOT), check=True)
        stamp.write_text(_bin_sha())


def require(condition, message):
    if not condition:
        raise AssertionError(message)


class Whiteout(AssertionError):
    """The party fainted mid-walk: `DoWhiteOut` warped the player to the last
    heal point. It subclasses `AssertionError` so every existing retry ladder
    catches it as a failed hop — the type just says *why* the map changed
    (M589)."""

    def __init__(self, where):
        super().__init__(f"whiteout: the party fainted, back at {where}")
        self.where = where


class Game:
    """One headless firered-app process driven over the debug server."""

    def __init__(self, port=None, save_path=None, trace=None, party=False):
        ensure_binary()
        self.run_dir = Path(tempfile.mkdtemp(prefix="frlg-run-"))
        self.log = open(self.run_dir / "game.log", "w")
        self.persistent = save_path is not None
        self.save_path = Path(save_path) if save_path else self.run_dir / "play.json"
        if port is None:
            s = socket.socket()
            s.bind(("127.0.0.1", 0))
            port = s.getsockname()[1]
            s.close()
        self.port = port
        cmd = [str(BIN), "--debug-port", str(port), "--save", str(self.save_path)]
        if self.persistent and self.save_path.exists():
            # Continuation run: the save exists (fresh boots write it on
            # the first in-session save).
            cmd += ["--load", str(self.save_path)]
        if party:
            cmd += ["--party"]
        self.proc = subprocess.Popen(
            cmd, cwd=str(ROOT), stdout=subprocess.DEVNULL, stderr=self.log)
        try:
            self.d = DebugClient(port)
        except BaseException:
            self.proc.terminate()
            try:
                self.proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                self.proc.kill()
            self.log.close()
            shutil.rmtree(self.run_dir, ignore_errors=True)
            raise
        self.frame0 = time.monotonic()
        # Battles actually fought through this session (M588: the playthrough
        # report carries the count).
        self.battles = 0
        # Whiteouts this session, read from the game's own counter (M589):
        # the one signal that says "that jump was a fainted party".
        self.whiteouts = 0
        self.last_whiteout = None
        self.traced = trace.open("w") if trace else None
        if self.traced is not None:
            raw = self.d.cmd
            # Polling reads are the bulk of a long session's traffic (a grind
            # loop asks for the state thousands of times): the trace keeps the
            # *commands* — the presses, warps and waits that drove the run —
            # and drops the polls, or the evidence file runs to gigabytes.
            polls = {"get_state", "get_map", "get_npcs"}

            def traced_cmd(**kw):
                r = raw(**kw)
                if kw.get("cmd") not in polls:
                    self.traced.write(
                        json.dumps({"request": kw, "response": r}) + "\n")
                    self.traced.flush()
                return r
            self.d.cmd = traced_cmd
        self._grids = {}

    # ── protocol helpers ────────────────────────────────────────────
    def cmd(self, **kw):
        r = self.d.cmd(**kw)
        require(r.get("ok"), f"protocol error {kw}: {r}")
        return r.get("data")

    def st(self):
        s = self.cmd(cmd="get_state")
        count = s.get("whiteouts")
        if isinstance(count, int) and count > self.whiteouts:
            self.whiteouts = count
            self.last_whiteout = (s["map"], s["x"], s["y"])
        return s

    def whiteout_since(self, mark):
        """Whether a whiteout happened after `mark` (a `Game.whiteouts`
        reading): the walks check it so a faint mid-hop is not mistaken for a
        wrong turn."""
        return self.whiteouts > mark

    def wait(self, condition, max_frames=600, must=True):
        r = self.cmd(cmd="wait_until", condition=condition, max_frames=max_frames)
        if must:
            require(r["reached"], f"condition '{condition}' not reached in {max_frames} frames")
        return r

    def step(self, n):
        return self.d.step(n)

    def tap(self, btn, gap=TAP_GAP):
        """One held frame then idle frames — menus are edge-triggered."""
        self.d.drive([btn], frames=1 + gap)

    def pos(self):
        s = self.st()
        return s["map"], s["x"], s["y"]

    def mode(self):
        return self.st()["mode"]

    # ── navigation ──────────────────────────────────────────────────
    def grid(self, map_name=None):
        data = self.cmd(cmd="get_map")
        self._grids[data["map"]] = data
        return data

    def bfs(self, grid, start, goal, avoid_grass=True, blocked=frozenset()):
        """BFS over the walkability grid. Returns the list of (x, y) tiles
        from the first step to the goal. Grass tiles get a small penalty
        by being explored last (weighted frontier) when avoiding; `blocked`
        adds learned/NPC-occupied tiles the grid can't know about."""
        w, h, g = grid["w"], grid["h"], grid["grid"]
        from collections import deque
        frontier = deque([start])
        # grass tiles go to a slow lane so open paths win
        slow = deque()
        parents = {start: None}
        while frontier or slow:
            cur = frontier.popleft() if frontier else slow.popleft()
            if cur == goal:
                path = []
                while cur != start:
                    path.append(cur)
                    cur = parents[cur]
                return path[::-1]
            x, y = cur
            for dx, dy in ((0, 1), (0, -1), (1, 0), (-1, 0)):
                nx, ny = x + dx, y + dy
                if not (0 <= nx < w and 0 <= ny < h):
                    continue
                if (nx, ny) in parents or (nx, ny) in blocked:
                    continue
                ch = g[ny][nx]
                if ch in NAV_BLOCKED:
                    continue
                parents[(nx, ny)] = cur
                if ch == "g" and avoid_grass:
                    slow.append((nx, ny))
                else:
                    frontier.append((nx, ny))
        raise AssertionError(f"no path {start} -> {goal}")

    def in_battle_chain(self, s=None):
        s = s or self.st()
        return s["mode"] in ("battle", "dbattle", "encounter", "sight")

    def battle_loop(self, max_iters=200):
        """Play through an active battle by mashing A: FIGHT is the default
        cursor and the first move the default pick, exactly like the
        reference's shift-less flow. Returns when control returns."""
        fought = False
        for _ in range(max_iters):
            s = self.st()
            if s["mode"] in ("battle", "dbattle"):
                fought = True
                self.tap("a")
            elif s["mode"] in ("encounter", "sight"):
                self.wait("battle", 600)
            else:
                if fought:
                    self.battles += 1
                self.wait("control_ready", 600)
                return self.st()
        raise AssertionError("battle did not finish in budget")

    def nav_to(self, x, y, tries=40, avoid_grass=True):
        """Closed-loop BFS walk: re-plan after every segment so drift,
        wild battles and NPC shuffles self-correct. Battles on the way
        are fought (battle_loop) and the walk resumes. NPC-occupied tiles
        and tiles that refused a step are blocked in planning."""
        learned_blocks = set()
        drop_npcs = False
        mark = self.whiteouts
        for _ in range(tries):
            s = self.st()
            if self.whiteouts > mark:
                # the party fainted while walking: the game moved the player
                # to the last heal point, so this hop is over (M589)
                raise Whiteout(self.last_whiteout)
            if self.in_battle_chain(s):
                self.battle_loop()
                continue
            # A coord event can stop the walk with a box (the badge gates, the
            # lab's own south row): page it out like a player and re-plan.
            # The boxes' contents are the unit tests' business, not the walk's.
            if s["mode"] == "dialog":
                self.interact()
                continue
            if s["mode"] == "menu":
                # A menu on the field (the level-up "learn this move?" prompt
                # is one): a player backs out with B and walks on.
                self.d.press("b")
                self.step(6)
                continue
            if s["mode"] == "warp":
                # a door/stairs animation owns the frames: let it finish
                self.step(10)
                continue
            require(s["mode"] == "overworld",
                    f"nav stuck in mode {s['mode']} at {s['map']} ({s['x']},{s['y']})")
            cur = (s["x"], s["y"])
            if cur == (x, y):
                return s
            grid = self.grid()
            require(grid["map"] == s["map"], "grid/state map mismatch")
            npc_tiles = {(n["x"], n["y"]) for n in self.d.npcs()}
            blocked = set()
            if not drop_npcs:
                blocked |= npc_tiles
            blocked |= learned_blocks
            try:
                path = self.bfs(grid, cur, (x, y), avoid_grass, blocked=blocked)
            except AssertionError:
                # Widen the relaxation ladder: first ignore NPC positions
                # (they wander), then learned blocks; a truly walled goal
                # exhausts `tries` either way.
                if not drop_npcs:
                    drop_npcs = True
                elif learned_blocks:
                    learned_blocks.clear()
                else:
                    raise
                continue
            drop_npcs = False
            # one straight segment starting AT the current tile, then re-plan
            dx, dy = path[0][0] - cur[0], path[0][1] - cur[1]
            steps = 1
            while steps < len(path):
                ndx = path[steps][0] - path[steps - 1][0]
                ndy = path[steps][1] - path[steps - 1][1]
                if (ndx, ndy) != (dx, dy):
                    break
                steps += 1
            direction = {(0, 1): "down", (0, -1): "up", (1, 0): "right", (-1, 0): "left"}[(dx, dy)]
            before = cur
            for _ in range(steps):
                if self.in_battle_chain():
                    break
                self.d.press(direction)
                self.step(18)
                if self.in_battle_chain():
                    self.battle_loop()
            after = (self.st()["x"], self.st()["y"])
            if after == before:
                # the next tile refused the step (hidden NPC, edge case):
                # learn it and re-plan around.
                learned_blocks.add((before[0] + dx, before[1] + dy))
        raise AssertionError(f"nav_to({x},{y}) failed after {tries} replans "
                             f"at {self.pos()}")

    def face(self, direction):
        s = self.st()
        if s["dir"] != direction:
            self.d.press(direction)
            self.step(2)
            s = self.st()
            require(s["dir"] == direction, f"face({direction}) failed: {s['dir']}")

    def interact(self, budget=60):
        """A through the active/next dialogue like a player (each tap skips
        the typewriter or turns the page), collecting the full text.
        Requires control before the call; returns when the box closes."""
        require(not self.in_battle_chain(), "interact during battle")
        texts = []
        seen = False
        for _ in range(budget):
            s = self.st()
            if s["mode"] == "dialog":
                seen = True
                if s.get("dtext"):
                    texts = list(s["dtext"])
                self.tap("a")
            elif seen:
                return " ".join(" ".join(texts).split())
            else:
                self.tap("a")
        raise AssertionError("interaction did not return control")

    def npc_at(self, x, y):
        for n in self.d.npcs():
            if (n["x"], n["y"]) == (x, y):
                return n
        return None

    # ── persistence ─────────────────────────────────────────────────
    def save(self):
        self.cmd(cmd="save")

    def close(self):
        try:
            if self.traced is not None:
                self.traced.close()
            self.d.close()
        except OSError:
            pass
        self.proc.terminate()
        try:
            self.proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            self.proc.kill()
        self.log.flush()
        self.log.close()


def boot_fresh(**kw):
    """Start a headless fresh overworld game and wait for control."""
    g = Game(**kw)
    g.wait("control_ready", 300)
    return g


def give_starter(g, species="CHARMANDER", level=5):
    """Content-scenario stand-in for the Oak lab chain: seed a starter."""
    g.cmd(cmd="give_pokemon", species=species, level=level)


# ── new-game intro (m01) ────────────────────────────────────────────

def m01_boot(g, taps=300):
    """Drive the full new-game cut-scene from a fresh overworld: A through
    the controls-guide/Pikachu/Oak pages, END on both naming keyboards
    (down×4 → right×2 → A picks the END button; empty input confirms the
    decomp default RED / BLUE), ending with control in the bedroom."""
    g.cmd(cmd="newgame")
    named = 0
    for _ in range(taps):
        st = g.st()
        if st["mode"] == "intro":
            if (st.get("intro") or {}).get("naming"):
                # Type the same default the ROM drive produces: the Oak-lab
                # setup mashes A on the naming keyboards, which fills the name
                # with A's (the cursor starts on that key), so ours presses A
                # to type before walking to END. Mismatched names would show up
                # in every screen that prints `{PLAYER}`.
                g.d.press_sequence(["a"] * 7 + ["down"] * 4 + ["right"] * 2 + ["a"])
                g.step(30)
                named += 1
            else:
                g.d.press("a")
                g.step(4)
            continue
        break
    require(named == 2, f"intro naming screens: {named}")
    g.wait("control_ready", 900)
    return g.st()


def end_name_entry(g):
    """Confirm the active naming keyboard via END (defaults RED/BLUE)."""
    g.d.press_sequence(["down"] * 4 + ["right"] * 2 + ["a"])
    g.step(30)
