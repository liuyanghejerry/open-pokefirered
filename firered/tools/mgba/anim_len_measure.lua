-- anim_len_measure.lua — measure exact animation-script window lengths by
-- polling the gAnimScriptActive candidate byte at 0x02037EE1 every frame.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end

local ADDR = 0x02037EE1
local out = io.open("/tmp/refprobe/anim_len.txt", "w")

local moves = {
  {1, "POUND"}, {10, "SCRATCH"}, {33, "TACKLE"}, {52, "EMBER"},
  {45, "GROWL"}, {85, "THUNDERBOLT"}, {7, "FIRE_PUNCH"}, {8, "ICE_PUNCH"},
  {91, "DIG"}, {76, "SOLAR_BEAM"}, {71, "ABSORB"}, {73, "LEECH_SEED"},
  {14, "SWORDS_DANCE"}, {93, "PSYCHIC"},
}

for _, m in ipairs(moves) do
  local id, name = m[1], m[2]
  emu:loadStateFile("/tmp/refprobe/battle_menu.ss1")
  frames(30)
  emu:write8(0x02023BF0, id % 256)
  emu:write8(0x02023BF0 + 1, math.floor(id / 256) % 256)
  tap(C.GBA_KEY.A); frames(150)
  tap(C.GBA_KEY.A)
  local on, off
  for f = 1, 320 do
    if not on and emu:read8(ADDR) == 1 then
      on = f
    elseif on and not off and emu:read8(ADDR) == 0 then
      off = f
      break
    end
    emu:runFrame()
  end
  out:write(string.format("%s on=%s off=%s len=%s\n", name,
    on or "none", off or "none", (on and off) and (off - on) or "none"))
end
out:close()
print("anim len measure done")
