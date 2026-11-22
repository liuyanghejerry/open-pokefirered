-- move_reference.lua — ROM-side per-move animation capture driver (M365 WIP).
--
-- Goal: the reference half of the move-animation differential that PR #78
-- has on the pokered side. One savestate at a wild battle, then per move:
-- load state, patch the first battle move slot via EWRAM write, choose it
-- in the FIGHT menu, and screenshot every frame while the animation plays.
--
-- VERIFIED PREREQUISITES (this session):
--   * headless.c boots the ROM and visual.lua drives tap/hold/wait/shot/
--     save/load; boot to the attract "PRESS START" title stabilises by
--     frame 2400 (the intro battle footage at ~f1200 is the attract
--     demo, NOT a real battle).
--   * emu:read8/write8 work on the EWRAM bus (write 0x42 @0x02000000,
--     read-back verified).
--   * Title -> main menu: any confirm key lands on the remembered
--     highlight, which sits on CONTROLS for a blank save; paging through
--     the manual (7 pages of A) returns to the menu, then UP UP A starts
--     NEW GAME (verified through the professor monologue, gender question
--     and both naming screens).
--
-- STILL MISSING before this driver can run end-to-end (documented in
-- docs/audits/2026-09-13/move-anim-semantics/README.md):
--   * a state-aware NEW GAME walkthrough: typewriter dialogue absorbs a
--     variable number of fixed-cadence A presses, so the open loop drifts;
--     needs a Lua polling loop on a dialogue/window state flag (address
--     still to be located) instead of blind frame counts
--   * gBattleMons EWRAM address + struct BattleMon.moves offset for BPRE
--     (the decomp checkout was the source for these; re-locate by scanning
--     the 256 KiB EWRAM for the four u16 move ids shown in the FIGHT menu)
--   * the naming-screen button column (QUICK END/BACK/START) is reachable
--     only after the keyboard row-wrap rule is pinned (RIGHT on row end
--     wraps to the next row's first cell, verified)

local KEYS = {
  A = C.GBA_KEY.A, B = C.GBA_KEY.B, START = C.GBA_KEY.START,
  SELECT = C.GBA_KEY.SELECT, UP = C.GBA_KEY.UP, DOWN = C.GBA_KEY.DOWN,
  LEFT = C.GBA_KEY.LEFT, RIGHT = C.GBA_KEY.RIGHT,
}

local out = assert(io.open("/tmp/move_ref/driver.log", "w"))
local function emit(msg)
  out:write(string.format("f=%d %s\n", emu:currentFrame(), msg))
  out:flush()
end

local function frames(n)
  for _ = 1, n do emu:runFrame() end
end

local function tap(name)
  emu:addKey(KEYS[name]); frames(2); emu:clearKey(KEYS[name]); frames(1)
end

local function hold(name, n)
  emu:addKey(KEYS[name]); frames(n); emu:clearKey(KEYS[name])
end

-- Patch u16 at an EWRAM address (little endian).
local function write_u16(addr, value)
  emu:write8(addr, value % 256)
  emu:write8(addr + 1, math.floor(value / 256) % 256)
end

-- Scan EWRAM for four consecutive little-endian u16s (move-id quad as
-- shown in the FIGHT menu) -> returns base address of BattleMon.moves.
local function find_move_quad(quad)
  local blob = emu:readRange(0x02000000, 0x40000)
  local need = #quad
  for i = 1, #blob - need * 2, 2 do
    local ok = true
    for j = 0, need - 1 do
      local lo = blob:byte(i + j * 2)
      local hi = blob:byte(i + j * 2 + 1)
      if lo ~= quad[j + 1] % 256 or hi ~= math.floor(quad[j + 1] / 256) % 256 then
        ok = false
        break
      end
    end
    if ok then
      return 0x02000000 + i - 1
    end
  end
  return nil
end

emit("driver skeleton loaded; state-aware walkthrough pending (see header)")
out:close()
