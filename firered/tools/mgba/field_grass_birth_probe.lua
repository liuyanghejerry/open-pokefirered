-- Issue an original held walk/slide. Observe naturally spawned tall grass.
-- Only owner action/order is controlled; grass templates/callbacks are ROM code.
local mode = assert(os.getenv("GRASS_ORDER"))
local action = assert(tonumber(os.getenv("GRASS_ACTION")))
assert(mode == "late" or mode == "early")
emu:loadStateFile(assert(os.getenv("GRASS_STATE")))
local sprites, obj = 0x0202063C, 0x02036E38 + 36
local owner = emu:read8(obj + 4)
assert(owner == 2 and emu:read8(obj + 8) == 2)
local camera = os.getenv("GRASS_CAMERA") == "1"
if camera then
    -- Controlled invisible local-127 object; not a call to SpawnCameraObject.
    emu:write8(obj + 8, 127)
    emu:write32(obj, emu:read32(obj) | (1 << 13))
end
emu:write32(obj, (emu:read32(obj) & ~0x182) | 0x40)
emu:write8(obj + 28, action)
emu:write16(sprites + owner * 68 + 50, 0)
local file = assert(io.open(assert(os.getenv("GRASS_OUT")) .. "/" .. mode .. ".csv", "w"))
file:write("frame,sprite,command,delay,beginning,ended,left_flag\n")
local landing = action == 0x50 and 16 or action == 0x16 and 32 or nil
local impactFile = landing and not camera and assert(io.open(assert(os.getenv("GRASS_OUT")) .. "/" .. mode .. "-impact.csv", "w"))
if impactFile then impactFile:write("frame,sprite,command,delay,beginning,ended\n") end
local impactId = nil
local coordsFile = camera and assert(io.open(assert(os.getenv("GRASS_OUT")) .. "/" .. mode .. "-coords.csv", "w"))
local originX, originY = emu:read16(sprites + owner * 68 + 32), emu:read16(sprites + owner * 68 + 34)
if coordsFile then coordsFile:write("frame,current_x,current_y,previous_x,previous_y,pixel_dx,pixel_dy\n") end
local function row(frame)
    if coordsFile then
        local p = sprites + emu:read8(obj + 4) * 68
        coordsFile:write(string.format("%d,%d,%d,%d,%d,%d,%d\n",frame,
            emu:read16(obj+16),emu:read16(obj+18),emu:read16(obj+20),emu:read16(obj+22),
            emu:read16(p+32)-originX,emu:read16(p+34)-originY))
    end
    if impactFile then
        if frame == landing then
            for id = 0, 63 do
                local p = sprites + id * 68
                if (emu:read8(p + 62) & 1) ~= 0 and emu:read32(p + 28) == 0x080DCCE1
                    and emu:read16(p + 48) == 12 then
                    assert(not impactId, "duplicate landing impact")
                    impactId = id
                    local images = emu:read32(p + 12)
                    local raw = assert(io.open(assert(os.getenv("GRASS_OUT")) .. "/jump-grass-native.bin", "wb"))
                    for picture = 0, 3 do
                        local address = emu:read32(images + picture * 8)
                        assert(emu:read16(images + picture * 8 + 4) == 64)
                        for offset = 0, 63 do raw:write(string.char(emu:read8(address + offset))) end
                    end
                    raw:close()
                    print(string.format("JUMP_IMPACT sprite=%d images=%08x",id,images))
                end
            end
            assert(impactId, "missing native landing impact")
        end
        local p = impactId and sprites + impactId * 68 or nil
        if p and (emu:read8(p + 62) & 1) ~= 0 and emu:read32(p + 28) == 0x080DCCE1
            and emu:read16(p + 48) == 12 then
            local flags = emu:read8(p + 63)
            impactFile:write(string.format("%d,%d,%d,%d,%d,%d\n",frame,impactId,
                emu:read8(p + 43),emu:read8(p + 44) & 63,(flags >> 2) & 1,(flags >> 4) & 1))
        else impactFile:write(string.format("%d,64,0,0,0,0\n",frame)) end
    end
    local found = false
    for id = 0, 63 do
        local p = sprites + id * 68
        if (emu:read8(p + 62) & 1) ~= 0 and emu:read32(p + 28) == 0x080DB3ED
            and emu:read16(p + 52) == (camera and 0x7F13 or 0x0213) and emu:read16(p + 54) == 3
            and emu:read16(p + 48) == (tonumber(os.getenv("GRASS_TARGET")) or 25) and emu:read16(p + 50) == 23 then
            assert(not found, "duplicate destination grass")
            found = true
            local flags = emu:read8(p + 63)
            file:write(string.format("%d,%d,%d,%d,%d,%d,%d\n", frame,id,
                emu:read8(p + 43), emu:read8(p + 44) & 63,
                (flags >> 2) & 1, (flags >> 4) & 1, emu:read16(p + 60)))
        end
    end
    if not found then file:write(string.format("%d,64,0,0,0,0,0\n",frame)) end
end
row(0)
if mode == "early" then
    local old, new = sprites + owner * 68, sprites + 61 * 68
    -- The checkpoint reserves this tail slot with SpriteCallbackDummy.
    assert(emu:read32(new + 28) == 0x0800760D)
    for offset = 0, 67 do emu:write8(new + offset, emu:read8(old + offset)) end
    emu:write8(old + 62, emu:read8(old + 62) & ~1)
    emu:write8(obj + 4, 61)
end
for frame = 1, tonumber(os.getenv("GRASS_FRAMES")) or 20 do emu:runFrame(); row(frame) end
file:close()
if impactFile then impactFile:close() end
if coordsFile then coordsFile:close() end
print("GRASS_BIRTH mode=" .. mode .. " action=" .. action)
