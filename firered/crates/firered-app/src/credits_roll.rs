//! Original credits.c RollCredits, callback/task ownership and committed windows.
//! No A shortcut exists in the staff/map/mon roll. Closing delegates its already
//! verified task on the same callback as the first THEENDGFX script command.
use crate::{
    credits_end::CreditsEndScreen,
    credits_roll_map::CreditsMapScene,
    credits_roll_visuals::{
        self, CharacterKind, CharacterVisual, GroundKind, MapFrame, MonVisual, PaletteState,
        SceneVisual, TextVisual, VisualState, WindowVisual,
    },
    fade::{FadeBank, FadeColor, PaletteFade},
};
use dotzuki_engine::{
    render::{FrameBuffer, Rgba},
    render_config::RenderConfig,
};
use dotzuki_renderer::input::InputState;

const MAP_PALETTES: u32 = 0x3fff_ffff;
const TEXT_PALETTE: u32 = 0x0000_8000;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    Print(u8, u16),
    MapNext(u8, u16),
    Map(u8, u16),
    Mon(u8),
    End(u8, u16),
    Wait(u16),
}
const SCRIPT: &[Command] = &[
    Command::MapNext(0, 16),
    Command::Print(0, 300),
    Command::Print(1, 300),
    Command::Print(2, 300),
    Command::Print(42, 60),
    Command::MapNext(1, 0),
    Command::Print(3, 211),
    Command::Print(4, 211),
    Command::Print(5, 211),
    Command::MapNext(2, 0),
    Command::Print(6, 211),
    Command::Print(7, 210),
    Command::Print(8, 210),
    Command::Mon(0),
    Command::Map(3, 16),
    Command::Print(9, 211),
    Command::Print(10, 210),
    Command::Print(11, 210),
    Command::MapNext(4, 16),
    Command::Print(12, 211),
    Command::Print(13, 210),
    Command::Print(14, 210),
    Command::MapNext(5, 16),
    Command::Print(15, 211),
    Command::Print(16, 210),
    Command::Print(17, 210),
    Command::Mon(1),
    Command::Map(6, 16),
    Command::Print(18, 211),
    Command::Print(19, 210),
    Command::Print(20, 210),
    Command::MapNext(7, 16),
    Command::Print(21, 221),
    Command::Print(22, 221),
    Command::Print(23, 221),
    Command::Print(24, 221),
    Command::Print(42, 51),
    Command::MapNext(8, 16),
    Command::Print(25, 211),
    Command::Print(26, 210),
    Command::Print(27, 210),
    Command::Mon(2),
    Command::Map(9, 16),
    Command::Print(28, 331),
    Command::Print(29, 331),
    Command::Print(30, 331),
    Command::MapNext(10, 16),
    Command::Print(31, 221),
    Command::Print(32, 221),
    Command::Print(33, 221),
    Command::Print(34, 221),
    Command::Print(42, 52),
    Command::MapNext(11, 16),
    Command::Print(41, 210),
    Command::Print(35, 210),
    Command::Print(36, 211),
    Command::Mon(3),
    Command::Map(12, 16),
    Command::Print(37, 221),
    Command::Print(40, 221),
    Command::Print(38, 221),
    Command::Print(39, 221),
    Command::Print(42, 52),
    Command::End(0, 224),
    Command::End(1, 240),
    Command::Wait(600),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Phase {
    Init = 0,
    Darken = 1,
    OpenWindow = 2,
    LoadInitialPlayer = 3,
    Title = 4,
    WaitTitle = 5,
    Exec = 6,
    PrintHeader = 7,
    PrintNames = 8,
    CommitText = 9,
    MapDestroy = 10,
    MapLoad = 11,
    MapLoadSprites = 12,
    MonDestroy = 13,
    MonShow = 14,
    Closing = 15,
}

/// The native FRAME(duration8), ... , JUMP0 streams. BeginAnim's first call
/// commits image0/delay7. JUMP executes its target frame on that same callback.
#[derive(Clone, Copy, Debug)]
struct SpriteClock {
    command: u8,
    delay: u8,
    beginning: bool,
    frames: u8,
}
impl SpriteClock {
    fn new(frames: u8) -> Self {
        Self {
            command: 0,
            delay: 0,
            beginning: true,
            frames,
        }
    }
    fn tick(&mut self) {
        if self.beginning {
            self.beginning = false;
            self.delay = 7;
        } else if self.delay != 0 {
            self.delay -= 1;
        } else {
            self.command = (self.command + 1) % self.frames;
            self.delay = 7;
        }
    }
}

struct CharacterTask {
    kind: CharacterKind,
    ground: GroundKind,
    x: i16,
    y: i16,
    move_command: u8,
    character_anim: SpriteClock,
    ground_anim: SpriteClock,
}
impl CharacterTask {
    fn new(scene: u8, female: bool) -> Self {
        // Verbatim sPlayerRivalSpriteParams: player/rival,ground,move command.
        let (rival, ground, move_command) = match scene {
            0 => (false, GroundKind::City, 1),
            1 => (false, GroundKind::City, 0),
            2 => (false, GroundKind::Dirt, 0),
            3 => (true, GroundKind::Grass, 2),
            4 => (false, GroundKind::Grass, 3),
            _ => unreachable!(),
        };
        let kind = if rival {
            CharacterKind::Rival
        } else if female {
            CharacterKind::Leaf
        } else {
            CharacterKind::Red
        };
        Self {
            kind,
            ground,
            x: if move_command == 1 { 272 } else { 208 },
            y: if move_command == 2 { 160 } else { 80 },
            move_command,
            character_anim: SpriteClock::new(6),
            ground_anim: SpriteClock::new(if scene == 3 { 1 } else { 8 }),
        }
    }
    fn tick(&mut self, parity: u8, mainseq: u8) {
        match self.move_command {
            0 => {}
            1 => {
                if self.x != 208 {
                    self.x -= 1;
                } else {
                    self.move_command = 0;
                }
            }
            2 => {
                if parity & 1 != 0 {
                    if self.y != 80 {
                        self.y -= 1;
                    } else {
                        self.move_command = 0;
                    }
                }
            }
            3 => {
                if mainseq == 15 {
                    self.x -= 1;
                }
            }
            _ => unreachable!(),
        }
        self.character_anim.tick();
        self.ground_anim.tick();
    }
    fn visual(&self) -> CharacterVisual {
        CharacterVisual {
            kind: self.kind,
            x: self.x,
            y: self.y,
            frame: self.character_anim.command,
            ground: self.ground,
            ground_frame: self.ground_anim.command,
        }
    }
}

/// One global gPaletteFade plus palette-bank effects, including LoadPalette
/// replacing selected banks independently of an active software fade.
struct Palettes {
    fade: Option<PaletteFade>,
    mask: u32,
    target: u8,
    banks: PaletteState,
}
impl Palettes {
    fn new() -> Self {
        Self {
            fade: None,
            mask: 0,
            target: 0,
            banks: PaletteState::default(),
        }
    }
    fn active(&self) -> bool {
        self.fade.as_ref().is_some_and(PaletteFade::active)
    }
    fn apply_pass(&mut self, bank: FadeBank, coeff: u8) {
        let (base, target) = match bank {
            FadeBank::Bg => (0, &mut self.banks.bg),
            FadeBank::Obj => (16, &mut self.banks.obj),
        };
        for (n, value) in target.iter_mut().enumerate() {
            if self.mask & (1u32 << (base + n)) != 0 {
                *value = coeff;
            }
        }
    }
    fn begin(&mut self, mask: u32, delay: i32, from: u8, to: u8) -> bool {
        // BeginNormalPaletteFade refuses an already active fade. In particular
        // first PRINT may arrive while a map's global fade-in still owns it.
        if self.active() {
            return false;
        }
        let fade = PaletteFade::begin(delay, from, to, FadeColor::Black, false);
        self.mask = mask;
        self.target = to;
        // BeginNormalPaletteFade immediately performed exactly the BG pass.
        self.apply_pass(FadeBank::Bg, fade.bg_coeff());
        self.fade = Some(fade);
        true
    }
    fn tick(&mut self) {
        if let Some(pass) = self.fade.as_mut().and_then(PaletteFade::tick) {
            self.apply_pass(pass.0, pass.1);
            if pass == (FadeBank::Obj, self.target) {
                self.mask = 0;
            }
        }
    }
    fn reset_control(&mut self) {
        self.fade = None;
        self.mask = 0;
    }
    fn load_bg(&mut self, n: usize) {
        self.banks.bg[n] = 0;
    }
    fn load_obj(&mut self, n: usize) {
        self.banks.obj[n] = 0;
    }
}

pub(crate) struct CreditsRoll {
    female: bool,
    map: CreditsMapScene,
    visual: VisualState,
    palettes: Palettes,
    phase: Phase,
    timer: u16,
    script_index: usize,
    subsequence: u8,
    overworld_sequence: u8,
    which: u8,
    can_speed_through: bool,
    parity: u8,
    window_active: bool,
    pending_text: Option<u8>,
    header_built: bool,
    names_built: bool,
    mon_timer: u16,
    mon_window_step: u16,
    character: Option<CharacterTask>,
    closing: Option<CreditsEndScreen>,
    closing_start: usize,
    callback: u64,
    last_result: u8,
    done: bool,
    cries: Vec<u16>,
}
impl CreditsRoll {
    pub(crate) fn is_female(&self) -> bool {
        self.female
    }
    pub(crate) fn character_kind(&self) -> Option<&'static str> {
        self.character.as_ref().map(|c| match c.kind {
            CharacterKind::Leaf => "Leaf",
            CharacterKind::Red => "Red",
            CharacterKind::Rival => "Rival",
        })
    }
    pub(crate) fn new(female: bool, map: CreditsMapScene) -> Self {
        Self {
            female,
            map,
            visual: VisualState::default(),
            palettes: Palettes::new(),
            phase: Phase::Init,
            timer: 0,
            script_index: 0,
            subsequence: 0,
            overworld_sequence: 0,
            which: 0,
            can_speed_through: false,
            parity: 0,
            window_active: false,
            pending_text: None,
            header_built: false,
            names_built: false,
            mon_timer: 0,
            mon_window_step: 0,
            character: None,
            closing: None,
            closing_start: 0,
            callback: 0,
            last_result: 0,
            done: false,
            cries: Vec::new(),
        }
    }
    /// Narrow integration-test entry at the original first THEENDGFX command.
    /// This is an explicitly constructed tail state, not a fresh-play proof.
    #[cfg(test)]
    pub(crate) fn closing_entry_for_test(female: bool, map: CreditsMapScene) -> Self {
        let mut roll = Self::new(female, map);
        roll.which = 12;
        while !roll.map_load_step() {}
        while roll.palettes.active() {
            roll.palettes.tick();
        }
        roll.load_character(4);
        roll.phase = Phase::Exec;
        roll.script_index = 63;
        roll.can_speed_through = true;
        roll
    }
    fn create_window(&mut self) {
        self.window_active = true;
        self.pending_text = None;
        self.header_built = false;
        self.names_built = false;
        self.visual.text = TextVisual::Empty;
        self.palettes.load_bg(15);
    }
    fn destroy_window(&mut self) {
        if self.window_active {
            self.window_active = false;
            self.visual.text = TextVisual::Empty;
        }
    }
    fn load_character(&mut self, scene: u8) {
        if self.character.is_none() {
            self.character = Some(CharacterTask::new(scene, self.female));
            self.palettes.load_obj(14);
            self.palettes.load_obj(15);
        }
    }
    fn map_load_step(&mut self) -> bool {
        // DoOverworldMapScrollScene case0 falls through to case1.
        if self.subsequence == 0 {
            self.overworld_sequence = 0;
            self.subsequence = 1;
        }
        let event = self.map.load_step(self.which, &mut self.overworld_sequence);
        if event.reset_gpu {
            // Exact InitOverworldGraphicsRegisters WIN0 enable masks.
            self.visual.window = Some(WindowVisual {
                top: 0,
                bottom: 255,
                inside: 0x1f,
                outside: 0x01,
            });
            self.visual.bldy = 0;
        }
        if event.start_fade {
            self.palettes.begin(MAP_PALETTES, 0, 16, 0);
        }
        if event.done {
            self.create_window();
            self.visual.scene = SceneVisual::Map;
            self.visual.window = Some(WindowVisual::credits(36, 124));
            self.visual.bldy = 10;
        }
        event.done
    }
    fn roll(&mut self) -> u8 {
        match self.phase {
            Phase::Init => {
                self.visual.window = Some(WindowVisual::credits(79, 81));
                self.phase = Phase::Darken;
            }
            Phase::Darken => {
                self.visual.bldy = 10;
                self.create_window();
                self.phase = Phase::OpenWindow;
            }
            Phase::OpenWindow => {
                let window = self.visual.window.as_mut().unwrap();
                if window.top == 36 {
                    self.timer = 0;
                    self.phase = Phase::LoadInitialPlayer;
                } else {
                    window.top -= 1;
                    window.bottom += 1;
                }
            }
            Phase::LoadInitialPlayer => {
                if self.timer != 0 {
                    self.timer -= 1;
                } else {
                    self.load_character(0);
                    self.timer = 100;
                    self.phase = Phase::Title;
                }
            }
            Phase::Title => {
                if self.timer != 0 {
                    self.timer -= 1;
                } else {
                    self.timer = 360;
                    self.visual.text = TextVisual::TitleStaff;
                    self.phase = Phase::WaitTitle;
                }
            }
            Phase::WaitTitle => {
                if self.timer != 0 {
                    self.timer -= 1;
                } else {
                    self.destroy_window();
                    self.phase = Phase::Exec;
                    self.timer = 0;
                    self.script_index = 0;
                }
            }
            Phase::Exec => {
                if self.timer != 0 {
                    self.timer -= 1;
                    return u8::from(self.can_speed_through);
                }
                match SCRIPT[self.script_index] {
                    Command::Print(index, _) => {
                        self.palettes.begin(TEXT_PALETTE, 0, 0, 16);
                        self.phase = Phase::PrintHeader;
                        self.pending_text = Some(index);
                        self.header_built = false;
                        self.names_built = false;
                        // CPU window cleared; old VRAM text persists through fadeout.
                        return u8::from(self.can_speed_through);
                    }
                    Command::MapNext(which, duration) => {
                        self.phase = Phase::MapDestroy;
                        self.which = which;
                        self.timer = duration;
                        self.palettes.begin(MAP_PALETTES, 0, 0, 16);
                    }
                    Command::Map(which, duration) => {
                        self.phase = Phase::MapLoadSprites;
                        self.which = which;
                        self.timer = duration;
                    }
                    Command::Mon(which) => {
                        self.phase = Phase::MonDestroy;
                        self.which = which;
                        self.timer = 0;
                        self.palettes.begin(u32::MAX, 0, 0, 16);
                    }
                    Command::End(which, duration) => {
                        assert_eq!((which, duration), (0, 224));
                        self.closing_start = self.script_index;
                        self.phase = Phase::Closing;
                        self.closing = Some(CreditsEndScreen::new());
                        return 0; // Its EXEC0 runs below in this SAME callback.
                    }
                    Command::Wait(_) => {
                        unreachable!("existing CreditsEnd owns all three closing commands")
                    }
                }
                self.script_index += 1;
            }
            Phase::PrintHeader => {
                if self.palettes.active() {
                    return u8::from(self.can_speed_through);
                }
                self.header_built = true;
                self.phase = Phase::PrintNames;
                return u8::from(self.can_speed_through);
            }
            Phase::PrintNames => {
                self.names_built = true;
                self.phase = Phase::CommitText;
                return u8::from(self.can_speed_through);
            }
            Phase::CommitText => {
                let Command::Print(index, duration) = SCRIPT[self.script_index] else {
                    unreachable!()
                };
                self.visual.text = TextVisual::Entry(usize::from(index));
                self.timer = duration;
                self.script_index += 1;
                self.palettes.begin(TEXT_PALETTE, 0, 16, 0);
                self.phase = Phase::Exec;
                return u8::from(self.can_speed_through);
            }
            Phase::MapDestroy => {
                if !self.palettes.active() {
                    self.destroy_window();
                    self.subsequence = 0;
                    self.phase = Phase::MapLoad;
                }
            }
            Phase::MapLoad => {
                if self.map_load_step() {
                    self.can_speed_through = true;
                    self.phase = Phase::Exec;
                }
            }
            Phase::MapLoadSprites => {
                if !self.palettes.active() {
                    self.destroy_window();
                    self.subsequence = 0;
                    // This is an original synchronous C while-loop, not one step
                    // per credits callback. The map backend owns its busy leaf.
                    while !self.map_load_step() {}
                    let scene = match self.which {
                        6 => 2,
                        9 => 3,
                        12 => 4,
                        _ => 1,
                    };
                    self.load_character(scene);
                    self.can_speed_through = true;
                    self.phase = Phase::Exec;
                }
            }
            Phase::MonDestroy => {
                if !self.palettes.active() {
                    self.character = None;
                    self.destroy_window();
                    self.subsequence = 0;
                    self.can_speed_through = false;
                    self.phase = Phase::MonShow;
                }
            }
            Phase::MonShow => {
                if self.mon_scene() {
                    self.phase = Phase::Exec;
                }
            }
            Phase::Closing => unreachable!(),
        }
        0
    }
    fn mon_scene(&mut self) -> bool {
        match self.subsequence {
            0 => {
                self.visual.window = None;
                self.visual.bldy = 0;
                self.visual.text = TextVisual::Empty;
                self.character = None;
                self.palettes.reset_control();
                // LoadPalette backdrop/pokeball0,circle15,front-mon10.
                for bank in [0, 10, 15] {
                    self.palettes.load_bg(bank);
                }
                self.mon_timer = 0;
                self.mon_window_step = 0;
                self.visual.scene = SceneVisual::Mon(MonVisual {
                    which: self.which,
                    bg0: false,
                    bg1: false,
                    bg2: false,
                    windows: 0,
                    scale_q8: 0,
                });
                self.subsequence = 1;
            }
            1 => {
                self.mon_visual_mut().windows = 1;
                self.subsequence = 2;
            }
            2 => {
                let mon = self.mon_visual_mut();
                mon.bg0 = true;
                mon.bg2 = true;
                self.palettes.begin(u32::MAX, 0, 16, 0);
                self.mon_timer = 40;
                self.subsequence = 3;
            }
            3 => {
                if self.mon_timer != 0 {
                    self.mon_timer -= 1;
                } else {
                    self.subsequence = 4;
                }
            }
            4 => {
                if !self.palettes.active() {
                    self.mon_timer = 8;
                    self.mon_window_step = 1;
                    self.subsequence = 5;
                }
            }
            5 => {
                if self.mon_timer != 0 {
                    self.mon_timer -= 1;
                } else if self.mon_window_step < 3 {
                    self.mon_visual_mut().windows = (self.mon_window_step + 1) as u8;
                    self.mon_timer = 4;
                    self.mon_window_step += 1;
                } else {
                    self.subsequence = 6;
                }
            }
            6 => {
                if self.mon_timer < 256 {
                    self.mon_timer += 16;
                    self.mon_visual_mut().scale_q8 = self.mon_timer as i16;
                } else {
                    self.mon_visual_mut().scale_q8 = 256;
                    self.mon_timer = 32;
                    self.subsequence = 7;
                }
            }
            7 => {
                if self.mon_timer != 0 {
                    self.mon_timer -= 1;
                } else {
                    let mon = self.mon_visual_mut();
                    mon.bg2 = false;
                    mon.bg1 = true;
                    self.cries.push([6, 3, 9, 25][usize::from(self.which)]);
                    self.mon_timer = 128;
                    self.subsequence = 8;
                }
            }
            8 => {
                if self.mon_timer != 0 {
                    self.mon_timer -= 1;
                } else {
                    self.palettes.begin(u32::MAX, 0, 0, 16);
                    self.subsequence = 9;
                }
            }
            9 => {
                if !self.palettes.active() {
                    self.subsequence = 0;
                    return true;
                }
            }
            _ => unreachable!(),
        }
        false
    }
    fn mon_visual_mut(&mut self) -> &mut MonVisual {
        let SceneVisual::Mon(mon) = &mut self.visual.scene else {
            unreachable!()
        };
        mon
    }
    /// One original CB2_Credits callback. False requests the existing full reset.
    pub(crate) fn tick(&mut self, input: &InputState) -> bool {
        if self.done {
            return false;
        }
        self.callback = self.callback.wrapping_add(1);
        if self.closing.is_none() {
            let result = self.roll();
            if self.closing.is_none() {
                self.last_result = result;
                let overworld = result == 1 && self.parity & 1 != 0;
                if let Some(character) = &mut self.character {
                    character.tick(self.parity, self.phase as u8);
                }
                self.map.tick(overworld);
                self.palettes.tick();
                if result == 1 {
                    self.parity = self.parity.wrapping_add(1);
                }
                return true;
            }
        }
        let closing = self.closing.as_mut().unwrap();
        if !closing.tick(input) {
            self.last_result = 2;
            self.done = true;
            return false;
        }
        let state = closing.debug_state();
        self.last_result = 0;
        let mainseq = match state["phase"].as_str().unwrap() {
            "Destroy" => 15,
            "Show" => 16,
            "Exec" => 6,
            "WaitButton" => 17,
            _ => 18,
        };
        if state["page"].is_null() {
            if mainseq == 16 {
                self.can_speed_through = false;
                self.destroy_window();
            }
            if let Some(character) = &mut self.character {
                character.tick(self.parity, mainseq);
            }
        } else {
            self.character = None;
            self.visual.character = None;
            self.visual.window = None;
            self.visual.bldy = 0;
            self.visual.text = TextVisual::Empty;
            self.visual.scene = SceneVisual::Black;
        }
        // Delegated closing already performed this callback's palette update.
        true
    }
    pub(crate) fn at_the_end(&self) -> bool {
        self.closing
            .as_ref()
            .is_some_and(CreditsEndScreen::at_the_end)
    }
    pub(crate) fn take_cries(&mut self) -> Vec<u16> {
        std::mem::take(&mut self.cries)
    }
    pub(crate) fn page(&self) -> usize {
        self.closing
            .as_ref()
            .map(|c| self.closing_start + c.debug_state()["command"].as_u64().unwrap() as usize)
            .unwrap_or(self.script_index)
    }
    fn body_visual(&self) -> VisualState {
        let mut visual = self.visual;
        visual.palettes = self.palettes.banks;
        visual.character = self.character.as_ref().map(CharacterTask::visual);
        visual
    }
    fn draw_body(&self, fb: &mut FrameBuffer, state: &VisualState) {
        if matches!(state.scene, SceneVisual::Map) {
            let mut map = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
            let mut banks = vec![0; 240 * 160];
            self.map.draw_raw_with_banks(&mut map, &mut banks);
            credits_roll_visuals::draw(
                fb,
                state,
                Some(MapFrame {
                    framebuffer: &map,
                    palette_banks: Some(&banks),
                }),
            );
        } else {
            credits_roll_visuals::draw(fb, state, None);
        }
    }
    pub(crate) fn draw(&self, fb: &mut FrameBuffer) {
        if let Some(closing) = &self.closing {
            let end = closing.debug_state();
            if end["page"].is_null() {
                // Keep native live OBJ movement, and blend each palette BEFORE
                // hardware BLDY. Fading an already-darkened RGB snapshot would
                // swap two RGB555 roundings and ignore BG/OBJ half passes.
                let mut state = self.body_visual();
                state.palettes.bg = [end["fade_bg"].as_u64().unwrap_or(0) as u8; 16];
                state.palettes.obj = [end["fade_obj"].as_u64().unwrap_or(0) as u8; 16];
                self.draw_body(fb, &state);
            } else {
                closing.draw(fb);
            }
        } else {
            self.draw_body(fb, &self.body_visual());
        }
    }
    pub(crate) fn debug_state(&self) -> serde_json::Value {
        let closing = self.closing.as_ref().map(CreditsEndScreen::debug_state);
        let mainseq = closing
            .as_ref()
            .map(|s| match s["phase"].as_str().unwrap() {
                "Destroy" => 15,
                "Show" => 16,
                "Exec" => 6,
                "WaitButton" => 17,
                _ => 18,
            })
            .unwrap_or(self.phase as u8);
        let character = self.character.as_ref().map(|c| {
            serde_json::json!({
            "kind":format!("{:?}",c.kind),"ground":format!("{:?}",c.ground),
            "x":c.x,"y":c.y,"ground_x":c.x,"ground_y":c.y+38,
            "move_command":c.move_command,"frame":c.character_anim.command,
            "anim_command":c.character_anim.command,"anim_delay":c.character_anim.delay,
            "anim_beginning":c.character_anim.beginning,"ground_frame":c.ground_anim.command,
            "ground_delay":c.ground_anim.delay,"ground_beginning":c.ground_anim.beginning})
        });
        // The first end command inherits subseq1 from the final map until
        // THEEND_DESTROY sets it to0. The delegated standalone end controller
        // starts at0, so retain that original outer resource field here.
        let subsequence = if closing
            .as_ref()
            .is_some_and(|s| s["page"].is_null() && mainseq == 15)
        {
            serde_json::json!(self.subsequence)
        } else {
            closing
                .as_ref()
                .map(|s| s["subsequence"].clone())
                .unwrap_or(serde_json::json!(self.subsequence))
        };
        let which = closing
            .as_ref()
            .map(|s| s["which"].clone())
            .unwrap_or(serde_json::json!(self.which));
        let fade_active = closing
            .as_ref()
            .map(|s| s["fade_active"].clone())
            .unwrap_or(serde_json::json!(self.palettes.active()));
        let (bg_coeff, obj_coeff) = if let Some(end) = &closing {
            (
                [end["fade_bg"].as_u64().unwrap_or(0) as u8; 16],
                [end["fade_obj"].as_u64().unwrap_or(0) as u8; 16],
            )
        } else {
            (self.palettes.banks.bg, self.palettes.banks.obj)
        };
        let fade_mask = if let Some(end) = &closing {
            let target = if mainseq == 15 || mainseq == 18 {
                16
            } else {
                0
            };
            if end["fade_active"].as_bool() == Some(true)
                && (bg_coeff[0] != target || obj_coeff[0] != target)
            {
                u32::MAX
            } else {
                0
            }
        } else {
            self.palettes.mask
        };
        serde_json::json!({"callback":self.callback,"mainseqno":mainseq,"phase":format!("{:?}",self.phase),
            "subseqno":subsequence,
            "timer":closing.as_ref().map(|s|s["timer"].clone()).unwrap_or(serde_json::json!(self.timer)),
            "scrcmdidx":self.page(),"which":which,"can_speed_through":self.can_speed_through,"overworld_sequence":self.overworld_sequence,
            "parity":self.parity,"window_active":self.window_active,"pending_text":self.pending_text,
            "header_built":self.header_built,"names_built":self.names_built,"committed_text":format!("{:?}",self.visual.text),
            "window":self.visual.window.map(|w|[w.top,w.bottom,w.inside,w.outside]),"bldy":self.visual.bldy,
            "mon_scene":format!("{:?}",self.visual.scene),"credits_mon_timer":self.mon_timer,"mon_window_step":self.mon_window_step,
            "fade_active":fade_active,"fade_mask":fade_mask,"bg_coeff":bg_coeff,
            "obj_coeff":obj_coeff,"character":character,"last_result":self.last_result,
            "map":self.map.debug_state(),"closing":closing,"done":self.done})
    }
}

#[cfg(test)]
#[path = "credits_roll_tests.rs"]
mod tests;
