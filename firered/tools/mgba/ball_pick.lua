local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
for _ = 1, 7 do hold(C.GBA_KEY.DOWN, 18) end
for _ = 1, 8 do
  hold(C.GBA_KEY.LEFT, 18)
  hold(C.GBA_KEY.DOWN, 18)
end
frames(200)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 238)
frames(150)
-- page to "Which one will you choose" (44 long-A)
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/cb00.png")
-- after the prompt the player is free: right 1 cell (under the balls), face up, A
hold(C.GBA_KEY.RIGHT, 34)
shot("/tmp/refprobe/cb01_under.png")
hold(C.GBA_KEY.A, 14); frames(150)
shot("/tmp/refprobe/cb02_ask.png")
-- YES: top option
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/cb03_taken.png")
-- rival cutscene into battle: long-A through everything
for i = 1, 90 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/cb04_battle.png")
-- freeze at the battle menu as the per-move capture anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/cb05_saved.png")
print("done")
