-- capture_scratch.lua — first capture: load the battle menu, patch
-- moves[0] = SCRATCH, open FIGHT, pick move 1, and capture EVERY frame of
-- the move animation into /tmp/refprobe/scratch/.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/sc.log", "w")
local function emit(s) out:write(s .. "\n"); out:flush() end

emu:loadStateFile("/tmp/refprobe/battle_menu.ss1")
frames(30)
-- patch moves[0] = SCRATCH (10) at 02023BF0
emu:write8(0x02023BF0, 10)
emu:write8(0x02023BF0 + 1, 0)
-- open the FIGHT menu and pick the first move
tap(C.GBA_KEY.A); frames(150)          -- FIGHT menu
shot("/tmp/refprobe/sc_menu.png")
tap(C.GBA_KEY.A); frames(60)           -- pick move 1
-- capture: 240 frames at 1-shot-every-2
for i = 1, 120 do
  frames(2)
  shot(string.format("/tmp/refprobe/scratch/f%03d.png", i))
end
emit("captured 120")
out:close()
print("scratch capture done")
