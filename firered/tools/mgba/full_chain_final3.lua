-- full_chain_final.lua — one atomic run: Mom dialogue -> exit house ->
-- Pallet -> north to the Oak trigger -> cutscene back to the lab -> take
-- the middle starter (YES) -> rival cutscene -> rival battle menu ->
-- save the battle anchor.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/fc2.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
-- down to 1F
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
shot("/tmp/refprobe/fz00_1f.png")
-- Mom dialogue: west 2, south 1, then long-A through her pages
hold(C.GBA_KEY.LEFT, 68); hold(C.GBA_KEY.DOWN, 34)
for i = 1, 30 do hold(C.GBA_KEY.A, 14); frames(90) end
shot("/tmp/refprobe/fz01_mom_done.png")
-- exit the house: south row then west onto the door tile (5,8)
for _ = 1, 7 do hold(C.GBA_KEY.DOWN, 18) end
for _ = 1, 8 do
  hold(C.GBA_KEY.LEFT, 18)
  hold(C.GBA_KEY.DOWN, 18)
end
frames(400)
-- step onto the doormat: west onto the warp tile, twice for safety
hold(C.GBA_KEY.LEFT, 18); frames(60)
hold(C.GBA_KEY.LEFT, 18); frames(120)
hold(C.GBA_KEY.DOWN, 18); frames(120)
shot("/tmp/refprobe/fzA.png")
frames(300)
shot("/tmp/refprobe/fzB.png")
shot("/tmp/refprobe/fz02_pallet.png")
-- Pallet: hop down, east to column 12, north to the Oak trigger
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.RIGHT, 204)
hold(C.GBA_KEY.UP, 238)
hold(C.GBA_KEY.UP, 34)
frames(150)
shot("/tmp/refprobe/fz03_oak_trigger.png")
-- Oak cutscene: he walks you back to the lab; long-A through
for i = 1, 60 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/fz04_lab.png")
-- ball interaction: walk to the middle ball, face up, A -> YES
hold(C.GBA_KEY.UP, 238); frames(20)
hold(C.GBA_KEY.RIGHT, 102); frames(20)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.A, 14); frames(250)
shot("/tmp/refprobe/fz05_ask.png")
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/fz06_taken.png")
-- nickname skip: down + A
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
-- rival cutscene into the first battle: long-A through
for i = 1, 100 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/fz07_battle.png")
-- freeze at the battle menu as the per-move anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/fz08_saved.png")
out:close()
print("full chain final done")
