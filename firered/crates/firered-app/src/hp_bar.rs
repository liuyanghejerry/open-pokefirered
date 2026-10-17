/// CalcNewBarValue(... B_HEALTHBAR_NUM_TILES, 1), battle_interface.c.
pub(crate) struct HpBar {pub(crate) max: u16,pub(crate) target: u16,pub(crate) current: i32,pub(crate) shown: u16,increasing: bool}
impl HpBar {
    pub(crate) fn new(max:u16,old:u16,target:u16)->Self {
        Self {max,target,current:if max<48 {i32::from(old)<<8} else {i32::from(old)},shown:old,increasing:target>old}
    }
    pub(crate) fn pixels(&self)->u16 {
        if self.max==0 {return 0;}
        let scaled=self.current*48/i32::from(self.max);
        let pixels=if self.max<48 {scaled>>8} else {scaled};
        if pixels==0 && self.target>0 {1} else {pixels as u16}
    }
    pub(crate) fn tick(&mut self)->bool {
        let goal=if self.max<48 {i32::from(self.target)<<8} else {i32::from(self.target)};
        if self.current==goal {return true;}
        let increment=if self.max<48 {(i32::from(self.max)<<8)/48} else {1};
        if self.current>goal {self.current=(self.current-increment).max(goal);} else {self.current=(self.current+increment).min(goal);}
        self.shown=if self.max<48 {((self.current+if self.increasing {0} else {255})>>8) as u16} else {self.current as u16};
        false
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_hp_bar_original_c_callbacks_return_values_q8_and_pixels_match() {
        let mut bar=None;let mut id=-1;let mut cases=0;let mut terminal=false;
        for line in include_str!("../tests/fixtures/hp_bar_original.csv").lines() {
            let v:Vec<i32>=line.split(',').map(|s|s.parse().unwrap()).collect();
            if v[0]!=id {if bar.is_some() {assert!(terminal);}id=v[0];cases+=1;terminal=false;bar=Some(HpBar::new(v[1] as u16,v[2] as u16,v[3] as u16));}
            let bar=bar.as_mut().unwrap();assert_eq!(bar.tick(),v[5]==-1,"case {id} callback {}",v[4]);
            assert_eq!(bar.current,v[6]);assert_eq!(i32::from(bar.shown),v[7]);assert_eq!(i32::from(bar.pixels()),v[8]);terminal|=v[5]==-1;
        }
        assert!(terminal && cases>100);
    }
}

#[cfg(test)]
mod render_tests {
    use super::*;
    use dotzuki_engine::{render::{FrameBuffer,Rgba},render_config::RenderConfig};
    #[test]
    fn native_hp_bar_render_uses_q8_pixels_and_pixel_color_boundaries_not_rounded_hp() {
        let mut bar=HpBar::new(15,15,0);let mut samples=0;
        for frame in 1..=48 {
            assert!(!bar.tick());
            if ![1,24,39,47,48].contains(&frame) {continue;}
            let pixels=bar.pixels();let name=if pixels>24 {"hp_bar_green"}else if pixels>9 {"hp_bar_yellow"}else{"hp_bar_red"};
            if frame==1 {assert_eq!(bar.shown,15);assert_eq!(pixels,47);}
            if frame==24 {assert_eq!(bar.shown,8);assert_eq!(pixels,24);assert_eq!(name,"hp_bar_yellow");}
            let element=firered_data::battle_bg::element(name).unwrap();let bg=Rgba::rgb(7,13,19);
            let mut fb=FrameBuffer::new(RenderConfig::new(64,16),bg);
            crate::battle::draw_hp_bar_with_pixels(&mut fb,8,4,48,bar.shown,bar.max,Some(pixels),None,|c|c);
            for y in 0..8 {for x in 0..48 {
                let tile=(pixels as i32-8*(x/8)).clamp(0,8) as usize;let k=(y*8+x%8)*4;let art=element.tile(tile);
                let expected=if art[k as usize+3]==0 {bg}else{crate::battle::expand5(Rgba::new(art[k as usize],art[k as usize+1],art[k as usize+2],art[k as usize+3]))};
                assert_eq!(fb.get_pixel((8+x) as u32,(4+y) as u32),Some(expected));
            }}
            samples+=1;
        }
        assert!(bar.tick());assert_eq!(samples,5);
    }
}
