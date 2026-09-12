local function frames(n) for _ = 1, n do emu:runFrame() end end
local function px() return emu:read8(0x0200140C) end
local function py() return emu:read8(0x0202169B) end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/p2.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/pallet2.ss1")
frames(30)
emit(string.format("start x'=%d y'=%d", px(), py()))

hold(C.GBA_KEY.DOWN, 34)          -- hop off the porch
frames(60)
emit(string.format("after hop x'=%d y'=%d", px(), py()))

for i = 1, 12 do                  -- east 5 cells: x' 21 -> 26
  hold(C.GBA_KEY.RIGHT, 34)
  emit(string.format("E x'=%d", px()))
  if px() >= 26 then break end
end
for i = 1, 14 do                  -- south then north along column 12 to y=1
  hold(C.GBA_KEY.DOWN, 34)
  emit(string.format("S y'=%d", py()))
  if py() >= 8 then break end
end
for i = 1, 14 do
  hold(C.GBA_KEY.UP, 34)
  emit(string.format("N y'=%d", py()))
  if py() <= 1 and py() >= 0 then if py() == 1 then break end end
  if py() == 0 then break end
end
frames(120)
shot("/tmp/refprobe/p200.png")
-- Oak cutscene -> lab -> starter -> rival: mash through everything
for i = 1, 40 do tap(C.GBA_KEY.A); frames(140) end
shot("/tmp/refprobe/p201.png")
hold(C.GBA_KEY.UP, 238); hold(C.GBA_KEY.RIGHT, 102); hold(C.GBA_KEY.UP, 34)
for i = 1, 14 do hold(C.GBA_KEY.A, 6); frames(140) end
shot("/tmp/refprobe/p202_starter.png")
for i = 1, 40 do tap(C.GBA_KEY.A); frames(130) end
shot("/tmp/refprobe/p203_rival.png")
emit("done")
out:close()
print("done")
