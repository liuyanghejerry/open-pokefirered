//! ReturnToFieldFromFlyMapSelect, Task_UseFly / FlyOut / FlyIntoMap / FlyIn.
use super::*;
use crate::{fade::{FadeColor,PaletteFade,WeatherFadeIn},field_fly::Bird};
use firered_data::movement::{Dir,Instruction,JumpDistance};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Stage { Return, Out, Warp, Load, ArrivalFade, In, Finished }

pub(super) struct FlyFlow {
    stage:Stage,
    state:u8,
    timer:i16,
    mon:usize,
    destination:(String,i32,i32),
    returning:Option<field_party_return::FieldReturn>,
    fade:Option<PaletteFade>,
    weather:Option<WeatherFadeIn>,
    visible:(u8,u8),
    weather_coefficient:u8,
    pub(super) bird:Option<Bird>,
    pub(super) bird_sprite_id:Option<u8>,
    pub(super) visible_bird:Option<Bird>,
    pub(super) player_screen:Option<(i16,i16)>,
    pub(super) visible_player:Option<(i16,i16)>,
    was_surfing:bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn field_fly_indigo_selection_loads_original_exterior_and_returns_control() {
        let mut game = FireRedGame::new("CinnabarIsland").unwrap();
        game.teleport(14, 12);
        game.party = vec![Mon::new(Pokedex::shared(), "ZAPDOS", 50, &["FLY"])];
        let pp = game.party[0].moves.clone();
        for flag in ["FLAG_WORLD_MAP_CINNABAR_ISLAND", "FLAG_WORLD_MAP_INDIGO_PLATEAU_EXTERIOR"] {
            game.set_flag(flag);
        }
        let mut menu = game.new_start_menu();
        menu.native_fly_map = crate::fly_map::FlyMap::new("CINNABAR_ISLAND", "",
            (14, 12), (24, 24), false, 0,
            crate::fly_map::flag_names().filter(|flag| game.has_flag(flag))
                .map(str::to_owned).collect());
        menu.open_fly_map_from_party(Some("CINNABAR_ISLAND"));
        game.menu = Some(menu);
        crate::debug_proto::run_script(&mut game, "step 100\n").unwrap();
        for (direction, count) in [("LEFT", 2), ("UP", 11)] {
            for _ in 0..count {
                crate::debug_proto::run_script(&mut game,
                    &format!("tap {direction}\nstep 8\n")).unwrap();
            }
        }
        assert_eq!(game.menu.as_ref().unwrap().native_fly_map.as_ref().unwrap()
            .section(), "INDIGO_PLATEAU");
        // Go through the actual native map confirmation and app handoff, not
        // begin_fly with a test-supplied destination that could hide bad data.
        crate::debug_proto::run_script(&mut game, "tap A\nstep 900\n").unwrap();
        assert_eq!(game.map.name(), "IndigoPlateau_Exterior");
        assert_eq!(game.actor.tile(), (11, 7));
        assert!(game.fly_flow.is_none() && game.menu.is_none());
        assert!(!game.field_controls_locked());
        assert_eq!(game.party[0].moves, pp);
        assert!(game.native_script.error.is_none());
    }

