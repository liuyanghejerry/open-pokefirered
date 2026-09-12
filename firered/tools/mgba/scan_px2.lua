-- scan_px2.lua — pixel-mode: walking 2 cells moves the sprite 32 px, so the
-- x pixel byte gains +32 on RIGHT and the y pixel byte loses 32 on UP... but
-- sprite coords are often x = 8 + grid*16. Simplest: watch bytes that gain
-- exactly 32 on RIGHT 68 frames.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/px2.txt", "w")
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
local base = 0x02000000
local a = emu:readRange(base, 0x40000)
hold(C.GBA_KEY.RIGHT, 68); frames(20)
local b = emu:readRange(base, 0x40000)
local hits = {}
for i = 1, #a do
  local d = (b:byte(i) or 0) - (a:byte(i) or 0)
  if d == 32 then hits[#hits+1] = base + i - 1 end
end
out:write("RIGHT 2 cells: +32 bytes:\n")
for _, h in ipairs(hits) do out:write(string.format("  %08X\n", h)) end
out:close()
print("px2 done")
