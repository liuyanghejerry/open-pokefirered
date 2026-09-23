-- lag_cal3.lua (M896): confirm the screenshot is a *snapshot* of the video
-- state left by the last runFrame (and that a write between frames only shows
-- up after the next runFrame). Together with lag_cal2.lua (the first shot
-- after a between-frames VRAM write already carries it) this pins the
-- screenshot-vs-frame semantics: shot after runFrame k == the pixels of the
-- frame that just ran (no lag).
--
-- Usage (cwd = firered/tools/mgba):
--   /tmp/mgba-headless /tmp/vo-states/rom.gba /tmp/m896/lag_cal3.lua

local OUT = io.open("/tmp/m896/lag_cal3.log", "w")
local function emit(s)
  OUT:write(string.format("f=%d %s\n", emu:currentFrame(), s))
  OUT:flush()
end

local function frames(n) for _ = 1, n do emu:runFrame() end end

emu:loadStateFile("/tmp/vo-states/states/house_1f.ss1")
frames(30)

emu:runFrame()
emu:screenshot("/tmp/m896/s_A.png")   -- after 1 frame
emu:screenshot("/tmp/m896/s_B.png")   -- no frame in between: must equal A
for a = 0x06000000, 0x06008000 - 4, 4 do
  emu:write32(a, 0xFFFFFFFF)
end
emu:screenshot("/tmp/m896/s_C.png")   -- still no frame: must equal A/B too
emu:runFrame()
emu:screenshot("/tmp/m896/s_D.png")   -- one frame later: must differ
emit("snapshot test done")

OUT:close()
print("lag_cal3 done")
