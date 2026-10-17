//! Replay the frozen original-C owner protocol against the actual editor input
//! and production owner/command module. Included as a child of easy_chat.rs.
//! Test services reproduce only the explicitly controlled C leaves, not output
//! decisions. Expected state and ordered events come from the original C file.
use super::*;
use super::owner::{Allocation, Command, Effect, Error, Owner, Query, Services, Task, WidthText};
use serde_json::Value;

const TRACE:&str=concat!(env!("CARGO_MANIFEST_DIR"),"/../../../assets/recreation-mailbox/oracle/easy-chat-owner-original-001/run-1.jsonl");

fn array(row:&Value,key:&str)->[i32;47] {
    row[key].as_array().unwrap().iter().map(|v|v.as_i64().unwrap() as i32).collect::<Vec<_>>().try_into().unwrap()
}
fn number(row:&Value,key:&str)->i32 {row[key].as_i64().unwrap() as i32}
fn template(t:i32)->Template {match t {0=>Template::Profile,1=>Template::BattleStart,2=>Template::BattleWon,3=>Template::BattleLost,4=>Template::Mail,5=>Template::MailNoConfirm,6=>Template::BardSong,7=>Template::Interview,9=>Template::TrendyPhrase,14=>Template::Questionnaire,_=>panic!("type {t}")}}
fn stage(t:i32)->Stage {match t {0=>Stage::Field,1=>Stage::Footer,2=>Stage::Group,3=>Stage::Word,_=>Stage::Field}}

