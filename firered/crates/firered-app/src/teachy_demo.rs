//! Original Poke Dude automatic menu tasks. Native menu/fade/printer services
//! are supplied by their real owners; a blocked service never spends a timer.

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Kind { RegisterBag, TmsBag, StatusBag, CatchingBag, TmCase, StatusParty, MatchupsParty }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Outcome { Tv, TmCase, StatusParty, ResumeBattle }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Menu { UseCancel, OpenCancel, Register }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Effect {
    Pocket(i8), Cursor(u16), Context {item:u16,menu:Menu}, ContextCursor(u8),
    Register(u16), RebuildBag, ClearContext, CloseBagWindow, RestoreBag, RestoreTm,
    Fade {mask:u32,delay:i8,start:u8,end:u8}, ShadeDescription(bool),
    Text(&'static str), RunTextPrinters, ClearText, PartyRight, PartySelection, PartyMedicine, PartySendOut, PlaySe(u16),
    Finish {outcome:Outcome,cancelled:bool},
}
#[derive(Clone,Copy,Debug,Default)]
pub(crate) struct Inputs {pub new_keys:u16,pub fade_active:bool,pub services_busy:bool,pub window_busy:bool,pub text_active:bool,pub leaf_complete:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Task { Bag, BagFade, BagWait, TmStart, Tm, TmWait, PartyStart, Party, PartyWait, PartyLeaf, Done }
pub(crate) struct Demo {
    pub kind:Kind,pub timer:u16,pub state:u8,pub cancelled:bool,task:Task,
}
impl Demo {
    pub(crate) fn new(kind:Kind)->Self {
        let task=match kind {Kind::TmCase=>Task::TmStart,Kind::StatusParty|Kind::MatchupsParty=>Task::PartyStart,_=>Task::Bag};
        Self {kind,timer:0,state:0,cancelled:false,task}
    }
    pub(crate) fn done(&self)->bool {self.task==Task::Done}
    pub(crate) fn wants_text_printer(&self,new_keys:u16)->bool {
        self.task==Task::Tm && matches!(self.state,9|19) && new_keys&2==0
    }
    fn finish(&mut self,outcome:Outcome,e:&mut Vec<Effect>) {
        self.task=Task::Done;e.push(Effect::Finish {outcome,cancelled:self.cancelled});
    }
    pub(crate) fn callback(&mut self,i:Inputs)->Vec<Effect> {
        let mut e=Vec::new();
        match self.task {
            Task::Bag=>{
                if i.fade_active||i.services_busy {return e;}
                if i.new_keys&2!=0 {
                    self.cancelled=true;e.push(Effect::RestoreBag);self.task=Task::BagFade;return e;
                }
                use Effect::*;
                match (self.kind,self.timer) {
                    (Kind::RegisterBag,102)|(Kind::TmsBag,102)|(Kind::CatchingBag,102|204)=>e.extend([PlaySe(246),Pocket(1)]),
                    (Kind::RegisterBag,204)=>e.extend([PlaySe(5),Context {item:366,menu:Menu::Register}]),
                    (Kind::RegisterBag,306)=>e.extend([PlaySe(5),ContextCursor(1)]),
                    (Kind::RegisterBag,408)=>e.extend([PlaySe(5),Register(366),ClearContext,RebuildBag]),
                    (Kind::RegisterBag,510|612)|(Kind::TmsBag,204)|(Kind::StatusBag,102)|
                        (Kind::CatchingBag,306|408)=>e.push(Cursor(128)),
                    (Kind::CatchingBag,510|612)=>e.push(Cursor(64)),
                    (Kind::StatusBag,204)=>e.extend([PlaySe(5),Context {item:14,menu:Menu::UseCancel}]),
                    (Kind::CatchingBag,714)=>e.extend([PlaySe(5),Context {item:4,menu:Menu::UseCancel}]),
                    (Kind::TmsBag,306)=>e.extend([PlaySe(5),Context {item:364,menu:Menu::OpenCancel}]),
                    (Kind::RegisterBag,714)|(Kind::CatchingBag,816)|(Kind::StatusBag,306)|(Kind::TmsBag,408)=>{
                        e.push(PlaySe(5));
                        if self.kind!=Kind::RegisterBag {e.push(ClearContext);}
                        e.push(RestoreBag);
                        if matches!(self.kind,Kind::RegisterBag|Kind::CatchingBag) {e.push(CloseBagWindow);}
                        self.task=Task::BagFade;return e;
                    }
                    _=>{}
                }
                self.timer=self.timer.wrapping_add(1);
            }
            Task::BagFade=>{
                e.push(Effect::Fade {mask:u32::MAX,delay:-2,start:0,end:16});self.task=Task::BagWait;
            }
            Task::BagWait=>{
                if !i.fade_active&&!i.window_busy {
                    let result=if self.cancelled {Outcome::Tv}else {match self.kind {
                        Kind::RegisterBag=>Outcome::Tv,Kind::TmsBag=>Outcome::TmCase,
                        Kind::StatusBag=>Outcome::StatusParty,Kind::CatchingBag=>Outcome::ResumeBattle,_=>unreachable!()}};
                    self.finish(result,&mut e);
                }
            }
            Task::TmStart=>{if !i.fade_active {self.state=0;self.timer=0;self.task=Task::Tm;}}
            Task::Tm=>{
                if i.new_keys&2!=0&&self.state<21 {self.state=21;self.cancelled=true;}
                use Effect::*;
                match self.state {
                    0=>{e.extend([Fade {mask:0xffff8405,delay:4,start:0,end:6},ShadeDescription(true)]);self.state+=1;}
                    1|11=>{if !i.fade_active {self.wait_102();}}
                    2..=7|12..=17=>{
                        if self.timer==0 {e.push(Cursor(if matches!(self.state,2..=4|12..=14) {128}else {64}));}
                        self.wait_102();
                    }
                    8|18=>{
                        e.extend([ShadeDescription(true),Text(if self.state==8 {"gPokedudeText_TMTypes"}else {"gPokedudeText_ReadTMDescription"})]);self.state+=1;
                    }
                    9|19=>{e.push(RunTextPrinters);if !i.text_active {self.state+=1;}}
                    10=>{if i.new_keys&3!=0 {e.extend([ShadeDescription(false),Fade {mask:0x400,delay:0,start:6,end:0},ClearText]);self.state+=1;}}
                    20=>{if i.new_keys&3!=0 {self.state+=1;}}
                    21=>{if !i.fade_active {e.extend([RestoreTm,Fade {mask:u32::MAX,delay:-2,start:0,end:16}]);self.state+=1;self.task=Task::TmWait;}}
                    _=>unreachable!(),
                }
            }
            Task::TmWait=>{if !i.fade_active {self.finish(Outcome::Tv,&mut e);}}
            Task::PartyStart=>{self.timer=0;self.task=Task::Party;}
            Task::Party=>{
                if i.fade_active {return e;}
                if i.new_keys&2!=0 {
                    self.cancelled=true;e.push(Effect::Fade {mask:u32::MAX,delay:-2,start:0,end:16});self.task=Task::PartyWait;return e;
                }
                if self.kind==Kind::StatusParty {
                    if self.timer==80 {
                        e.push(Effect::PartyMedicine);self.task=Task::PartyLeaf;
                    } else {self.timer=self.timer.wrapping_add(1);}
                } else {
                    match self.timer {
                        80=>e.push(Effect::PartyRight),160=>e.extend([Effect::PlaySe(5),Effect::PartySelection]),
                        240=>{e.push(Effect::PartySendOut);self.task=Task::PartyLeaf;},_=>{}
                    }
                    self.timer=self.timer.wrapping_add(1);
                }
            }
            Task::PartyWait=>{if !i.fade_active {self.finish(Outcome::Tv,&mut e);}}
            Task::PartyLeaf=>{if i.leaf_complete {self.finish(Outcome::ResumeBattle,&mut e);}}
            Task::Done=>{}
        }
        e
    }
    fn wait_102(&mut self) {
        self.timer=self.timer.wrapping_add(1);
        if self.timer>101 {self.timer=0;self.state+=1;}
    }
}

#[cfg(test)]
#[path="../../../../assets/recreation-teachy-tv/tests/demo.rs"]
mod tests;

#[cfg(test)]
#[path="../../../../assets/recreation-teachy-tv/tests/demo-original.rs"]
mod original_tests;