    #[test]
    fn field_fly_locks_input_uses_selected_mon_and_lands_before_unlock() {
        for female in [false,true] {
            let mut game=FireRedGame::new("Route16").unwrap();
            game.teleport(10,6);game.player_female=female;
            game.party=vec![Mon::new(Pokedex::shared(),"CHARIZARD",57,&["FLY"]),
                Mon::new(Pokedex::shared(),"PIDGEY",15,&["FLY"])];
            let party=game.party.clone();
            game.set_flag("FLAG_SYS_USE_STRENGTH");game.set_flag("FLAG_SYS_QL_DEPARTED");
            game.begin_fly(1,"ViridianCity",26,27);
            let mut out=std::collections::BTreeSet::new();let mut incoming=std::collections::BTreeSet::new();
            let mut banner=false;let mut carried=false;let mut maps=Vec::new();
            for frame in 0..800 {
                // Direction/A/START may not open a menu, walk, or skip flight.
                let mut input=InputState::new();
                input.press(GbButton::Down);input.press(GbButton::A);input.press(GbButton::Start);
                game.update(&input);
                assert!(game.menu.is_none());assert!(game.notice.is_none());
                if maps.last().is_none_or(|m:&String|m!=game.map.name()) {maps.push(game.map.name().into());}
                if let Some(b)=&game.flash_banner {assert_eq!(b.mon,1);banner=true;}
                if let Some(f)=&game.fly_flow {
                    assert!(game.field_controls_locked());
                    if let Some(id)=f.bird_sprite_id {
                        assert_eq!(game.field_sprite_slots[id as usize],Some(FieldSpriteOwner::FlyBird));
                    }
                    if f.visible_bird.is_some() && frame%7==0 {
                        let mut bounded=FireRedGame::transparent_field_layer();
                        let mut full=FireRedGame::transparent_field_layer();
                        let mut bp=vec![255;240*160];let mut fp=bp.clone();
                        let x=game.camera.position.x.round() as i32;let y=game.camera.position.y.round() as i32;
                        game.draw_field_sprite_regions(&mut bounded,x,y,Some(&mut bp),true);
                        game.draw_field_sprite_regions(&mut full,x,y,Some(&mut fp),false);
                        assert_eq!(bounded.data,full.data,"clipped flight OBJ pixels on frame {frame}");
                        assert_eq!(bp,fp,"clipped flight OBJ priorities on frame {frame}");
                    }
                    if f.stage==Stage::Out {out.insert(f.state);}
                    if f.stage==Stage::In {incoming.insert(f.state);}
                    if let Some(b)=&f.bird {if b.callback==crate::field_fly::Callback::WithPlayer {
                        assert_eq!(b.image/3,u8::from(female));carried=true;
                    }}
                } else {
                    assert!(frame>200);break;
                }
            }
            assert!(game.fly_flow.is_none(),"{}",game.fly_debug_state());
            assert!(banner&&carried);assert_eq!(out,(1..=8).collect());assert_eq!(incoming,(1..=6).collect());
            assert_eq!(maps,["Route16","ViridianCity"]);
            assert_eq!(game.actor.tile(),(26,27));assert_eq!(game.actor.facing(),Direction::Down);
            assert!(!game.field_controls_locked());assert!(!game.player_script_hidden);
            assert!(!game.has_flag("FLAG_SYS_USE_STRENGTH"));assert!(!game.has_flag("FLAG_SYS_QL_DEPARTED"));
            assert!(!game.flash_player_pose&&!game.player_riding&&!game.player_inanimate);
            assert!(!game.field_sprite_slots.contains(&Some(FieldSpriteOwner::FlyBird)));
            // Fly's input lock and Task_MapNamePopup have independent lifetimes.
            assert_eq!(game.native_field_tasks.map_name_popup.as_ref().map(|p|p.age), Some(145));
            for _ in 0..4 { game.update(&InputState::new()); }
            assert!(game.native_field_tasks.map_name_popup.is_none());
            for (actual,old) in game.party.iter().zip(party) {assert_eq!(actual.moves,old.moves);assert_eq!(actual.hp,old.hp);}
            assert!(game.native_script.error.is_none(),"{:?}",game.native_script.error);
        }
    }
}

impl FireRedGame {
    pub(super) fn begin_fly(&mut self,mon:usize,map:&str,x:i32,y:i32) {
        // SetFlyWarpDestination records the selected mon, even when another
        // party member also knows FLY. It does not spend battle move PP.
        if let Some(selected)=self.party.get(mon) {
            let species=self.pokedex.native_species_id(&selected.species).unwrap_or(0);
            let section=firered_data::quest_log::native_map_section(map).unwrap_or(0) as u8;
            let [lo,hi]=species.to_le_bytes();
            self.record_quest_log_event(36,&[lo,hi,
                firered_data::party_menu::field_move_index("FLY").unwrap() as u8,section]);
        }
        self.warp_destination=Self::native_warp_data(map,x,y,-1);
        self.menu=None;self.script_lock=true;self.notice=None;
        self.reset_map_name_popup(); // ReturnToFieldLocal resets the departed map's tasks.
        self.fly_flow=Some(Box::new(FlyFlow {stage:Stage::Return,state:0,timer:0,
            mon:if mon>=6 {0}else{mon},destination:(map.into(),x,y),
            returning:Some(field_party_return::FieldReturn::new()),fade:None,weather:None,
            visible:(16,16),weather_coefficient:0,bird:None,bird_sprite_id:None,visible_bird:None,player_screen:None,visible_player:None,
            was_surfing:self.surfing}));
    }

