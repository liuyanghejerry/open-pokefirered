-- grid_filter2.lua — two-move differential on the IWRAM candidates inside
-- the player's house 1F: DOWN 2 cells (y +2, x same) then RIGHT 2 cells
-- (x +2, y same). Bytes matching both vectors are the player grid coords.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/grid2.txt", "w")
local function emit(s) out:write(s .. "\n"); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)                       -- 1F at the landing (grid ~8,4)
local x0, y0 = emu:read8(0x02000CA7), emu:read8(0x02000CE7)
emit(string.format("phase-1 counters: CA7=%d CE7=%d", x0, y0))

-- known move 1: DOWN 2 cells
hold(C.GBA_KEY.DOWN, 68); frames(20)
-- known move 2: RIGHT 2 cells
hold(C.GBA_KEY.RIGHT, 68); frames(20)
local x1, y1 = emu:read8(0x02000CA7), emu:read8(0x02000CE7)
emit(string.format("phase-2 counters: CA7=%d CE7=%d (deltas %+d %+d)",
  x1, y1, x1 - x0, y1 - y0))

-- full-scan approach around these two moves: snapshot the candidate list
-- addresses from the earlier scan (03000E92/62BB/6472/6E22 x; 03000EA8,
-- 03003DBx/DE1/DE5, 03006379/6735/6DD0 y) before and after.
local xs = {0x03000E92, 0x030062BB, 0x03006472, 0x03006E22}
local ys = {0x03000EA8, 0x03003DB1, 0x03003DB5, 0x03003DBA, 0x03003DBE,
            0x03003DE1, 0x03003DE5, 0x03006379, 0x03006735, 0x03006DD0}
local a0 = emu:readRange(0x03000000, 0x8000)
hold(C.GBA_KEY.DOWN, 68); frames(20)
hold(C.GBA_KEY.RIGHT, 68); frames(20)
local a1 = emu:readRange(0x03000000, 0x8000)
emit("-- candidate deltas over DOWN2+RIGHT2 --")
for _, list in ipairs({xs, ys}) do
  for _, a in ipairs(list) do
    local i = a - 0x03000000 + 1
    local d1 = (a1:byte(i) or 0) - (a0:byte(i) or 0)
    emit(string.format("%08X d1=%+d", a, d1))
  end
end
out:close()
print("grid filter2 done")
