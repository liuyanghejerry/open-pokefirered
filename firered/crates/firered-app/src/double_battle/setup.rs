//! Setup for double battles.

use super::*;

impl DoubleBattle {

    /// Trainer double battle: each side fields its first two eligible mons.
    /// All reserves and participation flags retain their physical party IDs.
    pub fn new_trainer(
        dex: &Pokedex, player_party: &[Mon], trainer_id: &str, trainer_name: &str,
        money_mult: u8, enemy_party: Vec<Mon>, seed: u32,
    ) -> Self {
        Self::new_trainer_with_weather(dex, player_party, trainer_id, trainer_name,
            money_mult, enemy_party, seed, 0)
    }

    pub fn new_trainer_with_weather(
        dex: &Pokedex, player_party: &[Mon], trainer_id: &str, trainer_name: &str,
        money_mult: u8, enemy_party: Vec<Mon>, seed: u32, map_weather: u8,
    ) -> Self {
        Self::new_trainer_rng(dex,player_party,trainer_id,trainer_name,money_mult,
            enemy_party,EncounterRng::new(seed),true,map_weather)
    }

    pub(crate) fn new_trainer_shared(
        dex: &Pokedex, player_party: &[Mon], trainer_id: &str,
        trainer_name: &str, money_mult: u8, enemy_party: Vec<Mon>, rng: &mut EncounterRng,
    ) -> Self {
        Self::new_trainer_shared_with_weather(dex,player_party,trainer_id,trainer_name,
            money_mult,enemy_party,rng,0)
    }

    pub(crate) fn new_trainer_shared_with_weather(
        dex: &Pokedex, player_party: &[Mon], trainer_id: &str,
        trainer_name: &str, money_mult: u8, enemy_party: Vec<Mon>, rng: &mut EncounterRng,
        map_weather: u8,
    ) -> Self {
        *Self::new_trainer_shared_with_weather_boxed(
            dex, player_party, trainer_id, trainer_name, money_mult, enemy_party, rng, map_weather,
        )
    }

    #[inline(never)]
    pub(crate) fn new_trainer_shared_with_weather_boxed(
        dex: &Pokedex, player_party: &[Mon], trainer_id: &str,
        trainer_name: &str, money_mult: u8, enemy_party: Vec<Mon>, rng: &mut EncounterRng,
        map_weather: u8,
    ) -> Box<Self> {
        let battle = Self::new_trainer_rng_boxed(dex, player_party, trainer_id, trainer_name,
            money_mult, enemy_party, rng.clone(), false, map_weather);
        *rng = battle.rng.clone();
        battle
    }

    pub fn set_enigma_berry(&mut self, berry: Option<firered_data::enigma_berry::EnigmaBerry>) {
        let arc = berry.map(std::sync::Arc::new);
        for slot in &mut self.player {
            slot.mon.bind_enigma_berry(arc.clone());
        }
        for mon in &mut self.player_party {
            mon.bind_enigma_berry(arc.clone());
        }
    }

    pub(super) fn new_trainer_rng(
        dex: &Pokedex, player_party: &[Mon], trainer_id: &str,
        trainer_name: &str, money_mult: u8, enemy_party: Vec<Mon>, rng: EncounterRng,
        immediate_entry: bool, map_weather: u8,
    ) -> Self {
        *Self::new_trainer_rng_boxed(
            dex, player_party, trainer_id, trainer_name, money_mult, enemy_party, rng,
            immediate_entry, map_weather,
        )
    }

