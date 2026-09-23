-- task_scan.lua — 一次性调查：把 EWRAM 里的 `struct Task`（0x28 字节）扫出来，
-- 打印每条的 func / isActive / priority / data[0..15]，以及哪些 table 的 data[5] == 14
-- （= 那颗文字光标的精灵号）。
--
--   sidecar `task_scan.txt`：第 1 行 = 输出路径，第 2 行 = savestate，第 3 行 = 先跑几帧。

local cfg = assert(io.open("task_scan.txt", "r"))
local out_path = assert(cfg:read("*l"))
local state = cfg:read("*l")
local warm = tonumber(cfg:read("*l")) or 0
cfg:close()

local out = assert(io.open(out_path, "w"))
local function emit(s) out:write(s .. "\n"); out:flush() end
local function r8(a) return emu:read8(a) & 0xFF end
local function r16(a) return emu:read16(a) & 0xFFFF end
local function r32(a) return emu:read32(a) end

if state and state ~= "" then emu:loadStateFile(state) end
for _ = 1, warm do emu:runFrame() end
emit(string.format("frame=%d", emu:currentFrame()))

local found = 0
for p = 0x03000000, 0x03008000 - 0x28, 2 do
  local func = r32(p)
  if func >= 0x08000000 and func < 0x09000000 and r16(p + 8 + 10) == 14 then
    local d = {}
    for i = 0, 15 do d[#d + 1] = tostring(r16(p + 8 + i * 2)) end
    emit(string.format("%08X func=%08X active=%d prio=%d d=[%s]", p, func,
                       r8(p + 4), r8(p + 7), table.concat(d, ",")))
    found = found + 1
  end
end
emit("tasks found: " .. found)
out:close()
print("task_scan.lua: done -> " .. out_path)
