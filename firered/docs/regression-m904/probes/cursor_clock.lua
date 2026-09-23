-- cursor_clock.lua — M904 的量尺：把开场那两颗 Ⓐ 文字光标精灵自己的钟读出来。
--
-- 为什么不用像素：那颗精灵的 OAM 位置就是 (x, y + y2)，而 `y2` 是
-- `SpriteCB_TextCursor`（src/text.c:1282-1310）那台 `sDelay`/`sState` 状态机
-- 每 9 帧推一格写出来的。屏幕上它能不能看清取决于那一帧的调色板混合系数
-- （翻页那一段它整颗混进底色里，看不见），OAM 里的 `y` 却每一帧都在。
-- 所以这个探针绕过像素，直接读 `gSprites[]`：`x/y` 在 0x20/0x22，`x2/y2` 在
-- 0x24/0x26（include/sprite.h 的 struct Sprite），`sDelay`/`sState` 是
-- `data[0]`/`data[1]`（0x2E/0x30），`inUse` 是 0x3E 的 bit0。
--
-- 配置（cwd 下的 sidecar `cursor_clock.txt`，与 visual.lua 共用同一台 headless
-- mGBA，所以**不能**和 oracle / 别的探针并行跑）：
--   第 1 行：输出日志路径
--   后面各行：命令，逐条跑：
--     load <path>      载入 savestate
--     wait N           N 帧
--     hold <btn> N     按住 N 帧
--     press/release   按/放（不动帧）
--     tap <btn>        按一帧、放一帧
--     dump N           跑 N 帧，**每一帧打一行**（探针的主体）
--
-- 每行：`f=<模拟器帧号> main=<gMain.state> | <槽位> x= y= y2= d0= d1= cb=<回调
-- 地址> oam=(x,y)`，只打那两颗光标所在的槽位（x 229..233、y 149..153）；一颗也
-- 没有时打 `none`。
--
-- gSprites 的地址（0x02020284，每条 0x44 字节）来自 M855 的探针
-- （docs/regression-m855/notes.md §一），gMain 0x030030F0（同处）。

local GSPRITES = 0x02020284
local SPRITE_STRIDE = 0x44
local MAX_SPRITES = 64
local MAIN = 0x030030F0

