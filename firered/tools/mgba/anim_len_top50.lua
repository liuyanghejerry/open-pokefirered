-- anim_len_top50.lua — measure the exact animation window for the top-50
-- model-dominated moves by polling gAnimScriptActive (0x02037EE1).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end

local out = io.open("/tmp/refprobe/anim_len_top50.txt", "w")

local moves = {
  {13, "RAZOR_WIND"},
  {20, "BIND"},
  {35, "WRAP"},
  {39, "TAIL_WHIP"},
  {74, "GROWTH"},
  {91, "DIG"},
  {93, "CONFUSION"},
  {94, "PSYCHIC"},
  {106, "HARDEN"},
  {107, "MINIMIZE"},
  {110, "WITHDRAW"},
  {114, "HAZE"},
  {117, "BIDE"},
  {119, "MIRROR_MOVE"},
  {130, "SKULL_BASH"},
  {143, "SKY_ATTACK"},
  {144, "TRANSFORM"},
  {148, "FLASH"},
  {151, "ACID_ARMOR"},
  {164, "SUBSTITUTE"},
  {171, "NIGHTMARE"},
  {174, "CURSE"},
  {180, "SPITE"},
  {222, "MAGNITUDE"},
  {248, "FUTURE_SIGHT"},
  {252, "FAKE_OUT"},
  {264, "FOCUS_PUNCH"},
  {267, "NATURE_POWER"},
  {272, "ROLE_PLAY"},
  {289, "SNATCH"},
  {290, "SECRET_POWER"},
  {326, "EXTRASENSORY"},
  {330, "MUDDY_WATER"},
  {334, "IRON_DEFENSE"},
  {284, "ERUPTION"},
  {54, "MIST"},
  {181, "POWDER_SNOW"},
  {322, "COSMIC_POWER"},
  {58, "ICE_BEAM"},
  {63, "HYPER_BEAM"},
  {123, "SMOG"},
  {62, "AURORA_BEAM"},
  {162, "SUPER_FANG"},
  {38, "DOUBLE_EDGE"},
  {60, "PSYBEAM"},
  {149, "PSYWAVE"},
  {320, "GRASS_WHISTLE"},
  {321, "TICKLE"},
  {240, "RAIN_DANCE"},
  {147, "SPORE"},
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
  for f = 1, 500 do
    local v = emu:read8(0x02037EE1)
    if not on and v == 1 then
      on = f
    elseif on and not off and v == 0 then
      off = f
      break
    end
    emu:runFrame()
  end
  out:write(string.format("%s on=%s off=%s len=%s\n", name,
    on or "none", off or "none", (on and off) and (off - on) or "none"))
end
out:close()
print("top50 anim len done")
