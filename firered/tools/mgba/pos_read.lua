local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
OUT = io.open("/tmp/refprobe/pos_read.txt", "w")
local function emit(s) OUT:write(s .. "\n"); OUT:flush() end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
-- baseline grid coords
local x = emu:read8(0x02021845)
local y = emu:read8(0x02020667)
emit(string.format("start grid: x=%d y=%d", x, y))
-- walk DOWN 2 then RIGHT 2 then UP 2 then LEFT 2 (full loop, should return)
hold(7, 68); frames(30)
hold(4, 68); frames(30)
hold(6, 68); frames(30)
hold(5, 68); frames(30)
local x2 = emu:read8(0x02021845)
local y2 = emu:read8(0x02020667)
emit(string.format("after loop: x=%d y=%d (should equal start)", x2, y2))
-- walk UP 2 cells: y should decrease by 2
hold(6, 68); frames(30)
local y3 = emu:read8(0x02020667)
emit(string.format("after UP2: y=%d (expect %d-2)", y3, y2))
OUT:close()
print("done")
