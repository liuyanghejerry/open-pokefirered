//! CreateBattleTowerMon bound to actual Mon objects. Raw nickname/ability and
//! stored stats remain alongside the Mon projection for native battle bindings.
use crate::{
    battle_tower_pokemon::{BattleTowerPokemon, ByteField, CreateMon, Services},
    ItemDb, Mon, Pokedex,
};

pub struct Context<'a> {
    pub player_name: &'a str,
    pub player_female: bool,
    pub language: u8,
    pub game_version: u8,
    pub map_section: u8,
    pub map_name: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Species(u16),
    Move(u16),
    Item(u16),
    Level(u8),
    PrimitiveOrder,
    CreateArguments,
    AbilitySlot(u8),
}

#[derive(Clone, Debug)]
pub struct CreatedPokemon {
    mon: Mon,
    source: BattleTowerPokemon,
    nickname: [u8; 10],
    ability_num: u8,
    stored_stats: [u16; 6],
}
impl CreatedPokemon {
    /// Numeric/stat view for the existing battle engine. Native name/HUD
    /// bindings must use native_nickname(), not re-encode display_name().
    pub fn mon(&self) -> &Mon {
        &self.mon
    }
    pub fn source(&self) -> &BattleTowerPokemon {
        &self.source
    }
    pub fn native_nickname(&self) -> &[u8; 10] {
        &self.nickname
    }
    pub fn ability_num(&self) -> u8 {
        self.ability_num
    }
    /// ATK2/DEF2/etc are the stored normal-form stats; normal GetMonData for
    /// Deoxys exposes FireRed attack-form stats without replacing those bytes.
    pub fn stored_stats(&self) -> [u16; 6] {
        self.stored_stats
    }
    pub fn display_name(&self) -> &str {
        &self.mon.nickname
    }
}

struct Adapter<'a> {
    dex: &'a Pokedex,
    items: &'a ItemDb,
    context: &'a Context<'a>,
    mon: Option<Mon>,
    nickname: [u8; 10],
    ability_num: u8,
    stored_stats: [u16; 6],
}
impl BattleTowerPokemon {
    pub fn build_mon(
        &self,
        dex: &Pokedex,
        items: &ItemDb,
        context: &Context<'_>,
    ) -> Result<CreatedPokemon, Error> {
        let mut adapter = Adapter {
            dex,
            items,
            context,
            mon: None,
            nickname: [255; 10],
            ability_num: 0,
            stored_stats: [0; 6],
        };
        self.create(&mut adapter)?;
        Ok(CreatedPokemon {
            mon: adapter.mon.ok_or(Error::PrimitiveOrder)?,
            source: *self,
            nickname: adapter.nickname,
            ability_num: adapter.ability_num,
            stored_stats: adapter.stored_stats,
        })
    }
}
impl crate::ereader_trainer::EReaderTrainer {
    pub fn build_party(
        &self,
        dex: &Pokedex,
        items: &ItemDb,
        context: &Context<'_>,
    ) -> Result<[CreatedPokemon; 3], Error> {
        let [a, b, c] = self.party();
        Ok([
            a.build_mon(dex, items, context)?,
            b.build_mon(dex, items, context)?,
            c.build_mon(dex, items, context)?,
        ])
    }
}

