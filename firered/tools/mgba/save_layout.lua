-- save_layout.lua — M351: ROM-side offsets for the trace keys that were
-- still unwired (tid / pc / boxed / daycare / lastheal). Every offset is
-- verified against the decomp sources:
--   include/global.h                 SaveBlock1/SaveBlock2 layouts
--   include/pokemon_storage_system.h PokemonStorage layout
--   include/pokemon.h                BoxPokemon (80 bytes)
--   include/constants/daycare.h      DAYCARE_MON_COUNT
-- EWRAM layout: gSaveBlock2 / gSaveBlock1 / gPokemonStorage are placed
-- back to back and share one ASLR offset (src/load_save.c:79-81), so
--   gSaveBlock2 base = gSaveBlock1 base - 0xF24
--   storage    base = gSaveBlock2 base + 0xF24 + 0x3D68
-- sizes come from the struct size comments (global.h:359/822).

local M = {}

-- DecryptBoxMon growth-slot lookup (GetSubstruct: personality % 24).
M.SUB_T0 = {0,0,0,0,0,0,1,1,2,3,2,3,1,1,2,3,2,3,1,1,2,3,2,3}

M.SB2_SIZE = 0xF24
M.SB1_SIZE = 0x3D68
M.STORAGE_DELTA = 0x4C8C -- = SB2_SIZE(0xF24) + SB1_SIZE(0x3D68)

M.SB2 = {
  TID    = 0x0A,  -- u8[4] playerTrainerId (global.h:332)
  GENDER = 0x08,  -- u8 playerGender (0 male / 1 female)
}

M.STORAGE = {
  CURRENT_BOX = 0x0000, -- u8 (pokemon_storage_system.h:46)
  BOXES       = 0x0004, -- BoxPokemon[14][30] (u32-aligned; boxNames @0x8344
                        --  pins 4 + 14*30*80 = 0x8340)
  BOX_NAMES   = 0x8344, -- u8[14][9]
}
M.BOXES_COUNT  = 14    -- TOTAL_BOXES_COUNT
M.IN_BOX_COUNT = 30    -- IN_BOX_COUNT
M.BOX_MON_SIZE = 0x50  -- sizeof(struct BoxPokemon)

M.SB1 = {
  LAST_HEAL = 0x001C, -- WarpData: mapGroup@0 s8, mapNum@1 s8 (global.h:765)
  DAYCARE   = 0x2F80, -- struct DayCare (global.h:802)
}
M.DAYCARE_MON_SIZE  = 0x8C  -- BoxPokemon 80 + mail 54 + pad 2 + steps 4
M.DAYCARE_MON_STEPS = 0x88  -- u32 (DaycareMon.steps, global.h:546)
M.DAYCARE_STEP_COUNTER = 0x11A -- u8 DayCare.stepCounter

-- DecryptBoxMon species of the BoxMon at `addr`: growth substruct
-- (secure u32 ^= otId ~ personality) holds the u16 species id.
function M.box_species(read32, addr)
  local band32 = function(v) return v & 0xFFFFFFFF end
  local personality = read32(addr)
  if personality == 0 then return nil end -- empty slot
  local otid = read32(addr + 4)
  local slot = M.SUB_T0[(personality % 24) + 1]
  return (read32(addr + 0x20 + slot * 12) ~ band32(personality ~ otid)) & 0xFFFF
end

-- Extra state keys for the trace snapshot; shapes mirror the engine's
-- st fields (game.rs state_json):
--   tid      u32 trainer id word
--   pc       [box count, current box, mons in current box]
--   boxed    array of per-box counts (14)
--   daycare  { sp, steps } of the first occupied slot, or absent
--   lastheal the last-heal warp's numeric map id (group*256 + num)
function M.extra_keys(read32, read16, read8, sb1, sb2)
  local out = {}
  out.tid = read32(sb2 + M.SB2.TID)
  local sto = sb2 + M.STORAGE_DELTA
  local cur = read8(sto + M.STORAGE.CURRENT_BOX)
  local counts = {}
  for b = 0, M.BOXES_COUNT - 1 do
    local n = 0
    for i = 0, M.IN_BOX_COUNT - 1 do
      local mon = sto + M.STORAGE.BOXES + (b * M.IN_BOX_COUNT + i) * M.BOX_MON_SIZE
      if read32(mon) ~= 0 then n = n + 1 end
    end
    counts[b + 1] = n
  end
  out.pc = { M.BOXES_COUNT, cur, counts[cur + 1] or 0 }
  out.boxed = counts
  local dc = sb1 + M.SB1.DAYCARE
  for i = 0, 1 do
    local mon = dc + i * M.DAYCARE_MON_SIZE
    local sp = M.box_species(read32, mon)
    if sp then
      out.daycare = { sp = sp, steps = read32(mon + M.DAYCARE_MON_STEPS) }
      break
    end
  end
  local lh = sb1 + M.SB1.LAST_HEAL
  local group, num = read8(lh), read8(lh + 1)
  out.lastheal = group * 256 + num
  return out
end

return M
