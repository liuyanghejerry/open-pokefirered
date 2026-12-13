//! Debug for single battles and field menus.

use super::*;

impl Battle {

    pub(crate) fn debug_pending_single_damage(&self)->Option<serde_json::Value> {
        self.pending_single_damage.as_ref().map(|p|serde_json::json!({
            "player_attacks":p.attacker_is_player,"move":p.mv_name,"damage":p.damage,
            "preview_hp":p.preview_hp,"model_hp":if p.attacker_is_player {self.enemy.hp}else{self.player.hp},
            "hit":self.hit_anim.map(|(frames,enemy)|serde_json::json!({"frames":frames,"enemy":enemy})),
            "bar":self.hp_anim.map(|(enemy,shown,target)|serde_json::json!({"enemy":enemy,"shown":shown,"target":target,"pixels":self.native_bar_pixels(enemy),"current":self.hp_native.as_ref().map(|(_,bar)|bar.current)}))
        }))
    }

    pub(crate) fn debug_turn_history(&self) -> serde_json::Value {
        serde_json::json!({
            "player_status": self.player_status, "enemy_status": self.enemy_status,
            "stockpile": self.player_stockpile, "enemy_stockpile": self.enemy_stockpile,
            "player_item": self.player.held_item, "enemy_item": self.enemy.held_item,
            "player_last_move": self.player_last_move, "enemy_last_move": self.enemy_last_move,
        })
    }

    pub(crate) fn debug_set_fixture(
        &mut self,
        enemy_reserve: bool,
        enemy_move: Option<&str>,
        wild_route1: bool,
        ghost_user: bool,
    ) {
        let pokedex = firered_data::Pokedex::shared();
        if ghost_user {
            // Same temporary type assignment as a battle type change.
            // The party, artwork, stats and script choice remain live.
            self.player.type_ids = vec![pokedex.type_id("TYPE_GHOST").unwrap(); 2];
        }
        if enemy_reserve && self.enemy_queue.is_empty() {
            self.enemy_queue.push(self.enemy.clone());
            self.enemy_queue_slots.push(1);
        }
        if let Some(mv) = enemy_move {
            let pp = pokedex.move_(mv).map(|m| m.pp).unwrap_or(20);
            self.enemy.moves = vec![(mv.to_string(), pp)];
            if let Some(pre) = &mut self.preselected_turn {
                pre.switch_slot = None;
                pre.item_steps.clear();
                pre.enemy_choice = EnemyChoice::Move(mv.to_string());
            }
        }
        if wild_route1 {
            let mut foe = Mon::new_with_ivs(pokedex, "PIDGEY", 4, &["TACKLE"], [31; 6]);
            foe.hp = 17;
            foe.max_hp = 17;
            self.enemy = foe;
            self.player.hp = 20;
            self.player.max_hp = 20;
            if let Some(lead) = self.party.first_mut() {
                lead.hp = 20;
                lead.max_hp = 20;
            }
        }
    }

    pub(crate) fn debug_minimize_state(&self) -> serde_json::Value {
        serde_json::json!({"flags":[self.player_minimized,self.enemy_minimized],
            "evasion":[self.player_stages.evasion,self.enemy_stages.evasion],
            "obeyed":self.current_move_obeyed,
            "animation":self.move_anim.as_ref().and_then(|a|a.drawn_minimize().map(|m|
                serde_json::json!({"frame":a.frame,"actor":m.actor,"matrix":m.matrix,
                    "clones":m.clones.iter().map(|c|serde_json::json!({"matrix":c.matrix,"offset":c.offset,"subpriority":c.subpriority,"remaining":c.remaining})).collect::<Vec<_>>()})))})
    }

    // Test/debug accessors (used by game::tests).
    #[cfg(test)]
    pub fn debug_enemy_stage_attack(&self) -> i8 {
        self.enemy_stages.attack
    }

    #[cfg(test)]
    pub fn debug_party_backup_hp(&self) -> u16 {
        self.party.get(1).map(|m| m.hp).unwrap_or(0)
    }

    /// The battle copy's own party record (the exp lands there, M824).
    #[cfg(test)]
    pub fn debug_party_exp(&self, slot: usize) -> u32 {
        self.party.get(slot).map(|m| m.exp).unwrap_or(0)
    }

    #[cfg(test)]
    pub fn debug_party_level(&self, slot: usize) -> u8 {
        self.party.get(slot).map(|m| m.level).unwrap_or(0)
    }

