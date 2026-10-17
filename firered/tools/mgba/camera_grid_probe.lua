-- Controlled sprite-coordinate stream through the original CameraUpdate.
-- The ROM is unchanged. RAM setup is not a normal gameplay movement trace.
local out = assert(os.getenv("CAMERA_OUT"))
emu:loadStateFile(assert(os.getenv("CAMERA_STATE")))
assert(emu:read32(0x080000AC) == 0x45525042)
local function signed16(x) if x >= 32768 then return x - 65536 end; return x end
local sb = emu:read32(0x03005008)
local objects, sprites = 0x02036E38, 0x0202063C
local player = emu:read8(objects + 4)
local candidates = {}
for p = 0x03000000, 0x03008000 - 24, 4 do
    local fn, id = emu:read32(p), emu:read32(p + 4)
    if fn >= 0x08000001 and fn < 0x0A000000 and (fn & 1) == 1 and id < 64 then
        local sprite = sprites + id * 68
        if (emu:read8(sprite + 62) & 5) == 5 and emu:read16(sprite + 46) == player
            and emu:read16(sprite + 48) == 1 and emu:read32(p + 8) == 0
            and emu:read32(p + 12) == 0 and emu:read32(p + 16) == 0
            and emu:read32(p + 20) == 0 then table.insert(candidates, p) end
    end
end
assert(#candidates == 1, "unique initialized gFieldCamera required: " .. #candidates)
local camera = candidates[1]
local follower = sprites + emu:read32(camera + 4) * 68
local npc = emu:read8(objects + 36 + 4)
-- Freeze the NPC used as a second followed sprite; no AI movement joins the
-- controlled pixel stream. The native invisible helper callback is retained.
emu:write32(objects + 36, emu:read32(objects + 36) | 0x100)
local file = assert(io.open(out .. "/timeline.csv", "w"))
file:write("frame,followed_sprite,reset,request_dx,request_dy,sprite_x,sprite_y,speed_x,speed_y,remainder_x,remainder_y,grid_x,grid_y\n")
local function signed32(x) if x >= 2147483648 then return x - 4294967296 end; return x end
local function row(frame, sprite_id, reset, dx, dy)
    local sprite = sprites + sprite_id * 68
    file:write(string.format("%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d\n", frame,
        sprite_id, reset, dx, dy, signed16(emu:read16(sprite + 32)), signed16(emu:read16(sprite + 34)),
        signed32(emu:read32(camera + 8)), signed32(emu:read32(camera + 12)),
        signed32(emu:read32(camera + 16)), signed32(emu:read32(camera + 20)),
        signed16(emu:read16(sb)), signed16(emu:read16(sb + 2))))
end
row(0, player, 0, 0, 0)
local target = player
for frame = 1, 52 do
    local dx, dy, reset = 0, 0, 0
    if frame <= 8 then dx = 1
    elseif frame <= 16 then dx = -1
    elseif frame <= 24 then dy = 1
    elseif frame <= 32 then dy = -1
    elseif frame == 33 then
        target = npc; reset = 1
        -- CameraObjectReset1 sets state zero and immediately invokes the
        -- callback; request the same native initialization on this frame.
        emu:write16(follower + 46, target)
        emu:write16(follower + 48, 0)
    elseif frame <= 37 then dx = 2
    elseif frame <= 41 then dy = -2
    elseif frame == 42 then
        target = player; reset = 1
        emu:write16(follower + 46, target)
        emu:write16(follower + 48, 0)
    elseif frame <= 46 then dx = -2
    elseif frame <= 50 then dy = 2 end
    local sprite = sprites + target * 68
    if frame == 33 then
        emu:write16(sprite + 32, emu:read16(sprites + player * 68 + 32) + 64)
        emu:write16(sprite + 34, emu:read16(sprites + player * 68 + 34) + 32)
    else
        emu:write16(sprite + 32, emu:read16(sprite + 32) + dx)
        emu:write16(sprite + 34, emu:read16(sprite + 34) + dy)
    end
    emu:runFrame()
    row(frame, target, reset, dx, dy)
end
file:close()
print(string.format("CAMERA gFieldCamera=%08X callback=%08X helper=%d player=%d npc=%d", camera,
    emu:read32(camera), emu:read32(camera + 4), player, npc))
