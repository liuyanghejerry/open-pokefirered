//! Original hall_of_fame.c PC viewer and pc_screen_effect.c task clocks.
//! Game owns actual bank I/O and the two field callback boundaries. Viewing
//! never writes a record, awards a ribbon, heals the party or changes a stat.
use crate::{
    fade::{FadeColor, PaletteFade},
    hall_of_fame_pc_render::{self, CrtVisual, TopBar, VisualState},
};
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::{GbButton, InputState};
use firered_data::hall_of_fame::{HallOfFameMon, HallOfFameTeam};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Owner {
    FieldPrefix,
    Hof,
    ReturnField,
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    ReadBank,
    StopCryAndClear,
    PlayCry(String),
    /// IsCryPlayingOrClearCrySongs, then conditional StopCry and BGM256.
    ExitCryCleanup,
    ReturnToField,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    FieldPrefix,
    Init(u8),
    Copy,
    AwaitBank,
    Draw,
    Info,
    Input,
    Corrupt,
    CorruptInput,
    ExitPalette,
    Exit,
    ReturnField,
    Done,
}

/// Source CRT tasks with their immediate BeginPCScreenEffect call. The PC
/// owner must also run a newly-created TurnOff task later in that same
/// RunTasks traversal (same priority, next task id), as the native list does.
#[derive(Clone, Copy, Debug)]
struct Crt {
    turn_on: bool,
    state: u8,
    active: bool,
    left: i16,
    right: i16,
    top: i16,
    bottom: i16,
    visual: CrtVisual,
}
impl Crt {
    fn new(turn_on: bool) -> Self {
        let mut effect = Self {
            turn_on,
            state: 0,
            active: true,
            left: 0,
            right: 0,
            top: 0,
            bottom: 0,
            visual: CrtVisual::default(),
        };
        effect.tick();
        effect
    }
    fn bounds(&mut self) {
        self.visual.window = Some([
            self.left as u16,
            self.right as u16,
            self.top as u16,
            self.bottom as u16,
        ]);
    }
    fn tick(&mut self) {
        if !self.active {
            return;
        }
        if self.turn_on {
            match self.state {
                0 => {
                    self.left = 120;
                    self.right = 120;
                    self.top = 80;
                    self.bottom = 81;
                    self.bounds();
                }
                1 => {
                    self.visual.lighten = 16;
                }
                2 => {
                    self.left -= 16;
                    self.right += 16;
                    if self.left <= 0 || self.right >= 240 {
                        self.left = 0;
                        self.right = 240;
                        self.visual.lighten = 0;
                    }
                    self.bounds();
                    if self.left != 0 {
                        return;
                    }
                }
                3 => {
                    self.top -= 20;
                    self.bottom += 20;
                    if self.top <= 0 || self.bottom >= 160 {
                        self.top = 0;
                        self.bottom = 160;
                        self.visual.window = None;
                    } else {
                        self.bounds();
                    }
                    if self.top != 0 {
                        return;
                    }
                }
                _ => {
                    self.active = false;
                    return;
                }
            }
        } else {
            match self.state {
                0 => {} // BG palette0 backdrop becomes black (already black in HOF).
                1 => {
                    self.left = 0;
                    self.right = 240;
                    self.top = 0;
                    self.bottom = 160;
                    self.bounds();
                }
                2 => {
                    self.top += 20;
                    self.bottom -= 20;
                    if self.top >= 80 || self.bottom <= 81 {
                        self.top = 80;
                        self.bottom = 81;
                        self.visual.lighten = 16;
                    }
                    self.bounds();
                    if self.top != 80 {
                        return;
                    }
                }
                3 => {
                    self.left += 16;
                    self.right -= 16;
                    if self.left >= 120 || self.right <= 120 {
                        self.left = 120;
                        self.right = 120;
                        self.visual.all_black = true;
                    }
                    self.bounds();
                    if self.left != 120 {
                        return;
                    }
                }
                _ => {
                    self.visual.window = None;
                    self.visual.lighten = 0;
                    self.active = false;
                    return;
                }
            }
        }
        self.state += 1;
    }
}

