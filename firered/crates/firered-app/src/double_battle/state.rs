//! State for double battles.

use super::*;

#[derive(Clone,Copy,Debug)]
pub(super) enum RequiredSummaryFlow {
    PartyOut, Setup(crate::summary_transition::SummarySetup), EnterStart, WaitCry,
    ExitStart, ExitLink, ExitFade, PartyLoad, PartyIn,
    Member {old:usize,target:usize,task:crate::summary_transition::MemberSwitch},
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum StrikeResult { Miss, Hit, Endured }

#[derive(Clone)]
pub(super) struct Action {
    pub(super) side: Side,
    pub(super) slot: usize,
    pub(super) move_name: String,
    /// Slot (0/1) on `target_side`; a switch action carries the party index
    /// here instead.
    pub(super) target: usize,
    /// Which side `target` indexes. The picker walks all four battlers
    /// (`sTargetIdentities`, battle_controller_player.c:171), so a
    /// MOVE_TARGET_SELECTED move may be aimed at the user's own partner —
    /// only the move's own side ("the user" for a MOVE_TARGET_USER move)
    /// follows `side.other()`.
    pub(super) target_side: Side,
    pub(super) is_switch: bool,
    /// A bag item instead of a move (`B_ACTION_USE_ITEM`): it holds the
    /// battler's turn-order slot and does nothing when that comes round —
    /// the effect already ran in the bag (`BattleScript_PlayerUseItem` is
    /// `moveendcase 15; end`, battle_scripts_2.s:130-132).
    pub(super) is_item: bool,
    /// The foe's AI item still to be applied at its turn-order slot: the item
    /// name and its `AI_itemFlags` (both decided during action selection, like
    /// `gBattleStruct->chosenItem` / `AI_itemFlags`; the effect + page run
    /// when the action comes round, `HandleAction_UseItem`).
    pub(super) item: Option<(String, u8)>,
}

impl Action {
    /// The (side, slot) the action is pointed at — the pair the effect
    /// pipeline resolves through `pick_target`.
    pub(super) fn target_battler(&self) -> (Side, usize) {
        (self.target_side, self.target)
    }
}

/// Headless turn state: pick an action for each player slot, then page
/// through the resolution messages.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DPhase {
    /// The send-out: the battle's own lines page through the box (A
    /// fast-forwards) before the four boxes slide in and the menu opens.
    Intro,
    Entry,
    Choose { slot: usize },
    Resolve,
    Done,
}

/// Immutable visual state for one resolved move. Simulation continues to use
/// the live battlers; message playback must not borrow their end-of-turn state.
pub(super) struct MovePresentation {
    pub(super) first_page: usize,
    pub(super) end_page: usize,
    pub(super) before: ([DoubleBattler; 2], [DoubleBattler; 2]),
    pub(super) after: ([DoubleBattler; 2], [DoubleBattler; 2]),
}

pub(super) struct AnimationCheckpoint {
    pub(super) page: usize,
    pub(super) actors: ([DoubleBattler; 2], [DoubleBattler; 2]),
}

pub(super) struct DoubleMoveAnimation {
    pub(super) page: usize,
    pub(super) anim: crate::move_anim::MoveAnim<'static>,
    pub(super) positions: [usize; 2],
    pub(super) actors: ([DoubleBattler; 2], [DoubleBattler; 2]),
}

#[derive(Clone)]
pub(super) struct DoubleFutureShot { pub(super) turns:u8, pub(super) attacker:(Side,usize), pub(super) move_data:MoveData, pub(super) damage:u16 }

#[derive(Clone, Copy)]
pub(super) enum InitialEntryEvent { Weather(usize), Intimidate(usize,usize), Trace(usize), Item(usize) }

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum InitialEntryPagePhase { Pause, AnimationBefore, Text, AnimationAfter, Return }

pub(super) struct InitialEntryPage {
    pub(super) text:String, pub(super) side:Side, pub(super) slot:usize, pub(super) phase:InitialEntryPagePhase, pub(super) pause:u32,
    pub(super) printer:crate::game::BattleLearnPage, pub(super) se_left:u32,
    pub(super) anim:Option<crate::move_anim::MoveAnim<'static>>, pub(super) before:bool,
}

pub(super) struct MoveSelectionPage {
    pub(super) text: String,
    pub(super) struggle: Option<Action>,
    pub(super) printer: crate::game::BattleLearnPage,
    pub(super) se_left: u32,
}

