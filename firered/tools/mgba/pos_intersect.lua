-- pos_intersect.lua — 4 rounds of DOWN 2-cell moves; keep bytes with +1 in
-- EVERY round (stable grid-y candidates).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
OUT = io.open("/tmp/refprobe/int.txt", "w")
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
local prev = emu:readRange(0x03000000, 0x8000)
local keep = nil
for round = 1, 6 do
  hold(C.GBA_KEY.DOWN, 68); frames(30)
  local cur = emu:readRange(0x03000000, 0x8000)
  local newkeep = {}
  if keep == nil then
    for i = 1, #prev do
      local d = (cur:byte(i) or 0) - (prev:byte(i) or 0)
      if d == 1 then newkeep[#newkeep+1] = 0x03000000 + i - 1 end
    end
  else
    for _, a in ipairs(keep) do
      local i = a - 0x03000000 + 1
      local d = (cur:byte(i) or 0) - (prev:byte(i) or 0)
      if d == 1 then newkeep[#newkeep+1] = a end
    end
  end
  keep = newkeep
  OUT:write("round " .. round .. ": " .. #keep .. "\n")
  prev = cur
end
for _, a in ipairs(keep) do OUT:write(string.format("Y %08X\n", a)) end
OUT:close()
print("intersect done: " .. #keep)
