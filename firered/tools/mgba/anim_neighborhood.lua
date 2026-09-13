-- anim_neighborhood.lua — measure BLAZE_KICK's anim window and dump the
-- gAnimScriptActive neighborhood bytes per frame for FIRE_PUNCH.
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(2) end

local out = io.open("/tmp/refprobe/anim_hood.txt", "w")

local function measure(id, name, hood)
  emu:loadStateFile("/tmp/refprobe/battle_menu.ss1")
  frames(30)
  emu:write8(0x02023BF0, id % 256)
  emu:write8(0x02023BF0 + 1, math.floor(id / 256) % 256)
  tap(C.GBA_KEY.A); frames(150)
  tap(C.GBA_KEY.A)
  local on, off
  for f = 1, 420 do
    local v = emu:read8(0x02037EE1)
    if not on and v == 1 then
      on = f
    elseif on and not off and v == 0 then
      off = f
    end
    if hood and on and f >= on and f <= on + 200 and (f - on) % 10 == 0 then
      out:write(string.format("%s f=%d rel=%d:", name, f, f - on))
      for a = 0x02037ED0, 0x02037EF0 do
        out:write(string.format(" %02X", emu:read8(a)))
      end
      out:write("\n")
    end
    emu:runFrame()
    if on and off then break end
  end
  out:write(string.format("RESULT %s on=%s off=%s len=%s\n", name,
    on or "none", off or "none", (on and off) and (off - on) or "none"))
end

measure(253, "BLAZE_KICK", false)
measure(7, "FIRE_PUNCH", true)
out:close()
print("hood probe done")
