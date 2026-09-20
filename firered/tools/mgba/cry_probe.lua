-- cry_probe.lua — M856: the CRY beat's frame-by-frame account, read out of
-- the ROM's own memory (a probe, not an oracle — the same exception
-- field_move_probe.lua and M855's ember_probe.lua take).
--
-- The question: from the A press on the title screen to the first frame of the
-- white fade the ROM takes 99 frames (main_menu_compare's no_save tier: press
-- label 1750, first step 1849), the source reading is 92-93 and the port sits
-- at 94. The probe dumps the game's own clock per frame:
--
--   * `gTasks[]` — 16 entries of `struct Task` (0x28 bytes: func, isActive,
--     prev, next, priority, s16 data[16]). `Task_TitleScreenMain` is the entry
--     whose `data[0]` (the scene number) walks 3 (RUN) -> 5 (CRY): `data[1]` is
--     the scene's tState and `data[2]` the CRY beat's 90-frame counter.
--   * the slash sprite (`SpriteCallback_Slash`: data[0] sState, data[1] sTimer,
--     data[2] sDeactivate) — the CRY's case 1 waits for its state to reach 2.
--   * `gMain.vblankCounter2` (0x03003114, M855) — the ROM's own frame count.
--
-- gTasks is found by its own signature: sixteen 0x28-byte records whose first
-- word is a ROM pointer and whose fifth byte is 0/1.
--
--   M856_MODE=dump M856_FROM=1720 M856_FRAMES=200 M856_TAP=1750 \\
--     M856_OUT=/tmp/m856/rom_cry.tsv \\
--     /tmp/mgba-headless <rom.gba> tools/mgba/cry_probe.lua
--
-- cwd must be tools/mgba.

local MODE = os.getenv("M856_MODE") or "dump"
local FROM = tonumber(os.getenv("M856_FROM") or "1720")
local FRAMES = tonumber(os.getenv("M856_FRAMES") or "200")
local TAP = tonumber(os.getenv("M856_TAP") or "1750")
local OUT = os.getenv("M856_OUT") or "/tmp/m856/rom_cry.tsv"

local EWRAM = 0x02000000
local EWRAM_SIZE = 0x40000
local IWRAM_SIZE = 0x8000
local IWRAM = 0x03000000
local TASK_SIZE = 0x28
local NUM_TASKS = 16
local VBLANK2 = 0x03003114   -- M855: gMain + 0x24
local GSPRITES = 0x02020284  -- M855: the sprite array's base
local SPRITE_SIZE = 0x44

local function frames(n) for _ = 1, n do emu:runFrame() end end

local function s16(v)
  if v >= 0x8000 then return v - 0x10000 end
  return v
end

local function is_rom_ptr(v)
  return v >= 0x08000000 and v < 0x0A000000
end

-- gTasks: sixteen records, a ROM callback at +0 and a 0/1 byte at +4. It is
-- COMMON_DATA (src/task.c:7) like gMain, so it lives in **IWRAM** — the same
-- 0x03000000 map, not EWRAM.
local function find_tasks()
  for o = 0, IWRAM_SIZE - TASK_SIZE * NUM_TASKS, 4 do
    local ok = true
    for i = 0, NUM_TASKS - 1 do
      local p = IWRAM + o + i * TASK_SIZE
      local fn = emu:read32(p)
      local act = emu:read8(p + 4)
      if not (is_rom_ptr(fn) and (act == 0 or act == 1)) then
        ok = false
        break
      end
    end
    if ok then
      return IWRAM + o
    end
  end
  return nil
end

local function dump()
  -- 先把 ROM 跑到目标帧再扫：`ResetTasks` 之前 `gTasks` 全是 0，扫不出来。
  frames(FROM)
  local tasks = find_tasks()
  print(string.format("gTasks = 0x%08X", tasks or 0))
  if tasks == nil then return end
  if os.getenv("M856_DEBUG") then
    for t = 0, NUM_TASKS - 1 do
      local p = tasks + t * TASK_SIZE
      print(string.format("  task %2d func=%08X active=%d prev=%d next=%d prio=%d data=%d,%d,%d,%d",
        t, emu:read32(p), emu:read8(p + 4), emu:read8(p + 5), emu:read8(p + 6), emu:read8(p + 7),
        s16(emu:read16(p + 8)), s16(emu:read16(p + 10)), s16(emu:read16(p + 12)), s16(emu:read16(p + 14))))
    end
  end

  -- gSprites: the slash is the sprite whose callback matches the one slot 15
  -- carries (M855: the flames start at 16), i.e. the first in-use sprite with
  -- a non-flame callback. Find it by its data: sDeactivate/sState/sTimer.
  local out = assert(io.open(OUT, "w"))
  out:write("scan\tvblank\tmain_func\tscene\ttstate\tdata2\tslash_state\tslash_timer\tslash_deact\n")

  local main_func = nil
  local tapped = false
  for i = 0, FRAMES - 1 do
    local scan = emu:currentFrame()
    if not tapped and scan >= TAP then
      emu:addKey(C.GBA_KEY.A)
      tapped = true
    elseif tapped and scan >= TAP + 1 then
      emu:clearKey(C.GBA_KEY.A)
    end
    -- `Task_TitleScreenMain`: identified once (at FROM the scene is 3 = RUN),
    -- then tracked by its callback pointer.
    if main_func == nil then
      for t = 0, NUM_TASKS - 1 do
        local p = tasks + t * TASK_SIZE
        if emu:read8(p + 4) == 1 and s16(emu:read16(p + 8)) == 3 then
          main_func = emu:read32(p)
          break
        end
      end
    end
    local main = nil
    for t = 0, NUM_TASKS - 1 do
      local p = tasks + t * TASK_SIZE
      if emu:read8(p + 4) == 1 and emu:read32(p) == main_func then
        main = p
        break
      end
    end
    local fn, scene, tstate, d2 = 0, -1, -1, -1
    if main then
      fn = emu:read32(main)
      scene = s16(emu:read16(main + 8))
      tstate = s16(emu:read16(main + 10))
      d2 = s16(emu:read16(main + 12))
    end
    -- the slash: data[1] (sTimer) counts 540 down and data[0] is 0..2
    local ss, st, sd = -1, -1, -1
    for k = 0, 63 do
      local p = GSPRITES + k * SPRITE_SIZE
      if emu:read16(p + 0x3E) & 1 == 1 then
        local d0 = s16(emu:read16(p + 0x2E))
        local d1 = s16(emu:read16(p + 0x30))
        local d2s = s16(emu:read16(p + 0x32))
        if d0 >= 0 and d0 <= 2 and d1 >= 0 and d1 <= 540 and (d2s == 0 or d2s == 1) then
          ss, st, sd = d0, d1, d2s
          break
        end
      end
    end
    out:write(string.format(
      "%d\t%d\t%08X\t%d\t%d\t%d\t%d\t%d\t%d\n",
      scan, emu:read32(VBLANK2), fn, scene, tstate, d2, ss, st, sd))
    emu:runFrame()
  end
  out:close()
  print("dump written: " .. OUT)
end

if MODE == "dump" then
  dump()
else
  print("unknown M856_MODE " .. MODE)
end
