//! Animation for single battles and field menus.

use super::*;

impl Battle {
    pub(super) fn preparing_move(&self, player: bool, name: &str) -> bool {
        let charged = if player { &self.player_chargeup } else { &self.enemy_chargeup };
        charged.as_deref() == Some(name) || semi_target_move(self, !player) == Some(name)
    }

    /// Hit testing starts using the lock as soon as the action is selected.
    /// During takeoff the move's callback owns the picture's visibility.
    pub(super) fn semi_picture_hidden(&self, player: bool) -> bool {
        let Some(name) = semi_target_move(self, !player) else { return false; };
        // A goto changes the script label to FlySetUp, DiveSetUp, etc.
        // The active action retains the selected move through those jumps.
        let owns_picture = self.move_anim.as_ref().is_some_and(|anim| anim.attacker_is_player() == player)
            && matches!(self.script.get(self.script_pos),
                Some(Step::Attack { move_name, .. } | Step::CallerAnimation { move_name, .. }) if move_name == name);
        !owns_picture
    }

    pub(super) fn start_strike_animation(&mut self, command: PendingAnim) -> bool {
        self.strike = Some(StrikeBeat::Anim);
        match command {
            PendingAnim::Pause { hit_sound } => {
                self.next_animation_damage = None;
                self.strike = Some(StrikeBeat::AnimationPause { remaining: 32, hit_sound });
                true
            }
            PendingAnim::Move { name, attacker_is_player, power } => {
                self.start_move_anim(&name, attacker_is_player, power)
            }
            PendingAnim::Label { label, attacker_is_player, target_is_player, controller_behind_substitute } => {
                let native_anim = match label {
                    "General_HeldItemEffect" if attacker_is_player == target_is_player => {
                        Some(crate::battle_sendout::GeneralAnimation::HeldItemEffect)
                    }
                    "General_IngrainHeal" if attacker_is_player == target_is_player => {
                        Some(crate::battle_sendout::GeneralAnimation::IngrainHeal)
                    }
                    "General_WishHeal" if attacker_is_player == target_is_player => {
                        Some(crate::battle_sendout::GeneralAnimation::WishHeal)
                    }
                    "General_ItemSteal" => {
                        Some(crate::battle_sendout::GeneralAnimation::ItemSteal)
                    }
                    "General_ItemKnockoff" => {
                        Some(crate::battle_sendout::GeneralAnimation::ItemKnockoff)
                    }
                    _ => None,
                };
                if native_anim.is_some_and(|anim| {
                    self.queue_native_general_animation(
                        anim,
                        attacker_is_player,
                        controller_behind_substitute,
                    )
                }) {
                    return true;
                }
                self.start_label_anim_with_substitute_state(
                    label, attacker_is_player, target_is_player, None, controller_behind_substitute,
                )
            }
            PendingAnim::StatChange { target_is_player, arg, controller_behind_substitute } => {
                if let Ok(arg8) = u8::try_from(arg) {
                    if self.queue_native_stat_change(target_is_player, arg8, controller_behind_substitute) {
                        return true;
                    }
                }
                let started = self.start_label_anim_with_substitute_state(
                    "General_StatsChange", target_is_player, target_is_player, None, controller_behind_substitute,
                );
                if let Some(anim) = self.move_anim.as_mut().filter(|_| started) {
                    anim.bind_battle_animation_arg(arg);
                }
                started
            }
        }
    }

    pub(super) fn queue_effectiveness_sound(&mut self, effectiveness: u16, target_enemy: bool) {
        let sound = match effectiveness {
            1..=9 => firered_data::sfx::SE_NOT_EFFECTIVE,
            11.. => firered_data::sfx::SE_SUPER_EFFECTIVE,
            _ => firered_data::sfx::SE_EFFECTIVE,
        };
        let pan = if target_enemy { crate::sfx::SOUND_PAN_TARGET } else { crate::sfx::SOUND_PAN_ATTACKER };
        self.pending_sfx.push(crate::sfx::SfxRequest::panned(sound, pan, crate::sfx::SfxSource::Battle));
    }

    pub(super) fn animation_forms(&self) -> [firered_data::castform::Form;4] {
        std::array::from_fn(|id|self.single_form(id & 1))
    }

