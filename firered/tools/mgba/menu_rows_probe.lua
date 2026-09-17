-- menu_rows_probe.lua — the START menu's row entries (M655).
--
-- `StartMenu_FadeScreenIfLeavingOverworld` (src/start_menu.c:444-455) fades
-- every row that leaves the overworld to black before its screen loads (SAVE,
-- EXIT and the safari retire are the exceptions). M650/M651 measured that
-- fade for the party and bag rows; this probe walks *every* row index and
-- captures the frames, so the offline pass can pick the TRAINER CARD, the
-- OPTION screen and the Pokédex out of the pile by what they draw.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end

local OUT = "/tmp/refprobe"
os.execute("mkdir -p " .. OUT)
local st = assert(io.open(OUT .. "/menu_rows_pos.txt", "w"))

for n = 0, 5 do
  emu:loadStateFile("/tmp/vo-m660/states/bedroom.ss1")
  frames(40)
  hold(C.GBA_KEY.START, 4)
  frames(40)
  for _ = 1, n do
    hold(C.GBA_KEY.DOWN, 6)
    frames(10)
  end
  local pal = assert(io.open(string.format("%s/row%d_pltt.txt", OUT, n), "w"))
  for i = 1, 90 do
    emu:screenshot(string.format("%s/row%d_%03d.png", OUT, n, i))
    pal:write(string.format("%d %d", i, emu:currentFrame()))
    for a = 0x05000000, 0x050003FE, 2 do
      pal:write(string.format(" %04X", emu:read16(a)))
    end
    pal:write("\n")
    if i == 1 then hold(C.GBA_KEY.A, 3) else frames(1) end
  end
  pal:close()
  st:write(string.format("row %d captured\n", n))
  st:flush()
end
st:close()
print("menu rows probe done")
