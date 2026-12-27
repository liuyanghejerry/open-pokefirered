//! Original trainer_battle.inc on the existing compiled script stack.
//! Configuration owns both original return addresses; speech, held movements
//! and waits use the same live field services as the map's calling script.
use super::*;
#[cfg(not(target_os = "none"))]
use std::{collections::HashMap,sync::OnceLock};

pub(super) struct Context {
    root:String, mode:u16, base:String, opponent:String,
    intro:Option<String>, defeat:String, victory:Option<String>, cannot:Option<String>,
    beaten:Option<String>, post:Vec<(String,usize)>, post_ram:mystery_gift_game::RamExecution,
    rival_flags:u16, active:bool,
}

pub(super) fn statements(label:&str)->Option<&'static [firered_data::object_scripts::Stmt]> {
    #[cfg(target_os = "none")]
    {
        return firered_data::object_scripts::trainer_common_statements(label);
    }
    #[cfg(not(target_os = "none"))]
    {
    static BLOCKS:OnceLock<HashMap<&'static str,Vec<firered_data::object_scripts::Stmt>>>=OnceLock::new();
    BLOCKS.get_or_init(|| {
        let source=include_str!("../../../../assets/trainer_common_native/trainer_battle.inc");
        let mut out:HashMap<&'static str,Vec<firered_data::object_scripts::Stmt>>=HashMap::new();
        let mut current:Option<&'static str>=None;
        for raw in source.lines() {
            let line=raw.split('@').next().unwrap().trim();
            if line.is_empty(){continue;}
            if let Some(label)=line.strip_suffix("::") {
                // Assembly falls through a label. The compiled representation
                // uses an explicit jump at that same zero-cost boundary.
                if let Some(previous)=current {
                    let rows=out.get_mut(previous).unwrap();
                    if !previous.starts_with("Movement_") && rows.last().is_some_and(|s|
                        !matches!(s.cmd,"goto"|"end"|"return"|"gotopostbattlescript"|"gotobeatenscript")) {
                        rows.push(firered_data::object_scripts::Stmt::from_vec("goto", vec![label]));
                    }
                }
                out.insert(label,Vec::new());current=Some(label);continue;
            }
            let Some(label)=current else {continue;};
            let (cmd,rest)=line.split_once(char::is_whitespace).unwrap_or((line,""));
            let args=rest.split(',').map(str::trim).filter(|s|!s.is_empty()).collect();
            out.get_mut(label).unwrap().push(firered_data::object_scripts::Stmt::from_vec(cmd,args));
        }out
    }).get(label).map(Vec::as_slice)
    }
}

