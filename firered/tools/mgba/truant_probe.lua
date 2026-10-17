-- BPRE v1.0 controlled battle fixture, not a playthrough checkpoint.
-- TRUANT_STATE: the wild Deoxys intro state produced by deoxys_puzzle_probe.
-- TRUANT_OUT: existing evidence directory. Party/BattleMons are injected;
-- after each menu checkpoint the probe uses ordinary GBA button input.
local state = assert(os.getenv("TRUANT_STATE"), "TRUANT_STATE required")
local out = assert(os.getenv("TRUANT_OUT"), "TRUANT_OUT required")
local function frames(n) for _=1,n do emu:runFrame() end end
local function tap(k) emu:addKey(k); frames(2); emu:clearKey(k); frames(120) end
local function bm(i) return 0x02023BE4 + 88*i end
local function counter() return emu:read8(0x02023E24) & 1 end
local function pp() return emu:read8(bm(0)+36) end
local function record(label)
    print(string.format("%s species=%d ability=%d hp=%d pp=%d counter=%d status=%d",
        label, emu:read16(bm(0)), emu:read8(bm(0)+32), emu:read16(bm(0)+40),
        pp(), counter(), emu:read32(bm(0)+76)))
    emu:screenshot(out.."/"..label..".png")
end
local function clone(slot)
    local src, dst = 0x0202402C, 0x02024284 + 100*slot
    for i=0,99 do emu:write8(dst+i,emu:read8(src+i)) end
    local pid, key = emu:read32(dst), emu:read32(dst) ~ emu:read32(dst+4)
    local growth = {0,0,0,0,0,0,1,1,2,3,2,3,1,1,2,3,2,3,1,1,2,3,2,3}
    local addr = dst+32+12*growth[pid%24+1]
    emu:write32(addr, (((emu:read32(addr) ~ key) & 0xFFFF0000) | 366) ~ key)
    local sum = 0
    for i=0,11 do
        local v = emu:read32(dst+32+4*i) ~ key
        sum = (sum+(v & 65535)+(v >> 16)) & 65535
    end
    emu:write16(dst+28,sum)
    emu:write16(dst+86,500); emu:write16(dst+88,500)
end
local function splash_slot()
    emu:write16(bm(0)+12,150); emu:write8(bm(0)+36,40)
end
local function turn(label, expected_pp, expected_counter)
    tap(C.GBA_KEY.A); tap(C.GBA_KEY.A); frames(1200)
    record(label)
    assert(pp() == expected_pp and counter() == expected_counter, label.." mismatch")
end
emu:loadStateFile(state)
print("fixture previous_party_count="..emu:read8(0x02024029))
clone(0); clone(1); emu:write8(0x02024029,2)
frames(1000); tap(C.GBA_KEY.A); frames(1000)
-- The intro may already have copied an empty party slot into BattleMons.
for i=0,87 do emu:write8(bm(0)+i,emu:read8(bm(1)+i)) end
emu:write16(bm(0),366); emu:write8(bm(0)+32,54)
for i=0,1 do
    local p=bm(i)
    emu:write16(p+12,150); emu:write16(p+14,0)
    emu:write16(p+16,0); emu:write16(p+18,0)
    emu:write8(p+36,40); emu:write32(p+76,0)
    emu:write16(p+40,500); emu:write16(p+44,500)
end
record("initial"); assert(counter() == 0)
local menu = out.."/controlled-menu.ss1"
emu:saveStateFile(menu)
turn("normal_1",39,1); turn("normal_2",39,0)
turn("normal_3",38,1); turn("normal_4",38,0)

emu:loadStateFile(menu); emu:write32(bm(0)+76,2)
turn("sleep_1",40,1); turn("sleep_wake_loaf",40,0); turn("sleep_3",39,1)
assert(emu:read32(bm(0)+76) == 0)

emu:loadStateFile(menu)
tap(C.GBA_KEY.DOWN); tap(C.GBA_KEY.A)
tap(C.GBA_KEY.DOWN); tap(C.GBA_KEY.A); tap(C.GBA_KEY.A); frames(1200)
record("voluntary_entry"); assert(counter() == 0 and emu:read8(bm(0)+32) == 54)
splash_slot(); turn("voluntary_next_action",39,1)

emu:loadStateFile(menu)
-- Guaranteed residual KO avoids depending on enemy AI's chosen move.
emu:write16(bm(0)+40,1); emu:write32(bm(0)+76,8)
tap(C.GBA_KEY.A); tap(C.GBA_KEY.A); frames(1200)
record("poison_faint"); assert(emu:read16(bm(0)+40) == 0)
tap(C.GBA_KEY.A); tap(C.GBA_KEY.A)
tap(C.GBA_KEY.DOWN); tap(C.GBA_KEY.A); tap(C.GBA_KEY.A); frames(1200)
record("faint_entry"); assert(counter() == 1 and emu:read8(bm(0)+32) == 54)
splash_slot(); turn("faint_next_loaf",40,0); turn("faint_second_action",39,1)
print("TRUANT controlled ROM cases passed")
