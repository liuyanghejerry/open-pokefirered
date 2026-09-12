local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/iram_val.txt", "w")
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
-- walk 2 east so the x counter increments again
hold(C.GBA_KEY.RIGHT, 72); frames(20)
out:write(string.format("0300600D = %d\n", emu:read8(0x0300600D)))
out:write(string.format("0300600C = %d\n", emu:read8(0x0300600C)))
out:write(string.format("0300600E = %d\n", emu:read8(0x0300600E)))
out:write(string.format("03006010 = %d\n", emu:read8(0x03006010)))
-- dump a window around it
for a = 0x03005FF0, 0x03006030, 4 do
  out:write(string.format("%08X: %d %d %d %d\n", a,
    emu:read8(a), emu:read8(a+1), emu:read8(a+2), emu:read8(a+3)))
end
out:close()
print("done")