impl MoveSelectionPage {
    pub(super) fn new(text: String, struggle: Option<Action>, text_speed: u8) -> Self {
        let per=crate::game::text_speed_per_char(text_speed) as usize;
        let printer=crate::game::BattleLearnPage::new_selection(&text.replace('\n',"\\n"),per);
        Self {text,struggle,printer,se_left:0}
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FocusSetupPhase { Clear, Animation, AnimationController, RegisterText, Text, CallbackPop, Scan, Actions }

pub(super) struct FocusSetupPage {
    pub(super) side: Side,
    pub(super) slot: usize,
    pub(super) text: String,
    pub(super) phase: FocusSetupPhase,
    pub(super) printer: crate::game::BattleLearnPage,
    pub(super) anim: crate::move_anim::MoveAnim<'static>,
    pub(super) se_left: u32,
    pub(super) skip_animation: bool,
}

pub(super) enum ScreenBreak {
    Hit,
    Blocked { flag: u8, message: String },
}

pub(super) struct MatchedDoubleStrike {
    pub(super) broken_screen: Option<ScreenBreak>,
    pub(super) action: Action,pub(super) mv: MoveData,pub(super) mv_use: MoveData,pub(super) foe_side:Side,pub(super) target_slot:usize,
    pub(super) dmg:u32,pub(super) eff:u16,pub(super) hh:bool,pub(super) ohko_hp:Option<u16>,pub(super) actor_name:String,pub(super) def_name:String,
    pub(super) fixed_damage:Option<u16>,pub(super) semi_mult:u32,pub(super) defender:Mon,pub(super) wonder_guard_blocked:bool,
    pub(super) ohko_survival:Option<bool>,
}

pub(super) struct PreparedDoubleStrike {
    pub(super) broken_screen: Option<ScreenBreak>,
    pub(super) action: Action, pub(super) mv: MoveData, pub(super) mv_use: MoveData, pub(super) foe_side: Side, pub(super) target_slot: usize,
    pub(super) dmg: u32, pub(super) eff: u16, pub(super) fixed_damage: Option<u16>, pub(super) actor_name: String, pub(super) def_name: String,
    pub(super) ohko_result: Option<String>, pub(super) ohko_effectiveness: Option<&'static str>,
    pub(super) focus_banded: bool, pub(super) critical: bool,
}

pub(super) enum PostHpKind {
    KickCrash { source: (Side, usize), damage: u16 },
    User {action:Action,target_side:Side,target_slot:usize,mv:MoveData,dealt:u16},
    RoughSkin {action:Action,target_side:Side,target_slot:usize,actor_name:String,def_name:String},
    ShellBell,
    DestinyBond {source:usize},
}

pub(super) struct PostHpPlan {pub(super) actor:usize,pub(super) start:u16,pub(super) target:u16,pub(super) kind:PostHpKind,pub(super) caption:Option<String>}

#[derive(Clone,Copy,Debug)]
pub(super) struct StatusVisual {pub(super) battler:usize,pub(super) label:&'static str,pub(super) major:bool,pub(super) old_icon:Option<StatusCondition>}

pub(super) struct StatusVisualCapture {pub(super) old_icons:[Option<StatusCondition>;4],pub(super) events:Vec<(usize,StatusVisual)>}

pub(super) struct SynchronizeRequest {pub(super) from_contact:bool,pub(super) victim_side:Side,pub(super) victim_slot:usize,pub(super) source_side:Side,pub(super) source_slot:usize,pub(super) status:StatusCondition}

pub(super) struct CommittedDoubleStrike {
    pub(super) prepared:PreparedDoubleStrike,pub(super) hp_before:u16,pub(super) ko:bool,pub(super) sub_hp:Option<u16>,pub(super) results:Vec<String>,
}

#[derive(Clone,Copy,Debug)]
pub(super) enum ImmunityKind {Major,Confusion,Love}

#[derive(Clone,Copy,Debug)]
pub(super) struct ImmunityCure {pub(super) battler:usize,pub(super) kind:ImmunityKind,pub(super) ability:&'static str,pub(super) reason:&'static str}

pub(super) struct StatBoostAction {pub(super) action:Action,pub(super) changes:Vec<(StatKind,i8)>,pub(super) cursor:usize,pub(super) caption:String,pub(super) graphical_arg:u16,pub(super) failed:bool,pub(super) precommit:bool}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum UtilityMoveKind { RolePlay, SkillSwap, Refresh }

pub(super) struct UtilityMove {pub(super) action:Action,pub(super) target_side:Side,pub(super) target_slot:usize,pub(super) kind:UtilityMoveKind,pub(super) caption:String}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum DoubleStrikePhase {
    RefreshData, RefreshIcon, RefreshIconController,
    RollKickCrash { actor: usize, source: (Side, usize), kick: crate::battle::kick_crash::KickCrash },MoveAnimationPause(u8),ActionSwitch,NativePursuit,PursuitChoice,MoveEndReturn,MoveEndItems,Transform,Weather,HeldItem,EntryAbility,ForcedSwitch,BatonPass,NativeReplacement,NativePresent,Text,BoostGraphical,BoostGraphicalController,BoostApply,BoostCaptionRegister,BoostCaptionWait,UtilityAnimation,UtilityAnimationController,UtilityFailurePause,UtilityCaptionRegister,UtilityCaptionWait,AttackSubstituteOut,AttackSubstituteOutController,Animation,AttackSubstituteBack,AttackSubstituteBackController,AnimationController,Healthbar,SubstituteDamageCaption,DataHp,SubstituteFadeAnimation,SubstituteFadeController,SubstituteFadeCaption,CriticalRegister,CriticalWait,ResultRegister,ResultWait,Effects,UserHp,Faint,Rage,SynchronizeTarget,Contact,ImmunityScan,ImmunityDataController,ImmunityCaptionRegister,ImmunityCaptionWait,ImmunityIcon,ImmunityIconController,SynchronizeAttacker,AttackerItem,Tail,FaintRegistration,PostMessageRegister,PostMessageWait,StatusAnimation,StatusAnimationController,StatusIcon,StatusIconController,PostHpAnimation,PostHpAnimationController,PostHpCaptionRegister,PostHpCaptionWait,PostHpBar,PostHpData,PostHpReturn,FaintCry,FaintPause,FaintStart,FaintSwap,FaintSwapController,FaintSlide,FaintController,FaintClear,FaintCaption,FaintEmpty,FaintReturn,AfterHit}

pub(super) struct LiveDoubleStrike {
    pub(super) mirror: Option<super::mirror_move::Call>,
    pub(super) pursuit: Option<replacement::pursuit::Hit>,
    pub(super) hit_faint: Option<super::faint::Hit>,
    pub(super) transform: Option<super::transform::Effect>,
    pub(super) weather_effect: Option<super::weather::WeatherEffect>,
    pub(super) held_item: Option<super::held_items::Activation>,
    pub(super) entry_effect: Option<super::entry_effects::EntryEffect>,
    pub(super) roar: Option<forced_switch::Roar>,
    pub(super) baton_pass: Option<replacement::baton_pass::Pass>,
    pub(super) native_present:Option<present::Present>,
    pub(super) stat_boost:Option<StatBoostAction>,
    pub(super) utility_move:Option<UtilityMove>,pub(super) immunity:Option<ImmunityCure>,pub(super) utility_failed_wait:u32,
    pub(super) position: usize, pub(super) phase: DoubleStrikePhase, pub(super) matched:Option<MatchedDoubleStrike>, pub(super) prepared: Option<PreparedDoubleStrike>,
    pub(super) printer: crate::game::BattleLearnPage, pub(super) anim: Option<crate::move_anim::MoveAnim<'static>>,
    pub(super) se_left: u32, pub(super) hp_bar: Option<DoubleHpBar>,
    pub(super) committed:Option<CommittedDoubleStrike>,pub(super) result_cursor:usize,pub(super) message_active:bool,
    pub(super) post_messages:Vec<String>,pub(super) post_cursor:usize,pub(super) post_resume:DoubleStrikePhase,
    pub(super) synchronize_target:Vec<SynchronizeRequest>,pub(super) synchronize_attacker:Vec<SynchronizeRequest>,pub(super) bell_record:u16,
    pub(super) post_visuals:Vec<Option<StatusVisual>>,pub(super) status_visual:Option<StatusVisual>,pub(super) status_anim:Option<crate::move_anim::MoveAnim<'static>>,
    pub(super) icon_holds:[Option<Option<StatusCondition>>;4],
    pub(super) hp_effect:Option<PostHpPlan>,pub(super) post_hp_bar:Option<DoubleHpBar>,pub(super) hp_resume:DoubleStrikePhase,pub(super) hp_anim:Option<crate::move_anim::MoveAnim<'static>>,
    pub(super) post_faints:Vec<Option<usize>>,pub(super) faint_visual:Option<FaintVisual>,pub(super) faint_pause:u32,pub(super) faint_anim:Option<crate::move_anim::MoveAnim<'static>>,pub(super) sub_fade_caption:Option<String>,pub(super) move_substitute:bool,pub(super) swap_anim:Option<crate::move_anim::MoveAnim<'static>>,
}

impl LiveDoubleStrike {
    pub(super) fn roles(&self)->Option<(&Action,Side,usize)> {
        self.mirror.as_ref().map(|m|(&m.action,m.action.target_side,m.action.target))
            .or_else(||self.pursuit.as_ref().map(|p|(&p.action,p.action.target_side,p.action.target)))
            .or_else(||self.native_present.as_ref().map(|p|(&p.action,p.target.0,p.target.1)))
            .or_else(||self.transform.as_ref().map(transform::Effect::roles))
            .or_else(||self.roar.as_ref().map(forced_switch::Roar::roles))
            .or_else(||self.baton_pass.as_ref().map(replacement::baton_pass::Pass::roles))
            .or_else(||self.stat_boost.as_ref().map(|u|(&u.action,u.action.side,u.action.slot)))
            .or_else(||self.utility_move.as_ref().map(|u|(&u.action,u.target_side,u.target_slot)))
            .or_else(||self.prepared.as_ref().map(|h|(&h.action,h.foe_side,h.target_slot)))
            .or_else(||self.matched.as_ref().map(|h|(&h.action,h.foe_side,h.target_slot)))
            .or_else(||self.committed.as_ref().map(|c|{let h=&c.prepared;(&h.action,h.foe_side,h.target_slot)}))
    }
    #[inline(never)]
    pub(super) fn new_page(
        position: usize,
        printer: crate::game::BattleLearnPage,
        anim: Option<crate::move_anim::MoveAnim<'static>>,
    ) -> Box<Self> {
        #[cfg(not(feature = "std"))]
        use alloc::alloc::{alloc, handle_alloc_error};
        #[cfg(feature = "std")]
        use std::alloc::{alloc, handle_alloc_error};

        let layout = core::alloc::Layout::new::<Self>();
        // Safety: `layout` is non-zero; every field of `LiveDoubleStrike` is written directly into
        // heap memory via `addr_of_mut!` before `Box::from_raw`, avoiding a 10.7 KiB stack temporary
        // (and 30 KiB merged stack frames in `resume_residual` / `continue_turn`).
        unsafe {
            let ptr = alloc(layout) as *mut Self;
            if ptr.is_null() {
                handle_alloc_error(layout);
            }
            std::ptr::addr_of_mut!((*ptr).mirror).write(None);
            std::ptr::addr_of_mut!((*ptr).pursuit).write(None);
            std::ptr::addr_of_mut!((*ptr).hit_faint).write(None);
            std::ptr::addr_of_mut!((*ptr).transform).write(None);
            std::ptr::addr_of_mut!((*ptr).weather_effect).write(None);
            std::ptr::addr_of_mut!((*ptr).held_item).write(None);
            std::ptr::addr_of_mut!((*ptr).entry_effect).write(None);
            std::ptr::addr_of_mut!((*ptr).roar).write(None);
            std::ptr::addr_of_mut!((*ptr).baton_pass).write(None);
            std::ptr::addr_of_mut!((*ptr).native_present).write(None);
            std::ptr::addr_of_mut!((*ptr).stat_boost).write(None);
            std::ptr::addr_of_mut!((*ptr).utility_move).write(None);
            std::ptr::addr_of_mut!((*ptr).immunity).write(None);
            std::ptr::addr_of_mut!((*ptr).utility_failed_wait).write(0);
            std::ptr::addr_of_mut!((*ptr).position).write(position);
            std::ptr::addr_of_mut!((*ptr).phase).write(DoubleStrikePhase::Text);
            std::ptr::addr_of_mut!((*ptr).matched).write(None);
            std::ptr::addr_of_mut!((*ptr).prepared).write(None);
            std::ptr::addr_of_mut!((*ptr).printer).write(printer);
            std::ptr::addr_of_mut!((*ptr).anim).write(anim);
            std::ptr::addr_of_mut!((*ptr).se_left).write(0);
            std::ptr::addr_of_mut!((*ptr).hp_bar).write(None);
            std::ptr::addr_of_mut!((*ptr).committed).write(None);
            std::ptr::addr_of_mut!((*ptr).result_cursor).write(0);
            std::ptr::addr_of_mut!((*ptr).message_active).write(false);
            std::ptr::addr_of_mut!((*ptr).post_messages).write(Vec::new());
            std::ptr::addr_of_mut!((*ptr).post_cursor).write(0);
            std::ptr::addr_of_mut!((*ptr).post_resume).write(DoubleStrikePhase::AfterHit);
            std::ptr::addr_of_mut!((*ptr).synchronize_target).write(Vec::new());
            std::ptr::addr_of_mut!((*ptr).synchronize_attacker).write(Vec::new());
            std::ptr::addr_of_mut!((*ptr).bell_record).write(0);
            std::ptr::addr_of_mut!((*ptr).post_visuals).write(Vec::new());
            std::ptr::addr_of_mut!((*ptr).status_visual).write(None);
            std::ptr::addr_of_mut!((*ptr).status_anim).write(None);
            std::ptr::addr_of_mut!((*ptr).icon_holds).write([None; 4]);
            std::ptr::addr_of_mut!((*ptr).hp_effect).write(None);
            std::ptr::addr_of_mut!((*ptr).post_hp_bar).write(None);
            std::ptr::addr_of_mut!((*ptr).hp_resume).write(DoubleStrikePhase::AfterHit);
            std::ptr::addr_of_mut!((*ptr).hp_anim).write(None);
            std::ptr::addr_of_mut!((*ptr).post_faints).write(Vec::new());
            std::ptr::addr_of_mut!((*ptr).faint_visual).write(None);
            std::ptr::addr_of_mut!((*ptr).faint_pause).write(0);
            std::ptr::addr_of_mut!((*ptr).faint_anim).write(None);
            std::ptr::addr_of_mut!((*ptr).sub_fade_caption).write(None);
            std::ptr::addr_of_mut!((*ptr).move_substitute).write(false);
            std::ptr::addr_of_mut!((*ptr).swap_anim).write(None);
            Box::from_raw(ptr)
        }
    }
}

pub(super) struct TurnContinuation {
    pub(super) actions: [Action; 4],
    pub(super) order: [usize; 4],
    pub(super) next: usize,
}

#[derive(Clone)]
pub(super) enum LearnEvent {
    Award { party_index: usize },
    Exp { party_index: usize, gained: u32, ev_yield: Option<[u8; 6]> },
    Box { rows: [(i16, u16); 6] },
    Ask { party_index: usize, name: String },
    Text { text: String, learned: bool },
}

pub struct DoubleBattle {
    pub(super) mirror_move: super::mirror_move::History,
    pub(super) action_finished: action_finished::Owner,
    pub(crate) turn_actions: crate::battle::turn_actions::Memory,
    // Real gAbsentBattlerFlags lifecycle: empty entry, no replacement, switch-in.
    pub(super) native_absent: [bool;4],
    pub(super) catalog: std::sync::Arc<Pokedex>,
    pub(super) future_shots:[Option<DoubleFutureShot>;4],
    pub(super) studio_cries:std::sync::Arc<firered_data::studio_audio::PreviewCries>,
    pub(super) studio_cry_sources:std::sync::Arc<std::collections::BTreeMap<String,String>>,
    pub(super) studio_items:Option<std::sync::Arc<firered_data::ItemDb>>,
    pub(super) studio_item_effects:std::sync::Arc<firered_data::studio_items::PreviewEffects>,
    pub(crate) studio_icons:Option<std::sync::Arc<firered_data::IconDb>>,
    pub(crate) studio_moves:std::collections::HashMap<String,(firered_data::MoveData,String)>,
    pub(crate) studio_animations:std::collections::HashMap<String,crate::game::studio_scene_preview::PreparedAnimation>,
    pub player: [DoubleBattler; 2],
    pub enemy: [DoubleBattler; 2],
    pub enemy_bench: Vec<Mon>,
    // Native party IDs stay fixed when active and benched records trade places.
    pub(super) enemy_party_slots: [u8; 2],
    pub(super) enemy_bench_slots: Vec<u8>,
    pub(super) enemy_switch_pending: [u8; 2],
    pub(super) enemy_ai_choice: [u8; 2],
    pub(super) native_global_target: u8,
    pub(super) native_switch_hitmarker: u32,
    #[cfg(test)]
    pub(super) opponent_choice_trace: Vec<opponent_switch::ChoiceTrace>,
    /// Player party clones; `slot_party_index` maps an active slot to its
    /// party index so results write back to the right mon.
    pub player_party: Vec<Mon>,
    pub slot_party_index: [usize; 2],
    /// Battle-menu permutations, shared by each side's two controllers.
    /// Script selection updates these before the incoming data is installed.
    pub(super) party_order: [firered_data::battle::party::Order; 2],
    /// Which party rows have entered the field (`gSentPokesToOpponent`): the
    /// exp split counts them, and a mon that never came out earns nothing
    /// (M825, `Cmd_getexp` case 1).
    pub sent_in: Vec<bool>,
    /// The moves a full set could not take, and the evolutions a level-up
    /// opened — handed to the field when the session closes (M825, the same
    /// bank the singles engine keeps).
    pub exp_learns: Vec<(usize, String)>,
    /// Cmd_getexp case 0: excluded battle types have no EXP/EV controller.
    pub grants_exp: bool,
    /// Cmd_tryswapitems: Trainer Tower forbids TRICK by either side.
    pub trick_allowed: bool,
    pub move_learn: Option<(usize, String)>,
    pub(super) learn_events: Vec<(usize, LearnEvent)>,
    pub(super) focus_events: Vec<(usize, Side, usize)>,
    pub(super) focus_page: Option<Box<FocusSetupPage>>,
    pub(super) live_strike: Option<Box<LiveDoubleStrike>>,
    pub(super) held_items: Box<super::held_items::Runtime>,
    pub(super) end_turn: Option<super::end_turn::Runtime>,
    pub(super) native_se_playing:bool,
    pub(super) native_present_text_audio:Vec<crate::mail_message::Sound>,
    pub(super) synchronize_capture:Option<Vec<SynchronizeRequest>>,
    pub(super) status_visual_capture:Option<StatusVisualCapture>,
    pub(super) post_hp_capture:Option<Option<PostHpPlan>>,
    pub(super) faint_visual_capture:Option<Vec<(usize,usize)>>,
    pub(super) faint_hidden:[bool;4],
    pub(super) learn_page: Option<crate::game::BattleLearnPage>,
    pub(super) level_box: Option<crate::battle::LevelUpBox>,
    pub(super) learn_se_left: u32,
    pub(super) learned_recipient: Option<usize>,
    pub text_speed: u8,
    pub anim_on:bool,
    pub(super) replacement: Box<super::replacement::Runtime>,
    pub(super) opening: Box<super::opening::Runtime>,
    pub exp_evolutions: Vec<(usize, String, String)>,
    pub trainer_name: String,
    pub trainer_id: Option<String>,
    pub trainer_pic: Option<String>,
    /// The trainer's battle item tray (`gTrainers[].items` →
    /// `BATTLE_HISTORY->trainerItems`, battle_ai_script_commands.c:262-286):
    /// the doubles AI spends it exactly like the single-battle one
    /// (`ShouldUseItem`), one battler at a time.
    pub trainer_items: crate::battle::TrainerItems,
    pub money_mult: u8,
    pub turn: u32,
    /// Frames since the battle's screen came up: drives the four healthboxes'
    /// entry slide (StartHealthboxSlideIn — 115 px at 5 px a frame, the
    /// player's right box starting 20 frames late, pokeball.c:1230-1249).
    pub box_entry_t: u32,
    /// Frames since the current action menu opened: the ROM's bounce sine
    /// clock. `HandleInputChooseAction` opens with
    /// `DoBounceEffect(gActiveBattler, BOUNCE_HEALTHBOX/BOUNCE_MON, 7, 1)`
    /// (battle_main.c:2091), which rides the box and the mon of whichever
    /// battler is being commanded; `EndBounceEffect` pins them back when the
    /// action is committed. `None` outside the choose phase, i.e. `y2 = 0`,
    /// one pixel above the calibrated art (same convention as the single
    /// battle's `bounce_t`).
    pub bounce_t: Option<u32>,
    /// The intro's page and the frames the current page has been up.
    /// `intro_pages` is how many of the queued lines belong to the send-out
    /// (the lines past it — entry abilities' announcements — stay queued for
    /// the first turn's pages).
    pub intro_page: usize,
    pub intro_pages: usize,
    pub intro_t: u32,
    /// The send-out's last line, kept in the box while the four boxes walk
    /// in (the ROM leaves it up behind the slide-in).
    pub intro_last: Option<String>,
    /// The action menu's own line, shown in the box until the next input:
    /// RUN's refusal in a trainer battle (`BattleScript_PrintCantRunFromTrainer`
    /// prints sText_NoRunningFromTrainers, battle_message.c:332).
    pub menu_msg: Option<String>,
    pub(super) move_selection_page: Option<MoveSelectionPage>,
    /// Each side's send-out clock (frames since its balls left the hand):
    /// the player's starts on the "Go! ..." page, the foes' on their
    /// "come on!" line (the ROM throws each active's ball together —
    /// PlayerHandleIntroTrainerBallThrow's double branch).
    pub sendout: [Option<u32>; 2],
    /// Sound requests the session made since the last drain (M554): the
    /// send-out cries, which the game feeds to its `SfxBus` the same way it
    /// drains `Battle::pending_sfx`.
    pub(super) pending_sfx: Vec<crate::sfx::SfxRequest>,
    /// Each player battler is beeping its low-HP cue
    /// (`gBattleSpritesDataPtr->battlerData[b].lowHpSong`) — the doubles half
    /// of `HandleLowHpMusicChange`.
    pub(super) low_hp_song: [bool; 2],
    /// The released pair's *second* cry per side: `Task_PlayCryWhenReleasedFromBall`
    /// plays the doubles cry, waits for it, then plays the mon's own cry
    /// (`CRY_MODE_NORMAL` / `CRY_MODE_WEAK`, src/pokeball.c:733-770). Holds
    /// the `sendout` frame the second cry is due on.
    pub(super) pending_second_cry: [Option<u32>; 2],
    /// The battle-start party tray (battle_interface.c
    /// `CreatePartyStatusSummarySprites`): one tray per side, six balls each —
    /// the ROM's double branch differs from a single battle only in where it
    /// puts a *switch-in* tray, not the battle-start one. Each side's tray
    /// leaves with its own throw (`hidepartystatussummary`).
    pub party_tray: Option<crate::battle::PartyTray>,
    pub phase: DPhase,
    pub messages: Vec<String>,
    pub(super) move_presentations: Vec<MovePresentation>,
    pub(super) presented_pages: usize,
    pub(super) text_page: usize,
    pub(super) animation_queue: std::collections::VecDeque<DoubleMoveAnimation>,
    pub(super) active_animation: Option<Box<DoubleMoveAnimation>>,
    pub outcome: Option<BattleOutcome>,
    /// Foes that went down, in order — the game layer grants exp.
    pub fainted_foes: Vec<(String, u8)>,
    /// Final physical slot of the original trainer roster, before switches
    /// or battle transformations; Cmd_getmoneyreward uses this level.
    pub trainer_last_level: u8,
    /// The player's own name, for the end pages ("{player} is out of…",
    /// "{player} got ¥N…") — the same `{B_PLAYER_NAME}` the singles print
    /// (M713).
    pub player_name: String,
    pub player_trainer_id: u32,
    pub player_female: bool,
    /// Badge count and wallet at battle start: the loss pages quote
    /// `ComputeWhiteOutMoneyLoss()` exactly as the field's `DoWhiteOut` will
    /// charge it (M703's shared formula).
    pub badge_count: u8,
    pub player_money: u32,
    pub(crate) battle_money: firered_data::battle::rewards::BattleMoney,
    pub(crate) struggle_uses: u32,
    /// The `lose_text` the running `trainerbattle_double` carried — the line
    /// the trainer says when the player wins (`STRINGID_TRAINER1LOSETEXT`,
    /// printed between "Player defeated" and the prize, M713/M714).
    pub trainer_defeat_text: Option<String>,
    /// Menu cursor: move-list position, target slot, etc.
    pub cursor: usize,
    pub target_cursor: usize,
    /// Frames since the target selection opened: the ROM blinks the chosen
    /// battler's sprite every 8 frames (SpriteCB_BlinkVisible,
    /// battle_main.c:2026).
    pub target_t: u32,
    pub picking_target: bool,
    pub pending_move: Option<String>,
    pub(super) pending_move_slot: Option<usize>,
    /// Choose phase layout: action list (FIGHT/SWITCH) → move or bench.
    pub action_list: bool,
    pub(super) hp_numbers_no_bars:[bool;2],
    pub bench_picking: bool,
    pub(super) bench_navigation: crate::party_menu::input::DoubleNavigation,
    pub(super) forced_replacement_slot: Option<usize>,
    pub(super) required_action_cursor: Option<usize>,
    pub(super) required_summary: Option<Box<crate::battle::StartMenu>>,
    pub(super) required_summary_flow: Option<RequiredSummaryFlow>,
    pub(super) required_summary_fade: Option<crate::fade::PaletteFade>,
    pub(super) required_refusal: bool,
    pub(super) pending_replacements: [bool;4],
    /// The party screen's refusal line ("X is already in battle!"), shown in
    /// its message window until the next input.
    pub bench_msg: Option<String>,
    /// Frames the party screen has been up (the selected icon's 12-frame
    /// bounce).
    pub bench_t: u32,
    /// The battle's bag snapshot (the single battle's `Battle::bag`), synced
    /// back by the game layer when the session closes. BAG in the action menu
    /// opens it (`PlayerHandleChooseItem` → `CB2_BagMenuFromBattle`,
    /// battle_controller_player.c:2456-2461).
    pub bag: firered_data::Bag,
    /// The battle bag's screen state while BAG is open (the action menu's slot
    /// 1): the pocket tab, the list cursor, the A menu (USE/CANCEL) and the
    /// message window. `None` = the bag is not up.
    pub bag_state: Option<crate::battle::BattleBag>,
    /// An item waiting for its party target (`ITEM_TYPE_PARTY_MENU` opens the
    /// party screen, `GetPartyLayoutFromBattleType` → PARTY_LAYOUT_DOUBLE;
    /// party_menu.c:4460 / 5823-5830). The name is the item being aimed.
    pub item_picking: Option<String>,
    /// The PP item's move chooser riding on that party screen
    /// (`ItemUseCB_TryRestorePP` → `ShowMoveSelectWindow`, party_menu.c:
    /// 4591-4616 / 4548-4571; PP UP uses `ItemUseCB_PPUp`, :4718-4724): the
    /// item, the party row it was aimed at and the move cursor.
    pub pp_move: Option<(String, usize, usize)>,
    /// Frames the item's party screen has been up.
    pub item_t: u32,
    /// The item used during this selection, if any: closing the bag commits
    /// the turn as `B_ACTION_USE_ITEM` (battle_main.c:3295-3306; the item's
    /// own effect already ran while the menu was open).
    pub(super) used_item: Option<String>,
    pub(super) flute_script: Option<crate::poke_flute::PokeFluteScript>,
    /// Each active player slot's move info for the move-list window: max PP
    /// and type name per move, captured like the single battle's
    /// the single battle move window. Refreshed
    /// whenever the slot's moveset changes (switch-in, Transform).
    pub move_info: [Vec<(u8, String)>; 2],
    /// Battle terrain (sNaturePowerMoves / sTerrainToType /
    /// Cmd_getsecretpowereffect read it; grass by default).
    pub terrain: u8,
    /// The player's gym badges (ShouldGetStatBadgeBoost, pokemon.c:2381) —
    /// only his own side is boosted.
    pub badges: firered_data::BadgeBoosts,
    pub speed_badge: bool,
    pub obedience: firered_data::obedience::TrainerContext,
    /// Battle weather, shared by both sides exactly like the single engine:
    /// 0 none / 1 rain / 2 sun / 3 sandstorm / 4 hail, five turns per use.
    pub weather: u8,
    pub weather_turns: u8,
    /// DRIZZLE / SAND_STREAM / DROUGHT weather never times out
    /// (B_WEATHER_*_PERMANENT, battle_util.c:1748-1774).
    pub weather_permanent: bool,
    /// FOLLOW_ME's lure for the current turn, per side (the attacking slot):
    /// `gSideTimers[side].followmeTimer/.followmeTarget`
    /// (battle_script_commands.c:8702-8706). Cleared at the turn's end by
    /// TurnValuesCleanUp (battle_main.c:3653-3654).
    pub followme: [Option<usize>; 2],
    /// Entry hazard layers per side (`gSideTimers[side].spikesAmount`):
    /// 1/2/3 layers cost a switch-in `maxHP / ((5 - layers) * 2)` — 1/8,
    /// 1/6, 1/4 (Cmd_trysetspikes :8110-8125, the switch-in bill at
    /// :4984-4990).
    pub spikes: [u8; 2],
    /// WISH pending per side, with the party index that asked for it
    /// (`gWishFutureKnock.wishCounter/wishMonId`, Cmd_trywish :8899-8930):
    /// two turns later the active battler heals half its max HP.
    pub wish: [Option<(u8, usize)>; 2],
    /// Side conditions, 5 turns each, indexed by side (`gSideTimers[side]`
    /// .reflectTimer/.lightscreenTimer/.mistTimer/.safeguardTimer — set at
    /// battle_script_commands.c:6426/7092/7375/8276, ticked by the field
    /// end-turn chain at battle_util.c:505-590). They cover *both* actives
    /// of the side in a double battle.
    pub reflect: [u8; 2],
    pub light_screen: [u8; 2],
    pub mist: [u8; 2],
    pub safeguard: [u8; 2],
    /// Where the resolving action sits in this turn's order and whether it
    /// is the last scheduled action — PROTECT fails for that one
    /// (gCurrentTurnActionNumber, battle_script_commands.c:6228).
    pub turn_pos: usize,
    pub turn_last: bool,
    /// The turn's action order as battler indices, in the order the actions
    /// resolved.
    pub last_order: [usize; 4],
    /// The priority of each battler's chosen move this turn, by battler index
    /// (`gChosenMoveByBattler` feeding ENDTURN_ORDER's GetWhoStrikesFirst).
    pub turn_priority: [i32; 4],
    pub(crate) rng: EncounterRng,
    pub(super) entry_abilities_pending: bool,
    pub(super) live_action_callbacks: bool,
    pub(super) initial_entry_events: Vec<InitialEntryEvent>,
    pub(super) initial_entry_page: Option<Box<InitialEntryPage>>,
    pub(super) initial_entry_event: Option<InitialEntryEvent>,
    pub(super) random_turn_number: u16,
    pub(super) pending: [Option<Action>; 2],
    pub(super) pending_turn: Option<TurnContinuation>,
    pub(super) selected_move_slots: [Option<usize>; 4],
    /// Controller output in native battler order, retained across target
    /// selection and locked continuations. It cannot be recovered by ID.
    pub(super) controller_move_slots: [Option<usize>; 4],
    /// GetMoveTarget has already drawn a random target for a disobedient move.
    pub(super) obedience_random_target: Option<(Side, usize)>,
    pub(super) current_move_obeyed: bool,
    /// gChosenMove remains the selected move while a called move changes
    /// gCurrentMove or Magic Coat changes the current attacker.
    pub(super) current_chosen_move: Option<String>,
    pub(super) current_move: Option<String>,
    pub(super) native_move_end: Option<use_move::MoveEnd>,
    pub(super) script_registers: Box<super::script_state::Registers>,
    /// The live gCurrMovePos, with its actual PP owner. Called moves retain
    /// the original slot; an obedience replacement installs its own slot.
    pub(super) current_move_slot: Option<(Side, usize, usize)>,
    /// SpecialStatus.lightningRodRedirected is marked during targeting,
    /// consumed late in attackcanceler, and cleared before the next action.
    pub(super) lightning_rod_redirected: [bool; 4],
    /// Called/bounced moves carry NO_PPDEDUCT. Deferred rampage billing must
    /// preserve that channel instead of charging a copied move's own slot.
    pub(super) rampage_pp_allowed: bool,
}
