-- Controlled held-action request; original ROM callbacks allocate/update/destroy
-- the shadow. This is not a normal gameplay input or script-special invocation.
local out = assert(os.getenv("SHADOW_OUT"))
emu:loadStateFile(assert(os.getenv("SHADOW_STATE")))
assert(emu:read32(0x080000AC) == 0x45525042)
local objects, sprites = 0x02036E38, 0x0202063C
local player = emu:read8(objects + 4)
local sprite = sprites + player * 68
assert((emu:read8(objects) & 1) == 1 and emu:read8(objects + 8) == 255)
local before = {}
for i = 0, 63 do before[i] = (emu:read8(sprites + i * 68 + 62) & 1) ~= 0 end
local tail_free = -1
for i = 63, 0, -1 do if not before[i] then tail_free = i; break end end
print(string.format("SHADOW baseline_tail_free=%d", tail_free))
for i = 60, 63 do if before[i] then
    local p = sprites + i * 68
    print(string.format("SHADOW occupied=%d callback=%08X", i, emu:read32(p + 28)))
end end
local flags = emu:read32(objects)
assert((flags & 0x400000) == 0)
-- Match ObjectEventSetHeldMovement's active/finished/frozen/action/data[2].
emu:write32(objects, (flags & ~0x182) | 0x40)
emu:write8(objects + 28, 0x52) -- native JUMP_IN_PLACE_DOWN
emu:write16(sprite + 50, 0)
local function s16(x) if x >= 32768 then return x - 65536 end; return x end
local shadow = -1
local file = assert(io.open(out .. "/timeline.csv", "w"))
file:write("frame,player_x,player_y,player_y2,has_shadow,shadow_id,alive,shadow_x,shadow_y,offset_y,subpriority,palette_num,palette_15\n")
local function row(frame)
    local p = shadow >= 0 and sprites + shadow * 68 or nil
    local alive = p and (emu:read8(p + 62) & 1) ~= 0
    file:write(string.format("%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d\n", frame,
        s16(emu:read16(sprite + 32)), s16(emu:read16(sprite + 34)), s16(emu:read16(sprite + 38)),
        (emu:read32(objects) >> 22) & 1, shadow, alive and 1 or 0,
        alive and s16(emu:read16(p + 32)) or -1, alive and s16(emu:read16(p + 34)) or -1,
        alive and s16(emu:read16(p + 52)) or -1, alive and emu:read8(p + 67) or -1,
        alive and ((emu:read16(p + 4) >> 12) & 15) or -1, emu:read16(0x0500021E)))
end
row(0)
for frame = 1, 20 do
    emu:runFrame()
    if shadow < 0 then
        for i = 0, 63 do
            local p = sprites + i * 68
            if not before[i] and (emu:read8(p + 62) & 1) ~= 0
                and emu:read16(p + 46) == 255 and emu:read16(p + 52) == 12 then
                assert(shadow < 0, "unique native shadow required"); shadow = i
            end
        end
    end
    -- Sprite tile copies queued by frame 1 are transferred on the next VBlank.
    if frame == 2 and shadow >= 0 then
            local p = sprites + shadow * 68
            local tile = emu:read16(p + 4) & 1023
            local mask = assert(io.open(out .. "/medium-vram.bin", "wb"))
            for j = 0, 63 do mask:write(string.char(emu:read8(0x06010000 + tile * 32 + j))) end
            mask:close()
    end
    row(frame)
end
file:close()
assert(shadow >= 0, "held-action request did not create native shadow")
assert(shadow == tail_free, "shadow did not use the first free slot from the end")
print(string.format("SHADOW player=%d shadow=%d controlled_action=52", player, shadow))