    fn fly_field_move_pose(&mut self) {
        self.flash_player_pose=true;self.player_riding=false;
        self.player_animation=Default::default();
        self.player_animation_graphics=self.player_graphics_id();
        self.player_animation.start(0);
        self.start_player_held_movement(Instruction::StartAnimInDirection);
    }
    fn fly_held_finished(&mut self)->bool {
        if self.held_state(ObjectSlotOwner::Player)==Some(HeldMovement::Finished) {
            self.clear_finished_held_owner(ObjectSlotOwner::Player);true
        }else{false}
    }
    fn fly_ride_pose(&mut self) {
        self.flash_player_pose=false;self.player_riding=true;
        self.reset_player_animation();self.player_animation.start(22);
    }

    pub(super) fn tick_fly(&mut self) {
        let Some(mut fly)=self.fly_flow.take() else{return;};
        if fly.stage==Stage::Return {
            let mut returning=fly.returning.take().unwrap();
            let ready=returning.step_field_move(self,|game| {
                fly.stage=Stage::Out;fly.state=0;
                game.tick_fly_out(&mut fly);
            });
            // FieldCallback_UseFly freezes objects when it starts the fade,
            // before Task_UseFly's weather predicate can become true.
            if returning.state==4 {self.freeze_field_item_objects();self.script_lock=true;}
            fly.visible=returning.visible;
            if !ready {fly.returning=Some(returning);}
        } else if fly.stage==Stage::Warp {
            // Task_UseFly runs at priority0 on the callback after FlyOut254
            // removes its effect. Reset the actual field flags before load.
            self.reset_state_after_teleport();self.flash_player_pose=false;
            self.actor.set_facing(Direction::Down);self.camera_locked=false;
            self.enter_map(&fly.destination.0,fly.destination.1,fly.destination.2);
            self.warp_destination=Self::native_warp_data(&fly.destination.0,fly.destination.1,fly.destination.2,-1);
            self.player_script_hidden=true;self.set_object_invisible(ObjectSlotOwner::Player,true);
            self.script_lock=true;fly.bird=None;fly.bird_sprite_id=None;fly.visible_bird=None;
            fly.player_screen=None;fly.visible_player=None;fly.stage=Stage::Load;
            fly.visible=(16,16);
        } else if fly.stage==Stage::Load {
            // The ordinary map entry runs the real transition/load scripts.
            // This field callback replaces the normal door/non-door exit.
            // It occupies the load frame without running any field tasks.
            if let Some(popup) = &mut self.native_field_tasks.map_name_popup {
                popup.map_load_callback_finished();
            }
            self.play_special_map_music();self.freeze_field_item_objects();self.script_lock=true;
            fly.weather=WeatherFadeIn::for_weather(crate::field_weather::weather_name(self.field_weather));
            fly.weather_coefficient=if fly.weather.is_some(){16}else{0};
            fly.fade=fly.weather.is_none().then(||PaletteFade::begin(0,16,0,FadeColor::Black,false));
            fly.stage=Stage::ArrivalFade;
        } else {
            self.tick_script_run();self.tick_native_field_tasks();
            match fly.stage {
                Stage::Out=>self.tick_fly_out(&mut fly),
                Stage::ArrivalFade if fly.fade.as_ref().is_none_or(|f|!f.active())=>{
                    fly.stage=Stage::In;fly.state=0;self.tick_fly_in(&mut fly);
                }
                Stage::In=>self.tick_fly_in(&mut fly),
                Stage::Finished=>{
                    self.unfreeze_npcs();self.script_lock=false;self.script_lock_all=false;
                    self.script_lock_owner=None;self.camera_locked=false;self.init_field_camera_helper();
                    self.tick_restored_field_sprites();self.queue_return_field_tileset_copies();
                    return;
                }
                _=>{}
            }
            // ShowMon255 is after FlyOut254, including its creation callback.
            if self.flash_banner.as_mut().is_some_and(|b|!b.task()) {self.flash_banner=None;}
            self.tick_restored_field_sprites();
            if let Some(bird)=&mut fly.bird {
                bird.sprite();
                if bird.data[6]!=64 {fly.player_screen=bird.player;}
            }
            self.weather_gamma.tick();
            if let Some(f)=&mut fly.fade {f.tick();}
            if let Some(w)=&mut fly.weather {fly.weather_coefficient=w.tick().saturating_sub(1);}
            self.queue_return_field_tileset_copies();
        }
        self.fly_flow=Some(fly);
    }

