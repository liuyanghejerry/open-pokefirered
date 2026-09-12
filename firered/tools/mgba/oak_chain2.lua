-- oak_chain.lua — replay to the Oak grass warning, then mash through the
-- scripted walk back to the lab, take the starter, and hold at the rival
-- battle menu.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/oc.log", "w")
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
hold(C.GBA_KEY.UP, 306)
frames(300)
-- Oak warning fired: mash through (he walks you back to the lab)
for i = 1, 60 do
  hold(C.GBA_KEY.A, 14); frames(90)
  if i % 10 == 0 then shot(string.format("/tmp/refprobe/oc_%02d.png", i)) end
end
shot("/tmp/refprobe/oc_lab.png")
-- in the lab: stand one cell below the middle ball (9,5), face up, take it
hold(C.GBA_KEY.UP, 238); hold(C.GBA_KEY.RIGHT, 102); hold(C.GBA_KEY.DOWN, 34)
for i = 1, 12 do hold(C.GBA_KEY.A, 14); frames(130) end
shot("/tmp/refprobe/oc_starter.png")
-- rival cutscene then the first battle: keep mashing
for i = 1, 70 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/oc_rival_battle.png")
-- freeze at the battle menu
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/oc_saved.png")
print("oak chain done")