    #[inline(never)]
    pub(super) fn new_trainer_rng_boxed(
        dex: &Pokedex, player_party: &[Mon], trainer_id: &str,
        trainer_name: &str, money_mult: u8, enemy_party: Vec<Mon>, rng: EncounterRng,
        immediate_entry: bool, map_weather: u8,
    ) -> Box<Self> {
        let map_weather = if map_weather <= 4 { map_weather } else { 0 };
        let player_slots = firered_data::battle::party::initial_double(player_party, true)
            .map(|slot| slot.expect("double battle admission requires two eligible player mons"));
        let enemy_slots = firered_data::battle::party::initial_double(&enemy_party, false)
            .map(|slot| slot.expect("double battle admission requires two eligible opponent mons"));
        let [p0, p1] = player_slots.map(|slot| player_party[slot].clone());
        let enemy_active = enemy_slots.map(|slot| enemy_party[slot].clone());
        let enemy_bench_slots: Vec<u8> = (0..enemy_party.len())
            .filter(|slot| !enemy_slots.contains(slot)).map(|slot| slot as u8).collect();
        let bench = enemy_bench_slots.iter().map(|&slot| enemy_party[usize::from(slot)].clone()).collect();
        let mut messages = vec![
            // `sText_Trainer1WantsToBattle` = "{CLASS} {NAME}\nwould like to
            // battle!" (src/battle_message.c:388) — the same line the singles
            // print, plural trainers or not (M716).
            format!("{trainer_name}\nwould like to battle!"),
            format!("Go! {} {}!", p0.display_name(), p1.display_name()),
        ];
        for m in &enemy_active {
            messages.push(format!("{}, come on!", m.display_name()));
        }
        let intro_pages = messages.len();
        // Both sides put a tray up at battle start (the ROM's script reaches
        // `drawpartystatussummary` for each battler's controller), so the foe's
        // balls count the whole enemy party in its original physical order.
        let party_tray = crate::battle::PartyTray::new(
            crate::battle::tray_balls(player_party),
            crate::battle::tray_balls(&enemy_party),
        );
        let mut b = Box::new(Self {
            catalog: std::sync::Arc::new(dex.clone()),
            studio_cry_sources:dex.cry_sources(),
            studio_cries:dex.preview_cries(),
            studio_icons:dex.preview_icons(),
            studio_items:dex.preview_items(),
            studio_item_effects:dex.preview_item_effects(),
            studio_moves:Default::default(),
            studio_animations:Default::default(),
            player: [DoubleBattler::new(p0), DoubleBattler::new(p1)],
            enemy: [
                DoubleBattler::new(enemy_active[0].clone()),
                DoubleBattler::new(enemy_active[1].clone()),
            ],
            enemy_bench_slots,
            enemy_party_slots: enemy_slots.map(|slot|slot as u8),
            enemy_switch_pending: [6; 2],
            enemy_ai_choice: [6; 2],
            native_global_target: 0,
            native_switch_hitmarker: 0,
            #[cfg(test)]
            opponent_choice_trace: Vec::new(),
            enemy_bench: bench,
            player_party: player_party.to_vec(),
            slot_party_index: player_slots,
            party_order: [player_slots, enemy_slots].map(firered_data::battle::party::Order::double),
            sent_in: {
                let mut sent = vec![false; player_party.len()];
                for slot in player_slots { sent[slot] = true; }
                sent
            },
            exp_learns: Vec::new(),
            grants_exp: true,
            trick_allowed: true,
            move_learn: None,
            learn_events: Vec::new(),
            focus_events: Vec::new(),
            focus_page: None,
            live_strike: None,
            held_items: Box::new(super::held_items::Runtime::default()),
            end_turn: None,
            native_se_playing:false,native_present_text_audio:Vec::new(),
            synchronize_capture:None,
            status_visual_capture:None,
            post_hp_capture:None,
            faint_visual_capture:None,
            faint_hidden:[false;4],
            learn_page: None,
            level_box: None,
            learn_se_left: 0,
            learned_recipient: None,
            anim_on:true,
            replacement: Default::default(),
            text_speed: 1,
            exp_evolutions: Vec::new(),
            trainer_name: trainer_name.to_string(),
            trainer_id: Some(trainer_id.to_string()),
            trainer_pic: firered_data::TrainerDb::load().get(trainer_id).and_then(|t|t.pic.clone()),
            opening: Default::default(),
            // The roster's own `.items` list (the ROM copies it at battle
            // start, BattleAI_HandleItemUseBeforeAISetup).
            trainer_items: firered_data::TrainerDb::load()
                .get(trainer_id)
                .map(|t| crate::battle::TrainerItems::from_list(&t.items))
                .unwrap_or_default(),
            money_mult,
            player_name: String::new(),
            player_trainer_id: 0,
            player_female: false,
            badge_count: 0,
            player_money: 0,
            battle_money: Default::default(),
            struggle_uses: 0,
            trainer_defeat_text: None,
            turn: 0,
            box_entry_t: 0,
            bounce_t: None,
            intro_page: 0,
            intro_pages,
            intro_t: 0,
            intro_last: None,
            menu_msg: None,
            move_selection_page: None,
            sendout: [None, None],
            pending_sfx: Vec::new(),
            pending_second_cry: [None, None],
            low_hp_song: [false, false],
            party_tray: Some(party_tray),
            phase: DPhase::Intro,
            messages,
            move_presentations: Vec::new(),
            presented_pages: 0,
            text_page: 0,
            animation_queue: std::collections::VecDeque::new(),
            active_animation: None,
            outcome: None,
            fainted_foes: Vec::new(),
            trainer_last_level: enemy_party.last().map_or(0, |mon| mon.level),
            cursor: 0,
            target_cursor: 0,
            target_t: 0,
            picking_target: false,
            pending_move: None,
            pending_move_slot: None,
            action_list: true,
            hp_numbers_no_bars:[false;2],
            bench_picking: false,
            bench_navigation: Default::default(),
            forced_replacement_slot: None,
            required_action_cursor: None,
            required_summary: None,
            required_summary_flow: None,
            required_summary_fade: None,
            required_refusal: false,
            pending_replacements: [false;4],
            bench_msg: None,
            bench_t: 0,
            bag: firered_data::Bag::starter(),
            bag_state: None,
            item_picking: None,
            pp_move: None,
            item_t: 0,
            used_item: None,
            flute_script: None,
            move_info: [Vec::new(), Vec::new()],
            terrain: firered_data::battle::TERRAIN_GRASS,
            badges: firered_data::BadgeBoosts::default(),
            speed_badge: false,
            obedience: firered_data::obedience::TrainerContext::default(),
            weather: map_weather,
            weather_turns: 0,
            weather_permanent: map_weather != 0,
            followme: [None, None],
            reflect: [0, 0],
            light_screen: [0, 0],
            mist: [0, 0],
            safeguard: [0, 0],
            spikes: [0, 0],
            wish: [None, None],
            future_shots:std::array::from_fn(|_|None),
            turn_pos: 0,
            turn_last: false,
            last_order: [0, 1, 2, 3],
            turn_priority: [0; 4],
            rng,
            entry_abilities_pending: !immediate_entry,
            live_action_callbacks: !immediate_entry,
            initial_entry_events: Vec::new(),
            initial_entry_page: None,
            initial_entry_event: None,
            random_turn_number: 0,
            pending: [None, None],
            pending_turn: None,
            selected_move_slots: [None;4],
            controller_move_slots: [None;4],
            obedience_random_target: None,
            current_move_obeyed: false,
            current_chosen_move: None,
            current_move: None,
            native_move_end: None,
            script_registers: Default::default(),
            action_finished: action_finished::Owner::default(),
            turn_actions: Default::default(),
            native_absent: [false;4],
            current_move_slot: None,
            mirror_move: Default::default(),
            lightning_rod_redirected: [false; 4],
            rampage_pp_allowed: false,
        });
        b.native_absent = std::array::from_fn(|id| {let (side,slot)=battler_at(id);!b.battler(side,slot).alive()});
        if let Some(line) = crate::battle::weather_continues_line(map_weather) { b.messages.push(line.into()); }
        b.refresh_move_info(dex);
        if immediate_entry { b.run_entry_abilities(); }
        b
    }

