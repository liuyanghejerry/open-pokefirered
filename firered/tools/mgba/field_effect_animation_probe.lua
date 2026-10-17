-- Restart an existing native effect. Allocation and normal gameplay spawning
-- are deliberately outside this probe; all callbacks and animation code are ROM.
local mode = assert(os.getenv("EFFECT_MODE"))
assert(mode == "grass" or mode == "grass_seek" or mode == "dust")
emu:loadStateFile(assert(os.getenv("EFFECT_STATE")))
local id = mode == "dust" and 60 or 58
local p = 0x0202063C + id * 68
assert((emu:read8(p + 62) & 1) ~= 0)
assert(emu:read32(p + 28) == (mode == "dust" and 0x080DCCE1 or 0x080DB3ED))
if mode == "dust" then
    -- Slot 60 holds another jump impact in this state. Reuse its allocation
    -- with the original ROM dust template, without replacing any ROM code.
    local template = 0x083A5648
    assert(emu:read32(template + 20) == 0x080DCCE1)
    emu:write32(p + 8, emu:read32(template + 8))
    emu:write32(p + 12, emu:read32(template + 12))
    emu:write32(p + 16, emu:read32(template + 16))
    emu:write32(p + 20, template)
    emu:write16(p + 48, 10)
    assert(emu:read32(p + 12) == 0x083A561C, "native dust image table required")
    assert(emu:read16(p + 48) == 10, "native dust effect ID required")
else
    emu:write16(p + 60, 1) -- owner has already left; stop on animEnded
end
emu:write8(p + 42, 0)
emu:write8(p + 43, mode == "grass_seek" and 4 or 0)
emu:write8(p + 44, mode == "grass_seek" and 10 or 0)
emu:write8(p + 63, (emu:read8(p + 63) & ~0x14) | (mode == "grass_seek" and 0 or 4))
local file = assert(io.open(assert(os.getenv("EFFECT_OUT")) .. "/" .. mode .. ".csv", "w"))
file:write("frame,alive,command,delay,beginning,ended\n")
local destroyed = false
local function row(frame)
    -- A later native grass spawn can reuse this slot. Once destroyed, its
    -- replacement is a different effect and is outside this lifecycle trace.
    destroyed = destroyed or (emu:read8(p + 62) & 1) == 0
    if destroyed then file:write(string.format("%d,0,0,0,0,0\n", frame)); return end
    local flags = emu:read8(p + 63)
    file:write(string.format("%d,%d,%d,%d,%d,%d\n", frame,
        emu:read8(p + 62) & 1, emu:read8(p + 43), emu:read8(p + 44) & 63,
        (flags >> 2) & 1, (flags >> 4) & 1))
end
row(0)
for frame = 1, 55 do emu:runFrame(); row(frame) end
file:close()
print("EFFECT_ANIMATION mode=" .. mode .. " sprite=" .. id)
