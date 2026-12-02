#!/usr/bin/env python3
"""Closed-loop session for the firered debug server: process management,
closed-loop navigation, battle handling and dialogue capture.

Modeled on open-pokered's playthrough.py. Python stdlib only.
"""
import json
import os
import shutil
import shlex
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from debug_drive import DebugClient
from field_text_snapshot import decode_field_text

ROOT = Path(__file__).resolve().parent.parent
SCRATCH_ROOT = ROOT.parent / "tmp"
# M923: which cargo profile the drives build and run.  `release` by default;
# `FRLG_PROFILE=checked` swaps in the `[profile.checked]` Cargo.toml declares
# (release-shaped, `overflow-checks = true`) so a whole battery doubles as an
# arithmetic sweep — the class of bug M922's `cargo run` panic came from, and
# silent (a wrap) in a plain release build.
PROFILE = os.environ.get("FRLG_PROFILE", "release")
BIN = ROOT / "target" / ("debug" if PROFILE == "dev" else PROFILE) / "firered-app"
TAP_GAP = 12
# The on-foot turn beat (M994): a pad direction the player does not face is
# `PlayerTurnInPlace`'s eight-frame `WALK_IN_PLACE_FAST`
# (`InitMoveInPlace(..., 8)`, src/event_object_movement.c:6209-6231), and that
# held movement swallows the pad for all eight frames — the drives that press a
# direction to walk (or to face) have to budget it, exactly as the ROM needs it.
TURN_BEAT_FRAMES = 8

def script_dialogue_active(state):
    """Field text owns input only while the field callback owns the pad.

    A trainer script and its completed intro window remain resident during
    ScriptWait::Battle; they must not steal input from the battle driver.
    """
    if state.get('mode') not in ('overworld', 'dialog', 'sight'):
        return False
    interaction = state.get('field_interaction') or {}
    owner = state.get('native_field_message') or {}
    return bool(state.get('script') and (owner.get('script_owner')
        or interaction.get('terminal_button') or interaction.get('yes_no')
        or interaction.get('error')))


def new_run_dir(prefix):
    """Create a private run directory in the checkout for logs and checkpoints."""
    SCRATCH_ROOT.mkdir(parents=True, exist_ok=True)
    return Path(tempfile.mkdtemp(prefix=prefix, dir=SCRATCH_ROOT))


# ── headless mGBA 驱动 ──────────────────────────────────────────────────
# 查找或重建供各对照脚本共用的本机驱动。
MGBA_HEADLESS = SCRATCH_ROOT / "mgba-headless"
MGBA_SOURCE = ROOT / "tools" / "mgba" / "headless.c"
# Lua 侧不会被编进二进制，但它和二进制是同一套 harness：`tools/mgba/*.lua`
# 动过之后，二进制就是"比驱动旧"（M872）。mtime 粗略，但保守方向是对的：
# 多编一次两秒钟，少编一次就是拿着旧 harness 读新脚本。
MGBA_LUA = sorted((ROOT / "tools" / "mgba").glob("*.lua"))


def find_firered_rom() -> Path:
    """定位本机火红美版 v1.0 原作 ROM（优先环境变量 `FIRERED_ROM`，再查仓库 `assets/`）。"""
    env_rom = os.environ.get("FIRERED_ROM")
    candidates = ([Path(env_rom)] if env_rom else []) + [
        ROOT.parent / "assets" / "1636 - Pokemon Fire Red (U)(Squirrels).gba",
        ROOT.parent / "assets" / "Pokemon - Fire Red.GBA",
        ROOT / "assets" / "Pokemon - Fire Red.GBA",
    ]
    return next((p for p in candidates if p.exists()), candidates[1 if not env_rom else 0])


def _mgba_is_stale(mgba: Path) -> bool:
    """二进制是不是比驱动那一半（`headless.c` + `tools/mgba/*.lua`）旧。"""
    if not mgba.exists():
        return False
    when = mgba.stat().st_mtime
    return any(p.exists() and p.stat().st_mtime > when
               for p in [MGBA_SOURCE, MGBA_SOURCE.with_name("field_raster.h"), *MGBA_LUA])


def ensure_mgba(path=None) -> Path:
    """headless mGBA 二进制的路径：`path`（各脚本的 `--mgba` 覆盖）或默认
    项目内的 `tmp/mgba-headless`。不存在就现编；`headless.c` 或任一 `tools/mgba/*.lua`
    比它新也重编（重编失败退回旧二进制并警告——旧的总比没有强，但会说出来）。"""
    mgba = (Path(path) if path is not None else MGBA_HEADLESS).resolve()
    have = mgba.exists() and os.access(mgba, os.X_OK)
    stale = have and _mgba_is_stale(mgba)
    if have and not stale:
        return mgba
    compiler = os.environ.get("CC") or shutil.which("clang") or shutil.which("cc")
    if not compiler:
        raise RuntimeError("编译 headless mGBA 失败：需要 C 编译器（cc 或 clang）")
    cflags = shlex.split(os.environ.get("MGBA_CFLAGS", ""))
    ldflags = shlex.split(os.environ.get("MGBA_LDFLAGS", ""))
    if sys.platform == "darwin" and not cflags and not ldflags:
        prefix = Path("/opt/homebrew") if Path("/opt/homebrew/include/mgba").exists() else Path("/usr/local")
        cflags = [f"-I{prefix}/include"]
        ldflags = [f"-L{prefix}/lib"]
    elif sys.platform.startswith("linux") and not cflags and not ldflags:
        for prefix in (
            Path.home() / ".local" / "share" / "open-pokered" / "mgba-0.10.5",
            Path("/usr/local"),
        ):
            if not (prefix / "include" / "mgba").exists():
                continue
            lib_dir = next(
                (
                    d
                    for d in (
                        prefix / "lib" / "x86_64-linux-gnu",
                        prefix / "lib" / "aarch64-linux-gnu",
                        prefix / "lib64",
                        prefix / "lib",
                    )
                    if (d / "libmgba.so").exists()
                ),
                None,
            )
            if lib_dir is not None:
                cflags = [f"-I{prefix}/include"]
                ldflags = [f"-L{lib_dir}", f"-Wl,--disable-new-dtags,-rpath,{lib_dir}"]
                break
    if not MGBA_SOURCE.exists():
        raise RuntimeError(f"缺少 mGBA 驱动源码 {MGBA_SOURCE}")
    mgba.parent.mkdir(parents=True, exist_ok=True)
    # A second oracle may still be executing the current driver.
    with tempfile.TemporaryDirectory(prefix=".mgba-build-", dir=mgba.parent) as work:
        candidate = Path(work) / mgba.name
        cmd = [*shlex.split(compiler), str(MGBA_SOURCE), "-o", str(candidate),
               *cflags, *ldflags, "-lmgba"]
        print(f"[ensure_mgba] 编译 {mgba}：{' '.join(cmd)}", flush=True)
        try:
            proc = subprocess.run(cmd, cwd=str(ROOT), capture_output=True, text=True)
        except FileNotFoundError:
            raise RuntimeError(f"找不到 mGBA 驱动编译器：{' '.join(cmd)}") from None
        if proc.returncode == 0 and os.access(candidate, os.X_OK):
            candidate.replace(mgba)
        elif have:
            print(f"[ensure_mgba] 重编失败，继续用现有 {mgba}：\n{proc.stderr[-1500:]}", flush=True)
        else:
            raise RuntimeError(
                f"编译 headless mGBA 失败（{' '.join(cmd)}）。需要带 Lua 支持的 libmgba 开发库。"
                f"非系统路径可设置 MGBA_CFLAGS / MGBA_LDFLAGS。\n{proc.stderr[-1500:]}")
    return mgba

# Grid characters that block BFS pathing (from debug_map_snapshot).
NAV_BLOCKED = set("#lwa~")

