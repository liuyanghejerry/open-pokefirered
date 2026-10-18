//! One selected action and its current effect-script entry. Values are owned
//! across ResumeCalledAction, never reconstructed from a displayed move name.
use super::*;
pub(super) const ALLOW_NO_PP:u32=1<<23;
pub(super) const ATTACKSTRING_PRINTED:u32=1<<10;
pub(super) const OBEYS:u32=1<<25;
pub(super) const DISOBEDIENT_MOVE:u32=1<<21;
pub(super) const SWAP_ATTACKER_TARGET:u32=1<<12;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Canceller { Fresh, Complete }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Entry { Selected, Called, Replay }
/// Controller output, captured before either action executes. A move name
/// cannot recover this physical position after another action changes cells.
#[derive(Clone,Copy,Debug)]
pub(super) struct SelectedAction {
    pub slot:Option<usize>,
    pub target:usize,
    pub no_valid_moves:bool,
}
#[derive(Clone,Debug)]
pub(super) struct ActionContext {
    pub player:bool,
    /// Original input selection remains stable; native ChosenMove can become UNAVAILABLE.
    pub chosen:String,
    pub native_chosen:Option<String>,
    pub chosen_slot:Option<usize>,
    pub native_chosen_slot:Option<usize>,
    pub jump_called_updates_chosen:bool,
    pub current:String,
    pub called:Option<String>,
    pub metronome_after_animation:bool,
    pub current_slot:Option<usize>,
    pub target:usize,
    pub marker:u32,
    pub canceller:Canceller,
    pub entry:Entry,
    pub obeyed:bool,
    pub pp_executed:bool,
    pub call_pending:bool,
    pub called_from_sleep_talk:bool,
    pub not_first_strike:bool,
    pub last_used_ability:u8,
    pub protected:bool,
    pub present_power:Option<u16>,
    pub present_damage:Option<present::Damage>,
}
impl ActionContext {
    pub fn selected(b:&Battle,player:bool,name:String,replay:bool)->Self {
        let mon=if player{&b.player}else{&b.enemy};
        // Actual physical menu keeps its chosen slot. The public name-only
        // planning API has no duplicate-slot argument and uses its first match.
        let slot=if player&&mon.moves.get(b.move_cursor).is_some_and(|(n,_)|n==&name){Some(b.move_cursor)}
            else{mon.moves.iter().position(|(n,_)|n==&name)};
        let raw=b.studio_moves.get(&name).map(|(m,_)|m)
            .or_else(||Pokedex::shared().move_(&name)).map_or(0,|m|m.target);
        let actor=usize::from(!player);
        Self::with_selection(b,player,name,replay,slot,if matches!(raw,2|16){actor}else{actor^1})
    }
    fn with_selection(b:&Battle,player:bool,name:String,replay:bool,slot:Option<usize>,target:usize)->Self {
        Self {player,chosen:name.clone(),native_chosen:Some(name.clone()),chosen_slot:slot,native_chosen_slot:slot,jump_called_updates_chosen:false,current:name,called:None,metronome_after_animation:false,current_slot:slot,
            target,
            marker:if replay{native_pp::NO_PP|ATTACKSTRING_PRINTED|ALLOW_NO_PP}else{0},
            canceller:if replay{Canceller::Complete}else{Canceller::Fresh},
            entry:if replay{Entry::Replay}else{Entry::Selected},obeyed:false,
            pp_executed:false,call_pending:false,called_from_sleep_talk:false,not_first_strike:false,last_used_ability:b.native_last_used_ability,protected:false,present_power:None,present_damage:None}
    }
    pub fn selected_input(b:&Battle,player:bool,name:String,input:SelectedAction)->Self {
        Self::with_selection(b,player,name,false,input.slot,input.target)
    }
    /// Original HandleAction_UseMove, battle_main.c:3980-4022. Only the
    /// fresh selected action enters here: called scripts and interceptions
    /// retain their current context and never re-read Encore or controller PC.
    pub fn begin_selected_execution(&mut self,b:&mut Battle,dex:&Pokedex,input:SelectedAction) {
        let mut slot=input.slot;
        let mut retarget=false;
        let current=if input.no_valid_moves {
            self.marker|=native_pp::NO_PP;retarget=true;"STRUGGLE".to_string()
        } else if let Some(locked)=b.locked_action_move(self.player) {
            locked.to_string()
        } else if let Some((encored,_))=if self.player {b.player_encore.clone()}else {b.enemy_encore.clone()} {
            let pos=if self.player {b.player_encore_pos}else {b.enemy_encore_pos};
            slot=Some(pos);
            let mon=if self.player {&b.player}else {&b.enemy};
            let at_pos=mon.moves.get(pos).map(|(name,_)|name.as_str()).unwrap_or("NONE").to_string();
            if at_pos!=encored {
                // The overwritten slot is still executed. This is the only
                // Encore expiry that resets encoredMovePos; ordinary end-turn
                // expiry keeps that byte and encoreTimerStartValue intact.
                if self.player {b.player_encore=None;b.player_encore_pos=0;}
                else {b.enemy_encore=None;b.enemy_encore_pos=0;}
            }
            retarget=true;at_pos
        } else if let Some(at_pos)=slot.and_then(|pos|if self.player {b.player.moves.get(pos)}else {b.enemy.moves.get(pos)}) {
            retarget=at_pos.0!=self.chosen;at_pos.0.clone()
        } else {self.chosen.clone()};
        self.native_chosen=Some(current.clone());self.current=current;
        self.native_chosen_slot=slot;self.current_slot=slot;
        if retarget {
            if let Some(mv)=dex.move_(&self.current) {self.target=move_target(b,self.player,mv);}
        }
        self.last_used_ability=b.native_last_used_ability;
    }
    pub fn pp(&mut self,b:&mut Battle,mv:&firered_data::MoveData,ignore_pressure:bool) {
        if self.pp_executed{return;}
        if let Some(slot)=self.current_slot {
            // gCurrMovePos survives an interception. The new attacker can
            // have no host Vec entry at that physical slot: native still
            // has four slots, and its empty slot passes ppreduce with PP0.
            let result=b.reduce_pp_at(self.player,slot,self.target,mv.target,self.marker,ignore_pressure,self.not_first_strike)
                .or_else(||(self.entry==Entry::Replay&&slot<4).then(|| {
                    let battlers=[native_pp::Battler {pressure:b.player.ability.as_deref()==Some("PRESSURE"),side:0},
                        native_pp::Battler {pressure:b.enemy.ability.as_deref()==Some("PRESSURE"),side:1}];
                    native_pp::command(native_pp::Request {battlers:&battlers,attacker:usize::from(!self.player),
                        target:self.target,move_target:mv.target,slot:slot as u8,pp:0,permanent:false,ignore_pressure,
                        hit_marker:self.marker,controller_exec:0,not_first_strike:self.not_first_strike})
                }));
            if let Some(r)=result {
                if !ignore_pressure&&matches!(mv.target,8|32|64)&&!b.safari {
                    let actor=if self.player{&b.player}else{&b.enemy};
                    self.last_used_ability=ability_id(actor.ability.as_deref());
                    if r.pressure_count!=0{self.last_used_ability=46;}
                    b.native_last_used_ability=self.last_used_ability;
                }
                self.marker=r.marker;self.not_first_strike=r.not_first_strike;
                self.pp_executed=r.advanced;
            }
        } else {
            // STRUGGLE has no stored move. Its original script has NO_PP.
            self.marker&=!native_pp::NO_PP;self.pp_executed=true;
        }
    }
    pub fn current_has_no_pp(&self,b:&Battle)->bool {
        self.current!="STRUGGLE"&&self.marker&(ALLOW_NO_PP|native_pp::NO_ATTACK_STRING)==0
            &&b.multi_turn_move(self.player).is_none()
            &&self.current_slot.and_then(|i|if self.player{b.player.moves.get(i)}else{b.enemy.moves.get(i)}).is_some_and(|(_,pp)|*pp==0)
    }
    pub fn set_called(&mut self,b:&mut Battle,dex:&Pokedex,name:String,slot:Option<usize>,sleep_talk:bool) {
        self.called=Some(name.clone());
        if sleep_talk {self.current_slot=slot;self.called_from_sleep_talk=true;}
        self.marker&=!ATTACKSTRING_PRINTED;
        self.target=move_target(b,self.player,dex.move_(&name).expect("called move exists"));
        self.last_used_ability=b.native_last_used_ability;
        self.call_pending=true;self.pp_executed=false;
    }
    /// Cmd_jumptocalledmove(TRUE), after the caller animation. The chooser
    /// has already written CalledMove/current slot/target but not CurrentMove.
    pub fn activate_called(&mut self) {
        if let Some(name)=self.called.take(){
            if self.jump_called_updates_chosen {self.native_chosen=Some(name.clone());self.jump_called_updates_chosen=false;}
            self.current=name;self.entry=Entry::Called;self.pp_executed=false;
        }
    }
    /// IsMonDisobedient random selection returns2 before Snatch/Protect. It
    /// writes both native positions/CalledMove/target now, not Current/Chosen.
    /// The real ignored-orders text owner precedes jump0 on the next script entry.
    pub fn disobedient_called(&mut self,b:&mut Battle,dex:&Pokedex,slot:usize) {
        let name=if self.player {&b.player.moves[slot].0}else{&b.enemy.moves[slot].0}.clone();
        self.current_slot=Some(slot);self.native_chosen_slot=Some(slot);
        self.called=Some(name.clone());self.target=move_target(b,self.player,dex.move_(&name).expect("valid disobedient move"));
        self.last_used_ability=b.native_last_used_ability;
        self.jump_called_updates_chosen=true;self.call_pending=true;self.pp_executed=false;
        self.canceller=Canceller::Complete;self.obeyed=true;
        self.marker|=OBEYS|DISOBEDIENT_MOVE;
        b.current_move_obeyed=true;
    }
    pub fn attack_string(&mut self,b:&Battle)->Vec<Step> {
        if self.marker&(native_pp::NO_ATTACK_STRING|ATTACKSTRING_PRINTED)!=0{return Vec::new();}
        self.marker|=ATTACKSTRING_PRINTED;
        let actor=if self.player{b.player.display_name().to_string()}else{b.foe_name()};
        vec![Step::ShowTextPage(format!("{actor} used"),format!("{}!",b.move_label(&self.current)))]
    }
    pub fn chosen_unavailable(&mut self) {self.native_chosen=None;}

