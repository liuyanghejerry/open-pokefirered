-- scan_iram.lua — same four-direction differential, but over IWRAM
-- (0x03000000, 32 KiB) where FRLG keeps gPlayerAvatar and sprite state.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function snap() return emu:readRange(0x03000000, 0x8000) end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/scan_iram.txt", "w")

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)   -- 1F landing (grid ~7,4)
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
local xhits, yhits = {}, {}
for i = 1, #s0 do
  local dr, du, dl, dd = d(s0,s1,i), d(s1,s2,i), d(s2,s3,i), d(s3,s4,i)
  if dr == 2 and du == 0 and dl == -2 and dd == 0 then
    xhits[#xhits+1] = 0x03000000 + i - 1
  end
  if dr == 0 and du == -2 and dl == 0 and dd == 2 then
    yhits[#yhits+1] = 0x03000000 + i - 1
  end
end
out:write("GRID X candidates (IWRAM):\n")
for _, a in ipairs(xhits) do out:write(string.format("  %08X\n", a)) end
out:write("GRID Y candidates (IWRAM):\n")
for _, a in ipairs(yhits) do out:write(string.format("  %08X\n", a)) end
out:close()
print("iram scan done")
