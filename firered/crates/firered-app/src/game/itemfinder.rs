//! Itemfinder field owner. Search and callback arithmetic come from itemfinder.c;
//! the shared field printer and original event scripts own text and rewards.
use super::*;
mod search;
mod task;
use search::{Area,Connection,Spot,World};
use task::{Action,Phase,Task};

pub(super) struct Itemfinder { pub task:Task }

impl FireRedGame {
    fn itemfinder_area(&self, map:&GameMap, events:&MapEvents)->Area {
        Area{width:map.map_width() as i16,height:map.map_height() as i16,
            spots:events.bg_events.iter().filter(|b|b.kind=="hidden_item").filter_map(|b| {
                let flag=b.flag.as_ref()?;
                let item=b.item.as_deref().unwrap_or("ITEM_NONE").trim_start_matches("ITEM_");
                Some(Spot{x:b.x as i16,y:b.y as i16,taken:self.has_flag(flag),underfoot:b.underfoot,
                    flag:self.flags.num(flag)?,item:self.items.iter().position(|i|i.name==item)? as u16})
            }).collect()}
    }
    fn itemfinder_world(&self)->World {
        let connections=self.events.connections.iter().filter_map(|c| {
            let map=self.registry.find(c.map_name.as_deref()?)?;
            let events=MapEvents::parse(map.events_json()).expect("connected map events");
            let direction=match c.direction {firered_data::events::ConnectDir::Down=>1,
                firered_data::events::ConnectDir::Up=>2,firered_data::events::ConnectDir::Left=>3,
                firered_data::events::ConnectDir::Right=>4};
            Some(Connection{direction,offset:c.offset as i16,area:self.itemfinder_area(map,&events)})
        }).collect();
        World{area:self.itemfinder_area(&self.map,&self.events),connections}
    }
    pub(super) fn begin_itemfinder(&mut self) {
        if self.itemfinder.is_some() {return;}
        self.freeze_field_item_objects();self.script_lock=true;
        let (x,y)=self.actor.tile();
        let hit=self.itemfinder_world().search(x as i16,y as i16);
        if let Some((flag,item))=hit.and_then(|h|h.underfoot) {
            self.vars.set("VAR_0x8004",flag);self.vars.set("VAR_0x8005",item);self.vars.set("VAR_0x8006",1);
            self.script_strings[0]=item.to_string();
        }
        self.itemfinder=Some(Itemfinder{task:Task::new(hit)});
        if hit.is_none() {self.itemfinder_message(0);}
    }
    fn itemfinder_message(&mut self,kind:u8) {
        let raw=match kind {
            0=>&include_bytes!("../../../../assets/itemfinder_native/NoResponse.bin")[..],
            1=>&include_bytes!("../../../../assets/itemfinder_native/Responding.bin")[..],
            _=>&include_bytes!("../../../../assets/itemfinder_native/Underfoot.bin")[..],
        };
        self.native_item_message_load_std_frame();
        self.native_item_message_draw_and_print(raw.to_vec(),2).expect("Itemfinder original field text");
        self.native_item_message_copy_window().expect("Itemfinder COPYWIN_FULL");
    }
    pub(super) fn tick_itemfinder(&mut self) {
        let Some(mut owner)=self.itemfinder.take() else {return;};
        let printing=owner.task.phase==Phase::Wait;
        let active=printing && self.native_item_message_run_printer(0).expect("Itemfinder field printer");
        let facing=match self.actor.facing() {Direction::Down=>1,Direction::Up=>2,Direction::Left=>3,Direction::Right=>4};
        match owner.task.step(facing,active) {
            Action::Ding=>{self.sfx.play(65 /* SE_ITEMFINDER */);},
            Action::Print(kind)=>self.itemfinder_message(kind),
            Action::Finish(dig)=>{
                if dig {
                    // RunTasks installs the script AFTER this frame's ScriptContext.
                    // Leave the item message visible until the script prints over it.
                    let setup_only=self.cb1_script_setup_only;self.cb1_script_setup_only=true;
                    assert!(self.start_script("EventScript_ItemfinderDigUpUnderfootItem",None));
                    self.cb1_script_setup_only=setup_only;
                } else {
                    self.native_item_message_clear_window();
                    self.clear_finished_held_owner(ObjectSlotOwner::Player);
                    self.unfreeze_npcs();self.script_lock=false;
                }
                return;
            }
            Action::None=>{},
        }
        self.itemfinder=Some(owner);
    }
    pub(super) fn animate_itemfinder(&mut self) {
        if let Some(owner)=&mut self.itemfinder {owner.task.animate();}
    }
    pub(super) fn draw_itemfinder(&self,fb:&mut FrameBuffer) {
        let Some(owner)=&self.itemfinder else {return;};
        let graphics=firered_data::object_graphics::ObjectGraphics::shared();
        let palette=firered_data::object_palettes::raw_palette(graphics.palette_tag(self.player_graphics_id(),&self.vars))
            .expect("player palette in OBJ slot0");
        let pixels=include_bytes!("../../../../assets/itemfinder_native/sprites.bin");
        // Priority0/subpriority0; the field's text window is composed afterwards.
        for s in owner.task.sprites.iter().rev().flatten() {for y in 0..16i32 {for x in 0..16i32 {
            let (dx,dy)=(x-8,y-8);
            let (sx,sy)=match s.angle {0=>(dx,dy),1=>(-dy,dx),2=>(-dx,-dy),_=>(dy,-dx)};
            if !(-8..8).contains(&sx)||!(-8..8).contains(&sy) {continue;}
            let index=pixels[usize::from(s.picture)*256+(sy+8) as usize*16+(sx+8) as usize];
            if index==0 {continue;}
            let (px,py)=(i32::from(s.x)-8+x,i32::from(s.y)-8+y);
            if !(0..240).contains(&px)||!(0..160).contains(&py) {continue;}
            let c=palette[usize::from(index)];
            fb.set_pixel(px as u32,py as u32,expand_5bit(c));
        }}}
    }
    pub(super) fn itemfinder_debug(&self)->serde_json::Value {
        self.itemfinder.as_ref().map_or(serde_json::Value::Null,|i|serde_json::json!({
            "phase":format!("{:?}",i.task.phase),"timer":i.task.timer,"dings":i.task.ding,
            "message":i.task.message,"relative":i.task.hit.map(|h|(h.x,h.y)),
            "underfoot":i.task.hit.is_some_and(|h|h.underfoot.is_some()),
            "sprites":i.task.sprites.iter().flatten().map(|s|(s.x,s.y,s.picture,s.angle)).collect::<Vec<_>>()
        }))
    }
}

#[cfg(test)]
mod tests;
