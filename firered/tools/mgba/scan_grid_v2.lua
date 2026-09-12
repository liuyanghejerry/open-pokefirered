-- scan_grid_v2.lua — grid-coordinate convergence via single-cell moves:
--   RIGHT 1 cell -> grid-x byte +1
--   UP    1 cell -> grid-y byte -1 (x unchanged)
-- Scans EWRAM (0x02000000, 256K) and IWRAM (0x03000000, 32K).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function snap(base, len) return emu:readRange(base, len) end
local out = io.open("/tmp/refprobe/gridv2.txt", "w")
local function emit(s) out:write(s .. "\n"); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(4, 82); hold(6, 82); hold(5, 18)
frames(500)                       -- 1F landing (8,4), free

local regions = {}
for i = 0, 7 do regions[#regions+1] = {0x02000000 + i * 0x8000, 0x8000, "E" .. i} end
regions[#regions+1] = {0x03000000, 0x8000, "IWRAM"}
local A = {}
local B = {}
local C = {}
for _, r in ipairs(regions) do A[r[3]] = snap(r[1], r[2]) end
hold(4, 34); frames(30)
for _, r in ipairs(regions) do B[r[3]] = snap(r[1], r[2]) end
hold(6, 34); frames(30)
for _, r in ipairs(regions) do C[r[3]] = snap(r[1], r[2]) end

for _, r in ipairs(regions) do
  local base, len, tag = r[1], r[2], r[3]
  local a, b, c = A[base], B[base], C[base]
  local xh, yh = {}, {}
  for i = 1, math.min(len, #a, #b or 0, #c or 0) do
    local d1 = (b:byte(i) or 0) - (a:byte(i) or 0)
    local d2 = (c:byte(i) or 0) - (b:byte(i) or 0)
    if d1 == 1 and d2 == 0 then xh[#xh+1] = base + i - 1 end
    if d1 == 0 and d2 == -1 then yh[#yh+1] = base + i - 1 end
  end
  emit(tag .. " x+1 candidates: " .. #xh)
  for i = 1, math.min(#xh, 12) do emit("  " .. string.format("%08X", xh[i])) end
  emit(tag .. " y-1 candidates: " .. #yh)
  for i = 1, math.min(#yh, 12) do emit("  " .. string.format("%08X", yh[i])) end
end
out:close()
print("grid v2 scan done")
