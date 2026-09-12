-- sprite_calib.lua — locate the player's x/y fields inside gSprites[0]
-- (base 0x020206E0, struct size 0x44): walk RIGHT then DOWN, diff the
-- struct bytes each time.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local function shot(p) frames(1); emu:screenshot(p) end
local out = io.open("/tmp/refprobe/spr.txt", "w")
local function emit(s) out:write(s .. "\n"); out:flush() end

emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)                       -- 1F landing
local base = 0x020206E0
local a = emu:readRange(base, 0x44)
hold(C.GBA_KEY.RIGHT, 68); frames(30)
local b = emu:readRange(base, 0x44)
hold(C.GBA_KEY.DOWN, 68); frames(30)
local c = emu:readRange(base, 0x44)

local function d(x, y, i) return (y:byte(i) or 0) - (x:byte(i) or 0) end
for i = 1, 0x44 do
  local d1 = d(a, b, i)
  local d2 = d(b, c, i)
  if d1 ~= 0 or d2 ~= 0 then
    emit(string.format("off=%02X  dRIGHT=%+d dDOWN=%+d", i - 1, d1, d2))
  end
end
out:close()
print("sprite calib done")
