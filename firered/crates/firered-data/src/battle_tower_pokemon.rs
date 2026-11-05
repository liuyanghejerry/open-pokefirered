//! Original 0x2c-byte BattleTowerPokemon and CreateBattleTowerMon call boundary.
//! Numeric identities and nickname bytes are never inferred from display text.
//! The engine supplies CreateMon/SetMonData/stat primitives, including current
//! player/map metadata; this module must not invent an independent RNG stream.

pub const RECORD_BYTES: usize = 0x2c;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BattleTowerPokemon([u8; RECORD_BYTES]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreateMon {
    pub species: u16,
    pub level: u8,
    pub fixed_iv: u8,
    pub has_fixed_personality: bool,
    pub personality: u32,
    pub ot_id_type: u8,
    pub ot_id: u32,
}

#[cfg(test)]
#[path = "battle_tower_pokemon_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ByteField {
    PpBonuses,
    Friendship,
    HpEv,
    AttackEv,
    DefenseEv,
    SpeedEv,
    SpAttackEv,
    SpDefenseEv,
    AbilityNum,
    HpIv,
    AttackIv,
    DefenseIv,
    SpeedIv,
    SpAttackIv,
    SpDefenseIv,
}

/// The actual engine primitive boundary used by CreateBattleTowerMon. Calls
/// remain ordered and fallible; a failed primitive cannot silently advance to
/// stat calculation or to the next physical enemy-party slot.
pub trait Services {
    type Error;
    fn create_mon(&mut self, args: CreateMon) -> Result<(), Self::Error>;
    fn set_move_slot(&mut self, slot: u8, move_id: u16) -> Result<(), Self::Error>;
    fn set_byte(&mut self, field: ByteField, value: u8) -> Result<(), Self::Error>;
    fn set_held_item(&mut self, item: u16) -> Result<(), Self::Error>;
    fn set_nickname(&mut self, nickname: [u8; 10]) -> Result<(), Self::Error>;
    fn calculate_stats(&mut self) -> Result<(), Self::Error>;
}

impl BattleTowerPokemon {
    pub const fn from_bytes(bytes: [u8; RECORD_BYTES]) -> Self {
        Self(bytes)
    }
    pub fn as_bytes(&self) -> &[u8; RECORD_BYTES] {
        &self.0
    }
    fn halfword(&self, offset: usize) -> u16 {
        u16::from_le_bytes(self.0[offset..offset + 2].try_into().unwrap())
    }
    fn word(&self, offset: usize) -> u32 {
        u32::from_le_bytes(self.0[offset..offset + 4].try_into().unwrap())
    }
    pub fn species(&self) -> u16 {
        self.halfword(0)
    }
    pub fn held_item(&self) -> u16 {
        self.halfword(2)
    }
    pub fn moves(&self) -> [u16; 4] {
        std::array::from_fn(|i| self.halfword(4 + i * 2))
    }
    pub fn level(&self) -> u8 {
        self.0[0x0c]
    }
    pub fn pp_bonuses(&self) -> u8 {
        self.0[0x0d]
    }
    pub fn evs(&self) -> [u8; 6] {
        self.0[0x0e..0x14].try_into().unwrap()
    }
    pub fn ot_id(&self) -> u32 {
        self.word(0x14)
    }
    pub fn ivs(&self) -> [u8; 6] {
        let packed = self.word(0x18);
        std::array::from_fn(|i| ((packed >> (i * 5)) & 31) as u8)
    }
    pub fn ability_num(&self) -> u8 {
        (self.word(0x18) >> 31) as u8
    }
    pub fn personality(&self) -> u32 {
        self.word(0x1c)
    }
    /// All eleven saved bytes remain in the source, including the byte that
    /// SetBoxMonData(NICKNAME) deliberately does not copy to its ten-byte field.
    pub fn saved_nickname(&self) -> [u8; 11] {
        self.0[0x20..0x2b].try_into().unwrap()
    }
    pub fn friendship(&self) -> u8 {
        self.0[0x2b]
    }

    /// pokemon.c::CreateBattleTowerMon. In FR/LG the nickname-language
    /// detection/strip block is commented out: no language write occurs here.
    pub fn create<S: Services>(&self, services: &mut S) -> Result<(), S::Error> {
        // Fixed zero IVs, fixed personality and OT_ID_PRESET (1). CreateMon's
        // initial metadata/stat/moves work belongs to the engine primitive.
        services.create_mon(CreateMon {
            species: self.species(),
            level: self.level(),
            fixed_iv: 0,
            has_fixed_personality: true,
            personality: self.personality(),
            ot_id_type: 1,
            ot_id: self.ot_id(),
        })?;
        for (slot, move_id) in self.moves().into_iter().enumerate() {
            services.set_move_slot(slot as u8, move_id)?;
        }
        services.set_byte(ByteField::PpBonuses, self.pp_bonuses())?;
        services.set_held_item(self.held_item())?;
        services.set_nickname(self.0[0x20..0x2a].try_into().unwrap())?;
        services.set_byte(ByteField::Friendship, self.friendship())?;
        let fields = [
            ByteField::HpEv,
            ByteField::AttackEv,
            ByteField::DefenseEv,
            ByteField::SpeedEv,
            ByteField::SpAttackEv,
            ByteField::SpDefenseEv,
        ];
        for (field, value) in fields.into_iter().zip(self.evs()) {
            services.set_byte(field, value)?;
        }
        services.set_byte(ByteField::AbilityNum, self.ability_num())?;
        let fields = [
            ByteField::HpIv,
            ByteField::AttackIv,
            ByteField::DefenseIv,
            ByteField::SpeedIv,
            ByteField::SpAttackIv,
            ByteField::SpDefenseIv,
        ];
        for (field, value) in fields.into_iter().zip(self.ivs()) {
            services.set_byte(field, value)?;
        }
        services.calculate_stats()
    }
}
