//! Real storage SUMMARY owner adapter. The existing StartMenu component owns
//! Summary's setup, page/detail/member graphics caches and BG/OBJ fades.
//! Storage retains its party/physical-box/carried owner and its return loader.
use crate::battle::{FieldSummaryFlow, MenuAction, MenuState, StartMenu};
use crate::sfx::SfxBus;
use crate::storage_cursor::Area;
use crate::summary::Page;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::save::{PcBox, PC_BOX_CAPACITY};
use firered_data::Mon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Owner {
    Party,
    Box(usize),
    Held,
}

pub(crate) struct PcSummary {
    menu: Box<StartMenu>,
    owner: Owner,
    /// Summary has its own converted/current Mon cache, as the original does.
    /// This never replaces the sole persisted box payload. Only an actual
    /// move-swap request writes moves and PP Ups back to the retained owner.
    mons: Vec<Mon>,
    slots: Vec<u8>,
    source_index: u8,
    origin_cursor_slot: u8,
    max_index: u8,
    done: bool,
}

/// Original BoxMonToMon: party-only status/HP/mail are recreated, and the
/// derived level/stats come from the boxed EXP/IVs/EVs/nature. Box metadata,
/// moves/PP, marks and raw Pokerus remain intact. This is also the correct
/// conversion for the storage owner's box GRAB/WITHDRAW route.
pub(crate) fn boxed_to_mon(source: &Mon) -> Mon {
    let mut mon = source.clone();
    mon.status = None;
    mon.mail = None;
    let growth = firered_data::Growth::load();
    mon.level = 1;
    for level in 2..=100 {
        if growth.exp_for_level(&mon.species, level) > mon.exp {
            break;
        }
        mon.level = level;
    }
    if firered_data::Pokedex::shared()
        .species(&mon.species)
        .is_some()
    {
        mon.hp = 0;
        mon.max_hp = 0;
        growth.recalc_stats(&mut mon, firered_data::Pokedex::shared());
    }
    mon.hp = mon.max_hp;
    mon
}