struct Replay {
    chat:EasyChat,
    snap:[i32;47],
    events:String,
    new:u16,
    repeat:u16,
    busy:u8,
    width:i32,
    scroll_row:i32,
    link:bool,
    success:[bool;3],
    dma_queries:Option<u8>,
    muted:bool,
    graphics_exist:bool,
    allocated_graphics:bool,
}
impl Replay {
    fn new(row:&Value)->Self {
        let snap=array(row,"before");
        let original=std::array::from_fn(|i|snap[28+i] as u16);
        let mut chat=EasyChat::new(&[],true,true).with_template(template(snap[1])).with_native_words(&original);
        chat.seen=(1..=386).collect();
        chat.groups=ec::WordDb::shared().display_groups(snap[14]!=8,snap[14]!=8,snap[14]!=8);
        static INITIAL_WORDS:std::sync::OnceLock<Vec<u16>>=std::sync::OnceLock::new();
        static UNLOCKED_WORDS:std::sync::OnceLock<Vec<u16>>=std::sync::OnceLock::new();
        let cache=if snap[14]==8 {&INITIAL_WORDS}else{&UNLOCKED_WORDS};
        chat.word_ids=cache.get_or_init(||ec::WordDb::shared().alphabetical_words(1,&chat.groups,|_|true)).clone();
        chat.words=chat.word_ids.iter().map(|id|ec::WordDb::shared().word(*id).unwrap().to_owned()).collect();
        chat.fields=std::array::from_fn(|i|snap[19+i] as u16);
        chat.stage=stage(snap[6]);chat.state_backup=stage(snap[9]);
        chat.main_col=snap[7];chat.main_row=snap[8];chat.alpha_mode=snap[10]!=0;
        chat.group_col=snap[11];chat.group_row=snap[12];chat.group_rows_above=snap[13] as usize;
        chat.word_col=snap[15];chat.word_row=snap[16];chat.word_rows_above=snap[17] as usize;
        chat.yes_no=match snap[6] {4=>Some((Dialog::Cancel,snap[43]==0)),5=>Some((Dialog::DeleteAll,snap[43]==0)),6=>Some((Dialog::Confirm,snap[43]==0)),_=>None};
        let muted=false;
        chat.yesno_apress_muted=muted;
        Self {chat,snap,events:String::new(),new:number(row,"new") as u16,repeat:number(row,"repeat") as u16,
            busy:number(row,"busy") as u8,width:number(row,"width_leaf"),scroll_row:if row["kind"]=="interface_command" {8}else{0},link:number(row,"link_active")!=0,
            success:std::array::from_fn(|i|row["allocation_success"][i].as_i64().unwrap()!=0),
            dma_queries:None,muted,graphics_exist:snap[39]>=0,allocated_graphics:false}
    }
    fn sync_input(&mut self,previous_dialog:Option<(Dialog,bool)>,action:u16) {
        self.snap[6]=self.chat.native_state() as i32;
        self.snap[7]=self.chat.main_col;self.snap[8]=self.chat.main_row;
        self.snap[9]=match self.chat.state_backup {Stage::Field=>0,Stage::Footer=>1,Stage::Group=>2,Stage::Word=>3};
        self.snap[10]=i32::from(self.chat.alpha_mode);self.snap[11]=self.chat.group_col;self.snap[12]=self.chat.group_row;
        self.snap[13]=self.chat.group_rows_above as i32;self.snap[14]=self.chat.groups.len().div_ceil(2) as i32;
        self.snap[15]=self.chat.word_col;self.snap[16]=self.chat.word_row;self.snap[17]=self.chat.word_rows_above as i32;
        self.snap[18]=self.chat.word_ids.len().saturating_sub(1).div_euclid(2) as i32;
        for i in 0..9 {self.snap[19+i]=i32::from(self.chat.fields[i]);self.snap[28+i]=i32::from(self.chat.committed_fields[i]);}
        if action==23&&previous_dialog.is_some() {self.snap[42]=i32::from(self.chat.wrote);}
    }
    fn input(&mut self)->u16 {
        let dialog=self.chat.yes_no;let old_cursor=self.snap[43];
        let action=self.chat.native_action(self.new,self.repeat);
        let sounds=self.chat.take_sounds();
        if dialog.is_some() {
            if self.chat.yesno_destroy {
                for sound in &sounds {self.events.push_str(&format!("SE:{sound};"));}
                self.events.push_str("ClearYesNo:7,1;RemoveWindow:7;");self.snap[44]=1;
            } else if self.chat.yesno_redraw {
                let new_cursor=i32::from(!self.chat.yes_no.unwrap().1);
                self.events.push_str(&format!("MenuCursor:{old_cursor},{new_cursor};"));
                for sound in &sounds {self.events.push_str(&format!("SE:{sound};"));}
                self.snap[43]=new_cursor;
            } else {assert!(sounds.is_empty(),"unexpected menu sounds {sounds:?}");}
        } else {assert!(sounds.is_empty(),"unexpected native input sounds {sounds:?}");}
        self.sync_input(dialog,action);action
    }
    fn owner(&mut self)->Owner {
        let mut owner=Owner::new(self.snap[1] as u8);
        let saved=self.snap;owner.enter(self);self.snap=saved;self.events.clear();
        owner.task=if self.snap[38]==1 {Task::Init}else{Task::Run};owner.state=self.snap[37] as u8;
        owner.command=Command{id:self.snap[40] as u16,state:self.snap[39] as u8};owner.vblank_enabled=self.snap[46]!=0;
        owner
    }
    fn sync_owner(&mut self,owner:&Owner) {
        self.snap[37]=i32::from(owner.state);self.snap[38]=if owner.task==Task::Init {1}else{2};
        if self.graphics_exist {self.snap[39]=i32::from(owner.command.state);self.snap[40]=i32::from(owner.command.id);}
    }
    fn allocate_screen(&mut self) {
        let original=std::array::from_fn(|i|self.snap[28+i] as u16);
        self.chat=EasyChat::new(&[],true,true).with_template(template(self.snap[1])).with_native_words(&original);
        self.chat.seen=(1..=386).collect();
        self.chat.groups=ec::WordDb::shared().display_groups(true,true,true);
        let (native_type,index,rows,_)=self.chat.template.info();
        self.snap[0]=1;self.snap[1]=i32::from(native_type);self.snap[2]=index as i32;self.snap[3]=2;
        self.snap[4]=rows as i32;self.snap[5]=self.chat.count as i32;self.snap[6]=0;self.snap[7]=0;self.snap[8]=0;self.snap[9]=165;self.snap[10]=0;
        self.snap[11]=-91;self.snap[12]=-91;self.snap[13]=165;self.snap[14]=self.chat.groups.len().div_ceil(2) as i32;
        self.snap[15]=-91;self.snap[16]=-91;self.snap[17]=165;self.snap[18]=165;
        for i in 0..9 {self.snap[19+i]=if i<self.chat.count {i32::from(original[i])}else{0xa5a5};self.chat.fields[i]=self.snap[19+i] as u16;}
        self.events.push_str(&format!("Copy16:{};",self.chat.count*2));
    }
}
impl Services for Replay {
    fn effect(&mut self,e:Effect) {
        use Effect::*;
        let text=match e {
            ResetTasks=>"ResetTasks;".into(),CreateTaskInit=>"CreateTask:Init,0;".into(),
            SetWordTaskArg(i)=>format!("SetArg:{i};"),GetWordTaskArg(i)=>format!("GetArg:{i};"),
            SetMainCallbackEasyChat=>{self.snap[45]=1;"Main:EasyChat;".into()},
            SetMainCallbackCaller=>{self.snap[45]=2;"Main:Caller;".into()},
            SetVBlankCallback(b)=>{self.snap[46]=i32::from(b);format!("VBlank:{};",if b {"VBlank"}else{"None"})},
            ResetPaletteFade=>{self.snap[41]=0;"ResetPaletteFade;".into()},
            BlendPalettes{mask,coefficient,color}=>format!("Blend:{mask},{coefficient},{color};"),
            BeginNormalPaletteFade{mask,delay,start,end,color}=>{self.snap[41]=1;format!("BeginFade:{mask},{delay},{start},{end},{color};")},
            PlaySE(id)=>format!("SE:{id};"),SetTrainerCardProfileFlag=>"FlagSet:2093;".into(),
            CompareProfileResponseWithPassphrase=>"CompareProfileResponse;".into(),
            CompareQuestionnaireResponseWithPassphrase=>"CompareQuestionnaireResponse;".into(),
            DestroyEasyChatSelectionData=>"FreeSelection;".into(),EasyChatFreeResources=>if self.snap[0]!=0 {"Free:Screen;".into()}else{String::new()},
            DestroyEasyChatGraphicsResources=>if self.graphics_exist {"Free:Graphics;".into()}else{String::new()},
            FreeAllWindowBuffers=>"FreeWindows;".into(),
            PrintECFields=>format!("PrintFields:{};",self.snap[19..19+self.chat.count].iter().map(|v|format!("{v:04x}")).collect::<Vec<_>>().join(",")),
            SetSelectDestFieldCursorSpritePosAndResetAnim(x,y)=>format!("FieldCursor:{x},{y};"),
            PrintECInterfaceTextById(id)=>format!("PrintInterface:{id};"),
            CreateYesNoMenuWithInitialCursorPos(pos)=>{self.snap[43]=i32::from(pos);self.muted=false;self.chat.yesno_apress_muted=false;format!("CreateYesNo:{pos};")},
            ShowBg(bg)=>format!("ShowBg:{bg};"),HideBg(bg)=>format!("HideBg:{bg};"),
            SetRegWin0Coords(x,y,w,h)=>format!("Win0:{x},{y},{w},{h};"),
            PrintECGroupOrAlphaMenu=>format!("PrintGroupOrAlpha:{};",self.snap[10]),
            StartWin2FrameAnim(id)=>format!("StartFrame:{id};"),
            UpdateVerticalScrollArrowSpriteXPos(direction)=>format!("ArrowX:{direction};"),
            PrintECMenuById(id)=>format!("PrintMenu:{id};"),MoveCursor=>"EC_MoveCursor;".into(),
            ScheduleBg2VerticalScroll(direction,speed)=>format!("ScheduleScroll:{direction},{speed};"),
            ResetBgsAndClearDma3BusyFlags(bg)=>format!("ResetBg:{bg};"),InitBgsFromTemplates=>"InitBg:0,4;".into(),
            SetBgTilemapBuffer(bg)=>format!("SetTilemap:{bg};"),ClearOamMemory=>"OamFill:0,1024;".into(),
            LoadBgGfx(bg)=>format!("LoadBgGfx:{bg},0,0,0;"),CopyToBgTilemapBuffer(bg)=>format!("CopyToTilemap:{bg},0,0;"),
            CopyBgTilemapBufferToVram(bg)=>format!("CopyTilemap:{bg};"),
            DrawECFrameInTilemapBuffer=>format!("DrawFrame:{};",self.chat.template.info().3),
            SetGpuReg(reg,value)=>format!("GpuReg:{reg},{value};"),
            other=>format!("{other:?};"),
        };
        self.events.push_str(&text);
    }
    fn query(&mut self,q:Query)->i32 {
        use Query::*;
        match q {
            IsUpdateLinkStateCBActive=>{self.events.push_str(&format!("LinkActive:{};",u8::from(self.link)));i32::from(self.link)},
            InitEasyChatSelection=>{self.events.push_str(&format!("InitSelection:{};",u8::from(self.success[0])));i32::from(self.success[0])},
            EasyChatAllocateResources=>{
                self.events.push_str(&format!("AllocScreen:56,{};",u8::from(self.success[1])));
                if self.success[1] {self.allocate_screen();}else{self.snap[0]=0;for v in &mut self.snap[1..28] {*v=-1;}}
                i32::from(self.success[1])
            },
            InitEasyChatGraphicsWork=>{
                self.events.push_str(&format!("AllocGraphics:4904,{};",u8::from(self.success[2])));
                self.graphics_exist=self.success[2];self.allocated_graphics=self.success[2];
                if !self.graphics_exist {self.snap[39]=-1;self.snap[40]=-1;}
                i32::from(self.success[2])
            },
            IsDma3ManagerBusyWithBgCopy=>{
                let result=if let Some(n)=self.dma_queries.as_mut() {let b=*n!=0;*n=n.saturating_sub(1);b}else{self.busy&1!=0};
                self.events.push_str(&format!("DmaBusy:{};",u8::from(result)));i32::from(result)
            },
            AnimateFrameResize|AnimateBg2VerticalScroll|AnimateSeletGroupModeAndHelpSpriteEnter|RunModeIconHidingAnimation|ModeIconsSpriteAnimIsEnded=>{
                let (name,bit)=match q {AnimateFrameResize=>("FrameBusy",1),AnimateBg2VerticalScroll=>("ScrollBusy",2),AnimateSeletGroupModeAndHelpSpriteEnter=>("HelpEnterBusy",3),RunModeIconHidingAnimation=>("HelpHideBusy",4),_=>("IconBusy",5)};
                let v=i32::from((self.busy>>bit)&1);self.events.push_str(&format!("{name}:{v};"));v
            },
            PaletteFadeActive=>self.snap[41],MainCursorColumn=>self.snap[7],MainCursorRow=>self.snap[8],NumColumns=>self.snap[3],
            PhraseFrameLeft=>self.chat.template.frame().0,PhraseFrameTop=>self.chat.template.frame().1,
            Word(i)=>self.snap[19+i],
            Copy1StringWidth(text)=>{
                let raw=match text {WidthText::Underscore=>&[0xf9,9,255][..],WidthText::Word(id)=>native::copy_word(id)};
                self.events.push_str(&format!("Width:1,0,{},{};",self.width,raw.iter().take_while(|&&b|b!=255).map(|v|format!("{v:02x}")).collect::<String>()));self.width
            },
            GetECSelectWordRowsAbove=>self.snap[17],
            GetBg2ScrollRow=>{
                // The original matrix seeds8 only for isolated commands;
                // reset_owner leaves the callback cases' scroll row zero.
                let row=self.scroll_row;
                self.events.push_str(&format!("GetScrollRow:{row};"));row
            },
        }
    }
    fn handle_joypad(&mut self)->u16 {self.input()}
}