    pub(super) fn initial_entry_order(&mut self) -> [usize;4] {
        // TryDoEventsBeforeFirstTurn uses GetWhoStrikesFirst(..., TRUE):
        // native id order, pairwise swaps, fresh Random for each speed tie.
        let mut order=[0,1,2,3];
        for i in 0..3 {
            for j in i+1..4 {
                let (a_side,a_slot)=battler_at(order[i]);
                let (b_side,b_slot)=battler_at(order[j]);
                let a=self.turn_order_speed(a_side,a_slot);
                let b=self.turn_order_speed(b_side,b_slot);
                if b>a || (a==b && self.rng.next(2)==1) {order.swap(i,j);}
            }
        }
        order
    }

    pub(super) fn run_entry_abilities(&mut self) {
        self.entry_abilities_pending=false;
        let order=self.initial_entry_order();
        // ON_SWITCHIN weather first; Intimidate and Trace are later native
        // id scans, not interleaved with weather or sorted by speed.
        for id in order {let (side,slot)=battler_at(id);self.entry_weather(side,slot);self.arm_entry_abilities(side,slot);}
        for id in 0..4 {let (side,slot)=battler_at(id);self.entry_intimidate(side,slot);}
        for id in 0..4 {let (side,slot)=battler_at(id);self.entry_trace(side,slot);}
        for id in order {let (side,slot)=battler_at(id);self.switch_in_held_item(side,slot);}
        self.clear_entry_action_flags();
    }
    pub(super) fn begin_initial_entry(&mut self) {
        self.phase=DPhase::Entry;self.bounce_t=None;
    }

