//! The original Easy Chat task and interface-command callbacks.
//!
//! Services own text, sprites, DMA, palette state, and the editor's input state.
//! A query is made at the original call site, including short-circuit order;
//! neither drawing nor a guessed callback count completes a command.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task { Init, Run }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Allocation { Selection, Screen, Graphics }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { AllocationFailed(Allocation), InvalidAction(u16) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidthText { Underscore, Word(u16) }

/// Silent getters and actual asynchronous service calls are deliberately
/// separate from effects. Width and busy queries can themselves have effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    IsUpdateLinkStateCBActive,
    InitEasyChatSelection,
    EasyChatAllocateResources,
    InitEasyChatGraphicsWork,
    IsDma3ManagerBusyWithBgCopy,
    AnimateFrameResize,
    AnimateBg2VerticalScroll,
    AnimateSeletGroupModeAndHelpSpriteEnter,
    RunModeIconHidingAnimation,
    /// Original function's misleading name: true means animation is busy.
    ModeIconsSpriteAnimIsEnded,
    PaletteFadeActive,
    MainCursorColumn,
    MainCursorRow,
    NumColumns,
    PhraseFrameLeft,
    PhraseFrameTop,
    Word(usize),
    Copy1StringWidth(WidthText),
    GetECSelectWordRowsAbove,
    GetBg2ScrollRow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    ResetTasks,
    CreateTaskInit,
    SetWordTaskArg(u8),
    GetWordTaskArg(u8),
    SetMainCallbackEasyChat,
    SetMainCallbackCaller,
    SetVBlankCallback(bool),
    RunTasks,
    AnimateSprites,
    BuildOamBuffer,
    UpdatePaletteFade,
    TransferPlttBuffer,
    LoadOam,
    ProcessSpriteCopyRequests,
    ResetSpriteData,
    FreeAllSpritePalettes,
    ResetPaletteFade,
    BlendPalettes { mask:u32, coefficient:u8, color:u16 },
    BeginNormalPaletteFade { mask:u32, delay:i8, start:u8, end:u8, color:u16 },
    PlaySE(u16),
    SetTrainerCardProfileFlag,
    CompareProfileResponseWithPassphrase,
    CompareQuestionnaireResponseWithPassphrase,
    DestroyEasyChatSelectionData,
    EasyChatFreeResources,
    DestroyEasyChatGraphicsResources,
    FreeAllWindowBuffers,
    PrintECFields,
    SetSelectDestFieldCursorSpritePosAndResetAnim(u8,u8),
    FreezeSelectDestFieldCursorSprite,
    UnfreezeSelectDestFieldCursorSprite,
    PrintECInterfaceTextById(u8),
    CreateYesNoMenuWithInitialCursorPos(u8),
    ShowBg(u8),
    HideBg(u8),
    SetRegWin0Coords(u8,u8,u8,u8),
    PrintECGroupOrAlphaMenu,
    StartWin2FrameAnim(u8),
    CreateSelectGroupHelpSprite,
    CreateRedRectangularCursorSpritePair,
    DestroyRedRectangularCursor,
    UpdateVerticalScrollArrowSpriteXPos(u8),
    UpdateVerticalScrollArrowVisibility,
    HideVerticalScrollArrowSprites,
    StartModeIconHidingAnimation,
    ShrinkModeIconsSprite,
    ShowModeIconsSprite,
    ClearWin2AndCopyToVram,
    PrintECMenuById(u8),
    CreateSelectWordCursorSprite,
    DestroySelectWordCursorSprite,
    SetSelectWordCursorSpritePos,
    UpdateStartSelectButtonSpriteVisibility,
    HideStartSelectButtonSprites,
    MoveCursor,
    ScheduleBg2VerticalScroll(i16,u8),
    UpdateWin2PrintWordsScrollDown,
    UpdateWin2PrintWordsScrollUp,
    UpdateWin2PrintWordsScrollPageDown,
    UpdateWin2PrintWordsScrollPageUp,
    ResetBgsAndClearDma3BusyFlags(u8),
    InitBgsFromTemplates,
    SetBgTilemapBuffer(u8),
    InitWindows,
    DeactivateAllTextPrinters,
    LoadEasyChatPals,
    SetGpuRegsForEasyChatInit,
    ClearOamMemory,
    LoadBgGfx(u8),
    CopyToBgTilemapBuffer(u8),
    CreatePhraseFrameWindow,
    CreateFooterWindow,
    CopyBgTilemapBufferToVram(u8),
    DrawECFrameInTilemapBuffer,
    PrintTitleText,
    PrintECInstructionsText,
    PutWin2TilemapAndCopyToVram,
    LoadSpriteGfx,
    CreateSelectDestFieldCursorSprite,
    SetGpuReg(u16,u16),
    CreateVerticalScrollArrowSprites,
    CreateStartSelectButtonsSprites,
}

