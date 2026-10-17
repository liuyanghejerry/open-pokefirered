-- Controlled native NPC held jump; early case relocates its entire sprite
-- after frame 3. No ROM code, callback or movement action table is replaced.
local out, mode = assert(os.getenv("SHADOW_OUT")), assert(os.getenv("SHADOW_ORDER"))
assert(mode == "late" or mode == "early" or mode == "reuse")
emu:loadStateFile(assert(os.getenv("SHADOW_STATE")))
local objects, sprites = 0x02036E38, 0x0202063C
local obj = objects + 36
local target = emu:read8(obj + 4)
assert(target == 1 and (emu:read8(obj) & 1) == 1)
local localid, mapnum, mapgroup = emu:read8(obj + 8), emu:read8(obj + 9), emu:read8(obj + 10)
local flags = emu:read32(obj)
emu:write32(obj, (flags & ~0x182) | 0x40)
emu:write8(obj + 28, 0x51) -- original JUMP_RIGHT, sixteen pixels/frames
emu:write16(sprites + target * 68 + 50, 0)
local function signed(x) if x >= 32768 then return x - 65536 end; return x end
local shadow = -1
local file = assert(io.open(out .. "/" .. mode .. ".csv", "w"))
file:write("frame,owner_sprite,owner_x,owner_y,owner_y2,has_shadow,shadow_sprite,alive,shadow_x,shadow_y,offset_y\n")
local function row(frame)
    local p = sprites + target * 68
    local s = shadow >= 0 and sprites + shadow * 68 or nil
    local alive = s and (emu:read8(s + 62) & 1) ~= 0
    file:write(string.format("%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d\n", frame, target,
        signed(emu:read16(p + 32)), signed(emu:read16(p + 34)), signed(emu:read16(p + 38)),
        (emu:read32(obj) >> 22) & 1, shadow, alive and 1 or 0,
        alive and signed(emu:read16(s + 32)) or -1, alive and signed(emu:read16(s + 34)) or -1,
        alive and signed(emu:read16(s + 52)) or -1))
end
row(0)
for frame = 1, 20 do
    if mode ~= "late" and frame == 4 then
        assert(shadow == 60)
        -- Replace a dummy reservation in slot 61; change only the owner's
        -- sprite identity, preserving its native callback and all 68 bytes.
        local source, dest = sprites + target * 68, sprites + 61 * 68
        for i = 0, 67 do emu:write8(dest + i, emu:read8(source + i)) end
        emu:write8(source + 62, emu:read8(source + 62) & ~1)
        emu:write8(obj + 4, 61)
        target = 61
    end
    if mode == "reuse" and frame == 17 then
        assert((emu:read32(obj) & 0x400000) == 0)
        emu:write32(obj, (emu:read32(obj) & ~0x182) | 0x40)
        emu:write8(obj + 28, 0x51)
        emu:write16(sprites + target * 68 + 50, 0)
    end
    emu:runFrame()
    if shadow < 0 then
        for i = 0, 63 do
            local s = sprites + i * 68
            if (emu:read8(s + 62) & 1) ~= 0 and emu:read16(s + 46) == localid
                and emu:read16(s + 48) == mapnum and emu:read16(s + 50) == mapgroup
                and emu:read8(s + 67) == 148 then
                assert(shadow < 0, "unique shadow needed"); shadow = i
            end
        end
    end
    row(frame)
end
file:close()
assert(shadow == 60)
print(string.format("SHADOW_ORDER mode=%s shadow=%d target=%d", mode, shadow, target))
