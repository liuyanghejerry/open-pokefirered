-- BPRE v1.0 controlled fixture; not a normal-playthrough checkpoint.
-- ITEM_STATE: controlled-menu.ss1 from truant_probe.lua (two injected Slakings).
-- ITEM_OUT: existing directory. Bag contents and test statuses are injected;
-- potion selection, confirmation, enemy action and victory use normal keys.
local state = assert(os.getenv("ITEM_STATE"), "ITEM_STATE required")
local out = assert(os.getenv("ITEM_OUT"), "ITEM_OUT required")
local function frames(n) for _=1,n do emu:runFrame() end end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(120) end
local function bm(i) return 0x02023BE4+88*i end
local party = 0x02024284
local function counter() return emu:read8(0x02023E24)&1 end
local function record(label)
    print(string.format("%s hp=%d enemy_pp=%d enemy_sleep=%d truant=%d party_hp=%d",
        label, emu:read16(bm(0)+40), emu:read8(bm(1)+36),
        emu:read32(bm(1)+76)&7, counter(), emu:read16(party+86)))
    emu:screenshot(out.."/"..label..".png")
end
emu:loadStateFile(state)
assert(emu:read16(bm(0)) == 366 and emu:read8(bm(0)+32) == 54, "Slaking fixture required")
local sb1, sb2 = emu:read32(0x03005008), emu:read32(0x0300500C)
assert(sb1 >= 0x02000000 and sb1 < 0x02040000 and sb2 >= 0x02000000 and sb2 < 0x02040000)
local key = emu:read32(sb2+0xF20)&65535
emu:write16(sb1+0x310,13) -- ITEM_POTION
emu:write16(sb1+0x312,5 ~ key)
emu:write16(bm(0)+40,100); emu:write16(party+86,100)
emu:write32(bm(0)+76,8); emu:write32(bm(1)+76,2)
tap(C.GBA_KEY.RIGHT); tap(C.GBA_KEY.A); record("bag")
tap(C.GBA_KEY.A); tap(C.GBA_KEY.A); record("party")
tap(C.GBA_KEY.A); frames(1200); record("potion_healed")
assert(emu:read16(bm(0)+40) == 120 and counter() == 0)
assert((emu:read16(sb1+0x312) ~ key) == 4, "one potion consumed")
tap(C.GBA_KEY.A); frames(1200); record("potion_turn_end")
assert(emu:read16(bm(0)+40) == 58, "poison must process after the heal")
assert((emu:read32(bm(1)+76)&7) == 1 and counter() == 1)
assert(emu:read8(bm(1)+36) == 40, "sleeping enemy did not spend PP")

emu:loadStateFile(state)
-- Level 100 suppresses experience/level-up HP adjustments in this fixture.
emu:write16(bm(0)+40,100); emu:write16(party+86,100)
emu:write8(bm(0)+42,100); emu:write8(party+84,100)
emu:write32(bm(0)+76,8)
emu:write16(bm(1)+40,1); emu:write16(bm(0)+12,129) -- SWIFT cannot miss
-- The faint message waits for A; then the field's Deoxys departure text proves
-- the battle actually exited, rather than observing HP at an earlier beat.
tap(C.GBA_KEY.A); tap(C.GBA_KEY.A); frames(2400); record("victory_faint")
assert(emu:read16(bm(1)+40) == 0)
tap(C.GBA_KEY.A); frames(2400); record("victory_field")
assert(emu:read16(party+86) == 100 and counter() == 0, "no turn-end poison/TRUANT after victory")
print("ITEM controlled ROM cases passed")
