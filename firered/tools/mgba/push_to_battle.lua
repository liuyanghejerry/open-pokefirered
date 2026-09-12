-- push_to_battle.lua — from the rival-intercept dialogue state: tap A
-- through the whole cutscene (rival takes Squirtle, taunts, battle intro),
-- detect the battle screen, and save the anchor at the battle menu.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/ptb.log", "w")
local function emit(s) out:write(s .. "\n"); out:flush() end

emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
-- long mash through the whole cutscene
for i = 1, 300 do
  tap(C.GBA_KEY.A); frames(110)
  if i % 25 == 0 then
    shot(string.format("/tmp/refprobe/ptb_%03d.png", i))
    emit("tap " .. i)
  end
end
shot("/tmp/refprobe/ptb_end.png")
emu:saveStateFile("/tmp/refprobe/battle_menu.ss1")
shot("/tmp/refprobe/ptb_saved.png")
out:close()
print("push to battle done")
