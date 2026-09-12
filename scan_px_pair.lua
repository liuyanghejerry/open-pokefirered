-- scan_px_pair.lua — three-snapshot pixel differential:
--   snapA at (8,4); RIGHT 72f (+32 px x); DOWN 72f (+32 px y).
--   grid-x byte: B-A=+32, C-B=0; grid-y byte: B-A=0, C-B=+32.
--   Player sprite = the pair whose x and y addresses are 4 bytes apart.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/px_pair.txt", "w")
local function emit(s) out:write(s .. "\n"); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
local A = emu:readRange(0x02000000, 0x40000)
hold(C.GBA_KEY.RIGHT, 72); frames(20)
local B = emu:readRange(0x02000000, 0x40000)
hold(C.GBA_KEY.DOWN, 72); frames(20)
local C = emu:readRange(0x02000000, 0x40000)

local xhits, yhits = {}, {}
for i = 1, #A do
  local d1 = (B:byte(i) or 0) - (A:byte(i) or 0)
  local d2 = (C:byte(i) or 0) - (B:byte(i) or 0)
  if d1 == 32 and d2 == 0 then xhits[#xhits+1] = 0x02000000 + i - 1 end
  if d1 == 0 and d2 == 32 then yhits[#yhits+1] = 0x02000000 + i - 1 end
end
emit("x px candidates: " .. #xhits)
for _, a in ipairs(xhits) do emit(string.format("  %08X", a)) end
emit("y px candidates: " .. #yhits)
for _, a in ipairs(yhits) do emit(string.format("  %08X", a)) end
-- pairing: player sprite has x and y 4 bytes apart
for _, xa in ipairs(xhits) do
  for _, ya in ipairs(yhits) do
    if ya == xa + 4 then emit(string.format("PAIR: x=%08X y=%08X", xa, ya)) end
    if ya == xa - 4 then emit(string.format("PAIR-: y=%08X x=%08X", ya, xa)) end
  end
end
out:close()
print("pair scan done")
