local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/yv.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end
local function yv() return emu:read8(0x03005FFC) end
local function xv() return emu:read8(0x0300600D) end

emu:loadStateFile("/tmp/refprobe/pallet2.ss1")
frames(30)
emit(string.format("start x=%d y=%d", xv(), yv()))
-- walk north cell by cell, log y each step; Oak row should cap/trigger
for i = 1, 10 do
  hold(C.GBA_KEY.UP, 34)
  emit(string.format("N%d x=%d y=%d", i, xv(), yv()))
  if yv() <= 2 then break end
end
frames(60)
shot("/tmp/refprobe/yv_end.png")
-- mash A in case the Oak cutscene fired
for i = 1, 40 do tap(C.GBA_KEY.A); frames(140) end
shot("/tmp/refprobe/yv_after.png")
emit("done")
out:close()
print("done")
