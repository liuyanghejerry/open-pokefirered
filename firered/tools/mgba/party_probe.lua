-- party_probe.lua — the field party menu's *entry* sequence (M650).
--
-- Loads the lab savestate that carries a party, opens the START menu, then
-- presses A (the cursor rests on POKéMON while the player has no Pokédex) and
-- dumps, every frame: a screenshot and the whole 512-byte PLTT (BG half at
-- 0x05000000, OBJ half at 0x05000200). `ShowPartyMenu`'s `gMain.state` ladder
-- (src/party_menu.c:484-608) runs several states per frame inside
-- `while (TRUE)` until a chunked loader says it is not done, blends the screen
-- to black (`BlendPalettes(PALETTES_ALL, 16, RGB_BLACK)`, state 21) and then
-- fades in from black (`BeginNormalPaletteFade(PALETTES_ALL, -2, 16, 0, ...)`,
-- state 22) — the palette log is where those frames show up.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end

local OUT = "/tmp/refprobe"
os.execute("mkdir -p " .. OUT)
local pal = assert(io.open(OUT .. "/party_pltt.txt", "w"))
local st = assert(io.open(OUT .. "/party_pos.txt", "w"))

emu:loadStateFile("/tmp/vo-m649/states/battle_oaks_lab_rival.ss1")
frames(30)
hold(C.GBA_KEY.START, 4)
frames(30)

for i = 1, 200 do
  emu:screenshot(string.format("%s/pp_%03d.png", OUT, i))
  pal:write(string.format("%d %d", i, emu:currentFrame()))
  for a = 0x05000000, 0x050003FE, 2 do
    pal:write(string.format(" %04X", emu:read16(a)))
  end
  pal:write("\n")
  if i == 6 then
    hold(C.GBA_KEY.A, 4)
  else
    frames(1)
  end
end
pal:close()
st:close()
print("party probe done")
