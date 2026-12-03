//! Seven Island Trainer House, battle_tower.c::StartSpecialBattle (mode 2).
use super::*;
use firered_data::ereader_trainer::Speech;

impl FireRedGame {
    pub(super) fn buffer_ereader_speech(&mut self, speech: Option<Speech>) {
        let raw = match speech {
            Some(kind) => self.ereader_trainer.as_ref().unwrap_or(&Default::default()).speech(kind),
            None => vec![255],
        };
        let mut display = String::new();
        for &byte in raw.iter().take_while(|&&byte| byte != 255) {
            match byte {
                0xfe => display.push('\n'),
                0xfa => display.push_str("\\l"),
                _ => {
                    let mut glyph = [255; 10];
                    glyph[0] = byte;
                    display.push_str(&firered_data::hall_of_fame::decode_nickname(&glyph));
                }
            }
        }
        if let Err(error) = self.legacy_set_buffer4_native(raw, display) {
            self.record_legacy_text_fault(error);
        }
    }

    pub(super) fn start_ereader_battle(&mut self) -> Result<(), String> {
        use firered_data::{battle_seen, battle_tower_mon::Context, battle_transition::Transition};
        let card = self.ereader_trainer.as_ref().ok_or("missing visiting trainer")?;
        let map = self.map.name();
        let context = Context {
            player_name: &self.player_name, player_female: self.player_female, language: 2,
            game_version: firered_data::summary_egg::VERSION_FIRE_RED,
            map_section: firered_data::quest_log::native_map_section(map)
                .ok_or_else(|| format!("unknown map section for visiting battle on {map}"))? as u8,
            map_name: firered_data::region_map::native_section_name(map).unwrap_or(map),
        };
        let mons = card.build_party(&self.pokedex, &self.items, &context)
            .map_err(|e| format!("invalid visiting trainer party: {e:?}"))?
            .map(|created| created.mon().clone());
        let appearance = firered_data::trainer_tower::trainer_appearance_by_id(card.trainer_class())
            .ok_or_else(|| format!("unknown visiting trainer class {}", card.trainer_class()))?;
        let mut name_bytes = [255; 10];
        name_bytes[..6].copy_from_slice(&card.name5());
        let name = firered_data::hall_of_fame::decode_nickname(&name_bytes);
        let transition = if u16::from(mons[0].level) < firered_data::battle::party::player_level_sum(&self.party, 1) {
            Transition::PokeballsTrail
        } else {
            Transition::BigPokeball
        };
        let shiny = mons[0].shiny;
        let mut b = Battle::new_trainer(&self.pokedex, self.party.clone(), Vec::from(mons),
            format!("{} {name}", appearance.class_display), self.rng.state());
        b.set_enigma_berry(self.enigma_berry.clone());
        // The card supplies a fixed personality and OT even for the first opponent.
        b.enemy.shiny = shiny;
        b.trainer_name_only = name;
        b.trainer_pic = Some(appearance.picture.clone());
        b.trainer_money_mult = 0;
        b.grants_exp = false;
        b.trick_allowed = false;
        b.ai_flags = 7;
        b.bag = self.bag.clone();
        b.anim_on = self.battle_anim;
        b.battle_style_set = self.battle_style_set;
        b.terrain = firered_data::BattleTerrain::Link.id();
        b.set_map_weather(self.map.instance_battle_weather(self.field_weather));
        self.stamp_battle_loss_context(&mut b);
        b.rng = self.rng.clone();
        b.connect_native_trainer_opening(self.battle_intro_terrain(None).0, 8,
            crate::battle_sendout::NativeFlags(battle_seen::TRAINER | battle_seen::EREADER_TRAINER));
        b.turn_actions = std::mem::take(&mut self.battle_actions);
        self.sfx.bgm(firered_data::sfx::MUS_VS_TRAINER);
        self.begin_trainer_transition(transition);
        self.battle = Some(Box::new(b));
        Ok(())
    }
}
