-- mom_full_chain.lua — from awake: clear Mom's dialogue (incl. SAVE hint),
-- exit the house, trigger Oak at Pallet north, walk into the lab, take the
-- middle starter, and hold at the rival battle.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/mfc.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
-- downstairs to 1F
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
shot("/tmp/refprobe/mfc00_1f.png")
-- to Mom (west 2, south 1) and clear her dialogue with long-A
hold(C.GBA_KEY.LEFT, 68); hold(C.GBA_KEY.DOWN, 34)
for i = 1, 18 do
  hold(C.GBA_KEY.A, 20); frames(160)
  if i % 4 == 0 then shot(string.format("/tmp/refprobe/mfc_%02d.png", i)) end
end
shot("/tmp/refprobe/mfc10_mom_done.png")
-- exit: hug the south row then west onto the door tiles
for _ = 1, 7 do hold(C.GBA_KEY.DOWN, 18) end
for _ = 1, 8 do
  hold(C.GBA_KEY.LEFT, 18)
  hold(C.GBA_KEY.DOWN, 18)
end
frames(400)
shot("/tmp/refprobe/mfc11_pallet.png")
-- Pallet: hop down, east to column 12, north to the Oak trigger
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 238)
hold(C.GBA_KEY.UP, 34)
frames(150)
shot("/tmp/refprobe/mfc12_oak.png")
-- Oak cutscene -> scripted walk into the lab: long-A mash
for i = 1, 60 do hold(C.GBA_KEY.A, 14); frames(100) end
shot("/tmp/refprobe/mfc13_lab.png")
-- lab: north to the balls, east to the middle ball, face up, take it
hold(C.GBA_KEY.UP, 238)
hold(C.GBA_KEY.RIGHT, 102)
hold(C.GBA_KEY.UP, 34)
for i = 1, 14 do hold(C.GBA_KEY.A, 14); frames(140) end
shot("/tmp/refprobe/mfc14_starter.png")
-- rival cutscene -> battle: keep mashing
for i = 1, 60 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/mfc15_battle.png")
-- freeze the battle as the per-move capture anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/mfc16_saved.png")
emit("done")
out:close()
print("mom chain done")