    pub(super) fn advance_initial_entry(&mut self,dex:&Pokedex) {
        if self.entry_abilities_pending {
            self.entry_abilities_pending=false;
            let order=self.initial_entry_order();
            self.initial_entry_events.extend(order.map(InitialEntryEvent::Weather));
            self.initial_entry_events.extend((0..4).flat_map(|id|(0..2).map(move |target|InitialEntryEvent::Intimidate(id,target))));
            self.initial_entry_events.extend((0..4).map(InitialEntryEvent::Trace));
            self.initial_entry_events.extend(order.map(InitialEntryEvent::Item));
        }

        while self.messages.is_empty() && !self.initial_entry_events.is_empty() {
            let event=self.initial_entry_events.remove(0);self.initial_entry_event=Some(event);
            let id=match event {InitialEntryEvent::Weather(id)|InitialEntryEvent::Intimidate(id,_)|InitialEntryEvent::Trace(id)|InitialEntryEvent::Item(id)=>id};
            let (side,slot)=battler_at(id);
            match event {
                InitialEntryEvent::Weather(_)=>{
                    if self.start_weather_on_entry(side,slot,false) {return;}
                    self.arm_entry_abilities(side,slot);
                }
                InitialEntryEvent::Intimidate(_,target)=>{
                    self.entry_intimidate_target(side,slot,target);
                    if target==1 {self.battler_mut(side,slot).entry_flags.intimidate_pending=false;}
                }
                InitialEntryEvent::Trace(_)=>self.entry_trace(side,slot),
                InitialEntryEvent::Item(_)=>{
                    self.switch_in_held_item(side,slot);
                    if self.live_strike.is_some() {return;}
                }
            }
        }
        if let Some(text)=self.messages.first().cloned() {
            let event=self.initial_entry_event.unwrap_or(InitialEntryEvent::Trace(0));
            let id=match event {InitialEntryEvent::Weather(id)|InitialEntryEvent::Intimidate(id,_)|InitialEntryEvent::Trace(id)|InitialEntryEvent::Item(id)=>id};
            let (side,slot)=battler_at(id);let per=crate::game::text_speed_per_char(self.text_speed) as usize;
            let label=match event {
                InitialEntryEvent::Weather(_)=>Some(match self.weather {1=>"General_Rain",2=>"General_Sun",_=>"General_Sandstorm"}),
                InitialEntryEvent::Intimidate(_,_)=>if text.contains("cuts ") {Some("General_StatsChange")} else {None},
                InitialEntryEvent::Trace(_)|InitialEntryEvent::Item(_)=>None,
            };
            let before=matches!(event,InitialEntryEvent::Intimidate(_,_));
            let anim_side=if before {side.other()} else {side};
            let anim_slot=match event {InitialEntryEvent::Intimidate(_,target)=>target,_=>slot};
            let mut anim=label.map(|label|crate::move_anim::MoveAnim::from_label(firered_data::move_anims::MoveAnimsDb::shared(),label,anim_side==Side::Player,anim_side==Side::Player,0).expect("native initial entry animation"));
            if let Some(anim)=&mut anim {
                anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                anim.bind_double_participants(battler_index(anim_side,anim_slot), battler_index(anim_side,anim_slot), std::array::from_fn(|id| {let (side,slot)=battler_at(id);self.battler(side,slot).mon.species.clone()}));
                anim.species=[self.player[anim_slot].mon.species.clone(),self.enemy[anim_slot].mon.species.clone()];
                if before {anim.bind_battle_animation_arg(22);}
            }
            let wait=if matches!(event,InitialEntryEvent::Weather(_)) {1} else {64};
            self.initial_entry_page=Some(Box::new(InitialEntryPage {text:text.clone(),side:anim_side,slot:anim_slot,phase:InitialEntryPagePhase::Pause,pause:if matches!(event,InitialEntryEvent::Intimidate(_,1)) {0} else {32},
                printer:crate::game::BattleLearnPage::new_script_wait(&text.replace(char::from(10),r"\n"),wait,per),se_left:0,anim,before}));
        } else {
            self.clear_entry_action_flags();
            self.initial_entry_page=None;self.refresh_move_info(dex);self.phase=DPhase::Choose {slot:0};self.bounce_t=Some(0);
        }
    }

