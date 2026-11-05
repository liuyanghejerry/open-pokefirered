//! Field PP item callbacks from party_menu.c. The move window belongs to
//! this transaction; it never hands input to the legacy StartMenu move page.
use super::*;
use firered_data::{Mon, Pokedex, TextWindow};

const SELECTOR: &[u8] = include_bytes!("../../../assets/mailbox_native/gText_SelectorArrow2.bin");

#[derive(Clone, Copy, Debug)]
enum Kind {
    Restore { all: bool, amount: Option<u16> },
    Boost { max: bool },
}
struct Windows {
    moves: TextWindow,
    prompt: TextWindow,
}
pub(super) struct PpItem {
    kind: Kind,
    slot: u8,
    count: u8,
    native_friendship: bool,
    queued: Option<Option<Windows>>,
    visible: Option<Windows>,
}
impl PpItem {
    pub(super) fn new(game: &FireRedGame, name: &str) -> Option<Self> {
        use bag_use::PpRestoreSpec::*;
        let rule = game.pokedex.item_effect(name);
        let kind = if let Some(max) = bag_use::pp_up_kind_with_effect(name, rule) {
            Kind::Boost { max }
        } else {
            match bag_use::pp_restore_with_effect(name, rule)? {
                One(n) => Kind::Restore { all: false, amount: Some(n) },
                OneFull => Kind::Restore { all: false, amount: None },
                All(n) => Kind::Restore { all: true, amount: Some(n) },
                AllFull => Kind::Restore { all: true, amount: None },
            }
        };
        Some(Self { kind, slot: 0, count: 0, native_friendship: rule.is_none(), queued: None, visible: None })
    }
    fn max_pp(mon: &Mon, slot: usize, dex: &Pokedex) -> u8 {
        let base = mon.moves.get(slot).and_then(|m| dex.move_(&m.0)).map_or(0, |m| m.pp);
        bag_use::max_pp_with_bonus(base, mon.pp_ups[slot])
    }
    /// PokemonItemUseNoEffect: PP MAX excludes Sketch here, although the
    /// actual item-effect function has no Sketch guard for PP MAX.
    fn no_effect(&self, mon: &Mon, dex: &Pokedex) -> bool {
        let slot = usize::from(self.slot);
        if slot >= mon.moves.len().min(4) { return true; }
        match self.kind {
            Kind::Restore { all, .. } => !(0..mon.moves.len().min(4)).any(|i| {
                (all || i == slot) && mon.moves[i].1 != Self::max_pp(mon, i, dex)
            }),
            Kind::Boost { .. } => mon.pp_ups[slot] >= 3 || Self::max_pp(mon, slot, dex) <= 4,
        }
    }
    /// Only the PP branches of PokemonUseItemEffects. Friendship is applied
    /// by the game callback with its actual held item, ball and map section.
    fn apply(&self, mon: &mut Mon, dex: &Pokedex) -> bool {
        let slot = usize::from(self.slot);
        if slot >= mon.moves.len().min(4) { return false; }
        match self.kind {
            Kind::Restore { all, amount } => {
                let mut changed = false;
                for i in 0..mon.moves.len().min(4) {
                    if !all && i != slot { continue; }
                    let max = Self::max_pp(mon, i, dex);
                    if mon.moves[i].1 != max {
                        mon.moves[i].1 = (u32::from(mon.moves[i].1)
                            + u32::from(amount.unwrap_or(127))).min(u32::from(max)) as u8;
                        changed = true;
                    }
                }
                changed
            }
            Kind::Boost { max } => {
                let before = Self::max_pp(mon, slot, dex);
                if mon.pp_ups[slot] >= 3 || (!max && before <= 4) { return false; }
                mon.pp_ups[slot] = if max { 3 } else { mon.pp_ups[slot] + 1 };
                mon.moves[slot].1 = mon.moves[slot].1.wrapping_add(Self::max_pp(mon, slot, dex) - before);
                true
            }
        }
    }
    fn prompt(&self) -> &'static str {
        if matches!(self.kind, Kind::Boost { .. }) { "Boost PP of which?" } else { "Restore which move?" }
    }
    fn queue_window(&mut self, mon: &Mon) -> Result<(), String> {
        let mut moves = TextWindow::new(88, 64, 1);
        let mut prompt = TextWindow::new(120, 16, 1);
        for i in 0..4 {
            let name = mon.moves.get(i).map_or("-", |m| crate::battle::move_label(&m.0));
            let raw = firered_data::quest_log::text::encode_name(&name);
            // FONT_NORMAL maxLetterWidth=10 + letterSpacing=1.
            crate::mailbox_render::paint(&mut moves, &raw, 11, i as u8 * 16 + 2, 1, 0)
                .map_err(|e| format!("PP move text: {e:?}"))?;
        }
        crate::mailbox_render::paint(&mut moves, SELECTOR, 0, 2 + self.slot * 16, 1, 0)
            .map_err(|e| format!("PP cursor: {e:?}"))?;
        let raw = firered_data::quest_log::text::encode_name(self.prompt());
        crate::mailbox_render::paint(&mut prompt, &raw, 0, 2, 1, 0)
            .map_err(|e| format!("PP prompt: {e:?}"))?;
        self.queued = Some(Some(Windows { moves, prompt }));
        Ok(())
    }
    pub(super) fn vblank(&mut self) {
        if let Some(next) = self.queued.take() { self.visible = next; }
    }
    pub(super) fn draw(&self, game: &FireRedGame, fb: &mut FrameBuffer, fade: u8) {
        let Some(w) = &self.visible else { return; };
        let mut layer = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::new(0, 0, 0, 0));
        crate::battle::set_user_frame_type(game.frame_type);
        super::super::super::party_mail_game::draw_window(&mut layer, &w.moves, 144, 88);
        // The prompt uses the fixed 0x58/15 message border, not the
        // player's 0x4f/13 selection border. Its content is 15 tiles wide.
        crate::party_menu::draw_message_window(&mut layer, 2, 130, 133, 157);
        for y in 0..w.prompt.height() {
            for x in 0..w.prompt.width() {
                let c = firered_data::text_codes::WINDOW_PALETTE[usize::from(w.prompt.at(x, y))];
                layer.set_pixel(8 + x as u32, 136 + y as u32, Rgba::rgb(c[0], c[1], c[2]));
            }
        }
        super::super::super::field_tutor_game::blend_layer(fb, &layer, fade);
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"kind":format!("{:?}",self.kind),"slot":self.slot,"count":self.count,
            "visible":self.visible.is_some(),"pending":self.queued.is_some(),"prompt":self.prompt()})
    }
}

