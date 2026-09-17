-- state_scan.lua — what each oracle savestate holds (map, position, party).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local out = assert(io.open("/tmp/refprobe/state_scan.txt", "w"))
local dir = os.getenv("SS_DIR") or "/tmp/vo-m648b/states"
local p = io.popen("ls " .. dir .. "/*.ss1 2>/dev/null")
for path in p:lines() do
  emu:loadStateFile(path)
  frames(2)
  local sb = 0
  for _, a in ipairs({0x03005008, 0x0300500C}) do
    local q = emu:read32(a)
    if q >= 0x02000000 and q < 0x02040000 then sb = q break end
  end
  local line = path:match("([^/]+)$")
  if sb == 0 then
    out:write(line .. "  no saveblock\n")
  else
    local x = emu:read16(sb) ; local y = emu:read16(sb + 2)
    local g = emu:read8(sb + 4) & 0xFF ; local n = emu:read8(sb + 5) & 0xFF
    local cnt = emu:read8(sb + 0x34)
    local spec = emu:read16(sb + 0x38 + 0x08)  -- species lives in the growth substruct; rough
    out:write(string.format("%-28s map=%d.%d pos=(%3d,%3d) tile=(%2d,%2d) partyCount=%2d first=%04X\n",
      line, g, n, x, y, x//16, y//16, cnt, spec))
  end
  out:flush()
end
p:close()
out:close()
print("scan done")
