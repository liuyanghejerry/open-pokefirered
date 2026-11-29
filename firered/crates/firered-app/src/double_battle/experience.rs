//! Experience for double battles.

use super::*;

impl DoubleBattle {

    pub(super) fn start_front_learn_event(&mut self) {
        if !matches!(self.phase,DPhase::Resolve) || self.move_learn.is_some() || self.learn_page.is_some() || self.level_box.is_some() {return;}
        let Some(event)=self.learn_events.iter().find(|(p,_)|*p==0).map(|(_,e)|e.clone()) else {return;};
        // The native move tail has returned before a queued GiveExp/lesson
        // callback becomes the front controller. Advance the parent action
        // to TryFinish without letting replacement cross that callback.
        let dex=self.catalog.clone();self.native_action_enter_try_finish(&dex);
        match event {
            LearnEvent::Award {party_index} => {
                if self.player_party[party_index].hp==0 || self.player_party[party_index].level>=100 {
                    // An earlier simultaneous faint may have reached the cap.
                    // Native Cmd_getexp skips this recipient's caption too.
                    self.remove_front_message();
                    self.remove_front_message();
                    self.continue_messages();
                } else {
                    self.learn_events.retain(|(pos,_)|*pos!=0);
                }
            }
            LearnEvent::Exp {party_index,gained,ev_yield} => {
                self.apply_exp_pass(party_index,gained,ev_yield);
            }
            LearnEvent::Box {rows} => {
                self.level_box=Some(crate::battle::LevelUpBox::new(rows));
                self.pending_sfx.push(crate::sfx::SfxRequest::fanfare(firered_data::sfx::MUS_LEVEL_UP));
            }
            LearnEvent::Ask {party_index,name} => {
                use firered_data::pokedex::GiveMoveError;
                let dex = self.catalog.clone();
                let pp = dex.move_(&name).map(|mv| mv.pp).unwrap_or(0);
                match self.player_party[party_index].give_level_move(&name, pp) {
                    Err(GiveMoveError::AlreadyKnown) => { self.page(); return; }
                    Err(GiveMoveError::Full) => { self.move_learn = Some((party_index, name)); return; }
                    Ok(slot) => self.refresh_recipient_moves(party_index, Some(slot)),
                }
                let mon=self.player_party[party_index].display_name();
                let text=format!("{mon} learned\\n{}!{{WAIT_SE}}",self.move_label(&name));
                self.learn_events.retain(|(p,_)|*p!=0);
                self.learn_events.push((0,LearnEvent::Text {text:text.clone(),learned:true}));
                self.messages[0]=crate::game::BattleLearnPage::new(&text,true,1).lines().join("\n");
                self.learned_recipient=Some(party_index);
                self.refresh_move_info(&dex);
                self.start_front_learn_event();
            }
            LearnEvent::Text {text,learned} => {
                let per=match self.text_speed {0=>8,2=>1,_=>4};
                self.learn_page=Some(crate::game::BattleLearnPage::new(&text,learned,per));
                if learned {self.pending_sfx.push(crate::sfx::SfxRequest::fanfare(firered_data::sfx::MUS_LEVEL_UP));}
            }
        }
    }

    pub fn move_learning_mon(&self)->Option<(usize,Mon)> {
        let (index,_)=self.move_learn.as_ref()?;
        let mut mon=self.player_party.get(*index)?.clone();
        if let Some(slot)=self.slot_party_index.iter().position(|idx|idx==index) {
            let b=&self.player[slot];mon.hp=b.mon.hp;mon.status=Some(b.status);
            crate::battle::sync_battle_pp(&mut mon,&b.persistent_moves());
        }
        Some((*index,mon))
    }

    pub(crate) fn commit_live_move_learning(&mut self,choice:Option<usize>,dex:&Pokedex)->Option<Option<String>> {
        let Some((index,name))=self.move_learn.clone() else {return None;};
        let mut old_name=None;
        if let Some(slot)=choice {
            let Some(old)=self.player_party[index].moves.get(slot).map(|m|m.0.clone()) else {return None;};
            if crate::bag_use::is_hm_move_name(&old) {return None;}
            let pp=dex.move_(&name).map(|m|m.pp).unwrap_or(0);
            let row=&mut self.player_party[index];
            row.moves[slot]=(name.clone(),pp);row.pp_ups[slot]=0;
            if !row.known_moves.contains(&old) {row.known_moves.push(old.clone());}
            if let Some(active)=self.slot_party_index.iter().position(|i|*i==index) {
                let battler=&mut self.player[active];
                battler.party_moves=row.moves.clone();
                if let Some(original)=battler.pre_transform.as_mut() {*original=row.clone();}
                if !battler.transformed && battler.mon.moves.get(slot).is_some_and(|m|m.0==old) {
                    battler.mon.moves[slot]=(name.clone(),pp);battler.mon.pp_ups[slot]=0;
                }
            }
            old_name=Some(old);
        }
        Some(old_name)
    }