    pub(super) fn picture_animation(&self)->Option<&crate::move_anim::MoveAnim<'static>> {
        self.single_faint.as_ref().and_then(|f|f.swap.as_deref()).or(self.move_anim.as_deref())
    }

    /// Max PP and type for the currently active move slots, including the
    /// scene's owned move definitions and each slot's PP Up bonuses.
    pub(crate) fn active_move_info(&self) -> Vec<(u8, String)> {
        self.player.moves.iter().enumerate().map(|(slot, (name, _))| {
            let data = self.studio_moves.get(name).map(|(data, _)| data)
                .or_else(|| Pokedex::shared().move_(name));
            (data.map(|data| crate::bag_use::max_pp_with_bonus(
                data.pp, self.player.pp_ups.get(slot).copied().unwrap_or(0))).unwrap_or(0),
             data.map(|data| data.move_type.clone()).unwrap_or_else(|| "TYPE_NORMAL".into()))
        }).collect()
    }

    pub(super) fn move_label<'a>(&'a self,name:&'a str)->&'a str {
        self.studio_moves.get(name).and_then(|(m,_)|m.display_name.as_deref().or(m.display.as_deref())).unwrap_or_else(||move_label(name))
    }
    pub(super) fn move_animation_source<'a>(&'a self,name:&'a str)->&'a str {
        self.studio_moves.get(name).map(|(_,source)|source.as_str()).unwrap_or(name)
    }

    /// Start the move's decomp animation script (move_anim.rs interpreter).
    /// Returns false when the move has no script (fallback to hit/dash).
    /// `power` is the move's `gBattleMovePower` when the battle knows a
    /// dynamic one for this strike (`gDynamicBasePower`, M892) — the ROM hands
    /// `BtlController_EmitMoveAnimation` exactly that (battle_script_commands.c:
    /// 1688).  `None` leaves `gAnimMovePower` at the move table's own power.
    #[cfg(feature = "studio-preview")]
    pub fn prepare_studio_animation_preview(&mut self, mut anim: crate::move_anim::MoveAnim<'static>) {
        anim.bind_field(self.terrain, self.eff_weather());
        self.phase = BattlePhase::Resolving { t: 0 };
        self.message = vec![String::new()];self.typing = false;
        self.sendout_t = None;self.foe_sendout_t = None;
        self.box_entry = Some(23);self.foe_box_entry = Some(23);self.party_tray = None;
        self.move_anim = Some(Box::new(anim));
    }

    #[inline(never)]
    pub fn start_move_anim(
        &mut self,
        move_name: &str,
        attacker_is_player: bool,
        power: Option<u16>,
    ) -> bool {
        let db = firered_data::move_anims::MoveAnimsDb::shared();
        let target_is_player = match self.script.get(self.script_pos) {
            Some(Step::CallerAnimation { target, .. }) => *target == 0,
            _ => {
                let data = self.studio_moves.get(move_name).map(|(data, _)| data)
                    .or_else(|| Pokedex::shared().move_(move_name));
                if data.is_some_and(|m| m.target_user) { attacker_is_player } else { !attacker_is_player }
            }
        };
        let two_turn = Pokedex::shared().move_(move_name).is_some_and(|m| matches!(
            move_effect(m), MoveEffect::ChargeUp | MoveEffect::SemiInvul | MoveEffect::SolarBeam));
        let turn = u32::from(two_turn && !self.preparing_move(attacker_is_player, move_name));
        let animation = if let Some((owned, sprites)) = self.studio_animations.get(move_name) {
            crate::move_anim::MoveAnim::from_owned(owned.clone(), "PREVIEW", attacker_is_player, target_is_player, turn)
                .map(|mut anim| { anim.preview_sprites = Some(sprites.clone()); anim })
        } else { crate::move_anim::MoveAnim::new(db, self.move_animation_source(move_name), attacker_is_player, target_is_player, turn) };
        match animation
        {
            Some(mut anim) => {
                let user = if attacker_is_player { &self.player } else { &self.enemy };
                anim.bind_user_types(&user.type_ids);
                anim.bind_field(self.terrain, self.eff_weather());
                // The anchor model's picture offsets need the species (M583).
                anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                anim.species = std::array::from_fn(|id| self.single_animation_species(id));
                if self.is_trainer { anim.bind_single_trainer_slots(); }
                anim.friendship = [self.player.friendship, self.enemy.friendship, 0, 0];
                // `gAnimMovePower`: the scripts that shake with an amplitude
                // of 0 fall back to the move's own power
                // (battle_anim_ground.c:560-563) — the *dynamic* one when the
                // strike has it, the table's otherwise.
                anim.bind_substitute_pictures([self.shown_substitute(true),self.shown_substitute(false),false,false]);
                let explosion_fainted_player = self.script_pos > 0 && matches!(
                    self.script.get(self.script_pos - 1),
                    Some(Step::ExplosionHpZero { is_player }) if *is_player == attacker_is_player
                );
                if explosion_fainted_player {
                    let mut vis = [true, true, false, false];
                    vis[usize::from(!attacker_is_player)] = false;
                    anim.bind_battler_visibility(vis);
                }
                anim.move_damage=self.next_animation_damage.take().unwrap_or_else(||match self.script.get(self.script_pos) {
                    Some(Step::Attack {damage,..}|Step::MultiAttack {damage,..})=>i32::from(*damage),_=>0,
                });
                anim.move_power = power.map(|p| p.min(255) as u8).unwrap_or_else(|| {
                    self.studio_moves.get(move_name).map(|(m,_)|m.power).or_else(||firered_data::pokedex::Pokedex::shared()
                        .move_(move_name)
                        .map(|m| m.power))
                        .unwrap_or(0)
                });
                // Endeavor sets the HP difference directly. The shake still
                // reads the power left by the last damage calculation.
                if move_name == "ENDEAVOR" {
                    anim.move_power = self.last_calculated_power.min(255) as u8;
                }
                let id=usize::from(!attacker_is_player);
                anim.fury_cutter_count = self.fury_count[id] as u8;
                let behind=move_name!="SUBSTITUTE" && (self.shown_substitute(attacker_is_player) || self.substitute_move_body[id] && if attacker_is_player {self.player_sub>0}else{self.enemy_sub>0});
                if behind {
                    let remaining=match self.script.get(self.script_pos) {
                        Some(Step::MultiAttack {attacker_is_player:p,move_name:n,remaining,..}) if *p==attacker_is_player && n==move_name=>*remaining,
                        _=>0,
                    };
                    if self.substitute_move_body[id] {
                        self.single_move_controller=Some(SingleMoveController {player:attacker_is_player,phase:1,remaining,main:None});
                        self.move_anim=Some(Box::new(anim));
                    } else {
                        self.substitute_move_body[id]=true;
                        self.single_move_controller=Some(SingleMoveController {player:attacker_is_player,phase:0,remaining,main:Some(Box::new(anim))});
                        self.move_anim=Some(Box::new(self.substitute_swap_animation(attacker_is_player,true)));
                    }
                } else {self.move_anim=Some(Box::new(anim));}
                true
            }
            None => false,
        }
    }

    /// Start a **general-table** animation by label (M1072) — the port's
    /// `playanimation` (src/battle_script_commands.c:3849-3889): the script
    /// has no `moves` entry, only its own label (the delayed landings'
    /// `General_FutureSightHit` / `General_DoomDesireHit`,
    /// data/battle_anim_scripts.s:10804-10822 / :10824-…).  Unlike `start_move_anim`,
    /// the animation target is *not* derived from the attacker:
    /// `anim_target_is_player` is the battler the script's opening
    /// `AnimTask_SetAnimTargetToBattlerTarget` would write into
    /// `gBattleAnimTarget` (battle_anim_utility_funcs.c:935-939), because a
    /// general-table animation launches with attacker and target both set to
    /// the battler `playanimation` named (battle_gfx_sfx_util.c:230-231) —
    /// the port expresses the redirect as a constructor argument instead
    /// (see `MoveAnim::from_label`).
    ///
    /// `power` is a caller's `gAnimMovePower`; `None` leaves it at zero, which
    /// is what the general table's `EmitBattleAnimation` hands the script
    /// (`ClearBattleAnimationVars` left zero, src/battle_anim.c:162-198).
    /// Returns false when the label is missing or the controller skips it behind Substitute.
    pub fn start_label_anim(
        &mut self,
        label: &str,
        anim_attacker_is_player: bool,
        anim_target_is_player: bool,
        power: Option<u16>,
    ) -> bool {
        let behind = if anim_attacker_is_player { self.player_sub > 0 } else { self.enemy_sub > 0 };
        self.start_label_anim_with_substitute_state(label, anim_attacker_is_player, anim_target_is_player, power, behind)
    }

    pub(super) fn start_label_anim_with_substitute_state(
        &mut self,
        label: &str,
        anim_attacker_is_player: bool,
        anim_target_is_player: bool,
        power: Option<u16>,
        controller_behind_substitute: bool,
    ) -> bool {
        if crate::move_anim::general_animation_skipped_behind_substitute(label, controller_behind_substitute) {
            return false;
        }
        if label=="General_SubstituteFade" && controller_behind_substitute {self.substitute_picture[usize::from(!anim_attacker_is_player)]=Some(true);}
        let db = firered_data::move_anims::MoveAnimsDb::shared();
        match crate::move_anim::MoveAnim::from_label(
            db,
            label,
            anim_attacker_is_player,
            anim_target_is_player,
            0,
        ) {
            Some(mut anim) => {
                // The anchor model's picture offsets need the species (M583).
                anim.preview_icons=self.studio_icons.clone();anim.bind_picture_forms(self.animation_forms());
                anim.species = std::array::from_fn(|id| self.single_animation_species(id));
                if self.is_trainer { anim.bind_single_trainer_slots(); }
                anim.friendship = [self.player.friendship, self.enemy.friendship, 0, 0];
                anim.bind_substitute_pictures([self.shown_substitute(true),self.shown_substitute(false),false,false]);
                anim.bind_field(self.terrain, self.eff_weather());
                anim.move_power = power.map(|p| p.min(255) as u8).unwrap_or(0);
                self.move_anim = Some(Box::new(anim));
                true
            }
            None => false,
        }
    }
}
