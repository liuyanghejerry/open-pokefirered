-- scan_pair.lua — three-snapshot differential to find the player's pixel
-- coordinates: baseline -> RIGHT 2 cells (+32 px on x, y unchanged) ->
-- DOWN 2 cells (+32 px on y, x unchanged). A byte that is +32 on RIGHT and
-- 0 on DOWN is grid-x; +0 on RIGHT and +32 on DOWN is grid-y.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/pair.txt", "w")
local function emit(s) out:write(s .. "\n"); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
local A = emu:readRange(0x02000000, 0x40000)
hold(C.GBA_KEY.RIGHT, 68); frames(20)
local B = emu:readRange(0x02000000, 0x40000)
hold(C.GBA_KEY.DOWN, 68); frames(20)
local C = emu:readRange(0x02000000, 0x40000)

local xhits, yhits = {}, {}
for i = 1, #A do
  local d1 = (B:byte(i) or 0) - (A:byte(i) or 0)
  local d2 = (C:byte(i) or 0) - (B:byte(i) or 0)
  if d1 == 32 and d2 == 0 then xhits[#xhits+1] = 0x02000000 + i - 1 end
  if d1 == 0 and d2 == 32 then yhits[#yhits+1] = 0x02000000 + i - 1 end
end
emit("x px bytes (+32 RIGHT, 0 DOWN): " .. #xhits)
for _, a in ipairs(xhits) do emit(string.format("  %08X", a)) end
emit("y px bytes (0 RIGHT, +32 DOWN): " .. #yhits)
for _, a in ipairs(yhits) do emit(string.format("  %08X", a)) end
out:close()
print("pair scan done")