    pub(super) fn update_initial_entry(&mut self,dex:&Pokedex,input:&InputState) {
        let per=crate::game::text_speed_per_char(self.text_speed) as usize;
        let Some(page)=&mut self.initial_entry_page else {
            let ready=self.opening.complete || self.sendout.iter().enumerate().all(|(side,t)|t.is_some_and(|t|t>=SendOutPath::for_side(side).materialize()+mon_shift(true)+crate::battle::SEND_OUT_MATERIALIZE_LEN));
            if ready {self.advance_initial_entry(dex);}
            return;
        };
        let done=match page.phase {
            InitialEntryPagePhase::Pause=>{page.pause=page.pause.saturating_sub(1);if page.pause==0 {page.phase=if page.before && page.anim.is_some() {InitialEntryPagePhase::AnimationBefore} else {InitialEntryPagePhase::Text};}false}
            InitialEntryPagePhase::AnimationBefore|InitialEntryPagePhase::AnimationAfter=>{
                let anim=page.anim.as_mut().unwrap();anim.tick_shared(&mut self.rng);
                for event in anim.sfx_log.drain(..) {self.pending_sfx.push(crate::sfx::SfxRequest::panned(event.song as u16,event.pan.clamp(-64,63) as i8,crate::sfx::SfxSource::Battle));}
                if anim.is_done() {page.phase=if page.before {InitialEntryPagePhase::Text} else {InitialEntryPagePhase::Return};}false
            }
            InitialEntryPagePhase::Text=>{let (done,audio)=page.printer.update(per,input,&mut page.se_left);self.pending_sfx.extend(audio);
                if done {page.phase=if !page.before && page.anim.is_some() {InitialEntryPagePhase::AnimationAfter} else {InitialEntryPagePhase::Return};}false}
            InitialEntryPagePhase::Return=>true,
        };
        if done {self.messages.remove(0);self.initial_entry_page=None;self.advance_initial_entry(dex);}
    }
}