    #[cfg(test)]
    pub fn debug_current_species(&self) -> &str {
        &self.player.species
    }

    #[cfg(test)]
    pub fn debug_set_enemy_attack(&mut self, v: u16) {
        self.enemy.attack = v;
    }

    #[cfg(test)]
    pub fn debug_set_enemy_level(&mut self, v: u8) {
        self.enemy.level = v;
    }

    #[cfg(test)]
    pub fn debug_safari_rock(&self) -> u32 {
        self.safari_rock
    }

    #[cfg(test)]
    pub fn debug_safari_bait(&self) -> u32 {
        self.safari_bait
    }

    #[cfg(test)]
    pub fn debug_safari_flee_pct(&self) -> u8 {
        self.safari_flee_pct
    }

    /// This turn's own flee chance (`Cmd_if_random_safari_flee`'s table).
    #[cfg(test)]
    pub fn debug_safari_flee_pct_now(&self) -> u32 {
        self.safari_flee_pct_now()
    }

    /// Pin the species' own `safariEscapeFactor` so the flee branch of a test
    /// is deterministic (0 = never, 20 = always in the rock branch).
    #[cfg(test)]
    pub fn debug_set_safari_escape_factor(&mut self, v: u32) {
        self.safari_escape_factor = v;
        self.safari_flee_pct = (v * 5) as u8;
    }

    /// Park the rock/bait counters so the flee table can be read directly.
    #[cfg(test)]
    pub fn debug_set_safari_counters(&mut self, rock: u32, bait: u32) {
        self.safari_rock = rock;
        self.safari_bait = bait;
    }

    #[cfg(test)]
    pub fn debug_safari_catch_factor(&self) -> u32 {
        self.safari_catch_factor
    }

    #[cfg(test)]
    pub fn debug_set_safari_catch_factor(&mut self, v: u32) {
        self.safari_catch_factor = v;
    }

    /// The attacker's own lunge this frame, `(enemy_dash_x, player_dash_x)`.
    /// The generic spell is the port's stand-in for moves with no script
    /// (`M583`); a scripted move's own `gHorizontalLungeSpriteTemplate`
    /// carries the attacker instead and suppresses it at spawn time.
    pub(super) fn debug_dash_offsets(&self) -> (i32, i32) {
        match self.dash_anim {
            Some((t, player_attacks)) if t > 0 => {
                let dist = if t > 6 { (12 - t) * 2 } else { (t - 1) * 2 } as i32;
                if player_attacks {
                    (0, -dist)
                } else {
                    (dist, 0)
                }
            }
            _ => (0, 0),
        }
    }

    /// The victim's hit jitter this frame — the decomp's damage beat, which a
    /// scripted strike arms and its animation's end starts (M583): the
    /// healthbox's 2 px alternation, `(enemy_x, player_x, enemy_y, player_y)`.
    pub(super) fn debug_hit_offsets(&self) -> (i32, i32, i32, i32) {
        match self.hit_anim {
            Some((t, enemy_victim)) if t > 0 => {
                let off = if t % 2 == 0 { 2 } else { -2 };
                if enemy_victim {
                    (off, 0, 0, 0)
                } else {
                    (0, off, 0, 0)
                }
            }
            _ => (0, 0, 0, 0),
        }
    }

    /// The two battler *sprites*' own offsets for this frame —
    /// `(enemy_x, enemy_y, player_x, player_y)`, on top of the sprites'
    /// base centres.  Everything that moves a battler sprite lands here: the
    /// dash, the hit jitter, the move script's `ShakeMon`/`ShakeMon2`/
    /// `ShakeMonInPlace` tasks and `TranslateSpriteLinearById`'s Lunge/Dip
    /// (which is why M1017 could separate them instead of stacking two
    /// guesses).  The renderer and the debug state both read this function,
    /// so `battle.anim.off` in a probe *is* what the frame draws.
    /// The player's dash keeps the sprite path's mirrored sign.
    pub fn debug_mon_sprite_offsets(&self) -> (i32, i32, i32, i32) {
        let (enemy_dash_x, player_dash_x) = self.debug_dash_offsets();
        let (enemy_hit_x, player_hit_x, enemy_hit_y, player_hit_y) =
            self.debug_hit_offsets();
        let mut enemy_x = enemy_dash_x + enemy_hit_x;
        let mut enemy_y = enemy_hit_y;
        let mut player_x = -player_dash_x + player_hit_x;
        let mut player_y = player_hit_y;
        if let Some(ma) = &self.move_anim {
            let (edx, edy, pdx, pdy) = ma.mon_shake();
            enemy_x += edx;
            enemy_y += edy;
            player_x += pdx;
            player_y += pdy;
            // `drawn_...`: a battler sprite's `x2` reaches the screen a frame
            // after the write — the OAM buffer is built by the next VBlank,
            // while `gBattle_BG3_X` goes straight into its register, which is
            // why the ROM's own frames show Earthquake's terrain leading the
            // battlers by one frame (M881's two oracle frames pin both).
            let (ldx, ldy, lpdx, lpdy) = ma.drawn_mon_sprite_offsets();
            enemy_x += ldx;
            enemy_y += ldy;
            player_x += lpdx;
            player_y += lpdy;
        }
        (enemy_x, enemy_y, player_x, player_y)
    }

