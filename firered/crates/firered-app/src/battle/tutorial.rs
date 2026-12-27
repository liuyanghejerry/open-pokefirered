//! Tutorial for single battles and field menus.

use super::*;

// ── 第一场战斗的大木教程页（M1014）─────────────────────────────────────────
//
// `BATTLE_TYPE_FIRST_BATTLE` 把两侧的控制器换成
// `battle_controller_oak_old_man.c` / `battle_controller_opponent.c`，四个钩子
// 会在各自的时机插一页 `gText_*`（`PrintOakTextWithMainBgDarkened`，
// src/battle_controller_oak_old_man.c:745-790）：
//
//   * 敌箱血条落位 → `gText_InflictingDamageIsKey`（`FIRST_BATTLE_MSG_FLAG_INFLICT_DMG`，
//     src/battle_controller_opponent.c:298-311）；**这一页就是这一场回合里的那页**；
//   * 我方打出"防御下降"那条消息 → `gText_LoweringStats`（`….STAT_CHG`，
//     src/battle_controller_oak_old_man.c:1766-1775）；
//   * 从包里用伤药 → `gText_KeepAnEyeOnHP`（`….HP_RESTORE`，:386-396）；
//   * 打开宝可梦栏 → 那一族（`….PARTY_MENU`，src/party_menu.c:5828-5845）。
//
// 时间线逐帧量自研究所对手战（docs/regression-m1014 §1）：以**敌箱血条落位**
// 那一帧为 t=0，
//   * t=+10 暗场第一步（keep 7/8），之后每 6 帧一步，共 4 步（+10/+16/+22/+28，
//     `BeginNormalPaletteFade(0xFFFFFF7E, 4, 0, 8, RGB_BLACK)` 的 5 位量化面）；
//   * t=+35 换窗（`BtlCtrl_DrawVoiceoverMessageFrame`）+ 第一个字；
//   * 之后每字 `per_char` 帧、换行多 `per_char - 1` 帧（与战斗框同一条尺）；
//   * 打完等按键（`\p` 的 `TextPrinterWaitWithDownArrow`），按下那一帧把窗里
//     的字清掉，+11 帧起往回提亮、同样 4 步 6 帧，+35 帧这一页交还。
pub(super) const OAK_PAGE_DARK_START: u32 = 10;

pub(super) const OAK_PAGE_DARK_STEP: u32 = 6;

pub(super) const OAK_PAGE_DARK_STEPS: u32 = 4;

/// 换窗那一帧（页面的第一张画）：暗场第 4 步之后 7 帧。
pub(super) const OAK_PAGE_SWAP: u32 = 35;

/// 按键之后到第一步提亮的帧数。
pub(super) const OAK_PAGE_UNDARK_START: u32 = 11;

/// 这一页的总长：按下那一帧起 `UNDARK_START + STEPS * STEP`。
pub(super) const OAK_PAGE_END: u32 = OAK_PAGE_UNDARK_START + OAK_PAGE_DARK_STEPS * OAK_PAGE_DARK_STEP;

/// 大木窗口的两行：笔位 (16,121)，行距 **15**（`B_WIN_OAK_OLD_MAN` 的
/// `sTextOnWindowsInfo_Normal`：`y = 1`、`lineSpacing = 1`、`FONT_MALE`，font 的
/// `maxLetterHeight` = 14 ⇒ 第二行在 121+15 = 136；量到的逐像素证据：
/// docs/regression-m1014 §1.2）。
pub(crate) const OAK_PAGE_PEN: (i32, i32) = (16, 121);

pub(crate) const OAK_PAGE_LINE_ADVANCE: i32 = 15;

/// 第一场战斗里插进来的那一页（M1014）。
pub(super) struct OakPage {
    /// 这一页的两行（原作 `gText_*` 按 `\n` 拆开）。
    pub(super) lines: [String; 2],
    /// 页面自己的钟：以**敌箱血条落位**那一帧为 0（与上面那串常量同一条）。
    pub(super) t: u32,
    /// 按下那一帧（`t` 计）；`None` = 还在打字/等按键。
    pub(super) pressed_at: Option<u32>,
}

/// 这一场里能被触发的四页（M1014）。原作的字串在
/// src/battle_message.c:507-518；`KeepAnEyeOnHP` 与胜负那两页是 `\p` 分页的
/// 多页字串（本片没做，见 docs/regression-m1014 §5）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum OakPageKind {
    /// 敌箱血条落位（`….INFLICT_DMG`）。
    InflictingDamage,
    /// 我方打出的"…的防御下降！"（`….STAT_CHG`）。
    LoweringStats,
}