pub trait Services {
    fn effect(&mut self, effect:Effect);
    fn query(&mut self, query:Query)->i32;
    /// Exactly one EasyChatScreen_HandleJoypad call, using this callback's
    /// fresh and repeated inputs. Busy commands never call this method.
    fn handle_joypad(&mut self)->u16;
    /// GBA's non-link initializer can spin while VBlank IRQ drains DMA.
    /// A cooperative host with pending DMA yields the main callback here so
    /// its real VBlank can run. Controlled synchronous services return false.
    fn should_yield_init(&mut self)->bool {false}
}

fn busy(s:&mut impl Services,q:Query)->bool { s.query(q)!=0 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Command { pub id:u16, pub state:u8 }

impl Command {
    /// Setup executes state zero immediately, even for synchronous commands.
    pub fn setup(&mut self,id:u16,s:&mut impl Services) {
        self.id=id; self.state=0; self.run(s);
    }

    pub fn run(&mut self,s:&mut impl Services)->bool {
        use Effect::*;
        use Query as Q;
        match self.id {
            0=>return false,
            1=>match self.state {
                0=>{s.effect(PrintECFields);self.state+=1;},
                1=>return busy(s,Q::IsDma3ManagerBusyWithBgCopy),_=>{}
            },
            2=>{
                let col=s.query(Q::MainCursorColumn) as u8;
                let row=s.query(Q::MainCursorRow) as u8;
                let columns=s.query(Q::NumColumns) as usize;
                let mut x=(8*s.query(Q::PhraseFrameLeft)+13) as i16;
                for i in 0..col as usize {
                    let word=s.query(Q::Word(row as usize*columns+i)) as u16;
                    let width=if word==0xffff { s.query(Q::Copy1StringWidth(WidthText::Underscore))*7 }
                        else {s.query(Q::Copy1StringWidth(WidthText::Word(word)))};
                    x=x.wrapping_add((width+17) as i16);
                }
                let y=8*(s.query(Q::PhraseFrameTop)+row as i32*2+1)+1;
                s.effect(SetSelectDestFieldCursorSpritePosAndResetAnim(x as u8,y as u8));
                return false;
            },
            3=>{
                let x=match s.query(Q::MainCursorColumn) {0=>28,1=>115,2=>191,_=>return false};
                s.effect(SetSelectDestFieldCursorSpritePosAndResetAnim(x,97));return false;
            },
            4|5|6=>match self.state {
                0=>{s.effect(FreezeSelectDestFieldCursorSprite);
                    s.effect(PrintECInterfaceTextById((self.id-3) as u8));
                    s.effect(CreateYesNoMenuWithInitialCursorPos(if self.id==6 {0}else{1}));
                    self.state+=1;},
                1=>return busy(s,Q::IsDma3ManagerBusyWithBgCopy),_=>{}
            },
            7=>match self.state {
                0=>{s.effect(UnfreezeSelectDestFieldCursorSprite);s.effect(PrintECInterfaceTextById(0));s.effect(ShowBg(0));self.state+=1;},
                1=>return busy(s,Q::IsDma3ManagerBusyWithBgCopy),_=>{}
            },
            8=>{
                if self.state==0 {s.effect(UnfreezeSelectDestFieldCursorSprite);s.effect(PrintECInterfaceTextById(0));s.effect(PrintECFields);self.state+=1;}
                if self.state==1 {return busy(s,Q::IsDma3ManagerBusyWithBgCopy);}
            },
            9=>match self.state {
                0=>{s.effect(FreezeSelectDestFieldCursorSprite);s.effect(HideBg(0));s.effect(SetRegWin0Coords(0,0,0,0));s.effect(PrintECGroupOrAlphaMenu);self.state+=1;},
                1=>if !busy(s,Q::IsDma3ManagerBusyWithBgCopy) {s.effect(StartWin2FrameAnim(0));self.state+=1;},
                2=>if !busy(s,Q::IsDma3ManagerBusyWithBgCopy)&&!busy(s,Q::AnimateFrameResize) {self.state+=1;},
                3=>if !busy(s,Q::IsDma3ManagerBusyWithBgCopy) {s.effect(CreateSelectGroupHelpSprite);self.state+=1;},
                4=>if !busy(s,Q::AnimateSeletGroupModeAndHelpSpriteEnter) {s.effect(CreateRedRectangularCursorSpritePair);s.effect(UpdateVerticalScrollArrowSpriteXPos(0));s.effect(UpdateVerticalScrollArrowVisibility);self.state+=1;return false;},
                _=>return false,
            },
            10=>{
                match self.state {
                    0=>{s.effect(DestroyRedRectangularCursor);s.effect(StartModeIconHidingAnimation);s.effect(HideVerticalScrollArrowSprites);self.state+=1;},
                    1=>if !busy(s,Q::RunModeIconHidingAnimation) {s.effect(StartWin2FrameAnim(1));self.state+=1;
                        if !busy(s,Q::AnimateFrameResize) {self.state+=1;}},
                    2=>if !busy(s,Q::AnimateFrameResize) {self.state+=1;},
                    3=>if !busy(s,Q::IsDma3ManagerBusyWithBgCopy) {s.effect(UnfreezeSelectDestFieldCursorSprite);s.effect(ShowBg(0));self.state+=1;},
                    4=>return false,_=>{}
                }
            },
            11=>match self.state {
                0=>{s.effect(DestroyRedRectangularCursor);s.effect(StartModeIconHidingAnimation);s.effect(HideVerticalScrollArrowSprites);self.state+=1;},
                1=>if !busy(s,Q::RunModeIconHidingAnimation) {s.effect(ClearWin2AndCopyToVram);self.state+=1;},
                2=>if !busy(s,Q::IsDma3ManagerBusyWithBgCopy) {s.effect(StartWin2FrameAnim(2));self.state+=1;},
                3=>if !busy(s,Q::AnimateFrameResize) {s.effect(PrintECMenuById(2));self.state+=1;},
                4=>if !busy(s,Q::IsDma3ManagerBusyWithBgCopy) {s.effect(CreateSelectWordCursorSprite);s.effect(UpdateVerticalScrollArrowSpriteXPos(1));s.effect(UpdateVerticalScrollArrowVisibility);s.effect(UpdateStartSelectButtonSpriteVisibility);self.state+=1;return false;},
                5=>return false,_=>{}
            },
            12=>match self.state {
                0=>{s.effect(PrintECFields);self.state+=1;},
                1=>{s.effect(DestroySelectWordCursorSprite);s.effect(HideVerticalScrollArrowSprites);s.effect(HideStartSelectButtonSprites);s.effect(ClearWin2AndCopyToVram);self.state+=1;},
                2=>if !busy(s,Q::IsDma3ManagerBusyWithBgCopy) {s.effect(StartWin2FrameAnim(3));self.state+=1;},
                3=>if !busy(s,Q::AnimateFrameResize) {s.effect(ShowBg(0));self.state+=1;},
                4=>if !busy(s,Q::IsDma3ManagerBusyWithBgCopy) {s.effect(UnfreezeSelectDestFieldCursorSprite);self.state+=1;return false;},
                5=>return false,_=>{}
            },
            13=>match self.state {
                0=>{s.effect(DestroySelectWordCursorSprite);s.effect(HideVerticalScrollArrowSprites);s.effect(HideStartSelectButtonSprites);s.effect(ClearWin2AndCopyToVram);self.state+=1;},
                1=>if !busy(s,Q::IsDma3ManagerBusyWithBgCopy) {s.effect(StartWin2FrameAnim(4));self.state+=1;},
                2=>if !busy(s,Q::AnimateFrameResize) {s.effect(PrintECGroupOrAlphaMenu);self.state+=1;},
                3=>if !busy(s,Q::IsDma3ManagerBusyWithBgCopy) {s.effect(CreateSelectGroupHelpSprite);self.state+=1;},
                4=>if !busy(s,Q::AnimateSeletGroupModeAndHelpSpriteEnter) {s.effect(CreateRedRectangularCursorSpritePair);s.effect(UpdateVerticalScrollArrowSpriteXPos(0));s.effect(UpdateVerticalScrollArrowVisibility);self.state+=1;return false;},
                _=>{}
            },
            14=>{s.effect(MoveCursor);return false;},
            15|16=>{
                if self.state==0 {s.effect(ScheduleBg2VerticalScroll(if self.id==15 {1}else{-1},2));self.state+=1;}
                if self.state==1&&!busy(s,Q::AnimateBg2VerticalScroll) {
                    if self.id==15 {s.effect(MoveCursor);}else{self.state+=1;}
                    s.effect(UpdateVerticalScrollArrowVisibility);return false;
                }
                if self.id==16&&self.state==2 {return false;}
            },
            17=>{s.effect(SetSelectWordCursorSpritePos);return false;},
            18..=21=>match self.state {
                0=>{s.effect(match self.id {18=>UpdateWin2PrintWordsScrollUp,19=>UpdateWin2PrintWordsScrollDown,20=>UpdateWin2PrintWordsScrollPageUp,_=>UpdateWin2PrintWordsScrollPageDown});self.state+=1;},
                1=>if !busy(s,Q::IsDma3ManagerBusyWithBgCopy) {
                    let (direction,speed)=match self.id {18=>(-1,2),19=>(1,2),_=>{
                        let row=s.query(Q::GetECSelectWordRowsAbove);
                        ((row-s.query(Q::GetBg2ScrollRow)) as i16,4)
                    }};s.effect(ScheduleBg2VerticalScroll(direction,speed));self.state+=1;
                },
                2=>if !busy(s,Q::AnimateBg2VerticalScroll) {
                    if self.id==19||self.id==21 {s.effect(SetSelectWordCursorSpritePos);}
                    s.effect(UpdateVerticalScrollArrowVisibility);s.effect(UpdateStartSelectButtonSpriteVisibility);self.state+=1;return false;
                },
                3=>return false,_=>{}
            },
            22=>match self.state {
                0=>{s.effect(DestroyRedRectangularCursor);s.effect(HideVerticalScrollArrowSprites);s.effect(ShrinkModeIconsSprite);s.effect(StartWin2FrameAnim(5));self.state+=1;},
                1=>if !busy(s,Q::AnimateFrameResize)&&!busy(s,Q::ModeIconsSpriteAnimIsEnded) {s.effect(PrintECGroupOrAlphaMenu);self.state+=1;},
                2=>if !busy(s,Q::IsDma3ManagerBusyWithBgCopy) {s.effect(StartWin2FrameAnim(6));s.effect(ShowModeIconsSprite);self.state+=1;},
                3=>if !busy(s,Q::AnimateFrameResize)&&!busy(s,Q::ModeIconsSpriteAnimIsEnded) {s.effect(UpdateVerticalScrollArrowVisibility);s.effect(CreateRedRectangularCursorSpritePair);self.state+=1;return false;},
                4=>return false,_=>{}
            },
            _=>return false,
        }
        true
    }

    /// LoadEasyChatGraphics uses the same ECWork.state as interface commands.
    pub fn load_graphics(&mut self,s:&mut impl Services)->bool {
        use Effect::*;
        match self.state {
            0=>{
                s.effect(ResetBgsAndClearDma3BusyFlags(0));s.effect(InitBgsFromTemplates);
                s.effect(SetBgTilemapBuffer(3));s.effect(SetBgTilemapBuffer(1));s.effect(InitWindows);
                s.effect(DeactivateAllTextPrinters);s.effect(LoadEasyChatPals);s.effect(SetGpuRegsForEasyChatInit);s.effect(ClearOamMemory);
            },
            1=>{s.effect(LoadBgGfx(3));s.effect(CopyToBgTilemapBuffer(3));s.effect(CreatePhraseFrameWindow);s.effect(CreateFooterWindow);s.effect(CopyBgTilemapBufferToVram(3));},
            2=>{s.effect(DrawECFrameInTilemapBuffer);s.effect(LoadBgGfx(1));s.effect(CopyBgTilemapBufferToVram(1));},
            3=>{s.effect(PrintTitleText);s.effect(PrintECInstructionsText);s.effect(PrintECFields);s.effect(PutWin2TilemapAndCopyToVram);},
            4=>{s.effect(LoadSpriteGfx);s.effect(CreateSelectDestFieldCursorSprite);},
            5=>{
                if busy(s,Query::IsDma3ManagerBusyWithBgCopy) {return true;}
                s.effect(SetRegWin0Coords(0,0,0,0));s.effect(SetGpuReg(0x48,63));s.effect(SetGpuReg(0x4a,59));
                for bg in [3,1,2,0] {s.effect(ShowBg(bg));}
                s.effect(CreateVerticalScrollArrowSprites);s.effect(CreateStartSelectButtonsSprites);
            },
            _=>return false,
        }
        self.state+=1;true
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owner {
    pub task:Task,
    pub state:u8,
    pub screen_type:u8,
    pub command:Command,
    pub vblank_enabled:bool,
    entered:bool,
    returned:bool,
    failure:Option<Error>,
}

impl Default for Owner { fn default()->Self {Self::new(4)} }

impl Owner {
    pub fn new(screen_type:u8)->Self {
        Self {task:Task::Init,state:0,screen_type,command:Command::default(),vblank_enabled:false,entered:false,returned:false,failure:None}
    }
    pub fn has_returned(&self)->bool {self.returned}
    pub fn failure(&self)->Option<Error> {self.failure}

    pub fn enter(&mut self,s:&mut impl Services) {
        use Effect::*;
        self.task=Task::Init;self.state=0;self.returned=false;self.failure=None;self.entered=true;
        s.effect(ResetTasks);s.effect(CreateTaskInit);s.effect(SetWordTaskArg(2));s.effect(SetWordTaskArg(4));s.effect(SetMainCallbackEasyChat);
    }

    fn dismantle(&mut self,s:&mut impl Services) {
        use Effect::*;
        s.effect(DestroyEasyChatSelectionData);s.effect(EasyChatFreeResources);
        s.effect(DestroyEasyChatGraphicsResources);s.effect(FreeAllWindowBuffers);s.effect(SetMainCallbackCaller);
        self.returned=true;
    }

    /// One isolated original InitInternal call. Allocation failure preserves
    /// this call's cleanup/order and increment, then returns a typed error.
    /// The actual owner never continues into the original freed/NULL path.
    pub fn init_step(&mut self,s:&mut impl Services)->Result<bool,Error> {
        use Effect::*;
        let allocation=match self.state {
            0=>{self.vblank_enabled=false;s.effect(SetVBlankCallback(false));s.effect(ResetSpriteData);s.effect(FreeAllSpritePalettes);s.effect(ResetPaletteFade);None},
            1=>Some((Allocation::Selection,busy(s,Query::InitEasyChatSelection))),
            2=>{s.effect(GetWordTaskArg(2));Some((Allocation::Screen,busy(s,Query::EasyChatAllocateResources)))},
            3=>{
                let ok=busy(s,Query::InitEasyChatGraphicsWork);
                if ok {self.command.state=0;self.command.id=0;}
                Some((Allocation::Graphics,ok))
            },
            4=>{if self.command.load_graphics(s) {return Ok(true);}None},
            _=>return Ok(false),
        };
        if let Some((kind,false))=allocation {
            s.effect(GetWordTaskArg(4));self.dismantle(s);self.state+=1;
            let error=Error::AllocationFailed(kind);self.failure=Some(error);return Err(error);
        }
        self.state+=1;Ok(true)
    }

    /// Exactly one CB2, including the outer callbacks after task teardown.
    /// False means the saved caller owns the next main callback.
    pub fn tick(&mut self,s:&mut impl Services)->Result<bool,Error> {
        use Effect::*;
        if self.returned {return self.failure.map_or(Ok(false),Err);}
        if !self.entered {self.enter(s);}
        s.effect(RunTasks);
        let result=self.task_callback(s);
        s.effect(AnimateSprites);s.effect(BuildOamBuffer);s.effect(UpdatePaletteFade);
        result.map(|()|!self.returned)
    }

    pub fn task_callback(&mut self,s:&mut impl Services)->Result<(),Error> {
        use Effect::*;
        match self.task {
            Task::Init=>{
                let link=busy(s,Query::IsUpdateLinkStateCBActive);
                if link {if self.init_step(s)? {return Ok(());}}
                else {while self.init_step(s)? {if s.should_yield_init() {return Ok(());}}}
                self.task=Task::Run;self.state=0;
            },
            Task::Run=>match self.state {
                0=>{
                    self.vblank_enabled=true;s.effect(SetVBlankCallback(true));
                    s.effect(BlendPalettes{mask:u32::MAX,coefficient:16,color:0});
                    s.effect(BeginNormalPaletteFade{mask:u32::MAX,delay:-1,start:16,end:0,color:0});self.state+=1;
                },
                1=>{
                    let action=s.handle_joypad();
                    match action {
                        0=>{},
                        23=>{s.effect(BeginNormalPaletteFade{mask:u32::MAX,delay:-1,start:0,end:16,color:0});self.state=3;},
                        1..=22=>{s.effect(PlaySE(5));self.command.setup(action,s);self.state+=1;},
                        _=>return Err(Error::InvalidAction(action)),
                    }
                },
                2=>if !self.command.run(s) {self.state=1;},
                3=>if !busy(s,Query::PaletteFadeActive) {
                    if self.screen_type==14 {s.effect(CompareQuestionnaireResponseWithPassphrase);}
                    if self.screen_type==0 {s.effect(SetTrainerCardProfileFlag);s.effect(CompareProfileResponseWithPassphrase);}
                    s.effect(GetWordTaskArg(4));self.dismantle(s);
                },
                _=>{}
            },
        }
        Ok(())
    }

    /// Only the three functions installed by VBlankCallback_EasyChatScreen.
    /// The outer interrupt's GPU/DMA/global work remains the caller's job.
    pub fn vblank(&self,s:&mut impl Services) {
        if self.vblank_enabled {
            s.effect(Effect::TransferPlttBuffer);s.effect(Effect::LoadOam);s.effect(Effect::ProcessSpriteCopyRequests);
        }
    }
}