    fn replay(&mut self) {
        self.marker|=native_pp::NO_PP|ATTACKSTRING_PRINTED|ALLOW_NO_PP;
        self.entry=Entry::Replay;self.canceller=Canceller::Complete;
        self.pp_executed=false;self.call_pending=true;self.protected=false;
    }

    /// VARIOUS_SET_MAGIC_COAT_TARGET changes the current attacker/target,
    /// without replacing gChosenMove, the original positions or OBEYS.
    pub fn magic_coat_handoff(&mut self) {
        let old_attacker=usize::from(!self.player);
        self.player=self.target==0;self.target=old_attacker;
        self.replay();
    }

    /// Cmd_snatchsetbattlers followed by swapattackerwithtarget. For a
    /// self-target effect both ids become the thief; otherwise the target
    /// becomes the dispossessed attacker. The swap marker is consumed only
    /// at MOVEEND_UPDATE_LAST_MOVES, after Choice has read the thief.
    pub fn snatch_handoff(&mut self,thief_player:bool) {
        let old_attacker=usize::from(!self.player);
        let thief=usize::from(!thief_player);
        self.target=if self.target==old_attacker {thief}else {old_attacker};
        self.player=thief_player;self.marker^=SWAP_ATTACKER_TARGET;
        self.replay();
    }

