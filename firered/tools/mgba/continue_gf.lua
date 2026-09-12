local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
emu:loadStateFile("/tmp/refprobe/gfs_24.ss1")
frames(30)
shot("/tmp/refprobe/cg00.png")
for i = 1, 50 do
  hold(C.GBA_KEY.A, 14); frames(80)
  if i % 5 == 0 then shot(string.format("/tmp/refprobe/cg_%02d.png", i)) end
end
shot("/tmp/refprobe/cg_end.png")
print("continue done")