impl OakPageKind {
    /// 原作的 `FIRST_BATTLE_MSG_FLAG_*` 那一位（include/battle_controllers.h:
    /// 287-293）。
    pub(super) fn flag(self) -> u8 {
        match self {
            OakPageKind::InflictingDamage => 0x1,
            OakPageKind::LoweringStats => 0x2,
        }
    }

    /// 这一页的两行。
    pub(super) fn lines(self) -> [String; 2] {
        match self {
            OakPageKind::InflictingDamage => [
                "OAK: Inflicting damage on the foe".into(),
                "is the key to any battle.".into(),
            ],
            OakPageKind::LoweringStats => [
                "OAK: Lowering the foe's stats".into(),
                "will put you at an advantage.".into(),
            ],
        }
    }
}

impl OakPage {
    /// 暗场系数（8 = 没暗，4 = 这一页的最终值）：`BeginNormalPaletteFade` 的
    /// 4 步各自落在 6 帧一格上，5 位量化后看得见的就是这 4 步。
    pub(super) fn dark_keep(&self, step: u32, steps: u32) -> u32 {
        if self.t < step {
            return 8;
        }
        8 - ((1 + (self.t - step) / OAK_PAGE_DARK_STEP).min(steps))
    }

    /// 这一页的暗场系数：提亮阶段是从 keep 4 往回走到 8 的同一串数。
    pub(super) fn keep(&self) -> u32 {
        if let Some(p) = self.pressed_at {
            if self.t < p + OAK_PAGE_UNDARK_START {
                return 4;
            }
            let step = self.t - (p + OAK_PAGE_UNDARK_START);
            return 4 + ((1 + step / OAK_PAGE_DARK_STEP).min(OAK_PAGE_DARK_STEPS));
        }
        self.dark_keep(OAK_PAGE_DARK_START, OAK_PAGE_DARK_STEPS)
    }

    /// 窗口换上了吗（`BtlCtrl_DrawVoiceoverMessageFrame`）：换窗那一帧起，
    /// 第一行、第二行都还没有字时窗口也已经立着。
    pub(super) fn swapped(&self) -> bool {
        self.t >= OAK_PAGE_SWAP
    }

    /// 这一页还立着吗（按键之后 `OAK_PAGE_END` 帧交还）。
    pub(super) fn done(&self) -> bool {
        self.pressed_at.is_some_and(|p| self.t >= p + OAK_PAGE_END)
    }

    /// 这一页的第 `idx` 行现在有几个字（笔位与战斗框同一条 `glyphs_revealed`
    /// 尺：第一个字落在换窗那一帧，之后每 `per` 帧一个字）。按下那一帧
    /// `\p` 的提示把窗里的字清掉（`EXT_CTRL_CODE_PAUSE_UNTIL_PRESS`），
    /// 所以之后是 0 个字 —— 窗口还立着，等这一页走完。
    pub(super) fn revealed(&self, per: u32) -> usize {
        if !self.swapped() || self.pressed_at.is_some() {
            return 0;
        }
        crate::game::glyphs_revealed(&self.lines, per + (self.t - OAK_PAGE_SWAP), per)
    }

    /// 整页打完（最后一个字上屏）。
    pub(super) fn typed(&self, per: u32) -> bool {
        self.swapped() && self.t >= OAK_PAGE_SWAP + crate::game::glyphs_total_frames(&self.lines, per)
    }
}

impl Battle {

    /// StartTrainerBattle (battle_setup.c): only EARLY_RIVAL reads this
    /// flags word. RIVAL_BATTLE_TUTORIAL is the original mask 3, while
    /// RIVAL_BATTLE_HEAL_AFTER is bit 0 and selects a different behavior.
    pub(crate) fn configure_early_rival(&mut self, flags: u16) {
        self.first_battle_tutorial = flags & 3 != 0;
        self.loss_multistring = if flags & 1 != 0 { 1 } else { 2 };
    }

    pub(crate) fn has_first_battle_tutorial(&self) -> bool {
        self.is_trainer && self.first_battle_tutorial
    }

    pub(crate) fn new_pokedude(dex:&Pokedex,course:u8,seed:u32,ot_id:u32)->Self {
        let course=crate::teachy_battle::Course::from_id(course).expect("four native battle programs");
        let mut rng=EncounterRng::from_native_state(seed);
        let (party,enemy)=crate::teachy_battle::parties(dex,course,&mut rng,ot_id);
        let mut battle=Self::new_with_ivs(dex,party,&enemy.species,enemy.level,0,[0;6]);
        battle.enemy=enemy;battle.rng=rng;
        battle.player_name="The POKé DUDE".into();battle.player_female=false;
        battle.pokedude=Some(Box::new(crate::teachy_battle::Pokedude::new(course)));
        battle.anim_on=true; // source explicitly excludes POKEDUDE from BattleSceneOff
        battle
    }

