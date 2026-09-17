-- card_bg_probe.lua — the TRAINER CARD screen's BG layers, for M661.
--
-- Opens the card (same walk as card_probe.lua) and writes /tmp/m662/rom/:
--   card.png   the settled card front
--   bg.txt     BG0..BG3's control registers + every 32x32 tilemap
--
-- With it: BG0 matches the port's `front.bin` 600/600 entries, BG3's badge
-- band is all zero while no badge is won (the empty boxes come from
-- `front.bin`), and the star run sits at BG3 (15, 7).
-- front.bin/bg.bin (M662).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
emu:loadStateFile("/tmp/vo-m659/states/pallet_outdoor.ss1")
frames(30)
hold(C.GBA_KEY.START, 4); frames(40)
hold(C.GBA_KEY.B, 4); frames(30)
hold(C.GBA_KEY.START, 4); frames(40)
for _ = 1, 12 do hold(C.GBA_KEY.UP, 3); frames(14) end
for _ = 1, 3 do hold(C.GBA_KEY.DOWN, 3); frames(16) end
hold(C.GBA_KEY.A, 4)
frames(90)
emu:screenshot("/tmp/m662/rom/card.png")
os.execute("mkdir -p /tmp/m662/rom")
local out = assert(io.open("/tmp/m662/rom/bg.txt", "w"))
for bg = 0, 3 do
  local cnt = emu:read16(0x04000008 + bg * 2)
  out:write(string.format("BG%d cnt=%04X base=%d\n", bg, cnt, (cnt >> 8) & 0x1F))
end
for bg = 0, 3 do
  local cnt = emu:read16(0x04000008 + bg * 2)
  local base = (cnt >> 8) & 0x1F
  out:write(string.format("TILEMAP BG%d:\n", bg))
  for ty = 0, 31 do
    local line = {}
    for tx = 0, 31 do
      line[#line + 1] = string.format("%04X", emu:read16(0x06000000 + base * 0x800 + (ty * 32 + tx) * 2))
    end
    out:write(table.concat(line, " ") .. "\n")
  end
end
out:close()
print("done")
