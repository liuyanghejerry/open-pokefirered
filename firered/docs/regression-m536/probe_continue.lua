-- run 2: CONTINUE into the poked save (Route 12, two party members), talk to the
-- Young Couple, and page the double battle's intro — a shot per tap, so the
-- action menu's frame can be picked out.
local KEYS = { A = C.GBA_KEY.A, B = C.GBA_KEY.B, START = C.GBA_KEY.START,
  UP = C.GBA_KEY.UP, DOWN = C.GBA_KEY.DOWN, LEFT = C.GBA_KEY.LEFT, RIGHT = C.GBA_KEY.RIGHT }
local function run(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); run(n); emu:clearKey(k) end
local function shot(p) run(1); emu:screenshot(p) end
run(1900)
hold(KEYS.START, 8); run(150)
shot("/tmp/m536-probe/q-0-menu.png")
hold(KEYS.DOWN, 4); run(20)
hold(KEYS.UP, 4); run(20)
hold(KEYS.A, 4); run(300)
shot("/tmp/m536-probe/q-1-loading.png")
run(300)
shot("/tmp/m536-probe/q-2-overworld.png")
hold(KEYS.UP, 4); run(30)
shot("/tmp/m536-probe/q-3-bump.png")
hold(KEYS.A, 4); run(120)
shot("/tmp/m536-probe/q-4-talk.png")
-- The "Previously on your quest" load pages, then the landing.
for i = 1, 12 do
  hold(KEYS.A, 4); run(120)
  shot(string.format("/tmp/m536-probe/q-p%02d.png", i))
end
run(300)
shot("/tmp/m536-probe/q-5-landed.png")
run(300)
shot("/tmp/m536-probe/q-6-settled.png")
hold(KEYS.UP, 4); run(30)
shot("/tmp/m536-probe/q-7-bump.png")
hold(KEYS.A, 4); run(150)
shot("/tmp/m536-probe/q-8-talk.png")
for i = 1, 14 do
  hold(KEYS.A, 4); run(84)
  shot(string.format("/tmp/m536-probe/q-t%02d.png", i))
end
print("done")
