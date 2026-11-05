//! Motion/visibility projection of menu_indicators.c's two scroll sprites.
//! Script-list Task8/window/tag allocation remains outside this leaf.
use super::*;

pub(super) struct ScriptListArrows {
    up_phase: i16,
    down_phase: i16,
    up_y2: i16,
    down_y2: i16,
    up_visible: bool,
    down_visible: bool,
}
impl ScriptListArrows {
    pub(super) fn new() -> Self {
        // AddPair starts both invisible. Their creation-frame sprite callback
        // selects animations2/3 and state1 without advancing the sine position.
        Self { up_phase:0,down_phase:0,up_y2:0,down_y2:0,
            up_visible:false,down_visible:false }
    }
    pub(super) fn callback(&mut self, scroll:u16, fully_down:u16) {
        self.up_visible=scroll!=0;
        self.down_visible=scroll!=fully_down;
        let sine=firered_data::trig::sine_table();
        self.up_y2=(i32::from(sine[self.up_phase as u8 as usize])*2/256) as i16;
        self.down_y2=(i32::from(sine[self.down_phase as u8 as usize])*2/256) as i16;
        self.up_phase=self.up_phase.wrapping_add(8);
        self.down_phase=self.down_phase.wrapping_sub(8);
    }
    pub(super) fn draw(&self,fb:&mut FrameBuffer,center_x:i32,top_y:i32,bottom_y:i32) {
        if self.up_visible {
            crate::battle::draw_scroll_arrow(fb,center_x-8,top_y-8+i32::from(self.up_y2),2,0,1);
        }
        if self.down_visible {
            crate::battle::draw_scroll_arrow(fb,center_x-8,bottom_y-8+i32::from(self.down_y2),3,0,-1);
        }
    }
    pub(super) fn debug(&self)->serde_json::Value {
        serde_json::json!({"up_phase":self.up_phase,"down_phase":self.down_phase,
            "up_y2":self.up_y2,"down_y2":self.down_y2,
            "up_visible":self.up_visible,"down_visible":self.down_visible})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_c_all_8200_arrow_callbacks_keep_visibility_phases_and_signed_wrap() {
        let mut arrows=None;
        let mut count=0;
        for line in include_str!("../../../../assets/field_message_native/script-list-arrows-native/trace.csv").lines().skip(1) {
            let values:Vec<i32>=line.split(',').map(|v|v.parse().unwrap()).collect();
            if values[1]!=0 {arrows=Some(ScriptListArrows::new());}
            else {arrows.as_mut().unwrap().callback(values[2]as u16,values[3]as u16);}
            let a=arrows.as_ref().unwrap();
            let actual=[i32::from(a.up_phase),i32::from(a.down_phase),
                i32::from(a.up_y2),i32::from(a.down_y2),
                i32::from(a.up_visible),i32::from(a.down_visible)];
            assert_eq!(actual.as_slice(),&values[4..],"original callback {}",values[0]);
            count+=1;
        }
        assert_eq!(count,8200);
    }
}
