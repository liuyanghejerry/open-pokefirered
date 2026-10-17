//! Native player-PC Mailbox owner; host controls message/fade/field services.

pub(crate) mod controller {
    //! Original player-PC mailbox task controller with explicit engine services.
    //!
    //! Original callbacks retain their scheduling boundary; only explicit external
    //! acknowledgments complete a message, a fade, or a field/party/read handoff.
    pub use firered_data::native_mail as native;
    use native::NativeMailBank;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Task {
        Dummy,
        MessagePending,
        ItemStorage,
        DrawTop,
        TopInput,
        ReturnTop,
        EnterMailbox,
        TurnOff,
        SetPageVars,
        DrawList,
        ListInput,
        PrintSelected,
        DestroyListCancel,
        DrawSubmenu,
        SubmenuInput,
        Read,
        WaitReadFade,
        WaitWeather,
        MoveWarning,
        DrawYesNo,
        YesNoInput,
        TryBag,
        DeclineMove,
        Give,
        WaitGiveFade,
        NoParty,
        RedrawList,
        ExitSubmenu,
    }
    impl Task {
        pub fn name(self) -> &'static str {
            use Task::*;
            match self {
                Dummy => "TaskDummy",
                MessagePending => "MessagePending",
                ItemStorage => "Task_PlayerPcItemStorage",
                DrawTop => "Task_DrawPlayerPcTopMenu",
                TopInput => "Task_TopMenuHandleInput",
                ReturnTop => "Task_ReturnToTopMenu",
                EnterMailbox => "Task_PlayerPcMailbox",
                TurnOff => "Task_PlayerPcTurnOff",
                SetPageVars => "Task_SetPageItemVars",
                DrawList => "Task_DrawMailboxPcMenu",
                ListInput => "Task_MailboxPcHandleInput",
                PrintSelected => "Task_PrintWhatToDoWithSelectedMail",
                DestroyListCancel => "Task_DestroyMailboxPcViewAndCancel",
                DrawSubmenu => "Task_DrawMailSubmenu",
                SubmenuInput => "Task_MailSubmenuHandleInput",
                Read => "Task_PlayerPcReadMail",
                WaitReadFade => "Task_WaitFadeAndReadSelectedMail",
                WaitWeather => "Task_WaitFadeAndReturnToMailboxPcInputHandler",
                MoveWarning => "Task_PlayerPcMoveMailToBag",
                DrawYesNo => "Task_DrawYesNoMenuToConfirmMoveToBag",
                YesNoInput => "Task_MoveToBagYesNoMenuHandleInput",
                TryBag => "Task_TryPutMailInBag_DestroyMsgIfSuccessful",
                DeclineMove => "Task_DeclinedMoveMailToBag",
                Give => "Task_PlayerPcGiveMailToMon",
                WaitGiveFade => "Task_WaitFadeAndGoToPartyMenu",
                NoParty => "Task_Error_NoPokemon",
                RedrawList => "Task_RedrawPlayerPcMailboxAndSetUpInputHandler",
                ExitSubmenu => "Task_PlayerPcExitMailSubmenu",
            }
        }
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Text {
        ItemStorage,
        Mailbox,
        TurnOff,
        Read,
        MoveToBag,
        Give,
        Exit,
        WhatToDo,
        NoMail,
        SelectedMail,
        LostWarning,
        BagFull,
        Erased,
        NoPokemon,
        Expanded,
    }
    impl Text {
        pub fn name(self) -> &'static str {
            use Text::*;
            match self {
                ItemStorage => "gText_ItemStorage",
                Mailbox => "gText_Mailbox",
                TurnOff => "gText_TurnOff",
                Read => "gOtherText_Read",
                MoveToBag => "gOtherText_MoveToBag",
                Give => "gOtherText_Give2",
                Exit => "gOtherText_Exit",
                WhatToDo => "gText_WhatWouldYouLikeToDo",
                NoMail => "gText_TheresNoMailHere",
                SelectedMail => "gText_WhatWouldYouLikeToDoWithPlayersMail",
                LostWarning => "gText_MessageWillBeLost",
                BagFull => "gText_BagIsFull",
                Erased => "gText_MailReturnedToBagMessageErased",
                NoPokemon => "gText_ThereIsNoPokemon",
                Expanded => "gStringVar4",
            }
        }
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum FieldCallback {
        ReadReturn,
        GiveReturn,
    }
    impl FieldCallback {
        pub fn name(self) -> &'static str {
            match self {
                Self::ReadReturn => "CB2_ReturnToMailbox",
                Self::GiveReturn => "CB2_ReturnToMailboxPc_UpdateScrollVariables",
            }
        }
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum MainCallback {
        ReturnToField,
    }
    impl MainCallback {
        pub fn name(self) -> &'static str {
            "CB2_ReturnToField"
        }
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum ReadReturn {
        SetFieldCallback,
    }
    impl ReadReturn {
        pub fn name(self) -> &'static str {
            "CB2_SetCbToReturnToMailbox"
        }
    }

    /// Raw original manager, including filler bytes. The original names are
    /// misleading: cursorPos is scroll, itemsAbove is the visible row.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Manager(pub [u8; 16]);
    impl Manager {
        pub fn row(self) -> u16 {
            u16::from_le_bytes([self.0[0], self.0[1]])
        }
        pub fn set_row(&mut self, v: u16) {
            self.0[..2].copy_from_slice(&v.to_le_bytes());
        }
        pub fn scroll(self) -> u16 {
            u16::from_le_bytes([self.0[2], self.0[3]])
        }
        pub fn set_scroll(&mut self, v: u16) {
            self.0[2..4].copy_from_slice(&v.to_le_bytes());
        }
        pub fn page(self) -> u8 {
            self.0[4]
        }
        pub fn set_page(&mut self, v: u8) {
            self.0[4] = v;
        }
        pub fn count(self) -> u8 {
            self.0[5]
        }
        pub fn set_count(&mut self, v: u8) {
            self.0[5] = v;
        }
        pub fn not_in_room(self) -> bool {
            self.0[9] != 0
        }
        pub fn arrows(self) -> u8 {
            self.0[10]
        }
        pub fn set_arrows(&mut self, v: u8) {
            self.0[10] = v;
        }
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct ListInput {
        pub result: i32,
        pub scroll: u16,
        pub row: u16,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Leaves {
        pub buffer_available: bool,
        pub bag_available: bool,
        pub party_count: u8,
        pub weather_ready: bool,
        pub list: ListInput,
        pub menu: i8,
    }
    impl Default for Leaves {
        fn default() -> Self {
            Self {
                buffer_available: true,
                bag_available: true,
                party_count: 6,
                weather_ready: false,
                list: ListInput {
                    result: -1,
                    scroll: 0,
                    row: 0,
                },
                menu: -2,
            }
        }
    }

    /// Synchronous return values of the engine services called by original C.
    /// Defaults reproduce the independent C harness; these are not native constants.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub struct Services {
        pub top_window: u8,
        pub mailbox_windows: [u8; 3],
        pub list_task: u8,
        pub arrows: u8,
        pub cursor_dimension: u8,
        pub font_spacing: u8,
        pub mailbox_title_width: i32,
    }
    impl Default for Services {
        fn default() -> Self {
            Self {
                top_window: 9,
                mailbox_windows: [10, 11, 12],
                list_task: 7,
                arrows: 11,
                cursor_dimension: 8,
                font_spacing: 0,
                mailbox_title_width: 48,
            }
        }
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub enum Request {
        Message {
            font: u8,
            text: Text,
            next: Task,
        },
        HelpBackup,
        HelpRestore,
        HelpSet(u8),
        Sound(u16),
        CreateTask(Task),
        DestroyTask,
        MessageWait,
        TaskDummy,
        ItemStorageHandoff,
        WindowAdd {
            height: u8,
            result: u8,
        },
        WindowBorder(u8),
        WindowClear(u8),
        TilemapClear(u8),
        WindowRemove(u8),
        BgCopy,
        CursorDimension(u8),
        FontSpacing(u8),
        TopText {
            window: u8,
            left: u8,
            spacing: u8,
        },
        SubmenuText {
            window: u8,
            left: u8,
        },
        MenuInit {
            window: u8,
            count: u8,
        },
        TopInput(i8),
        SubmenuInput(i8),
        YesNoInput(i8),
        YesNoDefault,
        InitBuffers {
            count: u8,
            success: bool,
        },
        GetAddWindow {
            role: u8,
            id: u8,
        },
        ClearDialog,
        MailboxTitleWidth(i32),
        MailboxTitleText {
            window: u8,
            x: u8,
        },
        InitList {
            count: u8,
            page: u8,
            scroll: u16,
            row: u16,
            id: u8,
        },
        AddArrows {
            count: u8,
            page: u8,
            scroll: u16,
            id: u8,
        },
        ListInput {
            id: u8,
            result: i32,
        },
        GetScrollAndRow {
            id: u8,
            scroll: u16,
            row: u16,
        },
        RemoveArrows(u8),
        MailboxRemoveWindow(u8),
        DestroyList {
            id: u8,
            save: bool,
        },
        DestroyListBuffer,
        StringCopy(usize),
        StringLength(usize),
        InternationalName,
        ExpandSelected(Vec<u8>),
        FadeOut,
        FadeIn,
        CleanupFieldWindows,
        ReadMail {
            slot: u8,
        },
        LoadFrame,
        SetMainCallback,
        PartyCount(u8),
        PartyHandoff,
        BagAdd {
            item: u16,
            success: bool,
        },
        WeatherReady(bool),
        ScriptShutdown,
        ScriptEnable,
        MessageAck(Task),
        FadeAck,
        ReadComplete,
        FieldReloaded,
        PartyCompleted(u8),
        PartyCancelled,
    }
    impl Request {
        pub fn trace(&self) -> String {
            use Request::*;
            match self {
            Message{font,text,next}=>format!("DisplayMessage(font={font},text={},next={});",text.name(),next.name()),
            HelpBackup=>"BackupHelpContext;".into(),HelpRestore=>"RestoreHelpContext;".into(),HelpSet(c)=>format!("SetHelpContext({c});"),Sound(s)=>format!("PlaySE({s});"),
            CreateTask(t)=>format!("CreateTask({},0)=0;",t.name()),DestroyTask=>"DestroyTask(0);".into(),MessageWait=>"MessagePending.wait;".into(),TaskDummy=>"TaskDummy;".into(),ItemStorageHandoff=>"OUT_OF_SCOPE.ItemStorage;".into(),
            WindowAdd{height,result}=>format!("AddWindow(bg=0,x=1,y=1,w=13,h={height},pal=15,base=8)={result};"),WindowBorder(w)=>format!("WindowBorder({w},0);"),WindowClear(w)=>format!("ClearStdWindow({w},0);"),TilemapClear(w)=>format!("ClearTilemap({w});"),WindowRemove(w)=>format!("RemoveWindow({w});"),BgCopy=>"BgCopy(0);".into(),
            CursorDimension(v)=>format!("CursorDimension(font=2,dim=0)={v};"),FontSpacing(v)=>format!("FontAttribute(font=2,attr=2)={v};"),
            TopText{window,left,spacing}=>format!("TopMenuText(win={window},font=2,left={left},top=2,spacing={spacing},line=16,count=3,order=0:gText_ItemStorage,1:gText_Mailbox,2:gText_TurnOff,);"),
            SubmenuText{window,left}=>format!("SubmenuText(win={window},font=2,left={left},top=2,line=16,count=4,labels=gOtherText_Read,gOtherText_MoveToBag,gOtherText_Give2,gOtherText_Exit,);"),
            MenuInit{window,count}=>format!("MenuInit(win={window},font=2,left=0,top=2,height=16,count={count},pos=0);"),
            TopInput(i)=>format!("TopInput={i};"),SubmenuInput(i)=>format!("SubmenuInput={i};"),YesNoInput(i)=>format!("YesNoInput={i};"),YesNoDefault=>"YesNo(default=YES);".into(),
            InitBuffers{count,success}=>format!("InitBuffers({count})={};",u8::from(*success)),GetAddWindow{role,id}=>format!("GetAddWindow({role})={id};"),ClearDialog=>"ClearDialog(0,0);".into(),
            MailboxTitleWidth(v)=>format!("StringWidth(font=2,text=gText_Mailbox,spacing=0)={v};"),MailboxTitleText{window,x}=>format!("Text(win={window},font=2,text=gText_Mailbox,x={x},y=2,speed=0);"),
            InitList{count,page,scroll,row,id}=>format!("InitList(count={count},page={page},scroll={scroll},row={row})={id};"),AddArrows{count,page,scroll,id}=>format!("AddArrows(count={count},page={page},scroll={scroll})={id};"),
            ListInput{result,..}=>format!("ListInput={result};"),GetScrollAndRow{scroll,row,..}=>format!("GetScrollAndRow({scroll},{row});"),RemoveArrows(i)=>format!("RemoveArrows({i});"),MailboxRemoveWindow(i)=>format!("MailboxRemoveWindow({i});"),DestroyList{id,save}=>format!("DestroyList({id},save_scroll={},save_row={});",u8::from(*save),u8::from(*save)),DestroyListBuffer=>"DestroyListBuffer;".into(),
            StringCopy(n)=>format!("StringCopy(length={n});"),StringLength(n)=>format!("StringLength={n};"),InternationalName=>"ConvertInternationalString(lang=1,identity_leaf);".into(),
            ExpandSelected(bytes)=>format!("ExpandPlaceholders(gText_WhatWouldYouLikeToDoWithPlayersMail,name={});",bytes.iter().map(|b|format!("{b:02x}")).collect::<String>()),
            FadeOut=>"FadeScreen(mode=1,delay=0);".into(),FadeIn=>"FadeInFromBlack;".into(),CleanupFieldWindows=>"CleanupFieldWindows;".into(),ReadMail{slot}=>format!("ReadMail(slot={slot},return=CB2_SetCbToReturnToMailbox,mode=1);"),LoadFrame=>"LoadStdWindowFrameGfx;".into(),
            SetMainCallback=>"SetMainCallback(CB2_ReturnToField);".into(),PartyCount(n)=>format!("PartyCount={n};"),PartyHandoff=>"ChooseMonToGiveMailFromMailbox;".into(),BagAdd{item,success}=>format!("AddBagItem({item},1)={};",u8::from(*success)),WeatherReady(b)=>format!("WeatherReady={};",u8::from(*b)),
            ScriptShutdown=>"ScriptSetup(ShutdownBedroomPC);".into(),ScriptEnable=>"ScriptContextEnable;".into(),
            MessageAck(t)=>format!("SERVICE.MESSAGE_ACK(next={});",t.name()),FadeAck=>"SERVICE.FADE_ACK;".into(),ReadComplete=>"SERVICE.READ_COMPLETE;".into(),FieldReloaded=>"SERVICE.FIELD_RELOADED;".into(),PartyCompleted(slot)=>format!("SERVICE.PARTY_COMPLETED_GIVE_CLEAR_PC_SOURCE(slot={slot});"),PartyCancelled=>"SERVICE.PARTY_CANCELLED;".into(),
        }
        }
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    pub enum Error {
        InactiveTask,
        NoMessage,
        NoReadHandoff,
        NoFieldCallback,
        PartyCountOutOfRange,
        InvalidMenu(i8),
        InvalidList,
        InvalidSelectedSlot,
        UnterminatedSender,
    }

    #[derive(Clone, Debug)]
    pub struct MailboxController {
        pub task: Task,
        pub active: bool,
        pub task_data: [i16; 16],
        pub manager: Manager,
        pub bank: NativeMailBank,
        pub string_var1: [u8; 256],
        pub message: Option<Text>,
        pub message_next: Option<Task>,
        pub read_return: Option<ReadReturn>,
        pub field_callback: Option<FieldCallback>,
        pub main_callback: Option<MainCallback>,
        pub fade_active: bool,
        pub leaves: Leaves,
        pub services: Services,
        pub requests: Vec<Request>,
        name_converter: fn(&[u8]) -> Result<Vec<u8>, Error>,
    }
    impl MailboxController {
        pub fn new(bank: NativeMailBank, not_in_room: bool) -> Self {
            let mut manager = Manager([0; 16]);
            manager.0[9] = u8::from(not_in_room);
            Self {
                task: Task::EnterMailbox,
                active: true,
                task_data: [0; 16],
                manager,
                bank,
                string_var1: [255; 256],
                message: None,
                message_next: None,
                read_return: None,
                field_callback: None,
                main_callback: None,
                fade_active: false,
                leaves: Leaves::default(),
                services: Services::default(),
                requests: Vec::new(),
                name_converter: |bytes| Ok(bytes.to_vec()),
            }
        }
        /// The original C oracle supplies an identity internationalization leaf.
        /// Production supplies ConvertInternationalString without changing tasks.
        pub fn set_name_converter(&mut self, convert: fn(&[u8]) -> Result<Vec<u8>, Error>) {
            self.name_converter = convert;
        }
        fn emit(&mut self, r: Request) {
            self.requests.push(r);
        }
        pub fn drain_trace(&mut self) -> String {
            std::mem::take(&mut self.requests)
                .iter()
                .map(Request::trace)
                .collect()
        }
        fn message(&mut self, text: Text, next: Task) {
            self.message = Some(text);
            self.message_next = Some(next);
            self.task = Task::MessagePending;
            self.emit(Request::Message {
                font: 2,
                text,
                next,
            });
        }
        fn destroy(&mut self) {
            self.active = false;
            self.emit(Request::DestroyTask);
        }
        fn create(&mut self, task: Task) {
            self.task_data = [0; 16];
            self.active = true;
            self.task = task;
            self.emit(Request::CreateTask(task));
        }
        fn fade_out(&mut self) {
            self.fade_active = true;
            self.emit(Request::FadeOut);
        }
        fn fade_in(&mut self) {
            self.fade_active = true;
            self.emit(Request::FadeIn);
        }
        fn mailbox_context(&mut self) {
            self.emit(Request::HelpSet(if self.manager.not_in_room() {
                30
            } else {
                34
            }));
        }
        fn init_buffers(&mut self) -> bool {
            self.emit(Request::InitBuffers {
                count: self.manager.count(),
                success: self.leaves.buffer_available,
            });
            self.leaves.buffer_available
        }
        fn selected(&self) -> Result<usize, Error> {
            let i = 6 + usize::from(self.manager.scroll()) + usize::from(self.manager.row());
            if i < 16 {
                Ok(i)
            } else {
                Err(Error::InvalidSelectedSlot)
            }
        }
        pub fn set_list_input(&mut self, input: ListInput) -> Result<(), Error> {
            let total = u16::from(self.manager.count()) + 1;
            let page = u16::from(self.manager.page());
            if page == 0
                || page > 8
                || input.scroll > total.saturating_sub(page)
                || input.row >= page
                || input.scroll + input.row >= total
                || !(input.result == -1
                    || input.result == -2
                    || (input.result >= 0
                        && input.result as u16 == input.scroll + input.row
                        && (input.result as u16) < total - 1))
            {
                return Err(Error::InvalidList);
            }
            self.leaves.list = input;
            Ok(())
        }
        pub fn tick(&mut self) -> Result<(), Error> {
            if !self.active {
                return Err(Error::InactiveTask);
            }
            self.call(self.task)
        }
        pub fn acknowledge_message(&mut self) -> Result<(), Error> {
            if !self.active || self.task != Task::MessagePending {
                return Err(Error::NoMessage);
            }
            let next = self.message_next.take().ok_or(Error::NoMessage)?;
            self.message = None;
            self.emit(Request::MessageAck(next));
            self.call(next)
        }
        pub fn acknowledge_fade(&mut self) {
            self.fade_active = false;
            self.emit(Request::FadeAck);
        }
        /// BedroomPC/PlayerPC change the room flag and preserve other manager RAM.
        pub fn open_pc(&mut self, not_in_room: bool) {
            self.manager.0[9] = u8::from(not_in_room);
            self.emit(Request::HelpBackup);
            self.create(Task::Dummy);
            self.message(Text::WhatToDo, Task::DrawTop);
        }
        pub fn set_page_variables(&mut self, task_count: i16, mail_count: u8) -> Result<(), Error> {
            if !(0..=10).contains(&task_count) || mail_count > 10 {
                return Err(Error::InvalidList);
            }
            self.task_data[2] = task_count;
            self.manager.set_count(mail_count);
            self.page_variables();
            Ok(())
        }
        fn page_variables(&mut self) {
            self.task_data[4] = if self.task_data[2] >= 8 {
                8
            } else {
                self.task_data[2] + 1
            };
            self.manager.set_page(if self.manager.count() >= 8 {
                8
            } else {
                self.manager.count() + 1
            });
        }
        pub fn complete_read(&mut self) -> Result<(), Error> {
            if self.read_return.is_none() {
                return Err(Error::NoReadHandoff);
            }
            self.emit(Request::ReadComplete);
            self.field_callback = Some(FieldCallback::ReadReturn);
            self.main_callback = Some(MainCallback::ReturnToField);
            self.emit(Request::SetMainCallback);
            Ok(())
        }
        pub fn party_outcome(&mut self, consume: bool) -> Result<(), Error> {
            if consume {
                let slot = self.selected()?;
                self.bank.0[slot].clear();
                self.emit(Request::PartyCompleted(slot as u8));
            } else {
                self.emit(Request::PartyCancelled)
            }
            Ok(())
        }
        pub fn return_from_party(&mut self) {
            self.field_callback = Some(FieldCallback::GiveReturn);
            self.main_callback = Some(MainCallback::ReturnToField);
            self.emit(Request::SetMainCallback);
        }
        pub fn field_loaded(&mut self, emit_reload_marker: bool) -> Result<(), Error> {
            let callback = self.field_callback.ok_or(Error::NoFieldCallback)?;
            if emit_reload_marker {
                self.emit(Request::FieldReloaded);
            }
            self.mailbox_context();
            match callback {
                FieldCallback::ReadReturn => {
                    self.emit(Request::LoadFrame);
                    self.create(Task::WaitWeather);
                    if self.init_buffers() {
                        self.call(Task::DrawList)?;
                    } else {
                        self.destroy();
                    }
                    self.fade_in();
                }
                FieldCallback::GiveReturn => {
                    self.create(Task::WaitWeather);
                    let old = self.manager.count();
                    self.manager.set_count(self.bank.count_pc());
                    self.bank.compact_pc();
                    if old != self.manager.count() {
                        self.adjust_scroll();
                    }
                    self.page_variables();
                    self.emit(Request::LoadFrame);
                    if self.init_buffers() {
                        self.call(Task::DrawList)?;
                    } else {
                        self.destroy();
                    }
                    self.fade_in();
                }
            }
            Ok(())
        }
        fn adjust_scroll(&mut self) {
            if u32::from(self.manager.count())
                < u32::from(self.manager.page()) + u32::from(self.manager.scroll())
                && self.manager.scroll() != 0
            {
                self.manager.set_scroll(self.manager.scroll() - 1);
            }
        }
        fn destroy_list(&mut self, save: bool) {
            if save {
                self.manager.set_scroll(self.leaves.list.scroll);
                self.manager.set_row(self.leaves.list.row);
            }
            self.emit(Request::DestroyList {
                id: self.task_data[11] as u8,
                save,
            });
        }
        fn clear_top_window(&mut self) {
            let window = self.task_data[10] as u8;
            self.emit(Request::WindowClear(window));
            self.emit(Request::TilemapClear(window));
            self.emit(Request::WindowRemove(window));
            self.emit(Request::BgCopy);
        }
        fn print_selected(&mut self) -> Result<(), Error> {
            let slot = self.selected()?;
            let sender = self.bank.0[slot].sender();
            let length = sender
                .iter()
                .position(|b| *b == 255)
                .ok_or(Error::UnterminatedSender)?;
            self.string_var1[..length].copy_from_slice(&sender[..length]);
            self.string_var1[length] = 255;
            self.emit(Request::StringCopy(length));
            self.emit(Request::StringLength(length));
            if length > 5 {
                let mut end = length;
                while end > 0 && self.string_var1[end - 1] == 0 {
                    end -= 1;
                    self.string_var1[end] = 255;
                }
            } else {
                let converted = (self.name_converter)(&self.string_var1[..=length])?;
                if converted.len() > self.string_var1.len() || converted.last() != Some(&255) {
                    return Err(Error::UnterminatedSender);
                }
                self.string_var1[..converted.len()].copy_from_slice(&converted);
                self.emit(Request::InternationalName);
            }
            let end = self.string_var1.iter().position(|b| *b == 255).unwrap();
            self.emit(Request::ExpandSelected(self.string_var1[..end].to_vec()));
            self.message(Text::Expanded, Task::DrawSubmenu);
            Ok(())
        }
        fn call(&mut self, task: Task) -> Result<(), Error> {
            use Task::*;
            match task {
                Dummy => self.emit(Request::TaskDummy),
                MessagePending => self.emit(Request::MessageWait),
                ItemStorage => self.emit(Request::ItemStorageHandoff),
                DrawTop => {
                    let s = self.services;
                    self.task_data[10] = i16::from(s.top_window);
                    self.emit(Request::WindowAdd {
                        height: 6,
                        result: s.top_window,
                    });
                    self.emit(Request::WindowBorder(s.top_window));
                    self.emit(Request::FontSpacing(s.font_spacing));
                    self.emit(Request::CursorDimension(s.cursor_dimension));
                    self.emit(Request::TopText {
                        window: s.top_window,
                        left: s.cursor_dimension,
                        spacing: s.font_spacing,
                    });
                    self.emit(Request::MenuInit {
                        window: s.top_window,
                        count: 3,
                    });
                    self.emit(Request::BgCopy);
                    self.task = TopInput;
                }
                TopInput => {
                    let choice = self.leaves.menu;
                    if !(-2..=2).contains(&choice) {
                        return Err(Error::InvalidMenu(choice));
                    }
                    self.emit(Request::TopInput(choice));
                    match choice {
                        -2 => {}
                        -1 => {
                            self.emit(Request::Sound(5));
                            self.clear_top_window();
                            self.task = TurnOff;
                        }
                        0..=2 => {
                            self.clear_top_window();
                            self.task = match choice {
                                0 => ItemStorage,
                                1 => EnterMailbox,
                                _ => TurnOff,
                            };
                        }
                        _ => unreachable!(),
                    }
                }
                ReturnTop => {
                    self.emit(Request::HelpRestore);
                    self.message(Text::WhatToDo, DrawTop);
                }
                EnterMailbox => {
                    self.manager.set_count(self.bank.count_pc());
                    if self.manager.count() == 0 {
                        self.message(Text::NoMail, ReturnTop);
                    } else {
                        self.manager.set_row(0);
                        self.manager.set_scroll(0);
                        self.bank.compact_pc();
                        self.page_variables();
                        self.mailbox_context();
                        if self.init_buffers() {
                            self.emit(Request::ClearDialog);
                            self.call(DrawList)?;
                            self.task = ListInput;
                        } else {
                            self.message(Text::NoMail, ReturnTop);
                        }
                    }
                }
                TurnOff => {
                    self.emit(if self.manager.not_in_room() {
                        Request::ScriptEnable
                    } else {
                        Request::ScriptShutdown
                    });
                    self.destroy();
                }
                SetPageVars => self.page_variables(),
                DrawList => {
                    let s = self.services;
                    self.emit(Request::GetAddWindow {
                        role: 0,
                        id: s.mailbox_windows[0],
                    });
                    self.emit(Request::MailboxTitleWidth(s.mailbox_title_width));
                    self.emit(Request::GetAddWindow {
                        role: 1,
                        id: s.mailbox_windows[1],
                    });
                    self.emit(Request::MailboxTitleText {
                        window: s.mailbox_windows[0],
                        x: ((80 - s.mailbox_title_width) / 2) as u8,
                    });
                    self.emit(Request::BgCopy);
                    self.task_data[11] = i16::from(s.list_task);
                    self.leaves.list.scroll = self.manager.scroll();
                    self.leaves.list.row = self.manager.row();
                    self.emit(Request::InitList {
                        count: self.manager.count(),
                        page: self.manager.page(),
                        scroll: self.manager.scroll(),
                        row: self.manager.row(),
                        id: s.list_task,
                    });
                    self.manager.set_arrows(s.arrows);
                    self.emit(Request::AddArrows {
                        count: self.manager.count(),
                        page: self.manager.page(),
                        scroll: self.manager.scroll(),
                        id: s.arrows,
                    });
                }
                ListInput => {
                    if !self.fade_active {
                        let input = self.leaves.list;
                        let id = self.task_data[11] as u8;
                        self.emit(Request::ListInput {
                            id,
                            result: input.result,
                        });
                        self.manager.set_scroll(input.scroll);
                        self.manager.set_row(input.row);
                        self.emit(Request::GetScrollAndRow {
                            id,
                            scroll: input.scroll,
                            row: input.row,
                        });
                        match input.result {
                            -1 => {}
                            -2 => {
                                self.emit(Request::Sound(5));
                                self.emit(Request::RemoveArrows(self.manager.arrows()));
                                self.call(DestroyListCancel)?;
                            }
                            _ => {
                                if input.result < 0
                                    || input.result >= i32::from(self.manager.count())
                                {
                                    return Err(Error::InvalidList);
                                }
                                self.emit(Request::Sound(5));
                                self.emit(Request::MailboxRemoveWindow(0));
                                self.emit(Request::MailboxRemoveWindow(1));
                                self.destroy_list(true);
                                self.emit(Request::BgCopy);
                                self.emit(Request::RemoveArrows(self.manager.arrows()));
                                self.task = PrintSelected;
                            }
                        }
                    }
                }
                PrintSelected => self.print_selected()?,
                DestroyListCancel => {
                    self.emit(Request::MailboxRemoveWindow(0));
                    self.emit(Request::MailboxRemoveWindow(1));
                    self.destroy_list(false);
                    self.emit(Request::BgCopy);
                    self.emit(Request::DestroyListBuffer);
                    self.call(ReturnTop)?;
                }
                DrawSubmenu => {
                    let s = self.services;
                    let window = s.mailbox_windows[2];
                    self.emit(Request::GetAddWindow {
                        role: 2,
                        id: window,
                    });
                    self.emit(Request::CursorDimension(s.cursor_dimension));
                    self.emit(Request::SubmenuText {
                        window,
                        left: s.cursor_dimension,
                    });
                    self.emit(Request::MenuInit { window, count: 4 });
                    self.emit(Request::BgCopy);
                    self.task = SubmenuInput;
                }
                SubmenuInput => {
                    let input = self.leaves.menu;
                    if !(-2..=3).contains(&input) {
                        return Err(Error::InvalidMenu(input));
                    }
                    self.emit(Request::SubmenuInput(input));
                    match input {
                        -1 => {
                            self.emit(Request::Sound(5));
                            self.call(ExitSubmenu)?;
                        }
                        -2 => {}
                        _ => {
                            self.emit(Request::Sound(5));
                            self.call(match input {
                                0 => Read,
                                1 => MoveWarning,
                                2 => Give,
                                3 => ExitSubmenu,
                                _ => unreachable!(),
                            })?;
                        }
                    }
                }
                Read => {
                    self.fade_out();
                    self.task = WaitReadFade;
                }
                WaitReadFade => {
                    if !self.fade_active {
                        self.emit(Request::DestroyListBuffer);
                        self.emit(Request::CleanupFieldWindows);
                        let slot = self.selected()?;
                        self.read_return = Some(ReadReturn::SetFieldCallback);
                        self.emit(Request::ReadMail { slot: slot as u8 });
                        self.destroy();
                    }
                }
                WaitWeather => {
                    self.emit(Request::WeatherReady(self.leaves.weather_ready));
                    if self.leaves.weather_ready {
                        self.task = ListInput;
                    }
                }
                MoveWarning => self.message(Text::LostWarning, DrawYesNo),
                DrawYesNo => {
                    self.emit(Request::YesNoDefault);
                    self.task = YesNoInput;
                }
                YesNoInput => {
                    let input = self.leaves.menu;
                    if !(-2..=1).contains(&input) {
                        return Err(Error::InvalidMenu(input));
                    }
                    self.emit(Request::YesNoInput(input));
                    match input {
                        -2 => {}
                        0 => self.call(TryBag)?,
                        -1 => {
                            self.emit(Request::Sound(5));
                            self.call(DeclineMove)?;
                        }
                        1 => self.call(DeclineMove)?,
                        _ => unreachable!(),
                    }
                }
                TryBag => {
                    let slot = self.selected()?;
                    self.emit(Request::BagAdd {
                        item: self.bank.0[slot].item(),
                        success: self.leaves.bag_available,
                    });
                    if !self.leaves.bag_available {
                        self.message(Text::BagFull, ExitSubmenu);
                    } else {
                        self.message(Text::Erased, ExitSubmenu);
                        self.bank.0[slot].clear();
                        self.bank.compact_pc();
                        self.manager.set_count(self.manager.count() - 1);
                        self.adjust_scroll();
                        self.page_variables();
                    }
                }
                DeclineMove => self.call(ExitSubmenu)?,
                Give => {
                    if self.leaves.party_count > 6 {
                        return Err(Error::PartyCountOutOfRange);
                    }
                    self.emit(Request::PartyCount(self.leaves.party_count));
                    if self.leaves.party_count == 0 {
                        self.call(NoParty)?;
                    } else {
                        self.fade_out();
                        self.task = WaitGiveFade;
                    }
                }
                WaitGiveFade => {
                    if !self.fade_active {
                        self.emit(Request::DestroyListBuffer);
                        self.emit(Request::CleanupFieldWindows);
                        self.emit(Request::PartyHandoff);
                        self.destroy();
                    }
                }
                NoParty => self.message(Text::NoPokemon, ExitSubmenu),
                RedrawList => {
                    self.emit(Request::ClearDialog);
                    self.call(DrawList)?;
                    self.emit(Request::BgCopy);
                    self.task = ListInput;
                }
                ExitSubmenu => {
                    self.emit(Request::MailboxRemoveWindow(2));
                    self.emit(Request::BgCopy);
                    self.task = RedrawList;
                }
            }
            Ok(())
        }
    }
}

use crate::mailbox_render::{self, MailboxGraphics};
use controller::{ListInput, MailboxController, Request, Services, Task};
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::InputState;
use firered_data::native_mail::NativeMailBank;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    Sound(u16),
    HelpBackup,
    HelpRestore,
    HelpContext(u8),
    Message { font: u8, bytes: Vec<u8> },
    ClearDialog,
    FadeOut,
    FadeIn,
    BankChanged,
    Read { slot: u8 },
    Give { slot: u8 },
    ReturnToField,
    ItemStorage,
    TurnOff { not_in_room: bool },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Facts {
    pub party_count: u8,
    pub fade_active: bool,
    pub weather_ready: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Active,
    Read,
    Give,
    Reloading,
    Returned,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MailboxError {
    Core(controller::Error),
    WrongOwner,
    PartyCountOutOfRange,
}
impl From<controller::Error> for MailboxError {
    fn from(value: controller::Error) -> Self {
        Self::Core(value)
    }
}

/// The field continues to own its video/fade/weather and asynchronous message
/// printer. This owner handles the original tasks and its native window layer.
pub(crate) struct Mailbox {
    core: MailboxController,
    graphics: MailboxGraphics,
    menu_cursor: u8,
    menu_count: u8,
    phase: Phase,
    effects: Vec<Effect>,
    callbacks: u64,
    vblanks: u64,
}
impl Mailbox {
    /// Task_PlayerPcMailbox after the caller selects MAILBOX. The first task
    /// callback performs count/compaction; construction does not advance it.
    pub(crate) fn new(bank: NativeMailBank, not_in_room: bool, frame_type: u8) -> Self {
        let mut core = MailboxController::new(bank, not_in_room);
        // Logical software window/task handles are adapter values. Width and
        // spacing are actual FONT_NORMAL values, not the C oracle's leaves.
        core.services = Services {
            top_window: 1,
            mailbox_windows: [1, 2, 1],
            list_task: 1,
            arrows: 2,
            cursor_dimension: 8,
            font_spacing: 1,
            mailbox_title_width: mailbox_render::normal_string_width(&mailbox_render::text_bytes(
                controller::Text::Mailbox,
            )),
        };
        core.set_name_converter(|name| {
            crate::mail_read_render::internationalize(name)
                .map_err(|_| controller::Error::UnterminatedSender)
        });
        Self {
            core,
            graphics: MailboxGraphics::new(frame_type),
            menu_cursor: 0,
            menu_count: 0,
            phase: Phase::Active,
            effects: Vec::new(),
            callbacks: 0,
            vblanks: 0,
        }
    }
    /// Whole BedroomPC/PlayerPC top owner, including its initial async message.
    pub(crate) fn new_pc(bank: NativeMailBank, not_in_room: bool, frame_type: u8) -> Self {
        let mut owner = Self::new(bank, not_in_room, frame_type);
        owner.core.open_pc(not_in_room);
        owner.finish_requests();
        owner
    }
    /// Original global manager RAM survives PC task recreation. Callers that
    /// already own it can preserve every filler byte and unrelated item field.
    pub(crate) fn with_manager(
        bank: NativeMailBank,
        manager: controller::Manager,
        frame_type: u8,
    ) -> Self {
        let mut owner = Self::new(bank, manager.not_in_room(), frame_type);
        owner.core.manager = manager;
        owner
    }
    /// Reopen the top PC owner with the original persistent manager bytes.
    pub(crate) fn new_pc_with_manager(
        bank: NativeMailBank,
        manager: controller::Manager,
        frame_type: u8,
    ) -> Self {
        let mut owner = Self::with_manager(bank, manager, frame_type);
        owner.core.open_pc(manager.not_in_room());
        owner.finish_requests();
        owner
    }
    /// The legacy item storage owner has returned. Task_ReturnToTopMenu runs
    /// on the next field callback, preserving the original task boundary.
    pub(crate) fn return_from_item_storage(&mut self) -> Result<(), MailboxError> {
        if self.phase != Phase::Returned || self.core.task != Task::ItemStorage {
            return Err(MailboxError::WrongOwner);
        }
        self.phase = Phase::Active;
        self.core.task = Task::ReturnTop;
        Ok(())
    }
    pub(crate) fn callback(
        &mut self,
        input: &InputState,
        repeated: u16,
        facts: Facts,
        mut try_add_bag_item: impl FnMut(u16) -> bool,
    ) -> Result<(), MailboxError> {
        self.callback_channels(input.pressed_mask(), repeated, facts, &mut try_add_bag_item)
    }
    fn callback_channels(
        &mut self,
        new: u16,
        repeated: u16,
        facts: Facts,
        try_add_bag_item: &mut impl FnMut(u16) -> bool,
    ) -> Result<(), MailboxError> {
        if self.phase != Phase::Active || !self.core.active {
            return Err(MailboxError::WrongOwner);
        }
        if facts.party_count > 6 {
            return Err(MailboxError::PartyCountOutOfRange);
        }
        self.callbacks += 1;
        self.core.fade_active = facts.fade_active;
        self.core.leaves.party_count = facts.party_count;
        self.core.leaves.weather_ready = facts.weather_ready;
        match self.core.task {
            Task::TopInput | Task::SubmenuInput | Task::YesNoInput => {
                let kind = match self.core.task {
                    Task::TopInput => MenuKind::Top,
                    Task::SubmenuInput => MenuKind::Submenu,
                    _ => MenuKind::YesNo,
                };
                let answer =
                    menu_input(kind, &mut self.menu_cursor, self.menu_count, new, repeated);
                self.core.leaves.menu = answer.result;
                for _ in 0..answer.sounds {
                    self.effects.push(Effect::Sound(5));
                }
                self.graphics.set_menu_cursor(self.menu_cursor);
                if self.core.task == Task::YesNoInput && answer.result == 0 {
                    let slot = self.selected_slot()?;
                    self.core.leaves.bag_available =
                        try_add_bag_item(self.core.bank.0[slot as usize].item());
                }
            }
            Task::ListInput if !facts.fade_active => {
                let mut list = ListPosition {
                    scroll: self.core.manager.scroll(),
                    row: self.core.manager.row(),
                };
                let answer = list_input(self.core.manager.count(), &mut list, new, repeated);
                if answer.changed {
                    self.effects.push(Effect::Sound(5));
                    self.graphics
                        .update_list(list.scroll, list.row, &self.core.bank);
                }
                self.core.set_list_input(ListInput {
                    result: answer.result,
                    scroll: list.scroll,
                    row: list.row,
                })?;
            }
            Task::TryBag => {
                let slot = self.selected_slot()?;
                self.core.leaves.bag_available =
                    try_add_bag_item(self.core.bank.0[slot as usize].item());
            }
            _ => {}
        }
        let previous_bank = self.core.bank.clone();
        self.core.tick()?;
        self.finish_requests();
        if previous_bank != self.core.bank {
            self.effects.push(Effect::BankChanged);
        }
        Ok(())
    }
    /// Call only when the actual field message printer completes and invokes
    /// its saved callback. No input or elapsed-frame shortcut acknowledges it.
    pub(crate) fn acknowledge_message(&mut self) -> Result<(), MailboxError> {
        if self.phase != Phase::Active {
            return Err(MailboxError::WrongOwner);
        }
        self.core.acknowledge_message()?;
        self.finish_requests();
        Ok(())
    }
    /// The read owner's saved callback, after that owner's teardown callback.
    pub(crate) fn complete_read(&mut self) -> Result<(), MailboxError> {
        if self.phase != Phase::Read {
            return Err(MailboxError::WrongOwner);
        }
        self.core.complete_read()?;
        self.phase = Phase::Reloading;
        self.finish_requests();
        Ok(())
    }
    /// Party owns the atomic native GiveMailToMon2 allocation/copy and PC-source
    /// clearing. Supply its real resulting bank, including cancel unchanged.
    pub(crate) fn return_from_party(&mut self, bank: NativeMailBank) -> Result<(), MailboxError> {
        if self.phase != Phase::Give {
            return Err(MailboxError::WrongOwner);
        }
        let changed = self.core.bank != bank;
        self.core.bank = bank;
        self.core.return_from_party();
        self.phase = Phase::Reloading;
        self.finish_requests();
        if changed {
            self.effects.push(Effect::BankChanged);
        }
        Ok(())
    }
    /// CB2_ReturnToField's real field-load completion, not merely a Mail/Party
    /// return. Original GiveReturn recounts/compacts before rebuilding the list.
    pub(crate) fn field_loaded(&mut self) -> Result<(), MailboxError> {
        if self.phase != Phase::Reloading {
            return Err(MailboxError::WrongOwner);
        }
        let before = self.core.bank.clone();
        self.core.field_loaded(true)?;
        self.phase = Phase::Active;
        self.finish_requests();
        if before != self.core.bank {
            self.effects.push(Effect::BankChanged);
        }
        Ok(())
    }
    fn selected_slot(&self) -> Result<u8, MailboxError> {
        let selected = 6 + self.core.manager.scroll() + self.core.manager.row();
        if selected >= 16 {
            return Err(MailboxError::Core(controller::Error::InvalidSelectedSlot));
        }
        Ok(selected as u8)
    }
    fn finish_requests(&mut self) {
        for request in std::mem::take(&mut self.core.requests) {
            self.graphics.apply(&request, &self.core.bank);
            match request {
                Request::Sound(id) => self.effects.push(Effect::Sound(id)),
                Request::HelpBackup => self.effects.push(Effect::HelpBackup),
                Request::HelpRestore => self.effects.push(Effect::HelpRestore),
                Request::HelpSet(id) => self.effects.push(Effect::HelpContext(id)),
                Request::ClearDialog => self.effects.push(Effect::ClearDialog),
                Request::Message { font, text, .. } => {
                    let bytes = if text == controller::Text::Expanded {
                        let end = self
                            .core
                            .string_var1
                            .iter()
                            .position(|b| *b == 255)
                            .unwrap();
                        mailbox_render::expanded_selected(&self.core.string_var1[..=end])
                    } else {
                        mailbox_render::text_bytes(text)
                    };
                    self.effects.push(Effect::Message { font, bytes });
                }
                Request::MenuInit { count, .. } => {
                    self.menu_count = count;
                    self.menu_cursor = 0;
                    self.graphics.set_menu_cursor(0);
                }
                Request::YesNoDefault => {
                    self.menu_count = 2;
                    self.menu_cursor = 0;
                    self.graphics.set_menu_cursor(0);
                }
                Request::FadeOut => self.effects.push(Effect::FadeOut),
                Request::FadeIn => self.effects.push(Effect::FadeIn),
                Request::ReadMail { slot } => {
                    self.phase = Phase::Read;
                    self.effects.push(Effect::Read { slot });
                }
                Request::PartyHandoff => {
                    self.phase = Phase::Give;
                    if let Ok(slot) = self.selected_slot() {
                        self.effects.push(Effect::Give { slot });
                    }
                }
                Request::SetMainCallback => self.effects.push(Effect::ReturnToField),
                Request::ItemStorageHandoff => {
                    self.phase = Phase::Returned;
                    self.effects.push(Effect::ItemStorage);
                }
                Request::ScriptShutdown | Request::ScriptEnable => {
                    self.phase = Phase::Returned;
                    self.effects.push(Effect::TurnOff {
                        not_in_room: self.core.manager.not_in_room(),
                    });
                }
                _ => {}
            }
        }
    }
    pub(crate) fn vblank(&mut self) {
        self.vblanks += 1;
        self.graphics.vblank();
    }
    /// The host's AnimateSprites phase, once after its task/message callbacks.
    /// VBlank publishes that pose without advancing sprite animation again.
    pub(crate) fn animate(&mut self) {
        self.graphics.animate();
    }
    pub(crate) fn draw(&self, framebuffer: &mut FrameBuffer) {
        self.graphics.draw(framebuffer);
    }
    pub(crate) fn bank(&self) -> &NativeMailBank {
        &self.core.bank
    }
    pub(crate) fn manager(&self) -> controller::Manager {
        self.core.manager
    }
    pub(crate) fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }
    pub(crate) fn debug_snapshot(&self) -> serde_json::Value {
        serde_json::json!({
            "task":self.core.task.name(),"active":self.core.active,"phase":format!("{:?}",self.phase),
            "manager":self.core.manager.0.to_vec(),"scroll":self.core.manager.scroll(),"row":self.core.manager.row(),
            "count":self.core.manager.count(),"page":self.core.manager.page(),"menu_cursor":self.menu_cursor,
            "message":self.core.message.map(controller::Text::name),"callbacks":self.callbacks,"vblanks":self.vblanks,
            "graphics":self.graphics.debug_snapshot(),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuKind {
    Top,
    Submenu,
    YesNo,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MenuAnswer {
    result: i8,
    sounds: u8,
}
fn menu_input(kind: MenuKind, cursor: &mut u8, count: u8, new: u16, repeated: u16) -> MenuAnswer {
    debug_assert!(count > 0 && *cursor < count);
    if new & 1 != 0 {
        return MenuAnswer {
            result: *cursor as i8,
            sounds: 1,
        };
    }
    if new & 2 != 0 {
        return MenuAnswer {
            result: -1,
            sounds: 0,
        };
    }
    let direction = if kind == MenuKind::Submenu {
        match repeated & 0xf0 {
            0x40 => -1,
            0x80 => 1,
            _ => 0,
        }
    } else if new & 0x40 != 0 {
        -1
    } else if new & 0x80 != 0 {
        1
    } else {
        0
    };
    if direction == 0 {
        return MenuAnswer {
            result: -2,
            sounds: 0,
        };
    }
    let old = *cursor;
    if kind == MenuKind::Submenu {
        *cursor = ((*cursor as i16 + direction + i16::from(count)) % i16::from(count)) as u8;
    } else {
        *cursor = (*cursor as i16 + direction).clamp(0, i16::from(count - 1)) as u8;
    }
    MenuAnswer {
        result: -2,
        sounds: u8::from(kind == MenuKind::Submenu || old != *cursor),
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ListPosition {
    scroll: u16,
    row: u16,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ListAnswer {
    result: i32,
    changed: bool,
}
fn list_input(count: u8, position: &mut ListPosition, new: u16, repeated: u16) -> ListAnswer {
    let total = u16::from(count) + 1;
    let page = total.min(8);
    debug_assert!(count <= 10 && position.scroll <= total - page && position.row < page);
    if new & 1 != 0 {
        let index = position.scroll + position.row;
        return ListAnswer {
            result: if index == u16::from(count) {
                -2
            } else {
                i32::from(index)
            },
            changed: false,
        };
    }
    if new & 2 != 0 {
        return ListAnswer {
            result: -2,
            changed: false,
        };
    }
    let old = *position;
    if repeated & 0x40 != 0 {
        let target = if page == 1 {
            0
        } else {
            page - (page / 2 + page % 2) - 1
        };
        if position.scroll == 0 {
            position.row = position.row.saturating_sub(1);
        } else if position.row > target {
            position.row -= 1;
        } else {
            position.row = target;
            position.scroll -= 1;
        }
    } else if repeated & 0x80 != 0 {
        let target = if page == 1 { 0 } else { page / 2 + page % 2 };
        if position.scroll == total - page {
            position.row = (position.row + 1).min(page - 1);
        } else if position.row < target {
            position.row += 1;
        } else {
            position.row = target;
            position.scroll += 1;
        }
    }
    ListAnswer {
        result: -1,
        changed: *position != old,
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/mailbox_original_replay.rs"]
mod original_replay;

#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/mailbox_input_original.rs"]
mod input_original;
#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/mailbox_runtime.rs"]
mod runtime_tests;
