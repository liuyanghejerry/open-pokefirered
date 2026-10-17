-- Original NPC held movement. Ended grass waits for its owner to leave.
-- Relocation changes only sprite order; ROM code and callbacks stay original.
local mode = assert(os.getenv("GRASS_ORDER"))
assert(mode == "late" or mode == "early")
emu:loadStateFile(assert(os.getenv("GRASS_STATE")))
local sprites, obj = 0x0202063C, 0x02036E38 + 36
local owner, effect = emu:read8(obj + 4), 57
assert(owner == 2 and emu:read8(obj + 8) == 2)
local p = sprites + effect * 68
assert(emu:read32(p + 28) == 0x080DB3ED)
assert(emu:read16(p + 52) == 0x0213 and emu:read16(p + 54) == 3)
emu:write16(p + 60, 0)
emu:write8(p + 43, 4)
emu:write8(p + 44, 0)
emu:write8(p + 63, (emu:read8(p + 63) & ~4) | 16)
emu:write32(obj, (emu:read32(obj) & ~0x182) | 0x40)
emu:write8(obj + 28, tonumber(os.getenv("GRASS_ACTION")) or 0x50)
emu:write16(sprites + owner * 68 + 50, 0)
local file = assert(io.open(assert(os.getenv("GRASS_OUT")) .. "/" .. mode .. ".csv", "w"))
file:write("frame,owner_sprite,current_x,current_y,previous_x,previous_y,alive,left_flag,ended\n")
local destroyed = false
local function row(frame)
    destroyed = destroyed or (emu:read8(p + 62) & 1) == 0
    file:write(string.format("%d,%d,%d,%d,%d,%d,%d,%d,%d\n", frame, owner,
        emu:read16(obj + 16), emu:read16(obj + 18), emu:read16(obj + 20), emu:read16(obj + 22),
        destroyed and 0 or 1, destroyed and 0 or emu:read16(p + 60),
        destroyed and 0 or ((emu:read8(p + 63) >> 4) & 1)))
end
row(0)
for frame = 1, tonumber(os.getenv("GRASS_FRAMES")) or 20 do
    if mode == "early" and frame == (tonumber(os.getenv("GRASS_RELOCATE")) or 4) then
        local old, new = sprites + owner * 68, sprites + 61 * 68
        for offset = 0, 67 do emu:write8(new + offset, emu:read8(old + offset)) end
        emu:write8(old + 62, emu:read8(old + 62) & ~1)
        emu:write8(obj + 4, 61)
        owner = 61
    end
    emu:runFrame()
    row(frame)
end
file:close()
print("GRASS_ORDER mode=" .. mode)
