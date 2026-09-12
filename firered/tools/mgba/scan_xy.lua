-- scan_xy.lua — pair up grid-x with the known grid-y: after DOWN 2 the y
-- candidates gain +2; now walk RIGHT 2 cells — the true x gains +2 while
-- y stays. Intersect EWRAM+IWRAM.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/xy.txt", "w")
local regions = {{0x02000000, 0x40000, "EWRAM"}, {0x03000000, 0x8000, "IWRAM"}}
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
local yaddrs = {0x030062BB, 0x03006472, 0x03006E22}
-- baseline
local A = {}
for _, r in ipairs(regions) do A[r[3]] = emu:readRange(r[1], r[2]) end
-- move RIGHT 2 cells
hold(C.GBA_KEY.RIGHT, 68); frames(20)
local B = {}
for _, r in ipairs(regions) do B[r[3]] = emu:readRange(r[1], r[2]) end
-- find bytes +2 on RIGHT (x candidates)
local xhits = {}
for _, r in ipairs(regions) do
  local a, b = A[r[3]], B[r[3]]
  for i = 1, #a do
    if (b:byte(i) or 0) - (a:byte(i) or 0) == 2 then xhits[#xhits+1] = r[1] + i - 1 end
  end
end
emit("x candidates (+2 on RIGHT): " .. #xhits)
for _, a in ipairs(xhits) do emit(string.format("  %08X", a)) end
-- move DOWN 2 cells from here: y must gain +2 while x stays
hold(C.GBA_KEY.DOWN, 68); frames(20)
local C = {}
for _, r in ipairs(regions) do C[r[3]] = emu:readRange(r[1], r[2]) end
local yhits = {}
for _, a in ipairs(xhits) do
  local d = (C:byte(a - base_of(a) + 1) or 0) - (B:byte(a - base_of(a) + 1) or 0)
  if d == 0 then yhits[#yhits+1] = a end
end
emit("y candidates after DOWN (x unchanged): " .. #yhits)
for _, a in ipairs(yhits) do emit(string.format("  %08X", a)) end
function base_of(a) return 0x02000000 end
out:close()
print("xy scan done")
