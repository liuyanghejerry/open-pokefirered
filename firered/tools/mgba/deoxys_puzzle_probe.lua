-- BPRE v1.0: warp setup only, then the eleven-touch puzzle uses normal input.
-- DEOXYS_STATE is a field savestate; DEOXYS_OUT holds evidence.
-- This puzzle probe does not verify starter acquisition or party validity.
local state = assert(os.getenv("DEOXYS_STATE"), "DEOXYS_STATE required")
local out = assert(os.getenv("DEOXYS_OUT"), "DEOXYS_OUT required")
local function wait(n) for _ = 1,n do emu:runFrame() end end
local function block()
    for _, slot in ipairs({0x03005008, 0x0300500C, 0x03005D8C}) do
        local p = emu:read32(slot)
        if p >= 0x02000000 and p < 0x02040000 and emu:read16(p + 0x32) > 0 and emu:read16(p + 0x32) < 600 then return p end
    end
    error("SaveBlock1 not found")
end
local function var(id) return emu:read16(block() + 0x1000 + 2 * (id - 0x4000)) end
local function tap(k) emu:addKey(k); wait(1); emu:clearKey(k); wait(24) end
local function walk(x, y)
    for _ = 1, 300 do
        local p = block()
        local px, py = emu:read16(p), emu:read16(p + 2)
        if px == x and py == y then wait(24); return end
        local k
        if px < x then k = C.GBA_KEY.RIGHT elseif px > x then k = C.GBA_KEY.LEFT
        elseif py < y then k = C.GBA_KEY.DOWN else k = C.GBA_KEY.UP end
        emu:addKey(k); wait(1); emu:clearKey(k)
    end
    error("walk failed")
end
local function record(stage)
    local p = block()
    print(string.format("touch=%d stage=%d steps=%d map=%d/%d player=%d,%d",
        stage, var(0x403E), var(0x4026), emu:read8(p + 4), emu:read8(p + 5), emu:read16(p), emu:read16(p + 2)))
    emu:screenshot(out .. "/stage_" .. stage .. ".png")
end
emu:loadStateFile(state); wait(30)
emu:addKey(C.GBA_KEY.UP)
for _ = 1,48 do
    emu:runFrame()
    emu:write8(0x02031DBC,2); emu:write8(0x02031DBD,56); emu:write8(0x02031DBE,255); emu:write8(0x02031DBF,0)
    emu:write16(0x02031DC0,15); emu:write16(0x02031DC2,13)
end
emu:clearKey(C.GBA_KEY.UP); wait(300); record(0)
local approaches = {
    {15,13,C.GBA_KEY.UP}, {12,14,C.GBA_KEY.LEFT}, {15,9,C.GBA_KEY.UP},
    {19,13,C.GBA_KEY.DOWN}, {13,11,C.GBA_KEY.LEFT}, {17,11,C.GBA_KEY.RIGHT},
    {15,13,C.GBA_KEY.DOWN}, {12,14,C.GBA_KEY.LEFT}, {18,14,C.GBA_KEY.RIGHT},
    {15,14,C.GBA_KEY.DOWN}, {15,11,C.GBA_KEY.UP},
}
for stage, approach in ipairs(approaches) do
    walk(approach[1], approach[2]); tap(approach[3]); tap(C.GBA_KEY.A)
    if stage < 11 then
        wait(40); record(stage)
        assert(var(0x403E) == stage, "original puzzle rejected the route")
    else
        wait(750); record(stage)
        local base = 0x0202402C -- gEnemyParty[0], BPRE v1.0.
        local pid, ot = emu:read32(base), emu:read32(base + 4)
        local key = pid ~ ot
        local growthSlots = {0,0,0,0,0,0,1,1,2,3,2,3,1,1,2,3,2,3,1,1,2,3,2,3}
        local miscSlots = {3,2,3,2,1,1,3,2,3,2,1,1,3,2,3,2,1,1,0,0,0,0,0,0}
        local row = pid % 24 + 1
        local species = (emu:read32(base + 0x20 + growthSlots[row] * 12) ~ key) & 0xFFFF
        local ribbons = emu:read32(base + 0x20 + miscSlots[row] * 12 + 8) ~ key
        local level = emu:read8(base + 0x54)
        local fateful = (ribbons >> 31) & 1
        print(string.format("event species=%d level=%d fateful=%d personality=%08X ot=%08X", species, level, fateful, pid, ot))
        assert(species == 410 and level == 30 and fateful == 1, "original event mon metadata differs")
    end
end
