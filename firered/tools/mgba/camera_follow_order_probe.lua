-- Real Oak OnFrame script/tasks/held walks. Controlled setup selects the
-- script and requests the invisible camera helper to follow Oak's new sprite.
local out = assert(os.getenv("CAMERA_OUT"))
local early = os.getenv("CAMERA_EARLY") == "1"
emu:loadStateFile(assert(os.getenv("CAMERA_STATE")))
assert(emu:read32(0x080000AC) == 0x45525042)
local function s16(x) return x >= 32768 and x - 65536 or x end
local function s32(x) return x >= 2147483648 and x - 4294967296 or x end
local sb = emu:read32(0x03005008)
local objects, sprites, camera = 0x02036E38, 0x0202063C, 0x03005050
assert(emu:read32(camera) == 0x0805AB31)
local helper_id = emu:read32(camera + 4)
assert(helper_id == 2)
local helper = sprites + helper_id * 68
local target_id = nil
for i = 0, 63 do
    if (emu:read8(sprites + i * 68 + 62) & 1) == 0 then target_id = i; break end
end
assert(target_id ~= nil and target_id > helper_id, "new target must follow helper in sprite pass")
local file = assert(io.open(out .. "/timeline.csv", "w"))
file:write("frame,object_slot,sprite_id,sprite_x,sprite_y,helper_x,helper_y,speed_x,speed_y,remainder_x,remainder_y,grid_x,grid_y,map_group,map_num,current_x,current_y,held_finished\n")
emu:write16(sb + 0x1000 + 2 * 0x50, 2)
for frame = 1, 250 do
    -- Oak's native creation occurs during frame3 before AnimateSprites.
    -- Request helper initialization immediately before that first sprite pass;
    -- the ROM creates and initializes the target, not this probe.
    if frame == 3 then
        emu:write16(helper + 46, target_id)
        emu:write16(helper + 48, 0)
    end
    if frame == 4 and early then
        -- Controlled relocation of an existing native sprite, not a new
        -- object/movement script. Preserve the helper's last sampled pixels.
        local previous = sprites + target_id * 68
        local data = {}
        for j = 0, 67 do data[j] = emu:read8(previous + j) end
        local old_npc = objects + 36
        assert(emu:read8(old_npc + 4) == 1)
        emu:write32(old_npc, emu:read32(old_npc) & ~1)
        for j = 0, 67 do emu:write8(sprites + 68 + j, data[j]) end
        emu:write8(previous + 62, emu:read8(previous + 62) & ~1)
        -- The existing Oak event is physical slot3 in this checkpoint.
        assert((emu:read32(objects + 3 * 36) & 1) ~= 0)
        assert(emu:read8(objects + 3 * 36 + 8) == 3)
        emu:write8(objects + 3 * 36 + 4, 1)
        target_id = 1
        emu:write16(helper + 46, target_id)
    end
    emu:runFrame()
    local slot = nil
    for i = 0, 15 do
        local oe = objects + i * 36
        if (emu:read32(oe) & 1) ~= 0 and emu:read8(oe + 8) == 3
            and emu:read8(oe + 9) == 0 and emu:read8(oe + 10) == 3 then slot = i; break end
    end
    if frame >= 3 then
        assert(slot ~= nil, "native Oak event required")
        local oe = objects + slot * 36
        assert(emu:read8(oe + 4) == target_id, "native new sprite ID changed")
        local sprite = sprites + target_id * 68
        file:write(string.format("%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d\n",
            frame, slot, target_id, s16(emu:read16(sprite + 32)), s16(emu:read16(sprite + 34)),
            s16(emu:read16(helper + 32)), s16(emu:read16(helper + 34)),
            s32(emu:read32(camera + 8)), s32(emu:read32(camera + 12)),
            s32(emu:read32(camera + 16)), s32(emu:read32(camera + 20)),
            s16(emu:read16(sb)), s16(emu:read16(sb + 2)), emu:read8(sb + 4), emu:read8(sb + 5),
            s16(emu:read16(oe + 16)), s16(emu:read16(oe + 18)), (emu:read32(oe) >> 7) & 1))
    end
end
file:close()
print(string.format("CAMERA_ORDER helper=%d target=%d real_oak_script frames=250", helper_id, target_id))
