-- scan_grid.lua — locate the player grid coords: known moves (RIGHT 2 cells,
-- UP 2 cells) with full EWRAM+IRAM snapshots; a grid-x byte must be +2 on
-- RIGHT and 0 on UP; grid-y must be 0 on RIGHT and -2 on UP.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/grid.txt", "w")
local function emit(s) out:write(s .. "\n"); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)                       -- settled on 1F at (8,4)

local regions = { {0x02000000, 0x40000, "EWRAM"}, {0x03000000, 0x8000, "IWRAM"} }
for _, rg in ipairs(regions) do
  local base, len, tag = rg[1], rg[2], rg[3]
  local a = emu:readRange(base, len)
  hold(C.GBA_KEY.RIGHT, 68); frames(20)
  local b = emu:readRange(base, len)
  hold(C.GBA_KEY.UP, 68); frames(20)
  local c = emu:readRange(base, len)
  local xhits, yhits = {}, {}
  for i = 1, #a do
    local d1 = (b:byte(i) or 0) - (a:byte(i) or 0)
    local d2 = (c:byte(i) or 0) - (b:byte(i) or 0)
    if d1 == 2 and d2 == 0 then xhits[#xhits+1] = base + i - 1 end
    if d1 == 0 and d2 == -2 then yhits[#yhits+1] = base + i - 1 end
  end
  emit(tag .. " x candidates: " .. #xhits)
  for _, a2 in ipairs(xhits) do emit(string.format("  X %08X", a2)) end
  emit(tag .. " y candidates: " .. #yhits)
  for _, a2 in ipairs(yhits) do emit(string.format("  Y %08X", a2)) end
end
out:close()
print("grid scan done")
