local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/hist.txt", "w")
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
local a = emu:readRange(0x03000000, 0x8000)
hold(C.GBA_KEY.DOWN, 136); frames(30)
local b = emu:readRange(0x03000000, 0x8000)
local hist = {}
for i = 1, #a do
  local d = (b:byte(i) or 0) - (a:byte(i) or 0)
  if d ~= 0 then hist[d] = (hist[d] or 0) + 1 end
end
for d, c in pairs(hist) do out:write(string.format("delta %+d: %d bytes\n", d, c)) end
out:close()
print("hist done")
