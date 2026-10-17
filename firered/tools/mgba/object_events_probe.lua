-- Read-only BPRE rev0 ObjectEvents snapshot; use an isolated ROM copy.
local state = assert(os.getenv("OE_STATE"))
local out = assert(os.getenv("OE_OUT"))
assert(emu:read32(0x080000AC) == 0x45525042, "BPRE required")
emu:loadStateFile(state)
local sb = emu:read32(0x03005008)
assert(sb >= 0x02000000 and sb + 0x3D68 <= 0x02040000, "SaveBlock1 pointer")
local function dump(name, address)
    local file = assert(io.open(out .. "/" .. name, "wb"))
    for i = 0, 0x240 - 1 do
        file:write(string.char(emu:read8(address + i)))
    end
    file:close()
end
dump("live.bin", 0x02036E38)
dump("saved.bin", sb + 0x06A0)
print(string.format("OE SaveBlock1=%08X live=%08X saved=%08X bytes=576",
    sb, 0x02036E38, sb + 0x06A0))

if os.getenv("OE_SAVE") == "1" then
    -- Fixture-specific menu: BAG, PLAYER, SAVE. CPU executes the real save
    -- routine; no RAM injection or direct SaveObjectEvents call is used.
    local function frames(n) for _ = 1, n do emu:runFrame() end end
    local function tap(key)
        emu:addKey(key); frames(2); emu:clearKey(key); frames(60)
    end
    frames(60)
    tap(C.GBA_KEY.START)
    tap(C.GBA_KEY.DOWN); tap(C.GBA_KEY.DOWN); tap(C.GBA_KEY.A)
    frames(180); tap(C.GBA_KEY.A)
    frames(180); tap(C.GBA_KEY.A); frames(240)
    sb = emu:read32(0x03005008)
    assert(sb >= 0x02000000 and sb + 0x3D68 <= 0x02040000)
    dump("after-save-live.bin", 0x02036E38)
    dump("after-save-saved.bin", sb + 0x06A0)
    for i = 0, 0x240 - 1 do
        assert(emu:read8(0x02036E38 + i) == emu:read8(sb + 0x06A0 + i),
            "native saved ObjectEvents differs at byte " .. i)
    end
    assert((emu:read32(sb + 0x06A0) & 0x10001) == 0x10001, "saved player required")
    emu:screenshot(out .. "/save-result.png")
    print("OE native menu save: all 576 saved bytes equal live array")
end
