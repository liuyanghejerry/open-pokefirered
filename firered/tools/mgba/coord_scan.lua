-- coord_scan.lua — differential EWRAM scan to locate the player's position
-- counters for closed-loop navigation (M365).
--
-- Method: load a savestate at a known spot, snapshot EWRAM (0x02000000,
-- 256 KiB), walk one cell in a direction, snapshot again, and keep the
-- bytes whose delta matches the move. Intersect over two moves to split
-- x from y.
--
-- VERIFIED THIS SESSION (Pallet Town, pallet2.ss1):
--   0202169B  changes -1 on RIGHT, +1 on DOWN  (an axis, polarity flipped
--             versus GBA screen axes; behaves like a north/west progress
--             counter — semantics NOT yet pinned)
--   0200140C  changes +1 on RIGHT, 0 on DOWN   (east axis candidate)
--   020245D5  drifts with movement (tertiary; unverified)
-- A full closed-loop walker still needs one calibration pass: stand on a
-- known event tile (e.g. the Oak trigger row) and record the values there,
-- then drive by "walk until value == target".
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function snap() return emu:readRange(0x02000000, 0x40000) end
local function diff(a, b)
  local s = {}
  for i = 1, #a do s[#s+1] = (b:byte(i) or 0) - (a:byte(i) or 0) end
  return s
end

local ss = arg and arg[1] or "/tmp/refprobe/pallet2.ss1"
emu:loadStateFile(ss)
frames(30)
local s1 = snap()
emu:addKey(C.GBA_KEY.RIGHT); frames(34); emu:clearKey(C.GBA_KEY.RIGHT); frames(12)
local s2 = snap()
emu:addKey(C.GBA_KEY.UP); frames(34); emu:clearKey(C.GBA_KEY.UP); frames(12)
local s3 = snap()
local d1, d2 = diff(s1, s2), diff(s2, s3)
local out = io.open("/tmp/refprobe/coord_hits.txt", "w")
out:write("x candidates (+1 RIGHT, 0 UP):\n")
for i = 1, #d1 do
  if d1[i] == 1 and d2[i] == 0 then out:write(string.format("  %08X\n", 0x02000000 + i - 1)) end
end
out:write("y candidates (0 RIGHT, -1 UP):\n")
for i = 1, #d1 do
  if d1[i] == 0 and d2[i] == -1 then out:write(string.format("  %08X\n", 0x02000000 + i - 1)) end
end
out:close()
print("coord scan written")
