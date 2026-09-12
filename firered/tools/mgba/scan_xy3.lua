-- scan_xy3.lua — two moves with full-region diffs:
--   move 1: RIGHT 2 cells  -> bytes +2 are grid-x candidates
--   move 2: UP    2 cells  -> among x candidates, bytes -2 are grid-y;
--                             bytes that stayed 0 through both and gain
--                             nothing are discarded. Then verify x/y pair.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
OUTFILE = io.open("/tmp/refprobe/xy3.txt", "w")
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
-- snapshot whole EWRAM + IWRAM before each stage
local function snap(base, len) return emu:readRange(base, len) end
local S0E, S0I = snap(0x02000000, 0x40000), snap(0x03000000, 0x8000)
hold(C.GBA_KEY.RIGHT, 68); frames(20)
local S1E, S1I = snap(0x02000000, 0x40000), snap(0x03000000, 0x8000)
-- bytes that gained +2 during RIGHT 2 cells (grid-x bytes)
local xhits = {}
for i = 1, #S0E do
  local d = (S1E:byte(i) or 0) - (S0E:byte(i) or 0)
  if d == 2 then xhits[#xhits+1] = 0x02000000 + i - 1 end
end
for i = 1, #S0I do
  local d = (S1I:byte(i) or 0) - (S0I:byte(i) or 0)
  if d == 2 then xhits[#xhits+1] = 0x03000000 + i - 1 end
end
local OUTF = io.open("/tmp/refprobe/xy3.txt", "w")
OUTF:write("x +2 candidates: " .. #xhits .. "\n")
for _, a in ipairs(xhits) do OUTF:write("  " .. string.format("%08X", a) .. "\n") end
OUTF:close()
print("done")
