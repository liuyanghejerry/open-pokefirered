//! Native party leaf of the two Poke Dude demonstrations (`party_menu.c`).
//! The caller supplies an isolated tutorial party/inventory. The real save,
//! party, inventory and Battle owner are never written by this screen.

use super::{text_speed_per_char, Dialogue, NamingPcPrinter};
use crate::fade::{FadeColor, PaletteFade};
use crate::sfx::SfxBus;
use crate::teachy_demo::{Demo, Effect, Inputs, Kind, Outcome};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::InputState;
use firered_data::{Bag, ItemDb, Mon};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leaf {
    None,
    MedicinePrinter,
    Closing,
}

pub(super) struct TeachyParty {
    demo: Demo,
    initialized: bool,
    text_speed: u8,
    cursor: usize,
    action_menu: bool,
    /// Window/sprite pixels are not reloaded by TrySwitchInPokemon's swap.
    displayed_party: Vec<Mon>,
    dialogue: Option<Dialogue>,
    printer: Option<NamingPcPrinter>,
    leaf: Leaf,
    fade: Option<PaletteFade>,
    visible_fade: Option<PaletteFade>,
    transfer_pending: bool,
    age: u32,
    visible_age: u32,
    result: Option<(Outcome, bool)>,
}

impl TeachyParty {
    pub(super) fn new(kind: Kind, text_speed: u8) -> Self {
        assert!(matches!(kind, Kind::StatusParty | Kind::MatchupsParty));
        Self {
            demo: Demo::new(kind),
            initialized: false,
            text_speed,
            cursor: 0,
            action_menu: false,
            displayed_party: Vec::new(),
            dialogue: None,
            printer: None,
            leaf: Leaf::None,
            fade: None,
            visible_fade: None,
            transfer_pending: false,
            age: 0,
            visible_age: 0,
            result: None,
        }
    }

    pub(super) fn callback(
        &mut self,
        input: &InputState,
        party: &mut [Mon],
        _bag: &mut Bag,
        _items: &ItemDb,
        sfx: &mut SfxBus,
    ) -> Option<(Outcome, bool)> {
        if self.result.is_some() {
            return self.result;
        }
        if !self.initialized {
            // CB2_InitPartyMenu's non-link loop loads the native resources in
            // this callback, arms the source -2 fade and installs UpdateParty.
            // Its newly created priority0 party task first runs next callback.
            self.displayed_party = party.to_vec();
            self.begin_fade(-2, 16, 0);
            self.initialized = true;
            return None;
        }

        // Task_ClosePartyMenuAfterText (priority0) observes the priority1
        // printer task from the preceding callback. EOS cannot close the
        // window on the very callback which consumed the terminal token.
        if self.leaf == Leaf::MedicinePrinter && self.printer.as_ref().is_some_and(|p| !p.active) {
            self.begin_fade(-2, 0, 16);
            self.leaf = Leaf::Closing;
        }
        let complete = self.leaf == Leaf::Closing && !self.fade_active();
        let effects = self.demo.callback(Inputs {
            new_keys: input.pressed_mask(),
            fade_active: self.fade_active(),
            leaf_complete: complete,
            ..Inputs::default()
        });
        for effect in effects {
            match effect {
                Effect::PartyRight => {
                    // Single battle UpdateCurrentPartySelection(...RIGHT)
                    // advances from the large slot0 to the first right row.
                    if party.len() > 1 {
                        self.cursor = 1;
                        self.age = 0; // AnimatePartySlot resets both old/new icon animations.
                        sfx.play(firered_data::sfx::SE_SELECT);
                    }
                }
                Effect::PartySelection => self.action_menu = true,
                Effect::PartyMedicine => self.medicine(party, sfx),
                Effect::PartySendOut => {
                    // CursorCB_SendMon: SHIFT's callback is shared with SEND
                    // OUT. The fixed tutorial's healthy second mon is eligible.
                    sfx.play(firered_data::sfx::SE_SELECT);
                    self.action_menu = false;
                    if self.cursor < party.len()
                        && self.cursor != 0
                        && party[self.cursor].hp > 0
                        && !party[self.cursor].summary_is_egg()
                    {
                        party.swap(0, self.cursor);
                        self.begin_fade(-2, 0, 16);
                        self.leaf = Leaf::Closing;
                    }
                }
                Effect::Fade {
                    delay, start, end, ..
                } => self.begin_fade(i32::from(delay), start, end),
                Effect::PlaySe(id) => {
                    sfx.play(id);
                }
                Effect::Finish { outcome, cancelled } => self.result = Some((outcome, cancelled)),
                _ => unreachable!("non-party Teachy demo effect {effect:?}"),
            }
        }
        // The message's newly created priority1 task also runs on the frame of
        // ItemUseCB_MedicineStep, after that priority0 medicine callback.
        if self.leaf == Leaf::MedicinePrinter {
            if let (Some(dialogue), Some(printer)) = (&mut self.dialogue, &mut self.printer) {
                if printer.tick(
                    dialogue,
                    text_speed_per_char(self.text_speed) as usize,
                    input,
                ) {
                    sfx.play(firered_data::sfx::SE_SELECT);
                }
            }
        }
        self.age = self.age.wrapping_add(1); // AnimateSprites, once per callback.
        if !self.transfer_pending {
            if let Some(fade) = self.fade.as_mut() {
                fade.tick();
                self.transfer_pending = fade.active() && !fade.finishing();
            }
        }
        self.result
    }

