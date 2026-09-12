-- final_locate.lua — verify 02000CA7 (x px) / 02000CE7 (y px) as the player
-- position, then walk DOWN+LEFT until the door warp fires, and save the
-- Pallet anchor.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/fl.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
local x = emu:read8(0x02000CA7)
local y = emu:read8(0x02000CE7)
emit(string.format("landing: CA7=%d CE7=%d", x, y))
out:close()
shot("/tmp/refprobe/fl00.png")
print(string.format("CA7=%d CE7=%d", x, y))