    /// The rotation each battler *picture* is drawn with this frame —
    /// `(enemy, player)`, `None` on a side no `RotateMon*` task has left a
    /// matrix on.  It comes off the same channel as the offsets above:
    /// `mon_rotation`'s own value of the frame before (`drawn_mon_rotation`),
    /// because `SetSpriteRotScale` leaves the matrix in the OAM and the frame
    /// that samples through it is the next one (M1029).  The unit is the ROM's
    /// 1/65536 turn; a task that destroys itself without a `ResetSpriteRotScale`
    /// (`AnimTask_RotateMonSpriteToSide`'s mode 0 legs) leaves its tilt standing
    /// for the frames between it and the next writer (M1030).
    pub fn debug_mon_sprite_rotation(&self) -> (Option<i32>, Option<i32>) {
        self.move_anim
            .as_ref()
            .map_or((None, None), |ma| ma.drawn_mon_rotation())
    }

    /// Phase name for scripted captures (BattlePhase is private).
    pub fn debug_ball_phase(&self) -> &'static str {
        match &self.phase {
            BattlePhase::Intro => "intro",
            BattlePhase::Menu => "menu",
            BattlePhase::MoveSelect => "moves",
            BattlePhase::BagMenu => "bag",
            BattlePhase::SwitchMenu => "switch",
            BattlePhase::Resolving { .. } => "resolving",
            BattlePhase::NicknameAsk { .. } => "nickname_ask",
            BattlePhase::CaughtNaming => "caught_naming",
        }
    }

    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub fn debug_eff_speed(&self, is_player: bool) -> u32 {
        self.eff_speed(is_player)
    }

    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub fn debug_player_first(&self) -> bool {
        self.last_player_first
    }

    /// Debug-server: the battle phase label ("menu"/"moves"/"bag"/...).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    /// Read-only owner projection for physical-input QA. The party chooser,
    /// HP animation and result page remain authoritative for all input.
    pub(crate) fn debug_item_target(&self) -> Option<serde_json::Value> {
        self.item_party.as_ref().map(|(item, cursor, _)| serde_json::json!({
            "item": item, "cursor": cursor, "line": self.item_party_line,
            "used": self.item_party_used, "hp": self.item_party_hp,
            "move_choice": self.item_move.is_some(),
        }))
    }

    pub fn debug_phase(&self) -> &'static str {
        self.debug_ball_phase()
    }

    #[cfg(test)]
    pub fn debug_player_stage_attack(&self) -> i8 {
        self.player_stages.attack
    }

    #[cfg(test)]
    pub fn debug_player_stage_defense(&self) -> i8 {
        self.player_stages.defense
    }

    #[cfg(test)]
    pub fn debug_player_stage_accuracy(&self) -> i8 {
        self.player_stages.accuracy
    }

    #[cfg(test)]
    pub fn debug_enemy_stage_accuracy(&self) -> i8 {
        self.enemy_stages.accuracy
    }

    #[cfg(test)]
    pub fn debug_player_focus(&self) -> bool {
        self.player_focus
    }

    #[cfg(test)]
    pub fn debug_set_enemy_status(&mut self, s: StatusCondition) {
        if let StatusCondition::Confusion(turns) = s { self.enemy_confusion = turns; }
        else { self.enemy_status = s; }
    }

    #[cfg(test)]
    pub fn debug_set_player_status(&mut self, s: StatusCondition) {
        if let StatusCondition::Confusion(turns) = s { self.player_confusion = turns; }
        else { self.player_status = s; }
    }

    #[cfg(test)]
    pub fn debug_player_status(&self) -> StatusCondition {
        self.player_status
    }

    #[cfg(test)]
    pub fn debug_phase_is_menu(&self) -> bool {
        matches!(self.phase, BattlePhase::Menu)
    }

    #[cfg(test)]
    pub fn debug_phase_is_resolving_or_submenu(&self) -> bool {
        matches!(
            self.phase,
            BattlePhase::Resolving { .. }
                | BattlePhase::MoveSelect
                | BattlePhase::BagMenu
                | BattlePhase::SwitchMenu
        )
    }

    #[cfg(test)]
    #[allow(dead_code)] // used by old capture tests; kept for future ones
    pub fn debug_caught(&self) -> Option<&Mon> {
        self.caught.as_ref()
    }

    #[cfg(test)]
    pub fn debug_party_count(&self) -> usize {
        self.party.len()
    }

    /// Test helper: the party screen's cursor slot (`SLOT_CANCEL` is 6).
    #[cfg(test)]
    pub fn debug_switch_cursor(&self) -> usize {
        self.single_party_cursor().unwrap_or(self.switch_cursor)
    }

    /// Test helper: the party screen's refusal line, if any.
    #[cfg(test)]
    pub fn debug_switch_msg(&self) -> Option<&str> {
        self.switch_msg.as_deref()
    }

    /// The same line for the **debug server** (M1079): a driver walking the
    /// party screen has to see *why* a row was refused (`… has no energy left
    /// to battle!`, `… is already in battle!`, `…'s … prevents switching!`) —
    /// the screen stays up on a refusal, so a driver that only mashes A there
    /// spins forever (the m29 ladder's own hang: `switch_cursor` parked, the
    /// phase never leaving `switch`).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_switch_msg_dbg(&self) -> Option<String> {
        self.switch_msg.clone()
    }

    /// Current party order, with identity from the untransformed party mon.
    /// Nicknames and max HP cannot identify a member across swaps/level-ups.
    /// The active HP/status live in the battle controller, not its field copy.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_party_rows_dbg(&self) -> Vec<serde_json::Value> {
        self.party
            .iter()
            .enumerate()
            .map(|(slot, m)| {
                let active = slot == 0;
                serde_json::json!({
                    "sp": m.display_name(), "species": m.species,
                    "identity": [m.ot_id, m.personality, m.species],
                    "hp": if active { self.player.hp } else { m.hp },
                    "max": if active { self.player.max_hp } else { m.max_hp },
                    "status": format!("{:?}", if active { self.player_status }
                        else { m.status.unwrap_or(StatusCondition::None) }),
                    "confusion": if active { self.player_confusion } else { 0 },
                    "is_egg": m.is_egg, "is_bad_egg": m.is_bad_egg,
                })
            })
            .collect()
    }

    /// Test helper: whether the message box is waiting for a press.
    #[cfg(test)]
    pub fn debug_message_waits_for_a(&self) -> bool {
        self.message_waits_for_a()
    }

    /// Test helper: how many steps the running script has left.
    #[cfg(test)]
    pub fn debug_script_len(&self) -> usize {
        self.script.len()
    }

    /// Test helper: which move the FIGHT list has its cursor on.
    #[cfg(test)]
    pub fn debug_move_cursor(&self) -> usize {
        self.move_cursor
    }

    /// Debug-server: the action menu's cursor (0 FIGHT, 1 BAG, 2 POKéMON,
    /// 3 RUN), the move list's cursor and the party screen's slot — the three
    /// positions a driver needs to *navigate* a battle instead of mashing A
    /// (M590). `bag_state` (pub) carries the bag page's own pocket/cursor.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_action_cursor(&self) -> usize {
        self.cursor
    }

    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_move_cursor_dbg(&self) -> usize {
        self.move_cursor
    }

    /// How many move slots the list holds — the `gNumberOfMovesToChoose` a
    /// driver's bit walk has to respect (DOWN/RIGHT are count-checked).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_move_count(&self) -> usize {
        self.player.moves.len()
    }

    /// Read the same live limitations as FIGHT and the AI, without selecting
    /// an action or advancing PP, turn state, or RNG.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_usable_moves(&self, dex: &Pokedex) -> Vec<usize> {
        self.player.moves.iter().enumerate().filter_map(|(slot, (name, pp))| {
            dex.move_(name).filter(|mv| !self.move_limited(true, name, *pp, mv))
                .map(|_| slot)
        }).collect()
    }

    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_switch_cursor_dbg(&self) -> usize {
        self.single_party_cursor().unwrap_or(self.switch_cursor)
    }

    /// Test helper: drop every enemy (active + every queue refill) to `hp`
    /// and guarantee the mash-A flow acts first with a deep HP pool — the
    /// whiteout chain now punishes losses, so flow tests must really win.
    #[cfg(test)]
    pub fn debug_weaken_enemies(&mut self, hp: u16) {
        self.enemy.hp = hp;
        self.weaken_to = Some(hp);
        // A lone TACKLE keeps the AI from stalling (a 1-HP mon behind a
        // chaining PROTECT would otherwise deadlock the mash loop). Trainer
        // items are dropped too — an AI potion would undo the weaken.
        self.trainer_items.clear();
        self.enemy.moves = vec![("TACKLE".into(), 35)];
        for m in &mut self.enemy_queue {
            m.hp = hp;
            m.moves = vec![("TACKLE".into(), 35)];
        }
        self.player.level = self.player.level.max(60);
        self.player.max_hp = self.player.max_hp.max(3000);
        self.player.hp = self.player.max_hp;
        self.player.attack = self.player.attack.max(300);
        self.player.sp_atk = self.player.sp_atk.max(300);
        self.player.speed = self.player.speed.max(400);
        // Mash-A always picks slot 0: guarantee a damaging move (a level-up
        // replacement can leave a status move first). ICE_BEAM has no
        // immunity in Gen3 (Water Absorb would eat SURF — Lapras!).
        if self.player.moves.is_empty() {
            self.player.moves.push(("ICE_BEAM".into(), 15));
        } else {
            self.player.moves[0] = ("ICE_BEAM".into(), 15);
        }
    }

    #[cfg(test)]
    pub fn debug_player_species(&self) -> &str {
        &self.player.species
    }

    /// Test/debug: the AI's script flags (a trainer row's `aiFlags`,
    /// `data/trainers.h`). Nonzero debug flags explicitly exercise the AI
    /// controller even for a fixture constructed with Battle::new; ordinary
    /// wild battles carry none and do not run scoring.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn debug_set_ai_flags(&mut self, flags: u8) {
        self.ai_flags = flags;
    }

    /// Test/debug: seed the AI's picture of the player's last move
    /// (`gLastMoves`, which the switch chains and several CV scripts read).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn debug_set_player_last_move(&mut self, name: &str) {
        self.player_last_move = Some(name.to_string());
    }

    pub(crate) fn gender_debug(&self) -> serde_json::Value {
        serde_json::json!({
            "player_female": self.player_female,
            "old_man": self.old_man,
            "pokedude": self.pokedude.is_some(),
            "bag_female": self.player_female && !self.old_man && self.pokedude.is_none(),
        })
    }

    /// The per-slot scores `pick_enemy_move` draws from — the AI's whole
    /// opinion of the moveset. Exposed for the tests that pin individual
    /// script penalties (the pick itself is random among the best).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn debug_ai_scores(
        &mut self,
        pokedex: &Pokedex,
        chart: &TypeChart,
    ) -> Vec<(String, i32)> {
        self.ai_score_moves(pokedex, chart)
    }

    pub(crate) fn debug_substitute_state(&self)->serde_json::Value {
        let mut state=serde_json::json!({"hp":[self.player_sub,self.enemy_sub],"pictures":[self.shown_substitute(true),self.shown_substitute(false)],
            "faint":self.single_faint.as_ref().map(|f|serde_json::json!({"enemy":f.enemy,"phase":f.phase,"pause":f.pause,"converted":f.visual.converted,"offset":f.visual.offset,
                "swap":f.swap.as_deref().map(|a|serde_json::json!({"frame":a.frame,"offsets":[a.drawn_battler_offset(0),a.drawn_battler_offset(1)]}))}))});
        state["action_finished"] = self.single_action_owner.projection();
        state["history"] = self.single_history_projection();
        if let Some(p)=self.trainer_ball_projection() {state["trainer_ball"]=p;}
        if let Some(p)=self.safari_projection() {state["safari_selection"]=p;}
        if let Some(p)=&self.single_endturn_heal {state["heal"]=serde_json::json!({"player":p.player,"start":p.start,"target":p.target,"kind":p.kind,"phase":p.phase,"wait":p.wait});}
        if let Some(p)=self.move_heal_projection() {state["heal"]=p;}
        if let Some(p)=&self.present_trace {state["present"]=p.clone();}
        if let Some(p)=self.present_projection() {state["present_prefix"]=p;}
        if let Some(p)=&self.single_shed_skin {state["shed_skin"]=serde_json::json!({"player":p.player,"phase":p.phase,"wait":p.wait,"old_status":format!("{:?}",p.old_status)});}
        if let Some(p)=&self.single_future_attack {state["future_attack"]=serde_json::json!({"player":!p.shot.attacker_is_player,"phase":p.phase,"wait":p.wait,"start":p.start,"sub_start":p.sub_start,"damage":p.damage,"survival":p.survival,"blink_count":p.blink_count,"blink_hidden":p.blink_hidden,"healthbox_y":self.future_healthbox_y(!p.shot.attacker_is_player)});}
        if let Some(p)=&self.single_residual {state["residual"]=serde_json::json!({"player":p.player,"start":p.start,"damage":p.damage,"phase":p.phase,"wait":p.wait});if p.kind>0 {state["residual"]["kind"]=serde_json::json!(p.kind);}}
        if let Some(p)=&self.single_substitute_cost {state["cost"]=serde_json::json!({"player":p.player,"start":p.start,"cost":p.cost,"phase":p.phase,"pause":p.pause,"failure":p.failure});}
        if let Some(c)=&self.single_move_controller {state["move_controller"]=serde_json::json!({"player":c.player,"phase":c.phase,"remaining":c.remaining});}
        if self.substitute_move_body.iter().any(|b|*b) {state["move_body"]=serde_json::json!(self.substitute_move_body);}
        state
    }

    /// The Oak page's own state for the harness (M1014): its clock, whether
    /// the window has swapped in, how many characters of its line are up and
    /// whether the line has finished printing.
    pub fn debug_oak_page(&self) -> Option<(u32, bool, usize, bool)> {
        let page = self.oak_page.as_ref()?;
        let per = self.per_char();
        Some((page.t, page.swapped(), page.revealed(per), page.typed(per)))
    }

    /// The resolving beat's own numbers (M1014): the frames the current step
    /// has been up (`BattlePhase::Resolving`'s counter, 0 outside it) and how
    /// long that step's beat lasts.
    pub fn debug_beat(&self) -> (u32, u32) {
        let t = match self.phase {
            BattlePhase::Resolving { t } => t,
            _ => 0,
        };
        (t, self.step_beat)
    }

    /// Server-only read-only battle inspection fields (`debug_server_state`),
    /// kept separate from `debug_state()` so deterministic trace snapshots stay
    /// byte-identical.
    pub(crate) fn debug_server_extras(&self) -> serde_json::Value {
        serde_json::json!({
            "weather": self.weather,
            "weather_turns": self.weather_turns,
            "abilities": [self.player.ability, self.enemy.ability],
            "player_types": self.player.type_ids,
            "enemy_types": self.enemy.type_ids,
            "statuses": [format!("{:?}", self.player_status), format!("{:?}", self.enemy_status)],
            "sub_hp": [self.player_sub, self.enemy_sub],
            "stages": {
                "player": [
                    self.player_stages.attack,
                    self.player_stages.defense,
                    self.player_stages.speed,
                    self.player_stages.sp_atk,
                    self.player_stages.sp_def,
                    self.player_stages.accuracy,
                    self.player_stages.evasion,
                ],
                "enemy": [
                    self.enemy_stages.attack,
                    self.enemy_stages.defense,
                    self.enemy_stages.speed,
                    self.enemy_stages.sp_atk,
                    self.enemy_stages.sp_def,
                    self.enemy_stages.accuracy,
                    self.enemy_stages.evasion,
                ],
            },
            "screens": {
                "player": [
                    self.player_reflect,
                    self.player_light_screen,
                    self.player_safeguard,
                    self.player_mist,
                    self.player_spikes,
                ],
                "enemy": [
                    self.enemy_reflect,
                    self.enemy_light_screen,
                    self.enemy_safeguard,
                    self.enemy_mist,
                    self.enemy_spikes,
                ],
            },
            "held_items": [self.player.held_item, self.enemy.held_item],
            "first_battle_tutorial": self.has_first_battle_tutorial(),
            "oak_run_warning": self.oak_run_warning_debug(),
            "trainer_items": {
                "slots": self.trainer_items.slots,
                "remaining": self.trainer_items.len(),
                "initial": self.trainer_items.no(),
            },
            "dex_info": self.dex_info.as_ref().map(|d| serde_json::json!({
                "species": d.screen.species,
                "category": d.screen.category,
                "page": d.screen.page,
                "slot": d.screen.slot,
                "t": d.screen.t,
                "mon_page_shown": d.screen.mon_page_shown(),
                "ready": d.screen.ready(),
                "closing": d.close.is_some(),
                "gate": d.uses_registration_gate(),
            })),
        })
    }
}

