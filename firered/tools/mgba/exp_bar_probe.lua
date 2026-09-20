-- exp_bar_probe.lua — M844: where the exp gain lands in the ROM's own first
-- battle.
--
-- The Oak's lab rival battle's savestate is the action menu; the drive is
-- scripts/visual_oracle.py's `rom_battle_scene_lines` walk plus the 90-tap A
-- mash the double-battle setup uses. The live party's level byte
-- (`gPlayerParty` slot 0 + 0x54, the address tools/mgba/visual.lua verified)
-- is the exp gain's own end marker: `Task_GiveExpWithExpBar` sets the mon's
-- exp to the level's threshold and `CalculateMonStats` bumps the level on the
-- very frame the bar's crawl lands. Prints every level/HP change with the
-- frame it happened on, which is the anchor the capture script windows in on.
--
--   /tmp/mgba-headless <rom.gba> /path/to/exp_bar_probe.lua
local PARTY_SLOT0 = 0x02024284

local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end

local out = assert(io.open("/tmp/m844/probe.log", "w"))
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
local lv0 = emu:read8(PARTY_SLOT0 + 0x54)
local hp0 = emu:read16(PARTY_SLOT0 + 0x56)
local mx0 = emu:read16(PARTY_SLOT0 + 0x58)
out:write(string.format("action menu at frame %d: lv=%d hp=%d/%d\n",
                        emu:currentFrame(), lv0, hp0, mx0))
local last_lv, last_hp = lv0, hp0
for i = 1, 90 do
  -- each mash: 4 frames down, 70 up, one frame at a time
  emu:addKey(C.GBA_KEY.A)
  for f = 1, 4 do
    emu:runFrame()
    local lv = emu:read8(PARTY_SLOT0 + 0x54)
    local hp = emu:read16(PARTY_SLOT0 + 0x56)
    if lv ~= last_lv or hp ~= last_hp then
      out:write(string.format("tap %d f%d: lv=%d hp=%d\n", i, f, lv, hp))
      last_lv, last_hp = lv, hp
    end
  end
  emu:clearKey(C.GBA_KEY.A)
  for f = 5, 74 do
    emu:runFrame()
    local lv = emu:read8(PARTY_SLOT0 + 0x54)
    local hp = emu:read16(PARTY_SLOT0 + 0x56)
    if lv ~= last_lv or hp ~= last_hp then
      out:write(string.format("tap %d f%d: lv=%d hp=%d\n", i, f, lv, hp))
      last_lv, last_hp = lv, hp
    end
  end
end
out:write(string.format("end at frame %d: lv=%d hp=%d\n",
                        emu:currentFrame(), last_lv, last_hp))
out:close()
print("exp_bar probe done")