fn nature_stat(base: u16, level: u8, iv: u8, ev: u8, nature: u8, stat: usize) -> u16 {
    let value = ((2 * u32::from(base) + u32::from(iv) + u32::from(ev) / 4) * u32::from(level) / 100
        + 5) as u16;
    match crate::growth::NATURE_TABLE[usize::from(nature)][stat] {
        1 => value.wrapping_mul(110) / 100,
        -1 => value.wrapping_mul(90) / 100,
        _ => value,
    }
}
impl Adapter<'_> {
    fn mon(&mut self) -> Result<&mut Mon, Error> {
        self.mon.as_mut().ok_or(Error::PrimitiveOrder)
    }
    fn stats(&mut self) -> Result<(), Error> {
        let mon = self.mon.as_mut().ok_or(Error::PrimitiveOrder)?;
        let species = self
            .dex
            .species(&mon.species)
            .ok_or(Error::PrimitiveOrder)?;
        let old_max = self.stored_stats[0];
        let hp = if mon.species == "SHEDINJA" {
            1
        } else {
            crate::growth::stat_hp_full(species.base_hp, mon.level, mon.ivs[0], mon.evs[0])
        };
        let bases = [
            species.base_atk,
            species.base_def,
            species.base_speed,
            species.base_spatk,
            species.base_spdef,
        ];
        self.stored_stats[0] = hp;
        for (i, base) in bases.into_iter().enumerate() {
            self.stored_stats[i + 1] = nature_stat(
                base,
                mon.level,
                mon.ivs[i + 1],
                mon.evs[i + 1],
                mon.nature,
                i,
            );
        }
        // Original unpatched signed delta then native u16 assignment. A new
        // mon has oldMaxHP=0/currentHP=0; fainted mons are never revived here.
        if mon.species == "SHEDINJA" {
            if mon.hp != 0 || old_max == 0 {
                mon.hp = 1;
            }
        } else if mon.hp == 0 && old_max == 0 {
            mon.hp = hp;
        } else if mon.hp != 0 {
            mon.hp = (i32::from(mon.hp) + i32::from(hp) - i32::from(old_max)) as u16;
        }
        mon.max_hp = hp;
        let mut effective = self.stored_stats;
        if mon.species == "DEOXYS" {
            for (i, base) in [180, 20, 150, 180, 20].into_iter().enumerate() {
                effective[i + 1] = nature_stat(
                    base,
                    mon.level,
                    mon.ivs[i + 1],
                    mon.evs[i + 1],
                    mon.nature,
                    i,
                );
            }
        }
        [mon.attack, mon.defense, mon.speed, mon.sp_atk, mon.sp_def] =
            effective[1..].try_into().unwrap();
        Ok(())
    }
}
impl Services for Adapter<'_> {
    type Error = Error;
    fn create_mon(&mut self, args: CreateMon) -> Result<(), Error> {
        if self.mon.is_some() {
            return Err(Error::PrimitiveOrder);
        }
        if args.fixed_iv != 0 || !args.has_fixed_personality || args.ot_id_type != 1 {
            return Err(Error::CreateArguments);
        }
        if args.level > 100 {
            return Err(Error::Level(args.level));
        }
        let name = self
            .dex
            .native_species_name(args.species)
            .ok_or(Error::Species(args.species))?;
        let species = self.dex.species(name).ok_or(Error::Species(args.species))?;
        let growth = self.dex.growth();
        let initial = growth.initial_moveset_at_level(name, args.level);
        let mut mon = Mon::new_with_ivs(self.dex, name, args.level, &initial, [0; 6]);
        mon.moves.resize(4, ("NONE".into(), 0));
        mon.known_moves.clear();
        mon.personality = args.personality;
        mon.nature = (args.personality % 25) as u8;
        mon.ot_id = args.ot_id;
        mon.shiny = mon.shiny_value() < 8;
        mon.ot_name = self.context.player_name.into();
        mon.ot_female = Some(self.context.player_female);
        mon.language = self.context.language;
        mon.met_game = self.context.game_version;
        mon.met_location = Some(self.context.map_section);
        mon.met_place = self.context.map_name.into();
        mon.met_level = args.level;
        mon.female = match species.gender_ratio {
            255 => None,
            254 => Some(true),
            0 => Some(false),
            r => Some((args.personality & 255) < u32::from(r)),
        };
        self.ability_num = if species.abilities.get(1).is_some_and(|a| a != "NONE") {
            (args.personality & 1) as u8
        } else {
            0
        };
        mon.ability = Some(
            species
                .abilities
                .get(usize::from(self.ability_num))
                .cloned()
                .unwrap_or_else(|| "NONE".into()),
        );
        // ZeroMonData precedes the first CalculateMonStats. Constructor stats
        // are a projection only; explicitly restore native zero HP ownership.
        mon.hp = 0;
        mon.max_hp = 0;
        self.mon = Some(mon);
        self.stats()
    }
    fn set_move_slot(&mut self, slot: u8, move_id: u16) -> Result<(), Error> {
        let data = self
            .dex
            .move_by_id(u32::from(move_id))
            .ok_or(Error::Move(move_id))?;
        if slot >= 4 {
            return Err(Error::PrimitiveOrder);
        }
        let value = (data.name.clone(), data.pp);
        self.mon()?.moves[usize::from(slot)] = value;
        Ok(())
    }
    fn set_byte(&mut self, field: ByteField, value: u8) -> Result<(), Error> {
        use ByteField::*;
        if field == AbilityNum {
            if value > 1 {
                return Err(Error::AbilitySlot(value));
            }
            let mon = self.mon.as_mut().ok_or(Error::PrimitiveOrder)?;
            let species = self
                .dex
                .species(&mon.species)
                .ok_or(Error::PrimitiveOrder)?;
            mon.ability = Some(
                species
                    .abilities
                    .get(usize::from(value))
                    .cloned()
                    .unwrap_or_else(|| "NONE".into()),
            );
            self.ability_num = value;
            return Ok(());
        }
        let mon = self.mon()?;
        match field {
            PpBonuses => mon.pp_ups = std::array::from_fn(|i| (value >> (i * 2)) & 3),
            Friendship => mon.friendship = value,
            HpEv => mon.evs[0] = value,
            AttackEv => mon.evs[1] = value,
            DefenseEv => mon.evs[2] = value,
            SpeedEv => mon.evs[3] = value,
            SpAttackEv => mon.evs[4] = value,
            SpDefenseEv => mon.evs[5] = value,
            HpIv => mon.ivs[0] = value,
            AttackIv => mon.ivs[1] = value,
            DefenseIv => mon.ivs[2] = value,
            SpeedIv => mon.ivs[3] = value,
            SpAttackIv => mon.ivs[4] = value,
            SpDefenseIv => mon.ivs[5] = value,
            AbilityNum => unreachable!(),
        }
        Ok(())
    }
    fn set_held_item(&mut self, item: u16) -> Result<(), Error> {
        let value = if item == 0 {
            None
        } else {
            Some(
                self.items
                    .iter()
                    .nth(usize::from(item))
                    .filter(|item| !item.studio_retired)
                    .ok_or(Error::Item(item))?
                    .name
                    .clone(),
            )
        };
        self.mon()?.held_item = value;
        Ok(())
    }
    fn set_nickname(&mut self, nickname: [u8; 10]) -> Result<(), Error> {
        self.nickname = nickname;
        self.mon()?.nickname = crate::hall_of_fame::decode_nickname(&nickname);
        Ok(())
    }
    fn calculate_stats(&mut self) -> Result<(), Error> {
        self.stats()
    }
}

#[cfg(test)]
#[path = "battle_tower_mon_tests.rs"]
mod tests;
