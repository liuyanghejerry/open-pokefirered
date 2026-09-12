local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/mem.txt", "w")
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
for base = 0x02000A80, 0x02000B60, 16 do
  out:write(string.format("%08X:", base))
  for i = 0, 15 do
    out:write(string.format(" %02X", emu:read8(base + i)))
  end
  out:write("\n")
end
-- also after moving RIGHT 4 cells (136 frames)
hold(C.GBA_KEY.RIGHT, 136); frames(30)
for base = 0x02000A80, 0x02000B60, 16 do
  out:write(string.format("%08X:", base + 0x10000))
  for i = 0, 15 do
    out:write(string.format(" %02X", emu:read8(base + i)))
  end
  out:write("\n")
end
out:close()
print("dump done")