    fn medicine(&mut self, party: &mut [Mon], sfx: &mut SfxBus) {
        let Some(mon) = party.get_mut(self.cursor) else {
            return;
        };
        let dex = firered_data::Pokedex::load();
        let outcome = crate::bag_use::apply_item_to_pokemon(
            "ANTIDOTE",
            mon,
            &firered_data::Growth::load(),
            &dex,
        );
        let text = match outcome {
            crate::bag_use::ItemApplyOutcome::Used { message, .. } => {
                sfx.play(firered_data::sfx::SE_USE_ITEM);
                // Pokedude_ChooseMonForInBattleItem uses REUSABLE_ITEM: the
                // original medicine step deliberately does not RemoveBagItem.
                if let Some(display) = self.displayed_party.get_mut(self.cursor) {
                    *display = mon.clone();
                }
                message
            }
            crate::bag_use::ItemApplyOutcome::NoEffect { message } => {
                sfx.play(firered_data::sfx::SE_SELECT);
                message
            }
            _ => unreachable!("Antidote only has the native status medicine outcome"),
        };
        let mut dialogue = Dialogue::new(&text.replace('\n', "\\n"));
        dialogue.box_age = super::FIELD_BOX_DRAW_FRAMES;
        self.dialogue = Some(dialogue);
        self.printer = Some(NamingPcPrinter::new());
        self.leaf = Leaf::MedicinePrinter;
    }

    fn fade_active(&self) -> bool {
        self.fade.as_ref().is_some_and(PaletteFade::active)
    }
    fn begin_fade(&mut self, delay: i32, from: u8, to: u8) {
        let obj_first = self.fade.as_ref().is_some_and(|f| !f.next_is_bg());
        self.fade = Some(PaletteFade::begin(
            delay,
            from,
            to,
            FadeColor::Black,
            obj_first,
        ));
        // BeginNormalPaletteFade copies PLTT immediately; later updates wait
        // for the separate VBlank transfer, including its pending-buffer gate.
        self.visible_fade = self.fade;
        self.transfer_pending = false;
    }

    pub(super) fn vblank(&mut self) {
        if self.initialized {
            self.visible_fade = self.fade;
            self.visible_age = self.age;
            self.transfer_pending = false;
        }
    }