    pub fn finish(&self,b:&mut Battle) {
        let chosen=self.native_chosen.as_deref().unwrap_or("UNAVAILABLE");
        // MOVEEND_CHOICE_MOVE runs before UPDATE_LAST_MOVES can swap the
        // ids back. It uses the current attacker and the original chosen
        // move, including a caller such as Sleep Talk.
        let actor=if self.player{&b.player}else{&b.enemy};
        let lock=if self.player{&mut b.player_choiced}else{&mut b.enemy_choiced};
        if self.obeyed&&actor.held_behavior()==Some("CHOICE_BAND")&&chosen!="STRUGGLE"
            &&(lock.is_none()||lock.as_deref().is_some_and(|n|matches!(n,"NONE"|"UNAVAILABLE")))&&chosen!="BATON_PASS" { *lock=Some(chosen.to_string()); }
        if lock.as_ref().is_some_and(|n|!actor.moves.iter().any(|(m,_)|m==n)){*lock=None;}
        let last_player=if self.marker&SWAP_ATTACKER_TARGET!=0 {self.target==0}else {self.player};
        if self.marker&ATTACKSTRING_PRINTED!=0 {
            if last_player{b.player_last_printed_move=Some(chosen.to_string());}
            else{b.enemy_last_printed_move=Some(chosen.to_string());}
        }
        if last_player{b.player_last_move=self.obeyed.then(||chosen.to_string());}
        else{b.enemy_last_move=self.obeyed.then(||chosen.to_string());}
    }
}
/// GetMoveTarget in the current two-battler host. SELECTED performs the same
/// rejection draws; self and DEPENDS/BOTH/FOES/RANDOM classes retain source
/// behavior. Full doubles redirect/absent side services stay their own owner.
pub(super) fn move_target(b:&mut Battle,player:bool,mv:&firered_data::MoveData)->usize {
    let actor=usize::from(!player);
    match mv.target {
        0=>{
            let target=loop{let i=b.rng.next(2)as usize;if i!=actor{break i;}};
            if mv.move_type=="TYPE_ELECTRIC"&&!b.safari {
                let own=if player{&b.player}else{&b.enemy};let other=if player{&b.enemy}else{&b.player};
                b.native_last_used_ability=if other.ability.as_deref()==Some("LIGHTNING_ROD"){31}else{ability_id(own.ability.as_deref())};
            }
            target
        },
        2|16=>actor,
        1|4|8|32|64=>actor^1,
        _=>0,
    }
}
pub(super) fn sleep_talk_mask(b:&Battle,dex:&Pokedex,player:bool)->u8 {
    let mon=if player{&b.player}else{&b.enemy};let mut bits=0;
    for slot in 0..4 {
        let invalid=mon.moves.get(slot).is_none_or(|(name,pp)|{
            firered_data::battle::invalid_for_sleep_talk_or_assist(name)
                ||matches!(name.as_str(),"FOCUS_PUNCH"|"UPROAR")
                ||dex.move_(name).is_none_or(|m|firered_data::battle::is_two_turn_move(&m.effect)
                    ||b.move_limited_with_pp(player,name,*pp,m,false))
        });
        if invalid{bits|=1<<slot;}
    }
    bits
}
/// CheckMoveLimitations(initialMask = bit[current actual slot], ALL).
/// Only that position is excluded; another slot containing the same move name
/// remains eligible unless an original limitation independently excludes it.
pub(super) fn disobedience_mask(b:&Battle,dex:&Pokedex,ctx:&ActionContext)->u8 {
    let mon=if ctx.player {&b.player}else{&b.enemy};
    let mut mask=ctx.current_slot.map_or(0,|slot|1u8<<slot);
    for slot in 0..4 {
        let unavailable=mon.moves.get(slot).is_none_or(|(name,pp)|
            name=="NONE"||dex.move_(name).is_none_or(|mv|b.move_limited_with_pp(ctx.player,name,*pp,mv,true)));
        if unavailable {mask|=1<<slot;}
    }
    mask
}
pub(super) fn choose_sleep_talk(b:&mut Battle,dex:&Pokedex,ctx:&mut ActionContext)->bool {
    let mask=sleep_talk_mask(b,dex,ctx.player);
    if mask==15{return false;}
    let slot=loop{let i=b.rng.next(4)as usize;if mask&(1<<i)==0{break i;}};
    let name=if ctx.player{&b.player.moves[slot].0}else{&b.enemy.moves[slot].0}.clone();
    ctx.set_called(b,dex,name,Some(slot),true);true
}
/// Called scripts re-enter Cmd_attackcanceler with the *completed* tracker:
/// no second primary/confusion gate, but outer ability/current-slot-PP remain.
pub(super) fn called_cancel(b:&mut Battle,ctx:&mut ActionContext,mv:&firered_data::MoveData,steps:&mut Vec<Step>)->bool {
    if b.outcome.is_some(){return true;}
    let hp=if ctx.player{b.player.hp}else{b.enemy.hp};
    if hp==0&&ctx.marker&native_pp::NO_ATTACK_STRING==0{return true;}
    if soundproof_blocks(b,ctx,mv,steps){return true;}
    if ctx.current_has_no_pp(b) {
        let actor=if ctx.player{b.player.display_name().to_string()}else{b.foe_name()};
        steps.extend(ctx.attack_string(b));
        steps.push(Step::ShowText("But there was no PP left for the move!".into()));return true;
    }
    ctx.marker&=!ALLOW_NO_PP;false
}

