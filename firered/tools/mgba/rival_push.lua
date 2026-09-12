local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/battle_anchor.ss1")
frames(60)
shot("/tmp/refprobe/rp00.png")
-- long-press A through the whole Oak intro + starter confirm + rival cutscene
for i = 1, 80 do
  hold(C.GBA_KEY.A, 14); frames(90)
  if i % 5 == 0 then
    shot(string.format("/tmp/refprobe/rp_%02d.png", i))
  end
end
shot("/tmp/refprobe/rp_end.png")
-- at the rival battle menu (FIGHT highlighted): press A to attack
hold(C.GBA_KEY.A, 10); frames(200)
shot("/tmp/refprobe/rp_fight.png")
print("rival push done")
