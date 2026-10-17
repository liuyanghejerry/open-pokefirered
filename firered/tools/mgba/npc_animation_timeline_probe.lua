-- Native NPC animation scheduling probe. Controlled setup: trigger the real Pallet Oak rating script by its map var.
-- No ROM patch or movement injection. Native script/tasks/sprites do the work.
local out = assert(os.getenv("MOVE_OUT"))
emu:loadStateFile(assert(os.getenv("MOVE_STATE")))
assert(emu:read32(0x080000AC) == 0x45525042)
local sb = emu:read32(0x03005008)
assert(sb >= 0x02000000 and sb + 0x3D68 <= 0x02040000)
assert(emu:read8(sb + 4) == 3 and emu:read8(sb + 5) == 0, "Pallet required")
local function find_tasks()
    for p = 0x03000000, 0x03008000 - 16 * 40, 4 do
        local ok = true
        for i = 0, 15 do
            local fn = emu:read32(p + i * 40)
            local active = emu:read8(p + i * 40 + 4)
            if fn < 0x08000000 or fn >= 0x0A000000 or active > 1 then ok = false; break end
        end
        if ok then return p end
    end
    error("gTasks signature missing")
end
local tasks = find_tasks()
local file = assert(io.open(out .. "/animation.csv", "w"))
file:write("frame,object_slot,flags,action,current_x,current_y,previous_x,previous_y,sprite_x,sprite_y,sprite_data2,finished,number,command,delay,loop_counter,beginning,ended,paused,h_flip,v_flip\n")
-- VAR_MAP_SCENE_PALLET_TOWN_OAK (0x4050)=2 selects the actual OnFrame scene.
emu:write16(sb + 0x1000 + 2 * 0x50, 2)
for frame = 1, 250 do
    emu:runFrame()
    for slot = 0, 15 do
        local oe = 0x02036E38 + slot * 36
        if (emu:read32(oe) & 1) ~= 0 and emu:read8(oe + 8) == 3 then
            local finished = -1
            for i = 0, 15 do
                local task = tasks + i * 40
                if emu:read8(task + 4) == 1 and emu:read8(task + 7) == 50 then
                    local matches = false
                    for j = 0, 15 do
                        if emu:read8(task + 10 + j) == slot then
                            finished = (emu:read16(task + 8) >> j) & 1
                            matches = true
                        end
                    end
                    if matches then break end
                end
            end
            local sprite = 0x0202063C + emu:read8(oe + 4) * 68
            file:write(string.format("%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d\n", frame, slot,
                emu:read32(oe), emu:read8(oe + 28), emu:read16(oe + 16), emu:read16(oe + 18),
                emu:read16(oe + 20), emu:read16(oe + 22), emu:read16(sprite + 32),
                emu:read16(sprite + 34), emu:read16(sprite + 50), finished,
                emu:read8(sprite + 42), emu:read8(sprite + 43), emu:read8(sprite + 44) & 63,
                emu:read8(sprite + 45), (emu:read8(sprite + 63) >> 2) & 1,
                (emu:read8(sprite + 63) >> 4) & 1, (emu:read8(sprite + 44) >> 6) & 1,
                (emu:read16(sprite + 2) >> 12) & 1, (emu:read16(sprite + 2) >> 13) & 1))
        end
    end
end
file:close()
print(string.format("MOVE gTasks=%08X frames=250 controlled_var=4050", tasks))