    pub(crate) fn is_pokedude(&self)->bool {self.pokedude.is_some()}
    pub(crate) fn pokedude_debug(&self)->Option<serde_json::Value> {
        let owner=self.pokedude.as_ref()?;
        Some(serde_json::json!({"course":owner.course as u8,"message_no":owner.message_no,
            "selection":owner.selection,"cancelled":owner.quit,"phase":format!("{:?}",self.phase),
            "inputs":owner.inputs.iter().map(|i|serde_json::json!({"action":i.action_idx,"move":i.move_idx,"timer":i.timer})).collect::<Vec<_>>(),
            "demo":owner.demo.map(|d|format!("{d:?}")),"demo_taken":owner.demo_taken,
            "voice":owner.voice.as_ref().map(|v|serde_json::json!({"state":v.state,"healthbox":v.healthbox,"visible":v.visible(),"lines":v.page.visible_lines(),"waiting":v.page.waiting(),"revealed":v.page.revealed(),
                "bg_coeff":v.coeff(false,false),"obj_coeff":v.coeff(true,false),"player_healthbox_coeff":v.coeff(true,true)}))}))
    }
    pub(crate) fn pokedude_cancelled(&self)->bool {self.pokedude.as_ref().is_some_and(|p|p.quit)}
    pub(crate) fn set_pokedude_exit_fade(&mut self,normal:Option<(u8,u8)>,fast:Option<(u8,u8)>) {
        if let Some(owner)=&mut self.pokedude {owner.exit_normal=normal;owner.exit_fast=fast;}
    }
    pub(crate) fn prepare_pokedude_reshow(&mut self) {
        self.phase=BattlePhase::Resolving {t:0};self.message.clear();self.typing=false;
        self.item_party=None;self.item_move=None;self.item_party_line=None;self.bag_state.menu=None;
        self.switch_msg=None;self.bounce_t=None;
        if let Some(owner)=&mut self.pokedude {owner.selection=0;}
    }
    pub(crate) fn cancel_pokedude(&mut self) {
        if let Some(owner)=&mut self.pokedude {
            if !owner.demo_taken && matches!(self.phase,BattlePhase::BagMenu|BattlePhase::SwitchMenu) {self.phase=BattlePhase::Menu;}
            // The quit callback stops controllers but leaves their current
            // VRAM window/OAM intact until its ALL-palettes fade is black.
            owner.quit=true;owner.demo=None;
        }
        self.outcome=Some(BattleOutcome::Drew);
    }
    pub(crate) fn take_pokedude_demo_request(&mut self)->Option<crate::teachy_battle::DemoRequest> {
        let owner=self.pokedude.as_mut()?;
        if owner.demo_taken {return None;}let request=owner.demo?;owner.demo_taken=true;Some(request)
    }
    pub(crate) fn pokedude_party(&self)->Vec<Mon> {
        let mut party=self.party.clone();
        if let Some(first)=party.first_mut() {*first=self.player.clone();first.status=status_option(self.player_status);}
        party
    }
    pub(crate) fn finish_pokedude_demo(&mut self,dex:&Pokedex,chart:&TypeChart) {
        let Some(owner)=self.pokedude.as_mut() else {return;};
        let Some(request)=owner.demo.take() else {return;};owner.demo_taken=false;owner.selection=0;
        match request {
            crate::teachy_battle::DemoRequest::StatusBag=>{
                self.player_status=StatusCondition::None;self.player.status=None;
                if let Some(first)=self.party.first_mut() {first.status=None;}
                let mut steps=vec![Step::ShowText("The POKé DUDE used\nANTIDOTE!".into())];
                steps.extend(self.begin_live_turn(dex,chart,"STRUGGLE",false));self.play_steps(steps);
            },
            crate::teachy_battle::DemoRequest::CatchingBag=>{
                self.start_ball_anim("POKE_BALL".into(),firered_data::CatchOutcome::Caught,false,false);
            },
            crate::teachy_battle::DemoRequest::MatchupsParty=>{
                self.pending_switch=Some(1);
                let steps=self.begin_live_turn(dex,chart,"STRUGGLE",true);self.play_steps(steps);
            },
        }
    }