#[cfg(test)]
mod party_observation_tests {
    use super::*;

    #[test]
    fn usable_moves_observe_live_pp_and_native_restrictions_without_advancing() {
        let dex = Pokedex::load();
        for restriction in ["none", "pp", "disable", "taunt", "torment", "imprison", "encore", "choice"] {
            let mut b = Battle::new(&dex,
                vec![Mon::new(&dex, "MEWTWO", 70, &["PSYCHIC"])], "STARMIE", 70, 19);
            // Live moves may differ from the frozen field/party row.
            b.player.moves = vec![("PSYCHIC".into(), 10), ("RECOVER".into(), 20), ("STRENGTH".into(), 0)];
            match restriction {
                "pp" => b.player.moves[1].1 = 0,
                "disable" => b.player_disabled = Some(("RECOVER".into(), 2)),
                "taunt" => b.player_taunted = 2,
                "torment" => { b.player_tormented = true; b.player_last_move = Some("RECOVER".into()); }
                "imprison" => { b.enemy_imprison = true; b.enemy.moves = vec![("RECOVER".into(), 20)]; }
                "encore" => b.player_encore = Some(("PSYCHIC".into(), 2)),
                "choice" => { b.player.held_item = Some("CHOICE_BAND".into()); b.player_choiced = Some("PSYCHIC".into()); }
                _ => {}
            }
            let before = (b.player.hp, b.player.moves.clone(), b.cursor, b.move_cursor,
                          b.rng.state(), b.rng.calls(), b.debug_phase());
            let expected = if restriction == "none" { vec![0, 1] } else { vec![0] };
            assert_eq!(b.debug_usable_moves(&dex), expected, "{restriction}");
            assert_eq!(b.debug_usable_moves(&dex), expected);
            assert_eq!(before, (b.player.hp, b.player.moves.clone(), b.cursor, b.move_cursor,
                               b.rng.state(), b.rng.calls(), b.debug_phase()));
        }
    }

