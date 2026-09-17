-- heal2_probe.lua — M652: the multi-mon ball layout and the nurse's turn, on hardware.
--
-- M649's heal_probe.lua (a one-mon party) nailed the ball's four-phase flash,
-- the monitor's window and the ball's screen corner (docs/regression-m649/
-- notes.md). Two things were left unmeasured against the ROM:
--
--   (1) where the *2nd and 3rd* balls land. The port implements
--       PokeballGlowEffect_PlaceBalls (src/field_effect.c:904-921) from the
--       source alone: one ball every 25 frames at
--       sPokeballCoordOffsets[sCounter] (:891-898) = (0,0) (6,0) (0,4)
--       (6,4) (0,8) (6,8), added to the effect's x2/y2 (93,36), whose 8x8
--       centerToCornerVec is (-4,-4).
--   (2) the nurse's two applymovement legs (data/scripts/pkmn_center_nurse.inc
--       :22-27): Common_Movement_WalkInPlaceFasterLeft before the effect and
--       Common_Movement_WalkInPlaceFasterDown after it, on her 16x32 sprite
--       (sMovementActionFuncs / gMovementActionFuncs_WalkInPlaceFaster,
--       src/event_object_movement.c:6245-6255, duration 4 frames).
--
-- Method — the fixtures and the route are M649's, extended to n mons and to a
-- rolling window *before* the heal starts (the nurse turns before the first
-- ball, so the anchor alone is not enough):
--
--   * Party fixture: slot 0 of `battle_oaks_lab_rival.ss1` (a live lv5 mon,
--     raw 0x64 bytes) is copied into slots 0..n-1 of viridian.ss1's own
--     `gPlayerParty` (0x02024284) — the same raw copy `visual.lua`'s
--     party_copy uses, and CalculatePlayerPartyCount() re-derives the count
--     from the array itself, so n is just how many slots get written.
--   * M647's route to the counter (Viridian, the ledge/wall stops, the door),
--     then A-mashing until M649's anchor: the ball's own palette
--     (gSpritePalette_PokeballGlow, tag 4103) showing up in an OBJ palette
--     slot. That frame is t=0 for everything below.
--   * Every frame — a rolling BUFFER-frame window before the anchor and every
--     frame for POST frames after it — writes one screenshot plus the visible
--     OAM entries. Reading OAM instead of pixels is what makes both numbers
--     exact: `oam.x/y` IS the sprite's screen-space top-left (the engine has
--     already added centerToCornerVec, src/sprite.c:339-355), so an 8x8 ball
--     entry is its own bounding box and the nurse's 16x32 entry is hers.
--     Nothing else in the room moves, so the entries are unambiguous.
--   * The nurse never changes position (walk-in-place), so her *pose* is read
--     offline: her cell in the screenshots is pixel-compared against itself
--     across frames. Her walk-in-place animation is sAnimTable_Nurse's
--     ANIM_STD_GO_FASTER_WEST entry, sAnim_GoFasterWest
--     (src/data/object_events/object_event_anims.h:257-263) =
--     FRAME(7,2) FRAME(2,2) FRAME(8,2) FRAME(2,2) JUMP(0), whose four pictures
--     the nurse's own pic table all alias to sheet image 2 — this probe
--     records what the ROM actually shows for each of those frames.
--   * Two frames per case also get a second screenshot with DISPCNT bit 12
--     (OBJ enable) cleared, so `<case>_noobj_tNNN.png` (frame NNN rendered
--     without the sprite layer) against the *neighbouring* `<case>_t(NNN-1).png`
--     is that layer's ink: a plain frame-diff misses the sprite pixels that
--     happen to match the tile behind them. One frame cannot be rendered
--     twice, so the pair is deliberately taken where nothing moves — 5 frames
--     after the last ball, and near the end of the capture (nurse facing the
--     player) — and `<case>_tNNN.png` itself holds the OBJ-off render (skip it
--     when reading poses). Writing DISPCNT is safe here: the ROM keeps its own
--     copy and rewrites the register, and the probe restores it immediately.
--
-- HOW TO RUN (headless, see tools/mgba/headless.c):
--   cd firered/tools/mgba
--   /tmp/mgba-headless "<rom.gba>" heal2_probe.lua
-- Output: /tmp/heal2/heal2_n<party size>.txt (per frame: frame number, t,
-- ball palette slot, screenshot path, OAM table) and the screenshots the
-- manifest names. t is relative to the anchor (t=0 = the frame the ball's
-- palette appears); pre-anchor frames have negative t.