    /// A matching controller command remains pending while the voiceover is
    /// running. Re-enter the real step only after ReturnFromPokedudeAction.
    pub(super) fn pokedude_intercept_step(&mut self)->bool {
        use crate::teachy_battle::Command;
        let command=match self.script.get(self.script_pos) {
            Some(Step::Attack {attacker_is_player:false,..}|Step::MultiAttack {attacker_is_player:false,..}|Step::CallerAnimation{player:false,..})=>Some((Command::UsedMove,1)),
            Some(Step::ExpBar {text:Some(_),level_up:false,..})=>Some((Command::GainedExp,0)),
            Some(Step::Immobile {is_player:false,reason}) if *reason=="is fast asleep"=>Some((Command::FastAsleep,1)),
            Some(Step::End(_))=>Some((Command::End,0)),
            _=>None,
        };
        let per=self.per_char() as usize;
        if let (Some(owner),Some((command,side)))=(&mut self.pokedude,command) {
            if owner.intercept(command,side,per) {owner.deferred_step=true;return true;}
        }
        false
    }

    pub(super) fn tick_pokedude(&mut self,dex:&Pokedex,chart:&TypeChart,input:&InputState)->bool {
        use crate::teachy_battle::{Command,DemoRequest};
        let per=self.per_char() as usize;
        let mut owner=self.pokedude.take().expect("controller");
        if let Some(voice)=&mut owner.voice {
            let (done,audio)=voice.tick(per,input);self.pending_sfx.extend(audio);
            if done {
                let exp=voice.exp;owner.voice=None;
                if exp {self.start_victory_music(firered_data::sfx::MUS_VICTORY_WILD);}
                owner.recheck=true;
                self.pokedude=Some(owner);
            } else {self.pokedude=Some(owner);}
            return true;
        }
        if owner.demo.is_some() {self.pokedude=Some(owner);return true;}
        if owner.deferred_step {
            owner.deferred_step=false;owner.recheck=false;self.pokedude=Some(owner);
            self.apply_step_text();return true;
        }
        let (selection,command)=match self.phase {
            BattlePhase::Menu=>(1,Some(Command::ChooseAction)),
            BattlePhase::MoveSelect=>(2,Some(Command::ChooseMove)),
            BattlePhase::BagMenu=>(3,Some(Command::OpenBag)),
            BattlePhase::SwitchMenu=>(4,Some(Command::ChoosePokemon)),
            _=>(0,None),
        };
        if selection!=owner.selection || owner.recheck {
            let new_selection=selection!=owner.selection;owner.recheck=false;
            owner.selection=selection;
            if let Some(command)=command {
                if selection==1 && new_selection {let _=owner.inputs[1].tick(owner.course,1,false,0);}
                if owner.intercept(command,0,per) {self.pokedude=Some(owner);return true;}
            }
        }
        if matches!(selection,1|2) {
            let cursor=if selection==1 {self.cursor}else{self.move_cursor} as u8;
            let tick=owner.inputs[0].tick(owner.course,0,selection==2,cursor);
            if tick.select_sound {self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));}
            if selection==1 {self.cursor=usize::from(tick.cursor);} else {self.move_cursor=usize::from(tick.cursor);}
            self.pokedude=Some(owner);
            if let Some(answer)=tick.answer {
                if selection==2 {
                    let name=self.player.moves[usize::from(answer)].0.clone();
                    let steps=self.begin_live_turn(dex,chart,&name,true);self.play_steps(steps);
                } else {match answer {0=>self.phase=BattlePhase::MoveSelect,1=>self.phase=BattlePhase::BagMenu,2=>{self.phase=BattlePhase::SwitchMenu;self.switch_cursor=0;self.switch_t=0;},_=>unreachable!("native tutorial actions")}}
            }
            return true;
        }
        if selection==3 || selection==4 {
            owner.demo=Some(if selection==4 {DemoRequest::MatchupsParty}else if owner.course==crate::teachy_battle::Course::Status {DemoRequest::StatusBag}else{DemoRequest::CatchingBag});
            self.pokedude=Some(owner);return true;
        }
        self.pokedude=Some(owner);false
    }

    pub fn is_old_man_tutorial(&self) -> bool {
        self.old_man
    }

    pub fn enable_old_man_tutorial(&mut self) {
        self.old_man = true;
        self.old_man_clock = 0;
        self.player_name = "OLD MAN".into();
        self.tray_pending = None;
        self.typing = true; self.typed_frames = 0;
    }

    /// Original simulated action input (64 + 64 frames) and bag task
    /// checkpoints (102 / 204 / 306 / 408). No player's input or catch roll.
    pub(super) fn tick_old_man(&mut self) -> bool {
        match self.phase {
            BattlePhase::Intro => {
                if self.message_up() && self.typed_frames >= self.typed_cost() {
                    self.prompt(); self.phase = BattlePhase::Menu;
                    self.old_man_clock = 0;
                }
            }
            BattlePhase::Menu => {
                self.old_man_clock += 1;
                if self.old_man_clock == 64 {
                    self.cursor = 1;
                    self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                } else if self.old_man_clock == 128 {
                    self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                    self.old_man_saved_bag = Some(self.bag.clone());
                    self.bag = firered_data::Bag::default();
                    self.bag.add("POTION", 1); self.bag.add("POKE_BALL", 1);
                    *self.bag_state = BattleBag::new();
                    self.phase = BattlePhase::BagMenu;
                    self.old_man_clock = 0;
                }
            }
            BattlePhase::BagMenu => {
                // The original task tests the old counter, then increments it.
                match self.old_man_clock {
                    102 | 204 => {
                        // FRLG ITEMS -> KEY ITEMS -> POKé BALLS; map the port tab indices.
                        self.bag_state.pocket = if self.old_man_clock == 102 {4} else {1};
                        self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_BAG_POCKET));
                    }
                    306 => {
                        self.bag_state.menu = Some((vec!["USE", "CANCEL"], 0));
                        self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                    }
                    408 => {
                        // HandleAction_OldManBallThrow retains the other two
                        // EWRAM slots and replaces the opponent's action.
                        self.turn_actions.select([(0, turn_actions::Action::OldMan), (1, turn_actions::Action::Finished)]);
                        self.bag = self.old_man_saved_bag.take().expect("tutorial bag backup");
                        self.bag_state.menu = None;
                        self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                        self.show_box(vec!["The old man used".into(), "POKé BALL!".into()]);
                        self.old_man_throw_pending = true;
                        self.phase = BattlePhase::Resolving {t:0};
                        return true;
                    }
                    _ => {}
                }
                self.old_man_clock += 1;
            }
            BattlePhase::Resolving {..} => {
                if self.typed_frames >= self.typed_cost() {
                    if self.old_man_throw_pending {
                        self.old_man_throw_pending = false;
                        self.start_ball_anim("POKE_BALL".into(), firered_data::CatchOutcome::Caught, false, false);
                        self.message = vec!["The old man used".into(), "POKé BALL!".into()];
                        return true;
                    }
                    self.old_man_clock += 1;
                    if self.old_man_clock == 127 {
                        self.outcome = Some(BattleOutcome::Caught);
                        self.typing = false;
                    }
                }
            }
            _ => return false,
        }
        true
    }

    /// Start the first battle's Oak page for `kind` (M1014) — true when the
    /// page took the frame. The four hooks fire once each, like the ROM's
    /// `simulatedInputState`-carried `FIRST_BATTLE_MSG_FLAG_*` bits.
    pub(super) fn start_oak_page(&mut self, kind: OakPageKind) -> bool {
        if !self.has_first_battle_tutorial() || self.oak_pages_shown & kind.flag() != 0
        {
            return false;
        }
        self.oak_pages_shown |= kind.flag();
        self.oak_page = Some(Box::new(OakPage {
            lines: kind.lines(),
            t: 0,
            pressed_at: None,
        }));
        true
    }

    /// The Oak page's own clock while it owns the frame (M1014): the dark
    /// stage, the window swap, the line's printing, its press-wait and the
    /// fade back — the ROM's `PrintOakTextWithMainBgDarkened` states 1..5.
    pub(super) fn tick_oak_page(&mut self, input: &InputState) {
        let per = self.per_char();
        let Some(page) = &mut self.oak_page else { return };
        let pressed = input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B);
        if page.pressed_at.is_none() && pressed {
            if page.typed(per) {
                // `EXT_CTRL_CODE_PAUSE_UNTIL_PRESS`'s prompt: the press
                // clears the window's line and the printer goes inactive on
                // this frame (the ROM's own frames have the page's text gone
                // by the frame after the press, docs/regression-m1014 §1.3).
                page.pressed_at = Some(page.t);
            } else if page.swapped() {
                // `canABSpeedUpPrint` covers the page's printer too: a press
                // finishes the line the way it does the battle box's.
                page.t =
                    OAK_PAGE_SWAP + crate::game::glyphs_total_frames(&page.lines, per);
            }
        }
        page.t += 1;
    }
}
