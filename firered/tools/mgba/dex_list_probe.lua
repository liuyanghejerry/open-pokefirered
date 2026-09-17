-- dex_list_probe.lua — the POKéDEX's NUMERICAL MODE list, for M667.
--
-- From the Pallet Town savestate: grants the dex and the same ten species the
-- dex screens' fixtures use (the writes `tools/mgba/dex_probe.lua` and
-- `visual.lua`'s `set_dex` do), START -> A (the dex), A again (NUMERICAL
-- MODE), then a screenshot per frame for 40 frames (the fade in from white
-- and the scroll arrows' blink) and a settled one 60 frames later.
--
-- Also writes /tmp/m667/rom/bg.txt: BG0..BG3's control registers and
-- BG1..BG3's whole 32x32 tilemaps.
 The POKéDEX's NUMERICAL MODE list (M667): open the dex (flag + ten species),
-- one A on the table of contents' NUMERICAL MODE row, then captures of the
-- list page — screenshots over the first 40 frames (the fade in from white
-- and the scroll arrows' blink) plus the BG registers and tilemaps.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
emu:loadStateFile("/tmp/vo-m659/states/pallet_outdoor.ss1")
frames(30)
local sb1 = emu:read32(0x03005008)
local sb2 = emu:read32(0x0300500C)
local a = sb1 + 0xEE0 + (0x829 // 8)
emu:write8(a, emu:read8(a) | (1 << (0x829 % 8)))
for _, sp in ipairs({ 1, 2, 3, 10, 13, 16, 19, 21, 29, 32 }) do
  local bit = sp - 1
  for _, base in ipairs({ sb1 + 0x5F8, sb1 + 0x3A18, sb2 + 0x18 + 0x44, sb2 + 0x18 + 0x10 }) do
    local addr = base + (bit // 8)
    emu:write8(addr, emu:read8(addr) | (1 << (bit % 8)))
  end
end
frames(30)
hold(C.GBA_KEY.START, 4); frames(40)      -- start menu opens
hold(C.GBA_KEY.A, 4); frames(160)         -- A on POKeDEX opens the table of contents
emu:screenshot("/tmp/m667/rom/toc.png")
hold(C.GBA_KEY.A, 4)                      -- A on NUMERICAL MODE opens the list
for i = 1, 40 do
  frames(1)
  emu:screenshot(string.format("/tmp/m667/rom/list_%02d.png", i))
end
frames(60)
emu:screenshot("/tmp/m667/rom/list_settled.png")
local out = assert(io.open("/tmp/m667/rom/bg.txt", "w"))
for bg = 0, 3 do
  local cnt = emu:read16(0x04000008 + bg * 2)
  out:write(string.format("BG%d cnt=%04X base=%d\n", bg, cnt, (cnt >> 8) & 0x1F))
end
for bg = 1, 3 do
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