local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end

local OUT = "/tmp/heal2"
os.execute("mkdir -p " .. OUT)

-- Renders the next frame with the OBJ layer off and screenshots it. The caller
-- must be at the start of a frame; the loop's dump of that same frame (which
-- cannot be rendered twice, so it holds this OBJ-off render) is skipped, and
-- the analyzable partner is the previous frame's normal render.
local function noobj_shot(path)
  local d = emu:read16(0x04000000) & 0xFFFF
  emu:write16(0x04000000, (d & 0xEFFF) & 0xFFFF)  -- clear bit 12: OBJ enable
  frames(1)
  emu:screenshot(path)
  emu:write16(0x04000000, d)
end

local PARTY_SIZES = {2, 3, 6}   -- the two cases M652 is about, plus 6 to cover
                                -- all of `sPokeballCoordOffsets`
local BUFFER = 600           -- rolling pre-anchor window (frames kept on disk)
local POST = 360             -- frames captured after the anchor

local P = 0x02024284                              -- gPlayerParty (field_player_avatar.c's EWRAM static)
local LAB_STATE = "/tmp/vo-m650/states/battle_oaks_lab_rival.ss1"
local VIRIDIAN_STATE = "/tmp/vo-m650/states/viridian.ss1"

local SIZES = {
  [0] = { [0] = {8,8}, {16,16}, {32,32}, {64,64} },
  [1] = { [0] = {16,8}, {32,8}, {32,16}, {64,32} },
  [2] = { [0] = {8,16}, {8,32}, {16,32}, {32,64} },
}

-- One line per frame: the visible OAM entries (index, screen x/y, size, tile,
-- palette bank, priority). y >= 160 or x >= 240 is off-screen; the engine
-- simply does not add invisible sprites to OAM at all, so "absent" means
-- "not up yet" (that is how the monitor's appearance reads).
local function oam_field()
  local s = {}
  for e = 0, 127 do
    local b = 0x07000000 + e * 8
    local a0 = emu:read16(b) & 0xFFFF
    local a1 = emu:read16(b + 2) & 0xFFFF
    local a2 = emu:read16(b + 4) & 0xFFFF
    local x, y = a1 & 0x1FF, a0 & 0xFF
    if x < 240 and y < 160 then
      local w, h = SIZES[(a0 >> 14) & 3][(a1 >> 14) & 3][1], SIZES[(a0 >> 14) & 3][(a1 >> 14) & 3][2]
      s[#s + 1] = string.format("%d:%d,%d,%dx%d,%d,%d,%d", e, x, y, w, h, a2 & 0x3FF, (a2 >> 12) & 0xF, (a2 >> 10) & 3)
    end
  end
  return table.concat(s, " ")
end

local function ball_palette_slot()
  for slot = 0, 15 do
    local base = 0x05000200 + slot * 32
    if emu:read16(base + 2 * 2) == 0x56D3 and emu:read16(base + 6 * 2) == 0x001F
       and emu:read16(base + 8 * 2) == 0x7FFF then
      return slot
    end
  end
  return nil
end

local function run_case(nmon)
  local tag = "n" .. nmon
  local log = assert(io.open(string.format("%s/heal2_%s.txt", OUT, tag), "w"))
  local function say(s) log:write(s .. "\n"); log:flush(); print(s) end

  -- fixture: read a live slot out of the lab state, write it into n slots.
  local mon = {}
  emu:loadStateFile(LAB_STATE)
  frames(5)
  for i = 0, 0x63 do mon[i] = emu:read8(P + i) end
  emu:loadStateFile(VIRIDIAN_STATE)
  frames(5)
  for slot = 0, nmon - 1 do
    for i = 0, 0x63 do emu:write8(P + slot * 0x64 + i, mon[i]) end
  end
  frames(5)
  say(string.format("case=%s fixture: %d slots written, slot1 lv=%d hp=%d/%d pid=%08X",
    tag, nmon, emu:read8(P + 0x64 + 0x54), emu:read16(P + 0x64 + 0x56), emu:read16(P + 0x64 + 0x58),
    mon[0] | (mon[1] << 8) | (mon[2] << 16) | (mon[3] << 24)))

  -- M647's route to the counter.
  hold(C.GBA_KEY.UP, 96); frames(30)
  hold(C.GBA_KEY.LEFT, 40); frames(30)
  hold(C.GBA_KEY.UP, 64); frames(30)
  hold(C.GBA_KEY.RIGHT, 400); frames(30)
  hold(C.GBA_KEY.LEFT, 240); frames(30)
  hold(C.GBA_KEY.B, 4); frames(30)
  hold(C.GBA_KEY.UP, 64); frames(120)
  hold(C.GBA_KEY.UP, 96); frames(20)
  say(string.format("at-counter f=%d", emu:currentFrame()))

  -- Record every frame — one screenshot plus the OAM table per frame, with no
  -- gaps: A is mashed from inside the frame loop (6 frames held every 20,
  -- M649's rhythm) instead of in `hold()` blocks, because the nurse turns
  -- somewhere in the ~60 frames between the Yes/No answer and the first ball
  -- and a 6-frame hole could swallow it. Rolling file names before the anchor
  -- (the window only has to outlive the drive from the answer to the ball),
  -- t-named files after it. Nothing is pressed once the anchor is seen, so the
  -- whole effect has 1-frame resolution.
  local started, startf, slot_now = false, 0, -1
  local i = 0
  while i < 1400 do
    i = i + 1
    local f = emu:currentFrame()
    if not started then
      local m = i % 20
      if m == 10 then emu:addKey(C.GBA_KEY.A) elseif m == 16 then emu:clearKey(C.GBA_KEY.A) end
      local slot = ball_palette_slot()
      if slot then
        started, startf, slot_now = true, f, slot
        say(string.format("anchor: ball palette in OBJ slot %d at f=%d", slot, f))
      end
    end
    local advanced = false
    if started then
      local t = f - startf
      local shot = string.format("%s/%s_t%03d.png", OUT, tag, t)
      emu:screenshot(shot)
      say(string.format("f=%d t=%d pal=%d shot=%s %s", f, t, slot_now, shot, oam_field()))
      if t >= POST then break end
      -- The two OBJ-off diagnostics: everything is on screen and nothing is
      -- moving at 5 frames past the last ball, and again near the end (nurse
      -- back to facing the player). noobj_shot runs the frame itself, so the
      -- loop must not advance again: the next iteration dumps that same frame
      -- normally and the pair can be subtracted.
      if t == 25 * (nmon - 1) + 5 or t == POST - 2 then
        noobj_shot(string.format("%s/%s_noobj_t%03d.png", OUT, tag, t + 1))
        advanced = true
      end
    else
      local shot = string.format("%s/roll_%s_%03d.png", OUT, tag, f % BUFFER)
      emu:screenshot(shot)
      say(string.format("f=%d t=-1 pal=-1 shot=%s %s", f, shot, oam_field()))
    end
    if not advanced then frames(1) end
  end
  say(string.format("case=%s capture-end f=%d", tag, emu:currentFrame()))
  log:close()
end

for _, n in ipairs(PARTY_SIZES) do
  run_case(n)
end
print("heal2 probe done")
