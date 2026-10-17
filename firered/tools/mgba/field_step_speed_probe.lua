-- Original held movement, no sprite/coordinate/animation writes after issuance.
emu:loadStateFile(assert(os.getenv("STEP_STATE")))
local obj, sprites = 0x02036E38 + 36, 0x0202063C
local id = emu:read8(obj + 4)
assert(id == 2 and emu:read8(obj + 8) == 2)
local sprite = sprites + id * 68
local x, y = emu:read16(sprite + 32), emu:read16(sprite + 34)
emu:write32(obj, (emu:read32(obj) & ~0x182) | 0x40)
emu:write8(obj + 28, assert(tonumber(os.getenv("STEP_ACTION"))))
emu:write16(sprite + 50, 0)
local file = assert(io.open(assert(os.getenv("STEP_CSV")), "w"))
file:write("frame,pixel_dx,pixel_dy,current_x,previous_x,finished\n")
local function row(frame)
    file:write(string.format("%d,%d,%d,%d,%d,%d\n",frame,
        emu:read16(sprite+32)-x,emu:read16(sprite+34)-y,
        emu:read16(obj+16),emu:read16(obj+20),(emu:read32(obj)>>7)&1))
end
row(0)
for frame=1,assert(tonumber(os.getenv("STEP_FRAMES"))) do emu:runFrame();row(frame) end
file:close()
print("STEP_SPEED done")
