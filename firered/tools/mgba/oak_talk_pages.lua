-- oak_talk_pages.lua — from lab_moved.ss1: walk toward the south exit to
-- trigger the Oak chase dialogue, then page through it one shot per tap
-- (long waits so the typewriter finishes each page).
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/ot.log", "w")
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end

emu:loadStateFile("/tmp/refprobe/lab_moved.ss1")
frames(60)
shot("/tmp/refprobe/ot00_start.png")
-- walk toward the south exit to trigger the Oak chase
hold(C.GBA_KEY.DOWN, 136); frames(30)
shot("/tmp/refprobe/ot01_chase.png")
-- page through the whole chase dialogue: one tap, long wait, one shot each
for i = 1, 50 do
  tap(C.GBA_KEY.A); frames(160)
  shot(string.format("/tmp/refprobe/ot2_%02d.png", i))
end
shot("/tmp/refprobe/ot_end.png")
emu:saveStateFile("/tmp/refprobe/oak_done.ss1")
shot("/tmp/refprobe/ot_saved.png")
out:close()
print("oak talk pages done")
