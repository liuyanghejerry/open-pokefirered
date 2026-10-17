-- BPRE v1.0 controlled fixture, not a normal-playthrough checkpoint.
-- RESIDUAL_STATE: controlled-menu.ss1 produced by truant_probe.lua.
-- RESIDUAL_OUT: existing directory. HP/enemy move are injected; ordinary
-- keys trigger weather, the faint prompt, party selection and later turns.
local out=assert(os.getenv("RESIDUAL_OUT"), "RESIDUAL_OUT required")
local state=assert(os.getenv("RESIDUAL_STATE"), "RESIDUAL_STATE required")
local function frames(n) for _=1,n do emu:runFrame() end end
local function tap(k) emu:addKey(k);frames(2);emu:clearKey(k);frames(1200) end
local function record(label)
 print(string.format('%s own_hp=%d own_pp=%d foe_pp=%d truant=%d foe_hp=%d',label,emu:read16(0x02023C0C),emu:read8(0x02023C08),emu:read8(0x02023C60),emu:read8(0x02023E24)&1,emu:read16(0x02023C64)))
 emu:screenshot(out..'/'..label..'.png')
end
emu:loadStateFile(state)
assert(emu:read16(0x02023BE4)==366 and emu:read8(0x02023C04)==54, 'Slaking fixture required')
emu:write16(0x02023C0C,1);emu:write16(0x020242DA,1)
emu:write16(0x02023C48,201)
-- The snapshot may already hold the enemy's initial AI choice. Allow it
-- to finish and pick the injected SANDSTORM on the following turn.
for i=1,4 do
 tap(C.GBA_KEY.A);tap(C.GBA_KEY.A);frames(1200);record('weather_turn_'..i)
 if emu:read16(0x02023C0C)==0 then break end
end
assert(emu:read16(0x02023C0C)==0,'weather did not faint active')
tap(C.GBA_KEY.A);record('replace_question')
tap(C.GBA_KEY.A);record('replace_party')
tap(C.GBA_KEY.DOWN);tap(C.GBA_KEY.A);tap(C.GBA_KEY.A);frames(1200);record('weather_backup_entered')
assert(emu:read16(0x02023C0C)==500 and (emu:read8(0x02023E24)&1)==1,'backup entry mismatch')
emu:write16(0x02023BF0,150);emu:write8(0x02023C08,40)
tap(C.GBA_KEY.A);tap(C.GBA_KEY.A);frames(1200);record('weather_backup_next_loaf')
assert(emu:read16(0x02023C0C)==469 and emu:read8(0x02023C08)==40 and (emu:read8(0x02023E24)&1)==0)
tap(C.GBA_KEY.A);tap(C.GBA_KEY.A);frames(1200);record('weather_backup_second_action')
assert(emu:read16(0x02023C0C)==438 and emu:read8(0x02023C08)==39 and (emu:read8(0x02023E24)&1)==1)
-- With one HP left on the victim, LIQUID_OOZE transfers one point, not
-- maxHP/8: the enemy planter starts at two HP and must survive at one.
emu:loadStateFile(state)
emu:write16(0x02023C0C,1);emu:write16(0x020242DA,1)
emu:write8(0x02023C04,64) -- LIQUID_OOZE on the player victim
emu:write16(0x02023C64,2)
emu:write16(0x02023C48,73) -- LEECH_SEED
for i=1,8 do
 tap(C.GBA_KEY.A);tap(C.GBA_KEY.A);frames(1200);record('ooze_turn_'..i)
 if emu:read16(0x02023C0C)==0 then break end
end
assert(emu:read16(0x02023C0C)==0 and emu:read16(0x02023C64)==1, 'LIQUID_OOZE transfer must be actual HP lost')
print('RESIDUAL controlled ROM cases passed')