pub(crate) struct HallOfFamePc {
    phase: Phase,
    callback: u64,
    prefix_fade: PaletteFade,
    background_step: u8,
    bg_visible: bool,
    border_evb: u8,
    bank: Vec<Option<HallOfFameTeam>>,
    team_index: usize,
    entered_number: u16,
    number: u16,
    mon_index: usize,
    mon_count: usize,
    sprites_visible: bool,
    selected: Option<usize>,
    selected_palettes: u32,
    top_bar: Option<TopBar>,
    mon_info: Option<HallOfFameMon>,
    corrupt_dialog: bool,
    crt: Option<Crt>,
    effects: Vec<Effect>,
    unavailable_reason: Option<String>,
    #[cfg(test)]
    controlled_background_busy: u8,
}
impl HallOfFamePc {
    pub(crate) fn new(number: u16) -> Self {
        Self {
            phase: Phase::FieldPrefix,
            callback: 0,
            prefix_fade: PaletteFade::begin(0, 0, 16, FadeColor::Black, false),
            background_step: 0,
            bg_visible: false,
            border_evb: 0,
            bank: Vec::new(),
            team_index: 0,
            entered_number: number,
            number: 0,
            mon_index: 0,
            mon_count: 0,
            sprites_visible: false,
            selected: None,
            selected_palettes: 0,
            top_bar: None,
            mon_info: None,
            corrupt_dialog: false,
            crt: None,
            effects: Vec::new(),
            unavailable_reason: None,
            #[cfg(test)]
            controlled_background_busy: 0,
        }
    }
    pub(crate) fn owner(&self) -> Owner {
        match self.phase {
            Phase::FieldPrefix => Owner::FieldPrefix,
            Phase::ReturnField => Owner::ReturnField,
            Phase::Done => Owner::Done,
            _ => Owner::Hof,
        }
    }
    pub(crate) fn field_fade_coeffs(&self) -> (u8, u8) {
        (self.prefix_fade.bg_coeff(), self.prefix_fade.obj_coeff())
    }
    /// Task_WaitFadeAndSetCallback observes the previous callback's fade state.
    /// Its own field callback still completes; InitHofPC runs next callback.
    pub(crate) fn field_callback(&mut self) {
        if self.phase != Phase::FieldPrefix {
            return;
        }
        self.callback += 1;
        if !self.prefix_fade.active() {
            self.phase = Phase::Init(0);
        }
        self.prefix_fade.tick();
    }
    pub(crate) fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }
    pub(crate) fn complete_return(&mut self) {
        if self.phase == Phase::ReturnField {
            self.phase = Phase::Done;
        }
    }
    fn unavailable(&mut self, reason: impl Into<String>) {
        self.unavailable_reason = Some(reason.into());
        self.phase = Phase::Corrupt;
        self.sprites_visible = false;
        self.selected = None;
    }
    /// Respond synchronously to ReadBank in its callback. Root obtains this
    /// from persisted storage, never current party or uncommitted RAM history.
    /// Native inputs are a contiguous full bank; legacy unknown identities can
    /// only enter the explicit unavailable path, never invented PID/OT/names.
    pub(crate) fn provide_bank(&mut self, result: Result<Vec<Option<HallOfFameTeam>>, String>) {
        if self.phase != Phase::AwaitBank {
            return;
        }
        let mut bank = match result {
            Ok(bank) => bank,
            Err(error) => {
                self.unavailable(error);
                return;
            }
        };
        bank.truncate(50);
        let count = bank
            .iter()
            .take_while(|team| !team.as_ref().is_some_and(|team| team.mons[0].is_empty()))
            .count();
        if count == 0 {
            self.unavailable("empty successful bank: original i-1/sprite255 invariant guarded");
            return;
        }
        self.bank = bank;
        self.team_index = count - 1;
        self.number = self.entered_number;
        self.phase = Phase::Draw;
    }
    fn current_team(&self) -> Option<&HallOfFameTeam> {
        self.bank.get(self.team_index).and_then(Option::as_ref)
    }
    fn validate_team(team: &HallOfFameTeam) -> Option<usize> {
        let count = team.mons.iter().take_while(|mon| !mon.is_empty()).count();
        if count == 0 || team.mons[count..].iter().any(|mon| !mon.is_empty()) {
            return None;
        }
        let dex = firered_data::Pokedex::shared();
        if team.mons[..count]
            .iter()
            .any(|mon| mon.species > 511 || mon.level > 127 || mon.species_name(dex).is_none())
        {
            return None;
        }
        Some(count)
    }
    /// One original CB2_InitHofPC or CB2_HofIdle callback. ReadBank is consumed
    /// by the Game adapter after this call, before its visible state is sampled.
    pub(crate) fn tick(&mut self, input: &InputState) {
        if self.owner() != Owner::Hof {
            return;
        }
        self.callback += 1;
        let task_callback = !matches!(self.phase, Phase::Init(_));
        match self.phase {
            Phase::Init(0) => {
                self.bg_visible = false;
                self.phase = Phase::Init(1);
            }
            Phase::Init(1) => {
                self.phase = Phase::Init(2);
            }
            Phase::Init(2) => {
                self.border_evb = 0;
                self.background_step = 0;
                self.phase = Phase::Init(3);
            }
            Phase::Init(3) => {
                // The software asset decoder is synchronous: original
                // FreeTempTileDataBuffersIfPossible busy leaf is false here.
                #[cfg(test)]
                if self.background_step == 1 && self.controlled_background_busy != 0 {
                    self.controlled_background_busy -= 1;
                    return;
                }
                if self.background_step == 4 {
                    self.bg_visible = true;
                    self.background_step = 0;
                    self.crt = Some(Crt::new(true));
                    self.phase = Phase::Init(4);
                } else {
                    self.background_step += 1;
                }
            }
            Phase::Init(4) => {
                if let Some(crt) = &mut self.crt {
                    crt.tick();
                    if !crt.active {
                        self.phase = Phase::Init(5);
                    }
                }
            }
            Phase::Init(5) => {
                self.border_evb = 7;
                self.crt = None;
                self.phase = Phase::Copy;
            }
            Phase::Copy => {
                self.phase = Phase::AwaitBank;
                self.effects.push(Effect::ReadBank);
            }
            Phase::AwaitBank => {}
            Phase::Draw => {
                if let Some(count) = self.current_team().and_then(Self::validate_team) {
                    self.mon_count = count;
                    self.mon_index = 0;
                    self.selected = None;
                    self.selected_palettes = 0;
                    self.sprites_visible = true;
                    self.top_bar = Some(TopBar::Team {
                        number: self.number,
                        oldest: self.team_index == 0,
                    });
                    self.phase = Phase::Info;
                } else {
                    self.unavailable("legacy unknown identity or non-native/sparse team");
                }
            }
            Phase::Info => {
                let mon = self.current_team().unwrap().mons[self.mon_index];
                self.selected = Some(self.mon_index);
                self.selected_palettes = 0xffff_0000 ^ (1u32 << (16 + self.mon_index));
                self.mon_info = Some(mon);
                if mon.species
                    != firered_data::Pokedex::shared()
                        .native_species_id("EGG")
                        .unwrap()
                {
                    self.effects.push(Effect::StopCryAndClear);
                    self.effects.push(Effect::PlayCry(
                        mon.species_name(firered_data::Pokedex::shared()).unwrap(),
                    ));
                }
                self.phase = Phase::Input;
            }
            Phase::Input => {
                if input.is_just_pressed(GbButton::A) {
                    if self.team_index != 0 {
                        self.team_index -= 1;
                        self.number = self.number.saturating_sub(1);
                        self.sprites_visible = false;
                        self.selected = None;
                        self.phase = Phase::Draw;
                    } else {
                        self.effects.push(Effect::ExitCryCleanup);
                        self.phase = Phase::ExitPalette;
                    }
                } else if input.is_just_pressed(GbButton::B) {
                    self.effects.push(Effect::ExitCryCleanup);
                    self.phase = Phase::ExitPalette;
                } else if input.is_just_pressed(GbButton::Up) && self.mon_index != 0 {
                    self.mon_index -= 1;
                    self.phase = Phase::Info;
                } else if input.is_just_pressed(GbButton::Down)
                    && self.mon_index < self.mon_count - 1
                {
                    self.mon_index += 1;
                    self.phase = Phase::Info;
                }
            }
            Phase::Corrupt => {
                self.top_bar = Some(TopBar::Corrupted);
                self.corrupt_dialog = true;
                self.phase = Phase::CorruptInput;
            }
            Phase::CorruptInput => {
                if input.is_just_pressed(GbButton::A) {
                    self.phase = Phase::ExitPalette;
                }
            }
            Phase::ExitPalette => {
                // CopyFadedToUnfaded freezes the current highlighted palette.
                // The renderer already retains the selected/tinted identities;
                // CRT changes hardware lightening/window bounds, not that tint.
                self.crt = Some(Crt::new(false));
                self.phase = Phase::Exit;
            }
            Phase::Exit => {
                if !self.crt.as_ref().is_some_and(|effect| effect.active) {
                    self.bg_visible = false;
                    self.top_bar = None;
                    self.mon_info = None;
                    self.phase = Phase::ReturnField;
                    self.effects.push(Effect::ReturnToField);
                }
            }
            _ => unreachable!(),
        }
        if task_callback {
            if let Some(crt) = &mut self.crt {
                crt.tick();
            }
        }
    }
    pub(crate) fn draw(&self, fb: &mut FrameBuffer) {
        if self.owner() != Owner::Hof {
            return;
        }
        hall_of_fame_pc_render::draw(
            fb,
            &VisualState {
                bg_visible: self.bg_visible,
                border_evb: self.border_evb,
                team: if self.sprites_visible {
                    self.current_team()
                } else {
                    None
                },
                selected: self.selected,
                top_bar: self.top_bar,
                mon_info: self.mon_info.as_ref(),
                corrupt_dialog: self.corrupt_dialog,
                crt: self
                    .crt
                    .as_ref()
                    .map(|effect| effect.visual)
                    .unwrap_or_default(),
            },
        );
    }
    pub(crate) fn debug_state(&self) -> serde_json::Value {
        let task = match self.phase {
            Phase::Copy => Some("CopySaveData"),
            Phase::AwaitBank => Some("AwaitBank"),
            Phase::Draw => Some("DrawSpritesPrintText"),
            Phase::Info => Some("PrintMonInfo"),
            Phase::Input => Some("HandleInput"),
            Phase::Corrupt => Some("PrintDataIsCorrupted"),
            Phase::CorruptInput => Some("ExitOnButtonPress"),
            Phase::ExitPalette => Some("HandlePaletteOnExit"),
            Phase::Exit => Some("HandleExit"),
            _ => None,
        };
        serde_json::json!({"owner":format!("{:?}",self.owner()),"phase":format!("{:?}",self.phase),"callback":self.callback,
            "init_state":if let Phase::Init(state)=self.phase {Some(state)}else{None},"background_step":self.background_step,"task":task,
            "team_index":self.team_index,"number":self.number,"mon_index":self.mon_index,"mon_count":self.mon_count,
            "selected":self.selected,"selected_palettes":self.selected_palettes,"sprites_visible":self.sprites_visible,
            "sprite_priorities":(0..self.mon_count).map(|i|if self.selected==Some(i){0}else{1}).collect::<Vec<_>>(),
            "bg_visible":self.bg_visible,"border_evb":self.border_evb,"top_bar":format!("{:?}",self.top_bar),
            "mon_info":self.mon_info,"corrupt_dialog":self.corrupt_dialog,"bank_len":self.bank.len(),"unavailable_reason":self.unavailable_reason,
            "prefix_fade_active":self.prefix_fade.active(),"prefix_bg":self.prefix_fade.bg_coeff(),"prefix_obj":self.prefix_fade.obj_coeff(),
            "crt":self.crt.map(|effect|serde_json::json!({"turn_on":effect.turn_on,"state":effect.state,"active":effect.active,
                "bounds":[effect.left,effect.right,effect.top,effect.bottom],"window":effect.visual.window,"lighten":effect.visual.lighten,"all_black":effect.visual.all_black}))})
    }
}

#[cfg(test)]
#[path = "hall_of_fame_pc_tests.rs"]
mod tests;
