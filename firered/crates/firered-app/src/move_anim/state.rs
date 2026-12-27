use super::*;

/// One frame's worth of the counters the script's own gates read.  It is both
/// the *view* [`MoveAnim::gate_view`] hands the script (the live lists plus the
/// deaths the frame's own callbacks have just applied, which the script must
/// not see yet — see [`MoveAnim::deferred_deaths`]) and the tally of those
/// deferred deaths itself, so the two can be added apart.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct GateCounters {
    /// `gAnimVisualTaskCount`'s task half.
    pub visual_tasks: usize,
    /// The same counter's sprite half (the `createsprite` sprites).
    pub counted_sprites: usize,
    /// `gAnimSoundTaskCount`.
    pub sound_tasks: usize,
    /// `sMonAnimTaskIdArray[0..1]`'s "still live" bits (`monbg`).
    pub mon_bg: [bool; 2],
}

/// Interpreter over one move's animation command stream.
pub struct MoveAnim<'a> {
    pub(in crate::move_anim) trainer_ball: Option<Box<ball_throw::State>>,
    pub(in crate::move_anim) safari: Option<Box<safari::State>>,
    pub(in crate::move_anim) db: &'a MoveAnimsDb,
    pub(in crate::move_anim) entry: std::borrow::Cow<'a,[AnimCmd]>,
    pub(in crate::move_anim) owned_db: Option<std::sync::Arc<MoveAnimsDb>>,
    pub(crate) preview_icons:Option<std::sync::Arc<firered_data::IconDb>>,
    pub(crate) preview_sprites: Option<std::sync::Arc<firered_data::studio_graphics::PreviewSprites>>,
    /// Name of the current label stream (fall-through lookups).
    pub(in crate::move_anim) entry_name: String,
    pub(in crate::move_anim) pc: usize,
    /// Call frames: the *label name* and the return pc. The name is what the
    /// linear fall-through needs when a called label runs off its end
    /// (`entry_name` must follow `entry`, docs/regression-m458).
    pub(in crate::move_anim) stack: Vec<(String, usize)>,
    /// sAnimFramesToWait (negative = resume next frame, per `delay 0`).
    pub(in crate::move_anim) wait: i32,
    /// gAnimScriptCallback (RunAnimScriptCommand / WaitAnimFrameCount).
    pub(in crate::move_anim) callback: Callback,
    pub(in crate::move_anim) active: bool,
    /// gBattleAnimArgs (setarg writes, createsprite overwrites, jumpargeq reads).
    pub(in crate::move_anim) args: [i32; 16],
    /// gAnimMoveTurn (choosetwoturnanim / jumpifmoveturn).
    pub(in crate::move_anim) turn: u32,
    /// Active Random state: live battle callbacks adopt their owner via
    /// tick_shared; standalone animation fixtures retain a fixed script seed.
    pub(in crate::move_anim) rng: u32,
    pub(in crate::move_anim) rng_calls: u64,
    pub(in crate::move_anim) attacker_is_player: bool,
    pub(in crate::move_anim) target_is_player: bool,
    /// Most recent loadspritegfx tag (sprite colour keying).
    pub(in crate::move_anim) cur_tag: i32,
    /// The gPaletteFade singleton; software blends bind to it (and, from
    /// M875, the battle's draw reads its mask and coefficient off it).
    pub(in crate::move_anim) palette_fade: Option<ScriptFade>,
    /// `gPaletteFade` with mode HARDWARE_FADE (AnimTask_HardwarePaletteFade).
    pub hw_fade: Option<HwFade>,
    pub(crate) spotlight_window: bool,
    /// The battler sprite offsets as the screen shows them — see
    /// [`MoveAnim::drawn_mon_sprite_offsets`].
    pub(in crate::move_anim) drawn_offsets: (i32, i32, i32, i32),
    /// The two battler sprites' own `x2`/`y2` as the `ShakeMon` family leaves
    /// them, `[slot][axis]` — one shared field per sprite, like the ROM's
    /// `gSprites[gBattlerSpriteIds[..]].x2` — read by
    /// [`MoveAnim::mon_shake`] and written by the shake tasks in place.
    pub(in crate::move_anim) shakes: [[i32; 2]; 4],
    /// The same field as the screen shows it: the ROM builds the OAM buffer a
    /// frame after the write, so a shake's offset lands one frame late (the
    /// `drawn_offsets` above, for the tasks' own channel).
    pub(in crate::move_anim) drawn_shakes: [[i32; 2]; 4],
    pub(crate) drawn_double_team: Option<(usize, [i32; 2])>,
    pub(in crate::move_anim) drawn_battler_offsets: [[i32; 2]; 4],
    /// BG3 is copied by VBlankCB_Battle. RunTasks writes battler x2 after
    /// BuildOamBuffer, so that write crosses one additional display boundary.
    pub(in crate::move_anim) uploaded_shake_bg3: Option<i32>,
    pub(in crate::move_anim) uploaded_shake_bg3_y: Option<i32>,
    pub(super) queued_visibility: [Option<bool>; 4],
    pub(in crate::move_anim) sprite_palette_rotation: u8,
    pub(super) tag_palette: TagPalette,
    pub(in crate::move_anim) queued_shake_oam_x: [Option<i32>; 4],
    pub(in crate::move_anim) queued_shake_oam_y: [Option<i32>; 4],
    pub(in crate::move_anim) queued_task_oam: [Option<[i32; 2]>; 4],
    pub(in crate::move_anim) queued_rot_oam: [Option<Option<i32>>; 4],
    pub(in crate::move_anim) scaling_oam: [Option<battler_affine::Oam>; 4],
    /// OAM carries the OBJ mode. BLDALPHA is read live, including a
    /// `blendoff` issued between uploading the final matrix and drawing it.
    pub(in crate::move_anim) drawn_obj_blend: [bool; 4],
    pub(in crate::move_anim) drawn_attract_alpha: u8,
    pub(in crate::move_anim) clear_mon_bg_runs: u32,
    pub(in crate::move_anim) scanline_dx: Option<Box<[i16; 112]>>,
    pub(in crate::move_anim) drawn_scanline_dx: Option<Box<[i16; 112]>>,
    pub(in crate::move_anim) substitute_picture: [Option<bool>;4],
    pub(in crate::move_anim) drawn_substitute_picture: [Option<bool>;4],
    pub(in crate::move_anim) picture_alpha:[u8;4],pub(in crate::move_anim) drawn_picture_alpha:[u8;4],
    pub(in crate::move_anim) picture_matrix:[Option<(i32,i32,i32,i32)>;4],pub(in crate::move_anim) drawn_picture_matrix:[Option<(i32,i32,i32,i32)>;4],
    // A copy to the unfaded buffer changes the source for the *next*
    // blend. Until then the uploaded palette remains unchanged.
    pub(super) mon_unfaded: Option<(usize, u8, [i32; 3])>,
    pub(super) mon_fade_source: Option<(usize, u8, [i32; 3])>,
    pub(super) drawn_mon_fade_source: Option<(usize, u8, [i32; 3])>,
    pub(in crate::move_anim) mon_palette_blend: [Option<(u8, [i32; 3])>; 4],
    pub(in crate::move_anim) drawn_mon_palette_blend: [Option<(u8, [i32; 3])>; 4],
    pub(super) inverted_palettes: u32,
    pub(super) drawn_inverted_palettes: u32,
    pub(crate) field_fade_first_line: u8,
    pub(in crate::move_anim) role_play: Option<RolePlaySilhouette>, pub(in crate::move_anim) drawn_role_play: Option<RolePlaySilhouette>,
    pub(in crate::move_anim) buffered_silhouette: Option<RolePlaySilhouette>,
    pub(in crate::move_anim) bg_palette_blend: Box<[Option<(u8,[i32;3])>;16]>, pub(in crate::move_anim) drawn_bg_palette_blend: Box<[Option<(u8,[i32;3])>;16]>,
    pub(in crate::move_anim) mon_bg_copies: [Option<MonBgCopy>;2], pub(in crate::move_anim) drawn_mon_bg_copies: [Option<MonBgCopy>;2],
    pub(in crate::move_anim) mon_bg_hidden: [bool;4], pub(in crate::move_anim) drawn_mon_bg_hidden: [bool;4],
    pub(in crate::move_anim) next_task_serial: u64, pub(in crate::move_anim) current_task_priority: u8,
    pub(in crate::move_anim) minimize:Option<MinimizeAnimation>,pub(in crate::move_anim) drawn_minimize:Option<MinimizeAnimation>,
    pub(in crate::move_anim) buffered_minimize: Option<MinimizeAnimation>,
    pub(in crate::move_anim) buffered_traces: Vec<TracePicture>,
    pub(in crate::move_anim) drawn_traces: Vec<TracePicture>,
    pub(in crate::move_anim) battle_animation_arg:u16,pub(in crate::move_anim) battler_visible:[bool;4],pub(in crate::move_anim) stat_change:Option<StatChangeMask>,pub(in crate::move_anim) drawn_stat_change:Option<StatChangeMask>,
    pub(in crate::move_anim) metal: Option<MetallicShine>,
    pub(in crate::move_anim) drawn_metal: Option<MetallicShine>,
    pub(in crate::move_anim) cure: Option<CureBubbles>,
    pub(in crate::move_anim) drawn_cure: Option<CureBubbles>,
    pub(in crate::move_anim) surf: Option<SurfWave>,
    pub(in crate::move_anim) drawn_surf: Option<SurfWave>,
    pub(in crate::move_anim) gray: [bool; 4],
    pub(in crate::move_anim) drawn_gray: [bool; 4],
    pub(in crate::move_anim) video_work: Option<VideoWork>,
    pub(in crate::move_anim) form_change:Option<form_change::State>,pub(in crate::move_anim) drawn_form_change:Option<form_change::State>,
    pub(in crate::move_anim) picture_forms: [firered_data::castform::Form; 4],
    pub(in crate::move_anim) bg_scroll:[i16;2], pub(in crate::move_anim) drawn_bg_scroll:[i16;2], pub(in crate::move_anim) bg_small_screen:bool, pub(in crate::move_anim) drawn_bg_small_screen:bool,
    pub(in crate::move_anim) raw_bg_base: Box<RawBgPalettes>, pub(in crate::move_anim) raw_bg_faded: Box<RawBgPalettes>, pub(in crate::move_anim) drawn_raw_bg: Box<RawBgPalettes>,
    /// Each battler sprite's own rotation, `[slot]` indexed 0 the player's
    /// sprite and 1 the enemy's — the `RotateMon*` tasks' `SetSpriteRotScale`
    /// writes, which the picture samples through (see
    /// [`MoveAnim::mon_rotation`]).  One field per *sprite*, like the shake
    /// offsets above and the ROM's own OAM matrix: a task that walks away
    /// without resetting leaves it standing for the next one (DOUBLE_EDGE and
    /// ARM_THRUST pair a mode 0 leg with a mode 1 leg that carries on from it).
    pub(in crate::move_anim) sprite_rot: [Option<i32>; 4],
    /// The same as the screen shows it — see
    /// [`MoveAnim::drawn_mon_rotation`].  It rides the same one-frame OAM lag
    /// as the offsets above: the matrix a tile is sampled through reaches the
    /// OAM a frame after the write.
    pub(in crate::move_anim) drawn_rotation: [Option<i32>; 4],
    /// The two battlers' species, [player, enemy] — what the anchor model's
    /// picture offsets need (`GetBattlerSpriteFinal_Y`'s `GetBattlerYDelta`).
    /// Empty until the battle tells us (M583).
    pub species: [String; 2],
    pub(in crate::move_anim) double_participants: Option<(usize, usize, [String; 4])>,
    /// `gAnimMovePower`: the running move's own power, which
    /// `AnimTask_HorizontalShake` falls back to for its amplitude when a
    /// script passes 0 (battle_anim_ground.c:560-563).  The battle fills it in
    /// with the move's table entry (M877).
    pub move_power: u8,
    pub(crate) friendship: [u8; 4],
    /// Attacker's disable-struct counter in the move-animation packet.
    pub(crate) fury_cutter_count: u8,
    /// gAnimMoveDmg decoded by the actual move-animation controller.
    pub move_damage: i32,
    pub(crate) battle_terrain: i32,
    pub(crate) rollout_counter: u8,
    pub(crate) anim_weather: i32,
    pub(crate) water_spout_power: u8,
    pub(in crate::move_anim) custom_pan: i32,
    /// Task_FadeToBg state (fadetobg/restorebg; polled by waitbgfade*).
    pub(in crate::move_anim) bg_fade: Option<BgFade>,

    pub frame: u32,
    pub sfx_log: Vec<SfxEvent>,
    /// Cries the animation produced this tick (M554) — the battle drains it
    /// the same way it drains `sfx_log`.
    pub cry_log: Vec<CryCue>,
    /// Cues scheduled for a later frame (the double-cry / echo tasks' second
    /// call).
    pub(in crate::move_anim) pending_cries: Vec<(u32, CryCue)>,
    pub fx_log: Vec<FxEvent>,
    /// The blend registers' EVA while a `setalpha` is in force (None after
    /// `blendoff`): the animation layer mixes with the frame at eva/16
    /// (src/battle_anim.c Cmd_setalpha sets BLDCNT/BLDALPHA outright).
    /// `setalpha`'s BLDALPHA pair: the sprite's own weight and the
    /// background's. The hardware blends `(src * EVA + dst * EVB) / 16`, so
    /// the destination's weight is EVB — *not* `16 - EVA` (they only coincide
    /// when the two add up to 16, and `setalpha 12, 8` does not).
    pub(in crate::move_anim) blend_eva: Option<u8>,
    pub(in crate::move_anim) blend_evb: Option<u8>,
    /// `invisible`/`visible` on a battler's own sprite, indexed
    /// [enemy, player] (the script names ANIM_ATTACKER/ANIM_TARGET and the
    /// battle's target side factors in).
    pub(in crate::move_anim) hidden: [bool; 4],
    pub(in crate::move_anim) drawn_hidden: [bool; 4],
    /// M572 anchor model: the two battler sprites' geometry, indexed
    /// [player, enemy].  Single-battle `sBattlerCoords` only.
    pub battlers: [BattlerAnchor; 4],
    /// Sprites a task spawned and is waiting on (Eruption's
    /// tActiveSprites, Volt Tackle's live-bolt count).
    pub(in crate::move_anim) awaited: i32,
    /// The effect background `changebg`/`fadetobg` switched to (an index into
    /// gBattleAnimBackgroundTable); None while the field's own background is
    /// up (also after `restorebg`).
    pub(in crate::move_anim) bg: Option<u8>,
    pub sprites: Vec<AnimSprite>,
    pub(in crate::move_anim) displayed_projectiles: Vec<AnimSprite>,
    /// gSpriteOrder restricted to slots available to the animation.
    /// Indices are front-to-back positions, values are allocation order.
    pub(in crate::move_anim) sprite_order: Vec<usize>,
    pub(in crate::move_anim) previous_live_slots: usize,
    pub(in crate::move_anim) visual_tasks: Vec<LiveTask>,
    pub(in crate::move_anim) sound_tasks: Vec<SoundTask>,
    /// Ordered against the play requests in sfx_log; never counted as a new song.
    pub(in crate::move_anim) pan_writes: Vec<(usize, i8)>,
    pub(in crate::move_anim) sound_paused_through: u32,
    /// What the script's own gates see this frame — the counters as of the
    /// **end of the previous one**.
    ///
    /// The ROM runs the two halves of a frame in two different callbacks:
    /// the anim script in `gMain.callback1` (`BattleMainCB1` →
    /// `gBattleMainFunc` + the battler controllers → `gAnimScriptCallback`,
    /// src/battle_main.c:2204-2209, battle_controller_player.c:2355) and
    /// every sprite/task callback in `callback2` (`BattleMainCB2` →
    /// `AnimateSprites` + `RunTasks`, :1447-1455; `main.c` calls callback1
    /// before callback2).  So `gAnimVisualTaskCount` / `gAnimSoundTaskCount`
    /// are read by the script a frame *before* the death it gates on has
    /// happened in that same frame — M1035 measured it on ROCK_TOMB: the
    /// terrain task's last body call runs in frame 25 (`gAnimVisualTaskCount`
    /// 1 → 0 across that frame) and the script's `waitforvisualfinish` only
    /// lets go on frame 26.  The port used to hand the script the counts the
    /// same frame's `tick_tasks` had just left, which released every counted
    /// gate one frame early.  What the counters gain *this* frame is still
    /// visible (the script's own `createvisualtask`/`createsprite` bump them
    /// in place), so only the callbacks' deaths are deferred — see
    /// [`MoveAnim::gate_view`].
    pub(in crate::move_anim) deferred_deaths: GateCounters,
    /// Older shake CB2 writes that ran earlier in this combined tick, so a
    /// newly spawned absolute shake can replay them between CB1 init and CB2.
    pub(super) shake_cb2_steps: [Vec<ShakeCb2Step>; 4],
    /// A native Main CB1 script callback and its following CB2 tail share
    /// one animation frame. Legacy tick never opens this split callback.
    pub(in crate::move_anim) native_frame_open: bool,
    pub(in crate::move_anim) affine_batch_hold: Option<u32>,
    /// A long CB1 sprite batch can be interrupted before its last creates.
    pub(super) resume_sprite_batch: bool,
    pub(super) buffered_blend: Option<(u8, u8)>,
    pub(in crate::move_anim) main_move_controller: bool,
    /// `gMPlayInfo_SE1` / `gMPlayInfo_SE2` (`IsSEPlaying`, src/sound.c:612-619):
    /// the frame each player's current cue runs out of *sequence*. The port
    /// reads a cue's own pattern off the rendered SE table
    /// (`assets/sfx/index.json`'s `track_frames`, M1026 — not the WAV's
    /// `seconds`, which stops at the audible tail); a *looping* cue never runs
    /// out, which is what the ROM's 90-frame halt is for
    /// (src/battle_anim.c:479-490).
    pub(in crate::move_anim) se_until: [u32; 2],
    se_restarted: [Option<u32>; 2],
    /// `sSoundAnimFramesToWait`: how many `end`/`waitsound` calls have found
    /// an SE still playing. The ROM resets it whenever the task counts are up
    /// again and halts both players once it passes 90.
    pub(in crate::move_anim) se_wait: u32,
    /// `sMonAnimTaskIdArray[0]` / `[1]` (src/battle_anim.c:36, written by
    /// `Cmd_monbg` :580/:611): whether each side's `monbg` copy still has its
    /// live `Task_InitUpdateMonBg`.  `Cmd_end` (:470) refuses to clear
    /// `gAnimScriptActive` while either is set, so the copy's *whole*
    /// lifetime — not just the `monbg` command — is part of the animation
    /// (M1023: 174 of the 356 move scripts call `monbg`).
    pub(in crate::move_anim) mon_bg_task: [bool; 2],
    /// Display frame that launched Task_ClearMonBg with a live BG copy.
    pub(in crate::move_anim) clear_mon_bg: Option<u32>,
    /// Every sprite/task spawned so far with its lifetime provenance — the
    /// M571 lifetime audit's input.
    pub spawn_log: Vec<SpawnRecord>,
    /// M571 audit knock: treat every un-ported lifetime as 0 (the
    /// "no guessed defaults" counterfactual).
    pub zero_all_defaults: bool,
    /// M571 audit knock: treat these named templates/tasks as if their
    /// lifetime were 0, everything else unchanged (per-template attribution).
    pub zeroed: Vec<String>,
    /// Set by `sprite_machine` when it fell through to the declared default.
    pub(in crate::move_anim) last_sprite_default: bool,
    /// The sprite the machine factory just built should start on (the anim
    /// table's variant index — `StartSpriteAnim(sprite, 1)` in
    /// `AnimRoarNoiseLine_Init` is the sheet's second half), and whether its
    /// art is flipped (`sprite->hFlip` / `vFlip`).
    pub(in crate::move_anim) last_sprite_variant: usize,
    pub(in crate::move_anim) last_sprite_flip: (bool, bool),
    /// Set by `cmd_createvisualtask`'s final branch — the ported `else if`
    /// arms in front of it share the same tail, so they say so explicitly.
    pub(in crate::move_anim) last_task_default: bool,
}

