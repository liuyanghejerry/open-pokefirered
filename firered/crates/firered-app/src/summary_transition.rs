//! CB2_SetUpPSS's normal/egg callback progression. Assets are resident in the
//! CPU renderer; the readiness argument preserves the original DMA barrier.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum SetupEvent { Wait, BeginFade, Done }
#[derive(Clone,Copy,Debug)]
pub(crate) struct SummarySetup {
    pub step:u8,pub bg:u8,pub sprites:u8,pub strings:u8,pub egg:bool,
}
impl SummarySetup {
    pub fn new(egg:bool)->Self {Self {step:0,bg:0,sprites:0,strings:0,egg}}
    pub fn tick(&mut self,bg_busy:bool)->SetupEvent {
        match self.step {
            3=>{
                if self.bg==4 && bg_busy {return SetupEvent::Wait;}
                if self.bg<7 {self.bg+=1;return SetupEvent::Wait;}
            }
            4=>{if self.sprites<9 {self.sprites+=1;return SetupEvent::Wait;}}
            6=>{
                if !self.egg && self.strings<3 {self.strings+=1;return SetupEvent::Wait;}
                self.strings=0;
            }
            13=>{self.step+=1;return SetupEvent::BeginFade;}
            16.. =>return SetupEvent::Done,
            _=>{}
        }
        self.step+=1;SetupEvent::Wait
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn summary_setup_callbacks_match_original_normal_egg_and_dma_waits() {
        let mut case=usize::MAX;let mut setup=SummarySetup::new(false);let mut count=0;
        for line in include_str!("../tests/fixtures/summary_setup_original.csv").lines().skip(1) {
            let v:Vec<u8>=line.split(',').map(|s|s.parse().unwrap()).collect();
            if case!=v[0] as usize {case=v[0] as usize;setup=SummarySetup::new(case>=3);}
            let event=setup.tick(v[2]!=0);
            assert_eq!([setup.step,setup.bg,setup.sprites,setup.strings],[v[3],v[4],v[5],v[6]],"{line}");
            assert_eq!(match event {SetupEvent::Wait=>0,SetupEvent::BeginFade=>1,SetupEvent::Done=>2},v[7],"{line}");count+=1;
        }
        assert_eq!(count,213);
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum MemberEvent {Wait,Stop,Destroy,Read,Clear,Copy,Recreate,Done}
#[derive(Clone,Copy,Debug)]
pub(crate) struct MemberSwitch {pub step:u8}
impl MemberSwitch {
    pub fn new()->Self {Self {step:0}}
    pub fn tick(&mut self,link_busy:bool)->MemberEvent {
        let event=match self.step {
            0=>MemberEvent::Stop,1=>MemberEvent::Destroy,2=>MemberEvent::Read,3=>MemberEvent::Clear,
            10=>MemberEvent::Copy,11=>{if link_busy {return MemberEvent::Wait;}MemberEvent::Recreate},
            12.. =>{self.step=0;return MemberEvent::Done;},_=>MemberEvent::Wait,
        };
        self.step+=1;event
    }
}

#[cfg(test)]
mod member_tests {
    use super::*;
    #[test]
    fn member_switch_callbacks_and_link_wait_match_original_task() {
        let mut case=u8::MAX;let mut task=MemberSwitch::new();let mut count=0;
        for line in include_str!("../tests/fixtures/summary_member_original.csv").lines().skip(1) {
            let v:Vec<u8>=line.split(',').map(|s|s.parse().unwrap()).collect();if case!=v[0] {case=v[0];task=MemberSwitch::new();}
            let event=task.tick(v[2]!=0);let bits=match event {MemberEvent::Wait=>0,MemberEvent::Stop=>1,MemberEvent::Destroy=>2,MemberEvent::Read=>4,MemberEvent::Clear=>8,MemberEvent::Copy=>16,MemberEvent::Recreate=>96,MemberEvent::Done=>128};
            assert_eq!((task.step,bits),(v[3],v[5]),"{line}");count+=1;
        }
        assert_eq!(count,84);
    }
}
