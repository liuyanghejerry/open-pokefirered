-- party_scan.lua — which oracle savestates carry a live party (M649).
-- gPlayerParty is a plain EWRAM static (visual.lua's PARTY_SLOT0,
-- field_player_avatar.c) and the level/hp/maxHP live in the clear at +0x54.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local out = assert(io.open("/tmp/refprobe/party_scan.txt", "w"))
local P = 0x02024284
local dir = "/tmp/vo-m648b/states"
local p = io.popen("ls " .. dir .. "/*.ss1 2>/dev/null")
for path in p:lines() do
  emu:loadStateFile(path)
  frames(2)
  local lv = emu:read8(P + 0x54)
  local hp = emu:read16(P + 0x56)
  local mx = emu:read16(P + 0x58)
  local l2 = emu:read8(P + 0x64 + 0x54)
  local line = path:match("([^/]+)$")
  if lv ~= 0 or hp ~= 0 or mx ~= 0 then
    out:write(string.format("%-28s slot0 lv=%3d hp=%3d/%3d  slot1 lv=%3d\n", line, lv, hp, mx, l2))
  end
end
p:close()
out:close()
print("party scan done")
