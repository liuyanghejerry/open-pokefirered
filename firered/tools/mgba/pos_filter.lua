-- pos_filter.lua — converge the player grid coords from the Mom-SAVE state
-- (free in 1F): three known moves (DOWN 2, RIGHT 2, UP 2) with full IWRAM
-- snapshots; a byte matching (+2, +2, -2) across the moves is grid-y, and
-- (0, +2, -2) is grid-x.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/pf.txt", "w")
local function emit(s) out:write(s .. "\n"); out:flush() end

emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
emit("loaded (free after Mom SAVE hint)")

local function snap() return emu:readRange(0x03000000, 0x8000) end
local s0 = snap()
hold(C.GBA_KEY.DOWN, 68); frames(30)
local s1 = snap()
hold(C.GBA_KEY.RIGHT, 68); frames(30)
local s2 = snap()
hold(C.GBA_KEY.UP, 136); frames(30)
local s3 = snap()

local function dv(a, b, i) return (b:byte(i) or 0) - (a:byte(i) or 0) end
local yhits, xhits = {}, {}
for i = 1, #s0 do
  local d1 = dv(s0, s1, i)  -- DOWN 2: +2 for y
  local d2 = dv(s1, s2, i)  -- RIGHT 2: +2 for x, 0 for y
  local d3 = dv(s2, s3, i)  -- UP 4: -4 for y, -2 for x
  if d1 == 2 and d2 == 0 and d3 <= -4 then yhits[#yhits+1] = 0x03000000 + i - 1 end
  if d1 == 0 and d2 == 2 and d3 <= -4 then xhits[#xhits+1] = 0x03000000 + i - 1 end
end
emit("grid-x candidates: " .. #xhits)
for i = 1, math.min(#xhits, 10) do emit("  " .. string.format("%08X", xhits[i])) end
emit("grid-y candidates: " .. #yhits)
for i = 1, math.min(#yhits, 10) do emit("  " .. string.format("%08X", yhits[i])) end
out:close()
print("pos filter done")