#[inline(never)]
fn alloc_none_array_16<T: Copy>() -> Box<[Option<T>; 16]> {
    let v: Vec<Option<T>> = vec![None; 16];
    v.into_boxed_slice()
        .try_into()
        .ok()
        .expect("boxed slice length 16")
}

impl<'a> MoveAnim<'a> {
    /// Own a preview script database without leaking it into a static table.
    #[inline(never)]
    pub fn from_owned(db:std::sync::Arc<MoveAnimsDb>,move_name:&str,attacker:bool,target:bool,turn:u32)->Option<Self>{
        Self::from_owned_boxed(db, move_name, attacker, target, turn).map(|b| *b)
    }
    #[inline(never)]
    pub fn from_owned_boxed(db:std::sync::Arc<MoveAnimsDb>,move_name:&str,attacker:bool,target:bool,turn:u32)->Option<Box<Self>>{
        let entry=db.script_for(move_name)?.to_vec();let label=db.move_entry_label(move_name)?.to_owned();
        let mut anim=Self::from_entry_boxed(MoveAnimsDb::shared(),&[],label,move_name,attacker,target,turn);
        anim.entry=std::borrow::Cow::Owned(entry);anim.owned_db=Some(db);Some(anim)
    }
    pub(in crate::move_anim) fn label_stream(&self,label:&str)->Option<std::borrow::Cow<'a,[AnimCmd]>>{
        match &self.owned_db {
            Some(db)=>db.label(label).map(|rows|std::borrow::Cow::Owned(rows.to_vec())),
            None=>self.db.label(label).map(std::borrow::Cow::Borrowed),
        }
    }
    #[inline(never)]
    pub fn new(
        db: &'a MoveAnimsDb,
        move_name: &str,
        attacker_is_player: bool,
        target_is_player: bool,
        turn: u32,
    ) -> Option<MoveAnim<'a>> {
        Self::new_boxed(db, move_name, attacker_is_player, target_is_player, turn).map(|b| *b)
    }

    #[inline(never)]
    pub fn new_boxed(
        db: &'a MoveAnimsDb,
        move_name: &str,
        attacker_is_player: bool,
        target_is_player: bool,
        turn: u32,
    ) -> Option<Box<MoveAnim<'a>>> {
        let entry = db.script_for(move_name)?;
        let entry_name = db.move_entry_label(move_name).unwrap_or_default().to_owned();
        Some(Self::from_entry_boxed(
            db,
            entry,
            entry_name,
            move_name,
            attacker_is_player,
            target_is_player,
            turn,
        ))
    }

    /// The same interpreter over a **label** of the general animation table
    /// (M1072): the `General_*` scripts `playanimation` names
    /// (`data/battle_anim_scripts.s:10804-10822` for the delayed-hit pair),
    /// which have no `moves` entry — `script_for` only resolves moves, the
    /// general table's ids are reached by their own label.
    ///
    /// `target_is_player` is the script's `gAnimTarget` *after* the
    /// `AnimTask_SetAnimTargetToBattlerTarget` redirect the scripts open
    /// with: the general table launches with attacker == target
    /// (`battle_gfx_sfx_util.c:230-231`, one battler for all three operands
    /// in `playanimation`, `battle_controller_player.c:2833`), and the task
    /// rewrites `gBattleAnimTarget = gBattlerTarget`
    /// (`battle_anim_utility_funcs.c:935-939`) — the caller passes the
    /// landing's own target here because the port has no such global.
    #[inline(never)]
    pub fn from_label(
        db: &'a MoveAnimsDb,
        label: &str,
        attacker_is_player: bool,
        target_is_player: bool,
        turn: u32,
    ) -> Option<MoveAnim<'a>> {
        Self::from_label_boxed(db, label, attacker_is_player, target_is_player, turn).map(|b| *b)
    }

    #[inline(never)]
    pub fn from_label_boxed(
        db: &'a MoveAnimsDb,
        label: &str,
        attacker_is_player: bool,
        target_is_player: bool,
        turn: u32,
    ) -> Option<Box<MoveAnim<'a>>> {
        let entry = db.label(label)?;
        let mut anim = Self::from_entry_boxed(
            db,
            entry,
            label.to_string(),
            label,
            attacker_is_player,
            target_is_player,
            turn,
        );
        // General/status scripts are polled by a RunTasks callback in CB2.
        anim.main_move_controller = false;
        Some(anim)
    }

    /// Native battler ids: player left, enemy left, player right, enemy right.
    /// Bind before the first callback; roles can also name a same-side target.
    pub(crate) fn bind_double_participants(&mut self, attacker: usize, target: usize, species: [String; 4]) {
        assert!(attacker < 4 && target < 4);
        self.attacker_is_player = attacker & 1 == 0;
        self.target_is_player = target & 1 == 0;
        self.double_participants = Some((attacker, target, species));
        for (anchor, (x, y)) in self.battlers.iter_mut().zip([(32,80),(200,40),(90,88),(152,32)]) {
            anchor.x = x; anchor.y = y;
        }
    }

    #[cfg(test)]
    pub(in crate::move_anim) fn bind_double_pair(&mut self, player_right: bool, enemy_right: bool) {
        let player = usize::from(player_right) * 2;
        let enemy = usize::from(enemy_right) * 2 + 1;
        let attacker = if self.attacker_is_player { player } else { enemy };
        let target = if self.target_is_player { player } else { enemy };
        self.bind_double_participants(attacker, target, std::array::from_fn(|id| self.species[id & 1].clone()));
    }

    pub(crate) fn bind_substitute_pictures(&mut self,pictures:[bool;4]) {
        self.substitute_picture=pictures.map(Some);self.drawn_substitute_picture=self.substitute_picture;
    }
    fn palette_output(&self, mut c: dotzuki_engine::render::Rgba, bank: usize) -> dotzuki_engine::render::Rgba {
        if self.drawn_inverted_palettes & (1 << bank) != 0 {
            c.r = !c.r;
            c.g = !c.g;
            c.b = !c.b;
        }
        c
    }

    /// OBJ palette entries 1..15 are tinted; index 0 stays transparent.
    pub(crate) fn mon_palette_pixel(&self, color: dotzuki_engine::render::Rgba, id: usize) -> dotzuki_engine::render::Rgba {
        let color = match self.drawn_mon_fade_source {
            Some((slot, amount, target)) if id == slot => crate::fade::blend_rgb_target(color, target, amount),
            _ => color,
        };
        let c = if let Some((amount, target)) = self.drawn_mon_palette_blend[id] {
            crate::fade::blend_rgb_target(color, target, amount)
        } else if self.drawn_gray[id] {
            let c = ((color.r >> 3) + (color.g >> 3) + (color.b >> 3)) / 3;
            let c = c << 3 | c >> 2;
            dotzuki_engine::render::Rgba::rgb(c, c, c)
        } else { color };
        self.palette_output(c, 16 + id)
    }
    pub(crate) fn drawn_role_play(&self) -> Option<&RolePlaySilhouette> { self.drawn_role_play.as_ref() }
    pub(crate) fn drawn_picture_matrix(&self,id:usize)->Option<(i32,i32,i32,i32)> {self.drawn_picture_matrix[id]}
    pub(crate) fn drawn_picture_alpha(&self, id: usize) -> u8 {
        if self.drawn_obj_blend[id] {
            self.blend_eva.unwrap_or(16)
        } else {
            self.drawn_picture_alpha[id]
        }
    }
    pub(crate) fn drawn_picture_blend(&self, id: usize) -> (u8, u8) {
        let eva = self.drawn_picture_alpha(id).min(16);
        let evb = if self.drawn_obj_blend[id] {
            self.blend_evb.unwrap_or(16 - eva).min(16)
        } else {
            16 - eva
        };
        (eva, evb)
    }
    pub(crate) fn drawn_substitute_picture(&self,id:usize)->Option<bool> {self.drawn_substitute_picture[id]}

    pub(crate) fn battler_hidden(&self, id: usize) -> bool { self.drawn_hidden[id] || self.drawn_mon_bg_hidden[id] }
    pub(crate) fn drawn_mon_bg_copies(&self) -> impl Iterator<Item=&MonBgCopy> {
        self.drawn_mon_bg_copies.iter().flatten()
    }
    pub(crate) fn mon_bg_pixel(&self,color:dotzuki_engine::render::Rgba,copy:&MonBgCopy)->dotzuki_engine::render::Rgba {
        // This is one shared faded BG bank: the last writer wins, including
        // a copy callback that restores the source's unblended colours.
        if copy.follow && self.drawn_gray[copy.id] {
            return self.mon_palette_pixel(color, copy.id);
        }
        let value=self.drawn_bg_palette_blend[copy.bank];
        let c = value.map_or(color,|(a,c)|crate::fade::blend_rgb_target(color,c,a));
        if copy.follow { self.palette_output(c, 16 + copy.id) } else { c }
    }
    pub(crate) fn tag_palette_pixel(&self, tag: i32, color: dotzuki_engine::render::Rgba) -> dotzuki_engine::render::Rgba {
        if tag == 10206 && self.entry_name == "Move_PERISH_SONG" && self.gray[self.attacker_slot()] {
            // The note palette is rewritten in the same DMA as the BG.
            let value = ((color.r >> 3) + (color.g >> 3) + (color.b >> 3)) / 3;
            let value = value << 3 | value >> 2;
            return dotzuki_engine::render::Rgba::rgb(value, value, value);
        }
        if matches!(tag, 10194 | 10195) {
            if let Some((amount, target)) = self.drawn_mon_palette_blend[self.attacker_slot()] {
                return crate::fade::blend_rgb_target(color, target, amount);
            }
        }
        // Both leaf sheets receive the same pulse while the cycle runs.
        let tag = if tag == 10160 && self.entry_name == "Move_MAGICAL_LEAF" { 10063 } else { tag };
        self.tag_palette.pixel(tag, color)
    }
    pub(in crate::move_anim) fn flush_initial_fade(&mut self) -> bool {
        let pending=self.palette_fade.as_mut().and_then(|f|f.pending_initial.take().map(|pass|(*f,pass)));
        if let Some((fade,pass))=pending {
            // The ring following Refresh's two grants starts its immediate
            // palette DMA in visible scanline 3 on BPRE. The normal VBlank
            // upload on the next frame covers all lines.
            if (self.entry_name == "Move_REFRESH" ||
                (self.entry_name == "Move_AROMATHERAPY" && fade.mask & (1 << BG_ANIM_PAL_1) != 0))
                && self.double_participants.is_none()
                && pass.0 == crate::fade::FadeBank::Bg && fade.mask & 2 != 0 {
                self.field_fade_first_line = 3;
            }
            // The repeat of Hyper Voice starts during the second cry's
            // mixer work. Its palette transfer reaches the field at line 10.
            if self.entry_name == "HyperVoiceEffect" && self.double_participants.is_none()
                && self.cry_log.iter().any(|cue| cue.mode == firered_data::cries::CryMode::EchoEnd)
                && pass.0 == crate::fade::FadeBank::Bg && fade.mask & 2 != 0 {
                self.field_fade_first_line = 10;
            }
            apply_fade_pass(fade,pass,&mut self.tag_palette,&mut self.mon_palette_blend,&mut self.bg_palette_blend,&self.raw_bg_base,&mut self.raw_bg_faded);
            self.tag_palette.publish();
            // BeginNormalPaletteFade copies the entire faded palette,
            // including a grayscale change made earlier in this callback.
            self.drawn_gray = self.gray;
            self.drawn_mon_palette_blend = self.mon_palette_blend;
            *self.drawn_bg_palette_blend=*self.bg_palette_blend;
            if self.main_move_controller && !self.native_frame_open {
                // In the combined tick, CB2 has already cycled the background.
                // A CB1 command can only publish its own changes over the
                // pre-CB2 snapshot, not that later palette rotation.
                if pass.0 == crate::fade::FadeBank::Bg {
                    for bank in 0..16 {
                        // A zero-level initial pass on the frame where
                        // Psycho Boost cycles both copies still reads CB1's
                        // palette. The rotation reaches the following upload.
                        let cycled = bank == 2 && pass.1 == 0 && self.visual_tasks.iter().any(|t|
                            matches!(t.machine, TaskMachine::PsychicPalette { counter: 0, rotate_base: true }));
                        if fade.mask & (1 << bank) != 0 && !cycled {
                            self.drawn_raw_bg[bank] = self.raw_bg_faded[bank];
                        }
                    }
                }
            } else {
                *self.drawn_raw_bg = *self.raw_bg_faded;
            }
            return true;
        }
        false
    }
    pub(in crate::move_anim) fn flush_command_fade(&mut self) {
        let before = self.drawn_mon_palette_blend;
        let initial = self.palette_fade.and_then(|fade| fade.pending_initial.map(|pass| (pass.0, fade.mask)));
        if self.flush_initial_fade() && !self.native_frame_open {
            if self.main_move_controller {
                // In the combined tick, the shadow of CB1's transfer was
                // captured before RunTasks. A simultaneous BattlePal write
                // is due at the next VBlank, outside the initial fade mask.
                for (id, value) in before.into_iter().enumerate() {
                    if !initial.is_some_and(|(bank, mask)| bank == crate::fade::FadeBank::Obj && mask & (1 << (16 + id)) != 0) {
                        self.drawn_mon_palette_blend[id] = value;
                    }
                }
            }
            // CB1 creates the fade before CB2's UpdatePaletteFade on the same
            // frame. The script stream is normalized after callbacks here,
            // like the shake factories: account for that birth-frame pass.
            let update=self.palette_fade.as_mut().and_then(|f|f.walk.tick().map(|pass|(*f,pass)));
            if let Some((fade,pass))=update {apply_fade_pass(fade,pass,&mut self.tag_palette,&mut self.mon_palette_blend,&mut self.bg_palette_blend,&self.raw_bg_base,&mut self.raw_bg_faded);}
        }
    }
    pub(crate) fn drawn_minimize(&self)->Option<&MinimizeAnimation> {self.drawn_minimize.as_ref()}
    pub(crate) fn drawn_battler_matrix(&self,id:usize)->i32 {self.drawn_minimize.as_ref().filter(|m|m.actor==id).map_or(256,|m|m.matrix)}
    pub(crate) fn bind_field(&mut self, terrain: u8, weather: u8) {
        self.battle_terrain = i32::from(terrain);
        // GetWeather returns the script branch number. Sun and rain
        // are reversed relative to the battle's weather representation.
        self.anim_weather = match weather {
            2 => 1,
            1 => 2,
            3 | 4 => i32::from(weather),
            _ => 0,
        };
    }

    /// Curse uses the two-turn selector for the user's current Ghost typing.
    /// Use the battle snapshot so type-changing effects are respected.
    pub(crate) fn bind_user_types(&mut self, types: &[u8]) {
        if self.entry_name == "Move_CURSE" {
            let ghost = firered_data::Pokedex::shared().type_id("TYPE_GHOST");
            self.turn = u32::from(!types.iter().any(|&ty| Some(ty) == ghost));
        }
    }

    pub(crate) fn bind_battle_animation_arg(&mut self,arg:u16) {self.battle_animation_arg=arg;}
    pub(crate) fn bind_battler_visibility(&mut self,visible:[bool;4]) {self.battler_visible=visible;}
    pub(in crate::move_anim) fn visible_anim_battler(&self, id: usize) -> bool {
        (id < 2 || self.double_participants.is_some()) && self.battler_visible[id] && !self.hidden[id]
    }
    pub(in crate::move_anim) fn selected_palette_mask(&self, selector: i32) -> u32 {
        let attacker = self.battler_slot_of(ANIM_ATTACKER);
        let target = self.battler_slot_of(ANIM_TARGET);
        let mut mask = unpack_selected_palettes(selector, attacker as u8, target as u8);
        for (bit, id) in [(F_PAL_ATK_PARTNER, attacker ^ 2), (F_PAL_DEF_PARTNER, target ^ 2)] {
            if selector & bit != 0 && self.visible_anim_battler(id) {
                mask |= 1 << (16 + id);
            }
        }
        mask
    }
    pub(crate) fn drawn_stat_change(&self)->Option<&StatChangeMask> {self.drawn_stat_change.as_ref()}
    pub(crate) fn surf_wave(&self) -> Option<SurfWave> { self.drawn_surf }

    pub(crate) fn resetting_falling_lines(&self) -> Option<(usize, (i32, i32), &str, u8)> {
        let mask = self.drawn_metal.filter(|m| m.falling && m.age == 64)?;
        let VideoWork::ClearWindow { resume } = self.video_work? else { return None };
        (resume == self.frame + 2).then(|| (mask.actor, mask.origin,
            self.species_at(mask.actor), self.picture_form(mask.actor) as u8))
    }

    pub(crate) fn resetting_cure_window(&self) -> Option<CureBubbles> {
        self.drawn_cure.filter(|m| !m.party && m.age == 90 && self.cure.is_none())
    }

    pub(crate) fn picture_window(&self) -> Option<PictureWindow> {
        self.drawn_metal.filter(|metal| metal.age < 64).map(PictureWindow::Metal)
            .or_else(|| self.drawn_cure.filter(|m| m.alpha() != 0).map(PictureWindow::Cure))
            .or_else(|| self.drawn_stat_change.filter(|m| m.enabled).map(PictureWindow::Stats))
    }
    pub(crate) fn stat_mask_color(&self,mask:&StatChangeMask,x:i32,y:i32)->Option<dotzuki_engine::render::Rgba> {
        let index=firered_data::battle_bg::stat_change_mask_index(mask.down,(x+mask.scroll[0] as i32).rem_euclid(256) as usize,(y+mask.scroll[1] as i32).rem_euclid(256) as usize);
        if index==0 {return None;}
        let palette=self.drawn_raw_bg[8].unwrap_or_else(||firered_data::battle_bg::stat_change_mask_palette(mask.stat));let c=palette[index as usize];
        let ch=|shift:u32|{let v=((c>>shift)&31u16) as u8;(v<<3)|(v>>2)};
        Some(dotzuki_engine::render::Rgba::rgb(ch(0),ch(5),ch(10)))
    }
    pub(crate) fn drawn_bg_scroll_state(&self)->([i16;2],bool) {(self.drawn_bg_scroll,self.drawn_bg_small_screen)}
    pub(crate) fn effect_background_pixel(&self,image:&firered_data::battle_bg::MoveAnimBg,x:usize,y:usize)->Option<dotzuki_engine::render::Rgba> {
        let offset=y*image.width+x;
        let (index,bank)=if self.drawn_bg_small_screen && image.has_screen() {
            let sx=(x as i32+self.drawn_bg_scroll[0] as i32).rem_euclid(256) as usize;
            let sy=(y as i32+self.drawn_bg_scroll[1] as i32).rem_euclid(256) as usize;
            let pixel=image.screen_pixel(sx, sy);((pixel&15) as usize,pixel>>4)
        } else {(image.index_at(x, y) as usize,image.palette_bank)};
        if index==0 {return None;}
        // Native sliding scripts only expose bank 2: the other bank cells
        // are padding below the horizontal-only backgrounds' playfield.
        if bank!=image.palette_bank {return None;}
        if let Some(palette)=self.drawn_raw_bg[image.palette_bank as usize] {
            let color=palette[index];let channel=|shift:u32|{let c=((color>>shift)&31u16) as u8;(c<<3)|(c>>2)};
            Some(dotzuki_engine::render::Rgba::rgb(channel(0),channel(5),channel(10)))
        } else {
            let p=offset*4;Some(self.bg_palette_pixel(dotzuki_engine::render::Rgba::rgb(image.pixels[p],image.pixels[p+1],image.pixels[p+2]),image.palette_bank))
        }
    }
    pub(crate) fn bg_palette_pixel(&self,color:dotzuki_engine::render::Rgba,bank:u8)->dotzuki_engine::render::Rgba {
        self.drawn_bg_palette_blend[bank as usize].map_or(color,|(a,c)|crate::fade::blend_rgb_target(color,c,a))
    }
    pub(in crate::move_anim) fn load_background(&mut self,id:Option<u8>) {
        self.bg=id;
        // LoadCompressedPalette writes both buffers; LoadDefaultBg reloads
        // the normal field banks instead of inheriting an earlier blend.
        if let Some(id)=id {
            self.bg_palette_blend[2]=None;
            let palette=firered_data::battle_bg::move_anim_bg_palette(id);
            self.raw_bg_base[2]=palette;self.raw_bg_faded[2]=palette;
        } else {for bank in 1..=3 {self.bg_palette_blend[bank]=None;self.raw_bg_base[bank]=None;self.raw_bg_faded[bank]=None;}}
    }
    pub(crate) fn field_palette_pixel(&self,color:dotzuki_engine::render::Rgba)->dotzuki_engine::render::Rgba {
        let c = self.drawn_bg_palette_blend[1].map_or(color,|(a,c)|crate::fade::blend_rgb_target(color,c,a));
        self.palette_output(c, 1)
    }
    pub(in crate::move_anim) fn install_mon_bg(&mut self,role:i32,follow:bool) {
        let attacker=role==0||role==2;
        let primary=self.battler_slot_of(if attacker {0}else{1});
        for (slot,id) in [primary,primary^2].into_iter().enumerate() {
            if (self.double_participants.is_none() && id>=2) || self.hidden[id] {continue;}
            let (coords,_)=firered_data::battle_bg::mon_coords(self.species_at(id));
            let y=self.battlers[id].y+if id&1==0 {coords.back_y as i32}else{coords.front_y as i32};
            let bank=if id==1||id==2 {8}else{9};
            self.next_task_serial+=1;
            self.mon_bg_copies[slot]=Some(MonBgCopy {id,bank,priority:2,fade_with_actor:false,
                x:self.battlers[id].x,y,
                offset:[self.battlers[id].x2+self.shakes[id][0],self.battlers[id].y2+self.shakes[id][1]],
                follow,palette:None,task_serial:self.next_task_serial});
            // MoveBattlerSpriteToBG loads the unfaded OBJ palette initially.
            self.bg_palette_blend[bank]=None;
            self.mon_bg_hidden[id]=true;
            self.mon_bg_task[slot]=follow;
        }
    }



    pub(crate) fn drawn_battler_offset(&self, id: usize) -> (i32, i32) {
        self.drawn_battler_offsets.get(id).zip(self.drawn_shakes.get(id))
            .map_or((0, 0), |(offset, shake)| (offset[0] + shake[0], offset[1] + shake[1]))
    }

    pub(crate) fn set_table_arguments(&mut self, args: &[i32]) {
        self.args.fill(0);
        for (slot,value) in self.args.iter_mut().zip(args) {*slot=*value;}
    }

    /// Shared body of `new`/`from_label`; `seed_src` is what the RNG seed
    /// hashes (the move's name, or the label for a table animation).
    #[inline(never)]
    pub(in crate::move_anim) fn from_entry_boxed(
        db: &'a MoveAnimsDb,
        entry: &'a [AnimCmd],
        entry_name: String,
        seed_src: &str,
        attacker_is_player: bool,
        target_is_player: bool,
        turn: u32,
    ) -> Box<MoveAnim<'a>> {
        Box::new(MoveAnim {
            trainer_ball: None,
            safari: None,
            db,
            entry: std::borrow::Cow::Borrowed(entry),
            owned_db: None,
            preview_icons:None,
            preview_sprites: None,
            entry_name,
            pc: 0,
            stack: Vec::new(),
            wait: 0,
            callback: Callback::Run,
            active: true,
            args: [0; 16],
            turn,
            rng: {
                // A fixed seed mixed with the animation's own name (the move,
                // or the general table's label): deterministic (scenes replay
                // identically) and different per script.
                let mut seed = 0x9E37_79B9u32 ^ turn.wrapping_mul(2_654_435_761);
                for b in seed_src.bytes() {
                    seed = seed.wrapping_mul(31).wrapping_add(b as u32);
                }
                seed
            },
            rng_calls: 0,
            attacker_is_player,
            target_is_player,
            cur_tag: 0,
            palette_fade: None,
            hw_fade: None,
            spotlight_window: false,
            drawn_offsets: (0, 0, 0, 0),
            shakes: [[0, 0]; 4],
            drawn_shakes: [[0, 0]; 4],
            drawn_double_team: None,
            inverted_palettes: 0,
            drawn_inverted_palettes: 0,
            field_fade_first_line: 0,
            drawn_battler_offsets: [[0, 0]; 4],
            uploaded_shake_bg3: None,
            uploaded_shake_bg3_y: None,
            queued_visibility: [None; 4],
            sprite_palette_rotation: 0,
            tag_palette: TagPalette::default(),
            queued_shake_oam_x: [None; 4],
            queued_shake_oam_y: [None; 4],
            queued_task_oam: [None; 4],
            queued_rot_oam: [None; 4],
            scaling_oam: [None; 4],
            drawn_obj_blend: [false; 4],
            drawn_attract_alpha: 0,
            clear_mon_bg_runs: CLEAR_MON_BG_RUNS,
            scanline_dx: None,
            drawn_scanline_dx: None,
            substitute_picture:[None;4],drawn_substitute_picture:[None;4],picture_alpha:[16;4],drawn_picture_alpha:[16;4],picture_matrix:[None;4],drawn_picture_matrix:[None;4],
            mon_unfaded: None, mon_fade_source: None, drawn_mon_fade_source: None,
            mon_palette_blend: [None; 4], drawn_mon_palette_blend: [None; 4],
            role_play: None, drawn_role_play: None,
            buffered_silhouette: None,
            bg_palette_blend: alloc_none_array_16(), drawn_bg_palette_blend: alloc_none_array_16(),
            mon_bg_copies: [None,None], drawn_mon_bg_copies: [None,None],
            mon_bg_hidden: [false;4], drawn_mon_bg_hidden: [false;4],
            next_task_serial: 0, current_task_priority: 0,
            minimize:None,drawn_minimize:None,
            buffered_minimize: None,
            buffered_traces: Vec::new(),
            drawn_traces: Vec::new(),
            battle_animation_arg:0,battler_visible:[true;4],stat_change:None,drawn_stat_change:None,
            metal: None, drawn_metal: None, cure: None, drawn_cure: None, surf: None, drawn_surf: None, gray: [false; 4], drawn_gray: [false; 4], video_work: None,
            form_change:None,drawn_form_change:None,
            picture_forms: [firered_data::castform::Form::Normal; 4],
            bg_scroll:[0;2],drawn_bg_scroll:[0;2],bg_small_screen:false,drawn_bg_small_screen:false,
            raw_bg_base:alloc_none_array_16(),raw_bg_faded:alloc_none_array_16(),drawn_raw_bg:alloc_none_array_16(),
            sprite_rot: [None; 4],
            drawn_rotation: [None; 4],
            species: [String::new(), String::new()],
            double_participants: None,
            move_power: firered_data::Pokedex::shared()
                .move_(seed_src)
                .map_or(0, |m| m.power),
            friendship: [0; 4],
            fury_cutter_count: 0,
            move_damage: 0,
            battle_terrain: 0,
            rollout_counter: 1,
            anim_weather: 0,
            water_spout_power: 3,
            custom_pan: 0,
            bg_fade: None,
            frame: 0,
            sfx_log: Vec::new(),
            cry_log: Vec::new(),
            pending_cries: Vec::new(),
            fx_log: Vec::new(),
            blend_eva: None,
            blend_evb: None,
            hidden: [false; 4],
            drawn_hidden: [false; 4],
            battlers: [
                BattlerAnchor {
                    x: firered_data::battle_bg::PLAYER_LEFT_CENTER.0,
                    y: firered_data::battle_bg::PLAYER_LEFT_CENTER.1,
                    ..Default::default()
                },
                BattlerAnchor {
                    x: firered_data::battle_bg::OPPONENT_LEFT_CENTER.0,
                    y: firered_data::battle_bg::OPPONENT_LEFT_CENTER.1,
                    ..Default::default()
                },
                BattlerAnchor { x: 48, y: 40, ..Default::default() },
                BattlerAnchor { x: 112, y: 80, ..Default::default() },
            ],
            bg: None,
            awaited: 0,
            sprites: Vec::new(),
            displayed_projectiles: Vec::new(),
            sprite_order: Vec::new(),
            previous_live_slots: 0,
            visual_tasks: Vec::new(),
            sound_tasks: Vec::new(), pan_writes: Vec::new(), sound_paused_through: 0,
            deferred_deaths: GateCounters::default(),
            shake_cb2_steps: Default::default(),
            native_frame_open: false,
            affine_batch_hold: None,
            resume_sprite_batch: false,
            buffered_blend: None,
            main_move_controller: true,
            se_until: [0, 0],
            se_restarted: [None; 2],
            se_wait: 0,
            mon_bg_task: [false, false],
            clear_mon_bg: None,
            spawn_log: Vec::new(),
            zero_all_defaults: false,
            zeroed: Vec::new(),
            last_sprite_default: false,
            last_sprite_variant: 0,
            last_sprite_flip: (false, false),
            last_task_default: false,
        })
    }

    #[cfg(test)]
    #[inline(never)]
    pub(in crate::move_anim) fn from_entry(
        db: &'a MoveAnimsDb,
        entry: &'a [AnimCmd],
        entry_name: String,
        seed_src: &str,
        attacker_is_player: bool,
        target_is_player: bool,
        turn: u32,
    ) -> MoveAnim<'a> {
        *Self::from_entry_boxed(
            db,
            entry,
            entry_name,
            seed_src,
            attacker_is_player,
            target_is_player,
            turn,
        )
    }

    pub fn is_done(&self) -> bool {
        !self.active
    }

    /// Ordinary PlayerHandleBallThrowAnim's BALL_TRAINER_BLOCK context.
    /// Bind before launching the real Special_BallThrow command stream.
    pub(crate) fn bind_single_trainer_slots(&mut self) {
        // After the two party summaries vanish, the first three free slots
        // (3, 4, 5) precede the 14 recycled slots (7, 9..=21) in reverse
        // order. CreateSprite still allocates the lowest free slot first.
        // This decides equal-Y ties between powder grains and rock fragments.
        self.sprite_order = (0..3).chain((3..17).rev()).collect();
    }

    pub(crate) fn bind_trainer_ball(&mut self, kind: crate::ball_anim::BallKind) {
        assert_eq!(self.frame, 0, "ball context precedes the animation callback");
        self.trainer_ball = Some(Box::new(ball_throw::State::new(kind)));
    }
    pub(crate) fn trainer_ball_doing(&self) -> bool {
        self.trainer_ball.as_ref().is_some_and(|b| b.doing)
    }
    pub(crate) fn drawn_trainer_ball(&self) -> Option<(crate::ball_anim::BallKind, i32, i32)> {
        self.trainer_ball.as_ref().and_then(|b| b.drawn.map(|(x,y)| (b.kind,x,y)))
    }
    pub(crate) fn trainer_ball_projection(&self) -> Option<serde_json::Value> {
        self.trainer_ball.as_deref().map(ball_throw::State::projection)
    }

    /// General Safari scripts receive the controller's actual battler roles;
    /// the DecideAnimSides task changes them on the command that owns it.
    pub(crate) fn bind_safari(&mut self, reaction: u8) {
        assert_eq!(self.frame, 0, "Safari context precedes the animation callback");
        self.safari = Some(Box::new(safari::State::new(reaction)));
    }
    pub(crate) fn safari_animation_projection(&self) -> Option<serde_json::Value> {
        self.safari.as_deref().map(safari::State::projection)
    }
    pub(crate) fn drawn_safari_player_pose(&self) -> Option<(usize, i32)> {
        self.safari.as_ref().map(|state| state.drawn_player)
    }

    /// Whether the enemy side is the animation's attacker (single battles).
    pub fn enemy_is_attacker(&self) -> bool {
        !self.attacker_is_player
    }

    /// Whether ANIM_ATTACKER (as opposed to ANIM_TARGET) is the player's side —
    /// what a `cry_log` cue's `side` resolves against.
    /// Configure all four physical anchors before the first interpreter tick.
    pub fn set_doubles(&mut self, attacker:usize, target:usize, species:[String;4]) {
        self.configure_doubles(attacker,target,species).expect("valid doubles participants before playback");
    }

    pub fn battler_draw_state(&self,id:usize)->(i32,i32,bool,Option<i32>) {
        let (x,y)=self.drawn_battler_offset(id);
        (x,y,self.battler_hidden(id),self.drawn_battler_rotation(id))
    }

    pub fn attacker_is_player(&self) -> bool {
        self.attacker_is_player
    }

    /// The battle terrain's horizontal scroll (`gBattle_BG3_X`) as the running
    /// `AnimTask_HorizontalShake` left it: nonzero while the terrain half of
    /// Earthquake/Fissure/Magnitude's shake is in its write states, and back to
    /// the value the init captured at the end (M877).  The port's terrain
    /// assets carry the margin a scroll needs (M881), so this is the number of
    /// pixels the field is shifted by — on the frame it is written: the ROM's
    /// own frames show this half leading the battlers' `x2` by one (see
    /// [`MoveAnim::drawn_mon_sprite_offsets`] for that lag).
    ///
    /// `AnimTask_ShakeBattleTerrain` writes the same global (`±xOffset`), so
    /// whichever of the two tasks is on the list last is what the field
    /// scrolls by — the ROM's single global, one writer at a time.
    pub fn terrain_x(&self) -> i32 {
        self.uploaded_shake_bg3.unwrap_or_else(|| self.cpu_terrain_x())
    }

    pub(crate) fn cpu_terrain_x(&self) -> i32 {
        let mut x = 0;
        for t in &self.visual_tasks {
            match &t.machine {
                TaskMachine::HorizontalShake(shake) => {
                    if shake.kind == HShakeKind::Terrain {
                        x = shake.bg3_x;
                    }
                }
                TaskMachine::ShakeBattleTerrain(shake) => x = shake.bg3_x,
                _ => {}
            }
        }
        x
    }

    /// The battle terrain's vertical scroll (`gBattle_BG3_Y`) as
    /// `AnimTask_ShakeBattleTerrain` left it — ROCK_TOMB, BLAST_BURN and
    /// HYPER_VOICE's half of the shake, `-yOffset` on its write frames and 0
    /// once the task dies (M1027 pinned the numbers; M1034 renders them: the
    /// terrain assets carry `BATTLE_VMARGIN` rows of the map above and below
    /// the view, so `battle.rs`'s field blit shows the shifted window).  Like
    /// [`MoveAnim::terrain_x`] this reads the VBlank upload.
    pub fn terrain_y(&self) -> i32 {
        if let Some(y) = self.uploaded_shake_bg3_y { return y; }
        self.cpu_terrain_y()
    }

    pub(crate) fn cpu_terrain_y(&self) -> i32 {
        let mut y = 0;
        for t in &self.visual_tasks {
            if let TaskMachine::ShakeBattleTerrain(shake) = &t.machine {
                y = shake.bg3_y;
            }
        }
        y
    }

    /// The rotation each battler sprite's own matrix holds as the *tasks* last
    /// handed it to `SetSpriteRotScale` — `(enemy, player)`, like
    /// [`MoveAnim::mon_sprite_offsets`]; `None` on a side no `RotateMon*` task
    /// has written (or one whose sprite the task could not find).  The ROM unit
    /// is 1/65536 of a turn (the hardware only ever reads the high byte).
    /// This is the tasks' own write, one frame *ahead* of the screen; a probe
    /// comparing against the ROM's `gSprites`/`gOamMatrices` reads it, and the
    /// renderer reads [`MoveAnim::drawn_mon_rotation`] instead.
    pub fn mon_rotation(&self) -> (Option<i32>, Option<i32>) {
        (self.sprite_rot[1], self.sprite_rot[0])
    }

    /// The same rotation **as the screen shows it**: the write of the frame
    /// before, exactly like [`MoveAnim::drawn_mon_sprite_offsets`] and
    /// [`MoveAnim::mon_shake`] carry the `x2`/`y2` half.  `SetSpriteRotScale`
    /// leaves the matrix in the OAM's own matrix area, and the display samples
    /// through it a frame later — the port's `battle.rs` draws the battler
    /// picture with this value, so a scene that pins the tilt pins the lag
    /// with it too.
    pub fn drawn_mon_rotation(&self) -> (Option<i32>, Option<i32>) {
        (self.drawn_rotation[1], self.drawn_rotation[0])
    }

    /// Current ShakeMon offsets: (enemy_dx, enemy_dy, player_dx, player_dy)
    /// for the frames where a mirror polarity is active.
    /// The live BLDALPHA EVA coefficient while a `setalpha` blend is in force.
    pub fn alpha_blend(&self) -> Option<(u8, u8)> {
        self.blend_eva.map(|eva| (eva, self.blend_evb.unwrap_or(16 - eva)))
    }

    /// OAM window shapes for Encore and Flatter. The cone's scale is
    /// uploaded independently from its horizontal sway.
    pub(crate) fn light_windows(&self) -> impl Iterator<Item = (i32, i32, i32, i32, bool)> + '_ {
        self.displayed_sprites().filter_map(|s| {
            let role = s.anchor_override.unwrap_or(s.side);
            let x = self.anchor(role).coord_x() + i32::from(s.x);
            let y = self.pic_offset_y_side(role) + i32::from(s.y);
            match s.machine {
                SpriteMachine::Spotlight { tick, hold, sway, .. } => {
                    if tick == hold + 43 { return None; }
                    let phase = (tick - 1).max(0);
                    let drift = if sway { match phase {
                        22..=42 => phase - 21,
                        43..=83 => 63 - phase,
                        84..=104 => phase - 103,
                        _ => 0,
                    }} else { 0 };
                    let width = tick.clamp(1, 20) - (tick - hold - 22).clamp(0, 19);
                    Some((x + (drift * 117 >> 8), y, 4096 / width, 170, false))
                }
                SpriteMachine::Hands { clap: true, .. } if s.template == "gClappingHand2SpriteTemplate" => {
                    Some((x + Self::offset(s).0, y, 256, 256, s.flip.0))
                }
                _ => None,
            }
        })
    }

    pub(crate) fn drawn_sprite_blend(&self) -> Option<(u8, u8)> {
        for s in &self.displayed_projectiles {
            if let SpriteMachine::Protect { tick, hold, .. } = s.machine {
                let alpha = (((tick + 2) / 2).min(10) - ((tick + 2 - hold).max(0) / 2)).max(0) as u8;
                return Some((alpha, 16 - alpha));
            }
        }
        for sp in &self.displayed_projectiles {
            match sp.machine {
                SpriteMachine::CurseNail { tick, .. } => {
                    let fade = ((tick - 183) / 3).clamp(0, 16) as u8;
                    return Some((16 - fade, fade));
                }
                SpriteMachine::CurseGhost { tick, .. } => {
                    let fade = (tick - 28).clamp(0, 11) as u8;
                    return Some((11 - fade, 5 + fade));
                }
                SpriteMachine::MeanLookEye { tick } => {
                    if tick <= 70 {
                        let alpha = (15 - (tick % 22 - 11).abs()) as u8;
                        return Some((alpha, 16 - alpha));
                    }
                    if tick >= 106 {
                        // The first restoration of the field palette delays
                        // the concurrent eye blend register by one VBlank.
                        let level = ((tick - 107 - i32::from(tick == 122)) / 3).clamp(0, 16) as u8;
                        return Some((16 - level, level));
                    }
                    return None;
                }
                SpriteMachine::PsychoBoost { rise, .. } => {
                    let a = 8 - (rise / 3).min(8);
                    return Some((a, 16 - a));
                }
                SpriteMachine::DestinyShadow { tick, .. } => {
                    // The blend write can beat the next OAM upload when the
                    // OBJ crosses the target. Keep the two latches separate.
                    let early = matches!(tick, 39 | 47 | 49 | 57 | 59 | 67 | 69 | 73 | 75 | 79 | 81);
                    let k = ((tick + i32::from(early)) / 2).min(48) as u8;
                    return Some(if k <= 24 { ((k + 1) / 2, 16 - k / 2) }
                        else { (12 - (k - 23) / 2, 4 + (k - 24) / 2) });
                }
                SpriteMachine::Moonlight { tick, sparkle: false, .. } => {
                    let k = ((tick + 1) / 2).min(32) as u8;
                    return Some(((k + 1) / 2, 16 - k / 2));
                }
                SpriteMachine::MilkBottle { tick } => {
                    let up = tick.clamp(1, 31);
                    let down = (tick - 69).clamp(0, 32);
                    let a = 1 + up / 2 - down / 2;
                    let b = 15 - (up - 1) / 2 + (down + 1) / 2;
                    return Some((a as u8, b as u8));
                }
                SpriteMachine::SoftBoiled { tick, upper: true, .. } if tick >= 137 => {
                    let b = ((tick - 135) / 3).min(16) as u8;
                    return Some((16 - b, b));
                }
                _ => {}
            }
        }
        if let Some(halo) = self.displayed_projectiles.iter().find(|s| s.template == "gWhiteHaloSpriteTemplate") {
            let a = 7u32.saturating_sub(halo.age.saturating_sub(90)) as u8;
            return Some((a, 16 - a));
        }
        if let Some(web) = self.displayed_projectiles.iter().find(|s| s.template == "gSpiderWebSpriteTemplate") {
            // Hold the web opaque for 20 callbacks, then transfer one
            // sixteenth of its weight to the background every other tick.
            let b = (web.age.saturating_sub(18) / 2).min(16) as u8;
            return Some((16 - b, b));
        }
        self.buffered_blend.or_else(|| self.alpha_blend())
    }

    /// The effect background currently up (gBattleAnimBackgroundTable index),
    /// and the hardware fade's 0..16 progress — the field darkens to black by
    /// `out_done`, the new background takes over, and light returns by
    /// `in_done` (Task_FadeToBg).
    pub fn bg_state(&self) -> (Option<u8>, u32) {
        let level = match &self.bg_fade {
            None => 0,
            Some(f) => {
                // The hardware fade written before Task_ClearMonBg still
                // reaches VBlank while the next script callback is held.
                let age = self.frame.saturating_sub(f.start) + u32::from(self.clear_bg_stalled());
                match age {
                    0..=1 => 0,
                    2..=16 => age - 1,
                    // The upload can hold full black through another VBlank.
                    // The fade-in starts relative to completion of that load.
                    _ => {
                        // Restoring the wild field in Teleport costs a
                        // VBlank during the black interval (BPRE frame 75).
                        let held = u32::from(f.target.is_none() && self.stack.first()
                            .is_some_and(|(caller, _)| caller == "Move_TELEPORT"));
                        (f.in_done + held).saturating_sub(self.frame + 2)
                    }
                }
            }
        };
        (self.bg, level.min(16))
    }

    pub fn attract_bg_alpha(&self) -> u8 {
        self.drawn_attract_alpha
    }

    /// Fake Out closes the terrain window by 13 pixels per side. The
    /// battlers, health boxes and text are outside this window's mask.
    pub(crate) fn fake_out_inset(&self) -> i32 {
        self.visual_tasks.iter().find_map(|task| {
            if let TaskMachine::Extra(extra) = &task.machine {
                if let extra_tasks::ExtraTask::FakeOut { tick } = **extra {
                    return Some((13 * i32::from(tick.saturating_sub(1))).min(120));
                }
            }
            None
        }).unwrap_or(0)
    }

    /// WIN0 opens outward from the target's side. The field palette takes
    /// over once the whole playfield has been darkened.
    pub(crate) fn curse_window(&self) -> Option<[u32; 4]> {
        self.visual_tasks.iter().find_map(|task| {
            let TaskMachine::Extra(extra) = &task.machine else { return None };
            let extra_tasks::ExtraTask::CurseBlackBg { step } = **extra else { return None };
            if !(3..=16).contains(&step) { return None; }
            let (x, y) = if self.attacker_is_player { (200, 40) } else { (40, 72) };
            let age = u32::from(step) - 2;
            Some([x * (16 - age) / 16, y * (16 - age) / 16,
                  x + (240 - x) * age / 16, y + (112 - y) * age / 16])
        })
    }

    pub(crate) fn morning_sun(&self) -> Option<(i32, u32)> {
        self.visual_tasks.iter().find_map(|task| {
            let TaskMachine::Extra(extra) = &task.machine else { return None };
            let extra_tasks::ExtraTask::MorningSun { beam, uploaded, alpha, .. } = **extra else { return None };
            if uploaded == 0 { return None; }
            let x = if self.attacker_is_player { -10 } else { -135 };
            let index = beam - u8::from(alpha == 0);
            Some((x + [0, -24, 24, -4][usize::from(index)], u32::from(uploaded)))
        })
    }

    pub(crate) fn sandstorm(&self) -> Option<extra_tasks::Sandstorm> {
        self.visual_tasks.iter().find_map(|task| {
            let TaskMachine::Extra(extra) = &task.machine else { return None };
            let extra_tasks::ExtraTask::Sandstorm(storm) = **extra else { return None };
            Some(storm)
        })
    }

    pub(crate) fn scrolling_fog(&self) -> Option<(i32, u32, u32)> {
        self.visual_tasks.iter().find_map(|task| {
            let TaskMachine::Extra(extra) = &task.machine else { return None };
            extra.fog()
        })
    }

    pub(crate) fn scary_face_alpha(&self) -> u8 {
        self.visual_tasks.iter().find_map(|task| {
            let TaskMachine::Extra(extra) = &task.machine else { return None };
            let extra_tasks::ExtraTask::ScaryFace { tick } = **extra else { return None };
            // After the two upload VBlanks, the first alpha write is
            // visible on step 3. Peak EVA is 14 and lasts 23 frames.
            // In Scary Face the tail of the fade occasionally reaches
            // VBlank before the frame boundary. Glare keeps the full delay.
            let early = self.entry_name == "Move_SCARY_FACE"
                && matches!(tick, 65 | 67 | 69 | 71 | 73 | 77);
            Some(if tick < 52 {
                (tick.saturating_sub(1) / 2).min(14)
            } else {
                79u8.saturating_sub(tick + u8::from(early)) / 2
            })
        }).unwrap_or(0)
    }

    pub(in crate::move_anim) fn live_attract_bg_alpha(&self) -> u8 {
        for t in &self.visual_tasks {
            if let TaskMachine::Extra(extra) = &t.machine {
                if let extra_tasks::ExtraTask::HeartsBackground { alpha, phase, timer } = **extra {
                    // Some fourth-tick writes fall just before the display
                    // upload while the falling hearts are being retired.
                    let early = phase == 2 && timer == 3 && matches!(alpha, 9 | 8 | 4 | 2);
                    return alpha - u8::from(early);
                }
            }
        }
        0
    }

    pub(crate) fn has_extrasensory_scanline(&self) -> bool {
        self.drawn_scanline_dx.is_some()
    }

    pub(crate) fn extrasensory_scanline_dx(&self, y: i32) -> i32 {
        self.drawn_scanline_dx
            .as_deref()
            .and_then(|buf| buf.get(y as usize).copied())
            .map_or(0, i32::from)
    }

    /// `invisible`/`visible` state per battler: (enemy, player).
    pub fn mon_hidden(&self) -> (bool, bool) {
        (self.battler_hidden(1), self.battler_hidden(0))
    }



    pub fn drawn_battler_rotation(&self, position: usize) -> Option<i32> {
        self.drawn_rotation.get(position).copied().flatten()
    }

    pub(in crate::move_anim) fn set_battler_hidden(&mut self,role:i32,hidden:bool) {
        let slot=self.battler_slot_of(role);self.hidden[slot]=hidden;self.drawn_hidden[slot]=hidden;
    }

    /// The animation's own palette fade while a script has one up (M875):
    /// the battle draw reads the mask and the two banks' coefficients off it
    /// (`ScriptFade::field_coeff` / `plates_coeff` / `battler_coeff`).  The
    /// fade stays up — and keeps the last coefficient the walk carried —
    /// until the script begins another one, exactly as `gPlttBufferFaded`
    /// does in the ROM.
    pub fn script_fade(&self) -> Option<ScriptFade> {
        self.palette_fade.map(|mut fade| {
            if let Some([attacker, target]) = self.double_participants.as_ref().map(|(a,t,_)| [*a,*t]) {
                fade.mask = unpack_selected_palettes(fade.selector, attacker as u8, target as u8);
                if fade.selector & F_PAL_ATK_PARTNER != 0 {
                    fade.mask |= 1 << (16 + (attacker ^ 2));
                }
                if fade.selector & F_PAL_DEF_PARTNER != 0 {
                    fade.mask |= 1 << (16 + (target ^ 2));
                }
            }
            fade
        })
    }

    /// Start one SE the way `PlaySE` / `PlaySE12WithPanning` do: on the player
    /// its cue belongs to (`assets/sfx/index.json`'s `player` — 1 and 2 are
    /// `gMPlayInfo_SE1`/`SE2`, the two `IsSEPlaying` watches; SE3 and the BGM
    /// player's ids are outside it, src/sound.c:612-619) and for the cue's own
    /// *sequence*, not its waveform: `track_frames` is what the m4a player
    /// spends walking the pattern and [`SE_CLEAR_FRAME`] the frame on which the
    /// cleared `MUSICPLAYER_STATUS_TRACK` reaches `Cmd_end`. A *looping* cue
    /// (the low-HP beep's kind) never runs out: only `stopsound` or the ROM's
    /// 90-frame halt ends it.
    pub(in crate::move_anim) fn play_se(&mut self, id: i32, frame: u32) {
        let Some(se) = firered_data::sfx::se_for(id as u16) else {
            // A cue the converter did not render (any of the move sounds it
            // skipped) has no length to hold the animation for and is silent
            // in the port either way.
            return;
        };
        let slot = match se.player {
            1 => 0,
            2 => 1,
            _ => return,
        };
        let len = if se.loops {
            u32::MAX
        } else {
            se.track_frames + SE_CLEAR_FRAME
        };
        // Replacing a running player clears the old track bits. An end
        // command in this same callback (Razor Wind) sees the gap before
        // the next sound tick starts the replacement tracks.
        self.se_restarted[slot] = (self.se_until[slot] > frame).then_some(frame);
        self.se_until[slot] = frame.saturating_add(len);
    }

    /// `IsSEPlaying()`: either player still has a cue's sequence left.
    pub(in crate::move_anim) fn se_playing(&self) -> bool {
        self.se_until.iter().enumerate().any(|(slot, &until)|
            until > self.frame && self.se_restarted[slot] != Some(self.frame))
    }

    /// One `Cmd_end` / `Cmd_waitsound` call's decision (src/battle_anim.c:
    /// 466-494 and :1526-1553): `true` = wait another frame with the command
    /// re-run. `tasks_done` is the caller's own "the counts are zero" test —
    /// `end` watches the visual tasks *and* the sound ones, `waitsound` only
    /// the sound ones — and while they are not, the SE countdown is reset.
    /// Once they are, a playing SE holds the script for up to 90 calls; the
    /// 91st halts both players outright ("Wait 90 frames, then halt the sound
    /// effect") and the command falls through the same call.
    pub(in crate::move_anim) fn se_wait_step(&mut self, tasks_done: bool) -> bool {
        if !tasks_done {
            self.se_wait = 0;
            return true;
        }
        if self.se_playing() {
            self.se_wait += 1;
            if self.se_wait <= 90 {
                return true;
            }
            // m4aMPlayStop(&gMPlayInfo_SE1 / SE2).
            self.se_until = [0, 0];
        }
        self.se_wait = 0;
        false
    }

    /// Whether an `invisible`/`visible` argument (ANIM_ATTACKER/ANIM_TARGET)
    /// names the player's side.
    /// The shake tasks' displacement of the two battler sprites **as this
    /// frame draws it** — `(enemy_dx, enemy_dy, player_dx, player_dy)`, one
    /// frame behind the tasks' own writes (the ROM's OAM lag; M1017 pinned it
    /// frame for frame: the ROM's `x2 = 3` writes sit on the frame *before*
    /// the screenshot that carries the shift, so its own `battle_turn` window
    /// pairs the two sides 1:1).
    pub fn mon_shake(&self) -> (i32, i32, i32, i32) {
        (
            self.drawn_shakes[1][0],
            self.drawn_shakes[1][1],
            self.drawn_shakes[0][0],
            self.drawn_shakes[0][1],
        )
    }

    /// Per-position displacement for the doubles renderer, including the
    /// same one-frame OAM delay as the legacy single-battle accessors.


    /// The tasks' own offset this frame, before the OAM lag — what a probe
    /// compares against the ROM's `gSprites[].x2` dump (M1017's `monsprites`).
    pub fn live_mon_shake(&self) -> (i32, i32, i32, i32) {
        (
            self.shakes[1][0],
            self.shakes[1][1],
            self.shakes[0][0],
            self.shakes[0][1],
        )
    }

    /// Current mon displacement — the two battler anchors' own x2/y2, which
    /// TranslateSpriteLinearById (Lunge/Dip) and the screen-slide tasks
    /// write: (enemy_dx, enemy_dy, player_dx, player_dy).  `battlers[0]` is
    /// the player, `[1]` the enemy.
    pub fn mon_sprite_offsets(&self) -> (i32, i32, i32, i32) {
        (
            self.battlers[1].x2,
            self.battlers[1].y2,
            self.battlers[0].x2,
            self.battlers[0].y2,
        )
    }

    /// The same offsets **as the screen shows them**: the tasks write
    /// `gSprites[].x2` and the OAM buffer is built in the next VBlank, so a
    /// write lands a frame later — which is why the ROM's own frames show the
    /// battlers' half of Earthquake's shake one frame *behind* the terrain's
    /// (M881), the terrain's scroll being written straight into its register.
    /// The renderer reads this; the drivers read the live values above.
    pub fn drawn_mon_sprite_offsets(&self) -> (i32, i32, i32, i32) {
        self.drawn_offsets
    }

    /// `sprite->invisible` for the templates whose own callback flips it
    /// (`AnimStringWrap_Step`'s blink): the renderer skips those sprites, while
    /// the ROM keeps them in `gSprites` all the same — so the lifetime and the
    /// `waitforvisualfinish` count do not change.
    pub fn sprite_hidden(sp: &AnimSprite) -> bool {
        // All the dust puffs blink in phase, even those born mid-cycle.
        if let SpriteMachine::SpeedDust { age, phase } = sp.machine {
            let time = age + phase;
            return match time {
                0..=42 => time & 2 != 0,
                43..=63 => false,
                64..=103 => time & 2 == 0,
                _ => true,
            };
        }
        if let SpriteMachine::LeafTrail { age } = sp.machine { return age & 2 != 0; }
        if let SpriteMachine::MudSport { tick, y, dir: 0, .. } = sp.machine {
            let blink = tick - (y + 3) / 4;
            return blink > 0 && blink & 1 != 0;
        }
        if sp.template == "gPerishSongMusicNote2SpriteTemplate" { return true; }
        if let SpriteMachine::WispFire { tick, .. } = sp.machine {
            return tick > 20 && tick & 1 != 0;
        }
        if let SpriteMachine::ConfuseRayBounce { tick, travel, .. } = sp.machine { return tick == travel + 8; }
        if let SpriteMachine::MeanLookEye { tick } = sp.machine {
            return (72..=82).contains(&tick) || tick >= 155;
        }
        if matches!(sp.machine, SpriteMachine::Spotlight { .. }) || sp.template == "gClappingHand2SpriteTemplate" {
            return true; // OBJ-window shapes are sampled by the brightness pass.
        }
        if let SpriteMachine::DizzyDuck { tick, .. } = sp.machine {
            return tick * 3 > 100 && tick & 1 != 0;
        }
        if sp.template == "gWhiteHaloSpriteTemplate" && sp.age >= 98 {
            return true;
        }
        match sp.machine {
            SpriteMachine::Ingrain { tick, duration, orbit: None, .. } => {
                return tick > duration - 10 && tick & 1 != 0;
            }
            SpriteMachine::Exclamation { tick, interval, .. } => return tick / interval & 1 != 0,
            SpriteMachine::BlackSmoke { tick, .. } => return tick & 1 != 0,
            SpriteMachine::LockOn(ref reticle) => return reticle.hidden(),
            SpriteMachine::Protect { tick, hold, .. } => return tick >= hold + 19,
            SpriteMachine::Outrage { tick, blink, .. } => return (tick + 1) / blink & 1 == 0,
            SpriteMachine::FalseSwipe { tick, moving, .. } => {
                let t = if moving { tick - 40 } else { tick };
                return t > 0 && (t - 1) & 2 == 0;
            }
            _ => {}
        }
        if let SpriteMachine::TriAttack { tick, .. } = sp.machine {
            return tick < 30 && tick & 1 == 0;
        }
        if let SpriteMachine::FireOrbit(flame) = &sp.machine { return flame.hidden(); }
        if let SpriteMachine::Barrage { tick, .. } = sp.machine { return tick >= 27 && (tick - 1) & 2 != 0; }
        if let SpriteMachine::FlyBall(ball) = &sp.machine { return ball.hidden(); }
        if let SpriteMachine::PlacedFixed { age, .. } = sp.machine {
            if sp.template == "gDevilSpriteTemplate" {
                return !(10..=80).contains(&age) && age % 2 == 1;
            }
        }
        if let SpriteMachine::PinkHeart { tick, .. } = sp.machine {
            return tick > 44 && tick % 2 == 1;
        }
        if let SpriteMachine::Pencil { age, strokes, .. } = sp.machine {
            return if age <= 16 { age & 2 != 0 }
                else { (age - 18 - 4 * strokes).max(0) & 2 != 0 };
        }
        if let SpriteMachine::Magnifier(lens) = &sp.machine { return lens.fade == 32; }
        if let SpriteMachine::BlockX { tick } = sp.machine { return tick.saturating_sub(73) / 9 & 1 != 0; }
        if let SpriteMachine::LeechSeed { landed, .. } = sp.machine { return (1..=12).contains(&landed); }
        if let SpriteMachine::Spikes { resting, .. } = sp.machine {
            return resting.saturating_sub(32) & 2 != 0;
        }
        if let SpriteMachine::Sharpen { hidden, .. } = sp.machine { return hidden; }
        if let SpriteMachine::LightWall { age, .. } = sp.machine { return age >= 59; }
        if let SpriteMachine::IceCrystalHit { flash: Some(ticks), .. } = sp.machine {
            return ticks & 1 != 0;
        }
        if let SpriteMachine::ThunderWave { ticks, .. } = sp.machine { return ticks / 3 % 2 != 0; }
        if let SpriteMachine::GreenStar {group, part, oam, ..} = &sp.machine {
            return oam.unwrap_or_else(|| group.lock().unwrap().parts[*part]).hidden;
        }
        if let SpriteMachine::SafariProjectile(projectile) = &sp.machine {return projectile.invisible;}
        if let SpriteMachine::TrickBag(bag) = &sp.machine { return bag.invisible; }
        matches!(
            &sp.machine,
            SpriteMachine::ElectricOrb { hidden: true, .. }
                | SpriteMachine::FlashingSpark(FlashingSpark { hidden: true, .. })
                | SpriteMachine::SineWaveProjectile { hidden: true, .. }
                | SpriteMachine::StringWrap { hidden: true, .. }
                | SpriteMachine::YawnCloud { hidden: true, .. }
                | SpriteMachine::MiniStar { hidden: true, .. }
                | SpriteMachine::RedX { hidden: true, .. }
                | SpriteMachine::ParticleBurst { hidden: true, .. }
                | SpriteMachine::RedHeartRising { hidden: true, .. }
                | SpriteMachine::FlashingHitSplat { hidden: true, .. }
                | SpriteMachine::Lick { hidden: true, .. }
                | SpriteMachine::SlashSlice { hidden: true, .. }
        )
    }

    /// The running script's label (the move's own, e.g. `Move_SCRATCH`).
    pub fn script_label(&self) -> &str {
        &self.entry_name
    }

    #[cfg(test)]
    pub(crate) fn debug_script_pc(&self) -> usize { self.pc }

    /// `BATTLER_COORD_Y_PIC_OFFSET` for a script side, with the party
    /// species' own picture offset (the anim callbacks' `respectMonPicOffsets`
    /// path).
    pub fn pic_offset_y_side(&self, side: i32) -> i32 {
        let slot=self.battler_slot_of(side);
        (self.battlers[slot].y + self.picture_y_delta(slot, true) + if slot & 1 == 0 {8} else {0}).min(MON_PIC_BOTTOM_CAP)
    }

    /// Native picture attributes come from the named battler, including
    /// self-targeted animations whose target is on the attacker's side.
    pub fn mon_pic_size_side(&self, side: i32) -> (i32, i32) {
        self.picture_size(self.battler_slot_of(side))
    }

    pub(super) fn picture_bottom(&self, slot: usize) -> i32 {
        let center = self.battlers[slot].coord_y() + self.picture_y_delta(slot, true)
            + if slot & 1 == 0 { 8 } else { 0 };
        center.min(MON_PIC_BOTTOM_CAP) + self.picture_size(slot).1 / 2
    }

    fn picture_size(&self, slot: usize) -> (i32, i32) {
        if slot & 1 != 0 && self.species_at(slot) == "CASTFORM" {
            return [(32,32),(48,48),(32,48),(64,48)][self.picture_form(slot) as usize];
        }
        let (c,_)=firered_data::battle_bg::mon_coords(self.species_at(slot));
        if slot & 1==0 {(c.back_w as i32,c.back_h as i32)} else {(c.front_w as i32,c.front_h as i32)}
    }

    pub(in crate::move_anim) fn projectile_target(&self, average: bool) -> (i32, i32) {
        if average { self.average_target_position(true) }
        else { (self.anchor(ANIM_TARGET).coord_x(), self.pic_offset_y_side(ANIM_TARGET)) }
    }

    /// SetAverageBattlerPositions uses both target-side positions in a double battle.
    pub(in crate::move_anim) fn average_target_position(&self, picture_offsets: bool) -> (i32, i32) {
        let coord = |role| {
            let anchor = self.anchor(role);
            (anchor.coord_x(), if picture_offsets { self.pic_offset_y_side(role) } else { anchor.coord_y() })
        };
        let target = coord(ANIM_TARGET);
        if self.double_participants.is_none() {
            return target;
        }
        let partner = coord(3); // ANIM_DEF_PARTNER
        ((target.0 + partner.0) / 2, (target.1 + partner.1) / 2)
    }

    /// The native id of the script attacker.
    pub(in crate::move_anim) fn attacker_slot(&self) -> usize {
        self.double_participants.as_ref().map_or(usize::from(!self.attacker_is_player), |p| p.0)
    }

    /// Configure real doubles positions before executing any commands. IDs
    /// follow the native order: player left, enemy left, player right, enemy right.
    pub fn configure_doubles(&mut self, attacker:usize,target:usize,species:[String;4])->Result<(),&'static str> {
        if self.frame != 0 || attacker >= 4 || target >= 4 {
            return Err("doubles participants must be valid and configured before playback");
        }
        self.bind_double_participants(attacker,target,species);
        Ok(())
    }

    pub(super) fn cry_link_length(&self, side: i32, mode: firered_data::cries::CryMode) -> Option<u32> {
        let species = self.species_at(self.battler_slot_of(side));
        firered_data::cries::cry(species).map(|sample| mode.params().primary_link_frames(sample))
    }

    pub(in crate::move_anim) fn species_at(&self,slot:usize)->&str {
        let species=match &self.double_participants {
            Some((_,_,species))=>species[slot].as_str(),
            None=>self.species[slot & 1].as_str(),
        };
        self.preview_icons.as_ref().map_or(species,|icons|icons.graphics_source(species))
    }

    /// The script-side anchor (ANIM_ATTACKER / ANIM_TARGET) of a battler.
    pub fn anchor(&self, side: i32) -> &BattlerAnchor {
        &self.battlers[self.battler_slot_of(side)]
    }

    /// Resolve attacker, target, and their partners into native positions.
    pub(in crate::move_anim) fn battler_slot_of(&self, side: i32) -> usize {
        let attacker = self.attacker_slot();
        let target = self.double_participants.as_ref().map_or(usize::from(!self.target_is_player), |p| p.1);
        role_slot(side, attacker, target)
    }

    pub(in crate::move_anim) fn picture_subpriority(&self, role:i32)->i32 {
        let id=self.battler_slot_of(role);
        if self.double_participants.is_some() {[30,40,20,50][id]}
        else if id&1==0 {PLAYER_PIC_SUBPRIORITY} else {FOE_PIC_SUBPRIORITY}
    }

    /// The first `_Step` call of a `SlideMon` sprite, run at creation.
    ///
    /// `CreateSpriteAndAnimate` calls the init callback and the sprite is then
    /// already in `gSprites` for that same frame's `AnimateSprites`
    /// (src/sprite.c:583-605 — the two `Callback` calls are in one frame, the
    /// battle's own order being the controller's script first and
    /// `BattleMainCB2` after it, src/main.c:227-237), so a `createsprite`'s
    /// first step *is* its creation frame.  The port's sprites step from the
    /// next tick instead (a task's `cmd_createsprite` runs after
    /// `tick_tasks`), so the inits whose first write the ROM's own dump shows
    /// on the creation frame run it here: LOW_KICK's mon carries `x2 = 5` on
    /// the frame its sprite is made, and DOUBLE_EDGE's five-call
    /// `...ToOriginalPos` already stands at 16 on its own (M1031 §1).
    pub(in crate::move_anim) fn slide_mon_spawn(&mut self, m: &mut SpriteMachine) {
        let SpriteMachine::SlideMon {
            side,
            left,
            dx,
            dy,
            acc_x,
            acc_y,
            base_x,
            base_y,
            ..
        } = m
        else {
            return;
        };
        if *left > 0 {
            *left -= 1;
            let (x, y) = slide_accumulate(acc_x, acc_y, *dx, *dy);
            let slot = self.battler_slot_of(*side);
            self.battlers[slot].x2 = x + *base_x;
            self.battlers[slot].y2 = y + *base_y;
        }
    }

    /// `GetAnimBattlerSpriteId(args[0])`: which slot the script names.
    pub(in crate::move_anim) fn anchor_side_of(&self, arg: i32) -> Option<i32> {
        match arg {
            ANIM_ATTACKER | ANIM_TARGET => Some(arg),
            2 | 3 if self.double_participants.is_some() => Some(arg),
            _ => None,
        }
    }

    /// The `ShakeMon` family's own lookup: which battler *sprite* the task
    /// writes, as `battlers`' index (0 the player's, 1 the enemy's) — or
    /// `None` for the ROM's `SPRITE_NONE` / invisible-battler paths, where the
    /// task destroys itself on the frame it was created and nothing moves.
    ///
    /// `AnimTask_ShakeMon`/`InPlace` go through `GetAnimBattlerSpriteId`
    /// alone, so in a single battle the partner ids (2 = the attacker's
    /// partner, 3 = the target's) find no sprite.  `AnimTask_ShakeMon2` has
    /// its own second branch for the ids 4..8: those name *positions*, and
    /// the right-hand ones (`PLAYER_RIGHT` for 5, `OPPONENT_RIGHT` for 7 and
    /// anything above 8) belong to battlers a single battle does not have
    /// (`IsBattlerSpriteVisible` is false, so the task aborts) — which is why
    /// GROWL's second `ShakeMon2` (side 3 then, 5 in a double battle) does
    /// nothing on the ROM's single battle.
    pub(in crate::move_anim) fn shake_slot(&self, kind: ShakeKind, anim_battler: i32) -> Option<usize> {
        match anim_battler {
            0 | 1 => Some(self.battler_slot_of(anim_battler)),
            2 | 3 if self.double_participants.is_some() => {
                let id = self.battler_slot_of(anim_battler);
                self.visible_anim_battler(id).then_some(id)
            }
            4 if matches!(kind, ShakeKind::Mon2) && self.visible_anim_battler(0) => Some(0),
            5 if matches!(kind, ShakeKind::Mon2) && self.double_participants.is_some() && self.visible_anim_battler(2) => Some(2),
            6 if matches!(kind, ShakeKind::Mon2) && self.visible_anim_battler(1) => Some(1),
            7 if matches!(kind, ShakeKind::Mon2) && self.double_participants.is_some() && self.visible_anim_battler(3) => Some(3),
            8 if matches!(kind, ShakeKind::Mon2) => Some(self.attacker_slot()),
            _ => None,
        }
    }

    pub fn sprites(&self) -> &[AnimSprite] {
        &self.sprites
    }

    pub(crate) fn draws_blended_sprites(&self) -> bool {
        if !self.drawn_traces.is_empty() { return true; }
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
        self.drawn_sprite_blend().is_some() && self.sprites.iter().chain(&self.displayed_projectiles)
            .any(|sp| gfx.template(&sp.template).is_some_and(|g| sp.blends(g.blend)))
    }

    pub(crate) fn displayed_sprites(&self) -> impl Iterator<Item = &AnimSprite> {
        self.sprites.iter().filter(|sp| !sp.uses_buffered_oam())
            .chain(self.displayed_projectiles.iter())
    }

    /// The sprites of one [`AnimBand`], in the order the port has to *paint*
    /// them: the ROM's `gSpriteOrder` (front to back, `SortSprites`) walked the
    /// other way, so the largest rank comes first (M1040).
    ///
    /// Within a rank, lower objects cover higher ones. Equal OAM Y keeps
    /// the preceding frame's order (SortSprites, src/sprite.c).
    pub fn sprites_in_band(&self, band: AnimBand) -> Vec<&AnimSprite> {
        let mut out: Vec<&AnimSprite> = self.displayed_sprites()
            .filter(|sp| AnimBand::of(sp.rank()) == band)
            .collect();
        out.sort_by_cached_key(|sp| std::cmp::Reverse(self.sprite_oam_key(sp)));
        out
    }

    pub(crate) fn sprite_oam_key(&self, sp: &AnimSprite) -> (i32, std::cmp::Reverse<i32>, usize) {
        // The charging task allocates its particle after SortSprites.
        // Leave it behind the live slots until its first sprite callback
        // so an equal-Y tie preserves the older particle's position.
        if sp.age == 0 && matches!(sp.machine, SpriteMachine::ChargingParticle { .. }) {
            return (i32::MAX, std::cmp::Reverse(0), sp.oam_order);
        }
        let side = sp.anchor_override.unwrap_or(sp.side);
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared().template(&sp.template);
        let half_height = gfx.map_or(0, |g| if g.double_size { g.h } else { g.h / 2 }) as i32;
        let y = self.pic_offset_y_side(side) + i32::from(sp.y) + Self::offset(sp).1 - half_height;
        let wrapped = i32::from(y as u8);
        let tall_affine = gfx.is_some_and(|g| g.double_size && g.h == 64 && g.w >= 32);
        let signed_y = if wrapped >= DISPLAY_HEIGHT || (tall_affine && wrapped > 128) {
            wrapped - 256
        } else { wrapped };
        let order = match sp.machine {
            SpriteMachine::WaterJet { order } => order,
            _ => sp.oam_order,
        };
        (sp.rank(), std::cmp::Reverse(signed_y), order)
    }

    /// `gAnimVisualTaskCount`'s sprite half: whether any sprite on screen is
    /// one `Cmd_createsprite` made.  A sprite a *callback* made with
    /// `CreateSpriteAndAnimate` — `AnimWishStar_Step`'s mini twinkling stars —
    /// is in `gSprites` but never in the count, so `waitforvisualfinish` and
    /// `end` cannot see it.  The gates themselves read that half through
    /// [`MoveAnim::gate_view`] (M1035); only the tests ask this question
    /// directly now.
    #[cfg(test)]
    pub(in crate::move_anim) fn counted_sprite_alive(&self) -> bool {
        self.sprites.iter().any(|sp| sp.counted)
    }

    /// gAnimVisualTaskCount and gAnimSoundTaskCount after this frame's CB2.
    pub(crate) fn live_task_counts(&self) -> (usize, usize) {
        (self.visual_tasks.iter().filter(|t| t.counted).count() + self.sprites.iter().filter(|s| s.counted).count(),
         self.sound_tasks.len())
    }

    /// The counters the script's own gates (`waitforvisualfinish`, `end`,
    /// `waitsound`) read this frame: the live counts plus whatever the
    /// frame's sprite/task callbacks have just destroyed, which the script
    /// must not see yet (see [`MoveAnim::deferred_deaths`]).
    pub(in crate::move_anim) fn gate_view(&self) -> GateCounters {
        GateCounters {
            visual_tasks: self.visual_tasks.iter().filter(|t|t.counted).count() + self.deferred_deaths.visual_tasks,
            counted_sprites: self
                .sprites
                .iter()
                .filter(|s| s.counted)
                .count()
                + self.deferred_deaths.counted_sprites,
            sound_tasks: self.sound_tasks.len(),
            // `sMonAnimTaskIdArray` is released by `Task_ClearMonBg`, whose
            // own run counter the port models in `tick` (M1023 pinned the
            // release frame against the probe), so it is not deferred here.
            mon_bg: self.mon_bg_task,
        }
    }

    /// `sprite->x2` / `y2` as the sprite's own callback left them: several
    /// templates drift away from their anchor (`AnimRoarNoiseLine_Step`
    /// accumulates in data[6..7], the music notes and the flying sand keep
    /// their own x/y), and the renderer adds this to the anchor position.
    pub fn offset(sp: &AnimSprite) -> (i32, i32) {
        match &sp.machine {
            SpriteMachine::DestinyShadow { tick, velocity } => {
                let t = (*tick).min(48);
                (t * velocity.0 >> 4, t * velocity.1 >> 4)
            }
            SpriteMachine::Whirlpool { tick, phase_step, radius, speed, .. } => {
                let phase = ((tick - 1) * phase_step) as u8;
                (firered_data::trig::sin_scaled(phase, *radius), -(tick * speed >> 8))
            }
            SpriteMachine::RapidSpin { tick, phase_step, start, speed, .. } => {
                (firered_data::trig::sin_scaled((tick * phase_step) as u8, 16), start + tick * speed)
            }
            SpriteMachine::DanceOrb { angle, tick } => {
                let radius = (24 + (*tick - 61).max(0) * 8).min(150);
                (firered_data::trig::cos_scaled(*angle, radius), firered_data::trig::sin_scaled(*angle, radius))
            }
            SpriteMachine::WindDrift { tick, phase, speed, amplitude, delta, .. } => {
                let angle = if *tick == 0 { *phase } else { (tick - 1) * delta };
                (tick * speed, firered_data::trig::sin_scaled(angle as u8, *amplitude))
            }
            SpriteMachine::Moonlight { tick, sparkle: true, .. } => (0, (tick + 1) / 2),
            SpriteMachine::BlackSmoke { tick, speed, .. } => ((tick - 1) * speed >> 8, 0),
            SpriteMachine::MilkBottle { tick } => {
                let t = (tick - 41).clamp(0, 60);
                let lean = (15 - (t % 30 - 15).abs()).min(12);
                let horizontal = (lean - 1) / 4;
                (if t < 30 { horizontal } else { -horizontal }, t / 3 + i32::from(lean >= 7))
            }
            SpriteMachine::SoftBoiled { tick, y, upper, .. } => {
                let x = 160 * (*tick).min(51) >> 8;
                let rise = if *upper { 2 * (tick - 129).clamp(0, 9) } else { 0 };
                (x, y - rise)
            }
            SpriteMachine::IceShard { tick, vx, vy } => {
                let x = tick * vx >> 8;
                (if vx & 1 != 0 { -x } else { x }, tick * vy >> 8)
            }
            SpriteMachine::PlacedFixed { age, .. } if sp.template == "gFocusPunchFistSpriteTemplate" => {
                let t = age.saturating_sub(8);
                (firered_data::trig::sin_scaled((t * 40) as u8, 2), 0)
            }
            SpriteMachine::PlacedFixed { age, .. } if sp.template == "gMagentaHeartSpriteTemplate" => {
                let tick = *age as i32 + 1;
                (firered_data::trig::sin_scaled((7 * tick) as u8, 8), -(tick + 1) / 2)
            }
            SpriteMachine::DancingNote { tick, vx, .. } => {
                let mut x = tick * vx >> 4;
                let mut y = -51 * tick >> 4;
                if *tick > 6 {
                    let angle = ((tick - 6).min(16) * 16) as u8;
                    x += firered_data::trig::sin_scaled(angle.wrapping_add(64), 18);
                    y += firered_data::trig::sin_scaled(angle, 18);
                }
                (x, y)
            }
            SpriteMachine::DrumNote { tick, dir, phase, .. } => {
                let angle = (phase + 8 * (tick - 1)) as u8;
                let step = if *dir < 0 { 205 } else { 204 };
                (dir * ((tick * step >> 8) + firered_data::trig::sin_scaled(angle, 8)),
                 -tick + firered_data::trig::sin_scaled(angle, 4))
            }
            SpriteMachine::MusicNote { tick, vx, vy, .. } =>
                (tick * vx >> 4, (tick * vy >> 4) + firered_data::trig::sin_scaled((5 * tick) as u8, 15)),
            SpriteMachine::Barrage { arc, .. } => (arc.flight.x2, arc.flight.y2),
            SpriteMachine::Hailstone { tick, .. } => (4 * i32::from(*tick), 8 * i32::from(*tick)),
            SpriteMachine::HelpingHand { tick, direction, .. } => {
                let t = *tick;
                let swing = |n: i32| firered_data::trig::sin_scaled((10 * n) as u8, 32);
                let (x, y) = match t {
                    0..=9 => (-20 - 2 * (t / 2), -2 * t),
                    10..=13 => (-28, -18),
                    14..=25 => (-28 + swing(t - 13), -18 + 3 * (t - 13)),
                    26..=27 => (-28 + swing(12), 18),
                    28..=39 => (-28 + swing(t - 27), 18 - 3 * (t - 27)),
                    40..=45 => (-28 + swing(t - 27), -18 + 3 * (t - 39)),
                    46..=54 => (-28 + swing(18) + 6 * (t - 45), 0),
                    _ => (-3 * (t - 54), 0),
                };
                (x * direction, y * direction)
            }
            SpriteMachine::BouncingRock { tick, drift, .. } => {
                // The last position of each arc survives the callback swap.
                if *tick < 16 {
                    let angle = 4 * (tick + 1).min(15);
                    (0, firered_data::trig::cos_scaled(angle, -70))
                } else {
                    let angle = 192u8.wrapping_add(4 * (tick - 16).min(31));
                    (drift + firered_data::trig::sin_scaled(angle, *drift),
                     firered_data::trig::cos_scaled(angle, -24))
                }
            }
            SpriteMachine::JaggedNote { tick, delta: (x, y), .. } =>
                ((8 + tick) * x >> 3, (8 + tick) * y >> 3),
            SpriteMachine::Pencil { age, strokes, .. } => {
                let motion = (*age - 17).clamp(0, *strokes * 4 + 1);
                let dx = [0, 16, 32, 16, 0, -16, -32, -16][motion as usize & 7];
                (dx, -(motion + 3) / 4)
            }
            SpriteMachine::MimicOrb { flight, .. } => (flight.x2, flight.y2),
            SpriteMachine::SpitUpOrb { delta, age, .. } =>
                (i32::from(delta.0) * i32::from(*age), i32::from(delta.1) * i32::from(*age)),
            SpriteMachine::SwallowOrb {y2,..} => (0, i32::from(*y2)),
            SpriteMachine::TrickBag(bag) => bag.offset(),
            SpriteMachine::CuttingSlice(slice) => slice.offset(),
            SpriteMachine::SludgeSplinter(particle) => particle.offset(),
            SpriteMachine::Spikes { arc, .. } => (arc.flight.x2, arc.flight.y2),
            SpriteMachine::Magnifier(lens) => lens.offset(),
            SpriteMachine::AirWave(wave) => wave.offset(),
            SpriteMachine::BlockX { tick } => {
                // Drop from above the screen, then bounce with two different
                // phase steps. Negation follows the unsigned sine lookup.
                let dy = match *tick {
                    0..=9 => -96 + i32::from(*tick) * 10,
                    10..=41 => -firered_data::trig::sin_scaled((tick - 10) * 4, 32),
                    42..=63 => -firered_data::trig::sin_scaled((tick - 42) * 6, 16),
                    _ => 0,
                };
                (0, dy)
            }
            SpriteMachine::WhirlwindLine { tick, phase, direction, .. } =>
                (direction * 12 * i32::from((tick + phase) % 6), 0),
            SpriteMachine::LeechSeed { arc, .. } => (arc.flight.x2, arc.flight.y2),
            SpriteMachine::NeedleArm { origin, .. } => (origin.0 >> 4, origin.1 >> 4),
            SpriteMachine::SwirlingDirt { tick, rise, spin, radius, .. } => {
                let angle = ((tick - 1) * spin) as u8;
                (firered_data::trig::sin_scaled(angle, *radius), -(tick * rise >> 8))
            }
            SpriteMachine::KnockOff { tick, direction } => {
                let angle = 192u8.wrapping_add(tick * 11);
                (direction * firered_data::trig::cos_scaled(angle, 20), firered_data::trig::sin_scaled(angle, 20))
            }
            SpriteMachine::FallingCoin { tick, direction, .. } => {
                let t = tick.saturating_sub(1);
                let height = if t < 26 { -16 } else { -8 };
                (direction * i32::from(tick / 2), firered_data::trig::sin_scaled(t % 26 * 5, height))
            }
            SpriteMachine::Sword { tick, .. } =>
                (0, -(1365 * i32::from(tick.saturating_sub(47).min(6)) >> 8)),
            SpriteMachine::Bonemerang { arc, base, .. } =>
                (base.0 + arc.flight.x2, base.1 + arc.flight.y2),
            SpriteMachine::DriftingBubble { speed: (x, y), ticks } => {
                let dx = x * ticks >> 8;
                (if x & 1 == 0 { dx } else { -dx }, y * ticks >> 8)
            }
            SpriteMachine::SprayDroplet { offset, .. } => *offset,
            SpriteMachine::PlacedFixed { age, .. } if sp.template == "gFollowMeFingerSpriteTemplate" => {
                let angle = age.saturating_sub(23).min(64) * 4;
                let x = firered_data::trig::sin_scaled(angle as u8, 32);
                (x + (x >> 1), 0)
            }
            SpriteMachine::PlacedFixed { age, .. } if sp.template == "gDevilSpriteTemplate" => {
                let t = (*age % 66) as i32;
                let step = t.min(66 - t);
                let angle = (step * 4) as u8;
                (firered_data::trig::cos_scaled(angle, 30 - step / 4),
                 firered_data::trig::sin_scaled(angle, 10 - step / 8))
            }
            SpriteMachine::PlacedFixed { age, .. } if sp.template == "gAngelSpriteTemplate" => {
                let angle = (age * 10) as u8;
                let x = firered_data::trig::sin_scaled(angle, 80) >> 8;
                let y = if *age < 80 {
                    (*age / 2) as i32 + (firered_data::trig::cos_scaled(angle, 80) >> 8)
                } else { 39 };
                (x - (age.saturating_sub(90) / 2) as i32, y)
            }
            SpriteMachine::PinkHeart { tick, speed, arc, phase } => {
                let rise = (*tick).min(24);
                let drift = *tick - rise;
                let mut x = speed * rise >> 8;
                if drift > 0 { x += firered_data::trig::sin_scaled((phase + 3 * (drift - 1)) as u8, 5); }
                (x, firered_data::trig::sin_scaled((3 * (rise - 1)) as u8, *arc) + drift / 2)
            }
            SpriteMachine::FlyBall(ball) => (0, ball.dy),
            SpriteMachine::Tornado(tornado) => (
                firered_data::trig::sin_scaled(tornado.angle, tornado.radius.0),
                firered_data::trig::cos_scaled(tornado.angle, tornado.radius.1)),
            SpriteMachine::DiveSplash { tick, .. } => {
                let scale = 32 + 40 * (12 - tick).abs();
                // The water surface uses a 61-pixel source height and
                // rounds up before centering in the 64-pixel canvas.
                let height = ((61 << 8) / scale + 1).min(128);
                (0, (64 - height) / 2)
            }
            SpriteMachine::OrbScatter { tick, velocity, .. } => (tick * velocity.0, tick * velocity.1),
            SpriteMachine::ReversalOrb { tick, start, duration, .. } => {
                let t = *tick - 1;
                let r = t.min(2 * duration - t).max(0);
                let angle = (start + 9 * t) as u8;
                (firered_data::trig::sin_scaled(angle, 4 * r), firered_data::trig::cos_scaled(angle, r))
            }
            SpriteMachine::ScentPetal { tick, right, .. } => {
                let angle = (tick * 3) as u8;
                if *right {
                    (5 * tick, firered_data::trig::sin_scaled(angle, 16) - tick)
                } else {
                    (-5 * tick, firered_data::trig::cos_scaled(angle, 16) + tick)
                }
            }
            SpriteMachine::Spore { start, tick, .. } => {
                let angle = (start + 2 * (tick - 1)) as u8;
                (firered_data::trig::sin_scaled(angle, 32),
                 firered_data::trig::cos_scaled(angle, -3) + ((tick * 24) >> 8))
            }
            SpriteMachine::GrudgeFlame { angle, bob, .. } =>
                (firered_data::trig::sin_scaled(*angle as u8, 32), firered_data::trig::sin_scaled(*bob as u8, 7)),
            SpriteMachine::FireOrbit(flame) => flame.offset(),
            SpriteMachine::PainSplit { age, y, .. } => ((128 + 192 * i32::from(*age)) >> 8, *y),
            SpriteMachine::LockOn(ref reticle) => reticle.offset(),
            SpriteMachine::Protect { tick, dir, .. } => (dir * ((96 * (tick + 1)) >> 8), 0),
            SpriteMachine::FalseSwipe { tick, moving: true, .. } => (8 * (tick - 25).clamp(0, 12), 0),
            SpriteMachine::Hands { tick, dir, clap, .. } => {
                let dx = if *clap {
                    (6 - tick % 12).abs() * 2
                } else if *tick <= 32 {
                    (tick / 2).min(12)
                } else {
                    let phase = (tick - 32) % 14;
                    if phase < 6 { 12 - phase * 4 } else { (phase - 6) * 3 - 12 }
                };
                (dx * dir, 0)
            }
            SpriteMachine::Guillotine { tick, reverse } => {
                // Negative 8.8 velocities carry a sign bit in bit zero.
                // The two blades therefore finish their first leg one pixel apart.
                let t = (*tick + 1).max(0);
                let delta = |n: i32| (682 * n >> 8, -(683 * n >> 8));
                let (x, y) = delta(t.min(6));
                let (mut x, mut y) = if *reverse { (x - 32, y + 32) } else { (32 + y, x - 32) };
                if t > 58 {
                    let (dx, dy) = delta(t - 58);
                    x += if *reverse { dy } else { dx };
                    y += if *reverse { dx } else { dy };
                } else if (7..=57).contains(&t) {
                    let shake = if (t - 7) & 2 == 0 { 2 } else { -2 };
                    x += shake;
                    y -= shake;
                }
                (x, y)
            }
            SpriteMachine::Outrage { tick, duration, vx, vy, .. } => {
                // Both 8.8 velocity accumulators wrap as signed halfwords.
                let t = (*tick).min(duration - 1);
                (i32::from((vx * t) as i16 >> 8), i32::from((vy * t) as i16 >> 8))
            }
            SpriteMachine::FirePlume { tick, travel, dx, dy, .. } => {
                let t = tick.min(travel);
                (t * dx, t * dy)
            }
            SpriteMachine::SweatDrop { tick, dx } => (tick * dx, -tick),
            SpriteMachine::Gas(gas) => gas.offset,
            SpriteMachine::BulletSeed { tick, flight, bounce, speed, .. } => {
                let n = (tick - 22).max(0);
                let dx = n * speed >> 8;
                let dy = firered_data::trig::sin_scaled(((n - 1).max(0) * 8) as u8, *bounce);
                (flight.x2 + if speed & 1 == 0 { dx } else { -dx }, flight.y2 + dy)
            }
            SpriteMachine::Twister { tick, rise, angle, radius, .. } => {
                let dy = if *rise == 255 { 2 * tick } else { (2 * tick).min((rise + 1) & !1) };
                (firered_data::trig::cos_scaled(*angle, *radius), firered_data::trig::sin_scaled(*angle, 5) - dy)
            }
            SpriteMachine::WaterPulse(pulse) => pulse.position(),
            SpriteMachine::PulseBubble { tick, rise, speed, radius, .. } =>
                (firered_data::trig::sin_scaled((speed * tick) as u8, *radius), -rise * tick / 10),
            SpriteMachine::PulseDrop { tick, velocity } => (velocity.0 * tick >> 7, velocity.1 * tick >> 7),
            SpriteMachine::Feather(feather) => (feather.x, feather.fall >> 8),
            SpriteMachine::Overheat { velocity, tick, .. } =>
                (velocity.0 * tick / 10, velocity.1 * tick / 10),
            SpriteMachine::MudSport { tick, y, dir, .. } => {
                if *dir == 0 { (0, (tick * 4 - y).min(0)) } else { (tick / 2 * dir, -4 * tick) }
            }
            SpriteMachine::WispOrb { tick, flight, dir, .. } => {
                if *tick < 32 {
                    (firered_data::trig::sin_scaled((4 * (tick - 1)) as u8, -4 * dir), 0)
                } else {
                    let phase = (4 * (tick - 33).max(0)) as u8;
                    (flight.x2 - dir + firered_data::trig::sin_scaled(phase, 16), flight.y2)
                }
            }
            SpriteMachine::WispFire { tick, start } => {
                let angle = (start + 7 * (tick - 1)) as u8;
                (firered_data::trig::sin_scaled(angle, tick * 384 >> 8),
                 firered_data::trig::cos_scaled(angle, tick * 160 >> 8))
            }
            SpriteMachine::ConfuseRayBounce { tick, travel, flight, .. } => {
                // The follow-up callback repeats the endpoint once before
                // continuing with the original signed 8.8 velocities.
                let t = tick - i32::from(tick > travel);
                let delta = |v: i32| (v * t >> 8) * if v & 1 != 0 { -1 } else { 1 };
                let angle = ((t - 1) * 5) as u8;
                (delta(flight.dx) + firered_data::trig::sin_scaled(angle, 10),
                 delta(flight.dy) + firered_data::trig::cos_scaled(angle, 15))
            }
            SpriteMachine::ConfuseRaySpiral { tick } => {
                let angle = (19 * (tick - 1)) as u8;
                (firered_data::trig::sin_scaled(angle, 32),
                 firered_data::trig::cos_scaled(angle, 8) + (tick * 80 >> 8))
            }
            SpriteMachine::CurseNail { tick, dir } => {
                let hits: i32 = [60, 104, 148].into_iter().map(|delay| (tick - delay).clamp(0, 4)).sum();
                (dir * (24 - 2 * hits), 0)
            }
            SpriteMachine::CurseGhost { tick, dir } => {
                (dir * firered_data::trig::sin_scaled((tick * 6) as u8, 12), -tick - 1)
            }
            SpriteMachine::MeanLookEye { tick } if *tick >= 91 => {
                [(1, 0), (-1, 0), (0, 1), (0, -1)][((tick - 91).min(16) / 2 % 4) as usize]
            }
            SpriteMachine::PerishNote { phase, tick, drop, .. } => {
                let t = (*tick).min(121);
                let angle = (phase + t * 3) as u8;
                let y = firered_data::trig::sin_scaled(angle, 10)
                    + firered_data::trig::cos_scaled((t * 10) as u8, 4);
                (firered_data::trig::cos_scaled(angle, 100), y + t / 2 + drop)
            }
            SpriteMachine::Confetti { dir, vx, vy, tick, .. } => {
                // Velocity is truncated at each step, including the fall.
                let x: i32 = (0..*tick).map(|t| (vx - 22 * t).max(0) >> 8).sum();
                let y: i32 = (0..*tick).map(|t| (vy - 48 * t) >> 8).sum();
                (dir * x, -y)
            }
            SpriteMachine::HyperBeam { flight, angle, .. } =>
                (flight.x2, flight.y2 + firered_data::trig::cos_scaled(*angle, 12)),
            SpriteMachine::Ingrain { tick, orbit: Some((speed, amp)), .. } =>
                (tick * speed, firered_data::trig::sin_scaled((20 * tick) as u8, *amp)),
            SpriteMachine::Smog(cloud) => cloud.offset(),
            SpriteMachine::RisingBubble { age, .. } =>
                poison::bubble_offset(*age),
            SpriteMachine::BatonPass(ball) => (0, i32::from(ball.y2)),
            SpriteMachine::SafariProjectile(projectile) => (i32::from(projectile.raw.x2), i32::from(projectile.raw.y2)),
            SpriteMachine::Conversion2 {sprite,..} => (i32::from(sprite.offset[0]), i32::from(sprite.offset[1])),
            SpriteMachine::PresentBag(bag) => (i32::from(bag.position.0)-i32::from(bag.origin.0), i32::from(bag.position.1)-i32::from(bag.origin.1)+i32::from(bag.y2)),
            SpriteMachine::PresentHeal {y2,..} => (0,i32::from(*y2)),
            SpriteMachine::GreenStar {group, part, oam, ..} => {
                (0, i32::from(oam.unwrap_or_else(|| group.lock().unwrap().parts[*part]).y2))
            }
            SpriteMachine::NoiseLine { x2, y2, .. } => (*x2, *y2),
            SpriteMachine::FlyingSand { vx, vy, tick, .. } => ((vx * tick) >> 8, (vy * tick) >> 8),
            SpriteMachine::Endure { dy, .. } => (0, *dy),
            SpriteMachine::SplatAffine { jitter, .. } => (jitter.0 as i32, jitter.1 as i32),
            SpriteMachine::PowderParticle { x2, y2, .. } => (*x2, *y2),
            SpriteMachine::LinearFixedPoint { x2, y2, .. } => (*x2, *y2),
            SpriteMachine::FallingAngerMark { falling, direction, y2, .. } => (
                i32::from(*direction) * (i32::from(*falling) * 160 >> 8), i32::from(*y2)),
            SpriteMachine::SleepLetterZ { x2, y2, .. } => (*x2, *y2),
            SpriteMachine::Meteor { tick, duration, delta, .. } =>
                (delta.0 * tick / duration, delta.1 * tick / duration),
            SpriteMachine::WishStar { x2, y2, .. } => (*x2, *y2),
            SpriteMachine::MiniStar { y2, .. } => (0, *y2),
            // The rock's `x2` is args[0], which the renderer already carries as
            // the sprite's own `x` (the placement above): only `y2` — the
            // parabola `AnimRockTomb_Step` writes — rides here.
            SpriteMachine::RockTomb { y2, .. } => (0, *y2),
            // The orb walks its own absolute x (the sprite's `x` is the
            // attacker's `X_2`, i.e. the anchor the renderer adds).
            SpriteMachine::VoltOrbSlide { x, start_x, .. } => (*x - *start_x, 0),
            // `UpdateYawnCloudPosition` writes `sprite->x`/`y` outright, on top
            // of the wave's own `y2`.
            SpriteMachine::YawnCloud { x, y, y2, start, .. } => {
                (*x - start.0 as i32, *y - start.1 as i32 + *y2)
            }
            SpriteMachine::FlashingSpark(spark) => spark.offset,
            SpriteMachine::LeafParticle(leaf) => leaf.offset(),
            SpriteMachine::Gust(gust) => gust.offset(),
            SpriteMachine::Snow(particle) => particle.offset(),
            SpriteMachine::ShadowBall(ball) => ball.offset(),
            SpriteMachine::EruptionRock(rock) => rock.offset(),
            SpriteMachine::WeatherBallUp { dx, dy, .. } => (*dx / 10, *dy / 10),
            SpriteMachine::DizzyDuck { tick, speed, height, .. } =>
                ((*tick * speed) >> 8, firered_data::trig::sin_scaled((3 * (tick - 1)) as u8, *height)),
            SpriteMachine::PowerRock(rock) => rock.offset(),
            // The matrix is updated by the affine runner after the callback.
            // Y starts moving on the following call, at 3.5 pixels per frame.
            SpriteMachine::PsychoBoost { rise, .. } => (0, -(i32::from(rise.saturating_sub(1)) * 7 / 2)),
            SpriteMachine::RockScatter { offset, .. } => *offset,
            SpriteMachine::FallingRock(rock) => rock.offset(),
            SpriteMachine::InwardSpiral { start_angle, tick } => {
                use firered_data::trig::{cos_scaled, sin_scaled};
                let sample = (*tick).min(29);
                let angle = start_angle.wrapping_add(sample.wrapping_mul(9));
                let radius = 60 - 2 * i32::from(sample);
                (sin_scaled(angle, radius), cos_scaled(angle, radius))
            }
            SpriteMachine::SuperpowerOrb { flight, .. } | SpriteMachine::ChargingParticle { flight, .. }
            | SpriteMachine::BellNote { flight, .. } | SpriteMachine::VoiceRing(flight) | SpriteMachine::LinearFlight(flight) | SpriteMachine::WebThread { flight, .. }
            | SpriteMachine::TriAttack { flight, .. }
            | SpriteMachine::BubbleFlight { path: OrbitFlight { flight, .. }, .. }
            | SpriteMachine::Petal { path: OrbitFlight { flight, .. }, .. }
            | SpriteMachine::WaveFlight(WaveFlight { flight, .. })
            | SpriteMachine::AuroraRing(flight)
            | SpriteMachine::RedHeartProjectile { flight, .. }
            | SpriteMachine::SineWaveProjectile { arc: ArcFlight { flight, .. }, .. }
            | SpriteMachine::IceBall { arc: ArcFlight { flight, .. }, .. }
            | SpriteMachine::ArcFlight(ArcFlight { flight, .. })
            | SpriteMachine::PinMissile(ArcFlight { flight, .. })
            | SpriteMachine::SkillSwapOrb(ArcFlight { flight, .. }) => {
                (flight.x2, flight.y2)
            }
            SpriteMachine::LetterZ { x2, y2, .. }
            | SpriteMachine::ParticleBurst { x2, y2, .. }
            | SpriteMachine::RedHeartRising { x2, y2, .. }
            | SpriteMachine::Bite { x2, y2, .. }
            | SpriteMachine::HornHit { x2, y2, .. }
            | SpriteMachine::Raindrop { x2, y2, .. } => (*x2, *y2),
            SpriteMachine::ViceGrip { flight, .. }
            | SpriteMachine::StompFoot { flight, .. } => (flight.x2, flight.y2),
            // The walk's own `y2` (0 here — its y delta is empty) plus the
            // sine the same call added on top of it (`sprite->y2 += …`).
            SpriteMachine::SlidingKick(kick) => (kick.flight.x2, kick.flight.y2 + kick.sine),
            SpriteMachine::CrossChop { flight, carry, .. } => (
                flight.x2 + carry.0 as i32,
                flight.y2 + carry.1 as i32,
            ),
            SpriteMachine::FistFootRandomPos { jitter, .. } => (jitter.0 as i32, jitter.1 as i32),
            _ => (0, 0),
        }
    }

    /// Native image callbacks can pause independently of sprite motion.
    /// Other templates retain the renderer's existing age-based walk.
    pub(crate) fn sprite_tile_layout(sp: &AnimSprite) -> Option<(i32, i32, i32)> {
        if let SpriteMachine::CurseNail { tick, .. } = sp.machine {
            // Each impact changes the exposed length by advancing eight
            // tiles, independently of the 4 × 2 px movement of the OBJ.
            let stage = ((tick - 20) / 44).clamp(0, 3);
            return Some((32, 16, stage * 8));
        }
        // Cancel the template's +4 until the reused slot initializes.
        if matches!(sp.machine, SpriteMachine::MiniStar { age: -1, .. }) { return Some((8, 8, -4)); }
        if matches!(sp.machine, SpriteMachine::MudSport { .. }) { return Some((16, 16, 1)); }
        if let SpriteMachine::PowerRock(rock) = sp.machine {
            return Some((16, 16, rock.tile));
        }
        if sp.template == "sElectricBoltSegmentSpriteTemplate" && matches!(sp.machine, SpriteMachine::Fixed { .. }) {
            return Some((8, 8, sp.variant as i32));
        }
        if let SpriteMachine::BellNote { tile, .. } = sp.machine { return Some((16, 16, tile)); }
        if let SpriteMachine::SoftBoiled { tick: 129.., upper, .. } = sp.machine {
            return Some((32, 32, if upper { 16 } else { 32 }));
        }
        if sp.template == "gTearDropSpriteTemplate" {
            return Some((16, 16, 4));
        }
        if matches!(&sp.machine, SpriteMachine::LockOn(r) if r.corner != 0) {
            return Some((16, 16, 16));
        }
        if matches!(sp.machine, SpriteMachine::HelpingHand { tick: 42.., .. } | SpriteMachine::Hands { .. }) {
            return Some((32, 32, 16));
        }
        if sp.template == "gDirtMoundSpriteTemplate" {
            return Some((32, 16, if sp.x > 0 { 8 } else { 0 }));
        }
        if matches!(sp.machine, SpriteMachine::DriftingBubble { .. }) {
            return Some((8, 8, 8));
        }
        // StartSpriteAnim(2) reads the third consecutive poison image
        // even though the projectile's own animation table has one row.
        if sp.template == "gSludgeProjectileSpriteTemplate" && sp.variant == 2 {
            return Some((16, 16, 8));
        }
        match sp.machine {
            SpriteMachine::JaggedNote { tile, .. } => Some((32, 32, tile)),
            SpriteMachine::Confetti { tile, .. } => Some((8, 8, tile)),
            SpriteMachine::FlashingSpark(ref spark) => Some((16, 16, spark.tile)),
            SpriteMachine::ElectricBoltSegment { tile, wide, .. } => Some((if wide { 16 } else { 8 }, 16, tile)),
            SpriteMachine::ThunderWave { right_half, .. } => Some((32, 16, if right_half { 8 } else { 0 })),
            SpriteMachine::Electricity { tile, .. } => Some((16, 16, tile)),
            SpriteMachine::EruptionRock(ref rock) => Some((16, 16, rock.tile)),
            SpriteMachine::FallingRock(ref rock) => Some((32, 32, rock.tile)),
            _ => None,
        }
    }

    pub(crate) fn sprite_image_age(sp: &AnimSprite) -> u32 {
        // The orb's first command is live on callback one. The fire
        // particles run a movement step before their first image.
        match sp.machine {
            SpriteMachine::Twister { tick, .. } | SpriteMachine::Overheat { tick, .. } => return tick as u32,
            SpriteMachine::WispOrb { tick, .. } => return tick as u32,
            SpriteMachine::WispFire { tick, .. } => return tick.saturating_sub(1) as u32,
            _ => {}
        }
        if let SpriteMachine::Guillotine { tick, .. } = sp.machine {
            return match tick {
                0..=5 => (tick + 1) as u32,
                58.. => (tick - 57) as u32,
                _ => 0,
            };
        }
        if !sp.counted && matches!(sp.template.as_str(), "sChargingParticleSpriteTemplate" | "gLightningSpriteTemplate") {
            return sp.age.saturating_sub(1);
        }
        if let SpriteMachine::IceBall { impact, .. } = sp.machine {
            return u32::from(impact.saturating_sub(1));
        }
        if sp.template == "gKinesisZapEnergySpriteTemplate" {
            return (sp.age + 1).min(41) % 21;
        }
        if sp.template == "gBentSpoonSpriteTemplate" {
            // The four commands between the loop markers play twice.
            let age = sp.age + 1;
            return if age >= 117 { age - 20 } else { age };
        }
        if matches!(sp.template.as_str(), "sSmokescreenImpactSpriteTemplate" |
            "gBellSpriteTemplate" | "gSparklingStarsSpriteTemplate" |
            "gRevengeSmallScratchSpriteTemplate" | "gRevengeBigScratchSpriteTemplate" | "gQuestionMarkSpriteTemplate") {
            return sp.age + 1;
        }
        if let SpriteMachine::Outrage { tick, .. } | SpriteMachine::FalseSwipe { tick, .. } = sp.machine {
            return (tick + 1) as u32;
        }
        if let SpriteMachine::InwardSpiral { tick, .. } = sp.machine {
            if sp.template == "gFireSpiralInwardSpriteTemplate" { return u32::from(tick); }
        }
        if let SpriteMachine::FireOrbit(flame) = &sp.machine {
            return (flame.age + 1) as u32;
        }
        if let SpriteMachine::FirePlume { tick, .. } = sp.machine {
            return tick.max(0) as u32;
        }
        if sp.template == "gEyeSparkleSpriteTemplate" {
            // The split controller already advanced the sprite on its
            // birth frame. The combined controller defers that callback.
            return sp.age + u32::from(matches!(sp.machine, SpriteMachine::Fixed { total: 20, .. }));
        }
        if matches!(sp.machine, SpriteMachine::GrudgeFlame { .. }) {
            return sp.age.saturating_sub(1);
        }
        if matches!(sp.machine, SpriteMachine::Conversion { .. }) {
            return sp.age + 1;
        }
        if let SpriteMachine::LeechSeed { landed, .. } = sp.machine {
            return u32::from(landed.saturating_sub(13));
        }
        if let SpriteMachine::NoiseLine { left, .. } = sp.machine {
            // Both the combined and split controllers run AnimateSprite at
            // creation. Count the callback steps, including the first one.
            return 14 - left;
        }
        if let SpriteMachine::ScentPetal { tick, .. } = sp.machine {
            return tick as u32;
        }
        if let SpriteMachine::RisingBubble { age, .. } = sp.machine {
            return age;
        }
        if let SpriteMachine::WaveFlight(wave) = &sp.machine {
            return wave.image_age();
        }
        if let SpriteMachine::CuttingSlice(slice) = &sp.machine {
            return u32::from(slice.ticks);
        }
        if let SpriteMachine::Raindrop { steps, .. } = &sp.machine {
            return u32::from(steps.saturating_sub(1));
        }
        if sp.template == "gEclipsingOrbSpriteTemplate" {
            // The callback restarts the seven 3-frame cells once.
            return (sp.age + 1).min(41) % 21;
        }
        sp.age + u32::from(matches!(sp.template.as_str(),
            "gPainSplitProjectileSpriteTemplate" | "gOpeningEyeSpriteTemplate" | "gScratchSpriteTemplate" | "gClawSlashSpriteTemplate" | "gSpinningSparkleSpriteTemplate" |
            "gVineWhipSpriteTemplate" | "gSlamHitSpriteTemplate" | "gFurySwipesSpriteTemplate" |
            "gLickSpriteTemplate" | "gViceGripSpriteTemplate" | "gSlashSliceSpriteTemplate" |
            "gConstrictBindingSpriteTemplate" | "gOctazookaSmokeSpriteTemplate" |
            "gEndureEnergySpriteTemplate" | "gSuperFangSpriteTemplate" |
            "gDragonRageFireSpitSpriteTemplate" | "gDragonRageFirePlumeSpriteTemplate" |
            "gIngrainRootSpriteTemplate" | "gIngrainOrbSpriteTemplate" | "gFrenzyPlantRootSpriteTemplate" |
            "gWeatherBallFireDownSpriteTemplate" | "gDragonBreathFireSpriteTemplate" |
            "gHydroCannonChargeSpriteTemplate" | "gHydroCannonBeamSpriteTemplate" |
            "gIceGroundSpikeSpriteTemplate" | "gWhirlpoolSpriteTemplate" | "gRapidSpinSpriteTemplate" | "gFangSpriteTemplate" | "gSmogCloudSpriteTemplate" | "gMistCloudSpriteTemplate" |
            "gEmberFlareSpriteTemplate" | "gSharpenSphereSpriteTemplate" |
            "gKnockOffStrikeSpriteTemplate" |
            "gLeerSpriteTemplate" |
            "gSpecialScreenSparkleSpriteTemplate" | "gReflectSparkleSpriteTemplate" |
            "gRazorLeafParticleSpriteTemplate" |
            "gRazorLeafCutterSpriteTemplate" | "gThunderboltOrbSpriteTemplate"))
    }

    pub(crate) fn sprite_image_frame(sp: &AnimSprite) -> Option<usize> {
        if sp.template == "sSpeedDustSpriteTemplate" { return Some((sp.age.saturating_sub(1) / 3).min(4) as usize); }
        if sp.template == "gAirWaveCrescentSpriteTemplate" {
            return Some((sp.variant + ((sp.age + 1) / 3) as usize) & 3);
        }
        if let SpriteMachine::BubbleFlight { burst, .. } = sp.machine {
            return Some(match burst { 0 => 0, 1..=5 => 1, _ => 2 });
        }
        if let SpriteMachine::ThoughtBubble { tick, wait, task_child, .. } = sp.machine {
            let t = if tick >= wait + 9 { tick - wait - 9 } else { tick.saturating_sub(u32::from(task_child)) };
            return Some((t / 2).min(3) as usize);
        }
        if sp.template == "gTauntFingerSpriteTemplate" {
            if let SpriteMachine::PlacedFixed { age, .. } = sp.machine {
                return Some((age.saturating_sub(11) / 4).min(6) as usize);
            }
        }
        if sp.template == "gMovementWavesSpriteTemplate" {
            let age = sp.age;
            let tick = if age < 32 { age + 1 } else { age - 32 };
            return Some((tick / 8).min(3) as usize);
        }
        match &sp.machine {
            SpriteMachine::WhirlwindLine { tick, phase, .. } => {
                let progress = tick + phase;
                let command = if progress < 6 { progress + 1 } else { progress % 6 };
                Some(usize::from(command.min(4)))
            }
            SpriteMachine::Conversion2 { image, .. } | SpriteMachine::LinearFixedPoint { image, .. }
            | SpriteMachine::PresentOnMon { image, .. }
            | SpriteMachine::ElectricPuff { image, .. } => Some(usize::from(image.state.command)),
            _ => None,
        }
    }

    /// The sprite's own OAM rotation for the templates whose init callback
    /// calls `TrySetSpriteRotScale` — the renderer samples their sheet through
    /// the hardware's affine matrix instead of blitting it square.  Only
    /// `AnimTranslateStinger` sets one of the ported templates (M857); the
    /// droplet's own wobble is an *affine anim* (its sheet entry's
    /// `gAffineAnims_Droplet`), not a fixed rotation.
    pub fn sprite_rot(sp: &AnimSprite) -> Option<u16> {
        match &sp.machine {
            SpriteMachine::Barrage { tick, .. } =>
                Some(0u16.wrapping_sub(u16::from((*tick + 1).min(24)) * 1024)),
            SpriteMachine::BulletSeed { tick, .. } => {
                let turns = if *tick < 22 { 1 } else { *tick - 20 };
                Some(((turns * 20) as u16) << 8)
            }
            SpriteMachine::Feather(feather) => Some((((feather.x + 1) >> 1) as u16) << 8),
            SpriteMachine::NeedleArm { rotation, .. } => Some(*rotation),
            SpriteMachine::LinearFlight(flight) | SpriteMachine::PinMissile(ArcFlight { flight, .. }) => flight.rot,
            _ => None,
        }
    }

    /// The sprite's OAM matrix: its affine animation when the template has
    /// one (M866 — the droplet's wobble and the rest of the 115 emitted
    /// templates), otherwise the fixed rotation `TrySetSpriteRotScale` gave
    /// the needle. `None` draws the sheet square.
    pub fn sprite_matrix(sp: &AnimSprite) -> Option<(i32, i32, i32, i32)> {
        if let SpriteMachine::PulseDrop { tick, .. } = sp.machine {
            let scale = 65536 / (256 - (tick - 1).clamp(0, 15) * 10);
            return Some((scale, 0, 0, scale));
        }
        if let SpriteMachine::WaterImpact { age } = sp.machine {
            let scale = if age == 0 { 256 } else { 512 };
            return Some((scale, 0, 0, scale));
        }
        if let SpriteMachine::MeanLookEye { tick } = sp.machine {
            let (x, y) = if tick <= 71 {
                let base = 384 - 40 * (tick / 10);
                let a = (tick % 10).min(5);
                let b = (tick % 10 - 5).max(0);
                (base - 32 * a + 24 * b, base + 24 * a - 32 * b)
            } else {
                let scale = 48 + 32 * (tick - 82).clamp(0, 6);
                (scale, scale)
            };
            return Some((65536 / x, 0, 0, 65536 / y));
        }
        if let SpriteMachine::PerishNote { tick, .. } = sp.machine {
            let angle = ((tick - 120).clamp(0, 16) * 8) as u8;
            let c = firered_data::trig::cos_scaled(angle, 256);
            let s = firered_data::trig::sin_scaled(angle, 256);
            return Some((c, s, -s, c));
        }
        if let SpriteMachine::PsychoBoost { rise, .. } = sp.machine {
            if rise != 0 {
                let scale = (304 - 20 * i32::from(rise)).max(4);
                let height = 304 + 24 * i32::from(rise.min(15));
                return Some((65536 / scale, 0, 0, 65536 / height));
            }
        }
        if sp.template == "gQuestionMarkSpriteTemplate" && (55..=102).contains(&sp.age) {
            let t = (sp.age as i32 - 54) % 16;
            let angle = (4 * ((t - 8).abs() - 4).abs() - 16) * if t < 8 { 1 } else { -1 };
            let sin = firered_data::trig::sin_scaled(angle as u8, 256);
            let cos = firered_data::trig::cos_scaled(angle as u8, 256);
            return Some((cos, sin, -sin, cos));
        }
        if sp.template == "gMegaPunchKickSpriteTemplate" {
            if let SpriteMachine::PlacedFixed { total, .. } = sp.machine {
                if sp.age >= total - 22 { return None; }
            }
        }
        if let SpriteMachine::DiveSplash { tick, .. } = sp.machine {
            return Some((256, 0, 0, 32 + 40 * (12 - tick).abs()));
        }
        if let SpriteMachine::StaticSpark { rotation, .. } = sp.machine {
            let sin = firered_data::trig::sin_scaled(rotation, 256);
            let cos = firered_data::trig::cos_scaled(rotation, 256);
            return Some((cos, sin, -sin, cos));
        }
        if let Some(affine) = sp.affine.as_ref() {
            return Some(affine.matrix());
        }
        // The needle's fixed rotation is the same maths with both scales at
        // 1.0 and the angle taken from the flight.
        Self::sprite_rot(sp).map(|rot| {
            let table = firered_data::trig::sine_table();
            let index = (rot >> 8) as usize & 0xFF;
            let sin = table[index] as i32;
            let cos = table[(index + 64) & 0xFF] as i32;
            ((cos * 0x100) >> 8, (-sin * 0x100) >> 8, (sin * 0x100) >> 8, (cos * 0x100) >> 8)
        })
    }

    /// Advance exactly one display frame; returns false once `end` passed.
    /// Live animation callbacks consume the current battle/field Random.
    /// The standalone tick retains its fixed fixture stream.
    pub(crate) fn tick_shared(&mut self, rng: &mut firered_data::EncounterRng) -> bool {
        self.rng=rng.state();
        let before=self.rng_calls;
        let active=self.tick();
        for _ in before..self.rng_calls {rng.next(65536);}
        debug_assert_eq!(self.rng,rng.state(),"all animation Random paths must enter the shared audit");
        active
    }

    /// Actual Player/OpponentDoMoveAnimation state2 in CB1: advance the
    /// animation script only. LaunchBattleAnimation itself never invokes it.
    /// Call native_main_cb2_shared afterwards even when this returns false;
    /// script inactivity does not skip that cycle's sprite/task callbacks.
    pub(crate) fn native_main_callback_shared(&mut self,rng:&mut firered_data::EncounterRng)->bool {
        assert!(!self.native_frame_open,"native CB1 needs its preceding CB2 tail");
        if !self.active {return false;}
        self.native_frame_open = true;
        if !self.begin_display_frame() { return true; }
        // Unlike legacy tick, no current-CB2 deaths need to be hidden: CB1
        // genuinely precedes them, and must see the preceding CB2's deaths.
        self.deferred_deaths=GateCounters::default();
        self.shared_callback(rng,Self::tick_script_callback);
        self.active
    }

    /// The same native frame's AnimateSprites/visual-task tail. Newly created
    /// Main sprites get their first callback here, after their CB1 initializer.
    /// A stage1 Launch without a script callback still has this CB2 phase.
    pub(crate) fn native_main_cb2_shared(&mut self,rng:&mut firered_data::EncounterRng)->bool {
        if !self.native_frame_open {
            if !self.active {return false;}
            if !self.begin_display_frame() { return true; }
        } else if self.affine_batch_hold == Some(self.frame) || self.video_busy()
            || matches!(self.video_work, Some(VideoWork::FinishBgLoad { frame }) if frame == self.frame) {
            self.native_frame_open = false;
            return true;
        }
        self.shared_callback(rng,Self::tick_visual_callbacks);
        self.tick_sound_tasks();
        self.native_frame_open=false;
        self.active
    }

    /// InitAndLaunchSpecialAnimation creates a priority10 callback task.
    /// AnimateSprites and the substitute swap's priority2 visual task run
    /// before that script task in CB2. Their deaths are visible immediately
    /// to this callback; the legacy Main-CB1 counter shadow must not apply.
    pub(crate) fn native_special_cb2_shared(&mut self,rng:&mut firered_data::EncounterRng)->bool {
        assert!(!self.native_frame_open,"a Main CB1 must finish its own CB2 tail");
        if !self.active {return false;}
        if !self.begin_display_frame() { return true; }
        self.shared_callback(rng,Self::tick_visual_callbacks);
        self.tick_sound_tasks();
        self.deferred_deaths=GateCounters::default();
        self.shared_callback(rng,Self::tick_script_callback);
        self.active
    }

    /// Rejoin the shared Random at each actual callback boundary, allowing
    /// another native owner to draw between CB1 and CB2 without rewinding it.
    pub(in crate::move_anim) fn shared_callback(&mut self,rng:&mut firered_data::EncounterRng,callback:fn(&mut Self)) {
        self.rng=rng.state();let before=self.rng_calls;
        callback(self);
        for _ in before..self.rng_calls {rng.next(65536);}
        debug_assert_eq!(self.rng,rng.state(),"native animation callback Random ownership");
    }

}