impl FireRedGame {
    pub(super) fn trainer_common_active(&self,run:&ScriptRun)->bool {
        self.trainer_common.as_ref().is_some_and(|c|c.active&&c.root==run.label)
    }
    fn configure_trainer_common(&mut self,run:&mut ScriptRun,command:&str,args:&[&str])->ScriptFlow {
        let arg=|n:usize|args.get(n).copied().unwrap_or("");
        let base=arg(0).trim_start_matches("TRAINER_").to_string();
        let beaten=Self::trainer_event_script(command,args);
        let mode=match command {
            "trainerbattle_single"=>if beaten.is_none(){0}else if arg(4)=="NO_MUSIC"||arg(4)=="FALSE"{1}else{2},
            "trainerbattle_double"=>if beaten.is_none(){4}else if arg(5)=="NO_MUSIC"||arg(5)=="FALSE"{8}else{6},
            "trainerbattle_no_intro"=>3,"trainerbattle_rematch"=>5,
            "trainerbattle_rematch_double"=>7,"trainerbattle_earlyrival"=>9,_=>unreachable!(),
        };
        let entry=match mode {3|9=>"EventScript_DoNoIntroTrainerBattle",4|6|8=>"EventScript_TryDoDoubleTrainerBattle",
            5=>"EventScript_TryDoRematchBattle",7=>"EventScript_TryDoDoubleRematchBattle",
            _=>"EventScript_TryDoNormalTrainerBattle"};
        if matches!(mode,5|7) {
            if let Some(recording)=&mut self.quest_log_recording {recording.finish(&mut self.quest_log);}
        }
        let opponent=if matches!(mode,5|7) {self.native_rematch_opponent(&base).unwrap_or_else(||base.clone())}else{base.clone()};
        let context=Context {root:run.label.clone(),mode,base:base.clone(),opponent,
            intro:(!matches!(mode,3|9)).then(||arg(1).into()),
            defeat:arg(if mode==3{1}else{2}).into(),
            victory:(mode==9).then(||arg(3).into()),
            cannot:matches!(mode,4|6|7|8).then(||arg(3).into()),beaten,
            post:run.frames.clone(),post_ram:run.ram.clone(),
            rival_flags:if mode==9{self.token_value(arg(1))}else{0},active:true};
        self.pending_defeat_text=None;self.pending_victory_text=None;self.battle_end_script=None;
        self.trainer_common=Some(Box::new(context));
        run.last_trainer=Some(Self::base_trainer_id(&base));
        run.ram.pc=None;
        if let Some(frame)=run.frames.last_mut(){*frame=(entry.into(),0);}else{run.frames.push((entry.into(),0));}
        ScriptFlow::Continue
    }
    pub(super) fn setup_trainer_approach_script(&mut self,npc:usize)->bool {
        let root=self.npcs[npc].script.clone();
        let Some(stmt)=self.native_script_source(&root).and_then(|s|s.stmts.get(root.as_str()))
            .and_then(|rows|rows.first()).cloned() else {return false;};
        if !matches!(stmt.cmd,"trainerbattle_single"|"trainerbattle_double"|"trainerbattle_no_intro"|
            "trainerbattle_rematch"|"trainerbattle_rematch_double"|"trainerbattle_earlyrival") {return false;}
        let previous=self.cb1_script_setup_only;self.cb1_script_setup_only=true;
        let started=self.start_script(&root,Some(npc));self.cb1_script_setup_only=previous;
        if !started {return false;}
        let mut run=self.script_run.take().unwrap();
        run.frames=vec![(root,1)]; // original macro's post-battle return pointer
        self.configure_trainer_common(&mut run,stmt.cmd,&stmt.args);
        run.frames=vec![("EventScript_DoTrainerBattleFromApproach".into(),0)];
        self.script_run=Some(run);true
    }
    fn trainer_common_begin_battle(&mut self,run:&mut ScriptRun) {
        let c=self.trainer_common.as_ref().unwrap();
        let (opponent,base,mode,flags,defeat,victory)=(c.opponent.clone(),c.base.clone(),c.mode,c.rival_flags,c.defeat.clone(),c.victory.clone());
        let text=|label:&str|self.studio.scene_draft.as_ref().and_then(|d|d.texts.get(label)).map(String::as_str)
            .or_else(||firered_data::text_lines::line(label)).map(|s|self.expand_text(s));
        let defeat_text=text(&defeat);let victory_text=victory.as_deref().and_then(text);
        self.pending_defeat_text=defeat_text;self.pending_victory_text=victory_text;
        if mode==9 {self.early_rival_battle=Some((opponent.clone(),flags));}
        self.start_trainer_battle(&opponent);
        if matches!(mode,5|7) {
            self.active_rematch_base=Some(base);
            self.rematch_battle_callback=self.battle.is_some()||self.double_battle.is_some();
        }
        run.last_trainer=Some(Self::base_trainer_id(&opponent));
    }
    fn trainer_common_music(&mut self) {
        let c=self.trainer_common.as_ref().unwrap();
        if self.quest_log_state()==2||matches!(c.mode,1|8){return;}
        let song = firered_data::static_catalogs::trainer_encounter_music(&c.opponent)
            .or_else(|| firered_data::static_catalogs::trainer_encounter_music(&c.base))
            .map(str::to_string)
            .or_else(||self.studio.scene_draft.as_ref().and_then(|d|d.trainers.iter().find(|t|t.id==c.opponent))
                .map(|t|firered_data::trainer_tower::encounter_music(&t.class).to_string()));
        if let Some(id)=song.as_deref().and_then(firered_data::sfx::id_of){self.sfx.bgm(id);}
        else {self.note_script_gap("trainer encounter music lacks original row");}
    }
    fn trainer_common_set_movement(&mut self) {
        let Some(ObjectSlotOwner::Npc(i))=self.selected_object_event() else{return;};
        let n=&mut self.npcs[i];
        n.movement_type=match n.facing {Direction::Down=>"MOVEMENT_TYPE_FACE_DOWN",Direction::Up=>"MOVEMENT_TYPE_FACE_UP",
            Direction::Left=>"MOVEMENT_TYPE_FACE_LEFT",Direction::Right=>"MOVEMENT_TYPE_FACE_RIGHT"}.into();
        n.movement=NpcMovement::Fixed;n.route_idx=0;n.trainer_idle=None;n.trainer_face_pending=None;
        if let Some(slot)=self.object_slot_for(ObjectSlotOwner::Npc(i)){self.object_copyable_movements[slot]=0;}
    }
    pub(super) fn trainer_common_command(&mut self,run:&mut ScriptRun,command:&str,args:&[&str])->Option<ScriptFlow> {
        if matches!(command,"trainerbattle_single"|"trainerbattle_double"|"trainerbattle_no_intro"|
            "trainerbattle_rematch"|"trainerbattle_rematch_double"|"trainerbattle_earlyrival") {
            return Some(self.configure_trainer_common(run,command,args));
        }
        if !self.trainer_common_active(run){return None;}
        let arg=|n:usize|args.get(n).copied().unwrap_or("");
        match command {
            "gotopostbattlescript"|"gotobeatenscript"=>{
                let c=self.trainer_common.as_mut().unwrap();
                run.frames=c.post.clone();run.ram=c.post_ram.clone();c.active=false;
                if command=="gotobeatenscript" {
                    // A null original beaten pointer goes to TestSignpostMsg;
                    // valid continue macros supply their own compiled target.
                    let label=c.beaten.as_deref().unwrap_or("EventScript_TestSignpostMsg");
                    run.ram.pc=None;
                    if let Some(frame)=run.frames.last_mut(){*frame=(label.into(),0);}else{run.frames.push((label.into(),0));}
                }
                Some(ScriptFlow::Continue)
            },
            "dotrainerbattle"=>{
                self.trainer_common_begin_battle(run);
                run.wait=ScriptWait::Battle(self.trainer_common.as_ref().unwrap().opponent.clone());
                Some(ScriptFlow::Wait)
            },
            "waitstate" if self.sight_anim.as_ref().is_some_and(|s|s.task.is_some())=>{
                run.wait=ScriptWait::TrainerApproach;Some(ScriptFlow::Wait)
            },
            "waitstate" if matches!(self.trainer_common.as_ref().unwrap().mode,5|7)=>{
                run.wait=ScriptWait::Battle(self.trainer_common.as_ref().unwrap().opponent.clone());Some(ScriptFlow::Wait)
            },
            "specialvar"=>{
                let c=self.trainer_common.as_ref().unwrap();
                let value=match arg(1) {
                    "Script_HasTrainerBeenFought"=>u16::from(self.defeated_trainers.contains(&c.opponent)),
                    "GetTrainerBattleMode"=>c.mode,
                    "IsTrainerReadyForRematch"=>u16::from(self.trainer_ready_for_rematch(&c.base,self.rematch_local_id(run.owner))),
                    _=>return None,
                };
                self.vars.set(arg(0),value);Some(ScriptFlow::Continue)
            },
            "special"=>{
                match arg(0) {
                    "ShowTrainerIntroSpeech"|"ShowTrainerCantBattleSpeech"=>{
                        let c=self.trainer_common.as_ref().unwrap();
                        let label=if arg(0)=="ShowTrainerIntroSpeech"{c.intro.clone()}else{c.cannot.clone()};
                        let label=label.unwrap_or_else(||"gString_Dummy".into());
                        return self.legacy_field_message_command(run,"message",&[&label]);
                    },
                    "EndTrainerApproach"=>self.start_native_trainer_approach(),
                    "PlayTrainerEncounterMusic"=>self.trainer_common_music(),
                    "SetUpTrainerMovement"=>self.trainer_common_set_movement(),
                    "HasEnoughMonsForDoubleBattle"=>{
                        self.vars.set("VAR_RESULT",firered_data::battle::party::doubles_state(&self.party) as u16);
                    },
                    "StartRematchBattle"=>self.trainer_common_begin_battle(run),
                    "SetBattledTrainerFlag"=>{
                        let tid=self.trainer_common.as_ref().unwrap().opponent.clone();
                        if !self.defeated_trainers.contains(&tid){self.defeated_trainers.push(tid);self.blocked_gates.clear();}
                    },
                    _=>return None,
                }
                Some(ScriptFlow::Continue)
            },_=>None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::tests::{game_on,field029_text_step,field082_registered_text};
    fn idle(g:&mut FireRedGame){g.update(&InputState::new());}
    fn fresh_a(g:&mut FireRedGame){idle(g);let mut key=InputState::new();key.press(GbButton::A);g.update(&key);}
    fn until_button(g:&mut FireRedGame,source:&str) {
        let mut saw_source=false;
        for _ in 0..2400 {
            assert!(g.trainer_intro.is_none()&&g.battle.is_none()&&g.double_battle.is_none(),"battle cannot start before original intro acknowledgement");
            assert!(g.legacy_field_text.fault.is_none(),"{:?}",g.legacy_field_text.fault);
            let message=g.native_field_message.debug();
            saw_source|=message["source"]==source;
            assert!(g.dialogue.is_none(),"original trainer speech uses the shared raw printer");
            if g.script_run.as_ref().is_some_and(|r|r.wait==ScriptWait::Button) {
                assert!(saw_source);return;
            }
            field029_text_step(g);
        }panic!("trainer intro did not reach the real waitbuttonpress: {:?}",g.debug_state());
    }
    #[test]
    fn blaine_original_intro_precedes_transition_and_requires_a_new_acknowledgement() {
        init_keys();let mut g=game_on("CinnabarIsland_Gym",5,5);g.set_player_facing(Direction::Up);
        fresh_a(&mut g);
        assert!(g.trainer_intro.is_none());
        until_button(&mut g,"CinnabarIsland_Gym_Text_BlaineIntro");
        assert!(!g.has_flag("FLAG_BADGE07_GET"));assert!(g.script_lock);
        let i=g.npcs.iter().position(|n|n.script=="CinnabarIsland_Gym_EventScript_Blaine").unwrap();
        assert_eq!(g.npcs[i].facing,Direction::Down);
        assert_eq!(g.npcs[i].movement_type,"MOVEMENT_TYPE_FACE_DOWN");
        assert!(field082_registered_text(&g).unwrap().contains("BLAINE"));
        // Released idles never acknowledge the terminal script button wait.
        for _ in 0..20 {idle(&mut g);assert!(g.trainer_intro.is_none());}
        fresh_a(&mut g);
        assert_eq!(g.script_run.as_ref().unwrap().wait,ScriptWait::None);
        assert!(g.trainer_intro.is_none(),"successful native poll restores bytecode only");
        idle(&mut g);
        assert!(g.trainer_intro.is_some()&&g.battle.is_some());
        assert!(matches!(g.script_run.as_ref().unwrap().wait,ScriptWait::Battle(_)));
        assert!(g.dialogue.is_none());
    }
    #[test]
    fn defeated_trainer_still_runs_lock_face_reveal_wait_before_post_script() {
        init_keys();let mut g=game_on("CinnabarIsland_Gym",5,5);g.set_player_facing(Direction::Up);
        g.defeated_trainers.push("LEADER_BLAINE".into());g.set_flag("FLAG_GOT_TM38_FROM_BLAINE");
        let i=g.npcs.iter().position(|n|n.script=="CinnabarIsland_Gym_EventScript_Blaine").unwrap();
        g.npcs[i].set_facing(Direction::Left);
        fresh_a(&mut g);let mut saw_freeze=false;let mut saw_movement_wait=false;
        for _ in 0..120 {
            assert!(g.trainer_intro.is_none()&&g.battle.is_none());
            if let Some(run)=&g.script_run {
                saw_freeze|=matches!(run.wait,ScriptWait::Freeze {..});
                saw_movement_wait|=matches!(run.wait,ScriptWait::Movement {..});
            }
            if g.native_field_message.debug()["source"]=="CinnabarIsland_Gym_Text_BlainePostBattle"{break;}
            idle(&mut g);
        }
        assert!(saw_freeze&&saw_movement_wait,"real common prefix yields at both native waits");
        assert_eq!(g.npcs[i].facing,Direction::Down);
        assert_eq!(g.native_field_message.debug()["source"],"CinnabarIsland_Gym_Text_BlainePostBattle");
        assert!(g.script_lock);assert!(g.dialogue.is_none());assert_eq!(g.bag.count("TM38"),0);
    }
    #[test]
    fn double_refusal_uses_original_shared_speech_and_does_not_enter_battle() {
        for kind in 0..4 {
            init_keys();
            let mut g = game_on("Route12", 14, 40);
            if kind > 0 {
                let mut other = g.party[0].clone();
                match kind {
                    1 => other.is_egg = true,
                    2 => other.is_bad_egg = true,
                    _ => other.hp = 0,
                }
                g.party.push(other);
            }
            let i = g.npcs.iter().position(|n| n.script == "Route12_EventScript_Jes").unwrap();
            g.select_object_event(i);
            assert!(g.start_object_script("Route12_EventScript_Jes", Some(i)));
            until_button(&mut g, "Route12_Text_JesNotEnoughMons");
            assert_eq!(g.vars.get("VAR_RESULT"), if kind == 0 { 1 } else { 2 });
            fresh_a(&mut g);
            idle(&mut g);
            assert!(g.script_run.is_none());
            assert!(!g.script_lock);
            assert!(g.battle.is_none() && g.double_battle.is_none());
        }
    }
    #[test]
    fn all_ten_macro_modes_keep_original_common_entry_and_return_addresses() {
        for (cmd,args,mode,entry) in [
            ("trainerbattle_single",vec!["TRAINER_LEADER_BLAINE","I","D"],0,"EventScript_TryDoNormalTrainerBattle"),
            ("trainerbattle_single",vec!["TRAINER_LEADER_BLAINE","I","D","B","NO_MUSIC"],1,"EventScript_TryDoNormalTrainerBattle"),
            ("trainerbattle_single",vec!["TRAINER_LEADER_BLAINE","I","D","B"],2,"EventScript_TryDoNormalTrainerBattle"),
            ("trainerbattle_no_intro",vec!["TRAINER_LEADER_BLAINE","D"],3,"EventScript_DoNoIntroTrainerBattle"),
            ("trainerbattle_double",vec!["TRAINER_LEADER_BLAINE","I","D","C"],4,"EventScript_TryDoDoubleTrainerBattle"),
            ("trainerbattle_rematch",vec!["TRAINER_LEADER_BLAINE","I","D"],5,"EventScript_TryDoRematchBattle"),
            ("trainerbattle_double",vec!["TRAINER_LEADER_BLAINE","I","D","C","B"],6,"EventScript_TryDoDoubleTrainerBattle"),
            ("trainerbattle_rematch_double",vec!["TRAINER_LEADER_BLAINE","I","D","C"],7,"EventScript_TryDoDoubleRematchBattle"),
            ("trainerbattle_double",vec!["TRAINER_LEADER_BLAINE","I","D","C","B","NO_MUSIC"],8,"EventScript_TryDoDoubleTrainerBattle"),
            ("trainerbattle_earlyrival",vec!["TRAINER_LEADER_BLAINE","1","D","V"],9,"EventScript_DoNoIntroTrainerBattle"),
        ] {
            let mut g=game_on("CinnabarIsland_Gym",5,5);
            let mut run=ScriptRun {ram:Default::default(),engine:ScriptEngine::Legacy,label:"CinnabarIsland_Gym_EventScript_Blaine".into(),
                owner:None,frames:vec![("CinnabarIsland_Gym_EventScript_Blaine".into(),2)],last_trainer:None,text_pointer:None,wait:ScriptWait::None,delay:0};
            assert!(matches!(g.trainer_common_command(&mut run,cmd,&args),Some(ScriptFlow::Continue)));
            let c=g.trainer_common.as_ref().unwrap();assert_eq!(c.mode,mode);assert_eq!(run.frames.last().unwrap().0,entry);
            assert_eq!(c.post,vec![("CinnabarIsland_Gym_EventScript_Blaine".into(),2)]);
            assert_eq!(c.defeat,"D");assert_eq!(c.intro.is_none(),matches!(mode,3|9));assert!(g.battle.is_none());
            assert!(matches!(g.trainer_common_command(&mut run,"gotopostbattlescript",&[]),Some(ScriptFlow::Continue)));
            assert_eq!(run.frames,vec![("CinnabarIsland_Gym_EventScript_Blaine".into(),2)]);
            assert!(!g.trainer_common_active(&run));
        }
    }
}
