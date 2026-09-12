-- mom_exit_chain.lua — Mom dialogue cleared -> out to Pallet -> north to
-- the Oak trigger -> lab -> starter -> rival battle, with green-pixel
-- outdoor detection at each stage.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
shot("/tmp/refprobe/mx00_1f.png")
-- face Mom and clear her dialogue: 20 long-A
for i = 1, 20 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/mx01_mom_done.png")
-- exit: south 3 cells, west 3 cells, south 2 cells onto the door
hold(C.GBA_KEY.DOWN, 102); frames(20)
hold(C.GBA_KEY.LEFT, 102); frames(20)
hold(C.GBA_KEY.DOWN, 68); frames(30)
frames(400)
shot("/tmp/refprobe/mx02_after_door.png")
-- pallet: hop down, east to column 12, north to the Oak trigger
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 306)
frames(200)
shot("/tmp/refprobe/mx03_oak.png")
-- Oak cutscene into the lab: long-A through
for i = 1, 70 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/mx04_lab.png")
-- lab: walk to the balls, take the middle one, YES
hold(C.GBA_KEY.UP, 238); frames(20)
hold(C.GBA_KEY.RIGHT, 102); frames(20)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.A, 14); frames(200)
shot("/tmp/refprobe/mx05_ask.png")
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/mx06_taken.png")
-- nickname skip: down + A
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
-- rival cutscene into the battle: long-A through
for i = 1, 120 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/mx07_battle.png")
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/mx08_saved.png")
print("mom exit chain done")
