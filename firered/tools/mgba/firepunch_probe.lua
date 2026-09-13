-- firepunch_probe.lua — frame-by-frame visual + state probe for FIRE_PUNCH.
-- Screenshots every frame across the animation window plus per-frame reads
-- of the anim-window candidate bytes.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end

emu:loadStateFile("/tmp/refprobe/battle_menu.ss1")
frames(30)
emu:write8(0x02023BF0, 7)   -- FIRE_PUNCH
emu:write8(0x02023BF0 + 1, 0)
tap(C.GBA_KEY.A); frames(150)
tap(C.GBA_KEY.A)

local cands = {0x02037EE1, 0x02022BCA, 0x0202287A, 0x02023D6C, 0x02023D4C, 0x02024005}
local out = io.open("/tmp/refprobe/firepunch_state.txt", "w")
for f = 1, 280 do
  local row = string.format("%d", f)
  for _, a in ipairs(cands) do
    row = row .. string.format(" %02X", emu:read8(a))
  end
  out:write(row .. "\n")
  emu:screenshot(string.format("/tmp/refprobe/fp/fp_f%03d.png", f))
  emu:runFrame()
end
out:close()
print("firepunch probe done")
