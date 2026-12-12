//! Debug for double battles.

use super::*;

impl DoubleBattle {

    /// A one-word view of which screen owns the input right now, for the
    /// debug server's `dbattle` block (the single battle's `debug_phase`).
    pub fn debug_phase(&self) -> &'static str {
        if let Some(phase) = self.required_party_transition_phase() {return phase;}
        if let Some(flow)=self.required_summary_flow {return match flow {
            RequiredSummaryFlow::PartyOut=>"party_to_summary",RequiredSummaryFlow::Setup(_)=>"summary_loading",
            RequiredSummaryFlow::EnterStart|RequiredSummaryFlow::WaitCry=>"summary_enter",
            RequiredSummaryFlow::ExitStart|RequiredSummaryFlow::ExitLink|RequiredSummaryFlow::ExitFade=>"summary_to_party",
            RequiredSummaryFlow::PartyLoad|RequiredSummaryFlow::PartyIn=>"party_enter",
            RequiredSummaryFlow::Member {..}=>"summary_switch",
        };}
        if self.required_summary.is_some() {return "summary";}
        // The item's target screen rides on top of the bag (the ROM swaps the
        // party menu in and returns to the bag afterwards).
        if self.item_picking.is_some() {
            "item_target"
        } else if self.bag_state.is_some() {
            "bag"
        } else if self.bench_picking {
            "party"
        } else if self.picking_target {
            "target"
        } else {
            match self.phase {
                DPhase::Intro => "intro",
                DPhase::Entry => "entry",
                DPhase::Choose { slot: 0 } => "choose0",
                DPhase::Choose { .. } => "choose1",
                DPhase::Resolve => "resolve",
                DPhase::Done => "done",
            }
        }
    }

    /// Read-only Studio diagnostics. Positions follow the animation engine:
    /// player-left, enemy-left, player-right, enemy-right. Keep simulated and
    /// displayed HP separate because the turn resolves before its pages play.
    pub fn studio_snapshot(&self) -> serde_json::Value {
        let (players, enemies) = self.presentation_battlers();
        let battlers = (0..4).map(|position| {
            let slot = position / 2;
            let (live, shown) = if position % 2 == 0 {
                (&self.player[slot], &players[slot])
            } else {
                (&self.enemy[slot], &enemies[slot])
            };
            serde_json::json!({"position":position, "species":live.mon.species,
                "hp":live.mon.hp, "max_hp":live.mon.max_hp, "moves":live.mon.moves, "ability":live.mon.ability, "attack_stage":live.stages.attack,
                "displayed_species":shown.picture_species(), "displayed_hp":shown.mon.hp,
                "last_landed":live.last_hit_move,"last_hit_by_type":live.last_hit_type,
                "last_chosen":live.last_move,"last_resulting":live.last_resulting_move,"last_printed":live.last_printed_move,
                "last_hit_by":live.last_hit_by.map(|(side,slot)|battler_index(side,slot)),"multiple_turns":live.multiple_turns})
        }).collect::<Vec<_>>();
        let future=self.future_shots.iter().enumerate().filter_map(|(target,shot)|shot.as_ref().map(|shot|serde_json::json!({"target":target,"attacker":battler_index(shot.attacker.0,shot.attacker.1),"move":shot.move_data.name,"turns":shot.turns,"stored_damage":shot.damage}))).collect::<Vec<_>>();
        let animation = self.active_animation.as_ref().map(|active| serde_json::json!({
            "positions":active.positions, "frame":active.anim.frame,
            "particles":active.anim.sprites().len()
        })).or_else(||self.live_strike.as_ref().and_then(|live| {
            let anim = live.anim.as_ref()?;
            let (action, target_side, target_slot) = live.roles()?;
            Some(serde_json::json!({
                "positions":[battler_index(action.side,action.slot),battler_index(target_side,target_slot)],
                "frame":anim.frame, "particles":anim.sprites().len()
            }))
        }));
        serde_json::json!({"kind":"double", "trainer":self.trainer_id,"future_attacks":future,
            "party_orders":self.party_order.map(|order|order.slots()),
            "opening":self.native_opening_debug(),
            "phase":self.debug_phase(), "turn":self.turn, "weather":self.weather, "weather_turns":self.weather_turns, "action_list":self.action_list,
            "pending_choices":self.pending.each_ref().map(|a|a.as_ref().map(|a|serde_json::json!({"switch":a.is_switch,"target":a.target}))),
            "cursor":self.cursor, "target_cursor":self.target_cursor,
            "pursuit":self.pursuit_debug(),"mirror_move":self.mirror_move_debug(),"action_switch":self.action_switch_debug(),"replacement_return":self.replacement_return_debug(),"script_registers":self.script_registers_debug(),
            "page":self.presented_pages, "text_page":self.text_page, "text_pages":self.box_text().map(|t|battle_message_lines(&t).len().div_ceil(2)).unwrap_or(0), "message":self.messages.first(),
            "battlers":battlers, "queued_animations":self.animation_queue.len(),
            "animation":animation,"present":self.double_present_projection(),"replacement":self.native_replacement_debug(),"required_party":self.required_party_debug(),"entry_effects":self.entry_effect_projection(),"held_item":self.held_item_projection(),"weather":self.weather_effect_projection(),"baton_pass":self.live_strike.as_ref().and_then(|p|p.baton_pass.as_ref()).map(replacement::baton_pass::Pass::projection),"forced_switch":self.live_strike.as_ref().and_then(|p|p.roar.as_ref()).map(forced_switch::Roar::projection),"action_finished":self.action_finished_projection()})
    }

    /// Read-only menu observations for the external keyboard driver. Use
    /// the battle's current mon and limitations after switches/Transform.
    pub fn debug_usable_moves(&self, dex: &Pokedex, slot: usize) -> Vec<usize> {
        self.player[slot].mon.moves.iter().enumerate()
            .filter(|(_, (name, pp))| dex.move_(name)
                .is_some_and(|mv| !self.move_limited(Side::Player, slot, name, *pp, mv)))
            .map(|(index, _)| index).collect()
    }

    pub fn debug_selection_page(&self) -> bool {
        self.move_selection_page.is_some()
    }

    pub(crate) fn debug_strike_controller(&self)->Option<serde_json::Value> {
        self.live_strike.as_ref().map(|page| {
            let ids=page.roles();
            serde_json::json!({"phase":format!("{:?}",page.phase),"position":page.position,
                "attacker":ids.map(|(a,_,_)|battler_index(a.side,a.slot)),"target":ids.map(|(_,side,slot)|battler_index(side,slot)),
                "stat_boost":page.stat_boost.as_ref().map(|u|serde_json::json!({"move":u.action.move_name,"cursor":u.cursor,"graphical_arg":u.graphical_arg,"minimized":self.battler(u.action.side,u.action.slot).minimized,"obeyed":self.current_move_obeyed,"failed":u.failed,"precommit":u.precommit,"stages":format!("{:?}",self.battler(u.action.side,u.action.slot).stages)})),"immunity":page.immunity.map(|c|serde_json::json!({"battler":c.battler,"ability":c.ability,"reason":c.reason})),"utility":page.utility_move.as_ref().map(|u|u.action.move_name.clone()),"party_statuses":self.player_party.iter().map(|m|format!("{:?}",m.status)).collect::<Vec<_>>(),
                "damage":page.prepared.as_ref().map(|h|h.dmg).or_else(||page.committed.as_ref().map(|c|c.prepared.dmg)),
                "caption":page.printer.lines(),"visible_caption":page.printer.visible_lines(),"text_scroll":({let (top,pixels,moving)=page.printer.scroll_view();serde_json::json!({"top":top,"pixels":pixels,"moving":moving})}),"revealed":page.printer.revealed(),"typed":page.printer.typed(),"waiting":page.printer.waiting(),
                "result_cursor":page.result_cursor,"message_active":page.message_active,
                "post_resume":format!("{:?}",page.post_resume),"post_cursor":page.post_cursor,
                "faint":page.faint_visual.as_ref().map(|v|serde_json::json!({"battler":v.battler,"converted":v.converted,"offset":v.offset,"rows":v.rows,"pause":page.faint_pause,"hidden":self.faint_hidden[v.battler]})),
                "fainted_foes":self.fainted_foes.len(),"experience":self.player_party.iter().map(|p|p.exp).collect::<Vec<_>>(),
                "picture_alpha":page.swap_anim.as_ref().map(|a|(0..4).map(|id|a.drawn_picture_alpha(id)).collect::<Vec<_>>()),
                "substitute_hp":(0..4).map(|id|{let (side,slot)=battler_at(id);self.battler(side,slot).sub_hp}).collect::<Vec<_>>(),
                "substitute_pictures":(0..4).map(|id|{let (side,slot)=battler_at(id);self.shown_substitute(side,slot,page.swap_anim.as_ref().or(page.faint_anim.as_ref()).or_else(||if matches!(page.phase,DoubleStrikePhase::Animation|DoubleStrikePhase::UtilityAnimation|DoubleStrikePhase::BoostGraphical) {page.anim.as_ref()} else {None}))}).collect::<Vec<_>>(),
                "hp_effect":page.hp_effect.as_ref().map(|p|serde_json::json!({"actor":p.actor,"start":p.start,"target":p.target,"caption_before":p.caption.is_some()})),
                "post_healthbar":page.post_hp_bar.as_ref().map(|bar|serde_json::json!({"shown":bar.shown,"target":bar.target,"pixels":bar.pixels(),"current":bar.current})),
                "status_visual":page.status_visual.map(|v|serde_json::json!({"battler":v.battler,"label":v.label,"major":v.major})),
                "visible_statuses":(0..4).map(|id|{let (side,slot)=battler_at(id);format!("{:?}",self.shown_box_status(side,slot))}).collect::<Vec<_>>(),
                "synchronize_pending":[page.synchronize_target.len(),page.synchronize_attacker.len()],
                "statuses":[format!("{:?}",self.player[0].status),format!("{:?}",self.enemy[0].status),format!("{:?}",self.player[1].status),format!("{:?}",self.enemy[1].status)],
                "healthbar":page.hp_bar.as_ref().map(|bar|serde_json::json!({"shown":bar.shown,"target":bar.target,"pixels":bar.pixels(),"current":bar.current}))})
        })
    }

    pub(crate) fn debug_animation(&self)->Option<serde_json::Value> {
        let active=if let Some((page,anim))=self.focus_anim() {Some((page.side,page.slot,anim))}
            else {self.initial_entry_page.as_ref().filter(|p|matches!(p.phase,InitialEntryPagePhase::AnimationBefore|InitialEntryPagePhase::AnimationAfter))
                .and_then(|p|p.anim.as_ref().map(|a|(p.side,p.slot,a)))};
        let active=active.or_else(||self.native_present_animation().or_else(||self.pursuit_animation()).map(|(id,anim)|{let(side,slot)=battler_at(id);(side,slot,anim)}));
        let active=active.or_else(||self.live_roar_animation().or_else(||self.live_baton_pass_animation()).map(|(id,anim)|{let(side,slot)=battler_at(id);(side,slot,anim)}));
        let active=active.or_else(||self.live_entry_animation().or_else(||self.live_held_animation()).or_else(||self.live_weather_animation()).or_else(||self.live_transform_animation()).map(|(id,anim)|{let(side,slot)=battler_at(id);(side,slot,anim)}));
        let active=active.or_else(||self.live_strike.as_ref().filter(|p|p.position==0 && matches!(p.phase,DoubleStrikePhase::Animation|DoubleStrikePhase::UtilityAnimation|DoubleStrikePhase::BoostGraphical))
            .and_then(|p|p.anim.as_ref().map(|a|{let (action,_,_)=p.roles().unwrap();(action.side,action.slot,a)})));
        let active=active.or_else(||self.live_status_anim().map(|(id,anim)|{let (side,slot)=battler_at(id);(side,slot,anim)}));
        let active=active.or_else(||self.live_strike.as_ref().filter(|p|matches!(p.phase,DoubleStrikePhase::AttackSubstituteOut|DoubleStrikePhase::AttackSubstituteOutController|DoubleStrikePhase::AttackSubstituteBack|DoubleStrikePhase::AttackSubstituteBackController|DoubleStrikePhase::SubstituteFadeAnimation|DoubleStrikePhase::SubstituteFadeController))
            .and_then(|p|p.swap_anim.as_ref().map(|a|{if p.utility_move.is_some() || p.stat_boost.is_some() || p.prepared.is_some() {let (action,_,_)=p.roles().unwrap();(action.side,action.slot,a)} else {let h=&p.committed.as_ref().unwrap().prepared;(h.foe_side,h.target_slot,a)}})));
        let active=active.or_else(||self.live_strike.as_ref().filter(|p|matches!(p.phase,DoubleStrikePhase::FaintSwap|DoubleStrikePhase::FaintSwapController))
            .and_then(|p|p.faint_anim.as_ref().map(|a|{let (side,slot)=battler_at(p.faint_visual.as_ref().unwrap().battler);(side,slot,a)})));
        let active=active.or_else(||self.live_strike.as_ref().filter(|p|matches!(p.phase,DoubleStrikePhase::PostHpAnimation|DoubleStrikePhase::PostHpAnimationController))
            .and_then(|p|p.hp_anim.as_ref().map(|a|{let (side,slot)=battler_at(p.hp_effect.as_ref().unwrap().actor);(side,slot,a)})));
        active.map(|(side,slot,anim)| {
            let attacker=anim.anchor(crate::move_anim::ANIM_ATTACKER);
            let target=anim.anchor(crate::move_anim::ANIM_TARGET);
            let (visual_count, sound_count) = anim.live_task_counts();
            serde_json::json!({"label":anim.script_label(),"frame":anim.frame,"attacker_is_player":anim.attacker_is_player(),"visual_count":visual_count,"sound_count":sound_count,"move_damage":anim.move_damage,"move_power":anim.move_power,"particles":anim.sprites().len(),"background":anim.bg_state(),"bg_scroll":anim.drawn_bg_scroll_state(),"minimize":anim.drawn_minimize().map(|m|serde_json::json!({"actor":m.actor,"matrix":m.matrix,"phase":m.phase,"counter":m.counter,"cycles":m.cycles,"clones":m.clones.iter().map(|c|serde_json::json!({"matrix":c.matrix,"offset":c.offset,"subpriority":c.subpriority,"remaining":c.remaining,"serial":c.serial})).collect::<Vec<_>>()})),"stat_mask":anim.drawn_stat_change().map(|m|serde_json::json!({"actor":m.actor,"partner":m.higher_partner,"down":m.down,"stat":m.stat,"sharp":m.sharp,"enabled":m.enabled,"scroll":m.scroll,"alpha":m.alpha})),
                "rng_state":self.rng.state(),
                "actor_side":if side==Side::Player {"player"} else {"enemy"},"actor_slot":slot,
                "attacker":[attacker.coord_x(),attacker.coord_y()],"target":[target.coord_x(),target.coord_y()],
                "pair":[[anim.battlers[slot*2].x,anim.battlers[slot*2].y],[anim.battlers[slot*2+1].x,anim.battlers[slot*2+1].y]],"battlers":anim.battlers.map(|b|[b.x,b.y]),
                "mon_bg":anim.drawn_mon_bg_copies().map(|c|serde_json::json!({"id":c.id,"bank":c.bank,"pos":[c.x,c.y],"hidden":anim.battler_hidden(c.id)})).collect::<Vec<_>>(),
                "role_play_silhouette":anim.drawn_role_play().map(|p|serde_json::json!({"species":p.species,"back":p.back,"pos":[p.x,p.y],"alpha":p.alpha,"matrix":[p.x_scale,p.y_scale],"double":p.double_size,"priority":p.priority})),
                "skill_swap_orbs":anim.sprites().iter().filter(|s|s.template=="sSkillSwapOrbSpriteTemplate").map(|s| {
                    let (dx,dy)=crate::move_anim::MoveAnim::offset(s);
                    serde_json::json!({"side":s.side,"age":s.age,
                        "pos":[anim.anchor(s.side).coord_x()+s.x as i32+dx,anim.pic_offset_y_side(s.side)+s.y as i32+dy],
                        "affine":s.affine.as_ref().map(|a|[a.anim_num as i32,a.x_scale,a.y_scale,a.rotation])})
                }).collect::<Vec<_>>()})
        })
    }
}