    fn tick_fly_out(&mut self,fly:&mut FlyFlow) {
        match fly.state {
            0 if self.held_state(ObjectSlotOwner::Player).is_none_or(|h|h==HeldMovement::Finished)=>{
                self.clear_finished_held_owner(ObjectSlotOwner::Player);
                self.bike_riding=false;self.surfing=false;self.fly_field_move_pose();fly.state=1;
            }
            1 if self.fly_held_finished()=>{
                self.field_effect_args.insert(0,fly.mon as u16);
                self.flash_banner=Some(Box::new(crate::field_move_show_mon::ShowMon::new(fly.mon,
                    !Self::map_type_is_outdoor(self.map.instance_map_type()))));
                fly.state=2;
            }
            2 if self.flash_banner.is_none()=>{
                if let Some(id)=self.allocate_field_sprite(FieldSpriteOwner::FlyBird,false) {
                    fly.bird_sprite_id=Some(id);fly.bird=Some(Bird::new(self.player_female));fly.state=3;
                }
            }
            3 if fly.bird.as_ref().is_some_and(Bird::done)=>{
                fly.state=4;fly.timer=16;self.flash_player_pose=false;self.player_riding=false;
                self.reset_player_animation();self.start_player_held_movement(Instruction::Face(Dir::Left));
            }
            4=>{
                if fly.timer!=0 {fly.timer-=1;}
                if fly.timer==0&&self.fly_held_finished() {
                    fly.state=5;self.sfx.play(firered_data::sfx::id_of("SE_M_FLY").expect("original FLY sound"));fly.bird.as_mut().unwrap().swoop();
                }
            }
            5=>{fly.timer+=1;if fly.timer>=8 {
                self.fly_ride_pose();self.player_inanimate=true;
                self.start_player_held_movement(Instruction::Jump{dir:Dir::Left,distance:JumpDistance::InPlace,turn:None});
                fly.state=6;fly.timer=0;
            }}
            6=>{fly.timer+=1;if fly.timer>=10 {
                self.clear_held_owner(ObjectSlotOwner::Player);self.player_inanimate=false;self.player_jump_z=0;
                if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Player) {self.object_has_shadow[slot]=false;}
                fly.bird.as_mut().unwrap().carry(false);
                fly.bird.as_mut().unwrap().data[6]=i16::from(self.object_sprite_id(ObjectSlotOwner::Player).unwrap_or(64));
                self.camera_locked=true;self.camera_object=None;fly.state=7;
            }}
            7 if fly.bird.as_ref().is_some_and(Bird::done)=>{
                fly.fade=Some(PaletteFade::begin(0,0,16,FadeColor::Black,false));fly.state=8;
            }
            8 if fly.fade.as_ref().is_none_or(|f|!f.active())=>{fly.stage=Stage::Warp;}
            _=>{}
        }
    }

    fn tick_fly_in(&mut self,fly:&mut FlyFlow) {
        match fly.state {
            0 if self.held_state(ObjectSlotOwner::Player).is_none_or(|h|h==HeldMovement::Finished)=>{
                let Some(id)=self.allocate_field_sprite(FieldSpriteOwner::FlyBird,false) else{return;};
                fly.bird_sprite_id=Some(id);
                self.clear_finished_held_owner(ObjectSlotOwner::Player);fly.was_surfing=self.surfing;
                self.bike_riding=false;self.surfing=false;self.fly_ride_pose();
                self.actor.set_facing(Direction::Left);
                self.player_script_hidden=false;self.set_object_invisible(ObjectSlotOwner::Player,false);
                self.camera_locked=true;self.camera_object=None;
                let mut bird=Bird::new(self.player_female);bird.swoop();bird.carry(true);
                bird.data[6]=i16::from(self.object_sprite_id(ObjectSlotOwner::Player).unwrap_or(64));fly.bird=Some(bird);
                fly.state=1;fly.timer=33;
            }
            1=>{
                fly.bird.as_mut().unwrap().try_change();
                if fly.timer!=0 {fly.timer-=1;}
                if fly.timer==0 {fly.bird.as_mut().unwrap().data[6]=64;fly.state=2;}
            }
            2=>{
                const Y:[i16;18]=[-2,-4,-5,-6,-7,-8,-8,-8,-7,-7,-6,-5,-3,-2,0,2,4,8];
                if let Some((x,y))=fly.bird.as_ref().and_then(|b|b.player) {fly.player_screen=Some((x,y+Y[fly.timer as usize]));}
                fly.timer+=1;if fly.timer>=18 {fly.state=3;}
            }
            3 if fly.bird.as_ref().is_some_and(Bird::done)=>{
                self.player_inanimate=false;self.player_jump_z=0;fly.player_screen=None;fly.visible_player=None;
                self.fly_field_move_pose();fly.state=4;
            }
            4 if self.fly_held_finished()=>{fly.bird.as_mut().unwrap().return_to_ball();fly.state=5;}
            5 if fly.bird.as_ref().is_some_and(Bird::done)=>{
                if let Some(id)=fly.bird_sprite_id.take() {self.field_sprite_slots[id as usize]=None;}
                fly.bird=None;fly.state=6;fly.timer=16;
            }
            6=>{fly.timer-=1;if fly.timer==0 {
                self.flash_player_pose=false;self.surfing=fly.was_surfing;self.player_riding=fly.was_surfing;
                self.reset_player_animation();self.teleport_turn(1);fly.stage=Stage::Finished;
            }}
            _=>{}
        }
    }

    pub(super) fn fly_vblank(&mut self) {
        let Some(mut fly)=self.fly_flow.take() else{return;};
        if let Some(r)=&mut fly.returning {r.vblank(self);fly.visible=r.visible;}
        else if !matches!(fly.stage,Stage::Warp|Stage::Load) {
            let weather=fly.weather_coefficient;
            fly.visible=fly.fade.as_ref().map_or((weather,weather),|f|(f.bg_coeff().max(weather),f.obj_coeff().max(weather)));
        }
        fly.visible_bird=fly.bird.clone();fly.visible_player=fly.player_screen;
        self.fly_flow=Some(fly);
    }
    pub(super) fn fly_field_coeffs(&self)->Option<(u8,u8)> {self.fly_flow.as_ref().map(|f|f.visible)}
    pub(super) fn fly_loading(&self)->bool {self.fly_flow.as_ref().is_some_and(|f|
        matches!(f.stage,Stage::Warp|Stage::Load)||f.returning.as_ref().is_some_and(|r|r.state<4))}
    pub(super) fn fly_debug_state(&self)->serde_json::Value {
        self.fly_flow.as_ref().map_or(serde_json::Value::Null,|f|serde_json::json!({
            "stage":format!("{:?}",f.stage),"state":f.state,"timer":f.timer,"mon":f.mon,
            "destination":f.destination,"bird_sprite_id":f.bird_sprite_id,"player":f.player_screen,"fade":f.visible,
            "bird":f.bird.as_ref().map(|b|serde_json::json!({"data":b.data,"x":b.x,"y":b.y,
                "x2":b.x2,"y2":b.y2,"image":b.image,"callback":format!("{:?}",b.callback),
                "matrix":b.affine.as_ref().map(|a|a.matrix())}))}))
    }
}
