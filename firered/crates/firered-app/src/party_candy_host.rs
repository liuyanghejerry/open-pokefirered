//! Summary/evolution callbacks retain the native Bag return owner.
use super::*;

impl PartyBagHost {
    pub(in crate::game::party_bag_game) fn medicine_uses_summary(&self) -> bool {
        self.medicine.as_ref().is_some_and(|m| matches!(m.stage, Stage::Summary | Stage::SummaryReturn))
    }
    pub(super) fn candy_summary(&mut self, game: &mut FireRedGame, m: &mut Medicine, input: &InputState) {
        let Some(mut menu) = game.menu.take() else {
            m.error = Some("Rare Candy Summary lost retained StartMenu".into()); return;
        };
        let refs: Vec<_> = game.party.iter().collect();
        let held: Vec<_> = game.party.iter().map(|mon| mon.held_item.is_some()).collect();
        let previous = menu.summary_selection_latched_answer();
        let _ = menu.update(input, &game.bag, &game.items, &game.dex_seen, &game.dex_caught,
            game.has_flag("FLAG_SYS_POKEDEX_GET"), game.party.len(), &held, &refs,
            game.registered_item.as_deref(), game.got_bike, &mut game.sfx);
        if let Some(answer) = menu.summary_selection_latched_answer().filter(|a| Some(*a) != previous) {
            game.vars.set("VAR_0x8005", answer as u16);
        }
        let request = menu.request.take(); game.menu = Some(menu);
        use crate::battle::MenuAction;
        match request {
            Some(MenuAction::LearnMove(mon, slot)) if mon == m.cursor.slot as usize && slot < 4 => {
                m.candy.as_mut().unwrap().replace_slot = Some(slot as u8);
                m.stage = Stage::SummaryReturn;
            }
            Some(MenuAction::SkipLearn(mon)) if mon == m.cursor.slot as usize => {
                m.candy.as_mut().unwrap().replace_slot = None;
                m.stage = Stage::SummaryReturn;
            }
            Some(other) => m.error = Some(format!("Unexpected Rare Candy Summary answer: {other:?}")),
            None => {}
        }
    }
    pub(super) fn candy_handoff(&mut self, game: &mut FireRedGame, m: &mut Medicine, input: &InputState) {
        let Some(c) = &mut m.candy else { return; };
        if c.close_for_summary { self.core.exit_override = Some(Callback::Host(43)); }
        if let Some(to) = c.evolution.take() {
            // PartyMenuTryEvolution frees Party directly. There is no second
            // Party fade or another Candy transaction before BeginEvolution.
            Adapter { game, res: &mut self.resources, input }.effect(Effect::FreePartyPointers);
            self.core.vblank = None;
            c.clear_windows(); m.printer = None; m.printer_task = false;
            let slot = m.cursor.slot as usize;
            let mut evolution = super::super::super::EvolutionScene::new(
                slot, game.party[slot].species.clone(), to, false, None, None);
            // The real Party has already shown the level message and stats.
            // Bypass the legacy caller's 150-frame synthetic pre-text page.
            evolution.phase = super::super::super::EVO_FADE_IN;
            evolution.begin_fade(0, 16, 16, crate::fade::FadeColor::Black, u32::MAX, false);
            game.evolution_scene = Some(Box::new(evolution));
            game.help.disable();
            game.menu = None;
            m.stage = Stage::Evolution;
        }
    }
}