// Menu_ProcessInput (NEW keys, wrapping; A takes precedence over B).
#[derive(Debug, PartialEq, Eq)]
enum MoveInput { None, Choose, Cancel, Moved }
fn move_input(slot: &mut u8, count: u8, new: u16) -> MoveInput {
    if new & 1 != 0 { MoveInput::Choose }
    else if new & 2 != 0 { MoveInput::Cancel }
    else if count > 0 && new & 64 != 0 {
        *slot = if *slot == 0 { count - 1 } else { *slot - 1 };
        MoveInput::Moved
    } else if count > 0 && new & 128 != 0 {
        *slot = (*slot + 1) % count;
        MoveInput::Moved
    } else { MoveInput::None }
}

impl Medicine {
    pub(super) fn pp_choose(&mut self, game: &mut FireRedGame, res: &mut Resources) -> Action {
        let pp = self.pp.as_mut().unwrap();
        pp.slot = 0;
        if matches!(pp.kind, Kind::Restore { all: true, .. }) {
            return self.pp_try(game, res);
        }
        game.sfx.play(firered_data::sfx::SE_SELECT);
        pp.count = game.party[self.cursor.slot as usize].moves.len().min(4) as u8;
        if pp.count == 0 {
            self.no_effect(game, res);
        } else if let Err(e) = pp.queue_window(&game.party[self.cursor.slot as usize]) {
            self.error = Some(e);
        } else {
            res.std_message_visible = false;
            if let Some(menu) = &mut game.menu { menu.message.clear(); }
            self.task = MedicineTask::MoveInput;
        }
        Action::None
    }
    pub(super) fn pp_input(&mut self, game: &mut FireRedGame, res: &mut Resources, input: &InputState) -> Action {
        let pp = self.pp.as_mut().unwrap();
        let action = move_input(&mut pp.slot, pp.count, input.pressed_mask());
        if action != MoveInput::None { game.sfx.play(firered_data::sfx::SE_SELECT); }
        match action {
            MoveInput::Choose => {
                pp.queued = Some(None);
                return self.pp_try(game, res);
            }
            MoveInput::Cancel => {
                pp.queued = Some(None);
                res.std_message_visible = true;
                if let Some(menu) = &mut game.menu { menu.message = "Use on which POKéMON?".into(); }
                self.task = MedicineTask::Choose;
            }
            MoveInput::Moved => {
                if let Err(e) = pp.queue_window(&game.party[self.cursor.slot as usize]) { self.error = Some(e); }
            }
            MoveInput::None => {}
        }
        Action::None
    }
    fn pp_try(&mut self, game: &mut FireRedGame, res: &mut Resources) -> Action {
        let no_effect = self.pp.as_ref().unwrap().no_effect(&game.party[self.cursor.slot as usize], &game.pokedex);
        game.sfx.play(firered_data::sfx::SE_SELECT);
        if no_effect {
            self.no_effect(game, res);
            Action::None
        } else {
            self.movie_requested = true;
            Action::CloseParty
        }
    }
    pub(super) fn pp_apply(&mut self, game: &mut FireRedGame, res: &mut Resources) {
        let pp = self.pp.as_ref().unwrap();
        let slot = self.cursor.slot as usize;
        let changed = pp.apply(&mut game.party[slot], &game.pokedex);
        if changed && pp.native_friendship && matches!(pp.kind, Kind::Boost { .. }) {
            game.adjust_friendship(slot, FriendshipEvent::Vitamin);
        }
        // Unlike ordinary medicine, ItemUseCB_RestorePP records the event
        // AFTER returning from PSA and applying the table effect.
        let species = game.pokedex.native_species_id(game.party[slot].species_data()).unwrap_or(0);
        let payload = firered_data::quest_log::UsedItem { item: self.item, species, param: 0xffff }.payload();
        game.record_quest_log_event(firered_data::quest_log::USED_ITEM_EVENT, &payload);
        game.sfx.play(firered_data::sfx::SE_USE_ITEM);
        game.bag.take(&self.name);
        let name = crate::battle::move_label(&game.party[slot].moves[pp.slot as usize].0);
        game.script_strings[0] = name.to_string();
        let message = if matches!(pp.kind, Kind::Boost { .. }) { format!("{name}'s PP increased.") } else { "PP was restored.".into() };
        self.print(game, res, message, true);
        self.task = MedicineTask::AfterText;
    }
}

#[cfg(test)]
#[path = "party_pp_item_tests.rs"]
mod tests;
