//! Evolution-stone Party checks and the post-PSA callback.
use super::*;

#[derive(Default)]
pub(super) struct Stone {
    pub(super) blocked: bool,
    target: Option<String>,
}
impl Stone {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"national_dex_blocked":self.blocked,"target":self.target})
    }
    fn target(game: &FireRedGame, slot: usize, item: &str, checking: bool) -> Option<String> {
        let mon = game.party.get(slot)?;
        if mon.is_egg || (!checking && mon.held_behavior() == Some("EVERSTONE")) {
            return None;
        }
        let item = format!("ITEM_{}", game.items.behavior_name(item));
        game.pokedex.growth().evolve_at_item(&mon.species, &item)
    }
    fn national_blocked(game: &FireRedGame, target: &str) -> bool {
        !game.national_dex_enabled()
            && game.pokedex.native_species_id(target).is_some_and(|id| id > 151)
    }
    fn description(game: &FireRedGame, slot: usize, item: &str) -> Option<&'static [u8]> {
        Self::target(game, slot, item, true).is_none().then_some(
            include_bytes!("../../../assets/evolution_stone_native/NoUse.bin").as_slice())
    }
}

impl Medicine {
    pub(super) fn stone_choose(&mut self, game: &mut FireRedGame, res: &mut Resources) -> Action {
        // The shared chooser already emitted this callback's SE_SELECT.
        let Some(target) = Stone::target(game, self.cursor.slot as usize, &self.name, false) else {
            self.no_effect(game, res);
            return Action::None;
        };
        let stone = self.stone.as_mut().unwrap();
        stone.blocked = Stone::national_blocked(game, &target);
        stone.target = Some(target);
        self.movie_requested = true;
        Action::CloseParty
    }
}

impl PartyBagHost {
    pub(super) fn stone_after_movie(&mut self, game: &mut FireRedGame, m: &mut Medicine) -> bool {
        if m.stone.as_ref().unwrap().blocked {
            // StartUseItemAnim_CantEvolve returns straight to the saved Bag
            // callback. Neither the effect nor the transaction runs.
            self.return_from_medicine(game);
            return false;
        }
        let slot = m.cursor.slot as usize;
        let Some(to) = Stone::target(game, slot, &m.name, false) else {
            m.error = Some("Evolution-stone target changed during PSA".into());
            return true;
        };
        // CB2_UseEvolutionStone starts the scene, records the original species
        // and removes the stone now. The later species swap must not charge it.
        let mut evolution = super::super::super::EvolutionScene::new(
            slot, game.party[slot].species.clone(), to, true, None, None);
        evolution.phase = super::super::super::EVO_FADE_IN;
        evolution.begin_fade(0, 16, 16, crate::fade::FadeColor::Black, u32::MAX, false);
        game.evolution_scene = Some(Box::new(evolution));
        let species = game.pokedex.native_species_id(game.party[slot].species_data()).unwrap_or(0);
        let payload = firered_data::quest_log::UsedItem { item: m.item, species, param: 0xffff }.payload();
        game.record_quest_log_event(firered_data::quest_log::USED_ITEM_EVENT, &payload);
        game.bag.take(&m.name);
        self.core.vblank = None;
        m.printer = None;
        m.printer_task = false;
        game.menu = None;
        game.help.disable();
        m.stage = Stage::Evolution;
        true
    }
}

pub(super) fn draw_party(m: &Medicine, game: &FireRedGame, fb: &mut FrameBuffer,
    fade: &crate::fade::PaletteFade, message_visible: bool) {
    let Some(menu) = &game.menu else { return; };
    let refs: Vec<_> = game.party.iter().collect();
    // ITEM_CHECK ignores Everstone and the National Dex gate. Compatible
    // members keep their ordinary HP fields; only the others show "No use.".
    let descriptions: Vec<_> = (0..refs.len())
        .map(|slot| Stone::description(game, slot, &m.name)).collect();
    let screen = crate::party_menu::PartyScreen {
        party: &refs, slot_id: (usize::from(m.cursor.slot) < refs.len()).then_some(m.cursor.slot as usize),
        on_field: &[], age: menu.party_age, message: &menu.message,
        action_menu: None, move_window: None, field_move_desc: None,
    };
    crate::party_menu::draw_palette_faded_with_descriptions(fb,
        firered_data::party_menu::Layout::Single, &screen, fade, message_visible, &descriptions);
}

#[cfg(test)]
#[path = "party_evolution_stone_tests.rs"]
mod tests;
