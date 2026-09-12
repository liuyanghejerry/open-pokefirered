local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/wc.log", "w")
local function emit(s) out:write(s .. "\n"); out:flush() end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
emit(string.format("land: CA7=%d CE7=%d", emu:read8(0x02000CA7), emu:read8(0x02000CE7)))
hold(C.GBA_KEY.RIGHT, 34); frames(20)
emit(string.format("after RIGHT34: CA7=%d CE7=%d", emu:read8(0x02000CA7), emu:read8(0x02000CE7)))
hold(C.GBA_KEY.RIGHT, 34); frames(20)
emit(string.format("after RIGHT68: CA7=%d CE7=%d", emu:read8(0x02000CA7), emu:read8(0x02000CE7)))
hold(C.GBA_KEY.DOWN, 34); frames(20)
emit(string.format("after DOWN34: CA7=%d CE7=%d", emu:read8(0x02000CA7), emu:read8(0x02000CE7)))
hold(C.GBA_KEY.DOWN, 34); frames(20)
emit(string.format("after DOWN68: CA7=%d CE7=%d", emu:read8(0x02000CA7), emu:read8(0x02000CE7)))
out:close()
print("calib done")
