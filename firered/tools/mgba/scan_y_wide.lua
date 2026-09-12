-- scan_y_wide.lua — relaxed y scan: bytes that change by -8..-64 on UP and
-- stay 0 on RIGHT (pixel coords count down by 16/32 per north cell).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function snap(addr, len) return emu:readRange(addr, len) end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/y_wide.txt", "w")

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
local regions = {{0x02000000, 0x40000}, {0x03000000, 0x8000}}
for _, rg in ipairs(regions) do
  local base, len = rg[1], rg[2]
  local a = snap(base, len)
  hold(C.GBA_KEY.UP, 68); frames(10)
  local b = snap(base, len)
  hold(C.GBA_KEY.RIGHT, 68); frames(10)
  local c = snap(base, len)
  out:write(string.format("region %08X len %d:\n", base, len))
  for i = 1, #a do
    local dy = (b:byte(i) or 0) - (a:byte(i) or 0)
    local dx = (c:byte(i) or 0) - (b:byte(i) or 0)
    if dy <= -8 and dy >= -64 and dx == 0 then
      out:write(string.format("  %08X dy=%d\n", base + i - 1, dy))
    end
  end
end
out:close()
print("y wide scan done")
