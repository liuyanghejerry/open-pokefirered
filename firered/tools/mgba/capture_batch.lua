-- capture_batch.lua — loop-capture GROWL(45)/TACKLE(33)/EMBER(52): per move,
-- reload the battle menu, patch moves[0], fight, capture 120 frames.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local moves = { {45, "GROWL"}, {33, "TACKLE"}, {52, "EMBER"} }
for _, m in ipairs(moves) do
  local id, name = m[1], m[2]
  emu:loadStateFile("/tmp/refprobe/battle_menu.ss1")
  frames(30)
  emu:write8(0x02023BF0, id % 256)
  emu:write8(0x02023BF0 + 1, 0)
  tap(C.GBA_KEY.A); frames(150)          -- FIGHT menu
  tap(C.GBA_KEY.A); frames(60)           -- move 1
  for i = 1, 120 do
    frames(2)
    shot(string.format("/tmp/refprobe/cap_%s_f%03d.png", name, i))
  end
  -- skip through the post-move dialogue to return to the menu for the next
  for i = 1, 30 do tap(C.GBA_KEY.A); frames(60) end
end
print("batch capture done")
