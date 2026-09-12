-- scan_xy2.lua — RIGHT 2 cells then DOWN 2 cells; bytes matching
-- (+2 on RIGHT, 0 on DOWN) are grid-x; (+0, +2) are grid-y.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/xy2.txt", "w")
local regions = {{0x02000000, 0x40000, "EWRAM"}, {0x03000000, 0x8000, "IWRAM"}}
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
-- start: counters reported x'=20 y'=1 at this anchor (grid ~6,8 pre-exit?
-- actually 1F interior) — track candidates over two moves:
-- move 1: RIGHT 68 frames (2 cells east)
local A = {}
for _, r in ipairs(regions) do A[r[3]] = emu:readRange(r[1], r[2]) end
hold(C.GBA_KEY.RIGHT, 68); frames(20)
local B = {}
for _, r in ipairs(regions) do B[r[3]] = emu:readRange(r[1], r[2]) end
-- move 2: UP 68 frames (2 cells north)
hold(C.GBA_KEY.UP, 68); frames(20)
local C = emu:readRange(0x02000000, 0x40000)
local D = emu:readRange(0x03000000, 0x8000)
local out_lines = {}
local function diff(a, b)
  local d = {}
  for i = 1, #a do d[i] = (b:byte(i) or 0) - (a:byte(i) or 0) end
  return d
end
local dB = diff(A, B)
local dC = diff(B, C)
-- x candidates: +2 then 0 (moved right, then vertical move leaves x)
for i = 1, #dB do
  if dB[i] == 2 and dC[i] == 0 then
    out_lines[#out_lines+1] = string.format("X? %08X (EWRAM)", 0x02000000 + i - 1)
  end
end
for i = 1, #dI or 0 do end
out:write(table.concat(out_lines, "\n"))
out:close()
print("done")
