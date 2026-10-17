//! Teachy TV's automatic tasks over the original three-pocket and TM services.
//! The backed-up save projection is private to this owner: no demo inventory or
//! temporary SELECT registration is ever exposed to the player's SAVE data.
use super::*;
use crate::game::BattleLearnPage;
use crate::teachy_demo::{Demo, Effect, Inputs, Kind, Menu, Outcome};

#[cfg(test)]
#[path = "../../../../assets/recreation-teachy-tv/tests/bag.rs"]
mod tests;
use dotzuki_renderer::input::InputState;

pub(crate) struct TeachyBag {
    inner: PcItemBag,
    script: Demo,
    bag: Bag,
    backup: Bag,
    registered: u16,
    registered_ram: u16,
    registered_backup: u16,
    context: Option<(Menu, u8)>,
    desc_shade: bool,
    palette: [u8; 32],
    selective: Option<(PaletteFade, u32)>,
    text: Option<BattleLearnPage>,
    text_se_left: u32,
    window_frame: u8,
}

impl TeachyBag {
    pub(crate) fn new(
        kind: Kind,
        female: bool,
        bag: &Bag,
        registered: u16,
        text_speed: u8,
    ) -> Self {
        let mut temporary = bag.clone();
        let pockets = if kind == Kind::TmCase {
            &["TM_CASE", "KEY_ITEMS"][..]
        } else {
            &["ITEMS", "KEY_ITEMS", "POKE_BALLS"][..]
        };
        let items = ItemDb::shared();
        temporary.slots.retain(|(name, _)| {
            !items
                .get(name)
                .and_then(|d| d.pocket.as_deref())
                .is_some_and(|p| pockets.contains(&p))
        });
        temporary
            .physical_holes
            .retain(|hole| !pockets.contains(&hole.pocket.as_str()));
        let ids: &[(u16, u16)] = if kind == Kind::TmCase {
            &[(289, 1), (291, 1), (297, 1), (323, 1)]
        } else {
            &[(13, 1), (14, 1), (366, 1), (364, 1), (4, 5), (3, 1), (8, 1)]
        };
        for &(id, quantity) in ids {
            let item = items
                .iter()
                .nth(usize::from(id))
                .expect("original tutorial item");
            assert!(temporary.add(&item.name, quantity));
        }
        let mut inner = PcItemBag::new(if kind == Kind::TmCase { female } else { false });
        inner.set_text_speed(text_speed);
        if kind == Kind::TmCase {
            inner.screen = BagScreen::TmCase;
            inner.help_context = 9;
        }
        Self {
            inner,
            script: Demo::new(kind),
            bag: temporary,
            backup: bag.clone(),
            registered: 0,
            registered_ram: 0,
            registered_backup: registered,
            context: None,
            desc_shade: false,
            palette: [16; 32],
            selective: None,
            text: None,
            text_se_left: 0,
            window_frame: 0,
        }
    }
    pub(crate) fn set_window_frame(&mut self, frame: u8) {
        self.window_frame = frame;
    }