#[test]
fn actual_editor_and_owner_replay_all_original_c_control_rows() {
    let trace=std::fs::read_to_string(TRACE).expect("frozen original-C trace");
    let mut counts=std::collections::BTreeMap::<String,usize>::new();
    let mut continuation:Option<Replay>=None;
    for line in trace.lines() {
        let row:Value=serde_json::from_str(line).unwrap();let kind=row["kind"].as_str().unwrap();
        if kind=="schema" {continue;}
        *counts.entry(kind.into()).or_default()+=1;
        if kind=="template" {
            let t=template(number(&row,"type"));let info=t.info();
            assert_eq!(info.0 as i32,number(&row,"type"));assert_eq!(info.1 as i32,number(&row,"template"));
            assert_eq!(t.frame(),(row["dimensions"][0].as_i64().unwrap() as i32,row["dimensions"][1].as_i64().unwrap() as i32,row["dimensions"][2].as_i64().unwrap() as i32,row["dimensions"][3].as_i64().unwrap() as i32));
            assert_eq!((info.2*2).min(9) as i32,number(&row,"words"));
            let expected_text=|name:&Value| {let name=name.as_str().unwrap();if name=="NULL" {None}else{Some(native_text(name))}};
            let chat=EasyChat::new(&[],false,false).with_template(t);
            assert_eq!(t.texts()[0],expected_text(&row["title"]),"title type{}",row["type"]);
            for (key,id) in [("instructions",0),("confirm",3),("cancel",2)] {
                assert_eq!(chat.interface_text(id),[expected_text(&row[key][0]),expected_text(&row[key][1])],"{key} type{}",row["type"]);
            }
            continue;
        }
        let mut service=Replay::new(&row);
        if kind=="yesno_input" {
            service.muted=((counts[kind]-1)/256)%2!=0;
            service.chat.yesno_apress_muted=service.muted;
        }
        // The C non-link entry's DMA service returns busy only a bounded number
        // of calls. Real queued-DMA services instead use should_yield_init.
        if kind=="init_callback" {
            if let Some(previous)=continuation.as_ref() {service.dma_queries=previous.dma_queries;}
        }
        let mut owner=service.owner();let mut result=0;
        match kind {
            "field_input"|"field_repeat_only"|"footer_input"|"yesno_input"=>result=service.input() as i32,
            "interface_command"|"field_cursor_width_leaf"=>result=i32::from(owner.command.run(&mut service)),
            "graphics_load"=>result=i32::from(owner.command.load_graphics(&mut service)),
            "init_internal_isolated"=>result=match owner.init_step(&mut service) {Ok(v)=>i32::from(v),Err(Error::AllocationFailed(_))=>1,other=>panic!("{other:?}")},
            "entry"=>{owner.enter(&mut service);result=number(&row,"result");service.dma_queries=Some(result as u8);},
            "init_callback"|"run_input_callback"|"run_busy_callback"|"palette_boundary_callback"=>{owner.tick(&mut service).unwrap();},
            "vblank_callback"=>owner.vblank(&mut service),
            _=>panic!("unexpected kind {kind}"),
        }
        service.sync_owner(&owner);
        let expected=array(&row,"after");
        // These source fields are allocator-uninitialized, never command
        // inputs before Setup. Rust initializes the unused command ID safely.
        for column in 0..47 {
            if column==40&&service.allocated_graphics {continue;}
            assert_eq!(service.snap[column],expected[column],"row{} {kind} column{column} actual{:?} expected{:?}",row["row"],service.snap,expected);
        }
        if !matches!(kind,"init_callback"|"run_input_callback"|"run_busy_callback"|"palette_boundary_callback"|"vblank_callback") {
            assert_eq!(result,number(&row,"result"),"result row{} {kind}",row["row"]);
        }
        assert_eq!(service.events,row["events"].as_str().unwrap(),"events row{} {kind}",row["row"]);
        if kind=="entry"||kind=="init_callback" {continuation=Some(service);}
    }
    assert_eq!(counts.values().sum::<usize>(),118554);
    assert_eq!(counts["interface_command"],41216);assert_eq!(counts["yesno_input"],49152);
    assert_eq!(counts["run_input_callback"],4256);assert_eq!(counts["run_busy_callback"],2576);
}

