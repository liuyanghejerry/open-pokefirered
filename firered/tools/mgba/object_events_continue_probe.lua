-- BPRE rev0: cold boot from the isolated native-save Flash file, then normal
-- keys to Continue and skip Quest Log. No RAM injection or savestate loading.
local out = assert(os.getenv("OE_OUT"))
assert(emu:read32(0x080000AC) == 0x45525042, "BPRE required")
local function frames(n) for _ = 1, n do emu:runFrame() end end
local function tap(key)
    emu:addKey(key); frames(2); emu:clearKey(key); frames(120)
end
local function dump(name, address)
    local file = assert(io.open(out .. "/" .. name, "wb"))
    for i = 0, 575 do file:write(string.char(emu:read8(address + i))) end
    file:close()
end
local function save_block()
    local sb = emu:read32(0x03005008)
    assert(sb >= 0x02000000 and sb + 0x3D68 <= 0x02040000, "SaveBlock1 pointer")
    return sb
end
frames(900); tap(C.GBA_KEY.START); frames(180)
emu:screenshot(out .. "/title.png")
tap(C.GBA_KEY.A); frames(600)
emu:screenshot(out .. "/continue-menu.png")
tap(C.GBA_KEY.A); frames(600)
emu:screenshot(out .. "/quest-log.png")
emu:addKey(C.GBA_KEY.B); frames(2); emu:clearKey(C.GBA_KEY.B)
local captured = false
for frame = 1, 1000 do
    frames(1)
    local flags = emu:read32(0x02036E38)
    -- Observe the first raw-array sprite reload before player/NPC callbacks
    -- start another movement. Slot3's stale NONE action distinguishes the
    -- full saved array from the compressed Quest Log playback reconstruction.
    if (flags & 0x100C1) == 0x10001
        and emu:read8(0x02036E38 + 0x1C) == 255
        and emu:read8(0x02036E38 + 3 * 36 + 0x1C) == 255 then
        dump("reload-live.bin", 0x02036E38)
        dump("reload-saved.bin", save_block() + 0x6A0)
        print("OE reload captured frame=" .. frame)
        captured = true
        break
    end
end
assert(captured, "no raw saved-array sprite reload observed")
frames(600)
emu:screenshot(out .. "/returned-field.png")
dump("continue-live.bin", 0x02036E38)
dump("continue-saved.bin", save_block() + 0x6A0)