pub(super) fn ability_id(name:Option<&str>)->u8 {
    match name {
        Some("NONE")=>0,
        Some("STENCH")=>1,
        Some("DRIZZLE")=>2,
        Some("SPEED_BOOST")=>3,
        Some("BATTLE_ARMOR")=>4,
        Some("STURDY")=>5,
        Some("DAMP")=>6,
        Some("LIMBER")=>7,
        Some("SAND_VEIL")=>8,
        Some("STATIC")=>9,
        Some("VOLT_ABSORB")=>10,
        Some("WATER_ABSORB")=>11,
        Some("OBLIVIOUS")=>12,
        Some("CLOUD_NINE")=>13,
        Some("COMPOUND_EYES")=>14,
        Some("INSOMNIA")=>15,
        Some("COLOR_CHANGE")=>16,
        Some("IMMUNITY")=>17,
        Some("FLASH_FIRE")=>18,
        Some("SHIELD_DUST")=>19,
        Some("OWN_TEMPO")=>20,
        Some("SUCTION_CUPS")=>21,
        Some("INTIMIDATE")=>22,
        Some("SHADOW_TAG")=>23,
        Some("ROUGH_SKIN")=>24,
        Some("WONDER_GUARD")=>25,
        Some("LEVITATE")=>26,
        Some("EFFECT_SPORE")=>27,
        Some("SYNCHRONIZE")=>28,
        Some("CLEAR_BODY")=>29,
        Some("NATURAL_CURE")=>30,
        Some("LIGHTNING_ROD")=>31,
        Some("SERENE_GRACE")=>32,
        Some("SWIFT_SWIM")=>33,
        Some("CHLOROPHYLL")=>34,
        Some("ILLUMINATE")=>35,
        Some("TRACE")=>36,
        Some("HUGE_POWER")=>37,
        Some("POISON_POINT")=>38,
        Some("INNER_FOCUS")=>39,
        Some("MAGMA_ARMOR")=>40,
        Some("WATER_VEIL")=>41,
        Some("MAGNET_PULL")=>42,
        Some("SOUNDPROOF")=>43,
        Some("RAIN_DISH")=>44,
        Some("SAND_STREAM")=>45,
        Some("PRESSURE")=>46,
        Some("THICK_FAT")=>47,
        Some("EARLY_BIRD")=>48,
        Some("FLAME_BODY")=>49,
        Some("RUN_AWAY")=>50,
        Some("KEEN_EYE")=>51,
        Some("HYPER_CUTTER")=>52,
        Some("PICKUP")=>53,
        Some("TRUANT")=>54,
        Some("HUSTLE")=>55,
        Some("CUTE_CHARM")=>56,
        Some("PLUS")=>57,
        Some("MINUS")=>58,
        Some("FORECAST")=>59,
        Some("STICKY_HOLD")=>60,
        Some("SHED_SKIN")=>61,
        Some("GUTS")=>62,
        Some("MARVEL_SCALE")=>63,
        Some("LIQUID_OOZE")=>64,
        Some("OVERGROW")=>65,
        Some("BLAZE")=>66,
        Some("TORRENT")=>67,
        Some("SWARM")=>68,
        Some("ROCK_HEAD")=>69,
        Some("DROUGHT")=>70,
        Some("ARENA_TRAP")=>71,
        Some("VITAL_SPIRIT")=>72,
        Some("WHITE_SMOKE")=>73,
        Some("PURE_POWER")=>74,
        Some("SHELL_ARMOR")=>75,
        Some("CACOPHONY")=>76,
        Some("AIR_LOCK")=>77,
        _=>0,
    }
}

