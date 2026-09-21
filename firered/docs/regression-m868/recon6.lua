-- M868 recon: the in-battle SUPER POTION chain, second pass (after the
-- tutorial's party-menu voiceover has been consumed once) — filmstrip of the
-- effect's own frames.
local STATE = "/tmp/m859-full/states/battle_oaks_lab_rival.ss1"
local P = 0x02024284
local SHOT = "/tmp/m868/shots/r6_"
local KEYS = { A = C.GBA_KEY.A, B = C.GBA_KEY.B, UP = C.GBA_KEY.UP,
               DOWN = C.GBA_KEY.DOWN, LEFT = C.GBA_KEY.LEFT, RIGHT = C.GBA_KEY.RIGHT }
local log = assert(io.open("/tmp/m868/recon6.tsv", "w"))
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(key, hold, after)
  emu:addKey(KEYS[key]); frames(hold); emu:clearKey(KEYS[key]); frames(after)
end
local function hp(slot)
  local b = P + slot * 0x64
  return emu:read16(b + 0x56) & 0xFFFF, emu:read16(b + 0x58) & 0xFFFF
end
local function shot(i) emu:runFrame(); emu:screenshot(string.format("%s%02d.png", SHOT, i)) end

emu:loadStateFile(STATE)
frames(30)
local sb = emu:read32(0x03005008)
if sb < 0x02000000 or sb >= 0x02040000 then sb = emu:read32(0x0300500C) end
local base = sb + 0x310
for i = 0, 29 do emu:write16(base + i * 4, 0); emu:write16(base + i * 4 + 2, 0) end
emu:write16(base, 22); emu:write16(base + 2, 5)
-- M868: hurt CHARMANDER so the potion has something to heal (party HP is
-- outside the encrypted block: +0x56 = hp, +0x58 = max)
emu:write16(P + 0x56, 8)
log:write(string.format("fixture hp=%d/%d\n", hp(0)))
-- the battle prologue
emu:addKey(KEYS.DOWN); frames(32); emu:clearKey(KEYS.DOWN); frames(30)
emu:addKey(KEYS.LEFT); frames(64); emu:clearKey(KEYS.LEFT); frames(30)
emu:addKey(KEYS.DOWN); frames(16); emu:clearKey(KEYS.DOWN); frames(90)
for _ = 1, 39 do tap("A", 4, 84) end
frames(60)
log:write(string.format("battle start hp=%d/%d\n", hp(0)))
-- pass 1: BAG -> SUPER POTION -> USE -> the party menu + the Oak voiceover
tap("RIGHT", 4, 30)
tap("A", 4, 90)
for i = 1, 11 do
  tap("A", 4, 120)
  log:write(string.format("pass1 tap %2d hp=%d\n", i, hp(0)))
end
log:write("before select hp=" .. hp(0) .. "\n")
tap("A", 4, 0)
for i = 0, 89 do emu:runFrame(); emu:screenshot(string.format("/tmp/m868/shots/r6b_%03d.png", i)) end
log:write("after filmstrip hp=" .. hp(0) .. "\n")
log:write(string.format("after pass1 hp=%d/%d\n", hp(0)))
-- page back to the action menu
for _ = 1, 25 do tap("A", 4, 90) end
shot(90)
log:write(string.format("at menu hp=%d/%d\n", hp(0)))
-- pass 2 (clean): BAG -> SUPER POTION -> USE -> party menu -> pick
tap("RIGHT", 4, 30)
tap("A", 4, 90)
tap("A", 4, 40)
tap("A", 4, 150)
shot(91)
for _ = 1, 3 do tap("A", 4, 40) end
shot(92)
-- filmstrip of the effect
for i = 0, 59 do shot(i) end
log:write(string.format("after pass2 hp=%d/%d\n", hp(0)))
log:close()
print("recon6 done")
