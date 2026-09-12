-- free_after_starter.lua — replay to the starter choice, YES, nickname NO,
-- then the 400-tap mash (rival_finish framework) until movement restores;
-- save the free anchor the moment the single-cell movement test passes.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/fas.log", "w")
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
-- walk to the LEFT ball (BULBASAUR, verified trigger: up1 + right2 + A)
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.RIGHT, 68); frames(40)
hold(C.GBA_KEY.A, 20); frames(250)
shot("/tmp/refprobe/fa00_confirm.png")
-- YES
hold(C.GBA_KEY.UP, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
-- nickname NO
hold(C.GBA_KEY.DOWN, 18); frames(40)
hold(C.GBA_KEY.A, 14); frames(300)
shot("/tmp/refprobe/fa01_claimed.png")
-- 400-tap mash in batches; after each batch run the single-cell movement
-- test (UP 1 cell); when the position byte changes, the event released.
for batch = 1, 12 do
  for i = 1, 34 do tap(C.GBA_KEY.A); frames(100) end
  local before = emu:read8(0x02021845)
  hold(C.GBA_KEY.UP, 34); frames(30)
  local after = emu:read8(0x02021845)
  emit("batch " .. batch .. ": y " .. before .. " -> " .. after)
  if after ~= before then
    emit("EVENT RELEASED at batch " .. batch)
    shot("/tmp/refprobe/fa02_free.png")
    emu:saveStateFile("/tmp/refprobe/lab_free2.ss1")
    shot("/tmp/refprobe/fa03_saved.png")
    break
  end
end
out:close()
print("free after starter done")
