-- grand_final.lua — full chain: awake -> Mom -> out -> Pallet -> Oak ->
-- lab -> choose the middle starter -> rival cutscene -> rival battle ->
-- freeze at the battle menu and save the anchor.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/gf.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
for _ = 1, 7 do hold(C.GBA_KEY.DOWN, 18) end
for _ = 1, 8 do
  hold(C.GBA_KEY.LEFT, 18)
  hold(C.GBA_KEY.DOWN, 18)
end
frames(400)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 238)
hold(C.GBA_KEY.UP, 34)
frames(150)
shot("/tmp/refprobe/gf00_oak.png")
-- Oak cutscene: long-A through to "Which one will you choose"
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/gf01_choose.png")
-- after the question the player is free: walk UP to the middle ball, face up, A
hold(C.GBA_KEY.UP, 34); frames(30)
hold(C.GBA_KEY.A, 20); frames(250)
shot("/tmp/refprobe/gf02_confirm.png")
-- YES (top) + A
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/gf03_taken.png")
-- rival cutscene then the battle: long-A mash
for i = 1, 100 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/gf04_battle.png")
-- freeze at the battle menu
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/gf05_saved.png")
emit("done")
out:close()
print("grand final done")
