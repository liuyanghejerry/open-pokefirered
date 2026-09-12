-- line_scan.lua — straight-line grid-coordinate scan in the free 1F state:
--   DOWN 2 cells in a straight line: bytes +2 are grid-y candidates
--   RIGHT 2 cells straight: bytes +2 are grid-x candidates
-- Then verify: x bytes stay stable during the DOWN move.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
OUT = io.open("/tmp/refprobe/line.txt", "w")
local function emit(s) OUT:write(s .. "\n"); OUT:flush() end

emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")   -- 1F free state
frames(60)
local function snap() return emu:readRange(0x02000000, 0x40000) end
local a = snap()
-- straight DOWN 2 cells
hold(7, 68); frames(30)
local b = snap()
-- straight RIGHT 2 cells
hold(4, 68); frames(30)
local c = snap()

local function diff(x, y)
  local d = {}
  for i = 1, #x do d[i] = (y:byte(i) or 0) - (x:byte(i) or 0) end
  return d
end
local dB = diff(a, b)   -- DOWN move: y candidates are +2
local dC = diff(b, c)   -- RIGHT move: x candidates are +2
local yhits, xhits = {}, {}
for i = 1, #dB do
  if dB[i] == 2 then yhits[#yhits+1] = 0x02000000 + i - 1 end
  if dC[i] == 2 then xhits[#xhits+1] = 0x02000000 + i - 1 end
end
emit("y +2 (DOWN) candidates: " .. #yhits)
for i = 1, math.min(#yhits, 15) do emit("  " .. string.format("%08X", yhits[i])) end
emit("x +2 (RIGHT) candidates: " .. #xhits)
for i = 1, math.min(#xhits, 15) do emit("  " .. string.format("%08X", xhits[i])) end
OUT:close()
print("line scan done")
