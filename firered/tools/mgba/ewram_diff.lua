-- ewram_diff.lua — diff the EWRAM snapshot of two savestates (same map,
-- same spot, only the dialogue/script page advanced) to find the
-- story-state bytes that lock the door script.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function snap() return emu:readRange(0x02000000, 0x40000) end

emu:loadStateFile("/tmp/refprobe/lab_end.ss1")
frames(600)          -- let transient animation settle
local A = snap()
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(600)
local B = snap()

local out = io.open("/tmp/refprobe/ewram_diff.txt", "w")
local n = 0
for i = 1, #A do
  if A:byte(i) ~= B:byte(i) then
    n = n + 1
    out:write(string.format("%08X: %d -> %d\n", 0x02000000 + i - 1, A:byte(i), B:byte(i)))
  end
end
out:write(string.format("total changed bytes: %d\n", n))
out:close()
print("diff done, changed=" .. n)