    pub(crate) fn update_learning_choice_lock(&mut self) {
        let Some((index, _)) = self.move_learn.as_ref() else { return; };
        if let Some(slot) = self.slot_party_index.iter().position(|i| i == index) {
            let battler = &mut self.player[slot];
            if battler.choiced.as_ref().is_some_and(|name| !battler.mon.moves.iter().any(|m| &m.0 == name)) {
                battler.choiced = None;
            }
        }
    }

    pub(crate) fn resume_live_move_learning(&mut self, dex: &Pokedex) {
        self.move_learn.take().expect("completed live lesson");
        self.remove_front_message();
        self.continue_messages();
        self.refresh_move_info(dex);
    }

    pub fn finish_move_learning(&mut self,choice:Option<usize>,dex:&Pokedex)->bool {
        let Some((index,name))=self.move_learn.clone() else {return false;};
        let Some(old_name)=self.commit_live_move_learning(choice,dex) else {return false;};
        let mon=self.player_party[index].display_name();let label=self.move_label(&name);
        let pages:Vec<(String,bool)>=if let Some(old)=old_name {
            vec![("{PAUSE 32}1, {PAUSE 15}2, and{PAUSE 15}… {PAUSE 15}… {PAUSE 15}… {PAUSE 15}{PLAY_SE}{SE_BALL_BOUNCE_1}Poof!".into(),false),
                (format!("{mon} forgot\\n{}.",self.move_label(&old)),false),
                ("And…".into(),false),(format!("{mon} learned\\n{label}!{{WAIT_SE}}"),true)]
        } else {vec![(format!("{mon} did not learn\\n{label}."),false)]};
        self.learned_recipient=choice.map(|_|index);
        self.move_learn=None;self.remove_front_message();
        for (position,_) in &mut self.learn_events {*position+=pages.len();}
        for (position,(text,learned)) in pages.into_iter().enumerate() {
            let per=match self.text_speed {0=>8,2=>1,_=>4};
            let lines=crate::game::BattleLearnPage::new(&text,learned,per).lines().join("\n");
            self.messages.insert(position,lines);
            self.learn_events.push((position,LearnEvent::Text {text,learned}));
        }
        self.start_front_learn_event();self.refresh_move_info(dex);true
    }

    /// The reverse of [`Self::store_battler`]: an on-field row takes the live
    /// battler's HP, status and moves before an item is applied to it (the
    /// battle is the one spending PP and taking damage).
    pub(super) fn sync_party_row_from_live(&mut self, idx: usize) {
        let Some(active) = (0..2).find(|&s| self.slot_party_index[s] == idx) else {
            return;
        };
        if idx >= self.player_party.len() {
            return;
        }
        let b = &self.player[active];
        let (hp, status, moves) = (
            b.mon.hp,
            b.status.clone(),
            Some(b.persistent_moves()),
        );
        let m = &mut self.player_party[idx];
        m.hp = hp;
        m.status = Some(status);
        if let Some(moves) = moves {
            m.moves = moves;
        }
    }

    /// Queue the native double-battle EXP controller. Each threshold lands
    /// only after its preceding message, then stats/learning precede the
    /// remaining EXP. Doubles never animate an EXP bar or play SE_EXP.
    pub(super) fn grant_faint_exp(&mut self, dex: &Pokedex, species: &str, level: u8) {
        if !self.grants_exp {return;}
        let Some(sp)=dex.species(species) else {return;};
        for slot in 0..2 {
            let idx=self.slot_party_index[slot];
            self.sync_party_row_from_live(idx);
            if let Some(row)=self.player_party.get_mut(idx) {row.held_item=self.player[slot].party_item().cloned();}
        }
        let g=dex.growth();
        let participants:Vec<usize>=(0..self.player_party.len())
            .filter(|i|self.sent_in.get(*i).copied().unwrap_or(false)).collect();
        let mut exp_party = self.player_party.clone();
        if let Some((tid, pname)) = &self.obedience.identity {
            for m in &mut exp_party {
                if !m.ot_name.is_empty() {
                    m.traded = m.ot_id != *tid || !pname.starts_with(&m.ot_name);
                }
            }
        }
        let awards=firered_data::battle::exp_awards(&exp_party,g.exp_gain(sp.exp_yield,level),&participants,true);
        for award in awards {
            let idx=award.slot;let name=self.player_party[idx].display_name();
            let word=if award.boosted {"gained a boosted"} else {"gained"};
            self.learn_events.push((self.messages.len(),LearnEvent::Award {party_index:idx}));
            self.messages.push(format!("{name} {word}\n{} EXP. Points!",award.gained));
            let pos=self.messages.len();self.messages.push(String::new());
            self.learn_events.push((pos,LearnEvent::Exp {party_index:idx,gained:award.gained,ev_yield:Some(sp.ev_yield)}));
        }
    }

