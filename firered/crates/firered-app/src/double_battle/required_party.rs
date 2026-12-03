//! Shared in-battle party input for voluntary switching and required double
//! replacements. The compatibility names retain the original required entry.

use super::*;

impl DoubleBattle {

    pub(super) fn required_action_rows(&self)->&'static [&'static str] {
        let egg=self.bench_order().get(self.cursor).and_then(|i|self.player_party.get(*i)).is_some_and(|m|m.is_egg);
        if egg {&["SUMMARY","CANCEL"]} else if self.ordinary_party_slot().is_some() {&["SHIFT","SUMMARY","CANCEL"]} else {&["SEND OUT","SUMMARY","CANCEL"]}
    }

    pub(super) fn update_required_summary_flow(&mut self)->bool {
        use RequiredSummaryFlow as F;
        use crate::summary_transition::SetupEvent as E;
        let Some(flow)=self.required_summary_flow.take() else {return false;};
        let mut next=Some(flow);
        let active=self.required_summary_fade.as_ref().is_some_and(|f|f.active());
        let mut tick=false;
        if matches!(flow,F::PartyOut) || (matches!(flow,F::PartyIn) && active) {self.bench_t=self.bench_t.saturating_add(1);}
        match flow {
            F::Member {old,target,mut task}=>{
                use crate::summary_transition::MemberEvent as M;
                match task.tick(false) {
                    M::Stop=>{self.pending_sfx.push(crate::sfx::SfxRequest::stop_cry_and_clear(false));let menu=self.required_summary.as_mut().unwrap();menu.summary_cursor_row=0;menu.summary_swap=None;}
                    M::Read=>{self.required_summary.as_mut().unwrap().party_cursor=target;}
                    M::Recreate=>{
                        let order=self.bench_order();let mon=&self.player_party[order[target]];
                        if let Some(mode)=firered_data::cries::summary_mode(mon) {self.pending_sfx.push(crate::sfx::SfxRequest::cry(cry_id(&mon.species),mode,0));}
                    }
                    M::Done=>{next=None;},M::Wait|M::Destroy|M::Clear|M::Copy=>{},
                }
                if next.is_some() {next=Some(F::Member {old,target,task});}
            }
            F::PartyOut=>{
                if active {tick=true;} else {
                    let order=self.bench_order();let menu=self.required_summary.as_ref().unwrap();let egg=self.player_party[order[menu.party_cursor]].summary_is_egg();
                    self.release_required_party_video();
                    self.required_summary_fade=None;next=Some(F::Setup(crate::summary_transition::SummarySetup::new(egg)));
                }
            }
            F::Setup(mut setup)=>{
                // Converted assets are already resident; no DMA job is pending.
                match setup.tick(false) {
                    E::BeginFade=>self.required_summary_fade=Some(crate::fade::PaletteFade::begin(0,16,0,crate::fade::FadeColor::Black,false)),
                    E::Done=>{next=Some(F::EnterStart);},
                    E::Wait=>{},
                }
                if !matches!(next,Some(F::EnterStart)) {next=Some(F::Setup(setup));}
            }
            // CB2_RunPokemonSummaryScreen: RunTasks before UpdatePaletteFade.
            F::EnterStart=>{next=Some(F::WaitCry);tick=true;}
            F::WaitCry=>{
                if active {tick=true;} else {
                    let order=self.bench_order();let menu=self.required_summary.as_ref().unwrap();let mon=&self.player_party[order[menu.party_cursor]];
                    if let Some(mode)=firered_data::cries::summary_mode(mon) {
                        self.pending_sfx.push(crate::sfx::SfxRequest::cry(cry_id(&mon.species),mode,0));
                    }
                    self.required_summary_fade=None;next=None;
                }
            }
            F::ExitStart=>{self.required_summary_fade=Some(crate::fade::PaletteFade::begin(0,0,16,crate::fade::FadeColor::Black,false));next=Some(F::ExitLink);tick=true;}
            F::ExitLink=>{next=Some(F::ExitFade);tick=true;}
            F::ExitFade=>{
                if active {tick=true;} else {
                    self.pending_sfx.push(crate::sfx::SfxRequest::stop_cry_and_clear(true));
                    let menu=self.required_summary.take().unwrap();self.cursor=menu.party_cursor;self.required_action_cursor=Some(0);
                    next=Some(F::PartyLoad);
                }
            }
            // CB2_InitPartyMenu loops the resident loaders until ShowPartyMenu
            // completes; the first party fade pass starts there, not in PSS.
            F::PartyLoad=>{self.bench_t=0;self.bench_navigation=Default::default();self.reload_required_party_video();let fade=crate::fade::PaletteFade::begin(-2,16,0,crate::fade::FadeColor::Black,false);self.publish_summary_party_fade_begin(fade);self.required_summary_fade=Some(fade);next=Some(F::PartyIn);}
            F::PartyIn=>{
                if active {tick=true;} else {self.required_summary_fade=None;self.required_summary_flow=None;return false;}
            }
        }
        if tick {if let Some(fade)=self.required_summary_fade.as_mut() {fade.tick();}}
        if let Some(menu)=self.required_summary.as_mut() {menu.summary_palette_fade=self.required_summary_fade.clone();}
        self.required_summary_flow=next;
        true
    }

    pub(crate) fn required_summary_menu(&self) -> Option<&crate::battle::StartMenu> {
        self.required_summary.as_deref()
    }

    pub(super) fn update_required_summary(&mut self,input:&InputState)->bool {
        let Some(mut menu)=self.required_summary.take() else {return false;};
        use crate::summary::Page;
        let mut leave=false;let mut sounds=0u8;let mut member_started=false;
        let order=self.bench_order();
        let party:Vec<_>=order.iter().map(|&i|&self.player_party[i]).collect();
        if let Some(count)=menu.update_summary_generic(input,&party) {sounds=count;}
        else if let Some(count)=menu.update_summary_details(input,&party,false) {sounds=count;}
        else if input.is_just_pressed(GbButton::Up) || input.is_just_pressed(GbButton::Down) {
            let back=input.is_just_pressed(GbButton::Up);let candidates:Vec<_>=if back {(0..menu.party_cursor).rev().collect()} else {(menu.party_cursor+1..order.len()).collect()};
            if let Some(i)=candidates.into_iter().find(|&i|menu.summary_page==Page::Info || !self.player_party[order[i]].is_egg) {self.required_summary_flow=Some(RequiredSummaryFlow::Member {old:menu.party_cursor,target:i,task:crate::summary_transition::MemberSwitch::new()});member_started=true;}
        } else if input.is_just_pressed(GbButton::A) {
            if menu.summary_page==Page::Moves {menu.begin_summary_details(&party);sounds=1;}
            else if menu.summary_page==Page::Info {leave=true;sounds=1;}
            // The original A branch returns on SKILLS and suppresses B.
        } else if input.is_just_pressed(GbButton::B) {
            leave=true;
        }
        for _ in 0..sounds {self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));}
        if leave {self.required_summary_flow=Some(RequiredSummaryFlow::ExitStart);}
        self.required_summary=Some(menu);
        // RunTasks follows the newly inserted same-priority task this frame.
        if member_started {self.update_required_summary_flow();}
        true
    }

    pub(super) fn update_required_party(&mut self,dex:&Pokedex,input:&InputState)->bool {
        if self.forced_replacement_slot.is_none() && self.ordinary_party_slot().is_none() {return false;}
        if !self.required_party_input_ready() {return true;}
        if self.update_required_summary_flow() {return true;}
        if self.update_required_summary(input) {return true;}
        self.bench_t=self.bench_t.saturating_add(1);
        let a=input.is_just_pressed(GbButton::A);let b=input.is_just_pressed(GbButton::B);
        if self.required_refusal {
            if let Some(video) = self.required_party_video_mut() {
                // Task_ReturnToChooseMonAfterText runs before priority-1
                // printing, so it observes EOS on the following callback.
                if video.refusal_finished() {
                    video.return_after_refusal();
                    self.required_refusal=false;self.bench_msg=None;
                }
                return true;
            }
            if a || b {self.required_refusal=false;self.bench_msg=None;self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));}
            return true;
        }
        let action=if let Some(mut row)=self.required_action_cursor {
            let rows=self.required_action_rows();
            // Menu_ProcessInputNoWrapAround_other checks A, then B, before
            // its repeated directional input. A|B therefore chooses here.
            if !a {
                if b {self.required_action_cursor=None;if let Some(video)=self.required_party_video_mut(){video.cancel_actions();}self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));return true;}
                let direction=self.party_repeated_keys(input)&0xf0;
                let next=match direction {
                    0x40=>row.saturating_sub(1),0x80=>(row+1).min(rows.len()-1),_=>row,
                };
                if next!=row {self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));row=next;}
                if matches!(direction,0x40|0x80) {if let Some(video)=self.required_party_video_mut(){video.move_action_cursor(row);}}
                self.required_action_cursor=Some(row);return true;
            }
            self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
            let action=rows[row];self.required_action_cursor=None;action
        } else {
            let button=self.bench_button_handler(input);
            if button==2 {
                let sound = if self.ordinary_party_slot().is_some() {self.cancel_switch_party();firered_data::sfx::SE_SELECT} else {firered_data::sfx::SE_FAILURE};
                self.pending_sfx.push(crate::sfx::SfxRequest::se(sound));return true;
            }
            if button==1 {self.required_action_cursor=Some(0);let egg=self.required_action_rows().len()==2;if let Some(video)=self.required_party_video_mut(){video.open_actions(egg);}self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));}
            return true;
        };
        if action=="CANCEL" {if let Some(video)=self.required_party_video_mut(){video.cancel_actions();}return true;}
        if action=="SUMMARY" {
            let mut menu=crate::battle::StartMenu::new(self.text_speed,true);menu.state=crate::battle::MenuState::Summary;menu.party_cursor=self.cursor;menu.summary_in_battle=true;
            menu.summary_move_cursors.show(false);
            self.required_summary=Some(Box::new(menu));self.required_summary_flow=Some(RequiredSummaryFlow::PartyOut);
            let mut fade=crate::fade::PaletteFade::begin(-2,0,16,crate::fade::FadeColor::Black,false);self.publish_summary_party_fade_begin(fade);fade.tick();self.required_summary_fade=Some(fade);return true;
        }
        let Some(&index)=self.bench_order().get(self.cursor) else {return true;};
        if let Some(video)=self.required_party_video_mut(){video.remove_actions();}
        let mon=&self.player_party[index];let name=mon.display_name().to_string();
        if mon.hp==0 {self.bench_msg=Some(format!("{name} has no energy\nleft to battle!"));self.required_refusal=true;self.required_party_refuse(index,crate::party_menu::video::Refusal::NoEnergy);return true;}
        if !self.player_bench_candidate(index) {self.bench_msg=Some(format!("{name} is already\nin battle!"));self.required_refusal=true;self.required_party_refuse(index,crate::party_menu::video::Refusal::AlreadyInBattle);return true;}
        if self.refuse_switch_party_choice(index) {return true;}
        if self.defer_required_party_selection(index) {return true;}
        self.commit_required_party_selection(dex, index);
        true
    }

    pub(super) fn commit_required_party_selection(&mut self, dex: &Pokedex, index: usize) {
        let slot = self.forced_replacement_slot.expect("required party response owner");
        let name = self.player_party[index].display_name().to_string();
        if self.accept_baton_pass_receiver(index)
            || self.start_fainted_replacement(forced_switch::Selection {side: Side::Player, slot, reserve: index}) {
            self.pending_replacements[battler_index(Side::Player, slot)] = false;
            self.forced_replacement_slot = None;
            self.bench_picking = false; self.bench_msg = None; self.cursor = 0;
            return;
        }
        self.update_party_order_on_switch(forced_switch::Selection {side: Side::Player, slot, reserve: index});
        let mon=self.player_party[index].clone();self.slot_party_index[slot]=index;self.mark_sent_in(index);
        self.install_battler(Side::Player,slot,DoubleBattler::switch_in(mon),false);
        self.player[slot].truant_late_entry=true;
        self.pending_replacements[battler_index(Side::Player,slot)]=false;
        self.forced_replacement_slot=None;self.bench_picking=false;self.bench_msg=None;self.cursor=0;
        self.messages.push(format!("Go, {name}!"));
        self.spikes_bill_chain(Side::Player,slot,dex);
        if self.player[slot].alive() {self.entry_abilities(Side::Player,slot);}
        self.check_teams_lost();self.refresh_move_info(dex);
    }
}