# …but two of them are steps *when the walk ends on them*.  `w` (a standing
# warp: a staircase, a door pad) and `a` (an arrow warp: a mat that answers a
# held direction) are where the player leaves a room, so a hop whose GOAL is one
# of them is a real errand — while neither may ever be *crossed*, because
# stepping in triggers the ride (M1083: Pokemon Tower 2F's west pocket, whose
# only exit is the (4,10) staircase, made every `nav_to(<stair tile>)` report
# "no path" for a map that is walkable in the game).
WARP_GOAL_CHARS = set("wa")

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
            ["cargo", "build", "--profile", PROFILE, "--features", "debug-server",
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


class Replan(AssertionError):
    """The leg's plan no longer matches the field: the player is on a map (or
    a tile) the hop was written for somewhere else — a heal or a whiteout put
    them down away from it, or a warp the leg expected never fired. Like
    `Whiteout` it subclasses `AssertionError`, so a ladder with no case for it
    still fails exactly as before; a ladder that has one re-runs the leg from
    wherever the player actually is (M978)."""

    def __init__(self, where):
        super().__init__(f"plan stale: {where}")
        self.where = where


_MOVE_TYPE_BOOK = None
_SPECIES_TRAITS = None


def _move_type_book():
    """`{move: (type, power)}` from `assets/pokedex.json` — the driver's own
    copy of the table the ROM's battle reads."""
    global _MOVE_TYPE_BOOK
    if _MOVE_TYPE_BOOK is None:
        data = json.loads((ROOT / "assets" / "pokedex.json").read_text())
        _MOVE_TYPE_BOOK = {m["name"]: (m["move_type"], m["power"])
                           for m in data["moves"]}
    return _MOVE_TYPE_BOOK


def _species_traits():
    """`{species: (types, abilities)}` from `assets/pokedex.json`."""
    global _SPECIES_TRAITS
    if _SPECIES_TRAITS is None:
        data = json.loads((ROOT / "assets" / "pokedex.json").read_text())
        traits = {}
        for sp in data["species"]:
            types = set(sp.get("types") or [])
            abilities = {a for a in sp.get("abilities", []) if a != "NONE"}
            traits[sp["name"]] = (types, abilities)
        _SPECIES_TRAITS = traits
    return _SPECIES_TRAITS


def move_lands(move, foe, traits=None):
    """Whether `move` can **damage** a `foe` — the driver's own reading of the
    two rules that cost it a chain of wasted turns (M1086):

      * a GHOST is immune to NORMAL and FIGHTING
        (`assets/typechart.json`: `(TYPE_NORMAL, TYPE_GHOST) = 0` and the
        FIGHTING row's own zero), and
      * a FLYING foe — or one with **LEVITATE** (GASTLY, HAUNTER, GENGAR…) —
        is immune to GROUND, which the port applies through the ability, not
        the type chart.

    Status moves count as "cannot land": the driver only wants a slot that
    does something to the fight.  Anything else lands (the pick is not chasing
    super-effective hits, only the *zero* rows)."""
    kind, power = _move_type_book().get(move, ("TYPE_NORMAL", 0))
    if kind in ("TYPE_NORMAL", "TYPE_FIGHTING") and "TYPE_GHOST" in foe[0]:
        return False
    if kind == "TYPE_GHOST" and "TYPE_NORMAL" in foe[0]:
        return False
    if kind == "TYPE_GROUND" and ("TYPE_FLYING" in foe[0] or "LEVITATE" in foe[1]):
        return False
    if kind == "TYPE_ELECTRIC" and ("TYPE_GROUND" in foe[0] or "VOLT_ABSORB" in foe[1]):
        return False
    if kind == "TYPE_PSYCHIC" and "TYPE_DARK" in foe[0]:
        return False
    if kind == "TYPE_POISON" and "TYPE_STEEL" in foe[0]:
        return False
    return power > 0


_MOVE_PP_BOOK = None


def _move_pp_book():
    """`{move name: book PP}` from `assets/pokedex.json` (the same table the
    port's dex carries), loaded once."""
    global _MOVE_PP_BOOK
    if _MOVE_PP_BOOK is None:
        data = json.loads((ROOT / "assets" / "pokedex.json").read_text())
        _MOVE_PP_BOOK = {m["name"]: m["pp"] for m in data["moves"]}
    return _MOVE_PP_BOOK


def tile_ch(grid, pos):
    """The tile character a grid row holds at `pos` — diagnostics only."""
    x, y = pos
    try:
        return grid[y][x]
    except IndexError:
        return "?"


# Grid characters a *walking* plan may stand on and cross: ordinary floor, tall
# grass (encounters, not walls) and ice.  `w`/`a` are one-way rides, `l` is a
# ledge (jumped, never walked), `#` is solid and `~` is water.
NAV_PASSABLE = set(".gi")


def component_size(rows, start, passable=NAV_PASSABLE):
    """How many tiles are reachable from `start` on foot (4-way, `passable`).

    The driver uses this to tell a *pocket* from the map's main floor: an
    arrival tile can have both (the Tower's 2F staircase at (4,10) — the west
    pocket below it, the open floor above), and pressing off into the small
    one walls the player in (M1083)."""
    h = len(rows)
    w = len(rows[0]) if h else 0
    if not (0 <= start[0] < w and 0 <= start[1] < h):
        return 0
    if rows[start[1]][start[0]] not in passable:
        return 0
    seen = {start}
    stack = [start]
    while stack:
        x, y = stack.pop()
        for dx, dy in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            nx, ny = x + dx, y + dy
            if not (0 <= nx < w and 0 <= ny < h):
                continue
            if (nx, ny) in seen or rows[ny][nx] not in passable:
                continue
            seen.add((nx, ny))
            stack.append((nx, ny))
    return len(seen)


def required_party_input(g, battle, memo):
    """Answer the real faint replacement chooser; B cannot cancel this owner."""
    replacement = battle.get("replacement") or {}
    decision = replacement.get("decision") or {}
    if (replacement.get("player") and replacement.get("reason") == "UseNext"
            and replacement.get("phase") == "Decision"):
        # Wild battles ask whether to use the next mon before opening Party.
        # Its native chooser owns A after the caption has finished printing.
        if decision.get("phase") == "Input":
            g.tap("up" if decision.get("cursor") else "a", gap=1)
        else:
            g.step(4)
        return True, None
    rows = battle.get("party") or []
    history = (battle.get("substitute_state") or {}).get("history") or {}
    required = history.get("required_switch")
    required = required or (battle.get("hp") == 0 and rows and rows[0].get("hp") == 0)
    if battle.get("phase") != "switch" or not required:
        memo.clear()
        return False, None
    cursor = int(battle.get("switch_cursor") or 0)
    refused = memo.setdefault("refused", set())
    menu = battle.get("party_menu")
    if menu and menu.get("phase") not in (None, "Picking"):
        # Entry, accepted-member fade and battle reshow are not input pages.
        g.step(4)
        return True, None
    if menu and menu.get("refusal"):
        if memo.get("attempt") == cursor:
            refused.add(cursor)
            memo.pop("attempt", None)
        # Native party refusals own input until their printer has received a
        # fresh A/B at WAIT. Direction keys cannot dismiss this window; it may
        # also have been opened before this driver first observed the chooser.
        printer = ((menu.get("video") or {}).get("menus") or {}).get("printer") or {}
        if printer.get("waiting_new_ab"):
            g.tap("a", gap=1)
        else:
            g.step(4)
        return True, None
    if menu is None and battle.get("switch_msg") and memo.get("attempt") == cursor:
        refused.add(cursor)
        memo.pop("attempt", None)
    live = [i for i, row in enumerate(rows) if i > 0 and row.get("hp", 0) > 0 and i not in refused]
    require(live, "required replacement has no accepted live party row")
    target = max(live, key=lambda i: (rows[i]["hp"], -i))
    if menu and menu.get("summary") is not None:
        g.tap("b", gap=1)
        return True, None
    if menu and menu.get("action") is not None:
        # A on a member opens SEND OUT / SUMMARY / CANCEL. Directions now
        # move that submenu, not the party cursor; leave a wrong member first.
        if cursor != target:
            g.tap("b", gap=1)
            return True, None
        if menu["action"] != 0:
            g.tap("up", gap=1)
            return True, None
        memo["attempt"] = target
        g.tap("a", gap=1)
        return True, target
    if cursor != target:
        g.d.press("down")
        g.step(4)
        return True, None
    if menu and "action" in menu:
        g.tap("a", gap=1)  # open member actions; SEND OUT is a separate input
        return True, None
    memo["attempt"] = target
    g.tap("a", gap=1)
    return True, target


class Game:
    """One headless firered-app process driven over the debug server."""

    # Attempts at *starting* the port, not at the scenario: `DebugClient`
    # waits 15 s for the listener, and the listener is bound only after the
    # game and its assets are built (main.rs:586-615 builds, debug_srv.rs:538
    # binds) — a just-relinked binary's first exec, on a loaded machine, can
    # spend that window on a cold page cache and never answer. Four batteries
    # lost one scenario each to it (M970 cinnabar-gym-quiz-door, M972, M978,
    # M981), every one of them passing when run alone.
    START_ATTEMPTS = 3

    def __init__(self, port=None, save_path=None, trace=None, party=False, cwd=None,
                 automatic_repels=True, binary=None):
        if binary is None:
            ensure_binary()
        binary = Path(binary or BIN).resolve()
        # Navigation input policy only. Capacity checks may keep every item
        # in the bag and handle the ordinary encounters instead of spraying.
        self.automatic_repels = automatic_repels
        # The real native SAVE menu writes cwd/save.json. Keep process
        # isolation independent of ROOT, which also locates driver assets.
        self.cwd = Path(cwd).resolve() if cwd is not None else ROOT
        self.persistent = save_path is not None
        fixed_save = Path(save_path) if save_path else None
        for attempt in range(1, self.START_ATTEMPTS + 1):
            self.run_dir = new_run_dir("frlg-run-")
            self.log = open(self.run_dir / "game.log", "w")
            self.save_path = fixed_save if fixed_save is not None else self.run_dir / "play.json"
            if port is None:
                # A fresh ephemeral port per attempt: the pick is a
                # bind-then-close, so a neighbour can claim the port between
                # the close and the port's own bind — that start dies with
                # "debug server error" and never listens.
                s = socket.socket()
                s.bind(("127.0.0.1", 0))
                self.port = s.getsockname()[1]
                s.close()
            else:
                self.port = port
            # The load decision is the first attempt's alone: a retry after a
            # start that never got as far as writing a save must boot the same
            # fresh game the first attempt would have.
            load = self.persistent and self.save_path.exists()
            cmd = [str(binary), "--debug-port", str(self.port), "--save", str(self.save_path)]
            if load:
                # Continuation run: the save exists (fresh boots write it on
                # the first in-session save).
                cmd += ["--load", str(self.save_path)]
            if party:
                cmd += ["--party"]
            self.proc = subprocess.Popen(
                cmd, cwd=str(self.cwd), stdout=subprocess.DEVNULL, stderr=self.log)
            try:
                self.d = DebugClient(self.port)
                break
            except BaseException as error:
                note = self._reap_failed_start()
                # Transient only: a refused/hung connect is the start, never
                # the scenario — anything a scenario asserts happens after
                # this constructor returns, so no assertion is ever replayed.
                transient = isinstance(error, (ConnectionError, TimeoutError))
                if attempt == self.START_ATTEMPTS or not transient:
                    raise
                print(f"[frlg] {binary.name} never answered on port {self.port} "
                      f"({error!r}{note}) — starting it again, attempt "
                      f"{attempt + 1}/{self.START_ATTEMPTS}", file=sys.stderr,
                      flush=True)
        self._begin_session(trace)

    @classmethod
    def attach(cls, port, trace=None):
        """Attach a new controller to an existing command-driven game.

        This neither loads a SAVE nor starts, advances or owns the game process.
        Close only releases this controller's socket and trace.
        """
        self = cls.__new__(cls)
        self.port = port
        self.proc = self.log = self.run_dir = self.save_path = None
        self.d = DebugClient(port)
        self._begin_session(trace)
        return self

    def _begin_session(self, trace):
        self.frame0 = time.monotonic()
        # Battles actually fought through this session (M588: the playthrough
        # report carries the count).
        self.battles = 0
        # Whiteouts this session, read from the game's own counter (M589):
        # the one signal that says "that jump was a fainted party".
        self.whiteouts = 0
        self._whiteout_base = 0
        self.last_whiteout = None
        self.traced = trace.open("w") if trace else None
        self._trace_commands()
        self._grids = {}

    def _trace_commands(self):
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

    def _reap_failed_start(self):
        """Tear one un-answered start down and hand back what its stderr said
        (the tail, so a *real* boot failure — an unknown map, a bad save — is
        still diagnosable once the run directory is dropped)."""
        died = self.proc.poll()
        self.proc.terminate()
        try:
            self.proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            self.proc.kill()
        self.log.close()
        note = ""
        try:
            lines = (self.run_dir / "game.log").read_text(errors="replace").splitlines()
            if lines:
                note = "; last output: " + " | ".join(lines[-2:])[:300]
        except OSError:
            pass
        shutil.rmtree(self.run_dir, ignore_errors=True)
        if died is not None:
            note = f"; it had already exited ({died})" + note
        return note

    # ── protocol helpers ────────────────────────────────────────────
    def cmd(self, **kw):
        r = self.d.cmd(**kw)
        require(r.get("ok"), f"protocol error {kw}: {r}")
        return r.get("data")

    def _sync_whiteout(self, s):
        count = s.get("whiteouts")
        if not isinstance(count, int):
            return
        count += getattr(self, "_whiteout_base", 0)
        if count > self.whiteouts:
            self.whiteouts = count
            self.last_whiteout = (s["map"], s["x"], s["y"])

    def st(self):
        s = self.cmd(cmd="get_state")
        self._sync_whiteout(s)
        if s.get("whiteout") or s.get("whiteout_pending") or s.get("whiteout_blackout"):
            # `CB2_WhiteOut`'s black hold (M712), the wake-up scene (M705/M706)
            # or the field-poison chain that runs *before* the warp (M710) —
            # all three hold the field and have to be waited through.
            self.settle_whiteout()
            # The counter itself bumps as `do_whiteout` runs — which the settle
            # above just waited through — so it has to be re-read: a caller
            # that takes its mark from this reading would otherwise blame the
            # next walk for a faint that was already over.
            s = self.cmd(cmd="get_state")
            self._sync_whiteout(s)
        return s

    def settle_whiteout(self, budget=300):
        """Let the wake-up scene finish. `Task_RushInjuredPokemonToCenter`
        prints without speed-up, waits for the paragraph acknowledgement, then the
        healer's own script pages through its boxes on A presses (M706) —
        MOM's is seven pages long — and the heal inside it (fade + fanfare +
        `HealPlayerParty`) runs on its own clock. The same presses a player
        gives it.

        The player wakes *on the centre's own counter tile*, though, so an
        A press there also starts the nurse's normal ask
        (`gText_WouldYouLikeToRestYourPkmn`): the wake-up already healed the
        party, so that ask is answered **NO** (B) — answering it yes re-locks
        the field for another heal, and a walker would never leave."""
        for _ in range(budget):
            # Raw read: `st()` would see the same whiteout and re-enter here.
            s = self.cmd(cmd="get_state")
            if s.get("whiteout") or s.get("whiteout_pending") or s.get("whiteout_blackout"):
                # Field-poison faint/messages precede CB2_WhiteOut. The
                # pending flag remains set while these boxes await input.
                recovery = (s.get("whiteout") or {}).get("printer") or {}
                if recovery.get("waiting_new_ab"):
                    self.tap("b")
                elif s.get("whiteout_pending") and s.get("dlg"):
                    self.tap("a")
                else:
                    self.step(8)
                continue
            if s.get("mchoice"):
                # The nurse's own ask at the counter tile: NO (see above).
                self.tap("b")
                continue
            if s.get("mode") == "dialog":
                self.tap("a")
                continue
            if s.get("script"):
                self.step(16)
                continue
            break

    def whiteout_since(self, mark):
        """Whether a whiteout happened after `mark` (a `Game.whiteouts`
        reading): the walks check it so a faint mid-hop is not mistaken for a
        wrong turn."""
        return self.whiteouts > mark

    def settle_scene(self, budget=40):
        """Page a map scene's boxes out until the field has been quiet for a
        few checks. The lab's `ChooseStarterScene` is an OnFrame script that
        re-arms between its boxes and its `delay`s
        (data/maps/PalletTown_ProfessorOaksLab/scripts.inc:200-232), so neither
        `script_idle` nor `control_ready` alone can tell "between two boxes"
        from "the scene is over" — a player just leans on A until it is."""
        quiet = 0
        for _ in range(budget):
            if self.st().get("mode") == "dialog":
                self.interact()
                quiet = 0
            else:
                self.step(6)
                quiet += 1
                if quiet >= 3:
                    break
        self.wait("control_ready", 300, must=False)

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

    # ── battle menus (M590) ─────────────────────────────────────────
    #
    # `battle_loop` mashes A, which is FIGHT + the first move and nothing
    # else. A player also opens the bag (throw a ball, use a potion) and the
    # party screen (switch); these walk those menus with the cursor state the
    # debug protocol now carries (`battle.cursor` / `battle.bag`).

    def battle_state(self):
        return self.st().get("battle") or {}

    def battle_menu_to(self, idx, tries=90):
        """Walk the action menu onto `idx` (0 FIGHT, 1 BAG, 2 POKéMON, 3 RUN).

        The menu is the ROM's 2x2 grid with a two-bit cursor — bit 0 the
        column, bit 1 the row — and UP/LEFT are refused where their bit is
        already clear, so each axis is stepped only where it has to change
        (`HandleInputChooseAction`, battle_controller_player.c:246-285)."""
        replacement_memo = {}
        for _ in range(tries):
            b = self.battle_state()
            if not b:
                raise AssertionError("no battle to walk the action menu in")
            handled, _ = required_party_input(self, b, replacement_memo)
            if handled:
                continue
            if b.get("phase") != "menu":
                if b.get("phase") == "bag":
                    # The bag is a page of its own and A drives *it* (it would
                    # drink the row under the cursor): B is the way back to the
                    # action menu (`BattleBagAction::Close`). Without this, a
                    # bag left open by a failed ball or a refused item parks
                    # every later A press inside it (M591's JIGGLYPUFF catch).
                    self.d.press("b")
                    self.step(6)
                    continue
                self.tap("a")            # intro pages / a resolving turn
                continue
            cur = b.get("cursor", 0)
            if cur == idx:
                return
            if (cur & 2) != (idx & 2):
                self.d.press("down" if (idx & 2) else "up")
            elif (cur & 1) != (idx & 1):
                self.d.press("right" if (idx & 1) else "left")
            self.step(4)
        raise AssertionError(f"the battle menu never reached cursor {idx}")

    def battle_action(self, action, tries=90):
        """Walk the action menu to FIGHT / BAG / POKEMON / RUN and press A."""
        idx = {"FIGHT": 0, "BAG": 1, "POKEMON": 2, "RUN": 3}[action]
        self.battle_menu_to(idx, tries)
        self.tap("a")

    def steer_level_up_learning(self, state):
        """Choose a real forget-menu row without losing the only attack.

        Battle drivers normally confirm text with A; on the level-up summary
        that would overwrite row zero. Prefer a known status move and preserve
        HM moves. Unknown books are declined through B rather than guessed.
        """
        menu = state.get("menu") or {}
        selection = menu.get("move_select") or {}
        if menu.get("state") != "summary" or selection.get("purpose") != "Learn":
            return False
        party = state.get("party") or []
        target = int(selection["target"])
        moves = party[target].get("moves", []) if target < len(party) else []
        book = _move_type_book()
        hms = {"CUT", "FLY", "SURF", "STRENGTH", "FLASH", "ROCK_SMASH", "WATERFALL", "DIVE"}
        attacks = [i for i, move in enumerate(moves) if move in book and book[move][1] > 0]
        eligible = [i for i, move in enumerate(moves) if move in book and move not in hms
                    and not (len(attacks) == 1 and i == attacks[0])]
        row = next((i for i in eligible if book[moves[i]][1] == 0),
                   next(iter(eligible), None))
        if row is None:
            self.tap("b")
        elif int(menu.get("summary_cursor") or 0) != row:
            self.d.press("down")
            self.step(4)
        else:
            self.tap("a")
        return True

    def steer_to_landing_move(self, b, s, unavailable=()):
        """Walk the move menu to the first slot that can actually land on the
        foe, once per menu.  The loop's own habit is A on FIGHT, A on move 1 —
        and the catch tour's lead carries SCRATCH (NORMAL) first, so every
        Tower battle was a turn spent on "It doesn't affect…" until STRUGGLE's
        recoil ended it (M1086; METAL_CLAW, slot 4, would have landed all
        along).  Returns True when it moved the cursor (so the loop re-reads
        the menu instead of pressing A blind)."""
        foe = str(b.get("foe") or "")
        traits = _species_traits().get(foe)
        if traits is None:
            return False
        if "moves" in b:
            moves = b.get("moves") or []
            pp = b.get("pp") or []
        else:
            # Older binaries only expose battle-party identity. Never use
            # the field lead's book for a different switched-in battler.
            active = (b.get("party") or [{}])[0]
            party = s.get("party") or []
            candidates = [p for p in party if p.get("sp") == active.get("sp")
                          and p.get("max") == active.get("max")]
            if len(candidates) != 1:
                return False
            moves = candidates[0].get("moves") or []
            pp = candidates[0].get("pp") or []
        count = max(1, int(b.get("move_count") or len(moves)))
        available = lambda i: (i < count and i not in unavailable
                               and (i >= len(pp) or pp[i] > 0))
        landing = next((i for i, m in enumerate(moves)
                        if available(i) and move_lands(m, traits)), None)
        if landing is None:
            # A legal status turn can expire Disable or use remaining PP when
            # every damaging move is dry. Never keep confirming a refused slot.
            landing = next((i for i in range(len(moves)) if available(i)), None)
        if landing is None:
            return False
        cursor = int(b.get("move_cursor") or 0)
        if landing >= count or cursor == landing:
            return False
        self.battle_move_to(landing, count)
        if getattr(self, "_landing_note", None) != (foe, landing):
            self._landing_note = (foe, landing)
            print(f"  [move] {foe}: slot 1 cannot land — taking slot "
                  f"{landing + 1} ({moves[landing]})", flush=True)
        return True

    def battle_move_to(self, idx, moves_n=None, tries=90):
        """Walk the move list's two-bit cursor onto `idx` (bit 0 the column,
        bit 1 the row). UP/LEFT are refused where their bit is already clear
        and DOWN/RIGHT are count-checked against the moveset
        (`HandleInputChooseMove`, battle_controller_player.c:511-564), so a
        refused DOWN is routed through the column first: with three moves,
        DOWN from the top-right slot is refused, but LEFT then DOWN reaches
        the bottom-left one."""
        if moves_n is None:
            # The battle's own count is the truth: a switch-in mid-battle may
            # have a shorter moveset than the party row shows (M698).
            b = self.battle_state()
            if isinstance(b.get("move_count"), int):
                moves_n = max(1, b["move_count"])
            else:
                moves_n = len(self.st()["party"][0]["moves"])
        for _ in range(tries):
            b = self.battle_state()
            if not b:
                raise AssertionError("no battle to walk the move list in")
            if b.get("phase") != "moves":
                self.tap("a")
                continue
            # A rejected zero-PP selection owns a native message page while
            # the phase still reads "moves". Directions cannot move its
            # cursor until the player dismisses that page with A.
            if ("There's no PP left" in (b.get("msg") or "")
                    or "is disabled!" in (b.get("msg") or "")):
                self.tap("a")
                continue
            cur = b.get("move_cursor", 0)
            if cur == idx:
                return
            if (cur & 2) != (idx & 2):
                if not (idx & 2):
                    self.d.press("up")
                elif (cur ^ 2) < moves_n:
                    self.d.press("down")
                else:
                    # The row below the cursor is short (the column bit is
                    # set here): straighten the column out first.
                    self.d.press("left")
            elif (cur & 1) != (idx & 1):
                self.d.press("right" if (idx & 1) else "left")
            self.step(4)
        b = self.battle_state()
        raise AssertionError(
            f"the move list never reached slot {idx} "
            f"(cursor {b.get('move_cursor')}, count {b.get('move_count')}, "
            f"phase {b.get('phase')})"
        )

    def switch_in(self, slot, tries=120):
        """POKéMON -> party slot `slot` -> A: send that mon in. A switch
        spends the turn (the foe strikes the newcomer once) — what a player
        pays to bring the right body into the matchup (M592's rival ambush:
        the fire lead steps aside for the EKANS against SQUIRTLE).

        A refused row leaves the party screen **up** with its own line
        (`TrySwitchInPokemon`'s "… has no energy left to battle!" / "… is
        already in battle!" / "…'s … prevents switching!"), so mashing A there
        spins forever: M1079's m29 ladder parked on `switch_cursor: 2` with the
        phase never leaving `switch` and died on "the switch never resolved".
        A player reads that line and picks another mon, so the walk does the
        same — the refusal (`switch_msg`, the debug state's own field) sends
        the cursor on to the next live row, and only a screen that refuses
        *every* row fails. The `slot` argument is the row the caller wants
        **first**; the return value is the row that actually went in."""
        require(slot > 0, "slot 0 is already in battle")
        party = self.battle_state().get("party") or []
        require(slot < len(party) and party[slot]["hp"] > 0,
                f"slot {slot} has no energy left to battle")
        self.battle_action("POKEMON")
        refused: set[int] = set()
        want = slot
        for _ in range(tries):
            b = self.battle_state()
            if not b:
                raise AssertionError(f"no battle to switch in slot {slot}")
            if b.get("phase") != "switch":
                self.tap("a")            # intro pages / a resolving turn
                continue
            cur = b.get("switch_cursor", 0)
            if cur != want:
                # DOWN walks 0 -> 1 -> … -> CANCEL -> 0 (`switch_cursor`).
                self.d.press("down")
                self.step(4)
                continue
            self.tap("a")
            for _ in range(tries):
                b = self.battle_state()
                if not b or b.get("phase") == "menu":
                    return cur
                line = (b.get("switch_msg") or "").strip()
                if line:
                    # the row was turned down — the screen is still up, so the
                    # next live row is the answer (the caller's slot first)
                    refused.add(cur)
                    print(f"  [battle] the party row {cur} was refused "
                          f"({line.splitlines()[0]})", flush=True)
                    nxt = next((r for r in range(1, len(party))
                                if r not in refused and r != cur
                                and party[r]["hp"] > 0
                                and f"{party[r].get('sp')}" not in line), None)
                    if nxt is None:
                        raise AssertionError(
                            f"every party row was refused ({sorted(refused)}); "
                            f"the last line was {line!r}")
                    want = nxt
                    break
                self.tap("a")
            else:
                raise AssertionError(
                    f"the switch never resolved (row {cur}, "
                    f"phase {(self.battle_state() or {}).get('phase')})")
            continue
        raise AssertionError(f"the party screen never reached slot {slot}")

    def revive_in_battle(self, item="REVIVE", tries=300, slot=None):
        """Select a fainted member through the actual battle medicine chooser.

        Explicit slots use the battle party's current order. With no slot,
        this automation chooses the first fainted backup using read-only
        observations; the game itself never chooses a target automatically.
        """
        battle = self.battle_state()
        require(battle, f"no battle to use {item} in")
        if slot is None:
            slot = next((i for i, mon in enumerate(battle.get("party") or [])
                         if i > 0 and mon.get("hp", 0) == 0), None)
            if slot is None:
                return ""
        self.use_item_in_battle(item, slot=slot, tries=tries)
        return self.last_battle_item_message

    def party_lead(self, slot, tries=120):
        """Make party[`slot`] the lead: START -> POKéMON -> that row -> A ->
        SWITCH -> back to the top row -> A. The field party menu's own states
        drive it (`menu.state`: "root" -> "party" -> "other" is the mon's
        action list) and the result is checked on the party list itself, so a
        miss is an assertion, not a silent no-op.

        A mon that joins the party after the starter (a catch) sits at the
        back; leading with it is how the exp and the matchup go to it."""
        require(slot > 0, "slot 0 is already the lead")
        party = self.st()["party"]
        require(slot < len(party), f"no party slot {slot}")
        want = party[slot]["sp"]
        grabbed = False
        for _ in range(tries):
            st = self.st()
            menu = st.get("menu") or {}
            state = menu.get("state")
            if menu.get("entry") or menu.get("locked"):
                self.step(4)
                continue
            if state is None:
                if st["mode"] == "overworld":
                    self.tap("start")
                    self.step(8)
                    continue
                if st["mode"] == "dialog":
                    self.interact()
                    continue
                raise AssertionError(
                    f"the start menu never opened: mode {st['mode']} at {self.pos()}")
            if state == "root":
                self.menu_action_to("POKéMON")
                self.tap("a")
                self.step(6)
                continue
            if state == "dex":
                # A new species' own Pokédex page (M818) can still be up from
                # a catch: back out of it first.
                self.d.press("b")
                self.step(6)
                continue
            if state == "other":          # the mon's action list
                # Rows: SUMMARY, the mon's *field moves* in slot order,
                # SWITCH, ITEM, CANCEL (`SetPartyMonFieldSelectionActions`;
                # the twelve are firered-data's FIELD_MOVES — SWEET_SCENT
                # counts, and a caught ODDISH carries one). The row is
                # computed from the mon's own moves, so SWITCH is where it
                # should be instead of a fixed "second row".
                mon = next((m for m in st["party"] if m["sp"] == want), None)
                fields = sum(1 for m in (mon or {}).get("moves", [])
                             if m in FIELD_MOVES)
                target = 1 + fields
                cursor = menu.get("sub_cursor", 0)
                if cursor != target:
                    self.tap("up" if cursor > target else "down", gap=1)
                    continue
                self.tap("a")
                self.step(6)
                grabbed = True            # the mon is held for the move
                continue
            if state == "party":
                cur = next((i for i, m in enumerate(st["party"]) if m["sp"] == want), None)
                if cur == 0:
                    for _ in range(8):    # done: back out to the field
                        if self.st()["mode"] == "overworld":
                            return self.st()
                        self.d.press("b")
                        self.step(6)
                    raise AssertionError("the party page did not close")
                target = 0 if grabbed else slot
                cursor = menu.get("party_cursor", 0)
                if cursor != target:
                    self.tap("up" if cursor > target else "down", gap=1)
                    continue
                self.tap("a")
                self.step(6)
                continue
            # a page we did not ask for (the summary): back out
            self.d.press("b")
            self.step(6)
        raise AssertionError(f"{want} never became the lead: {self.st()['party']}")

    def take_held_item(self, slot=0, tries=1200):
        """Use PARTY -> ITEM -> TAKE and wait for its native receipt/return.

        Mail has a separate mailbox transaction and is intentionally excluded.
        The Bag and held slot are observed; only normal buttons mutate them.
        """
        before = self.st()
        require(before["mode"] == "overworld" and not before.get("locked")
                and not before.get("menu"), "take an item from the unlocked field")
        require(0 <= slot < len(before["party"]), "choose an existing party member")
        member = before["party"][slot]
        item = member.get("item")
        require(item and not item.endswith("_MAIL") and not member.get("is_egg"),
                "choose a non-egg member holding an ordinary item")
        count = self.bag_count(item)
        self.tap("start")
        self.menu_action_to("POKéMON")
        self.tap("a")
        for _ in range(tries):
            menu = self.st().get("menu") or {}
            if menu.get("entry") or menu.get("locked") or menu.get("fade_y"):
                self.step(4)
            elif menu.get("state") == "party":
                self.menu_cursor_to("party_cursor", slot)
                self.tap("a")
            elif menu.get("state") == "other":
                # SUMMARY, field moves, SWITCH, ITEM. ITEM opens the original
                # GIVE / TAKE / CANCEL selection at row zero.
                fields = sum(move in FIELD_MOVES for move in member["moves"])
                self.menu_cursor_to("sub_cursor", 2 + fields)
                self.tap("a")
                self.tap("down")
                self.tap("a")
                host = self.st().get("party_item_native") or {}
                require(host.get("taking") and host.get("mon") == slot
                        and host.get("item") == item, "the native TAKE receipt must own this item")
                break
            else:
                raise AssertionError(f"unexpected party TAKE screen: {menu}")
        else:
            raise AssertionError("the party ITEM action did not open")
        for _ in range(tries):
            state = self.st()
            host = state.get("party_item_native")
            menu = state.get("menu") or {}
            if host:
                if (host.get("message") or {}).get("waiting_new_ab"):
                    self.tap("a", gap=1)
                else:
                    self.step(4)
            elif menu:
                if menu.get("entry") or menu.get("locked") or menu.get("fade_y"):
                    self.step(4)
                else:
                    self.tap("b")
            elif state["mode"] == "overworld" and not state.get("locked"):
                expected = [dict(mon) for mon in before["party"]]
                expected[slot]["item"] = None
                require(state["party"] == expected, "TAKE must only clear the selected held item")
                require(self.bag_count(item) == count + 1, "TAKE must add exactly one item to the bag")
                return state
            else:
                self.step(4)
        raise AssertionError("the native TAKE receipt did not return to the field")

    def clear_evolution(self, tries=400):
        """The evolution cutscene owns the field until it runs out: from M864
        it plays the ROM's own `EVOSTATE_*` chain (the intro page, the two
        cries, the moving background with its sparkle tasks, the silhouette
        cycle, the flash and the closing page), a good deal longer than the
        two-page stand-in it replaced, and its closing page waits for a press.
        A player taps A until the field is back; B would stop a level-up one."""
        for _ in range(tries):
            state = self.st()
            if state["mode"] != "evolution":
                return True
            if not self.steer_level_up_learning(state):
                self.tap("a")
        return self.st()["mode"] != "evolution"

    def bag_use(self, item, tries=140):
        """The battle bag is open: switch to the item's pocket tab, walk the
        cursor onto its row and pick USE (its only A-menu row in battle)."""
        target = pocket_of(item)
        for _ in range(tries):
            b = self.battle_state()
            bag = b.get("bag")
            if not bag:
                raise AssertionError("the battle bag is not open")
            if bag["pocket"] != target:
                self.d.press("right")
                self.step(4)
                continue
            rows = bag["rows"]
            if item not in rows:
                raise AssertionError(
                    f"{item} is not in {bag['pocket_name']}: {rows}")
            row = rows.index(item)
            if bag["cursor"] != row:
                self.d.press("down" if row > bag["cursor"] else "up")
                self.step(4)
                continue
            menu = bag.get("menu")
            if menu is None:
                self.tap("a")            # open the USE menu
                continue
            if menu["rows"][menu["cursor"]] != "USE":
                self.d.press("down")
                self.step(4)
                continue
            self.tap("a")                # USE
            return
        raise AssertionError(f"never used {item} from the battle bag")

    def _advance_capture_page(self, battle):
        """Drive capture pages only when their current input owner is ready."""
        printer = battle.get("printer") or {}
        if battle.get("phase") == "nickname_ask":
            # The phase changes before string 269 reaches EOS. Earlier keys
            # belong to the printer, not the YES/NO chooser.
            if printer.get("string_id") == 269 and printer.get("input_ready"):
                self.tap("down", gap=1)
                self.tap("a", gap=1)
            else:
                self.step(1)
        elif printer:
            if printer.get("waiting_new_ab"):
                self.tap("a")
            else:
                # Preserve the old tap cadence while letting animation and
                # printing advance without sending an unowned A press.
                self.step(1 + TAP_GAP)
        else:
            # The embedded registration page has no battle text printer.
            self.tap("a")

    def catch_mon(self, ball="POKE_BALL", tries=700, balls=6, weaken=True,
                  heal_item=None, hp_floor=0.5):
        """Throw `ball` at the wild foe until it lands: BAG -> ball -> USE,
        letting each throw resolve. Returns "caught", "broke" (the balls ran
        out) or "ended" (the encounter finished some other way — the round
        killed it, or the foe ran). An empty pocket answers "broke" before the
        first throw: a player with no balls stops throwing. The first throw
        goes at the foe as it stands: at these levels one FIGHT round ends the
        encounter outright, so softening first would throw the chance away.
        Only a foe that shrugs a ball off gets softened (`weaken`), and only
        while it is still above a third of its bar. With `heal_item`, assess
        the live active mon before every throw, after intro/replacement input
        has finished. Return "unsafe" if medicine cannot improve its HP; the
        caller can flee without spending the rest of the ball budget."""
        caught0 = self.st()["dex"][1]
        replacement_memo = {}
        for throw in range(balls):
            if self.bag_count(ball) == 0:
                # The pocket is dry: "the balls ran out" is this call's own
                # "broke" answer, not a `bag_use` assertion (`POKE_BALL is not
                # in the bag page: []` took M1009's m11 down). The caller
                # decides what a player does next — walk to the mart and buy
                # more (M1010's `catch_partner(restock=…)`).
                return "caught" if self.st()["dex"][1] > caught0 else "broke"
            if not self.battle_state():
                if not self.in_battle_chain():
                    # the encounter is over for another reason
                    return "ended"
                # the walk stopped on the sight/encounter, not the battle: the
                # intro is still rolling, so let it finish first
                self.wait("battle", 600, must=False)
                b = self.battle_state()
                if not b:
                    return "ended"
                if b.get("trainer"):
                    # a trainer sight is not a catch: that battle is fought
                    raise AssertionError(
                        f"catch_mon on a trainer battle: {b['trainer']}")
            if weaken and throw > 0:
                for _ in range(6):
                    b = self.battle_state()
                    if not b or b.get("foe_hp", 1) * 3 <= b.get("foe_max", 1):
                        break
                    self.tap("a")
                    self.step(24)
                if self.st()["dex"][1] > caught0:
                    break
                if not self.battle_state():
                    return "ended"     # the round finished it off
            if heal_item:
                self.battle_menu_to(0)
                active = self.battle_state() or {}
                hp, mx = active.get("hp"), active.get("max")
                if hp is not None and mx and 0 < hp < mx * hp_floor:
                    if not self.bag_count(heal_item):
                        return "unsafe"
                    restored = self.use_item_in_battle(heal_item)
                    if not self.battle_state():
                        return "ended"
                    self.battle_menu_to(0)
                    after = self.battle_state() or {}
                    if restored <= 0 or after.get("hp", 0) <= hp:
                        return "unsafe"
            self.battle_action("BAG")
            self.bag_use(ball)
            for _ in range(tries):
                st = self.st()
                b = st.get("battle") or {}
                handled, _ = required_party_input(self, b, replacement_memo)
                if handled:
                    continue
                if st["dex"][1] > caught0 or b.get("phase") == "nickname_ask":
                    # A previously owned species skips dex registration. Both
                    # catches reach the nickname question before the party/PC
                    # handoff. Finish that same callback chain in either case.
                    for _ in range(600):
                        b2 = self.battle_state()
                        if not b2:
                            break
                        self._advance_capture_page(b2)
                    else:
                        raise AssertionError("capture pages did not return to the field")
                    self.wait("control_ready", 900, must=False)
                    return "caught"
                if not b:
                    return "ended"
                if b.get("phase") == "menu":
                    break                 # it broke free: try the next ball
                self._advance_capture_page(b)
            else:
                raise AssertionError("capture attempt did not resolve before its input budget")
        return "caught" if self.st()["dex"][1] > caught0 else "broke"

    def use_item_in_battle(self, item="POTION", slot=0, tries=200):
        """Use medicine through BAG -> USE -> the actual chosen party member.

        Slots address the battle party's current order. Wait for the owned
        HP animation and read its real result before acknowledging the page;
        a completed use spends the turn and may be followed by enemy damage.
        Returns recovered HP, or zero for a successful status-only medicine.
        """
        b0 = self.battle_state()
        require(b0, f"no battle to use {item} in")
        require(isinstance(slot, int) and 0 <= slot < min(6, len(b0.get("party") or [])),
                f"invalid battle medicine target {slot}")
        self.last_battle_item_message = ""
        n0 = self.bag_count(item)
        # A refused item leaves its own line in the box (`use_item`'s
        # "It won't have any effect.") and the port does not clear it until the
        # battle's next action — so a *stale* line must not be read as this
        # item's refusal (M1061: a refused REVIVE made the next potion look
        # refused and took the fight down with it).
        msg0 = " ".join((b0.get("msg") or "").split())
        heal = 0
        used = False
        self.battle_action("BAG")
        self.bag_use(item)
        for _ in range(tries):
            b = self.battle_state()
            if not b or b.get("phase") in ("menu", "switch"):
                # The enemy's reply may faint the active member. The real
                # replacement chooser owns input from this point onward.
                break
            target = b.get("item_target")
            if target and not target.get("line") and target.get("hp") is None:
                require(not target.get("move_choice"), "medicine unexpectedly opened move selection")
                cursor = target["cursor"]
                if cursor != slot:
                    self.tap("up" if cursor > slot else "down", gap=1)
                else:
                    self.tap("a", gap=1)
                continue
            msg = (target or {}).get("line") or b.get("msg", "")
            # the line wraps in the port's own text ("…was restored\nby 20
            # point(s)"), so match on the flattened string
            flat = " ".join(msg.split())
            if target and target.get("used"):
                used = True
                self.last_battle_item_message = flat
            if "restored by" in flat:
                tail = flat.split("restored by", 1)[1].split()
                heal = max(heal, int(tail[0]) if tail and tail[0].isdigit() else 1)
                self.last_battle_item_message = flat
            if (target or b.get("bag")) and "won't have any" in msg and flat != msg0:
                raise AssertionError(f"{item} refused: {msg}")
            if not used and self.bag_count(item) < n0:
                # spent, effect in flight: let the crawl land under its own
                # clock (a press now would swallow the line — see the
                # docstring)
                self.step(8)
                continue
            self.tap("a")                 # "used POTION!" pages
        # The action menu keeps its cursor where the bag left it (the ROM's
        # own behaviour: `BAG` stays highlighted), so a mash-A loop after a
        # potion would open the bag again and drink another one forever
        # (M590's Mt Moon stall: PIDGEY spent all three potions in a row).
        # Walking the grid back to FIGHT is UP (when the row bit is set) then
        # LEFT — a repeated UP would be refused on the top row, which is
        # exactly where BAG sits.
        for _ in range(12):
            b = self.battle_state()
            if (not b or b.get("phase") == "switch"
                    or (b.get("phase") == "menu" and not b.get("cursor"))):
                break
            if b.get("phase") != "menu":
                self.tap("a")
                continue
            cur = b.get("cursor", 0)
            self.d.press("up" if (cur & 2) else "left")
            self.step(4)
        require(self.bag_count(item) < n0, f"{item} was not consumed")
        require(used,
                f"{item} gained nothing: {(self.battle_state() or b0).get('msg')}")
        return heal

    def pp_left(self, mon=0):
        """The PP `mon`'s moves have left, summed — the endurance a long catch
        tour runs out of (M1084: the lead's four moves are the whole budget;
        the bag carries no PP item and the marts sell none, so a POKéMON
        CENTER is the only refill)."""
        party = self.st().get("party") or []
        if mon >= len(party):
            return 0
        return sum(party[mon].get("pp") or [])

    def pp_frac(self, mon=0):
        """`pp_left` over the same moves' book PP (`assets/pokedex.json`), so a
        policy can ask "is the lead still good for a long chain?"."""
        party = self.st().get("party") or []
        if mon >= len(party):
            return 0.0
        row = party[mon]
        book = _move_pp_book()
        total = sum(book.get(name, 0) for name in row.get("moves") or [])
        if total <= 0:
            return 0.0
        return sum(row.get("pp") or []) / total

    def bag_count(self, item):
        """How many of `item` the bag holds (the state rows read "ITEMxN")."""
        for row in self.st()["bag"]:
            name, _, n = row.rpartition("x")
            if name == item:
                return int(n)
        return 0

    def shop_select(self, sell=False, tries=400):
        """Choose BUY/SELL through the clerk's three-row entry using keys."""
        target = 1 if sell else 0
        for _ in range(tries):
            shop = self.st().get("shop")
            require(shop is not None, "no shop is open")
            phase = shop.get("phase")
            if phase == "Entry":
                row = shop["entry_cursor"]
                self.tap("a" if row == target else "down" if row < target else "up")
            elif phase == "List":
                if shop["sell"] == sell:
                    if not sell and not shop.get("buy_ready", True):
                        self.step(3)
                        continue
                    if sell and not (shop.get("inventory") or {}).get("ready"):
                        self.step(3)
                        continue
                    return
                require(not shop.get("prompt") and not shop.get("await_ack"),
                        "finish the current transaction before changing shop menus")
                self.tap("b")
            else:
                self.step(3)  # return printer or callback transition owns input
        raise AssertionError("shop callback did not reach the requested list")

    def shop_close(self, tries=1200):
        """Leave through the list, field fade, clerk menu and goodbye text.

        The return-to-field callback can outlast a few B presses. Wait while
        it owns input; A is only for an existing receipt or field dialogue,
        never for confirming a pending purchase.
        """
        for _ in range(tries):
            state = self.st()
            shop = state.get("shop")
            if shop:
                phase = shop.get("phase")
                if shop.get("await_ack"):
                    self.tap("a")
                elif shop.get("buy_text") or shop.get("sell_text"):
                    printer = (shop.get("buy_printer") if shop.get("buy_text")
                               else shop.get("sell_printer")) or {}
                    if printer.get("waiting_new_ab"):
                        self.tap("b")
                    else:
                        self.step(3)
                elif phase == "Entry":
                    self.tap("b")
                elif phase == "List":
                    ready = ((shop.get("inventory") or {}).get("ready")
                             if shop.get("sell") else shop.get("buy_ready", True))
                    if ready:
                        self.tap("b")
                    else:
                        self.step(3)
                else:
                    self.step(3)
            elif state["mode"] == "dialog":
                self.interact()
            elif (state["mode"] == "overworld" and not state.get("locked")
                  and not state.get("script")):
                return state
            else:
                self.step(3)
        raise AssertionError(f"shop did not return control: {self.st().get('shop')}")

    def shop_buy(self, item, qty=1, tries=1200):
        """Buy from the open mart list: walk onto `item`'s row, A (how
        many), walk the amount to `qty`, A (the "…Okay?" row), A (buy, the
        clerk prints the receipt) and A past it. A refusal (not enough
        money) raises. Returns the number the bag gained."""
        self.shop_select(sell=False)
        have0, money0 = self.bag_count(item), self.st()["money"]
        for _ in range(tries):
            shop = self.st().get("shop") or {}
            if shop.get("buy_text"):
                require(shop["buy_text"] != "Refusal", f"the clerk refused: {shop.get('message')!r}")
                self.step(3)  # printer callback owns input and the pending debit
                continue
            prompt = shop.get("prompt")
            if shop.get("await_ack"):
                self.tap("a")             # the receipt
                continue
            if self.bag_count(item) - have0 >= qty:
                break                     # the purchase went through
            if prompt is not None:
                if prompt["confirm"]:
                    self.tap("a")         # YES (the first row) buys it
                    continue
                if prompt["qty"] == qty:
                    self.tap("a")         # lock the amount: "…Okay?"
                    continue
                # UP steps the amount up, DOWN down; both wrap (1 - 1 is the
                # ceiling, max + 1 is 1: `adjust_quantity`).
                self.d.press("up" if prompt["qty"] < qty else "down")
                self.step(4)
                continue
            stock = shop.get("stock")
            if stock is None:
                raise AssertionError("no shop is open")
            if "enough" in shop.get("message", ""):
                raise AssertionError(f"the clerk refused: {shop['message']!r}")
            if item not in stock:
                raise AssertionError(f"{item} is not sold here: {stock}")
            if not shop.get("buy_ready", True):
                self.step(1)
                continue
            row = stock.index(item)
            if shop["cursor"] != row:
                self.d.press("down" if row > shop["cursor"] else "up")
                self.step(4)
                continue
            self.tap("a")                 # open the how-many dialogue
        gained = self.bag_count(item) - have0
        require(gained == qty,
                f"bought {gained}x{item}, wanted {qty} (money {money0} -> "
                f"{self.st()['money']})")
        return gained

    def shop_sell(self, item, qty=None, tries=1200):
        """Sell using the native Bag, TM CASE or BERRY POUCH and real keys."""
        money0, have0 = self.st()["money"], self.bag_count(item)
        want = min(have0, 99) if qty is None else qty
        require(0 < want <= min(have0, 99), f"invalid sale quantity {want} for {item}")
        require(item_price(item) > 0, f"{item} has no sale price")
        self.shop_select(sell=True)
        pocket = pocket_of(item)
        container = "Tm" if pocket == 2 else "Pouch" if pocket == 3 else "Bag"
        native_pocket = {0: 0, 4: 1, 1: 2, 2: 1, 3: 1}[pocket]
        case = "TM_CASE" if pocket == 2 else "BERRY_POUCH"
        for _ in range(tries):
            shop = self.st().get("shop") or {}
            inventory = shop.get("inventory") or {}
            if shop.get("await_ack"):
                self.tap("a")
                continue
            # Printing owns A/B (including native EOS); never confirm through it.
            if shop.get("sell_text"):
                require(shop["sell_text"] != "Reject", f"clerk refused {item}")
                self.step(3)
                continue
            if self.bag_count(item) == have0 - want:
                paid = self.st()["money"] - money0
                expected = min(999999, money0 + item_price(item) // 2 * want) - money0
                require(paid == expected, f"sale payout {paid}, expected {expected}")
                return paid
            prompt = shop.get("prompt")
            if prompt:
                require(prompt["item"] == item, f"wrong sale selection: {prompt}")
                if prompt["confirm"]:
                    self.tap("a" if prompt["yes"] else "up")
                elif prompt["qty"] == want:
                    self.tap("a")
                else:
                    self.tap("up" if prompt["qty"] < want else "down")
                continue
            if not inventory.get("ready"):
                self.step(3)
                continue
            current = inventory["container"]
            if current != "Bag" and current != container:
                self.tap("b")
                continue
            resources = inventory["resources"]
            if current == "Bag":
                actual = resources["bag_pocket"]
                if actual != native_pocket:
                    self.tap("right" if actual < native_pocket else "left")
                    continue
                label = item if container == "Bag" else case
                wanted_pocket = [0, 4, 1][actual]
                row = resources["bag_row"][actual] + resources["bag_scroll"][actual]
            elif current == "Tm":
                leaf = inventory["tm"]["leaf"]
                label, wanted_pocket = item, 2
                row = leaf["row"] + leaf["scroll"]
            else:
                label, wanted_pocket = item, 3
                row = resources["pouch_row"] + resources["pouch_scroll"]
            rows = [r.rpartition("x")[0] for r in self.st()["bag"]
                    if pocket_of(r.rpartition("x")[0]) == wanted_pocket]
            require(label in rows, f"{label} absent from native inventory pocket: {rows}")
            target = rows.index(label)
            self.tap("a" if row == target else "down" if row < target else "up")
        raise AssertionError(f"sale did not finish: {self.st().get('shop')}")

    def menu_cursor_to(self, key, target, tries=120):
        """Read the visible menu cursor and reach its row with real pad input.

        Eight UP presses cannot reset a long bag list: the bag remembers its
        cursor across pockets and uses. Wait out entry fades before steering.
        """
        state = (self.st().get("menu") or {}).get("state")
        for _ in range(tries):
            menu = self.st().get("menu") or {}
            require(menu.get("state") == state, "menu changed while selecting a row")
            if menu.get("entry") or menu.get("locked"):
                self.step(4)
                continue
            cursor = menu.get(key)
            require(isinstance(cursor, int), f"menu does not expose {key}: {menu}")
            if cursor == target:
                return
            self.d.press("up" if cursor > target else "down")
            self.step(2)
        raise AssertionError(f"menu cursor {key} never reached {target}: {self.st().get('menu')}")

    def menu_action_to(self, action):
        """Select an unlocked ROOT action on its current native menu layout."""
        menu = self.st().get("menu") or {}
        require(menu.get("state") == "root", "the start menu root is not open")
        rows = menu.get("root_items") or []
        require(action in rows, f"the {action} action is not unlocked")
        self.menu_cursor_to("cursor", rows.index(action))

    def _native_tutor_step(self, st, slot=0):
        """Drive the shared tutor/TM lesson; leave Summary choice to its caller."""
        tutor = st.get("field_tutor_native") or {}
        if tutor:
            scene = tutor.get("scene")
            if scene == "Summary":
                return False  # the caller steers the real Summary selection
            if scene == "Party" and tutor.get("ready"):
                task = tutor.get("task")
                if task == "Task_HandleChooseMonInput":
                    current = int(tutor.get("party_slot") or 0)
                    if current == 0 and slot > 0:
                        self.tap("right")
                    elif current == 7 and slot < 7:
                        self.tap("up")
                    else:
                        self.tap("down" if current < slot else "up" if current > slot else "a")
                elif task == "Task_HandleReplaceMoveYesNoInput":
                    self.tap("a")
                elif task == "Task_HandleStopLearningMoveYesNoInput":
                    self.tap("b")
                elif task == "Task_LearnNextMoveOrClosePartyMenu":
                    self.tap("a")
                else:
                    self.step(4)
                return True
            printer = (tutor.get("machine") or {}).get("printer") or tutor.get("printer") or {}
            if printer.get("active") and printer.get("state") in ("Wait", "Clear", "ScrollStart"):
                self.tap("a")
            else:
                self.step(12)
            return True
        return False

    def _native_field_item_step(self, st, item, slot=0, move_slot=0):
        """One observed native Bag/TM/learning callback, using input only."""
        if st.get("field_tutor_native"):
            return Game._native_tutor_step(self, st, slot)
        pouch = st.get("pouch")
        if pouch and pocket_of(item) == 3:
            rows = [row.rpartition("x")[0] for row in st["bag"]
                    if pocket_of(row.rpartition("x")[0]) == 3]
            require(item in rows, f"{item} missing from Berry Pouch: {rows}")
            target = rows.index(item)
            current = int(pouch.get("cursor") or 0)
            if current != target:
                self.tap("down" if current < target else "up")
            else:
                self.tap("a")  # first opens the context, second chooses USE
            return True
        host = st.get("native_party_bag_parent") or {}
        medicine = host.get("medicine") or {}
        if medicine:
            # Ordinary medicines keep FieldBag in Container while RunParty
            # owns the chooser, animation and receipt. That suspended bag
            # cannot advance the active medicine task.
            if (medicine.get("stage") == "Party"
                    and medicine.get("task") == "MoveInput" and host.get("ready")):
                pp = medicine.get("pp") or {}
                require(0 <= move_slot < pp.get("count", 0),
                        f"{item} cannot select move slot {move_slot}: {pp}")
                current = pp["slot"]
                self.tap("down" if current < move_slot else "up" if current > move_slot else "a")
            elif (medicine.get("stage") == "Party"
                    and medicine.get("task") == "Choose" and host.get("ready")):
                current = int(medicine.get("slot") or 0)
                self.tap("down" if current < slot else "up" if current > slot else "a")
            else:
                printer = medicine.get("printer") or {}
                if printer.get("waiting_new_ab"):
                    self.tap("a")
                else:
                    self.step(4)
            return True
        tm = (host.get("tm") or {}).get("leaf") or {}
        if tm and pocket_of(item) == 2:
            # Host ready describes ListInput only; the context is a separate
            # input task and deliberately reports ready=False.
            if tm.get("task") == "FieldContext":
                self.tap("a")  # ordinary field context begins with USE
            elif not host.get("ready"):
                self.step(4)
            elif tm.get("task") == "ListInput":
                # TM CASE calls SortPocketAndPlaceHMsFirst, so its visible
                # rows differ from item-ID order once the first HM is owned.
                machine_order = lambda name: (not name.startswith("HM"), int(name[2:]))
                rows = sorted((row.rpartition("x")[0] for row in st["bag"]
                               if pocket_of(row.rpartition("x")[0]) == 2), key=machine_order)
                require(item in rows, f"{item} missing from TM CASE: {rows}")
                current = int(tm.get("row") or 0) + int(tm.get("scroll") or 0)
                target = rows.index(item)
                self.tap("down" if current < target else "up" if current > target else "a")
            else:
                self.step(4)
            return True
        field = host.get("field_bag") or {}
        if not field or field.get("stage") == "Compatibility":
            return False
        if host.get("task") == "BagWaitMessage":
            printer = (host.get("resources") or {}).get("printer") or {}
            if not printer.get("active") or printer.get("state") in ("Wait", "Clear", "ScrollStart"):
                self.tap("a")
            else:
                self.step(4)
            return True
        if field.get("stage") != "Active" or host.get("callback") != "RunBag":
            self.step(4)
            return True
        panel = field.get("panel")
        if panel == "Context":
            choices = field.get("choices") or []
            target = next((i for i, label in enumerate(choices) if label in ("USE", "OPEN", "CHECK", "WALK")), None)
            require(target is not None, f"{item} has no field use: {choices}")
            current = int(field.get("cursor") or 0)
            self.tap("down" if current < target else "up" if current > target else "a")
            return True
        if not host.get("ready"):
            self.step(4)
            return True
        container = "TM_CASE" if pocket_of(item) == 2 else "BERRY_POUCH" if pocket_of(item) == 3 else item
        pocket = pocket_of(container)
        target = {0: 0, 4: 1, 1: 2}[pocket]
        current = int(host.get("bag_pocket") or 0)
        if current != target:
            self.tap("right" if current < target else "left")
            return True
        rows = [row.rpartition("x")[0] for row in st["bag"]
                if pocket_of(row.rpartition("x")[0]) == pocket]
        require(container in rows, f"{container} missing from native Bag: {rows}")
        target = rows.index(container)
        current = int(host["bag_row"][current]) + int(host["bag_scroll"][current])
        self.tap("down" if current < target else "up" if current > target else "a")
        return True

    def _close_field_item_pages(self):
        """Close actual owners, including A-only Bag receipts and field reload."""
        for _ in range(160):
            st = self.st()
            host = st.get("native_party_bag_parent") or {}
            tutor = st.get("field_tutor_native") or {}
            if st["mode"] == "overworld" and not st.get("menu") and not host and not tutor:
                return
            if st["mode"] == "dialog":
                self.interact()
            elif host.get("task") in ("BagWaitMessage", "PouchWaitMessage") or tutor:
                self.tap("a")
            else:
                self.tap("b")
            self.step(12)
        raise AssertionError(f"field item pages did not close: {self.st()}")

    def field_use_item(self, item, slot=0, tries=200, *, move_slot=0):
        """Use a bag item from the *field*: START -> BAG on its current menu
        layout -> the item's pocket -> its row -> A (the pocket's USE row) ->
        the party chooser when the item wants one. This is the REPEL /
        ANTIDOTE flow a player uses on the road; the assertion is the item
        count, which must fall (the native owner supplies pocket, row and scroll; old menu
        snapshots remain a compatibility fallback). PP items select move_slot
        in their native move chooser. Returns 1 (the item spent)."""
        require(not self.in_battle_chain(), "field item use during a battle?")
        pocket = pocket_of(item)
        n0 = self.bag_count(item)
        for _ in range(tries):
            st = self.st()
            if self.bag_count(item) < n0:
                # The use landed: the page is read one beat after the second A
                # took it, and the row is gone the moment the count hits zero
                # (`require(item in rows)` below raised on the spent item — the
                # M1009 §5.3 transient, which m15's road hit on a REPEL that had
                # in fact just gone on). The proof stays the falling count, read
                # below.
                break
            medicine = (st.get("native_party_bag_parent") or {}).get("medicine") or {}
            if (medicine.get("task") == "AfterText"
                    and "won't have any effect" in medicine.get("message", "")):
                break
            if Game._native_field_item_step(self, st, item, slot, move_slot):
                continue
            menu = st.get("menu") or {}
            state = menu.get("state")
            if menu.get("entry") or menu.get("locked"):
                self.step(4)
                continue
            if state is None:
                if st["mode"] == "overworld":
                    self.tap("start")
                    self.step(8)
                    continue
                if st["mode"] == "dialog":
                    self.interact()
                    continue
                raise AssertionError(
                    f"the start menu never opened: mode {st['mode']} at {self.pos()}")
            if state == "root":
                self.menu_action_to("BAG")
                self.tap("a")
                self.step(6)
                continue
            if state == "bag":
                if menu.get("pocket", 0) != pocket:
                    self.d.press("right")
                    self.step(6)
                    continue
                rows = [row.rpartition("x")[0] for row in st["bag"]
                        if pocket_of(row.rpartition("x")[0]) == pocket]
                require(item in rows, f"{item} is not in the bag page: {rows}")
                row = rows.index(item)
                self.menu_cursor_to("cursor", row)
                self.tap("a")             # open the pocket's context menu
                self.step(6)
                self.tap("a")             # its first row: USE
                self.step(8)
                continue
            if state == "party":
                if (menu.get("target_bag_slot") is None
                        and "won't have any effect" in menu.get("message", "")):
                    break  # the refusal is final; close the page before reporting it
                self.menu_cursor_to("party_cursor", slot)
                self.tap("a")
                self.step(10)
                continue
            # any other page (the summary, a toss chain): back out
            self.d.press("b")
            self.step(6)
        Game._close_field_item_pages(self)
        require(self.bag_count(item) < n0,
                f"{item} was not used: bag {self.st()['bag']}")
        return n0 - self.bag_count(item)

    def teach_machine(self, item, slot=0, forget=0, tries=240):
        """Teach a TM/HM from the *field* bag to party member `slot`: START ->
        BAG -> the machine's own pocket -> its row -> USE -> the party chooser
        -> the member. All four slots full is the ROM's usual case: the lesson
        opens the summary in `PSS_MODE_SELECT_MOVE`
        (`ShowSelectMovePokemonSummaryScreen`) whose cursor `forget` names the
        slot to overwrite, and A takes it. Verify both the learned move and
        the inventory rule: one TM is consumed, while an HM remains reusable.
        Returns the new moveset."""
        require(not self.in_battle_chain(), "field item use during a battle?")
        move = item_teaches(item)
        count_before = self.bag_count(item)
        require(count_before > 0, f"{item} is not in the bag")
        target = self.st()["party"][slot]
        require(move not in target["moves"],
                f"{target['sp']} already knows {move}: {target['moves']}")
        pocket = pocket_of(item)
        for _ in range(tries):
            st = self.st()
            if (move in st["party"][slot]["moves"] and not st.get("field_tutor_native")
                    and self.bag_count(item) == count_before - (0 if item.startswith("HM") else 1)):
                # The lesson landed (a four-slot member overwrites its `forget`
                # slot; a member with room simply gains it). The page the flow
                # leaves is the bag's, with the "learned …" box over it — the
                # tail below backs out.
                break
            if Game._native_field_item_step(self, st, item, slot):
                continue
            menu = st.get("menu") or {}
            state = menu.get("state")
            if menu.get("entry") or menu.get("locked"):
                self.step(4)
                continue
            if state is None:
                if st["mode"] == "overworld":
                    self.tap("start")
                    self.step(8)
                    continue
                if st["mode"] == "dialog":
                    self.interact()
                    continue
                raise AssertionError(
                    f"the start menu never opened: mode {st['mode']} at {self.pos()}")
            if state == "root":
                self.menu_action_to("BAG")
                self.tap("a")
                self.step(6)
                continue
            if state == "bag":
                if menu.get("pocket", 0) != pocket:
                    self.d.press("right")
                    self.step(6)
                    continue
                rows = [row.rpartition("x")[0] for row in st["bag"]
                        if pocket_of(row.rpartition("x")[0]) == pocket]
                require(item in rows, f"{item} is not in the bag page: {rows}")
                row = rows.index(item)
                self.menu_cursor_to("cursor", row)
                self.tap("a")             # open the pocket's context menu
                self.step(6)
                self.tap("a")             # its first row: USE
                self.step(8)
                continue
            if state == "party":
                if (menu.get("target_bag_slot") is None
                        and "can't be" in menu.get("message", "")):
                    break  # incompatible mon: the refusal cannot become a lesson
                self.menu_cursor_to("party_cursor", slot)
                self.tap("a")
                self.step(10)
                continue
            if state == "summary":
                # Select-move rows wrap, including the fifth cancel row.
                # Steer from the observed cursor instead of assuming UP clamps
                # at zero, then let the move-detail refresh finish before A.
                self.menu_cursor_to("summary_cursor", forget)
                self.step(4)
                self.tap("a")
                self.step(10)
                continue
            # any other page (a toss chain, the dex): back out
            self.d.press("b")
            self.step(6)
        Game._close_field_item_pages(self)
        moves = self.st()["party"][slot]["moves"]
        require(self.st()["mode"] == "overworld" and not self.st().get("menu"),
                f"the lesson did not hand the field back: {self.st()['mode']}")
        require(move in moves, f"{item} never taught {move}: {moves}")
        expected_count = count_before - (0 if item.startswith("HM") else 1)
        require(self.bag_count(item) == expected_count,
                f"{item} lesson inventory: expected {expected_count}, "
                f"got {self.bag_count(item)}")
        return moves

    # ── navigation ──────────────────────────────────────────────────
    def grid(self, map_name=None):
        data = self.cmd(cmd="get_map")
        self._grids[data["map"]] = data
        return data

    def bfs(self, grid, start, goal, avoid_grass=True, blocked=frozenset(),
            elev_aware=False, water=False):
        """BFS over the walkability grid. Returns the list of (x, y) tiles
        from the first step to the goal. Grass tiles get a small penalty
        by being explored last (weighted frontier) when avoiding; `blocked`
        adds learned/NPC-occupied tiles the grid can't know about.

        `elev_aware` also refuses steps the engine's `IsElevationMismatchAt`
        refuses (event_object_movement.c:8346): a step between two non-zero
        elevations lands only on its own height, and 0/15 on either side means
        no constraint.  The snapshot's `elev` layer carries the map grid's
        elevation per tile (the same read `MapGridGetElevationAt` makes); a
        plan that ignores it crosses the cliffs SafariZone_West's plateau is
        ringed with and the walk thrashes on the refused step (M1049's stall
        at the Secret House's own region).

        `water` permits planning over the sea and shore elevation changes.
        Execution must use the Surf prompt to enter water and the native
        dismount action to leave it; knowing SURF never permits walking in.
        Off by default so land routes do not plan through water.

        The **goal** may be a warp tile (`w`/`a`): those two characters stay
        blocked as pass-through tiles — a step onto one rides the warp — but a
        plan is allowed to *end* on one, which is what "take the staircase"
        means (M1083).  The path walks up to it and the last step is the ride;
        `nav_to` hands the state back on the destination map."""
        w, h, g = grid["w"], grid["h"], grid["grid"]
        elev = grid.get("elev") if elev_aware else None
        edges = grid.get("edges")
        if edges is not None:
            require(len(edges) == h and all(len(r) == w for r in edges),
                    "the directional edge layer must match the grid's own shape")
        if elev is not None:
            require(len(elev) == h and all(len(r) == w for r in elev),
                    "the elevation layer must match the grid's own shape")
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
                edge_bit = {(0, 1): 1, (0, -1): 2, (-1, 0): 4, (1, 0): 8}[(dx, dy)]
                if edges is not None and int(edges[y][x], 16) & edge_bit:
                    continue
                ch = g[ny][nx]
                if ch in NAV_BLOCKED and not (water and ch == "~"):
                    # A warp tile is only ever a *destination* (M1083): the
                    # plan may end on it, never cross it — one step past it and
                    # the ride would fire under the walk.
                    if not (ch in WARP_GOAL_CHARS and (nx, ny) == goal):
                        continue
                if elev is not None:
                    here, there = int(elev[y][x], 16), int(elev[ny][nx], 16)
                    if here != 0 and there != 0 and there != 15 and there != here:
                        # Native CanStopSurfing requires destination height3;
                        # IsPlayerFacingSurfableFishableWater boards from3.
                        # A water picture can itself be a height3 shore tile.
                        # Water is not permission to climb height4 plateaus.
                        shore = water and ((g[y][x] == "~" and there == 3)
                                           or (ch == "~" and here == 3))
                        if not shore:
                            continue
                parents[(nx, ny)] = cur
                if ch == "g" and avoid_grass:
                    slow.append((nx, ny))
                else:
                    frontier.append((nx, ny))
        if isinstance(g[0], str):
            raise AssertionError(
                f"no path {start} -> {goal} "
                f"(start {tile_ch(g, start)!r}, goal {tile_ch(g, goal)!r}, "
                f"blocked {len(blocked)}, size {len(g[0])}x{len(g)})"
            )
        raise AssertionError(f"no path {start} -> {goal}")

    def in_battle_chain(self, s=None):
        s = s or self.st()
        return s["mode"] in ("battle", "dbattle", "encounter", "sight", "trainer_intro")

    def battle_loop(self, max_iters=700, item=None, floor=0.55, potions=2):
        """Play through an incidental battle using its live menu owners.
        Keep the active member at optional SHIFT; a required replacement uses
        the same party selection helper as the story battle driver. With
        `item` (a potion name) the loop
        also plays the player's own habit: when the active mon drops under
        `floor` of its bar, the bag still holds the item and this battle has
        not spent `potions` of them yet, that turn goes to the bag instead —
        the budget is what keeps a *doomed* matchup (a partner Pidgey
        against a Geodude, M590) from feeding the foe forever. Returns when
        control returns."""
        fought = False
        used = 0
        dry = 0                       # dry-move rotations this battle
        unavailable = set()           # slots refused by this active battler
        active = None
        required_party = {}
        for _ in range(max_iters):
            s = self.st()
            if self.steer_level_up_learning(s):
                continue
            if s["mode"] in ("battle", "dbattle"):
                fought = True
                b = s.get("battle") or {}
                handled, _ = required_party_input(self, b, required_party)
                if handled:
                    continue
                if b.get("phase") in ("switch", "bag"):
                    self.tap("b")
                    continue
                signature = tuple((p.get("sp"), p.get("max"))
                                  for p in (b.get("party") or [])[:1])
                if signature != active:
                    active = signature
                    unavailable.clear()
                if "disabled" in b.get("msg", "") and "no more" in b.get("msg", ""):
                    unavailable.clear()  # native Disable expiration page
                if b.get("phase") == "moves" and "is disabled!" in b.get("msg", ""):
                    unavailable.add(int(b.get("move_cursor") or 0))
                    self.tap("a")  # dismiss the native refusal page first
                    fresh = self.battle_state()
                    self.steer_to_landing_move(fresh, s, unavailable)
                    continue
                if (item is not None and used < potions
                        and b.get("phase") == "menu"
                        and b.get("hp", 0) > 0
                        and b["hp"] * 100 < b.get("max", 1) * 100 * floor
                        and self.bag_count(item) > 0):
                    self.use_item_in_battle(item)
                    used += 1
                    continue
                if b.get("phase") == "menu" and b.get("cursor"):
                    # the cursor sits on BAG (an earlier item): A would drink
                    # instead of fight, so walk the grid back to FIGHT (UP
                    # where the row bit is set, then LEFT — a bare UP from
                    # BAG's top row is refused)
                    cur = b["cursor"]
                    self.d.press("up" if (cur & 2) else "left")
                    self.step(4)
                    continue
                if "PP left" in b.get("msg", ""):
                    # the picked move is dry (the port keeps the refusal up
                    # until another slot is chosen, and STRUGGLEs when every
                    # slot is): walk to the next slot and take it. The slots
                    # are the ROM's grid, so the walk is a bit walk, and the
                    # rotation is what keeps a dry slot from being re-picked.
                    dry += 1
                    # The **battle's** own count (M702): a switch-in can have
                    # a shorter moveset than the party row shows, and walking
                    # to a slot it does not have would spin forever.
                    fresh = self.battle_state()
                    moves_n = max(
                        1,
                        int(fresh.get("move_count") or len(s["party"][0]["moves"])),
                    )
                    self.battle_move_to(dry % moves_n, moves_n)
                    self.tap("a")
                    continue
                if b.get("phase") == "moves" and self.steer_to_landing_move(b, s, unavailable):
                    continue
                self.tap("a")
            elif s["mode"] in ("encounter", "sight", "trainer_intro"):
                # A sight task can hand off to an owned field introduction.
                # Re-read that owner instead of waiting through its button
                # prompt for a battle which cannot start until it is answered.
                self.step(8)
            elif s["mode"] == "dialog":
                self.interact()
            else:
                if fought:
                    self.battles += 1
                # The field can come back with a page on top of it: a level-up
                # "learn this move?" summary rides the field menu (mode
                # "menu"), a scene's box rides "dialog" (M590: CHARMELEON's
                # L20 SCARY_FACE stopped the walk until this was handled).
                for _ in range(40):
                    s = self.st()
                    if s["mode"] == "overworld":
                        return s
                    if s["mode"] == "menu":
                        self.d.press("b")     # B backs the page out
                        self.step(6)
                    elif s["mode"] == "evolution":
                        # A level-up evolution owed by the win (M822): the
                        # scene runs its own length and A takes its closing
                        # page; the field comes back after it (M864).
                        self.clear_evolution()
                    elif s["mode"] == "dialog":
                        self.interact()
                    elif self.in_battle_chain(s):
                        self.wait("battle", 600)
                    else:
                        self.wait("control_ready", 600, must=False)
                raise AssertionError(
                    f"control never came back after the battle: {self.st()['mode']}")
        raise AssertionError("battle did not finish in budget")

    def nav_to(self, x, y, tries=40, avoid_grass=True, item=None, fight=True,
               extra_blocked=frozenset(), elev_aware=False, water=False):
        """Closed-loop BFS walk: re-plan after every segment so drift,
        wild battles and NPC shuffles self-correct. Battles on the way
        are fought (battle_loop) and the walk resumes. NPC-occupied tiles
        and tiles that refused a step are blocked in planning. `item` is
        handed to `battle_loop`: potions on the march, as a player would.
        `fight=False` returns the battle state instead — the caller wants the
        encounter itself (the catch errand throws a ball at it).
        `elev_aware` hands `bfs` the snapshot's elevation layer: the plan then
        refuses the steps the engine refuses (`IsElevationMismatchAt`) instead
        of learning a cliff one tile per replan (M1050).  `water` plans over
        the sea with actual Surf entry and dismount actions (see `bfs`).

        A **warp-tile goal** is a ride, not a standing place (M1083): the walk
        takes the player to the tile and the step onto it warps, so the hop
        ends on the *destination* map (the returned state is wherever the ride
        left the player) instead of at `(x, y)`.  Callers that need to land on
        a named tile of the next map (the tower's staircases, `enter_warp`'s
        own contract) keep using the approach-tile form; callers that only
        want to leave the room can name the stair itself."""
        learned_blocks = set()
        known_cut_trees = set()
        extra_blocked = set(extra_blocked)
        drop_npcs = False
        settle = 0
        idle_spins = 0
        # The mark is taken *after* the first fresh state read: a faint whose
        # counter bump has not been observed yet (the caller may not have
        # looked since) belongs to the walk before this one, and blaming it on
        # this hop raised a Whiteout out of a caller that has no ladder for it.
        mark = None
        map_at_start = None
        ride_goal_started = False
        for _ in range(tries):
            s = self.st()
            if mark is None:
                mark = self.whiteouts
            if self.whiteouts > mark:
                # The party fainted while walking: the game moved the player to
                # the last heal point, so this hop is over (M589).
                #
                # This test sits **above** the map-change one on purpose: a
                # whiteout's own warp changes the map, so reading that branch
                # first hands a faint back as a plain "the hop is over" and the
                # caller walks on from a Poké Center tile as if it were still on
                # the road (M1010's m08: `route3_to_pewter`'s Route 3 hop came
                # back at Pewter's counter, and the next walk pressed "left"
                # into the wall — 7 whiteouts in, at `walking left never
                # reached PewterCity`).
                raise Whiteout(self.last_whiteout)
            if map_at_start is None:
                map_at_start = s["map"]
            elif s["map"] != map_at_start:
                # A warp fired under the hop (the path walked onto a door tile
                # the grid only knows as walkable — `leave_center`'s (7, 7) is
                # one tile short of the Poké Centre's own door): the goal is a
                # tile of a map the player has left, so the hop is over and the
                # caller re-plans from where they landed. Without this the BFS
                # runs against the *new* map's snapshot and reports "no path"
                # for a goal that lives in the old one (M901's playthrough hit
                # exactly that at Cerulean's Centre).
                return s
            if self.in_battle_chain(s):
                if not fight:
                    return s
                self.battle_loop(item=item, max_iters=6000)
                continue
            # A coord event can stop the walk with a box (the badge gates, the
            # lab's own south row): page it out like a player and re-plan.
            # The boxes' contents are the unit tests' business, not the walk's.
            if s["mode"] == "dialog" or script_dialogue_active(s):
                self.interact()
                continue
            if s["mode"] == "menu":
                # A menu on the field (the level-up "learn this move?" prompt
                # is one): a player backs out with B and walks on.
                self.d.press("b")
                self.step(6)
                continue
            if s["mode"] == "name":
                # The naming screen owns the field (`ScriptOverlay::Naming`):
                # a player cancels it with B and walks on (the caught mon's own
                # ask is answered NO in `fight`, so this is the safety net).
                self.d.press("b")
                self.step(8)
                continue
            if s["mode"] == "evolution":
                # The evolution cutscene (M822): the field is a screen of
                # its own until the mon's new form is in. A takes its closing
                # page (B would stop a level-up one), which is what a player
                # does (M864).
                self.clear_evolution()
                continue
            if s["mode"] == "warp":
                # a door/stairs animation owns the frames: let it finish
                self.step(10)
                continue
            task=s.get("vs_seeker_task") or {}
            if s["mode"]=="vs_seeker" and task.get("phase")==4 and task.get("effect")==3:
                # Native 100-step rematch expiry owns the field while it
                # freezes/clears responding objects. No directions until it
                # finishes, even if the actor is already at the requested tile.
                for _ in range(200):
                    self.step(4)
                    current=self.st();pending=current.get("vs_seeker_task") or {}
                    if current["mode"]!="vs_seeker" or pending.get("phase")!=4 or pending.get("effect")!=3:
                        break
                else:
                    raise AssertionError(f"native VS Seeker expiry did not finish at {self.pos()}")
                continue
            require(s["mode"] == "overworld",
                    f"nav stuck in mode {s['mode']} at {s['map']} ({s['x']},{s['y']})")
            if water and s.get("water_action"):
                self.step(1)
                continue
            if s.get("moving"):
                self.step(4)
                continue
            cur = (s["x"], s["y"])
            if cur == (x, y):
                if not self.grid().get("forced_movement"):
                    return s
            if (s.get("locked") or s.get("script")) and idle_spins < 200:
                # A scene that is not showing a box (Pallet Town's sign lady
                # turning the player around, a trigger's `applymovement`) owns
                # the field: idle it out and re-plan — the presses would be
                # dropped anyway. One spin is one *replan*, and `tries` counts
                # replans, so the chunk has to be long enough to cover the
                # longest scripted walk a row can replay (Pewter's gym guide
                # leads the player ~20 tiles = ~320 frames, plus the boxes on
                # either side, M784). Bounded, so a script that never releases
                # the field (the tower lobby's own state machine) still gets its
                # walk (M719).
                idle_spins += 1
                self.step(40)
                continue
            idle_spins = 0
            grid = self.grid()
            require(grid["map"] == s["map"], "grid/state map mismatch")
            if grid.get("forced_movement"):
                # A gap between native held movements is not field control.
                # Do not queue directions while the rider owns the player.
                for _ in range(800):
                    self.step(4)
                    moving = self.st()
                    if self.in_battle_chain(moving) or moving["mode"] != "overworld":
                        break
                    if not moving.get("moving") and not self.grid().get("forced_movement"):
                        break
                else:
                    raise AssertionError(f"forced movement never released control: {self.pos()}")
                continue
            if ride_goal_started:
                return s  # an arrow goal is its ride, like a warp-tile goal
            if not (0 <= x < grid["w"] and 0 <= y < grid["h"]):
                # A goal outside this map's own grid belongs to *another* map:
                # the plan step was written for wherever the player is supposed
                # to be (a heal or a whiteout left them somewhere else, or the
                # warp before this hop never fired). There is nothing to walk
                # here — hand the state back so the caller's own map checks
                # (`expect_map`, the leg's `require(... "Route 25")`) re-plan
                # from where they actually are, instead of a BFS that can only
                # report "no path" for a tile it has never heard of.
                return s
            npcs = self.d.npcs()
            npc_tiles = {(n["x"], n["y"]) for n in npcs}
            # Native object slots unload outside the camera. A tree observed
            # during this walk still blocks its tile when it leaves that list;
            # forgetting it makes Fuchsia's path alternate between two sides
            # of the same fence. CUT runs in a separate interaction, so the
            # next nav_to starts with fresh knowledge after a tree is removed.
            known_cut_trees.update((n["x"], n["y"]) for n in npcs
                                   if n.get("sprite") == "cut_tree")
            blocked = set()
            blocked |= known_cut_trees
            if not drop_npcs:
                blocked |= npc_tiles
            blocked |= learned_blocks
            blocked |= extra_blocked
            try:
                path = self.bfs(grid, cur, (x, y), avoid_grass, blocked=blocked,
                                elev_aware=elev_aware, water=water)
            except AssertionError:
                # The caller's extra exclusions can fence off the only real
                # route (a trainer's sight covers the tile beside their body).
                # Dropping the body then invents a route through that trainer.
                # Let the caller relax its own exclusions instead of spending
                # the entire budget trying to walk through an occupied tile.
                if extra_blocked:
                    raise
                # With no caller exclusions, wandering NPCs and transient
                # learned refusals may still clear as the field advances.
                if not drop_npcs:
                    drop_npcs = True
                elif learned_blocks:
                    learned_blocks.clear()
                elif settle < 30:
                    # The map itself says there is no way through — or an NPC
                    # is standing in the only doorway, and walkers move on the
                    # ROM's own clocks (a dock is up to 128 frames, so the old
                    # two-beat wait could give up while one was parked on the
                    # door). Two beats for a settling snapshot, thirty for a
                    # wandering body: bounded either way, and `tries` still
                    # caps the whole hop (M697, M977).
                    settle += 1
                    self.step(20)
                else:
                    raise
                continue
            drop_npcs = False
            settle = 0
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
            field_interrupted = False
            for _ in range(steps):
                if self.in_battle_chain():
                    break
                was = self.st()
                before_step = (was["x"], was["y"])
                nx, ny = was["x"] + dx, was["y"] + dy
                # Lean on the d-pad until the tile changes: when the segment
                # turns a corner, the first tap is spent on the turn beat
                # (M994) and the held movement eats it — a real player keeps
                # the direction down for the tile. Bounded, so a genuinely
                # refused tile still reports (the caller's `learned_blocks`).
                for _ in range(40 if water else 3):
                    was = self.st()
                    if was["mode"] == "dialog" or script_dialogue_active(was):
                        break
                    self.d.press(direction)
                    self.step(1 if water else 18)
                    if self.in_battle_chain():
                        break
                    now = self.st()
                    if (now["x"], now["y"]) != (was["x"], was["y"]):
                        break
                    if now["map"] != was["map"]:
                        # the step rode a warp (this segment's last tile is the
                        # goal, and a `w`/`a` goal is a ride — M1083): pressing
                        # again would walk the player off the landing on the
                        # *new* map. The loop's next pass sees the map change
                        # and hands the state back.
                        break
                state = self.st()
                if state["mode"] == "dialog" or script_dialogue_active(state):
                    # A step can start REPEL's expiry (or another field box).
                    # Let the outer loop finish that owner, then re-plan;
                    # acknowledging it is not a failed Surf confirmation.
                    field_interrupted = True
                    break
                behavior_rows = grid.get("behaviors")
                enters_arrow = (behavior_rows is not None and
                                0 <= ny < grid["h"] and 0 <= nx < grid["w"] and
                                behavior_rows[ny][nx] in (0x54, 0x55, 0x56, 0x57))
                displaced = (state["x"], state["y"]) != before_step
                if enters_arrow and (nx, ny) == (x, y) and displaced:
                    ride_goal_started = True
                if (water and not self.in_battle_chain(state)
                        and (state["x"], state["y"]) == before_step
                        and grid["grid"][ny][nx] == "~"
                        and not state.get("surfing")):
                    # A water-looking shore tile can share elevation 3 with
                    # land (Route20's small island). The native collision lets
                    # the player walk there; no Surf prompt exists. Only after
                    # a refused step ask through the original YES/NO script,
                    # which checks the actual cached height/collision itself.
                    self.face(direction)
                    self.interact(budget=200)
                    for _ in range(400):
                        state = self.st()
                        if not state.get("water_action") and not state.get("script"):
                            break
                        self.step(1)
                    state = self.st()
                    require(state.get("surfing") and
                            (state["x"], state["y"]) == (nx, ny) and
                            not state.get("water_action"),
                            f"Surf entry refused or unfinished at {self.pos()}")
                    continue
                if water:
                    for _ in range(80):
                        if not self.st().get("water_action"):
                            break
                        self.step(1)
                if self.in_battle_chain():
                    if not fight:
                        # the caller wanted this encounter (the catch errand)
                        return self.st()
                    self.battle_loop(item=item, max_iters=6000)
                # Forced tiles can leave the planned straight segment before
                # the next observation. Never keep pressing its stale direction
                # after reaching a goal, entering an arrow, or being displaced.
                if enters_arrow or (state["x"], state["y"]) != (nx, ny) or (nx, ny) == (x, y):
                    break
            if field_interrupted:
                continue  # no refused collision was observed or learned
            after_state = self.st()
            if after_state["map"] == map_at_start:
                after = (after_state["x"], after_state["y"])
                if after == before:
                    # the next tile refused the step (hidden NPC, edge case):
                    # learn it and re-plan around.  A warp landing is not a
                    # refusal, so it is only learned while the map is the same.
                    learned_blocks.add((before[0] + dx, before[1] + dy))
        raise AssertionError(f"nav_to({x},{y}) failed after {tries} replans "
                             f"at {self.pos()}")

    def face(self, direction):
        s = self.st()
        if s["dir"] != direction:
            # A press that lands while the field still holds the buttons (a
            # scripted `applymovement`'s last step, `lock`) is dropped by both
            # the ROM and the port — a real player just leans on the d-pad.
            # One shot plus two frames is too tight: the in-place walk lengths
            # alone moved a few cutscenes by a handful of frames (M652).
            map_before = s["map"]
            for _ in range(8):
                # A box or a menu eats the d-pad too, and both can open *after*
                # the battle that banked them (the level-up "learn this move?"
                # prompt is `PSS_MODE_SELECT_MOVE` inside the summary inside the
                # party page — one B backs out one layer, and it opens a few
                # frames after the walk that returned clean, M1033's Rock
                # Tunnel / Route 10 doors).  Back it out the way a player does,
                # then turn.
                for _ in range(6):
                    st = self.st()
                    if st["mode"] == "menu":
                        self.d.press("b")
                        self.step(6)
                    elif st["mode"] == "dialog":
                        self.interact()
                    elif st["mode"] == "warp":
                        # A warp animation owns the frames: an arrow mat fires
                        # the ride on the very press that would have turned the
                        # player (Seafoam 1F's east mouth is a south-pointing
                        # mat, M1083), so the turn never lands and `dir` keeps
                        # the old value.  Wait the ride out — the caller's map
                        # check reads where it went.
                        self.step(10)
                    else:
                        break
                self.d.press(direction)
                self.step(3)
                s = self.st()
                if s["map"] != map_before:
                    # The press rode a warp instead of turning the player
                    # (M1083): the caller's own map check reads where it went,
                    # and asking for a facing on the destination map is not
                    # this call's business.
                    return
                if s["dir"] == direction:
                    # The turn was `PlayerTurnInPlace`'s beat (M994): its held
                    # movement still owns the pad for a few more frames, so a
                    # caller that presses a direction next (or leans on this
                    # one) would be ignored — wait it out, as a player does.
                    self.step(TURN_BEAT_FRAMES)
                    return
            require(s["dir"] == direction, f"face({direction}) failed: {s['dir']}")

    def interact(self, budget=60, *, frame_budget=7200, stop_at_choice=False, accelerate=False):
        """Read an interaction using actual printer/script input ownership.

        `budget` limits acknowledgements; `frame_budget` separately limits
        callbacks. The initial A starts the interaction, subsequent A edges
        only answer real waits. YES is the default for this existing helper.
        A battle or other owned screen is returned to its dedicated driver.
        stop_at_choice returns only when the real YES/NO task accepts input;
        the caller can then choose NO without an automatic YES racing it.
        accelerate holds physical A only during an active glyph delay. It never
        edits the printer clock or presses through inactive/menu creation tasks.
        """
        require(self.st()['mode'] not in ('battle', 'dbattle', 'encounter', 'trainer_intro'),
                "interact during battle")
        texts = []
        seen = False
        started = False
        previous = None
        frames = acknowledgements = 0
        while frames < frame_budget:
            s = self.st()
            require('field_interaction' in s,
                    'interact requires the current read-only field interaction snapshot')
            state = s['field_interaction']
            require(not state.get('error'), f"field script error: {state.get('error')}")
            owner = s.get('native_field_message') or {}
            printer = owner.get('printer') or {}
            dialogue = state.get('dialogue') or {}
            if owner.get('script_owner') and printer.get('raw') is not None:
                identity = (owner.get('source'), tuple(printer['raw']))
                if identity != previous:
                    texts.append(decode_field_text(printer['raw']))
                previous = identity
                seen = True
            elif s.get('dtext'):
                identity = tuple(s['dtext'])
                if identity != previous:
                    texts.append(' '.join(identity))
                previous = identity
                seen = True
            else:
                previous = None

            # A script list owns input even while a completed text window
            # remains visible. Its dedicated driver chooses the row.
            if state.get('overlay') == 'list_menu':
                return " ".join(" ".join(texts).split())
            busy = bool(s.get('script') or s.get('locked') or s.get('locked_all'))
            seen = seen or busy
            if (s['mode'] not in ('overworld', 'dialog', 'sight')
                    or (seen and not busy and not dialogue and s['mode'] == 'overworld')):
                return " ".join(" ".join(texts).split())
            choice = state.get('yes_no') or dialogue.get('yes_no')
            legacy_choice = s.get('mchoice')
            if legacy_choice and legacy_choice.get('items') != ['YES', 'NO']:
                require(stop_at_choice,
                        f"script menu requires explicit selection: {legacy_choice.get('items')}")
                return " ".join(" ".join(texts).split())
            if choice is not None:
                ack = choice.get('input_ready', False)
            elif legacy_choice or dialogue.get('awaiting_choice'):
                ack = True
            else:
                ack = bool(printer.get('waiting_new_ab') and owner.get('script_owner')
                           or state.get('terminal_button') or dialogue.get('ack_ready'))
            if stop_at_choice and ack and (choice is not None or legacy_choice or dialogue.get('awaiting_choice')):
                return " ".join(" ".join(texts).split())
            if ack or (not started and not busy and s['mode'] == 'overworld'):
                require(acknowledgements < budget, f'interaction exceeded {budget} acknowledgements')
                require(frames + 2 <= frame_budget, 'interaction exhausted callback budget before key release')
                self.tap('a', gap=1)  # actual down callback, then release
                acknowledgements += 1
                frames += 2
                started = True
            elif (accelerate and printer.get('active') and printer.get('state') == 'Glyph'
                  and (printer.get('sped_up') or printer.get('delay', 0) > 0)):
                # Consecutive one-callback A samples are held input, not fresh
                # edges. ReadKeys retains the previous physical state. A real
                # wait/menu callback takes the idle/ack branch above instead.
                self.d.drive(['a'], frames=1)
                frames += 1
            else:
                self.step(1)
                frames += 1
        raise AssertionError(f'interaction did not return control in {frames} callbacks '
                             f'({acknowledgements} acknowledgements): {s}')

    def npc_at(self, x, y):
        for n in self.d.npcs():
            if (n["x"], n["y"]) == (x, y):
                return n
        return None

    # ── persistence ─────────────────────────────────────────────────
    def save(self):
        self.cmd(cmd="save")

    def continue_after_reset(self):
        """Cold-load the existing forced SAVE in a fresh owned headless process.

        The debug server owns Game, not the Root/Title UI. Never save the old
        post-credits RAM here. Title's actual Continue is verified separately.
        """
        require(self.proc is not None, "cannot restart an attached game process")
        require(self.st()["mode"] == "soft_reset", "credits have not requested reset")
        require(self.save_path is not None and self.save_path.is_file(), "forced SAVE is missing")
        path, persistent = self.save_path, self.persistent
        frame0, battles, whiteouts, last_whiteout = (
            self.frame0, self.battles, self.whiteouts, self.last_whiteout)
        trace_path = Path(self.traced.name) if self.traced is not None else None
        old_dirs = getattr(self, "previous_run_dirs", []) + [self.run_dir]
        self.close()
        fresh = Game(save_path=path, cwd=self.cwd)
        self.__dict__.update(fresh.__dict__)
        self.persistent = persistent
        self.frame0, self.battles = frame0, battles
        self._whiteout_base = self.whiteouts = whiteouts
        self.last_whiteout = last_whiteout
        self.previous_run_dirs = old_dirs
        if trace_path is not None:
            self.traced = trace_path.open("a")
            self._trace_commands()
        return self.st()

    def close(self):
        try:
            if self.traced is not None:
                self.traced.close()
            self.d.close()
        except OSError:
            pass
        if self.proc is not None:
            self.proc.terminate()
            try:
                self.proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                self.proc.kill()
        if self.log is not None:
            self.log.flush()
            self.log.close()


POCKETS = ["ITEMS", "POKE_BALLS", "TM_CASE", "BERRY_POUCH", "KEY_ITEMS"]

# The field moves the party menu lists between SUMMARY and SWITCH
# (`SetPartyMonFieldSelectionActions`; firered-data/src/party_menu.rs:322).
FIELD_MOVES = ["FLASH", "CUT", "FLY", "STRENGTH", "SURF", "ROCK_SMASH",
               "WATERFALL", "TELEPORT", "DIG", "MILK_DRINK", "SOFT_BOILED",
               "SWEET_SCENT"]


def item_price(item):
    """The item's shop price (`assets/items.json`): what a buy trip can
    afford, without hard-coding a number per item."""
    db = json.loads((ROOT / "assets" / "items.json").read_text())
    for entry in db:
        if entry.get("name") == item:
            return int(entry.get("price", 0))
    raise AssertionError(f"unknown item {item}")


def item_teaches(item):
    """The move a TM/HM hands over (`assets/items.json`'s own `teach`, the
    decomp's `ItemUseOutOfBattle_...` table)."""
    db = json.loads((ROOT / "assets" / "items.json").read_text())
    for entry in db:
        if entry.get("name") == item:
            move = entry.get("teach")
            require(move, f"{item} teaches nothing")
            return move
    raise AssertionError(f"unknown item {item}")


def pocket_of(item):
    """The bag pocket tab an item lives in (`assets/items.json`'s own `pocket`,
    in `StartMenu::POCKETS` order)."""
    db = json.loads((ROOT / "assets" / "items.json").read_text())
    for entry in db:
        if entry.get("name") == item:
            return POCKETS.index(entry.get("pocket", "ITEMS"))
    raise AssertionError(f"unknown item {item}")


def boot_fresh(**kw):
    """Start a headless fresh overworld game and wait for control."""
    g = Game(**kw)
    g.wait("control_ready", 300)
    return g


def give_starter(g, species="CHARMANDER", level=5):
    """Content-scenario stand-in for the Oak lab chain: seed a starter."""
    g.cmd(cmd="give_pokemon", species=species, level=level)


# ── new-game intro (m01) ────────────────────────────────────────────

def m01_boot(g, taps=1200):
    """Advance Oak's intro and type AAAAAAA on both native naming keyboards."""
    g.cmd(cmd="newgame")
    keyboards = set()
    for _ in range(taps):
        st = g.st()
        if st["mode"] != "intro":
            break
        intro = st.get("intro") or {}
        if intro.get("naming_ready"):
            keyboards.add(intro["page"])
        # One fresh edge per tap lets each printer and keyboard transition
        # finish. After the seventh letter the keyboard moves to OK itself.
        g.tap("a", gap=16)
    else:
        raise AssertionError(f"intro still active on page {g.st().get('intro')} after {taps} taps")
    require(len(keyboards) == 2, f"intro naming pages: {sorted(keyboards)}")
    g.wait("control_ready", 900)
    return g.st()


def end_name_entry(g):
    """Fill and confirm the active naming keyboard the way the intro drive
    does: seven A's, wait out the squish's walk to OK, then A."""
    g.d.press_sequence(["a"] * 7)
    g.step(30)
    g.d.press_sequence(["a"])
    g.step(30)
