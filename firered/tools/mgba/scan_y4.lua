-- scan_y4.lua — DOWN 4 cells (136 frames): find bytes with exactly +4.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
OUT = io.open("/tmp/refprobe/y4.txt", "w")
emu:loadStateFile("/tmp/refprobe/lab_end.ss1")   -- free inside 1F
frames(60)
local a = emu:readRange(0x02000000, 0x40000)
hold(C.GBA_KEY.DOWN, 136); frames(30)
local b = emu:readRange(0x02000000, 0x40000)
local hits = {}
for i = 1, #a do
  local d = (b:byte(i) or 0) - (a:byte(i) or 0)
  if d == 4 then hits[#hits+1] = 0x02000000 + i - 1 end
end
OUT:write("y +4 candidates: " .. #hits .. "\n")
for _, h in ipairs(hits) do OUT:write(string.format("  %08X\n", h)) end
OUT:close()
print("done: " .. #hits)
