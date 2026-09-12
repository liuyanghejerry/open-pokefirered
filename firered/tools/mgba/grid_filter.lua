-- grid_filter.lua — DOWN 2 cells: x candidates must stay, y must be +2.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/grid2.txt", "w")
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
hold(C.GBA_KEY.RIGHT, 68); frames(20)
hold(C.GBA_KEY.UP, 68); frames(20)
local s3 = emu:readRange(0x03000000, 0x8000)
hold(C.GBA_KEY.DOWN, 68); frames(20)
local s4 = emu:readRange(0x03000000, 0x8000)
local xs = {0x03000E92, 0x030062BB, 0x03006472, 0x03006E22}
local ys = {0x03000EA8, 0x03003DB1, 0x03003DB5, 0x03003DBA, 0x03003DBE,
            0x03003DE1, 0x03003DE5, 0x03006379, 0x03006735, 0x03006DD0}
out:write("x candidates after DOWN (must be unchanged):\n")
for _, a in ipairs(xs) do
  out:write(string.format("  %08X = %d (delta %d)\n", a, emu:read8(a), emu:read8(a) - 34))
end
out:write("y candidates after DOWN (must be +2 from their pre-DOWN values):\n")
for _, a in ipairs(ys) do
  out:write(string.format("  %08X = %d\n", a, emu:read8(a)))
end
out:close()
print("filter done")