local cfg = assert(io.open("cursor_clock.txt", "r"), "cursor_clock.txt missing (cwd)")
local out_path = assert(cfg:read("*l"))
local cmds = {}
for line in cfg:lines() do cmds[#cmds + 1] = line end
cfg:close()

local KEYS = {
  A = C.GBA_KEY.A, B = C.GBA_KEY.B, START = C.GBA_KEY.START,
  SELECT = C.GBA_KEY.SELECT, UP = C.GBA_KEY.UP, DOWN = C.GBA_KEY.DOWN,
  LEFT = C.GBA_KEY.LEFT, RIGHT = C.GBA_KEY.RIGHT,
}

local out = assert(io.open(out_path, "w"))
local function emit(s) out:write(s .. "\n"); out:flush() end
local function frames(n) for _ = 1, n do emu:runFrame() end end

local cursor_index = nil

local function r8(a) return emu:read8(a) & 0xFF end
local function r16(a) return emu:read16(a) & 0xFFFF end
local function r32(a) return emu:read32(a) end
local function s16(a)
  local v = r16(a)
  if v >= 0x8000 then return v - 0x10000 end
  return v
end

local function cursor_line()
  local parts = {}
  for i = 0, MAX_SPRITES - 1 do
    local b = GSPRITES + i * SPRITE_STRIDE
    local inuse = r16(b + 0x3E) & 1
    if inuse == 1 then
      local x, y = s16(b + 0x20), s16(b + 0x22)
      if x >= 229 and x <= 233 and y >= 149 and y <= 153 then
        parts[#parts + 1] = string.format(
          "%2d x=%-4d y=%-4d y2=%-2d d0=%-2d d1=%-2d cb=%08X oam=(%d,%d)",
          i, x, y, s16(b + 0x26), r16(b + 0x2E), r16(b + 0x30), r32(b + 0x1C),
          r16(b + 2) & 0x1FF, r16(b) & 0xFF)
        cursor_index = i
      end
    end
  end
  if #parts == 0 then return "none" end
  return table.concat(parts, " ; ")
end

-- 那一帧里在跑的那个 task（`tTextCursorSpriteId` = data[5] 就是光标的精灵号，
-- src/oak_speech.c:699）。扫一遍 EWRAM 找 `struct Task`（0x28 字节：func 在
-- 0x00、isActive 在 0x04、data 在 0x08）—— `func` 落在 ROM 里、`isActive` 是 1、
-- `data[5]` 等于光标号的那条就是它。找到之后只读那一条。
local task_addr = nil
local function find_task()
  for p = 0x02000000, 0x02040000 - 0x28, 2 do
    local func = r32(p)
    if func >= 0x08000000 and func < 0x09000000
       and r8(p + 4) == 1 and r16(p + 8 + 10) == cursor_index then
      return p
    end
  end
  return nil
end

-- 主循环每转一圈 `PlayTimeCounter_Update` 会给 SaveBlock2 的 `playTimeVBlanks`
-- （+0x12，include/global.h:336）加一 —— 这就是「这一帧主循环转了几圈」的计数器
-- （`sPlayTimeCounterState == RUNNING` 时才加，所以要它真的在动才有用）。
local SB2_SLOT = { 0x03005008, 0x0300500C, 0x03005D8C }
local function play_time_line()
  for _, slot in ipairs(SB2_SLOT) do
    local p = r32(slot)
    if p >= 0x02000000 and p < 0x02040000 then
      return string.format("sb2=%08X vb=%d s=%d", p, r8(p + 0x12), r8(p + 0x11))
    end
  end
  return "sb2=?"
end

local function task_line()
  if task_addr == nil then
    task_addr = find_task()
    if task_addr == nil then return "task=?" end
  end
  local d = {}
  for i = 0, 15 do d[#d + 1] = tostring(r16(task_addr + 8 + i * 2)) end
  return string.format("task@%08X func=%08X d=[%s]", task_addr, r32(task_addr),
                       table.concat(d, ","))
end


local function dump(n)
  for _ = 1, n do
    emu:runFrame()
    local cur = cursor_line()
    emit(string.format("f=%d main=%d | %s | %s | %s", emu:currentFrame(), r8(MAIN + 0x438),
                       cur, play_time_line(),
                       string.format("repeat=%d vbc=%d ime=%d ie=%04X dispstat=%04X dispcnt=%04X ie2=%04X",
                                     r16(MAIN + 0x32), r32(MAIN + 0x24), r16(0x04000208),
                                     r16(0x04000200), r16(0x04000004), r16(0x04000000),
                                     r16(0x04000202)), task_line()))
  end
end

local lineno = 0
for _, line in ipairs(cmds) do
  lineno = lineno + 1
  local trimmed = line:match("^%s*(.-)%s*$")
  if trimmed ~= "" and not trimmed:find("^#") then
    local parts = {}
    for w in trimmed:gmatch("%S+") do parts[#parts + 1] = w end
    local cmd, a, b = parts[1]:lower(), parts[2], parts[3]
    if cmd == "load" then
      emu:loadStateFile(a)
      emit(string.format("load %s -> f=%d", a, emu:currentFrame()))
    elseif cmd == "wait" then
      frames(tonumber(a) or error("wait N missing"))
      emit(string.format("wait %s -> f=%d", a, emu:currentFrame()))
    elseif cmd == "dump" then
      dump(tonumber(a) or error("dump N missing"))
    elseif cmd == "hold" then
      local k = KEYS[a:upper()] or error("unknown button " .. tostring(a))
      emu:addKey(k); frames(tonumber(b) or error("hold N missing")); emu:clearKey(k)
      emit(string.format("hold %s %s -> f=%d", a, b, emu:currentFrame()))
    elseif cmd == "press" then
      emu:addKey(KEYS[a:upper()] or error("unknown button " .. tostring(a)))
      emit(string.format("press %s -> f=%d", a, emu:currentFrame()))
    elseif cmd == "release" then
      emu:clearKey(KEYS[a:upper()] or error("unknown button " .. tostring(a)))
      emit(string.format("release %s -> f=%d", a, emu:currentFrame()))
    elseif cmd == "tap" then
      local k = KEYS[a:upper()] or error("unknown button " .. tostring(a))
      emu:addKey(k); emu:runFrame()
      emu:clearKey(k); emu:runFrame()
      emit(string.format("tap %s -> f=%d", a, emu:currentFrame()))
    else
      error(string.format("cursor_clock line %d: unknown command %s", lineno, tostring(cmd)))
    end
  end
end
out:close()
print("cursor_clock.lua: done -> " .. out_path)
