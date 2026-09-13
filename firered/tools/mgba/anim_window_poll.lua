-- anim_window_poll.lua — per-frame EWRAM poll to locate gAnimScriptActive.
-- For each byte: exactly one contiguous 1-run during the post-tap window.
-- Run for two moves; the animation-active flag shows up in both with
-- lengths matching each move's animation.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end

local out = io.open("/tmp/refprobe/anim_window_poll.txt", "w")

local function poll_move(id, name)
  emu:loadStateFile("/tmp/refprobe/battle_menu.ss1")
  frames(30)
  emu:write8(0x02023BF0, id % 256)
  emu:write8(0x02023BF0 + 1, math.floor(id / 256) % 256)
  tap(C.GBA_KEY.A); frames(150)
  tap(C.GBA_KEY.A)
  local seen = {}
  for f = 1, 260 do
    local s = emu:readRange(0x02000000, 0x40000)
    for i = 1, #s do
      local v = s:byte(i)
      if v == 1 then
        local e = seen[i]
        if e == nil then
          seen[i] = { on = f, off = nil }
        elseif e.off then
          e.bad = true
        end
      else
        local e = seen[i]
        if e and e.off == nil then
          e.off = f
        end
      end
    end
    -- advance the game one frame AFTER reading this frame's state
    emu:runFrame()
  end
  for i, e in pairs(seen) do
    if e.on and e.off and not e.bad then
      local len = e.off - e.on
      if len >= 8 and len <= 260 then
        out:write(string.format("%08X on=%d off=%d len=%d move=%s\n",
          0x02000000 + i - 1, e.on, e.off, len, name))
      end
    end
  end
end

poll_move(52, "EMBER")
poll_move(1, "POUND")
out:close()
print("anim window poll done")