    pub(super) fn draw(&self, fb: &mut FrameBuffer, party: &[Mon]) {
        if !self.initialized {
            fb.clear(Rgba::BLACK);
            return;
        }
        let shown = if self.displayed_party.is_empty() {
            party
        } else {
            &self.displayed_party
        };
        let refs: Vec<_> = shown.iter().take(6).collect();
        // CHOOSE_MON selects ACTIONS_SHIFT, not ACTIONS_SEND_OUT.
        let actions = ["SHIFT", "SUMMARY", "CANCEL"];
        let screen = crate::party_menu::PartyScreen {
            party: &refs,
            slot_id: Some(self.cursor),
            on_field: &[0],
            age: self.visible_age,
            message: if self.demo.kind == Kind::StatusParty {
                firered_data::party_menu::USE_ON_WHICH_MON
            } else {
                firered_data::party_menu::choose_mon_message(
                    refs.iter().filter(|m| m.hp > 0).count(),
                    false,
                )
            },
            action_menu: self
                .action_menu
                .then(|| crate::party_menu::ActionMenu::rows(&actions, 0)),
            move_window: None,
            field_move_desc: None,
        };
        if let Some(fade) = self.visible_fade.as_ref() {
            crate::party_menu::draw_palette_faded(
                fb,
                firered_data::party_menu::Layout::Single,
                &screen,
                fade,
            );
        } else {
            crate::party_menu::draw(fb, firered_data::party_menu::Layout::Single, &screen);
        }
        if let Some(dialogue) = self.dialogue.as_ref() {
            let mut budget = dialogue.revealed;
            let lines: Vec<String> = dialogue
                .current()
                .lines
                .iter()
                .map(|line| {
                    let out = line.chars().take(budget).collect();
                    budget = budget.saturating_sub(line.chars().count());
                    out
                })
                .collect();
            let mut overlay = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(fb.width, fb.height),
                Rgba::new(0, 0, 0, 0),
            );
            crate::battle::draw_item_party_message(&mut overlay, &lines.join("\n"));
            let coeff = self.visible_fade.as_ref().map_or(0, PaletteFade::bg_coeff);
            for (dst, src) in fb
                .data
                .chunks_exact_mut(4)
                .zip(overlay.data.chunks_exact(4))
            {
                if src[3] != 0 {
                    let c = crate::fade::blend_rgb(
                        Rgba::new(src[0], src[1], src[2], src[3]),
                        FadeColor::Black,
                        coeff,
                    );
                    dst.copy_from_slice(&[c.r, c.g, c.b, c.a]);
                }
            }
        }
    }

    pub(super) fn help_context(&self) -> u8 {
        5
    } // HELPCONTEXT_PARTY_MENU

    pub(super) fn debug_state(&self) -> serde_json::Value {
        serde_json::json!({"kind":format!("{:?}",self.demo.kind),"timer":self.demo.timer,
            "cursor":self.cursor,"action_menu":self.action_menu,"leaf":format!("{:?}",self.leaf),
            "printer_active":self.printer.as_ref().is_some_and(|p|p.active),
            "message":self.dialogue.as_ref().map(|d|d.current().lines.join("\n")),
            "revealed":self.dialogue.as_ref().map_or(0,|d|d.revealed),"cancelled":self.demo.cancelled,
            "fade_bg":self.visible_fade.as_ref().map_or(16,PaletteFade::bg_coeff),
            "fade_obj":self.visible_fade.as_ref().map_or(16,PaletteFade::obj_coeff)})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup(kind: Kind) -> (TeachyParty, Vec<Mon>, Bag, ItemDb, SfxBus) {
        let dex = firered_data::Pokedex::load();
        let mut a = Mon::new(
            &dex,
            if kind == Kind::StatusParty {
                "RATTATA"
            } else {
                "POLIWAG"
            },
            15,
            &["TACKLE"],
        );
        if kind == Kind::StatusParty {
            a.status = Some(firered_data::battle::StatusCondition::Poison);
        }
        let b = Mon::new(&dex, "BUTTERFREE", 15, &["TACKLE"]);
        let mut bag = Bag::default();
        bag.add("ANTIDOTE", 3);
        (
            TeachyParty::new(kind, 2),
            vec![a, b],
            bag,
            ItemDb::load(),
            SfxBus::default(),
        )
    }
    #[test]
    fn status_uses_real_reusable_antidote_and_waits_for_printer_and_close_fade() {
        let (mut owner, mut party, mut bag, items, mut sfx) = setup(Kind::StatusParty);
        let saved_bag = bag.clone();
        let idle = InputState::new();
        let mut saw_printing = false;
        let mut result = None;
        for _ in 0..600 {
            owner.vblank();
            result = owner.callback(&idle, &mut party, &mut bag, &items, &mut sfx);
            if owner.printer.as_ref().is_some_and(|p| p.active) {
                saw_printing = true;
                assert!(result.is_none());
            }
            if result.is_some() {
                break;
            }
        }
        assert!(saw_printing);
        assert_eq!(party[0].status, None);
        assert_eq!(bag, saved_bag);
        assert_eq!(result, Some((Outcome::ResumeBattle, false)));
        assert_eq!(owner.leaf, Leaf::Closing);
        assert!(!owner.fade_active());
    }
    #[test]
    fn matchup_popup_is_shift_and_swap_does_not_repaint_source_boxes_during_fade() {
        let (mut owner, mut party, mut bag, items, mut sfx) = setup(Kind::MatchupsParty);
        let before = party.clone();
        let idle = InputState::new();
        let mut saw_popup = false;
        let mut result = None;
        for _ in 0..600 {
            owner.vblank();
            result = owner.callback(&idle, &mut party, &mut bag, &items, &mut sfx);
            saw_popup |= owner.action_menu;
            if result.is_some() {
                break;
            }
        }
        assert!(saw_popup);
        assert_eq!(result, Some((Outcome::ResumeBattle, false)));
        assert_eq!(party[0], before[1]);
        assert_eq!(party[1], before[0]);
        assert_eq!(owner.displayed_party, before);
    }
    #[test]
    fn b_cancel_before_the_automatic_party_action_preserves_local_party_and_bag() {
        for kind in [Kind::StatusParty, Kind::MatchupsParty] {
            let (mut owner, mut party, mut bag, items, mut sfx) = setup(kind);
            let before = party.clone();
            let saved = bag.clone();
            for _ in 0..40 {
                owner.vblank();
                owner.callback(&InputState::new(), &mut party, &mut bag, &items, &mut sfx);
            }
            let mut b = InputState::new();
            b.press(dotzuki_renderer::input::GbButton::B);
            owner.vblank();
            owner.callback(&b, &mut party, &mut bag, &items, &mut sfx);
            let mut result = None;
            for _ in 0..40 {
                owner.vblank();
                result = owner.callback(&InputState::new(), &mut party, &mut bag, &items, &mut sfx);
                if result.is_some() {
                    break;
                }
            }
            assert_eq!(result, Some((Outcome::Tv, true)));
            assert_eq!(party, before);
            assert_eq!(bag, saved);
        }
    }
}