#[test]
fn queued_init_can_yield_without_fabricating_dma_completion() {
    struct Pending { events:Vec<Effect>, busy:bool }
    impl Services for Pending {
        fn effect(&mut self,e:Effect) {self.events.push(e);}
        fn query(&mut self,q:Query)->i32 {match q {Query::IsUpdateLinkStateCBActive=>0,Query::IsDma3ManagerBusyWithBgCopy=>i32::from(self.busy),_=>1}}
        fn handle_joypad(&mut self)->u16 {panic!("initialization must not poll input")}
        fn should_yield_init(&mut self)->bool {self.busy}
    }
    let mut s=Pending{events:Vec::new(),busy:true};let mut owner=Owner::new(4);owner.enter(&mut s);
    for _ in 0..9 {assert_eq!(owner.tick(&mut s),Ok(true));}
    assert_eq!(owner.task,Task::Init);assert_eq!(owner.state,4);assert_eq!(owner.command.state,5);
    s.busy=false;assert_eq!(owner.tick(&mut s),Ok(true));assert_eq!(owner.task,Task::Run);assert_eq!(owner.state,0);
    assert!(!s.events.iter().any(|e|matches!(e,Effect::BeginNormalPaletteFade{..})));
    owner.tick(&mut s).unwrap();assert_eq!(owner.state,1);
}

#[test]
fn allocation_failure_returns_once_without_running_freed_continuation() {
    struct Failed { frees:usize, queries:usize }
    impl Services for Failed {
        fn effect(&mut self,e:Effect) {if e==Effect::SetMainCallbackCaller {self.frees+=1;}}
        fn query(&mut self,q:Query)->i32 {self.queries+=1;if q==Query::IsUpdateLinkStateCBActive {0}else{0}}
        fn handle_joypad(&mut self)->u16 {panic!("failed owner must not poll input")}
    }
    let mut s=Failed{frees:0,queries:0};let mut owner=Owner::new(4);
    assert_eq!(owner.tick(&mut s),Err(Error::AllocationFailed(Allocation::Selection)));
    let queries=s.queries;assert_eq!(owner.tick(&mut s),Err(Error::AllocationFailed(Allocation::Selection)));
    assert_eq!(s.queries,queries);assert_eq!(s.frees,1);
}
