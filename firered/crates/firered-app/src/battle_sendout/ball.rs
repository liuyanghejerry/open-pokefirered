//! Native callbacks wired by Host to actual shared slots.
use super::api::{Kind,SpriteFunction as Callback};
use super::sprites::Slot as Sprite;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskCallback { DoBall, PlayCry }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coord { X, X2, Y, YPictureOffset, DefaultY }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cry { Normal=0, Weak=11, Double=1, WeakDouble=12 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Affine { BallStill, BallSpin25, MonNormal, MonEmerge }

/// Allocation, animation, and rendering bind to one real resource owner.
/// start/animate methods must mutate the actual SpriteAnim/AffineAnim drawn by
/// that owner; getters are those instances' ended/paused/delay/cmd_index fields.
/// Mon is a stable live side+party-slot handle, NOT a captured HP/weak snapshot.
pub trait Services {
    type Mon: Copy;
    fn sprite(&self, id: u8) -> &Sprite;
    fn sprite_mut(&mut self, id: u8) -> &mut Sprite;
    fn mon_sprite(&self, battler: u8) -> u8;
    fn set_mon_sprite(&mut self, battler: u8, sprite: u8);
    fn set_controller_sprite(&mut self, battler: u8, sprite: u8);
    fn coord(&mut self, battler: u8, kind: Coord) -> i16;
    fn position(&self, battler: u8) -> u8;
    fn side(&self, battler: u8) -> u8;
    fn party_mon(&self, battler: u8) -> Self::Mon;
    fn species(&mut self, mon: Self::Mon) -> u16;
    fn mon_ball(&mut self, mon: Self::Mon) -> u16;
    fn ball_id(&mut self, item: u16) -> u8;
    fn battler_ball_item(&mut self, battler: u8) -> u16;
    fn double(&self) -> bool;
    fn multi(&self) -> bool;
    fn intro_active(&self) -> bool;
    fn in_battle(&self) -> bool;
    fn set_target(&mut self, battler: u8);
    fn set_doing_animation(&mut self, value: bool);
    fn ball_active(&self, battler: u8) -> bool;
    fn set_ball_active(&mut self, battler: u8, active: bool);
    fn clear_temp_species(&mut self, battler: u8, dont_clear_substitute: bool);
    fn accept_buffer_party_index(&mut self, battler: u8);
    fn create_invisible_wait_sprite(&mut self) -> u8;
    fn load_player_mon(&mut self, battler: u8);
    fn load_opponent_mon(&mut self, battler: u8);
    fn create_mon_sprite(&mut self, battler: u8, species: u16, x: i16, y: i16) -> u8;
    fn mon_form(&self, battler: u8) -> u8;
    fn load_ball_gfx(&mut self, ball: u8);
    fn free_ball_gfx(&mut self, ball: u8);
    fn create_ball_sprite(&mut self, ball: u8, x: i16, y: i16, subpriority: u8) -> u8;
    fn create_task(&mut self, callback: TaskCallback, priority: u8) -> u8;
    fn task_data(&self, task: u8, word: usize) -> i16;
    fn set_task_data(&mut self, task: u8, word: usize, value: i16);
    fn set_task_mon_handle(&mut self, task: u8, mon: Self::Mon);
    fn task_mon_handle(&self, task: u8) -> Self::Mon;
    fn destroy_task(&mut self, task: u8);
    fn start_image_anim(&mut self, sprite: u8, anim: u8);
    fn start_affine(&mut self, sprite: u8, affine: Affine);
    fn animate_sprite(&mut self, sprite: u8);
    fn image_anim_ended(&self, sprite: u8) -> bool;
    fn image_anim_paused(&self, sprite: u8) -> bool;
    fn set_image_anim_paused(&mut self, sprite: u8, paused: bool);
    fn image_anim_delay(&self, sprite: u8) -> u8;
    fn image_anim_command(&self, sprite: u8) -> i16;
    fn affine_anim_ended(&self, sprite: u8) -> bool;
    fn allocate_player_throw_palette(&mut self) -> u8;
    fn free_sprite_palette(&mut self, palette: u8);
    fn free_opponent_trainer_gfx(&mut self, affine_param: u16);
    fn free_oam_matrix(&mut self, sprite: u8);
    fn destroy_sprite(&mut self, sprite: u8);
    fn sin(&mut self, angle: u8, amplitude: i16) -> i16;
    fn open_particles(&mut self, x: i16, y: i16, kind: u8, subpriority: u8, ball: u8);
    fn launch_ball_fade_mon_task(&mut self, unfade_later: bool, battler: u8, palette: u32, ball: u8) -> u8;
    fn is_bgm_playing(&mut self) -> bool;
    fn stop_bgm(&mut self);
    fn set_bgm_volume(&mut self, volume: u16);
    fn should_play_normal_cry(&mut self, mon: Self::Mon) -> bool;
    fn play_cry(&mut self, species: u16, pan: i8, mode: Cry, double_release: bool);
    fn stop_cry_and_clear_songs(&mut self);
    fn is_cry_playing_or_clear_songs(&mut self) -> bool;
}

pub fn begin_trainer_throw(s: &mut impl Services, battler: u8, kind: Kind) {
    let id = s.mon_sprite(battler);
    let sprite = s.sprite_mut(id);
    sprite.x = sprite.x.wrapping_add(sprite.x2);
    sprite.y = sprite.y.wrapping_add(sprite.y2);
    sprite.x2 = 0; sprite.y2 = 0;
    sprite.data[0] = if kind == Kind::Player {50} else {35};
    sprite.data[2] = if kind == Kind::Player {-40} else {280};
    sprite.data[4] = sprite.y;
    sprite.callback = if kind == Kind::Player {Callback::PlayerThrowStart} else {Callback::OpponentThrowStart};
    sprite.followup = if kind == Kind::Player {Callback::FreePlayerLoadMon} else {Callback::FreeOpponent};
    if kind == Kind::Player {
        s.sprite_mut(id).data[5] = i16::from(battler);
        s.start_image_anim(id, 1);
        let palette = s.allocate_player_throw_palette();
        s.sprite_mut(id).palette = palette;
    }
}

/// Clear/accept party index and CreateSprite order are observable: controller
/// invisible sprite is allocated BEFORE mon (and ball much later by task5).
pub fn start_send_out(s: &mut impl Services, battler: u8, kind: Kind, keep_substitute: bool) {
    s.clear_temp_species(battler, keep_substitute);
    s.accept_buffer_party_index(battler);
    let mon = s.party_mon(battler); let species = s.species(mon);
    let controller = s.create_invisible_wait_sprite();
    s.set_controller_sprite(battler, controller);
    if kind == Kind::Opponent {s.load_opponent_mon(battler);}
    let x = s.coord(battler, Coord::X2); let y = s.coord(battler, Coord::DefaultY);
    let id = s.create_mon_sprite(battler, species, x, y);
    s.set_mon_sprite(battler, id);
    s.sprite_mut(controller).data[1] = i16::from(id);
    let sprite = s.sprite_mut(id);
    sprite.data[0] = i16::from(battler); sprite.data[2] = species as i16;
    sprite.palette = battler; sprite.invisible = true; sprite.callback = Callback::Dummy;
    let form = s.mon_form(battler); s.start_image_anim(id, form);
    let ball_result = do_ball(s, battler, kind);
    s.sprite_mut(controller).data[0] = i16::from(ball_result);
}

/// `battler` is the live gActiveBattler at this call boundary. Both original
/// StartSendOutAnim callers establish it before calling, including the flank.
pub fn do_ball(s: &mut impl Services, battler: u8, kind: Kind) -> u8 {
    s.set_doing_animation(true);
    s.set_ball_active(battler, true);
    let task = s.create_task(TaskCallback::DoBall, 5);
    s.set_task_data(task, 1, 0);
    // Native POKEBALL_PLAYER_SENDOUT=0xff, OPPONENT_SENDOUT=0xfe.
    s.set_task_data(task, 2, if kind == Kind::Player {0xff} else {0xfe});
    s.set_task_data(task, 3, i16::from(battler));
    0
}

/// Native task's first invocation only increments data0. No ball sprite exists
/// until a later invocation, irrespective of where the task was allocated.
pub fn task_do_ball(s: &mut impl Services, task: u8) {
    if s.task_data(task, 0) == 0 {s.set_task_data(task, 0, 1); return;}
    let battler = s.task_data(task, 3) as u8;
    let throw = s.task_data(task, 2) as u16;
    let mon = s.party_mon(battler); let item = s.mon_ball(mon); let ball = s.ball_id(item);
    s.load_ball_gfx(ball);
    let id = s.create_ball_sprite(ball, 32, 80, 29);
    s.sprite_mut(id).data[0] = 0x80; s.sprite_mut(id).data[1] = 0;
    s.sprite_mut(id).data[7] = throw as i16;
    if throw == 0xff {
        s.set_target(battler); let sprite = s.sprite_mut(id);
        sprite.x = 48; sprite.y = 70; sprite.callback = Callback::PlayerBallStart;
    } else {
        // This candidate is the two real sendout routes, not unused ball throw.
        assert_eq!(throw, 0xfe);
        let x = s.coord(battler, Coord::X); let y = s.coord(battler, Coord::Y).wrapping_add(24);
        s.set_target(battler); let sprite = s.sprite_mut(id);
        sprite.x = x; sprite.y = y; sprite.data[0] = 0; sprite.callback = Callback::OpponentBallWait;
    }
    s.sprite_mut(id).data[6] = i16::from(battler);
    s.destroy_task(task);
}

/// Native 16-bit fixed point; conversion to u16 occurs BEFORE speed division.
/// A zero speed is original division UB and is outside these real call sites.
pub fn init_linear(sprite: &mut Sprite) {
    let x = i32::from(sprite.data[2]) - i32::from(sprite.data[1]);
    let y = i32::from(sprite.data[4]) - i32::from(sprite.data[3]);
    let speed = sprite.data[0]; assert_ne!(speed, 0);
    let mut dx = i32::from((x.unsigned_abs() << 8) as u16) / i32::from(speed);
    let mut dy = i32::from((y.unsigned_abs() << 8) as u16) / i32::from(speed);
    dx = if x < 0 {dx | 1} else {dx & !1};
    dy = if y < 0 {dy | 1} else {dy & !1};
    sprite.data[1] = dx as i16; sprite.data[2] = dy as i16;
    sprite.data[3] = 0; sprite.data[4] = 0;
}
pub fn linear(sprite: &mut Sprite) -> bool {
    if sprite.data[0] == 0 {return true;}
    let dx = sprite.data[1] as u16; let dy = sprite.data[2] as u16;
    let x = (sprite.data[3] as u16).wrapping_add(dx);
    let y = (sprite.data[4] as u16).wrapping_add(dy);
    sprite.x2 = if dx & 1 != 0 {-(x as i32 >> 8) as i16} else {(x >> 8) as i16};
    sprite.y2 = if dy & 1 != 0 {-(y as i32 >> 8) as i16} else {(y >> 8) as i16};
    sprite.data[3] = x as i16; sprite.data[4] = y as i16;
    sprite.data[0] = sprite.data[0].wrapping_sub(1); false
}
fn update_throw_picture(s: &mut impl Services, id: u8) {
    if s.image_anim_delay(id) == 0 {
        let index = s.image_anim_command(id) as usize;
        s.sprite_mut(id).center_x = [-32,-16,-16,-32,-32,0,0,0][index];
    }
}
fn linear_with_followup(s: &mut impl Services, id: u8, player: bool) {
    if player {update_throw_picture(s, id);}
    if linear(s.sprite_mut(id)) {s.sprite_mut(id).callback = s.sprite(id).followup;}
}
fn arc(s: &mut impl Services, id: u8) -> bool {
    if linear(s.sprite_mut(id)) {return true;}
    let sprite = s.sprite_mut(id); sprite.data[7] = sprite.data[7].wrapping_add(sprite.data[6]);
    let angle = (sprite.data[7] >> 8) as u8; let amplitude = sprite.data[5];
    let y = s.sin(angle, amplitude); s.sprite_mut(id).y2 = s.sprite(id).y2.wrapping_add(y); false
}
pub fn sprite_callback(s: &mut impl Services, id: u8) {
    match s.sprite(id).callback {
        Callback::Dummy|Callback::IdleMon => {},
        Callback::PlayerThrowStart|Callback::OpponentThrowStart => {
            let player = s.sprite(id).callback == Callback::PlayerThrowStart;
            let sprite = s.sprite_mut(id); sprite.data[1] = sprite.x; sprite.data[3] = sprite.y;
            init_linear(sprite); sprite.callback = if player {Callback::PlayerThrowTranslate} else {Callback::LinearTranslate};
            linear_with_followup(s, id, player); // Original immediate callback.
        }
        Callback::PlayerThrowTranslate => linear_with_followup(s, id, true),
        Callback::LinearTranslate => linear_with_followup(s, id, false),
        Callback::FreePlayerLoadMon => {
            let battler = s.sprite(id).data[5] as u8; let palette = s.sprite(id).palette;
            s.free_oam_matrix(id); s.free_sprite_palette(palette); s.destroy_sprite(id);
            s.load_player_mon(battler); let mon_id = s.mon_sprite(battler); s.start_image_anim(mon_id, 0);
        }
        Callback::FreeOpponent => {
            let affine_param = s.sprite(id).affine_param; s.free_opponent_trainer_gfx(affine_param);
            s.sprite_mut(id).tile_num = s.sprite(id).data[5] as u16;
            s.free_oam_matrix(id); s.destroy_sprite(id);
        }
        Callback::WaitBattlerRelease => {
            let mon_id = s.sprite(id).data[1] as u8;
            if !s.affine_anim_ended(mon_id) || s.sprite(mon_id).invisible {return;}
            if s.image_anim_paused(mon_id) {s.set_image_anim_paused(mon_id, false);}
            else if s.image_anim_ended(mon_id) {
                s.sprite_mut(mon_id).callback = Callback::IdleMon;
                s.start_affine(mon_id, Affine::MonNormal); s.sprite_mut(id).callback = Callback::Dummy;
            }
        }
        Callback::PlayerBallStart => {
            let battler = s.sprite(id).data[6] as u8;
            let x = s.coord(battler, Coord::X2);
            let y = s.coord(battler, Coord::YPictureOffset).wrapping_add(24);
            let sprite = s.sprite_mut(id);
            sprite.data[0] = 25; sprite.data[2] = x; sprite.data[4] = y;
            sprite.data[5] = -30; sprite.affine_param = u16::from(battler);
            sprite.data[1] = sprite.x; sprite.data[3] = sprite.y; init_linear(sprite);
            sprite.data[6] = (0x8000 / i32::from(sprite.data[0])) as i16;
            sprite.data[7] = 0; sprite.callback = Callback::PlayerBallArc;
        }
        Callback::PlayerBallArc => {
            let angle = ((s.sprite(id).data[7] >> 8) & 0xff) as u8;
            if (35..80).contains(&angle) {
                if s.sprite(id).affine_param & 0xff00 == 0 {
                    let sprite = s.sprite_mut(id);
                    sprite.data[1] = ((sprite.data[1] / 3) & !1) | (sprite.data[1] & 1);
                    sprite.data[2] = ((sprite.data[2] / 3) & !1) | (sprite.data[2] & 1);
                    s.start_affine(id, Affine::BallSpin25);
                }
                let duration = s.sprite(id).data[0]; linear(s.sprite_mut(id));
                // sBattler is data6: InitArc has replaced it with arc step.
                let sprite = s.sprite_mut(id); sprite.data[7] = sprite.data[7].wrapping_add(sprite.data[6] / 3);
                let angle = ((sprite.data[7] >> 8) & 0xff) as u8; let amplitude = sprite.data[5];
                let y = s.sin(angle, amplitude); let sprite = s.sprite_mut(id);
                sprite.y2 = sprite.y2.wrapping_add(y); sprite.affine_param = sprite.affine_param.wrapping_add(0x100);
                sprite.data[0] = if (sprite.affine_param >> 8) % 3 != 0 {duration} else {duration.wrapping_sub(1)};
                if angle >= 80 {
                    sprite.data[1] = (sprite.data[1].wrapping_mul(3) & !1) | (sprite.data[1] & 1);
                    sprite.data[2] = (sprite.data[2].wrapping_mul(3) & !1) | (sprite.data[2] & 1);
                }
            } else if arc(s, id) {
                let sprite = s.sprite_mut(id); sprite.x = sprite.x.wrapping_add(sprite.x2);
                sprite.y = sprite.y.wrapping_add(sprite.y2); sprite.x2 = 0; sprite.y2 = 0;
                sprite.data[6] = (sprite.affine_param & 0xff) as i16; sprite.data[0] = 0;
                let right = s.position(s.sprite(id).data[6] as u8) == 2;
                s.sprite_mut(id).callback = if s.double() && s.intro_active() && right {Callback::SecondBallWait} else {Callback::ReleaseMon};
                s.start_affine(id, Affine::BallStill);
            }
        }
        Callback::OpponentBallWait => {
            let sprite = s.sprite_mut(id); sprite.data[0] = sprite.data[0].wrapping_add(1);
            if sprite.data[0] > 15 {
                sprite.data[0] = 0;
                let right = s.position(s.sprite(id).data[6] as u8) == 3;
                s.sprite_mut(id).callback = if s.double() && s.intro_active() && right {Callback::SecondBallWait} else {Callback::ReleaseMon};
            }
        }
        Callback::SecondBallWait => {
            let old = s.sprite(id).data[0]; s.sprite_mut(id).data[0] = old.wrapping_add(1);
            if old > 24 {s.sprite_mut(id).data[0] = 0; s.sprite_mut(id).callback = Callback::ReleaseMon;}
        }
        Callback::ReleaseMon => release_mon(s, id),
        Callback::BallEnd => ball_end(s, id),
        _=>unreachable!("callback belongs to another concrete host executor"),
    }
}
fn release_mon(s: &mut impl Services, id: u8) {
    let battler = s.sprite(id).data[6] as u8;
    s.start_image_anim(id, 1);
    let item = s.battler_ball_item(battler); let ball = s.ball_id(item);
    let sprite = s.sprite(id); let x = sprite.x; let y = sprite.y.wrapping_sub(5);
    s.open_particles(x, y, 1, 28, ball);
    let fade_task = s.launch_ball_fade_mon_task(true, battler, 14, ball);
    s.sprite_mut(id).data[0] = i16::from(fade_task); s.sprite_mut(id).callback = Callback::BallEnd;
    if s.in_battle() {
        let mon = s.party_mon(battler); let species = s.species(mon);
        let pan = if s.side(battler) == 0 {-25} else {25};
        let left = s.position(battler) <= 1;
        if left && s.double() && s.intro_active() {
            if s.multi() {if s.is_bgm_playing() {s.stop_bgm();}}
            else {s.set_bgm_volume(128);}
        }
        let wanted = if !s.double() || !s.intro_active() {0} else if left {1} else {2};
        let task = s.create_task(TaskCallback::PlayCry, 3);
        s.set_task_data(task, 0, species as i16); s.set_task_data(task, 1, pan);
        s.set_task_data(task, 2, wanted); s.set_task_mon_handle(task, mon);
        s.set_task_data(task, 15, 0);
    }
    let mon_id = s.mon_sprite(battler);
    s.start_affine(mon_id, Affine::MonEmerge);
    s.animate_sprite(mon_id); // Exact immediate AnimateSprite, not callback.
    s.sprite_mut(mon_id).data[1] = 0x1000;
}
fn ball_end(s: &mut impl Services, id: u8) {
    let battler = s.sprite(id).data[6] as u8; let mon_id = s.mon_sprite(battler);
    s.sprite_mut(mon_id).invisible = false;
    let image_done = s.image_anim_ended(id);
    if image_done {s.sprite_mut(id).invisible = true;}
    let affine_done = s.affine_anim_ended(mon_id);
    if affine_done {s.start_affine(mon_id, Affine::MonNormal);}
    else {let mon = s.sprite_mut(mon_id); mon.data[1] = mon.data[1].wrapping_sub(288); mon.y2 = mon.data[1] >> 8;}
    if image_done && affine_done {
        s.sprite_mut(mon_id).y2 = 0; s.set_doing_animation(false); s.set_ball_active(battler, false);
        s.free_oam_matrix(id); s.destroy_sprite(id);
        if (0..4).all(|b| !s.ball_active(b)) {for ball in 0..12 {s.free_ball_gfx(ball);}}
    }
}
pub fn cry_task(s: &mut impl Services, task: u8) {
    let species = s.task_data(task, 0) as u16; let pan = s.task_data(task, 1) as i8;
    let wanted = s.task_data(task, 2) as u8; let mon = s.task_mon_handle(task);
    match s.task_data(task, 15) {
        1 => {let mode = if s.should_play_normal_cry(mon) {Cry::Normal} else {Cry::Weak}; s.play_cry(species, pan, mode, false); s.destroy_task(task);}
        2 => {s.stop_cry_and_clear_songs(); s.set_task_data(task, 10, 3); s.set_task_data(task, 15, 20);}
        20 => {
            let frames = s.task_data(task, 10);
            if frames == 0 {let mode = if s.should_play_normal_cry(mon) {Cry::Double} else {Cry::WeakDouble}; s.play_cry(species, pan, mode, true); s.destroy_task(task);}
            else {s.set_task_data(task, 10, frames.wrapping_sub(1));}
        }
        3 => {s.set_task_data(task, 10, 6); s.set_task_data(task, 15, 30);}
        30 | 31 => {
            if s.task_data(task, 15) == 30 {
                let frames = s.task_data(task, 10);
                if frames != 0 {s.set_task_data(task, 10, frames.wrapping_sub(1)); return;}
                s.set_task_data(task, 15, 31);
            }
            if !s.is_cry_playing_or_clear_songs() {
                s.stop_cry_and_clear_songs(); s.set_task_data(task, 10, 3); s.set_task_data(task, 15, 32);
            }
        }
        32 => {
            let frames = s.task_data(task, 10);
            if frames != 0 {s.set_task_data(task, 10, frames.wrapping_sub(1)); return;}
            let mode = if s.should_play_normal_cry(mon) {Cry::Normal} else {Cry::Weak};
            s.play_cry(species, pan, mode, true); s.destroy_task(task);
        }
        _ => {
            let delay = s.task_data(task, 8);
            if delay < 3 {s.set_task_data(task, 8, delay.wrapping_add(1));}
            else {s.set_task_data(task, 15, i16::from(wanted) + 1);}
        }
    }
}

/// ShouldPlayNormalMonCry → GetHPBarLevel → GetScaledHPFraction. Query live
/// mon fields at each cry play; a cached shiny/healthy fact is insufficient.
/// Pixel rounding matters: e.g. 51/100 is yellow (24/48), hence a WEAK cry.
pub fn should_play_normal_cry(raw_status: u32, hp: u16, max_hp: u16) -> bool {
    if raw_status & 0x0fff != 0 {return false;}
    let hp=hp as i16; let max_hp=max_hp as i16;
    if hp==max_hp {return true;}
    assert_ne!(max_hp,0,"original non-full GetScaledHPFraction divisor");
    // The source's minimum1 for positive hp cannot cross the yellow threshold.
    let pixels=(i32::from(hp)*48/i32::from(max_hp)) as u8;
    pixels>24
}