    pub(super) fn refresh_recipient_moves(&mut self,index:usize,appended:Option<usize>) {
        if let Some(active)=self.slot_party_index.iter().position(|i|*i==index) {
            let row=&self.player_party[index];let battler=&mut self.player[active];
            battler.party_moves=row.moves.clone();
            if let Some(original)=battler.pre_transform.as_mut() {*original=row.clone();}
            if !battler.transformed {
                if let Some(slot)=appended {
                    let (name, pp) = &row.moves[slot];
                    battler.mon.give_battle_move(name, *pp);
                }
            }
        }
    }

    pub(super) fn apply_exp_pass(&mut self,index:usize,gained:u32,ev_yield:Option<[u8;6]>) {
        self.remove_front_message();
        let dex=self.catalog.clone();let growth=dex.growth();
        self.sync_party_row_from_live(index);
        if self.player_party[index].hp==0 || self.player_party[index].level>=100 {
            self.continue_messages();return;
        }
        let row=&mut self.player_party[index];
        if let Some(yield_)=ev_yield {
            let macho = row.held_behavior()==Some("MACHO_BRACE");
            firered_data::growth::gain_evs_with_pokerus(&mut row.evs,&yield_,macho,row.pokerus);
        }
        let before=crate::battle::level_box_stats(row);
        let threshold=growth.exp_for_level(&row.species,row.level+1);
        let chunk=gained.min(threshold.saturating_sub(row.exp));
        row.exp=row.exp.saturating_add(chunk);
        let leveled=row.exp>=threshold;
        if leveled {
            row.level+=1;growth.recalc_stats(row,&dex);
            row.friendship=row.friendship.saturating_add(if row.friendship<100 {5} else if row.friendship<200 {3} else {2});
            if let Some(to)=growth.evolve_normal_target(row) {
                if row.species!=to && !self.exp_evolutions.iter().any(|(idx,_,_)|*idx==index) {
                    self.exp_evolutions.push((index,row.species.clone(),to));
                }
            }
        }
        if let Some(slot)=self.slot_party_index.iter().position(|i|*i==index) {
            let live=&mut self.player[slot].mon;live.exp=row.exp;
            if leveled && live.hp>0 {
                live.level=row.level;live.hp=row.hp;live.max_hp=row.max_hp;
                live.attack=row.attack;live.defense=row.defense;live.speed=row.speed;live.sp_atk=row.sp_atk;
                // Retail BPRE rev0 duplicates right SPEED and omits SPDEF.
                if slot==0 {live.sp_def=row.sp_def;}
            }
        }
        let mut pages=Vec::new();
        if leveled {
            let rows=crate::battle::level_box_rows(before,crate::battle::level_box_stats(row));
            pages.push((format!("{} grew to\nLV. {}!",row.display_name(),row.level),LearnEvent::Box {rows}));
            for name in growth.moves_at_exact_level(&row.species,row.level) {
                let label = self.studio_moves.get(&name).and_then(|(data, _)| data.display_name.as_deref())
                    .unwrap_or_else(|| crate::battle::move_label(&name));
                pages.push((format!("{} is trying to\nlearn {}.",row.display_name(),label),LearnEvent::Ask {party_index:index,name}));
            }
            if gained>chunk && row.level<100 {
                pages.push((String::new(),LearnEvent::Exp {party_index:index,gained:gained-chunk,ev_yield:None}));
            }
        }
        self.refresh_recipient_moves(index,None);
        if leveled { self.replacement_exp_health(index); }
        for (pos,_) in &mut self.learn_events {*pos+=pages.len();}
        for (pos,(text,event)) in pages.into_iter().enumerate() {
            self.messages.insert(pos,text);self.learn_events.push((pos,event));
        }
        self.refresh_move_info(&dex);self.continue_messages();
    }

    /// `gSentPokesToOpponent |= gBitTable[i]`: a row that came out is an exp
    /// participant for the rest of the battle (M825).
    pub(super) fn mark_sent_in(&mut self, idx: usize) {
        if let Some(flag) = self.sent_in.get_mut(idx) {
            *flag = true;
        }
    }
}
