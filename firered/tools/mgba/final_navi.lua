-- final_navi.lua — counter-feedback closed-loop: pallet anchor -> Oak
-- trigger (grid 12,1 = x'=26, y'=8) -> dialogue -> lab -> starter -> rival.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function px() return emu:read8(0x0200140C) end
local function py() return emu:read8(0x0202169B) end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/final.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/pallet2.ss1")
frames(30)
emit(string.format("start x'=%d y'=%d (grid ~6,8)", px(), py()))

-- EAST 6 cells: x' 20 -> 26
for _ = 1, 12 do
  hold(C.GBA_KEY.RIGHT, 34)
  emit(string.format("E x'=%d", px()))
  if px() >= 26 then break end
end
-- NORTH 7 cells: y' 1 -> 8  (triggers the Oak event on the last cell)
for _ = 1, 12 do
  hold(C.GBA_KEY.UP, 34)
  emit(string.format("N y'=%d", py()))
  if py() >= 8 then break end
end
frames(150)
shot("/tmp/refprobe/fn00_trigger.png")
-- Oak cutscene + walk to the lab: mash A through it all
for i = 1, 40 do
  tap(C.GBA_KEY.A); frames(140)
  if i % 8 == 0 then emit("mash " .. i) end
end
shot("/tmp/refprobe/fn01_lab.png")
-- inside the lab: walk to the middle ball (9,5) facing up, take SQUIRTLE
hold(C.GBA_KEY.UP, 204)     -- ~6 cells north
hold(C.GBA_KEY.RIGHT, 102)  -- ~3 cells east
hold(C.GBA_KEY.UP, 34)      -- face the balls
for i = 1, 16 do
  hold(C.GBA_KEY.A, 6); frames(140)
end
shot("/tmp/refprobe/fn02_starter.png")
for i = 1, 24 do
  tap(C.GBA_KEY.A); frames(140)
end
shot("/tmp/refprobe/fn03_rival.png")
for i = 1, 20 do
  hold(C.GBA_KEY.A, 6); frames(130)
end
shot("/tmp/refprobe/fn04.png")
emit("done")
out:close()
print("final navi done")
