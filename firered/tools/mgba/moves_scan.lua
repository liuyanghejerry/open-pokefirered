-- moves_scan.lua — in-battle: EWRAM differential scan for the player's
-- CHARMANDER move pair. Player CHARMANDER Lv5 knows SCRATCH + GROWL
-- (FRLG move ids: SCRATCH=10, GROWL=45). Scan for u16 pairs (10,45) in
-- EWRAM and IWRAM.
local function frames(n) for _ = 1, n do emu:runFrame() end end
OUT = io.open("/tmp/refprobe/mv.txt", "w")
emu:loadStateFile("/tmp/refprobe/battle_menu.ss1")
frames(30)
local regions = {}
for i = 0, 7 do regions[#regions+1] = {0x02000000 + i * 0x8000, 0x8000} end
regions[#regions+1] = {0x03000000, 0x8000}
local SCRATCH, GROWL = 10, 45
local n = 0
for _, r in ipairs(regions) do
  local data = emu:readRange(r[1], r[2])
  for i = 1, #data - 3 do
    local lo = data:byte(i)
    local hi = data:byte(i+1)
    if lo == SCRATCH and hi == 0 then
      -- u16 candidate SCRATCH: check the next u16 slot (2 or 4 bytes later)
      for _, step in ipairs({2, 4, 8}) do
        local lo2 = data:byte(i + step)
        local hi2 = data:byte(i + step + 1)
        if lo2 == GROWL and hi2 == 0 then
          OUT:write(string.format("%08X: u16 SCRATCH, +%d: u16 GROWL\n",
            r[1] + i - 1, step))
          n = n + 1
        end
      end
    end
  end
end
OUT:write("total pairs: " .. n .. "\n")
OUT:close()
print("moves scan done: " .. n)
