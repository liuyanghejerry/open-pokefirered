-- scan_grid_v3.lua — per-32KB-block differential scan (EWRAM 8 blocks +
-- IWRAM), tracking bytes that gain +1 after RIGHT 1 cell and -1 after
-- UP 1 cell (grid-x), and the mirror pattern for grid-y.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
OUT = io.open("/tmp/refprobe/g3.txt", "w")
local function emit(s) OUT:write(s .. "\n"); OUT:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(4, 82); hold(6, 82); hold(5, 18)
frames(500)
emit("landed")

local function snapshot(addr, len) return emu:readRange(addr, len) end

local blocks = {}
for i = 0, 7 do
  blocks[#blocks+1] = {0x02000000 + i * 0x8000, 0x8000}
end
blocks[#blocks+1] = {0x03000000, 0x8000}

-- stage 0: baseline
local snaps = {}
for _, blk in ipairs(blocks) do
  snaps[#snaps+1] = {addr = blk[1], data = snapshot(blk[1], blk[2])}
end
emit("baseline done")

-- RIGHT 1 cell
hold(4, 34); frames(30)
local r1 = {}
for _, blk in ipairs(blocks) do r1[#r1+1] = emu:readRange(blk[1], blk[2]) end
-- UP 1 cell
hold(6, 34); frames(30)
local r2 = {}
for _, blk in ipairs(blocks) do r2[#r2+1] = emu:readRange(blk[1], blk[2]) end

-- find +1 candidates for x (RIGHT) and -1 candidates for y (UP)
local xplus, yminus = {}, {}
for bi = 1, #blocks do
  local d = r1[bi]
  local base = blocks[bi][1]
  for i = 1, #d do
    local dv = (d:byte(i) or 0) - (snaps[bi]:byte(i) or 0)
    if dv == 1 then xplus[#xplus+1] = base + i - 1 end
  end
  local u = r2[bi]
  for i = 1, #u do
    local dv = (u:byte(i) or 0) - (r1:byte(i) or 0)
    if dv == -1 then yminus[#yminus+1] = base + i - 1 end
  end
end
emit("x +1 candidates: " .. #xplus)
for i = 1, math.min(#xplus, 20) do emit("  " .. string.format("%08X", xplus[i])) end
emit("y -1 candidates: " .. #yminus)
for i = 1, math.min(#yminus, 20) do emit("  " .. string.format("%08X", yminus[i])) end
OUT:close()
print("scan v3 done")
