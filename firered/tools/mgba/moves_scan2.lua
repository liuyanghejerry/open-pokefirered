-- moves_scan2.lua — rescan with the correct pair: TACKLE(33) + GROWL(45),
-- u16 slots 2 bytes apart, in EWRAM+IWRAM.
local function frames(n) for _ = 1, n do emu:runFrame() end end
OUT = io.open("/tmp/refprobe/mv2.txt", "w")
emu:loadStateFile("/tmp/refprobe/battle_menu.ss1")
frames(30)
local regions = {}
for i = 0, 7 do regions[#regions+1] = {0x02000000 + i * 0x8000, 0x8000} end
regions[#regions+1] = {0x03000000, 0x8000}
local TACKLE, GROWL = 33, 45
local n = 0
for _, r in ipairs(regions) do
  local data = emu:readRange(r[1], r[2])
  for i = 1, #data - 3 do
    if data:byte(i) == TACKLE and data:byte(i+1) == 0
       and data:byte(i+2) == GROWL and data:byte(i+3) == 0 then
      OUT:write(string.format("%08X (u16 moves[0]=TACKLE, moves[1]=GROWL)\n",
        r[1] + i - 1))
      n = n + 1
    end
  end
end
OUT:write("total: " .. n .. "\n")
OUT:close()
print("scan2 done: " .. n)
