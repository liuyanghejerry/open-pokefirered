-- door_teleport.lua — counter-feedback navigation to the 1F door tile using
-- the gSprites x byte at 02000014 and the IWRAM y candidates.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
OUT = io.open("/tmp/refprobe/dt.txt", "w")
local function emit(s) OUT:write(s .. "\n"); OUT:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
emit(string.format("landing: 02000014=%d 02000CE7=%d", emu:read8(0x02000014), emu:read8(0x02000CE7)))
-- walk RIGHT 1 cell, check the delta on 02000014
hold(C.GBA_KEY.RIGHT, 34); frames(30)
emit(string.format("after RIGHT1: 02000014=%d", emu:read8(0x02000014)))
out_close_test = 1
OUT:close()
print("probe done")