    #[test]
    fn snapshots_keep_identity_through_transform_level_and_party_order_changes() {
        let dex = Pokedex::load();
        let mut lead = Mon::new(&dex, "DITTO", 30, &["TRANSFORM"]);
        lead.personality = 17;
        lead.nickname = "SAME".into();
        let mut backup = lead.clone();
        backup.personality = 29;
        let mut b = Battle::new(&dex, vec![lead, backup], "PIDGEY", 20, 5);
        b.player.species = "PIDGEY".into(); // battle image/species can transform
        b.player.max_hp += 2;
        b.player.hp = 7;
        b.player_status = StatusCondition::Poison;
        b.player_confusion = 3;
        let rng = (b.rng.state(), b.rng.calls());
        let first = b.debug_party_rows_dbg();
        assert_eq!(first[0]["identity"], serde_json::json!([0, 17, "DITTO"]));
        assert_eq!(first[0]["sp"], "SAME");
        assert_eq!(first[0]["species"], "DITTO");
        assert_eq!(first[0]["hp"], 7);
        assert_eq!(first[0]["max"], b.player.max_hp);
        assert_eq!(first[0]["status"], "Poison");
        assert_eq!(first[0]["confusion"], 3);
        assert_eq!(first[1]["status"], "None");
        b.party.swap(0, 1);
        b.player = b.party[0].clone();
        b.player_status = StatusCondition::None;
        b.player_confusion = 0;
        let second = b.debug_party_rows_dbg();
        assert_eq!(second[0]["identity"], first[1]["identity"]);
        assert_eq!(second[1]["identity"], first[0]["identity"]);
        assert_eq!((b.rng.state(), b.rng.calls()), rng, "observations do not advance RNG");
    }
}
