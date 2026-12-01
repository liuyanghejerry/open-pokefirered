//! Original Mail read callback owner, with separate engine services and VBlank.
pub(crate) mod controller {
    //! Standalone draft of original mail.c control flow. No app, renderer or scheduler.
    //! Engine return values come from ServiceAdapter. Requests are ordered effects;
    //! TraceEvent additionally retains original-host function instrumentation.
    pub use firered_data::native_mail as native;
    use native::{mail_species_to_icon_species, mail_species_to_species, NativeMail};

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum MainCallback {
        None,
        Init,
        Show,
        Owner(u8),
    }
    impl MainCallback {
        pub fn name(self) -> String {
            match self {
                Self::None => "NULL".into(),
                Self::Init => "CB2_InitMailView".into(),
                Self::Show => "CB2_RunShowMailCB".into(),
                Self::Owner(0) => "SavedA".into(),
                Self::Owner(1) => "SavedB".into(),
                Self::Owner(n) => format!("Owner{n}"),
            }
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum VBlankCallback {
        None,
        Mail,
        Owner(u8),
    }
    impl VBlankCallback {
        pub fn name(self) -> String {
            match self {
                Self::None => "NULL".into(),
                Self::Mail => "VBlankCB_ShowMail".into(),
                Self::Owner(n) => format!("OwnerVBlank{n}"),
            }
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum ShowCallback {
        None,
        WaitFadeIn,
        WaitButton,
        Teardown,
    }
    impl ShowCallback {
        pub fn name(self) -> &'static str {
            match self {
                Self::None => "NULL",
                Self::WaitFadeIn => "ShowMailCB_WaitFadeIn",
                Self::WaitButton => "ShowMailCB_WaitButton",
                Self::Teardown => "ShowMailCB_Teardown",
            }
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Arrangement {
        Native5x2,
        Diagnostic3x3,
    }
    impl Arrangement {
        pub fn raw(self) -> u8 {
            match self {
                Self::Native5x2 => 1,
                Self::Diagnostic3x3 => 0,
            }
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Icon {
        None,
        Bead,
        Dream,
    }
    impl Icon {
        pub fn raw(self) -> u8 {
            match self {
                Self::None => 0,
                Self::Bead => 1,
                Self::Dream => 2,
            }
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum AssetKind {
        Palette,
        Tiles,
        Map,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum PaletteSource {
        TextWindow(u8),
        Stationery(u8),
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Simple {
        ScanlineStop,
        ResetTasks,
        ResetSpriteData,
        FreeSpritePalettes,
        ResetTempTiles,
        DeactivateTextPrinters,
        RunTextPrinters,
        LoadOam,
        SpriteCopyRequests,
        TransferPalette,
        AnimateSprites,
        BuildOam,
        FreeWindows,
    }
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Request {
        Allocate {
            host_bytes: u32,
            success: bool,
        },
        FreeResources {
            zeroed: bool,
        },
        SetMain(MainCallback),
        SetVBlank(VBlankCallback),
        Simple(Simple),
        Gpu {
            offset: u16,
            value: u16,
        },
        Help(u8),
        ClearOam {
            value: u16,
            bytes: u32,
        },
        ResetFade,
        ResetBgs(bool),
        InitBgs {
            mode: u8,
            templates: [[u16; 7]; 3],
        },
        SetTilemapBuffer(u8),
        InitWindows {
            templates: [[u16; 7]; 2],
            success: bool,
        },
        Decompress {
            bg: u8,
            stationery: u8,
            size: u32,
            offset: u16,
            mode: u8,
        },
        DmaBusy(bool),
        FillBg {
            bg: u8,
            tile: u16,
            x: u8,
            y: u8,
            width: u8,
            height: u8,
        },
        CopyMap {
            bg: u8,
            stationery: u8,
            size: u32,
            offset: u16,
        },
        CopyBg(u8),
        TextPalette {
            index: u8,
        },
        LoadPalette {
            source: PaletteSource,
            offset: u16,
            colors: [u16; 16],
        },
        QueueBusy(bool),
        LoadIconPalette(u16),
        CreateIcon {
            species: u16,
            x: i16,
            y: i16,
            priority: u8,
            extra: bool,
            sprite_id: u8,
        },
        ShowBg(u8),
        BeginFade {
            selected: u32,
            delay: i8,
            start: u8,
            end: u8,
            color: u16,
            accepted: bool,
        },
        LinkActive(bool),
        WordInvalid {
            word: u16,
            invalid: bool,
        },
        WordLookup {
            group: u8,
            index: u16,
            bytes: Vec<u8>,
        },
        Internationalize {
            language: u8,
            before: Vec<u8>,
            after: Vec<u8>,
        },
        PutWindow(u8),
        FillWindow {
            window: u8,
            value: u8,
        },
        Text {
            window: u8,
            font: u8,
            x: u8,
            y: u8,
            color: [u8; 3],
            speed: i8,
            bytes: Vec<u8>,
        },
        Width {
            font: u8,
            spacing: i16,
            bytes: Vec<u8>,
            width: i32,
        },
        CopyWindow {
            window: u8,
            mode: u8,
        },
        UpdateFade(bool),
        FreeIconPalette(u16),
        DestroyIcon(u8),
        OwnerMain(u8),
        OwnerVBlank(u8),
    }
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum TraceEvent {
        Request(Request),
        Enter(&'static str, Option<u8>),
        Exit(&'static str, Option<u8>),
        StringCopy(usize),
        StringLength(usize),
    }

    /// All controlled host leaves. A real engine must implement its own services;
    /// none of the oracle's font/word/icon/allocation answers are native constants.
    pub trait ServiceAdapter {
        fn observe(&mut self, _request: &Request) {}
        fn resource_allocation_bytes(&self) -> u32;
        fn allocate_zeroed(&mut self) -> bool;
        fn init_windows(&mut self) -> bool;
        fn dma_busy(&mut self) -> bool;
        fn receive_queue_busy(&mut self) -> bool;
        fn link_active(&mut self) -> bool;
        fn text_palette(&mut self, index: u8) -> [u16; 16];
        fn stationery_palette(&mut self, stationery: u8) -> [u16; 16];
        fn create_icon(&mut self, species: u16, x: i16, y: i16, priority: u8, extra: bool) -> u8;
        fn begin_fade(&mut self, selected: u32, delay: i8, start: u8, end: u8, color: u16) -> bool;
        fn update_fade(&mut self) -> bool;
        fn fade_active(&self) -> bool;
        fn word_invalid(&mut self, word: u16) -> Result<bool, Error>;
        fn lookup_word(&mut self, group: u8, index: u16) -> Result<Vec<u8>, Error>;
        fn from_text(&self) -> Vec<u8>;
        fn invalid_word_text(&self) -> Vec<u8>;
        fn internationalize(&mut self, language: u8, text: &[u8]) -> Result<Vec<u8>, Error>;
        fn text_width(&mut self, font: u8, text: &[u8], spacing: i16) -> i32;
    }
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Error {
        ResourceAlreadyOpen,
        NoResource,
        NoMainCallback,
        NoVBlankCallback,
        InvalidGender(u8),
        InvalidRoom(u8),
        UnencodedUnownIcon,
        AllocationFailed,
        InitBudgetExceeded,
        InvalidInitState(u8),
        SpriteIndexOutOfRange(u8),
        MissingShowCallback,
        UnterminatedString,
        StringCapacity { needed: usize, capacity: usize },
        WordLeafOutOfDomain(u16),
        DiagnosticAfterInit,
        MailChangedToUnsafeSpecies,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Layout {
        pub rows: u8,
        pub name_y: u8,
        pub name_x: u8,
        pub top: u8,
        pub left: u8,
        pub word_counts: [u8; 5],
        pub offsets: [u8; 5],
        pub heights: [u8; 5],
    }
    impl Layout {
        pub fn native(stationery: u8, arrangement: Arrangement) -> Self {
            assert!(stationery < 12);
            match arrangement {
                Arrangement::Native5x2 => Self {
                    rows: 5,
                    name_y: [0, 3, 0, 0, 3, 0, 0, 6, 0, 0, 8, 0][stationery as usize],
                    name_x: [8, 14, 16, 14, 12, 18, 20, 20, 16, 14, 16, 16][stationery as usize],
                    top: 3,
                    left: 8,
                    word_counts: [2, 2, 2, 2, 1],
                    offsets: [0; 5],
                    heights: [16; 5],
                },
                Arrangement::Diagnostic3x3 => Self {
                    rows: 3,
                    name_y: if stationery == 10 { 8 } else { 0 },
                    name_x: 0,
                    top: 2,
                    left: if stationery == 11 { 0 } else { 4 },
                    word_counts: [3, 3, 3, 0, 0],
                    offsets: [0; 5],
                    heights: [16; 5],
                },
            }
        }
    }
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Resources {
        pub lines: [[u8; 26]; 8],
        pub author: [u8; 12],
        pub saved: MainCallback,
        pub show: ShowCallback,
        pub message_exists: bool,
        pub name_x: u8,
        pub stationery: u8,
        pub icon: Icon,
        pub sprite_id: u8,
        pub unused: u8,
        pub arrangement: Arrangement,
        pub layout: Layout,
        // Original arrays are u16[BG_SCREEN_SIZE], not BG_SCREEN_SIZE bytes.
        pub bg1: Vec<u16>,
        pub bg2: Vec<u16>,
    }
    pub struct MailReader<S: ServiceAdapter> {
        pub services: S,
        pub mail: NativeMail,
        pub gender: u8,
        pub not_in_room: u8,
        pub main: MainCallback,
        pub main_state: u8,
        pub vblank: VBlankCallback,
        pub resources: Option<Resources>,
        pub new_keys: u16,
        pub held_keys: u16,
        pub main_calls: u32,
        pub init_entries: u32,
        pub init_exits: u32,
        pub do_init_entries: u32,
        pub allocations: u32,
        pub frees: u32,
        pub fade_active: bool,
        pub palette_transfer_disabled: bool,
        pub palette_unfaded: [u16; 512],
        pub palette_faded: [u16; 512],
        pub events: Vec<TraceEvent>,
    }
    impl<S: ServiceAdapter> MailReader<S> {
        pub fn new(
            services: S,
            mail: NativeMail,
            gender: u8,
            not_in_room: u8,
        ) -> Result<Self, Error> {
            if gender > 1 {
                return Err(Error::InvalidGender(gender));
            }
            if not_in_room > 1 {
                return Err(Error::InvalidRoom(not_in_room));
            }
            Ok(Self {
                services,
                mail,
                gender,
                not_in_room,
                main: MainCallback::None,
                main_state: 0,
                vblank: VBlankCallback::None,
                resources: None,
                new_keys: 0,
                held_keys: 0,
                main_calls: 0,
                init_entries: 0,
                init_exits: 0,
                do_init_entries: 0,
                allocations: 0,
                frees: 0,
                fade_active: false,
                palette_transfer_disabled: false,
                palette_unfaded: [0; 512],
                palette_faded: [0; 512],
                events: Vec::new(),
            })
        }
        fn emit(&mut self, r: Request) {
            self.services.observe(&r);
            self.events.push(TraceEvent::Request(r));
        }
        fn enter(&mut self, name: &'static str, state: Option<u8>) {
            self.events.push(TraceEvent::Enter(name, state));
        }
        fn exit(&mut self, name: &'static str, state: Option<u8>) {
            self.events.push(TraceEvent::Exit(name, state));
        }
        fn simple(&mut self, s: Simple) {
            self.emit(Request::Simple(s))
        }
        fn set_main(&mut self, c: MainCallback) {
            self.emit(Request::SetMain(c));
            self.main = c;
            self.main_state = 0;
        }
        pub fn set_vblank(&mut self, c: VBlankCallback) {
            self.emit(Request::SetVBlank(c));
            self.vblank = c;
        }
        fn reset_fade(&mut self) {
            self.fade_active = false;
            self.palette_transfer_disabled = false;
            self.emit(Request::ResetFade);
        }
        fn begin_fade(&mut self, start: u8, end: u8) {
            let accepted = self.services.begin_fade(u32::MAX, 0, start, end, 0);
            self.emit(Request::BeginFade {
                selected: u32::MAX,
                delay: 0,
                start,
                end,
                color: 0,
                accepted,
            });
            // The original active flag is changed by the service, not the return value.
            // begin_fade is an asynchronous contract: the external service owns busy.
            self.fade_active = self.services.fade_active();
        }
        fn update_fade(&mut self) -> bool {
            let busy = self.services.update_fade();
            self.fade_active = self.services.fade_active();
            self.emit(Request::UpdateFade(busy));
            busy
        }
        pub fn acknowledge_fade(&mut self) {
            self.fade_active = false;
        }
        /// Owner callback identifiers are opaque; replay maps 0/1 to SavedA/SavedB.
        pub fn read_mail(
            &mut self,
            saved: MainCallback,
            message_exists: bool,
        ) -> Result<(), Error> {
            if self.resources.is_some() {
                return Err(Error::ResourceAlreadyOpen);
            }
            // Original init state17 always converts, even with no icon or message.
            if self.mail.species() == 201 {
                return Err(Error::UnencodedUnownIcon);
            }
            let success = self.services.allocate_zeroed();
            let host_bytes = self.services.resource_allocation_bytes();
            self.allocations += 1;
            self.emit(Request::Allocate {
                host_bytes,
                success,
            });
            if !success {
                return Err(Error::AllocationFailed);
            }
            let is_mail = (121..=132).contains(&self.mail.item());
            let stationery = if is_mail {
                (self.mail.item() - 121) as u8
            } else {
                0
            };
            let mut unused_letter = 0;
            let species = mail_species_to_species(self.mail.species(), &mut unused_letter);
            let icon = if species != 0 && species < 412 {
                match stationery {
                    6 => Icon::Bead,
                    9 => Icon::Dream,
                    _ => Icon::None,
                }
            } else {
                Icon::None
            };
            self.resources = Some(Resources {
                lines: [[0; 26]; 8],
                author: [0; 12],
                saved,
                show: ShowCallback::None,
                message_exists: message_exists && is_mail,
                name_x: 0,
                stationery,
                icon,
                sprite_id: 0,
                unused: 2,
                arrangement: Arrangement::Native5x2,
                layout: Layout::native(stationery, Arrangement::Native5x2),
                bg1: vec![0; 0x800],
                bg2: vec![0; 0x800],
            });
            self.set_main(MainCallback::Init);
            Ok(())
        }
        pub fn diagnostic_layout_3x3(&mut self) -> Result<(), Error> {
            if self.main != MainCallback::Init || self.main_state != 0 {
                return Err(Error::DiagnosticAfterInit);
            }
            let r = self.resources.as_mut().ok_or(Error::NoResource)?;
            r.arrangement = Arrangement::Diagnostic3x3;
            r.layout = Layout::native(r.stationery, r.arrangement);
            Ok(())
        }
        /// The original stores a pointer to a caller-owned record. The standalone
        /// draft exposes explicit record synchronization instead of hidden mutation.
        pub fn update_external_mail(&mut self, mail: NativeMail) -> Result<(), Error> {
            if mail.species() == 201 {
                return Err(Error::MailChangedToUnsafeSpecies);
            }
            self.mail = mail;
            Ok(())
        }
        pub fn main_tick(&mut self, new_keys: u16, held_keys: u16) -> Result<(), Error> {
            self.main_tick_bounded(new_keys, held_keys, 65536)
        }
        pub fn main_tick_bounded(
            &mut self,
            new_keys: u16,
            held_keys: u16,
            max_init_iterations: u32,
        ) -> Result<(), Error> {
            self.new_keys = new_keys;
            self.held_keys = held_keys;
            self.main_calls += 1;
            match self.main {
                MainCallback::None => Err(Error::NoMainCallback),
                MainCallback::Owner(id) => {
                    self.emit(Request::OwnerMain(id));
                    Ok(())
                }
                MainCallback::Init => {
                    self.init_entries += 1;
                    self.enter("CB2_InitMailView", Some(self.main_state));
                    for _ in 0..max_init_iterations {
                        if self.do_init()? {
                            self.set_main(MainCallback::Show);
                            self.init_exits += 1;
                            self.exit("CB2_InitMailView", Some(self.main_state));
                            return Ok(());
                        }
                        let active = self.services.link_active();
                        self.emit(Request::LinkActive(active));
                        if active {
                            self.init_exits += 1;
                            self.exit("CB2_InitMailView", Some(self.main_state));
                            return Ok(());
                        }
                    }
                    Err(Error::InitBudgetExceeded)
                }
                MainCallback::Show => self.run_show(),
            }
        }
        pub fn vblank_tick(&mut self) -> Result<(), Error> {
            match self.vblank {
                VBlankCallback::None => Err(Error::NoVBlankCallback),
                VBlankCallback::Owner(id) => {
                    self.emit(Request::OwnerVBlank(id));
                    Ok(())
                }
                VBlankCallback::Mail => {
                    self.enter("VBlankCB_ShowMail", None);
                    self.simple(Simple::LoadOam);
                    self.simple(Simple::SpriteCopyRequests);
                    self.simple(Simple::TransferPalette);
                    self.exit("VBlankCB_ShowMail", None);
                    Ok(())
                }
            }
        }
        fn do_init(&mut self) -> Result<bool, Error> {
            if self.resources.is_none() {
                return Err(Error::NoResource);
            }
            self.do_init_entries += 1;
            self.enter("DoInitMailView", Some(self.main_state));
            let stationery = self.resources.as_ref().unwrap().stationery;
            match self.main_state {
                0 => {
                    self.set_vblank(VBlankCallback::None);
                    self.simple(Simple::ScanlineStop);
                    self.emit(Request::Gpu {
                        offset: 0,
                        value: 0,
                    });
                    self.emit(Request::Help(if self.not_in_room == 0 { 34 } else { 30 }));
                }
                1 => self.emit(Request::ClearOam {
                    value: 0,
                    bytes: 1024,
                }),
                2 => self.reset_fade(),
                3 => self.simple(Simple::ResetTasks),
                4 => self.simple(Simple::ResetSpriteData),
                5 => {
                    self.simple(Simple::FreeSpritePalettes);
                    self.simple(Simple::ResetTempTiles);
                    for offset in [16, 18, 20, 22, 26, 24, 28, 30, 80, 82] {
                        self.emit(Request::Gpu { offset, value: 0 });
                    }
                }
                6 => {
                    self.emit(Request::ResetBgs(false));
                    self.emit(Request::InitBgs {
                        mode: 0,
                        templates: [
                            [0, 2, 31, 0, 0, 0, 0],
                            [1, 0, 30, 0, 0, 1, 0],
                            [2, 0, 29, 0, 0, 2, 0],
                        ],
                    });
                    self.emit(Request::SetTilemapBuffer(1));
                    self.emit(Request::SetTilemapBuffer(2));
                }
                7 => {
                    let success = self.services.init_windows();
                    self.emit(Request::InitWindows {
                        templates: [[0, 3, 4, 24, 10, 15, 1], [0, 15, 15, 13, 3, 15, 242]],
                        success,
                    });
                    self.simple(Simple::DeactivateTextPrinters);
                }
                8 => self.emit(Request::Decompress {
                    bg: 1,
                    stationery,
                    size: 0,
                    offset: 0,
                    mode: 0,
                }),
                9 => {
                    let busy = self.services.dma_busy();
                    self.emit(Request::DmaBusy(busy));
                    if busy {
                        self.exit("DoInitMailView", Some(self.main_state));
                        return Ok(false);
                    }
                }
                10 => {
                    self.emit(Request::FillBg {
                        bg: 0,
                        tile: 0,
                        x: 0,
                        y: 0,
                        width: 30,
                        height: 20,
                    });
                    self.emit(Request::FillBg {
                        bg: 2,
                        tile: 1,
                        x: 0,
                        y: 0,
                        width: 30,
                        height: 20,
                    });
                    self.emit(Request::CopyMap {
                        bg: 1,
                        stationery,
                        size: 0,
                        offset: 0,
                    });
                }
                11 => {
                    for bg in 0..3 {
                        self.emit(Request::CopyBg(bg));
                    }
                }
                12 => {
                    let colors = self.services.text_palette(0);
                    self.emit(Request::TextPalette { index: 0 });
                    self.load_palette(PaletteSource::TextWindow(0), 240, colors);
                    let text = if [1, 3, 4, 6, 7].contains(&stationery) {
                        [32767, 17969]
                    } else {
                        [10570, 26425]
                    };
                    self.palette_unfaded[250..252].copy_from_slice(&text);
                    self.palette_faded[250..252].copy_from_slice(&text);
                    let colors = self.services.stationery_palette(stationery);
                    self.load_palette(PaletteSource::Stationery(stationery), 0, colors);
                    let gender = if self.gender == 0 {
                        [27341, 20901]
                    } else {
                        [17916, 14548]
                    };
                    self.palette_unfaded[10..12].copy_from_slice(&gender);
                    self.palette_faded[10..12].copy_from_slice(&gender);
                }
                13 => {
                    if self.resources.as_ref().unwrap().message_exists {
                        self.buffer_message()?;
                    }
                }
                14 => {
                    if self.resources.as_ref().unwrap().message_exists {
                        self.add_printers()?;
                        self.simple(Simple::RunTextPrinters);
                    }
                }
                15 => {
                    let busy = self.services.receive_queue_busy();
                    self.emit(Request::QueueBusy(busy));
                    if busy {
                        self.exit("DoInitMailView", Some(self.main_state));
                        return Ok(false);
                    }
                }
                16 => {
                    self.set_vblank(VBlankCallback::Mail);
                    self.palette_transfer_disabled = true;
                }
                17 => {
                    let species = mail_species_to_icon_species(self.mail.species())
                        .map_err(|_| Error::UnencodedUnownIcon)?;
                    let icon = self.resources.as_ref().unwrap().icon;
                    if icon != Icon::None {
                        self.emit(Request::LoadIconPalette(species));
                        let x = if icon == Icon::Bead { 96 } else { 40 };
                        let sprite_id = self.services.create_icon(species, x, 128, 0, false);
                        self.emit(Request::CreateIcon {
                            species,
                            x,
                            y: 128,
                            priority: 0,
                            extra: false,
                            sprite_id,
                        });
                        if sprite_id >= 64 {
                            return Err(Error::SpriteIndexOutOfRange(sprite_id));
                        }
                        self.resources.as_mut().unwrap().sprite_id = sprite_id;
                    }
                }
                18 => {
                    self.emit(Request::Gpu {
                        offset: 0,
                        value: 4160,
                    });
                    for bg in 0..3 {
                        self.emit(Request::ShowBg(bg));
                    }
                    self.begin_fade(16, 0);
                    self.palette_transfer_disabled = false;
                    self.resources.as_mut().unwrap().show = ShowCallback::WaitFadeIn;
                    self.exit("DoInitMailView", Some(self.main_state));
                    return Ok(true);
                }
                state => return Err(Error::InvalidInitState(state)),
            }
            self.main_state += 1;
            self.exit("DoInitMailView", Some(self.main_state));
            Ok(false)
        }
        fn load_palette(&mut self, source: PaletteSource, offset: u16, colors: [u16; 16]) {
            let start = offset as usize;
            self.palette_unfaded[start..start + 16].copy_from_slice(&colors);
            self.palette_faded[start..start + 16].copy_from_slice(&colors);
            self.emit(Request::LoadPalette {
                source,
                offset,
                colors,
            });
        }
        fn eos_length(bytes: &[u8]) -> Result<usize, Error> {
            bytes
                .iter()
                .position(|b| *b == 255)
                .ok_or(Error::UnterminatedString)
        }
        fn copy_string(
            &mut self,
            dest: &mut [u8],
            offset: usize,
            source: &[u8],
        ) -> Result<usize, Error> {
            let n = Self::eos_length(source)?;
            if offset + n >= dest.len() {
                return Err(Error::StringCapacity {
                    needed: offset + n + 1,
                    capacity: dest.len(),
                });
            }
            dest[offset..=offset + n].copy_from_slice(&source[..=n]);
            self.events.push(TraceEvent::StringCopy(n));
            Ok(offset + n)
        }
        fn copy_word(&mut self, dest: &mut [u8], offset: usize, word: u16) -> Result<usize, Error> {
            let invalid = self.services.word_invalid(word)?;
            self.emit(Request::WordInvalid { word, invalid });
            if invalid {
                let bytes = self.services.invalid_word_text();
                self.copy_string(dest, offset, &bytes)
            } else if word != 65535 {
                let group = (word >> 9) as u8;
                let index = word & 511;
                let bytes = self.services.lookup_word(group, index)?;
                self.emit(Request::WordLookup {
                    group,
                    index,
                    bytes: bytes.clone(),
                });
                self.copy_string(dest, offset, &bytes)
            } else {
                if offset >= dest.len() {
                    return Err(Error::StringCapacity {
                        needed: offset + 1,
                        capacity: dest.len(),
                    });
                }
                dest[offset] = 255;
                Ok(offset)
            }
        }
        fn buffer_message(&mut self) -> Result<(), Error> {
            self.enter("BufferMailMessage", None);
            let r = self.resources.as_ref().ok_or(Error::NoResource)?;
            let layout = r.layout;
            let arrangement = r.arrangement;
            let mut lines = r.lines;
            let mut author = r.author;
            let mut word_at = 0;
            for line in 0..layout.rows as usize {
                let columns = layout.word_counts[line] as usize;
                let mut at = 0;
                for col in 0..columns {
                    let word = self.mail.word(word_at);
                    word_at += 1;
                    at = self.copy_word(&mut lines[line], at, word)?;
                    if col + 1 < columns && word != 65535 {
                        if at >= 25 {
                            return Err(Error::StringCapacity {
                                needed: at + 2,
                                capacity: 26,
                            });
                        }
                        lines[line][at] = 0;
                        at += 1;
                    }
                }
                // ConvertEasyChatWordsToString writes NEWLINE, increments, then
                // overwrites that same byte with EOS after its final row.
                lines[line][at] = 255;
            }
            let sender = self.mail.sender().to_vec();
            let end = self.copy_string(&mut author, 0, &sender)?;
            let name_x = if arrangement == Arrangement::Diagnostic3x3 {
                let from = self.services.from_text();
                self.copy_string(&mut author, end, &from)?;
                let len = Self::eos_length(&author)?;
                self.events.push(TraceEvent::StringLength(len));
                layout.name_x.wrapping_add(96).wrapping_sub((8 * len) as u8)
            } else {
                let len = Self::eos_length(&author)?;
                self.events.push(TraceEvent::StringLength(len));
                if len < 6 {
                    let before = author[..=len].to_vec();
                    let after = self.services.internationalize(1, &before)?;
                    let n = Self::eos_length(&after)?;
                    if n >= author.len() {
                        return Err(Error::StringCapacity {
                            needed: n + 1,
                            capacity: author.len(),
                        });
                    }
                    author[..=n].copy_from_slice(&after[..=n]);
                    self.emit(Request::Internationalize {
                        language: 1,
                        before,
                        after,
                    });
                }
                layout.name_x
            };
            let r = self.resources.as_mut().unwrap();
            r.lines = lines;
            r.author = author;
            r.name_x = name_x;
            Ok(())
        }
        fn add_printers(&mut self) -> Result<(), Error> {
            self.enter("AddMailMessagePrinters", None);
            let r = self.resources.as_ref().ok_or(Error::NoResource)?;
            let layout = r.layout;
            let lines = r.lines;
            let name_x = r.name_x;
            let author = r.author;
            self.emit(Request::PutWindow(0));
            self.emit(Request::PutWindow(1));
            self.emit(Request::FillWindow {
                window: 0,
                value: 0,
            });
            self.emit(Request::FillWindow {
                window: 1,
                value: 0,
            });
            let mut y = 0u8;
            for i in 0..layout.rows as usize {
                if lines[i][0] != 255 && lines[i][0] != 0 {
                    let n = Self::eos_length(&lines[i])?;
                    self.emit(Request::Text {
                        window: 0,
                        font: 1,
                        x: layout.offsets[i].wrapping_add(layout.left),
                        y: y.wrapping_add(layout.top),
                        color: [0, 10, 11],
                        speed: 0,
                        bytes: lines[i][..=n].to_vec(),
                    });
                    y = y.wrapping_add(layout.heights[i]);
                }
            }
            let from = self.services.from_text();
            let width = self.services.text_width(1, &from, 0);
            self.emit(Request::Width {
                font: 1,
                spacing: 0,
                bytes: from.clone(),
                width,
            });
            self.emit(Request::Text {
                window: 1,
                font: 1,
                x: name_x,
                y: layout.name_y,
                color: [0, 10, 11],
                speed: 0,
                bytes: from,
            });
            let n = Self::eos_length(&author)?;
            self.emit(Request::Text {
                window: 1,
                font: 1,
                x: name_x.wrapping_add(width as u8),
                y: layout.name_y,
                color: [0, 10, 11],
                speed: 0,
                bytes: author[..=n].to_vec(),
            });
            self.emit(Request::CopyWindow { window: 0, mode: 3 });
            self.emit(Request::CopyWindow { window: 1, mode: 3 });
            Ok(())
        }
        fn run_show(&mut self) -> Result<(), Error> {
            self.enter("CB2_RunShowMailCB", None);
            let r = self.resources.as_ref().ok_or(Error::NoResource)?;
            let show = r.show;
            if r.icon != Icon::None {
                self.simple(Simple::AnimateSprites);
                self.simple(Simple::BuildOam);
            }
            self.enter(show.name(), None);
            match show {
                ShowCallback::None => return Err(Error::MissingShowCallback),
                ShowCallback::WaitFadeIn => {
                    if !self.update_fade() {
                        self.resources.as_mut().unwrap().show = ShowCallback::WaitButton;
                    }
                }
                ShowCallback::WaitButton => {
                    if self.new_keys & 3 != 0 {
                        self.begin_fade(0, 16);
                        self.resources.as_mut().unwrap().show = ShowCallback::Teardown;
                    }
                }
                ShowCallback::Teardown => {
                    if !self.update_fade() {
                        let r = self.resources.as_ref().unwrap();
                        let saved = r.saved;
                        let icon = r.icon;
                        let sprite_id = r.sprite_id;
                        self.set_main(saved);
                        if icon != Icon::None {
                            let species = mail_species_to_icon_species(self.mail.species())
                                .map_err(|_| Error::UnencodedUnownIcon)?;
                            self.emit(Request::FreeIconPalette(species));
                            self.emit(Request::DestroyIcon(sprite_id));
                        }
                        // Equivalent to assigning the whole native resource to {0}.
                        // Rust drops owned buffers after explicit zeroing, before Free.
                        let mut resource = self.resources.take().unwrap();
                        resource.lines.fill([0; 26]);
                        resource.author.fill(0);
                        resource.bg1.fill(0);
                        resource.bg2.fill(0);
                        resource.saved = MainCallback::None;
                        resource.show = ShowCallback::None;
                        resource.message_exists = false;
                        resource.name_x = 0;
                        resource.stationery = 0;
                        resource.icon = Icon::None;
                        resource.sprite_id = 0;
                        resource.unused = 0;
                        resource.arrangement = Arrangement::Diagnostic3x3;
                        resource.layout = Layout {
                            rows: 0,
                            name_y: 0,
                            name_x: 0,
                            top: 0,
                            left: 0,
                            word_counts: [0; 5],
                            offsets: [0; 5],
                            heights: [0; 5],
                        };
                        // Enum/layout metadata have no raw pointer representation here;
                        // only the logical owned resource is freed, not a fake ABI blob.
                        let zeroed = resource
                            .lines
                            .iter()
                            .flatten()
                            .chain(resource.author.iter())
                            .all(|v| *v == 0)
                            && resource
                                .bg1
                                .iter()
                                .chain(resource.bg2.iter())
                                .all(|v| *v == 0)
                            && resource.saved == MainCallback::None
                            && resource.show == ShowCallback::None
                            && !resource.message_exists
                            && resource.name_x == 0
                            && resource.stationery == 0
                            && resource.icon == Icon::None
                            && resource.sprite_id == 0
                            && resource.unused == 0
                            && resource.arrangement.raw() == 0
                            && resource.layout
                                == Layout {
                                    rows: 0,
                                    name_y: 0,
                                    name_x: 0,
                                    top: 0,
                                    left: 0,
                                    word_counts: [0; 5],
                                    offsets: [0; 5],
                                    heights: [0; 5],
                                };
                        self.reset_fade();
                        self.simple(Simple::FreeWindows);
                        self.frees += 1;
                        self.emit(Request::FreeResources { zeroed });
                    }
                }
            }
            Ok(())
        }
        pub fn drain_events(&mut self) -> Vec<TraceEvent> {
            std::mem::take(&mut self.events)
        }
    }
}

use crate::fade::{FadeColor, PaletteFade};
use crate::mail_read_render::{self, MailGraphics};
use controller::{MailReader, MainCallback, Request, ServiceAdapter, ShowCallback, VBlankCallback};
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::InputState;
use firered_data::native_mail::NativeMail;

pub(crate) use controller::Error as MailReadError;
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    HelpContext(u8),
    Returned,
    Error(MailReadError),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct IconView {
    pub native_species: u16,
    pub x: i16,
    pub y: i16,
    pub obj_coefficient: u8,
}

struct NativeServices {
    graphics: MailGraphics,
    fade: Option<PaletteFade>,
    pending: bool,
    shown_bg: u8,
    shown_obj: u8,
    begin_generation: u64,
    effects: Vec<Effect>,
    icon: Option<(u16, i16, i16)>,
    palette: [u16; 512],
}
impl NativeServices {
    fn new() -> Self {
        Self {
            graphics: MailGraphics::new(),
            fade: None,
            pending: false,
            shown_bg: 0,
            shown_obj: 0,
            begin_generation: 0,
            effects: Vec::new(),
            icon: None,
            palette: [0; 512],
        }
    }
    fn vblank(&mut self) {
        self.graphics.vblank();
        self.pending = false;
        if let Some(fade) = self.fade {
            self.shown_bg = fade.bg_coeff();
            self.shown_obj = fade.obj_coeff();
        }
    }
}
impl ServiceAdapter for NativeServices {
    fn observe(&mut self, r: &Request) {
        self.graphics.apply(r);
        match r {
            Request::Help(context) => self.effects.push(Effect::HelpContext(*context)),
            Request::ResetFade => {
                self.fade = None;
                self.pending = false;
            }
            Request::CreateIcon { species, x, y, .. } => self.icon = Some((*species, *x, *y)),
            Request::DestroyIcon(_) => self.icon = None,
            Request::OwnerMain(_) => self.effects.push(Effect::Returned),
            _ => {}
        }
    }
    // The production controller owns a Rust resource, not a native ABI blob.
    // The allocation service reports its logical host footprint only.
    fn resource_allocation_bytes(&self) -> u32 {
        std::mem::size_of::<controller::Resources>() as u32
    }
    fn allocate_zeroed(&mut self) -> bool {
        true
    }
    fn init_windows(&mut self) -> bool {
        true
    }
    fn dma_busy(&mut self) -> bool {
        false
    }
    fn receive_queue_busy(&mut self) -> bool {
        false
    }
    fn link_active(&mut self) -> bool {
        false
    }
    fn text_palette(&mut self, index: u8) -> [u16; 16] {
        debug_assert_eq!(index, 0);
        mail_read_render::text_palette()
    }
    fn stationery_palette(&mut self, t: u8) -> [u16; 16] {
        mail_read_render::stationery_palette(t)
    }
    fn create_icon(&mut self, _species: u16, _x: i16, _y: i16, _priority: u8, _extra: bool) -> u8 {
        0
    }
    fn begin_fade(&mut self, _selected: u32, delay: i8, start: u8, end: u8, _color: u16) -> bool {
        if self.fade.is_some_and(|f| f.active()) {
            return false;
        }
        let fade = PaletteFade::begin(i32::from(delay), start, end, FadeColor::Black, false);
        self.shown_bg = fade.bg_coeff();
        self.shown_obj = fade.obj_coeff();
        self.fade = Some(fade);
        self.pending = false;
        self.begin_generation += 1;
        true
    }
    fn update_fade(&mut self) -> bool {
        if !self.pending {
            if let Some(fade) = &mut self.fade {
                fade.tick();
                self.pending = fade.active() && !fade.finishing();
            }
        }
        self.fade.is_some_and(|f| f.active())
    }
    fn fade_active(&self) -> bool {
        self.fade.is_some_and(|f| f.active())
    }
    fn word_invalid(&mut self, word: u16) -> Result<bool, MailReadError> {
        Ok(firered_data::native_easy_chat::is_invalid(word))
    }
    fn lookup_word(&mut self, group: u8, index: u16) -> Result<Vec<u8>, MailReadError> {
        Ok(firered_data::native_easy_chat::copy_word(u16::from(group) * 512 + index).to_vec())
    }
    fn from_text(&self) -> Vec<u8> {
        mail_read_render::FROM.to_vec()
    }
    fn invalid_word_text(&self) -> Vec<u8> {
        vec![0xac, 0xac, 0xac, 255]
    }
    fn internationalize(&mut self, _language: u8, text: &[u8]) -> Result<Vec<u8>, MailReadError> {
        mail_read_render::internationalize(text).map_err(|_| MailReadError::UnterminatedString)
    }
    fn text_width(&mut self, _font: u8, text: &[u8], spacing: i16) -> i32 {
        mail_read_render::string_width(text, spacing).expect("native From bytes and Copy1 metrics")
    }
}

pub(crate) struct MailRead {
    core: MailReader<NativeServices>,
    error: Option<MailReadError>,
    returned: bool,
    callbacks: u64,
    vblanks: u64,
}
impl MailRead {
    pub(crate) fn new(
        mail: NativeMail,
        female: bool,
        not_in_room: bool,
        message_exists: bool,
    ) -> Result<Self, MailReadError> {
        let mut core = MailReader::new(
            NativeServices::new(),
            mail,
            u8::from(female),
            u8::from(not_in_room),
        )?;
        core.read_mail(MainCallback::Owner(0), message_exists)?;
        let mut owner = Self {
            core,
            error: None,
            returned: false,
            callbacks: 0,
            vblanks: 0,
        };
        owner.finish_callback();
        Ok(owner)
    }
    /// True only when the saved owner callback executes, one callback after
    /// teardown frees resources. Its preceding VBlank still belongs to Mail.
    pub(crate) fn callback(&mut self, input: &InputState) -> bool {
        if self.returned {
            return true;
        }
        self.callbacks += 1;
        let new = input.pressed_mask();
        let held = input.raw_current();
        match self.core.main_tick(new, held) {
            Ok(()) => {}
            Err(error) => {
                self.error = Some(error.clone());
                self.core.services.effects.push(Effect::Error(error));
                self.returned = true;
            }
        }
        self.finish_callback();
        self.returned
    }
    fn finish_callback(&mut self) {
        self.core.services.palette = self.core.palette_unfaded;
        for event in self.core.drain_events() {
            if matches!(
                event,
                controller::TraceEvent::Request(Request::OwnerMain(_))
            ) {
                self.returned = true;
            }
        }
    }
    pub(crate) fn vblank(&mut self) {
        self.vblanks += 1;
        if self.core.vblank == VBlankCallback::Mail {
            let _ = self.core.vblank_tick();
            self.core.services.vblank();
            self.core.drain_events();
        }
    }
    pub(crate) fn draw(&self, fb: &mut FrameBuffer) {
        self.core.services.graphics.draw(
            fb,
            &self.core.services.palette,
            self.core.services.shown_bg,
        );
    }
    pub(crate) fn icon_view(&self) -> Option<IconView> {
        let (native_species, x, y) = self.core.services.icon?;
        Some(IconView {
            native_species,
            x,
            y,
            obj_coefficient: self.core.services.shown_obj,
        })
    }
    pub(crate) fn resources_freed(&self) -> bool {
        self.core.resources.is_none()
    }
    pub(crate) fn owns_display(&self) -> bool {
        self.core.init_entries != 0 && !self.returned
    }
    pub(crate) fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.core.services.effects)
    }
    pub(crate) fn debug_snapshot(&self) -> serde_json::Value {
        let r = self.core.resources.as_ref();
        serde_json::json!({"callback":self.core.main.name(),"init_state":self.core.main_state,"vblank":self.core.vblank.name(),"callbacks":self.callbacks,"vblanks":self.vblanks,"init_entries":self.core.init_entries,"init_steps":self.core.do_init_entries,"show_callback":r.map(|r|r.show.name()),"paper":r.map(|r|r.stationery),"species":self.core.mail.species(),"icon":r.map(|r|r.icon.raw()),"icon_view":self.icon_view().map(|iv|serde_json::json!({"native_species":iv.native_species,"x":iv.x,"y":iv.y,"obj_coefficient":iv.obj_coefficient})),"arrangement":r.map(|r|r.arrangement.raw()),"message_exists":r.map(|r|r.message_exists),"name_x":r.map(|r|r.name_x),"author_bytes":r.map(|r|r.author.to_vec()),"line_bytes":r.map(|r|r.lines.iter().map(|b|b.to_vec()).collect::<Vec<_>>()),"resources_freed":self.resources_freed(),"returned":self.returned,"fade_active":self.core.fade_active,"visible_bg_coefficient":self.core.services.shown_bg,"visible_obj_coefficient":self.core.services.shown_obj,"error":self.error.as_ref().map(|e|format!("{e:?}")),"graphics":self.core.services.graphics.debug_snapshot()})
    }
}

#[cfg(test)]
#[path = "tests/mail_read_original_replay.rs"]
mod original_replay;

#[cfg(test)]
#[path = "tests/mail_read_runtime_tests.rs"]
mod runtime_tests;
