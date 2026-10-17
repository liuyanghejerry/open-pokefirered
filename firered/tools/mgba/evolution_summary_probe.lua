-- Retail BPRE rev0 evolution Summary timing probe.
-- Run only against an isolated ROM copy: headless.c autoloads adjacent .sav.
-- SUMMARY_STATE=<field ss1> SUMMARY_DIR=<existing output directory>
-- /tmp/mgba-headless <isolated rom.gba> evolution_summary_probe.lua
-- Rewrites a disposable state to Caterpie 6, then uses Rare Candy normally.
-- RAM signatures locate gTasks and Summary; no patched ROM or symbol table.
local STATE = assert(os.getenv("SUMMARY_STATE"), "SUMMARY_STATE required")
local DIR = assert(os.getenv("SUMMARY_DIR"), "SUMMARY_DIR required")
local PARTY_SLOT0 = 0x02024284
local RARE_CANDY = 0x44
local KEYS = {A=C.GBA_KEY.A, DOWN=C.GBA_KEY.DOWN, START=C.GBA_KEY.START}
local function read8(a) return emu:read8(a) & 0xFF end
local function read16(a) return emu:read16(a) & 0xFFFF end
local function read32(a) return emu:read32(a) end
local out = assert(io.open(DIR .. "/trace.tsv", "w"))
local function emit(s) out:write(string.format("f=%d %s\n", emu:currentFrame(), s)); out:flush() end
local function frames(n) for _=1,n do emu:runFrame() end end
local SUBSTRUCT_ORDER = {
  {0,1,2,3},{0,1,3,2},{0,2,1,3},{0,3,1,2},{0,2,3,1},{0,3,2,1},
  {1,0,2,3},{1,0,3,2},{2,0,1,3},{3,0,1,2},{2,0,3,1},{3,0,2,1},
  {1,2,0,3},{1,3,0,2},{2,1,0,3},{3,1,0,2},{2,3,0,1},{3,2,0,1},
  {1,2,3,0},{1,3,2,0},{2,1,3,0},{3,1,2,0},{2,3,1,0},{3,2,1,0},
}

