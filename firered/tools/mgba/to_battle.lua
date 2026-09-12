-- to_battle.lua — from awake: full NEW GAME replay -> 1F free -> out to
-- Pallet -> north to Route 1 -> walk the grass until a wild encounter ->
-- freeze it as the per-move capture anchor.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/tb.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
-- NEW GAME replay (verified): naming screens already handled in this path
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)                                   -- 1F landing (7,4)
-- 1F free (Mom gave the SAVE hint earlier in this state): exit south-west
for _ = 1, 7 do hold(C.GBA_KEY.DOWN, 18) end  -- hug the south row
for _ = 1, 8 do hold(C.GBA_KEY.LEFT, 18); hold(C.GBA_KEY.DOWN, 18) end
frames(400)                                   -- warp outside
shot("/tmp/refprobe/tb00_pallet.png")
emit("outside")
-- Pallet: east to column 12, north to Route 1
hold(C.GBA_KEY.DOWN, 34)                      -- off the porch
hold(C.GBA_KEY.RIGHT, 204)                    -- 6 cells east
hold(C.GBA_KEY.UP, 306)                       -- 9 cells north (exit at y=0)
frames(300)
shot("/tmp/refprobe/tb01_route1.png")
-- Route 1 grass: walk north/west through the tall grass to trigger a wild
-- encounter (high rate). Hold UP / LEFT in chunks, shot each chunk.
for i = 1, 14 do
  hold(C.GBA_KEY.UP, 68)
  shot(string.format("/tmp/refprobe/tb1_%02d.png", i))
  hold(C.GBA_KEY.LEFT, 34)
  shot(string.format("/tmp/refprobe/tb2_%02d.png", i))
  frames(30)
end
shot("/tmp/refprobe/tb99_final.png")
emit("route walk done")
out:close()
print("to_battle done")
