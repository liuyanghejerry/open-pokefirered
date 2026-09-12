-- scan4.lua — four-direction differential scan for the player grid coords:
-- stand still, walk RIGHT 2 cells, UP 2 cells, LEFT 2 cells, DOWN 2 cells;
-- a grid-x byte must be +2,-2,0,0 and grid-y must be 0,0,-2,+2.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function snap() return emu:readRange(0x02000000, 0x40000) end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/scan4.txt", "w")

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)   -- 1F, standing at the landing
local s0 = snap()
hold(C.GBA_KEY.RIGHT, 72); frames(10)
local s1 = snap()
hold(C.GBA_KEY.UP, 72); frames(10)
local s2 = snap()
hold(C.GBA_KEY.LEFT, 72); frames(10)
local s3 = snap()
hold(C.GBA_KEY.DOWN, 72); frames(10)
local s4 = snap()

local function d(a, b, i) return (b:byte(i) or 0) - (a:byte(i) or 0) end
for i = 1, #s0 do
  local dr, du, dl, dd = d(s0,s1,i), d(s1,s2,i), d(s2,s3,i), d(s3,s4,i)
  if dr == 2 and du == 0 and dl == -2 and dd == 0 then
    out:write(string.format("GRID X? %08X\n", 0x02000000 + i - 1))
  end
  if dr == 0 and du == -2 and dl == 0 and dd == 2 then
    out:write(string.format("GRID Y? %08X\n", 0x02000000 + i - 1))
  end
end
out:close()
print("scan4 done")
