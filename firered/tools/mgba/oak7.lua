-- oak3.lua — full run: awake -> out of the house -> east/north to the Oak
-- trigger row -> dialogue -> (scripted walk to the lab).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/oak3.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end
local function shot(p) frames(1); emu:screenshot(p); emit("shot " .. p) end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(300)
-- 1F: Mom stands at (8,4); go face her and clear her opening dialogue
hold(C.GBA_KEY.LEFT, 36); hold(C.GBA_KEY.DOWN, 36); hold(C.GBA_KEY.UP, 6)
for _ = 1, 8 do tap(C.GBA_KEY.A); frames(140) end                                    -- warp to 1F
for _ = 1, 7 do hold(C.GBA_KEY.DOWN, 18) end   -- hug the south row
for _ = 1, 8 do hold(C.GBA_KEY.LEFT, 18) end   -- cross the door tiles -> out
frames(200)
shot("/tmp/refprobe/o3_00_out.png")
emit("outside; step off the porch then head east")
hold(C.GBA_KEY.LEFT, 38)
hold(C.GBA_KEY.DOWN, 48)
hold(C.GBA_KEY.RIGHT, 178)                     -- x ~1 -> ~12
hold(C.GBA_KEY.UP, 98)                         -- up 6 cells
hold(C.GBA_KEY.UP, 18)                         -- one more to the trigger row
frames(150)
shot("/tmp/refprobe/o3_01_trigger.png")
-- Oak cutscene: mash through, the script walks both into the lab
for i = 1, 30 do tap(C.GBA_KEY.A); frames(150) end
shot("/tmp/refprobe/o3_02.png")
for i = 1, 20 do tap(C.GBA_KEY.A); frames(150) end
shot("/tmp/refprobe/o3_03.png")
emit("done")
out:close()
print("oak3 done")
