-- chain_final.lua — awake -> Mom -> out -> Pallet -> Oak -> lab -> starter
-- (CHARMANDER) -> rival cutscene -> rival battle menu -> battle anchor ->
-- scan EWRAM for the CHARMANDER move pair (SCRATCH=10, GROWL=45 as u16s).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/cf.log", "w")
local function emit(s) out:write(s .. "\n"); out:flush() end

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
-- claim CHARMANDER
hold(C.GBA_KEY.UP, 238); frames(20)
hold(C.GBA_KEY.RIGHT, 102); frames(20)
hold(C.GBA_KEY.DOWN, 34)
hold(C.GBA_KEY.A, 14); frames(200)
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
-- skip nickname
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/cf00_claimed.png")
-- rival cutscene into the battle: long-A through everything
for i = 1, 120 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/cf01.png")
for i = 1, 60 do hold(C.GBA_KEY.A, 14); frames(80) end
shot("/tmp/refprobe/cf02_battle.png")
-- freeze at the battle menu
emu:saveStateFile("/tmp/refprobe/battle_anchor.ss1")
shot("/tmp/refprobe/cf03_saved.png")
emit("done")
out:close()
print("chain final done")
