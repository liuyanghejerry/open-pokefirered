-- navi_exit.lua — counter-relative navigation from Mom-front to the door:
-- DOWN 3 cells then LEFT 3 cells (5,8) with counter feedback per step.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/ne.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
local x0 = emu:read8(0x02021845)
local y0 = emu:read8(0x02021667)
emit(string.format("start x=%d y=%d", x0, y0))

-- DOWN 3 cells (y +3)
for i = 1, 3 do hold(C_GBA_DOWN or 7, 34); frames(20) end
local y1 = emu:read8(0x02021667)
emit(string.format("after DOWN3: x=%d y=%d (y0+3 should be %d)", emu:read8(0x02021845), y1, y0 + 3))
-- LEFT 3 cells (x -3)
for i = 1, 3 do hold(C_GBA_LEFT or 5, 34); frames(20) end
local x1 = emu:read8(0x02021845)
emit(string.format("after LEFT3: x=%d y=%d", x1, y1))
-- step onto the door tile
hold(7, 34); frames(20)
frames(400)
shot("/tmp/refprobe/ne00_out.png")
-- hold the position and save the anchor
emu:saveStateFile("/tmp/refprobe/outside.ss1")
shot("/tmp/refprobe/ne01_saved.png")
out:close()
print("navi exit done")
