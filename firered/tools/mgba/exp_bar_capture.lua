-- exp_bar_capture.lua — M844: the ROM's exp bar frame by frame.
--
-- The same drive as exp_bar_probe.lua (which puts the level-up, i.e. the
-- bar's crawl landing, at absolute frame 27479 for this savestate), with a
-- screenshot on every frame of [M844_LO, M844_HI] plus the live level/HP
-- byte beside it in `capture.log`, so the frame the level lands on is pinned
-- twice. The strip's own pixels are then read off the PNGs: the `exp_bar`
-- element's fill colour at x 158..221, rows 107-108 (the ROM's `MoveBattleBar`
-- pastes 8 tiles of 8 px; the fill is the two rows this element lights).
--
--   M844_LO=27380 M844_HI=27580 M844_DIR=/tmp/m844 \
--     /tmp/mgba-headless <rom.gba> /path/to/exp_bar_capture.lua
local PARTY_SLOT0 = 0x02024284
local LO = tonumber(os.getenv("M844_LO") or "27380")
local HI = tonumber(os.getenv("M844_HI") or "27580")
local DIR = os.getenv("M844_DIR") or "/tmp/m844"

local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end

local log = assert(io.open(DIR .. "/capture.log", "w"))
local state = os.getenv("M844_STATE") or "/tmp/vo-082/states/battle_oaks_lab_rival.ss1"
emu:loadStateFile(state)
frames(30)
hold(C.GBA_KEY.DOWN, 32); frames(30)
hold(C.GBA_KEY.LEFT, 64); frames(30)
hold(C.GBA_KEY.DOWN, 16); frames(90)
for i = 1, 39 do
  hold(C.GBA_KEY.A, 4)
  frames(84)
end
frames(60)
log:write(string.format("action menu at frame %d lv=%d hp=%d\n", emu:currentFrame(),
                        emu:read8(PARTY_SLOT0 + 0x54), emu:read16(PARTY_SLOT0 + 0x56)))

local function shot()
  local fr = emu:currentFrame()
  if fr >= LO and fr <= HI then
    emu:screenshot(string.format("%s/rom_%d.png", DIR, fr))
    log:write(string.format("%d lv=%d hp=%d\n", fr,
                            emu:read8(PARTY_SLOT0 + 0x54), emu:read16(PARTY_SLOT0 + 0x56)))
  end
end

local done = false
for i = 1, 90 do
  if done then break end
  emu:addKey(C.GBA_KEY.A)
  for f = 1, 4 do
    emu:runFrame()
    shot()
  end
  emu:clearKey(C.GBA_KEY.A)
  for f = 5, 74 do
    emu:runFrame()
    shot()
  end
  if emu:currentFrame() > HI then done = true end
end
log:close()
print("exp_bar capture done at frame " .. emu:currentFrame())
