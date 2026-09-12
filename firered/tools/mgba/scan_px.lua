-- scan_down.lua — DOWN 2 cells: grid-x must stay, grid-y must be +2.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function hold(k, n) emu:addKey(k); frames(n); emu:clearKey(k) end
local out = io.open("/tmp/refprobe/down.txt", "w")
emu:loadStateFile("/tmp/refprobe/awake.ss1")
frames(30)
hold(C.GBA_KEY.RIGHT, 82); hold(C.GBA_KEY.UP, 82); hold(C.GBA_KEY.LEFT, 18)
frames(500)
local xs = {0x03000E92, 0x030062BB, 0x03006472, 0x03006E22}
local ys = {0x03000EA8, 0x03003DB1, 0x03003DB5, 0x03003DBA, 0x03003DBE,
            0x03003DE1, 0x03003DE5, 0x03006379, 0x03006735, 0x03006DD0}
local function read_all(tag)
  out:write(tag .. ": ")
  for _, a in ipairs(xs) do out:write(string.format("%08X=%d ", a, emu:read8(a))) end
  for _, a in ipairs(ys) do out:write(string.format("%08X=%d ", a, emu:read8(a))) end
  out:write("\n")
end
read_all("BEFORE")
hold(C.GBA_KEY.RIGHT, 68); frames(20)
read_all("AFTER_RIGHT")
hold(C.GBA_KEY.DOWN, 68); frames(20)
read_all("AFTER_DOWN ")
out:close()
print("down scan done")

-- second pass: pixel-mode scan (+32 on RIGHT = x pixels, then -32 on UP? no:)
