//! Frame-accurate Gen III move-animation interpreter — the FRLG counterpart
//! of the open-pokered PR #78 shared battle-anim driver.
//!
//! The command streams come from firered-data `move_anims` (generated from
//! the decomp's data/battle_anim_scripts.s).  The interpreter reproduces the
//! decomp's src/battle_anim.c scheduling exactly, including the timing
//! details that cannot be reconstructed from a command-level API after the
//! fact (the same class of detail PR #78 restored for Gen I):
//!
//! - zero-time commands run within one display frame
//!   (`RunAnimScriptCommand`'s do-while on `sAnimFramesToWait == 0`);
//! - `loadspritegfx`/`delay` switch the per-frame callback to
//!   `WaitAnimFrameCount`, which decrements *before* testing and hands back
//!   to `RunAnimScriptCommand` only on the next call — so `delay N` issued
//!   on frame T resumes on T+N+2 (`delay 0` stores -1 and resumes on T+2),
//!   and `loadspritegfx` eats its VRAM upload frame the same way;
//! - `waitforvisualfinish` and `end` do *not* switch the callback: they
//!   re-execute every frame while `sAnimFramesToWait` is 1 (one-frame
//!   polling of `gAnimVisualTaskCount`, which counts both live visual
//!   tasks and live anim sprites — sprites decrement it via
//!   `DestroyAnimSprite`);
//! - `end` keeps running until every visual *and* sound task finished
//!   (the SE-drain wait ≤90 frames is not modelled: the audio backend is
//!   not wired, matching ball_anim.rs);
//! - `loopsewithpan` plays immediately. The same CB2 counts toward the
//!   second play, and later plays are separated by wait+1 callbacks;
//! - `waitplaysewithpan` counts its first RunTasks callback on the Main command frame;
//! - panning follows BattleAnimAdjustPanning for the single-battle layout:
//!   attacker-on-left keeps the operand, enemy-side attackers flip it.
//!
//! Sprite/task lifetimes are not constants: sprites and tasks are destroyed
//! by their own callbacks, and the high-frequency callbacks are ported as
//! step machines driven by the script args (gBattleAnimArgs at spawn):
//!
//! - the software palette-fade singleton (`gPaletteFade`, palette.c
//!   BeginNormalPaletteFade/UpdateNormalPaletteFade) — bound sprites
//!   (AnimSimplePaletteBlend) live while it is active, the complex blend
//!   toggles against it, and BlendColorCycle drives it per cycle;
//! - Task_FadeToBg (fadetobg/restorebg) is *not* counted in
//!   gAnimVisualTaskCount: it never blocks `waitforvisualfinish`/`end`,
//!   only `waitbgfadeout`/`waitbgfadein` poll it;
//! - WaitAnimForDuration / StartAnimLinearTranslation /
//!   TranslateSpriteLinear* families: `data[0] = args[k]` countdown;
//! - DoHorizontalLunge/DoVerticalDip: `args[0]` frames out, reversed, back;
//! - SlideMonToOffset / …AndBack / …ToOriginalPos: the battler's `x2`/`y2`
//!   walked by `TranslateSpriteLinearByIdFixedPoint`'s accumulators;
//! - affine-anim-terminated templates (hit splats, ice crystals, anger
//!   mark, poison bubble …) use their affine/anim table durations read off
//!   the decomp data;
//! - BlendBattleAnimPal / BlendBattleAnimPalExclude / BlendParticle /
//!   BlendColorCycle / ScaleMonAndRestore / SwayMon / RotateMonSpriteToSide /
//!   BlendMonInAndOut / ShakeTargetBasedOnMovePower
//!   OrDmg / ShakeTargetInPattern / MetallicShine / GrowAndShrink /
//!   DeepInhale / StretchTargetUp / WindUpLunge / PainSplitMovement /
//!   StatusClearedEffect / MoveSeismicTossBg are args-driven counters;
//!   self-destroying helpers (SetPsychicBackground, StartSlidingBg,
//!   SetGrayscaleOrOriginalPal, the music-note rainbow blends,
//!   RemoveSpotlight, SetAllNonAttackersInvisiblity,
//!   CopyPalUnfadedFromBackup, InvertScreenColor, the backup-pal buffer
//!   alloc/free pair, IsTargetPlayerSide, IsContest) never block;
//! - the long tail (273 sprite templates, 157 visual tasks after the M571
//!   round) falls back to declared default lifetimes — a documented gap,
//!   ordered by covered frames in `--move-anim-lifetime-audit`.

mod conversion2;
mod cutting_slice;
mod mon_trace;
pub(crate) use mon_trace::{PictureLayer, TracePicture};
mod baton_pass;
mod trick_bag;
mod battle_palette;
mod ball_throw;
mod safari;
mod form_change;
mod razor_leaf;
mod gust;
mod poison;
mod snow;
mod fire;
mod lock_on;
mod takeoff;
mod water;
mod battler_affine;
mod metallic_shine;
pub(crate) use metallic_shine::PictureWindow;
use metallic_shine::{CureBubbles, MetallicShine};
mod surf_wave;
mod sound_pan;
use surf_wave::SurfWave;
mod eruption;
pub(crate) use form_change::State as MonMosaicChange;
mod picture_anchors;
#[cfg(test)]
mod safari_tests;
#[cfg(test)]
mod conversion2_tests;

use firered_data::move_anims::{AnimCmd, MoveAnimsDb};


mod types;
mod sprite_machines;
mod task_machines;
mod state;
mod interpreter;
mod sprite_dispatch;
mod visual_dispatch;
mod extra_tasks;

#[allow(unused_imports)]
use types::*;
#[allow(unused_imports)]
use sprite_machines::*;
#[allow(unused_imports)]
use task_machines::*;
#[allow(unused_imports)]
use visual_dispatch::*;

pub use types::{ANIM_ATTACKER, ANIM_TARGET, ANIMSPRITE_IS_TARGET, PLAYER_PIC_SUBPRIORITY, FOE_PIC_SUBPRIORITY, ANIM_OAM_PRIORITY, PLAYER_PIC_RANK, FOE_PIC_RANK, createsprite_subpriority, SfxEvent, CryCue, FxKind, FxEvent, SpriteKind, AffineAnim, AnimSprite, AnimBand, SpawnRecord, F_PAL_BG, F_PAL_ATTACKER, F_PAL_TARGET, F_PAL_ATK_PARTNER, F_PAL_DEF_PARTNER, F_PAL_ANIM_1, F_PAL_ANIM_2, unpack_selected_palettes, ScriptFade, BattlerAnchor};
pub(crate) use types::{move_animation_enabled, general_animation_enabled, general_animation_skipped_behind_substitute, HwFade, MonBgCopy, RolePlaySilhouette};
pub(crate) use task_machines::{MinimizeClone, MinimizeAnimation, StatChangeMask};
pub use state::{GateCounters, MoveAnim};

#[cfg(test)]
#[path = "move_anim/tests/effect_tests.rs"]
mod effect_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use firered_data::move_anims::MoveAnimsDb;

    include!("move_anim/tests/core_tests.rs");
}
