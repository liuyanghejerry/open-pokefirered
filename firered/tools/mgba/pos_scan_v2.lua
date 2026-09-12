-- pos_scan_v2.lua — single-cell move differential in the free 1F state:
-- RIGHT 34f (1 cell east) and DOWN 34f (1 cell south), scanning for bytes
-- matching the movement vector (+16 px or +1 grid cell).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
OUT = io.open("/tmp/refprobe/psv2.txt", "w")
local function emit(s) OUT:write(s .. "\n"); OUT:flush() end

emu:loadStateFile("/tmp/refprobe/lab_free.ss1")
frames(60)
emit("loaded lab_free (free in 1F after Mom dialogue)")

local regions = {}
for i = 0, 7 do regions[#regions+1] = {0x02000000 + i * 0x8000, 0x8000} end
regions[#regions+1] = {0x03000000, 0x8000}

-- stage 1: baseline
local A = {}
for _, r in ipairs(regions) do A[#A+1] = {base = r[1], data = emu:readRange(r[1], r[2])} end

-- RIGHT 1 cell (34 frames)
hold(4, 34); frames(30)
local B = {}
for _, r in ipairs(regions) do B[#B+1] = {base = r[1], data = emu:readRange(r[1], r[2])} end
emit("after RIGHT 1 cell")

-- DOWN 1 cell (34 frames)
hold(7, 34); frames(30)
local C = {}
for _, r in ipairs(regions) do C[#C+1] = {base = r[1], data = emu:readRange(r[1], r[2])} end
emit("after DOWN 1 cell")

-- diff B-A: bytes +16 (x px) — collect x candidates
local xpx = {}
for bi = 1, #A do
  local a, b = A[bi].data, B[bi].data
  for i = 1, #a do
    if (b:byte(i) or 0) - (a:byte(i) or 0) == 16 then xpx[#xpx+1] = A[bi].base + i - 1 end
  end
end
emit("x px candidates (+16 on RIGHT): " .. #xpx)
for i = 1, math.min(#xpx, 15) do emit("  " .. string.format("%08X", xpx[i])) end

-- diff C-B: bytes +16 (y px) — collect y candidates
local ypx = {}
for bi = 1, #A do
  local b, c = B[bi].data, C[bi].data
  for i = 1, #b do
    if (c:byte(i) or 0) - (b:byte(i) or 0) == 16 then ypx[#ypx+1] = A[bi].base + i - 1 end
  end
end
emit("y px candidates (+16 on DOWN): " .. #ypx)
for i = 1, math.min(#ypx, 15) do emit("  " .. string.format("%08X", ypx[i])) end

OUT:close()
print("pos scan v2 done")