-- `set_level <slot> <level> <exp>`: rewrite the growth substruct's exp and the
-- party block's level byte so the mon is one level-up short of its evolution.
local function set_level(slot, level, exp)
  local base = PARTY_SLOT0 + slot * 0x64
  local key = read32(base) ~ read32(base + 4)
  local words = {}
  for i = 0, 11 do
    words[i] = read32(base + 0x20 + i * 4) ~ key
  end
  local at = SUBSTRUCT_ORDER[(read32(base) % 24) + 1][1] * 3  -- growth
  local function get_byte(off)
    return (words[at + off // 4] >> ((off % 4) * 8)) & 0xFF
  end
  local function set_byte(off, v)
    local i = at + off // 4
    local shift = (off % 4) * 8
    local mask = 0xFF << shift
    words[i] = (words[i] & ~mask) | ((v & 0xFF) << shift)
  end
  local before_species = get_byte(0) | (get_byte(1) << 8)
  local before_exp = get_byte(4) | (get_byte(5) << 8)
    | (get_byte(6) << 16) | (get_byte(7) << 24)
  for i = 0, 3 do
    -- struct PokemonSubstruct0: species(2), heldItem(2), experience(4) —
    -- the exp starts at byte 4 of the growth substruct (include/pokemon.h).
    set_byte(4 + i, (exp >> (i * 8)) & 0xFF)
  end
  -- Controlled Caterpie -> Metapod fixture; four occupied moves force Summary.
  set_byte(0, 10)
  set_byte(1, 0)
  set_byte(8, 0) -- PP bonuses
  local attacks = SUBSTRUCT_ORDER[(read32(base) % 24) + 1][2] * 3
  local moves = {15, 33, 173, 129} -- CUT, TACKLE, SNORE, SWIFT
  words[attacks] = moves[1] | (moves[2] << 16)
  words[attacks + 1] = moves[3] | (moves[4] << 16)
  words[attacks + 2] = 30 | (35 << 8) | (15 << 16) | (20 << 24)
  local after_species = get_byte(0) | (get_byte(1) << 8)
  local after_exp = get_byte(4) | (get_byte(5) << 8)
    | (get_byte(6) << 16) | (get_byte(7) << 24)
  for i = 0, 11 do
    emu:write32(base + 0x20 + i * 4, words[i] ~ key)
  end
  local sum = 0
  for i = 0, 11 do
    local w = words[i]
    sum = (sum + (w & 0xFFFF) + ((w >> 16) & 0xFFFF)) & 0xFFFF
  end
  emu:write16(base + 0x1C, sum)
  emu:write8(base + 0x54, level)
  emit(string.format(
    "set_level slot %d lv %d exp %d -> %d (species %d stays %d, substruct %d, checksum %04X)",
    slot, level, before_exp, after_exp, before_species, after_species, at / 3, sum))
end

local function save_block1()
  for _, slot in ipairs({ 0x03005008, 0x0300500C, 0x03005D8C }) do
    local p = read32(slot)
    if p >= 0x02000000 and p < 0x02040000 then
      local layout, count = read16(p + 0x32), read8(p + 0x34)
      if layout > 0 and layout < 600 and count <= 6 then return p end
    end
  end
  error("evolution_probe: no plausible gSaveBlock1Ptr")
end

local function bag_item(item, qty)
  local base = save_block1() + 0x310
  for i = 0, 29 do
    emu:write16(base + i * 4, 0)
    emu:write16(base + i * 4 + 2, 0)
  end
  emu:write16(base, item)
  emu:write16(base + 2, qty)
  emit(string.format("bag_item %d x%d at %08X", item, qty, base))
end

local function hold(name, n, gap)
  local k = KEYS[name]
  emu:addKey(k)
  frames(n)
  emu:clearKey(k)
  frames(gap or 0)
  emit(string.format("hold %s %d +%d -> %s",
                     name, n, gap or 0,
                     string.format("lv=%d hp=%d/%d", read8(PARTY_SLOT0 + 0x54),
                                   read16(PARTY_SLOT0 + 0x56),
                                   read16(PARTY_SLOT0 + 0x58))))
end

local function find_tasks()
  for o = 0, 0x8000 - 0x28 * 16, 4 do
    local ok = true
    for i = 0, 15 do
      local a = 0x03000000 + o + i * 0x28
      local f = read32(a)
      if not (f >= 0x08000000 and f < 0x0A000000) then ok = false break end
      local act = read8(a + 4)
      if act ~= 0 and act ~= 1 then ok = false break end
    end
    if ok then return 0x03000000 + o end
  end
  return nil
end


assert(read32(0x080000AC)==0x45525042 and read8(0x080000BC)==0, "probe requires retail BPRE rev0")
emu:loadStateFile(STATE)
frames(30)
set_level(0, 6, 342)
bag_item(RARE_CANDY, 1)
frames(4)
hold("START", 4, 90)
hold("DOWN", 4, 30)
hold("A", 4, 120)
hold("A", 4, 90)
hold("A", 4, 300)
local tasks = assert(find_tasks(), "gTasks not found")
emit(string.format("gTasks=%08X", tasks))
local function evo()
  for i=0,15 do
    local a=tasks+i*0x28
    if read8(a+4)==1 and read32(a)==0x080CE8DD then
      return read16(a+8),read16(a+0x14)
    end
  end
  return -1,-1
end
local found=false
for i=1,5000 do
  local phase,learn=evo()
  if phase==22 and learn==4 then found=true;break end
  if i%30==1 then emu:addKey(KEYS.A) end
  if i%30==3 then emu:clearKey(KEYS.A) end
  emu:runFrame()
end
emu:clearKey(KEYS.A)
assert(found, "did not reach delete-move Yes/No")
emu:screenshot(DIR .. "/delete-choice.png")
local pid,ot=read32(PARTY_SLOT0),read32(PARTY_SLOT0+4)
local summary=nil
local function locate_summary()
  for a=0x02000000,0x02040000-0x3308,4 do
    if read32(a+0x3290)==pid and read32(a+0x3294)==ot
      and read8(a+0x3208)==2 and read8(a+0x3214)==3 then return a end
  end
end
emit("delete-choice ready")
emu:addKey(KEYS.A)
emu:runFrame()
emu:clearKey(KEYS.A)
local ready=false
for i=1,180 do
  if not summary then summary=locate_summary() end
  local phase,learn=evo()
  local line=string.format("entry=%d cb=%08X evo=%d learn=%d",i,read32(0x030030F4),phase,learn)
  if summary then
    local setup,input=read8(summary+0x3274),read8(summary+0x3288)
    line=line .. string.format(" summary=%08X setup=%d bg=%d sprite=%d strings=%d input=%d",summary,setup,read8(summary+0x3278),read8(summary+0x327C),read8(summary+0x3280),input)
    if setup==16 and input==2 then ready=true end
  end
  emit(line)
  if ready then break end
  emu:runFrame()
end
assert(ready,"Summary never became interactive")
emu:screenshot(DIR .. "/summary-ready.png")
emu:saveStateFile(DIR .. "/summary-ready.ss1")
-- CUT refuses replacement; DOWN starts a potentially multi-frame render.
-- runFrame advances a hardware frame, not necessarily a completed callback.
emu:addKey(KEYS.A);frames(2);emu:clearKey(KEYS.A)
frames(10)
emu:screenshot(DIR .. "/hm-warning.png")
emu:addKey(KEYS.DOWN);frames(2);emu:clearKey(KEYS.DOWN)
for i=1,30 do
  emit(string.format("refresh=%d input=%d",i,read8(summary+0x3288)))
  if read8(summary+0x3288)==2 then break end
  emu:runFrame()
end
assert(read8(summary+0x3288)==2,"move pane did not finish rendering")
frames(2)
emu:screenshot(DIR .. "/tackle-ready.png")
emu:addKey(KEYS.A);frames(2);emu:clearKey(KEYS.A)
local function party_moves()
  local key=read32(PARTY_SLOT0) ~ read32(PARTY_SLOT0+4)
  local at=SUBSTRUCT_ORDER[(read32(PARTY_SLOT0)%24)+1][2]*12
  local first=read32(PARTY_SLOT0+0x20+at) ~ key
  local second=read32(PARTY_SLOT0+0x24+at) ~ key
  return {first & 0xFFFF, first >> 16, second & 0xFFFF, second >> 16}
end
local committed=false
for i=1,100 do
  local phase,learn=evo()
  emit(string.format("return=%d cb=%08X evo=%d learn=%d input=%d",i,read32(0x030030F4),phase,learn,read8(summary+0x3288)))
  local moves=party_moves()
  assert(moves[1]==15 and moves[3]==173 and moves[4]==129,"unselected move changed")
  if phase==22 and learn==7 then
    assert(moves[2]==106,"HARDEN was not written to TACKLE's slot")
    emu:screenshot(DIR .. "/returned.png")
    emit("move committed");committed=true;break
  end
  assert(moves[2]==33,"move changed before evolution accepted the result")
  emu:runFrame()
end
assert(committed,"replacement did not return to evolution")
out:close()
