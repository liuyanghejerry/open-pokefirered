-- bag_probe.lua — the bag's *entry* sequence (M651).
--
-- Loads the lab savestate that carries a party (and a bag), opens the START
-- menu, walks the cursor down one row (the player has no Pokédex, so the list
-- starts on POKéMON and one DOWN lands on BAG) and presses A. Every frame
-- from there on dumps a screenshot and the whole 512-byte PLTT (BG half at
-- 0x05000000, OBJ half at 0x05000200).
--
-- The three segments the palette log shows:
--   * `StartMenu_FadeScreenIfLeavingOverworld` → `FadeScreen(FADE_TO_BLACK,
--     0)` (src/start_menu.c:444-455), the START menu's own 16-frame dim;
--   * `CB2_BagMenuFromStartMenu` → `GoToBagMenu` → `CB2_OpenBagMenu`'s
--     `LoadBagMenuGraphics` (src/item_menu.c:384-521) holding the screen
--     black while the bag's gfx/tilemap/palettes/sprites load;
--   * `ShowBagOrBeginWin0OpenTask` (`BlendPalettes(PALETTES_ALL, 16,
--     RGB_BLACK)` then `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0,
--     RGB_BLACK)`, src/item_menu.c:915-939), the bag fading up from black;
--     its `Task_AnimateWin0v` (:934-936, :955-968) also wipes the screen in
--     over ten frames, 16 rows at a time from the bottom.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end

local OUT = "/tmp/refprobe"
os.execute("mkdir -p " .. OUT)
local pal = assert(io.open(OUT .. "/bag_pltt.txt", "w"))

emu:loadStateFile("/tmp/vo-m650/states/battle_oaks_lab_rival.ss1")
frames(30)
hold(C.GBA_KEY.START, 4)
frames(30)
-- The START menu opens with the cursor on POKéMON (no Pokédex yet); one DOWN
-- lands on BAG.
hold(C.GBA_KEY.DOWN, 4)
frames(6)
emu:screenshot(OUT .. "/bag_menu.png")

for i = 1, 200 do
  emu:screenshot(string.format("%s/bp_%03d.png", OUT, i))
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
print("bag probe done")
