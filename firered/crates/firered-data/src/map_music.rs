//! Native sound.c MapMusicMain control state, independent of PCM output.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MapMusic { pub current:u16, pub next:u16, pub state:u8, pub fade_in_speed:u8 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action { Play(u16), FadeIn(u16,u8) }
impl MapMusic {
    pub fn ready(&self)->bool { !matches!(self.state,5|6|7) }
    pub fn reset(&mut self) { *self=Self::default(); }
    pub fn play_new(&mut self,song:u16) { self.current=song;self.next=0;self.state=1; }
    pub fn stop(&mut self) { self.play_new(0); }
    /// Returns whether FadeOutBGM must be invoked; replacing a pending
    /// transition preserves the existing hardware fade.
    pub fn fade_out(&mut self)->bool {
        let start=self.ready();self.current=0;self.next=0;self.state=5;start
    }
    pub fn fade_to(&mut self,song:u16,fade_in:Option<u8>)->bool {
        let start=self.fade_out();self.next=song;
        match fade_in {None=>self.state=6,Some(speed)=>{self.state=7;self.fade_in_speed=speed;}}
        start
    }
    pub fn tick(&mut self,tracks_active:bool,fanfare_active:bool)->Option<Action> {
        match self.state {
            1=>{self.state=2;Some(Action::Play(self.current))},
            5 if !tracks_active=>{self.next=0;self.state=0;None},
            6|7 if !tracks_active && !fanfare_active=>{
                let action=if self.state==7 {Action::FadeIn(self.next,self.fade_in_speed)}else{Action::Play(self.next)};
                self.current=self.next;self.next=0;self.state=2;
                if matches!(action,Action::FadeIn(..)) {self.fade_in_speed=0;}
                Some(action)
            },
            _=>None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_control_states_and_setters_match_original_cpu() {
        let mut count=0;
        for row in include_str!("../../../docs/regression-map-music-transition-rom/trace.csv").lines().skip(1) {
            let v:Vec<u16>=row.split(',').map(|s|s.parse().unwrap()).collect();
            let mut m=MapMusic {current:301,next:v[4],state:v[1] as u8,fade_in_speed:v[5] as u8};
            let mut start=false;
            match v[0] {
                0=>{let action=m.tick(v[2]!=0,v[3]!=0);
                    let expected=match v[1] {
                        1=>Some(Action::Play(301)),
                        6 if v[2]==0 && v[3]==0=>Some(Action::Play(v[4])),
                        7 if v[2]==0 && v[3]==0=>Some(Action::FadeIn(v[4],v[5] as u8)),
                        _=>None,
                    };
                    assert_eq!(action,expected,"{row}");
                },
                1=>m.reset(),2=>m.play_new(v[4]),3=>m.stop(),
                4=>start=m.fade_out(),5=>start=m.fade_to(v[4],None),
                6=>start=m.fade_to(v[4],Some(v[5] as u8)),_=>unreachable!(),
            }
            assert_eq!([m.current,m.next,u16::from(m.state),u16::from(m.fade_in_speed),u16::from(m.ready())],v[6..11],"{row}");
            if v[0]>=4 {assert_eq!(if start {v[5]}else{9},v[11],"{row}");}
            count+=1;
        }
        assert_eq!(count,2520);
    }
}
