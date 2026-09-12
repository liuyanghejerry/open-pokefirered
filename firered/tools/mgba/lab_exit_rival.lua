-- lab_exit_rival.lua — full chain: awake -> Mom dialogue -> out to Pallet ->
-- Oak trigger -> back into the lab -> take CHARMANDER -> walk to the south
-- exit where the rival blocks and the first battle starts.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/lr.log", "w")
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
-- through the lab intro to "Which one will you choose"
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
shot("/tmp/refprobe/lr00_choose.png")
-- walk to the middle ball and take it
hold(C.GBA_KEY.UP, 238); frames(20)
hold(C.GBA_KEY.RIGHT, 102); frames(20)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.A, 14); frames(200)
shot("/tmp/refprobe/lr01_ask.png")
-- YES (top)
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/lr02_taken.png")
-- nickname skip: DOWN + A (NO)
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
-- rival cutscene: long-A through
for i = 1, 80 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/lr03_rival_done.png")
-- walk SOUTH to the lab exit: the rival blocks and the first battle starts
hold(C.GBA_KEY.DOWN, 136); frames(60)
shot("/tmp/refprobe/lr04_blocked.png")
-- battle intro: mash A through to the battle menu
for i = 1, 40 do tap(C.GBA_KEY.A); frames(120) end
shot("/tmp/refprobe/lr05_battle_menu.png")
-- freeze at the battle menu as the per-move capture anchor
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/lr06_saved.png")
emit("done")
out:close()
print("lab exit rival done")
