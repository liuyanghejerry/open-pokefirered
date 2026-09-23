-- rom_task.lua (M896): dump IWRAM (where `COMMON_DATA struct Task
-- gTasks[NUM_TASKS]` lives, src/task.c:7) once per frame around the A press
-- on the 1F TV, so the field message box's own task can be read frame by
-- frame: `struct Task { TaskFunc func; bool8 isActive; u8 prev; u8 next;
-- u8 priority; s16 data[16]; }` (include/task.h:16-24) — the task
-- `CreateTask(Task_DrawFieldMessageBox, 80)` makes has priority 80 and its
-- `data[0]` walks 0 -> 1 -> 2 through the three cases
-- (src/field_message_box.c:22-54).
--
-- Also dumps VRAM's BG tilemaps (0x06000000..0x06008000) so the frame the
-- box's tilemap lands can be read off the memory side too.
--
-- Usage (cwd = firered/tools/mgba):
--   /tmp/mgba-headless /tmp/vo-states/rom.gba /tmp/m896/rom_task.lua

local OUT = io.open("/tmp/m896/rom_task.log", "w")
local function emit(s)
  OUT:write(string.format("f=%d %s\n", emu:currentFrame(), s))
  OUT:flush()
end

local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end

local function dump(tag)
  local f = io.open(string.format("/tmp/m896/iwram/iw_%s.bin", tag), "wb")
  f:write(emu:readRange(0x03000000, 0x8000))
  f:close()
  local v = io.open(string.format("/tmp/m896/vram2/vr_%s.bin", tag), "wb")
  v:write(emu:readRange(0x06000000, 0x8000))
  v:close()
  emit(tag .. " dumped")
end

emu:loadStateFile("/tmp/vo-states/states/house_1f.ss1")
frames(30)
hold(C.GBA_KEY.UP, 32); frames(20)
hold(C.GBA_KEY.LEFT, 64); frames(20)
hold(C.GBA_KEY.UP, 16); frames(20)

emu:runFrame()
dump("P-1")
emu:addKey(C.GBA_KEY.A)
emu:runFrame()
emu:clearKey(C.GBA_KEY.A)
dump("P")
for k = 1, 8 do
  emu:runFrame()
  dump(string.format("P+%d", k))
end

OUT:close()
print("rom_task done")