    fn fade_busy(&self) -> bool {
        self.selective
            .as_ref()
            .map_or_else(|| self.inner.fade_busy(), |(fade, _)| fade.active())
    }
    fn apply_palette(&mut self) {
        if let Some((fade, mask)) = &self.selective {
            for bank in 0..32 {
                if mask & (1u32 << bank) != 0 {
                    self.palette[bank] = if bank < 16 {
                        fade.bg_coeff()
                    } else {
                        fade.obj_coeff()
                    };
                }
            }
        } else if let Some(fade) = &self.inner.fade {
            self.palette[..16].fill(fade.bg_coeff());
            self.palette[16..].fill(fade.obj_coeff());
        }
    }
    pub(crate) fn help_context(&self) -> u8 {
        self.inner.help_context()
    }
    pub(crate) fn callback(
        &mut self,
        input: &InputState,
        items: &ItemDb,
        sfx: &mut SfxBus,
    ) -> Option<(Outcome, bool)> {
        if self.inner.task == Task::Initialize {
            self.inner.tick(0, 0, &mut self.bag, items, sfx);
            self.apply_palette();
            return None;
        }
        if self.inner.task == Task::PocketSwitch {
            // SwitchPockets temporarily replaces the TV task, so B and its
            // scripted timer are not dispatched during this leaf callback.
            self.inner.tick(0, 0, &mut self.bag, items, sfx);
            self.apply_palette();
            return None;
        }
        let keys = input.pressed_mask();
        let per = [8, 4, 1][usize::from(self.inner.text_speed.min(2))];
        if self.script.wants_text_printer(keys) {
            if let Some(text) = &mut self.text {
                let (_, audio) =
                    text.update_with_line_height(per, input, &mut self.text_se_left, 15);
                for request in audio {
                    sfx.request(request);
                }
            }
        }
        let effects = self.script.callback(Inputs {
            new_keys: keys,
            fade_active: self.fade_busy(),
            window_busy: self.inner.win_animation.is_some(),
            text_active: self.text.as_ref().is_some_and(|p| !p.typed()),
            ..Inputs::default()
        });
        let mut outcome = None;
        for effect in effects {
            match effect {
                Effect::Pocket(direction) => self.inner.switch_pocket(direction),
                Effect::Cursor(direction) => {
                    let (_, changed) = self.inner.position.process(
                        0,
                        direction,
                        self.inner.rows.len() as u16 + 1,
                        self.inner.max_showed,
                        self.inner.screen == BagScreen::TmCase,
                    );
                    self.inner.store_position();
                    if changed {
                        sfx.play(if self.inner.screen == BagScreen::TmCase {
                            5
                        } else {
                            245
                        });
                        let item = self.inner.selected();
                        if let Some(s) = &mut self.inner.sprites {
                            s.item_changed(item);
                        }
                    }
                }
                Effect::Context { item, menu } => {
                    self.inner.selected_item = item;
                    self.inner.selected_cursor = true;
                    self.context = Some((menu, 0));
                    self.desc_shade = true;
                }
                Effect::ContextCursor(row) => {
                    if let Some((_, cursor)) = &mut self.context {
                        *cursor = row;
                    }
                }
                Effect::Register(item) => {
                    self.registered = item;
                    self.registered_ram = item;
                }
                Effect::ClearContext => {
                    self.context = None;
                    self.inner.selected_cursor = false;
                }
                Effect::RebuildBag => {
                    self.desc_shade = false;
                    self.inner.rebuild(&mut self.bag, items);
                    let item = self.inner.selected();
                    if let Some(s) = &mut self.inner.sprites {
                        s.item_initialized(item);
                    }
                }
                Effect::CloseBagWindow => self.inner.begin_close_window(),
                Effect::RestoreBag | Effect::RestoreTm => {
                    self.bag = self.backup.clone();
                    self.registered_ram = self.registered_backup;
                }
                Effect::Fade {
                    mask,
                    delay,
                    start,
                    end,
                } => {
                    self.inner.fade = None;
                    self.selective = Some((
                        PaletteFade::begin(i32::from(delay), start, end, FadeColor::Black, false),
                        mask,
                    ));
                    self.apply_palette();
                }
                Effect::ShadeDescription(shaded) => self.desc_shade = shaded,
                Effect::Text(symbol) => {
                    let text = crate::teachy_tv_render::text_string(symbol)
                        .expect("native Teachy text")
                        .replace('\n', "\\n");
                    self.text = Some(BattleLearnPage::new_script_wait(&text, 1, per));
                }
                Effect::RunTextPrinters => {}
                Effect::ClearText => self.text = None,
                Effect::PlaySe(song) => {
                    sfx.play(song);
                }
                Effect::Finish {
                    outcome: next,
                    cancelled,
                } => outcome = Some((next, cancelled)),
                Effect::PartyRight
                | Effect::PartySelection
                | Effect::PartyMedicine
                | Effect::PartySendOut => unreachable!("party task dispatched to bag"),
            }
        }
        self.inner.finish_callback_services();
        if let Some((fade, _)) = &mut self.selective {
            fade.tick();
        }
        self.apply_palette();
        outcome
    }

    pub(crate) fn draw(&self, fb: &mut FrameBuffer, items: &ItemDb) {
        if self.inner.task == Task::Initialize {
            fb.clear(dotzuki_engine::render::Rgba::BLACK);
            return;
        }
        let Some(sprites) = &self.inner.sprites else {
            return;
        };
        use crate::storage_item_bag_render::teachy::{self, TeachyBagOverlay, VoiceView};
        let mut lines = Vec::new();
        let mut reveal = 0;
        let mut scroll = 0;
        let mut arrow = None;
        let mut phase = 0;
        if let Some(text) = &self.text {
            let all = text.lines();
            let (top, pixels, _) = text.scroll_view();
            reveal = text
                .revealed()
                .saturating_sub(all.iter().take(top).map(|line| line.chars().count()).sum());
            lines = all.into_iter().skip(top).collect();
            scroll = pixels.max(0) as u8;
            phase = text.native_arrow_frame();
            if text.native_prompt_waiting() && !lines.is_empty() {
                let row = lines.len().saturating_sub(1).min(1);
                arrow = Some((
                    crate::teachy_tv_render::male_text_width(&lines[row]),
                    1 + row as i32 * 15,
                ));
            }
        }
        teachy::draw(
            fb,
            &self.inner.view(),
            sprites,
            items,
            &TeachyBagOverlay {
                context: self.context,
                registered_item: self.registered,
                desc_shade: self.desc_shade,
                palette_coefficients: self.palette,
                window_frame: self.window_frame,
                text: self.text.as_ref().map(|_| VoiceView {
                    lines: &lines,
                    reveal,
                    scroll_pixels: scroll,
                    arrow,
                    phase,
                }),
            },
        );
    }
    pub(crate) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"kind":format!("{:?}",self.script.kind),"timer":self.script.timer,"state":self.script.state,
            "cancelled":self.script.cancelled,"done":self.script.done(),"bag":self.inner.debug(),"registered":self.registered_ram,"registered_marker":self.registered,
            "context":format!("{:?}",self.context),"description_shaded":self.desc_shade,"palette":self.palette,
            "text_active":self.text.as_ref().is_some_and(|p|!p.typed()),
            "text_lines":self.text.as_ref().map(|text|text.visible_lines()),
            "text_revealed":self.text.as_ref().map(|text|text.revealed()),
            "text_waiting":self.text.as_ref().is_some_and(|text|text.native_prompt_waiting())})
    }
}