/// Original Cmd_attackcanceler protection predicate. This produces the live
/// target result; effect-specific calculators retain their original ordering
/// before their later accuracy/result branch consumes it.
pub(super) fn protection(b:&Battle,ctx:&ActionContext,mv:&firered_data::MoveData)->bool {
    let target_protect=if ctx.target==0{b.player_protect}else{b.enemy_protect};
    let actor=if ctx.player{&b.player}else{&b.enemy};
    target_protect&&mv.protect_affected&&(mv.name!="CURSE"||actor.type_ids.contains(&7))
        &&(!firered_data::battle::is_two_turn_move(&mv.effect)||b.multi_turn_move(ctx.player).is_some())
}

pub(super) fn soundproof_blocks(b:&mut Battle,ctx:&mut ActionContext,mv:&firered_data::MoveData,steps:&mut Vec<Step>)->bool {
    let target=if ctx.target==0{&b.player}else{&b.enemy};
    if !b.safari{ctx.last_used_ability=ability_id(target.ability.as_deref());b.native_last_used_ability=ctx.last_used_ability;}
    if !is_sound_move(&mv.name)||target.ability.as_deref()!=Some("SOUNDPROOF"){return false;}
    let defender=if ctx.target==0{b.player.display_name().to_string()}else{b.foe_name()};
    if b.multi_turn_move(ctx.player).is_some(){ctx.marker|=native_pp::NO_PP;}
    steps.extend(ctx.attack_string(b));ctx.pp(b,mv,false);
    steps.push(Step::ShowTextPage(format!("{defender}'s SOUNDPROOF"),format!("blocks {}!",b.move_label(&mv.name))));true
}