impl PcSummary {
    /// Summary owns HELP even when the field's StartMenu is absent.
    pub(crate) fn help_context(&self) -> u8 {
        match self.menu.summary_page {
            Page::Info => 6,
            Page::Skills => 7,
            Page::Moves | Page::MovesInfo => 8,
        }
    }
    /// This constructor is the caller's ShowPokemonSummaryScreen callback.
    /// The next tick starts CB2_SetUpPSS step0; it does not consume the A that
    /// chose SUMMARY, and it does not insert the field-party caller's fade.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        area: Area,
        slot: u8,
        held: Option<&Mon>,
        party: &[Mon],
        boxes: &[PcBox],
        box_index: usize,
        text_speed: u8,
        battle_anim: bool,
    ) -> Option<Self> {
        let (owner, mons, slots, source_index, max_index) = if let Some(mon) = held {
            (Owner::Held, vec![mon.clone()], vec![0], 0, 0)
        } else if area == Area::Party {
            if usize::from(slot) >= party.len() || slot >= 6 {
                return None;
            }
            let mons = party.iter().take(6).cloned().collect::<Vec<_>>();
            let slots = (0..mons.len()).map(|i| i as u8).collect::<Vec<_>>();
            let max = mons.len().saturating_sub(1) as u8;
            (Owner::Party, mons, slots, slot, max)
        } else if area == Area::Box {
            let storage = boxes.get(box_index)?;
            storage.get_slot(usize::from(slot))?;
            let (slots, mons): (Vec<_>, Vec<_>) = storage
                .occupied_slots()
                .map(|(cell, mon)| (cell as u8, boxed_to_mon(mon)))
                .unzip();
            (
                Owner::Box(box_index),
                mons,
                slots,
                slot,
                (PC_BOX_CAPACITY - 1) as u8,
            )
        } else {
            return None;
        };
        let display_index = slots.iter().position(|&cell| cell == source_index)?;
        let mut menu = Box::new(StartMenu::new(text_speed, battle_anim));
        menu.state = MenuState::Summary;
        menu.party_cursor = display_index;
        menu.summary_in_battle = false;
        menu.summary_move_cursors = crate::summary_move_details::MoveCursors::default();
        menu.field_summary_flow = Some(FieldSummaryFlow::Setup(
            crate::summary_transition::SummarySetup::new(mons[display_index].summary_is_egg()),
        ));
        Some(Self {
            menu,
            owner,
            mons,
            slots,
            source_index,
            origin_cursor_slot: slot,
            max_index,
            done: false,
        })
    }

    /// GetLastViewedMonIndex is a physical box cell in PSS_MODE_BOX. A held
    /// singleton returns to its unchanged destination cursor after LoadSavedMon.
    pub fn returned_slot(&self) -> u8 {
        if self.owner == Owner::Held {
            self.origin_cursor_slot
        } else {
            self.source_index
        }
    }

    fn seek(&self, backwards: bool) -> Option<usize> {
        if self.owner == Owner::Held {
            return None;
        }
        let candidates: Vec<u8> = if backwards {
            (0..self.source_index).rev().collect()
        } else {
            (self.source_index.saturating_add(1)..=self.max_index).collect()
        };
        candidates.into_iter().find_map(|physical| {
            let index = self.slots.binary_search(&physical).ok()?;
            // Both SeekToNextMonInBox and the ordinary-party source getter
            // use raw IS_EGG here; effective egg rendering stays a separate
            // Summary cache branch, as in the already verified field flow.
            (self.menu.summary_page == Page::Info || !self.mons[index].is_egg).then_some(index)
        })
    }

    /// False is the Summary exit callback; the storage owner then executes
    /// CB2_ReturnToPokeStorage and its actual reshow loader on the next callback.
    pub fn tick(
        &mut self,
        input: &InputState,
        party: &mut [Mon],
        boxes: &mut [PcBox],
        held: Option<&mut Mon>,
        sfx: &mut SfxBus,
    ) -> bool {
        if self.done {
            return false;
        }
        if matches!(
            self.menu.field_summary_flow,
            Some(FieldSummaryFlow::PartyReturn)
        ) {
            // The shared Summary exit already faded and stopped the cry. Its
            // field-party loader does not belong to a PC callback.
            self.menu.field_summary_flow = None;
            self.done = true;
            return false;
        }
        let refs: Vec<_> = self.mons.iter().collect();
        if self.menu.update_field_summary_flow(&refs, sfx) {
            return true;
        }
        if let Some(sounds) = self.menu.update_summary_generic(input, &refs) {
            for _ in 0..sounds {
                sfx.play(firered_data::sfx::SE_SELECT);
            }
            self.menu.animate_summary_portrait();
        } else if let Some(sounds) = self.menu.update_summary_details(input, &refs, true) {
            for _ in 0..sounds {
                sfx.play(firered_data::sfx::SE_SELECT);
            }
            self.menu.animate_summary_portrait();
        } else if input.is_just_pressed(GbButton::Up) || input.is_just_pressed(GbButton::Down) {
            // PokeSum_SeekToNextMon searches physical cells0..lastIndex and
            // changes LastViewedMonIndex immediately. The old portrait/text
            // remains until the source MemberSwitch's Read/Copy callbacks.
            if let Some(target) = self.seek(input.is_just_pressed(GbButton::Up)) {
                self.source_index = self.slots[target];
                self.menu.field_summary_flow = Some(FieldSummaryFlow::Member {
                    old: self.menu.party_cursor,
                    target,
                    task: crate::summary_transition::MemberSwitch::new(),
                });
                self.menu.update_field_summary_flow(&refs, sfx);
            } else {
                self.menu.animate_summary_portrait();
            }
        } else {
            self.menu.update_normal_summary(input, &refs, sfx);
        }
        drop(refs);
        self.apply_request(party, boxes, held);
        true
    }

    fn apply_request(&mut self, party: &mut [Mon], boxes: &mut [PcBox], held: Option<&mut Mon>) {
        let Some(MenuAction::SwapMoves(index, from, to)) = self.menu.request.take() else {
            return;
        };
        let Some(&physical) = self.slots.get(index) else {
            return;
        };
        let target = match self.owner {
            Owner::Party => party.get_mut(usize::from(physical)),
            Owner::Box(box_index) => boxes
                .get_mut(box_index)
                .and_then(|b| b.get_slot_mut(usize::from(physical))),
            Owner::Held => held,
        };
        if let Some(target) = target {
            if crate::summary_move_details::swap_move_slots(
                &mut target.moves,
                &mut target.pp_ups,
                from,
                to,
            ) {
                // BoxMonToMon's temporary HP/status/stat conversion must not
                // leak back into the persisted BoxMon representation.
                self.mons[index].moves = target.moves.clone();
                self.mons[index].pp_ups = target.pp_ups;
            }
        }
    }

    pub fn draw(&self, fb: &mut FrameBuffer, owner_name: &str, owner_id: u32) {
        if self.done {
            fb.clear(Rgba::BLACK);
            return;
        }
        if !self
            .menu
            .draw_field_summary_flow(fb, &self.mons, owner_name, owner_id)
        {
            self.menu.draw_summary(fb, &self.mons, owner_name, owner_id);
        }
    }

    pub fn debug(&self) -> serde_json::Value {
        serde_json::json!({
            "owner":match self.owner {Owner::Party=>"party",Owner::Box(_)=>"box",Owner::Held=>"held"},
            "box":match self.owner {Owner::Box(index)=>Some(index),_=>None},
            "index":self.source_index,"returned_slot":self.returned_slot(),"max_index":self.max_index,
            "occupied_slots":self.slots,"display_index":self.menu.party_cursor,
            "page":match self.menu.summary_page {Page::Info=>"info",Page::Skills=>"skills",Page::Moves=>"moves",Page::MovesInfo=>"moves_info"},
            "flow":self.menu.field_summary_flow.map(|flow|flow.name()),
            "flow_detail":self.menu.field_summary_flow.map(|flow|format!("{flow:?}")),
            "fade":self.menu.summary_palette_fade.as_ref().map(|fade|serde_json::json!({"bg":fade.bg_coeff(),"obj":fade.obj_coeff(),"active":fade.active()})),
            "flip":self.menu.summary_flip.map(|flip|serde_json::json!({"frame":flip.frame,"back":flip.back})),
            "detail_transition":self.menu.summary_details_transition.map(|task|serde_json::json!({"entering":task.entering,"pending":task.pending,"step":task.step,"hofs":task.hofs})),
            "move_cursor":self.menu.summary_cursor_row,"move_refresh":self.menu.summary_move_refresh,
            "move_swap":self.menu.summary_swap,"done":self.done,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sfx::SfxSource;

    fn mon(species: &str) -> Mon {
        let mut mon = Mon::new(
            firered_data::Pokedex::shared(),
            species,
            20,
            &["TACKLE", "GROWL", "EMBER", "SMOKESCREEN"],
        );
        mon.markings = 0xa5;
        mon.pokerus = 0x20;
        mon.pp_ups = [1, 2, 3, 0];
        mon
    }
    fn step(
        ui: &mut PcSummary,
        party: &mut [Mon],
        boxes: &mut [PcBox],
        held: Option<&mut Mon>,
        bus: &mut SfxBus,
        keys: &[GbButton],
    ) -> bool {
        let mut input = InputState::new();
        for &key in keys {
            input.press(key);
        }
        bus.begin_frame();
        let alive = ui.tick(&input, party, boxes, held, bus);
        bus.finish_frame();
        alive
    }
    fn idle(
        ui: &mut PcSummary,
        party: &mut [Mon],
        boxes: &mut [PcBox],
        bus: &mut SfxBus,
        n: usize,
    ) {
        for _ in 0..n {
            assert!(step(ui, party, boxes, None, bus, &[]));
        }
    }
    fn ready(ui: &mut PcSummary, party: &mut [Mon], boxes: &mut [PcBox], bus: &mut SfxBus) {
        for _ in 0..200 {
            if ui.menu.field_summary_flow.is_none() {
                return;
            }
            assert!(step(ui, party, boxes, None, bus, &[]));
        }
        panic!("PC Summary setup did not finish");
    }

    #[test]
    fn box_summary_converts_only_temporary_party_fields_without_mutating_storage() {
        let expected = mon("CHARMANDER");
        let mut stored = expected.clone();
        stored.level = 1;
        stored.hp = 0;
        stored.max_hp = 1;
        stored.attack = 1;
        stored.defense = 1;
        stored.speed = 1;
        stored.sp_atk = 1;
        stored.sp_def = 1;
        stored.status = Some(firered_data::StatusCondition::Poison);
        let actual = boxed_to_mon(&stored);
        assert_eq!(actual, expected);
        let party = vec![stored.clone()];
        let mut boxes = vec![PcBox::new_default(0)];
        boxes[0].insert_slot(29, stored.clone()).unwrap();
        let before = boxes.clone();
        let ui = PcSummary::new(Area::Box, 29, None, &party, &boxes, 0, 2, true).unwrap();
        assert_eq!(ui.mons[0], expected);
        assert_eq!(ui.max_index, 29);
        assert_eq!(ui.returned_slot(), 29);
        assert_eq!(boxes, before);
        let ui = PcSummary::new(Area::Party, 0, None, &party, &boxes, 0, 2, true).unwrap();
        assert_eq!(
            ui.mons[0], stored,
            "normal party Summary keeps live HP/status"
        );
    }

    #[test]
    fn box_summary_searches_physical_sparse_cells_and_skips_eggs_outside_info() {
        let mut egg = mon("ODDISH");
        egg.is_egg = true;
        let mut boxes = vec![PcBox::new_default(0)];
        boxes[0].insert_slot(0, mon("RATTATA")).unwrap();
        boxes[0].insert_slot(7, egg).unwrap();
        boxes[0].insert_slot(29, mon("CHARMANDER")).unwrap();
        let before = boxes.clone();
        let mut party = Vec::new();
        let mut bus = SfxBus::default();
        let mut ui = PcSummary::new(Area::Box, 0, None, &party, &boxes, 0, 2, true).unwrap();
        ready(&mut ui, &mut party, &mut boxes, &mut bus);
        assert!(step(
            &mut ui,
            &mut party,
            &mut boxes,
            None,
            &mut bus,
            &[GbButton::Down]
        ));
        assert_eq!((ui.source_index, ui.menu.party_cursor), (7, 0));
        idle(&mut ui, &mut party, &mut boxes, &mut bus, 1);
        assert_eq!(
            ui.menu.party_cursor, 0,
            "destroy callback still uses old mon"
        );
        idle(&mut ui, &mut party, &mut boxes, &mut bus, 1);
        assert_eq!(
            ui.menu.party_cursor, 1,
            "source Read commits new cached mon"
        );
        idle(&mut ui, &mut party, &mut boxes, &mut bus, 12);
        assert!(step(
            &mut ui,
            &mut party,
            &mut boxes,
            None,
            &mut bus,
            &[GbButton::Down]
        ));
        assert_eq!(ui.source_index, 29);
        idle(&mut ui, &mut party, &mut boxes, &mut bus, 14);
        assert!(step(
            &mut ui,
            &mut party,
            &mut boxes,
            None,
            &mut bus,
            &[GbButton::Down]
        ));
        assert_eq!(ui.source_index, 29, "no wrap at physical lastIndex29");
        let mut ui = PcSummary::new(Area::Box, 0, None, &party, &boxes, 0, 2, true).unwrap();
        ready(&mut ui, &mut party, &mut boxes, &mut bus);
        step(
            &mut ui,
            &mut party,
            &mut boxes,
            None,
            &mut bus,
            &[GbButton::Right],
        );
        idle(&mut ui, &mut party, &mut boxes, &mut bus, 15);
        assert_eq!(ui.menu.summary_page, Page::Skills);
        step(
            &mut ui,
            &mut party,
            &mut boxes,
            None,
            &mut bus,
            &[GbButton::Down],
        );
        assert_eq!(ui.source_index, 29, "skills skips both holes and raw egg7");
        assert_eq!(boxes, before);
    }

    #[test]
    fn actual_box_summary_detail_swap_writes_only_moves_pp_ups_to_physical_owner() {
        let mut stored = mon("CHARMANDER");
        stored.hp = 0;
        stored.status = Some(firered_data::StatusCondition::Poison);
        let bystander = mon("PIDGEY");
        let mut boxes = vec![PcBox::new_default(0)];
        boxes[0].insert_slot(17, stored.clone()).unwrap();
        boxes[0].insert_slot(29, bystander.clone()).unwrap();
        let mut party = vec![mon("RATTATA")];
        let before_party = party.clone();
        let mut bus = SfxBus::default();
        let mut ui = PcSummary::new(Area::Box, 17, None, &party, &boxes, 0, 2, true).unwrap();
        ready(&mut ui, &mut party, &mut boxes, &mut bus);
        for _ in 0..2 {
            assert!(step(
                &mut ui,
                &mut party,
                &mut boxes,
                None,
                &mut bus,
                &[GbButton::Right]
            ));
            idle(&mut ui, &mut party, &mut boxes, &mut bus, 15);
        }
        assert_eq!(ui.menu.summary_page, Page::Moves);
        step(
            &mut ui,
            &mut party,
            &mut boxes,
            None,
            &mut bus,
            &[GbButton::A],
        );
        idle(&mut ui, &mut party, &mut boxes, &mut bus, 20);
        assert_eq!(ui.menu.summary_page, Page::MovesInfo);
        step(
            &mut ui,
            &mut party,
            &mut boxes,
            None,
            &mut bus,
            &[GbButton::A],
        );
        assert_eq!(ui.menu.summary_swap, Some(0));
        step(
            &mut ui,
            &mut party,
            &mut boxes,
            None,
            &mut bus,
            &[GbButton::Down],
        );
        idle(&mut ui, &mut party, &mut boxes, &mut bus, 2);
        step(
            &mut ui,
            &mut party,
            &mut boxes,
            None,
            &mut bus,
            &[GbButton::A],
        );
        let mut expected = stored;
        expected.moves.swap(0, 1);
        expected.pp_ups.swap(0, 1);
        assert_eq!(boxes[0].get_slot(17), Some(&expected));
        assert_eq!(boxes[0].get_slot(29), Some(&bystander));
        assert_eq!(boxes[0].slot_positions, [17, 29]);
        assert_eq!(party, before_party);
        assert_eq!(ui.mons[0].moves, expected.moves);
        assert_eq!(ui.mons[0].pp_ups, expected.pp_ups);
        assert!(
            ui.mons[0].hp > 0,
            "temporary full HP did not overwrite stored fainted HP"
        );
        assert_eq!(ui.mons[0].status, None);
        assert_eq!(ui.returned_slot(), 17);
    }

    #[test]
    fn held_summary_is_singleton_and_swap_never_writes_destination_or_party() {
        let mut carried = mon("CHARMANDER");
        let mut party = vec![mon("RATTATA")];
        let before_party = party.clone();
        let mut boxes = vec![PcBox::new_default(0)];
        boxes[0].insert_slot(29, mon("PIDGEY")).unwrap();
        let before_boxes = boxes.clone();
        let mut ui =
            PcSummary::new(Area::Box, 29, Some(&carried), &party, &boxes, 0, 2, true).unwrap();
        assert_eq!(
            (ui.source_index, ui.max_index, ui.returned_slot()),
            (0, 0, 29)
        );
        assert!(ui.seek(false).is_none() && ui.seek(true).is_none());
        assert_eq!(ui.mons, [carried.clone()]);
        ui.menu.request = Some(MenuAction::SwapMoves(0, 0, 2));
        let mut expected = carried.clone();
        expected.moves.swap(0, 2);
        expected.pp_ups.swap(0, 2);
        ui.apply_request(&mut party, &mut boxes, Some(&mut carried));
        assert_eq!(carried, expected);
        assert_eq!(ui.mons[0], expected);
        assert_eq!(party, before_party);
        assert_eq!(boxes, before_boxes);
        assert_eq!(ui.returned_slot(), 29);
    }

    #[test]
    fn party_summary_returns_last_viewed_member_and_keeps_other_owners_untouched() {
        let mut party = vec![mon("RATTATA"), mon("PIDGEY"), mon("CHARMANDER")];
        let before = party.clone();
        let mut boxes = vec![PcBox::new_default(0)];
        boxes[0].insert_slot(2, mon("ODDISH")).unwrap();
        let before_boxes = boxes.clone();
        let mut bus = SfxBus::default();
        let mut ui = PcSummary::new(Area::Party, 1, None, &party, &boxes, 0, 2, true).unwrap();
        ready(&mut ui, &mut party, &mut boxes, &mut bus);
        step(
            &mut ui,
            &mut party,
            &mut boxes,
            None,
            &mut bus,
            &[GbButton::Down],
        );
        idle(&mut ui, &mut party, &mut boxes, &mut bus, 14);
        assert_eq!(ui.returned_slot(), 2);
        ui.menu.request = Some(MenuAction::SwapMoves(2, 0, 3));
        ui.apply_request(&mut party, &mut boxes, None);
        let mut expected = before[2].clone();
        expected.moves.swap(0, 3);
        expected.pp_ups.swap(0, 3);
        assert_eq!(party[0..2], before[0..2]);
        assert_eq!(party[2], expected);
        assert_eq!(boxes, before_boxes);
    }

    #[test]
    fn pc_summary_exit_uses_shared_summary_fade_without_field_party_return_loader() {
        let mut party = vec![mon("CHARMANDER")];
        let before = party.clone();
        let mut boxes = vec![PcBox::new_default(0)];
        let mut bus = SfxBus::default();
        let mut ui = PcSummary::new(Area::Party, 0, None, &party, &boxes, 0, 2, true).unwrap();
        // Input in setup belongs to the setup callback and cannot exit/switch.
        for _ in 0..5 {
            assert!(step(
                &mut ui,
                &mut party,
                &mut boxes,
                None,
                &mut bus,
                &[GbButton::A, GbButton::Down]
            ));
            assert_eq!(ui.source_index, 0);
        }
        ready(&mut ui, &mut party, &mut boxes, &mut bus);
        assert!(step(
            &mut ui,
            &mut party,
            &mut boxes,
            None,
            &mut bus,
            &[GbButton::B]
        ));
        assert!(matches!(
            ui.menu.field_summary_flow,
            Some(FieldSummaryFlow::ExitStart)
        ));
        let mut returned = false;
        for _ in 0..100 {
            let alive = step(
                &mut ui,
                &mut party,
                &mut boxes,
                None,
                &mut bus,
                &[GbButton::A],
            );
            assert!(!matches!(
                ui.menu.field_summary_flow,
                Some(
                    FieldSummaryFlow::PartyLoad
                        | FieldSummaryFlow::PartyPopup
                        | FieldSummaryFlow::PartyIn
                )
            ));
            if !alive {
                returned = true;
                break;
            }
        }
        assert!(returned && ui.done);
        assert_eq!(ui.returned_slot(), 0);
        assert_eq!(party, before);
        assert!(bus.recent().iter().any(|e| e.source == SfxSource::Cry));
        assert!(bus
            .recent()
            .iter()
            .any(|e| e.source == SfxSource::CryPollStopClear));
        assert!(PcSummary::new(Area::Box, 29, None, &party, &boxes, 0, 2, true).is_none());
    }
}
