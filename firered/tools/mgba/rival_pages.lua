-- rival_pages.lua — replay to the rival entrance, then page through his
-- dialogue with one shot PER PAGE to find where the script stalls.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/rp.log", "w")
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
for i = 1, 44 do hold(C.GBA_KEY.A, 14); frames(60) end
-- claim sequence
hold(C.GBA_KEY.A, 14); frames(150)
hold(C.GBA_KEY.LEFT, 34)
hold(C.GBA_KEY.A, 14); frames(150)
hold(C.GBA_KEY.LEFT, 34)
hold(C.GBA_KEY.A, 14); frames(200)
-- YES
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
-- nickname NO
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/rp00_entrance.png")
-- page through the rival dialogue ONE PAGE PER SHOT (tap A only, long wait)
for i = 1, 60 do
  tap(C.GBA_KEY.A); frames(150)
  shot(string.format("/tmp/refprobe/rpg_%02d.png", i))
end
shot("/tmp/refprobe/rp_end.png")
out:close()
print("rival pages done")