#[cfg(test)]
mod owned_action_tests {
    use super::*;

    #[test]
    fn native_selected_action_uses_owned_target_label_and_active_pp_without_rng() {
        let mut dex = Pokedex::load();
        let mut move_data = dex.move_("GROWL").unwrap().clone();
        move_data.name = "STUDIO_SELF_SONG".into();
        move_data.display_name = Some("OWNED SONG".into());
        move_data.target = 2;
        move_data.pp = 40;
        dex.apply_move_overrides([move_data.clone()]);
        let mut battle = Battle::new(&dex,
            vec![Mon::new(&dex, "CHARMANDER", 5, &["STUDIO_SELF_SONG"])],
            "RATTATA", 5, 7);
        battle.studio_moves.insert(move_data.name.clone(), (move_data, "GROWL".into()));
        battle.player.pp_ups[0] = 3;
        let rng = (battle.rng.state(), battle.rng.calls());
        let mut action = ActionContext::selected(&battle, true, "STUDIO_SELF_SONG".into(), false);
        assert_eq!(action.target, 0, "the owned self-target flag stays on its user");
        assert!(matches!(action.attack_string(&battle).as_slice(),
            [Step::ShowTextPage(_, text)] if text == "OWNED SONG!"));
        assert_eq!(battle.active_move_info()[0], (64, "TYPE_NORMAL".into()));
        assert_eq!((battle.rng.state(), battle.rng.calls()), rng);
    }
}
