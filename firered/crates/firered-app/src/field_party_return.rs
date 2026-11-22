//! Shared original local-field reconstruction after a native Party callback.
use super::*;
use crate::fade::{FadeColor, PaletteFade, WeatherFadeIn};

pub(super) struct FieldReturn {
    pub(super) state: u8,
    pub(super) fade: Option<PaletteFade>,
    pub(super) weather: Option<WeatherFadeIn>,
    pub(super) weather_main_ready: bool,
    pub(super) weather_fading_in: bool,
    pub(super) weather_coefficient: u8,
    pub(super) visible: (u8, u8),
    return_task: Option<ReturnTask>,
}

enum ReturnKind { ContinueScript(ScriptEngine), WarpExit }
struct ReturnTask {
    kind: ReturnKind,
    task: Option<u8>,
    completed: bool,
}

pub(super) fn reset_field_palette_projection(game: &mut FireRedGame) {
    // The original has one gPaletteFade. The port's script/field shortcuts
    // must relinquish that state when the native loader resets it; otherwise
    // a completed script FADE_TO_BLACK would blend the restored map twice.
    // Party/return drawing remains owned by its independently published
    // palette, so clearing the retired projection cannot expose the field.
    game.screen_fade = None;
    game.field_fade_in = None;
    game.fade_level = 0.0;
    game.fade_color = (0.0, 0.0, 0.0);
}


impl FieldReturn {
    // ResumeMap and the two field tileset transfers can span additional
    // physical VBlanks inside one CB2_ReturnToFieldLocal invocation.
    pub(super) fn loader_hold(state: u8, map: &str) -> u8 {
        let ordinary: u8 = match state { 0 => 3, 2 => 4, _ => return 0 };
        // In these interiors each synchronous loader finishes one VBlank
        // earlier. The play clock distinguishes both holds from CB2s. The
        // shorter spans also survive delayed confirmation and renamed offers.
        match map {
            "Route2_House" | "CeruleanCity_House3" | "UndergroundPath_NorthEntrance"
                | "Route18_EastEntrance_2F" => ordinary - 1,
            _ => ordinary,
        }
    }
    /// CB2_ReturnToFieldContinueScript uses FieldCB_ContinueScript, with no
    /// map-music restart. The field script remains in its native predicate.
    pub(super) fn continue_script_without_music(caller:ScriptEngine)->Self {
        Self {return_task:Some(ReturnTask {kind:ReturnKind::ContinueScript(caller),task:None,completed:false}),..Self::new()}
    }
    /// CB2_ReturnToFieldFromDiploma / FieldCB_WarpExitFadeFromBlack. The
    /// designer stands on an ordinary floor: its priority10 ExitNonDoor
    /// freezes, waits for weather, unfreezes and unlocks, without Enable.
    pub(super) fn diploma()->Self {
        Self {return_task:Some(ReturnTask {kind:ReturnKind::WarpExit,task:None,completed:false}),..Self::new()}
    }
    pub(super) fn continue_script_task_id(&self)->Option<u8> {
        self.return_task.as_ref().and_then(|c|c.task)
    }
    fn run_return_task(&mut self,game:&mut FireRedGame,id:u8) {
        let Some(continuation)=self.return_task.as_mut() else {return;};
        if continuation.task!=Some(id) {
            game.note_script_gap("Field-return task does not own this return");
            return;
        }
        if matches!(continuation.kind,ReturnKind::WarpExit)
            && game.native_field_tasks.pool.slots[usize::from(id)].data[0]==0 {
            game.freeze_field_item_objects();
            game.script_lock=true;
            game.native_field_tasks.pool.slots[usize::from(id)].data[0]=1;
            return;
        }
        // FieldFadeTransitionBackgroundEffectIsFinished observes the old
        // weather/forest state, before the priority80 task updates it.
        if self.weather_fading_in || game.warp_anim.as_ref().is_some_and(|w|w.forest.is_some()) {return;}
        game.native_field_tasks.pool.destroy(id);
        continuation.task=None;
        continuation.completed=true;
        match continuation.kind {
            ReturnKind::ContinueScript(caller)=>{
                game.script_lock=true;
                if caller==ScriptEngine::Native {game.native_script_enable();}
            }
            ReturnKind::WarpExit=>{game.unfreeze_npcs();game.script_lock=false;}
        }
    }
    pub(super) fn step(&mut self, game: &mut FireRedGame) -> bool {
        self.step_inner(game,None,false,false)
    }
    /// Deleter's caller never stopped ScriptContext: the owner polls it
    /// before this RunTasks boundary. Run any tasks that bytecode created.
    pub(super) fn step_running_script(&mut self, game: &mut FireRedGame) -> bool {
        self.step_inner(game,None,false,true)
    }
    /// CB2_FadeFromPartyMenu / Task_PartyMenuWaitForFade: no music restart,
    /// resume the script only after the priority-10 weather-fade gate.
    pub(super) fn step_party(&mut self, game: &mut FireRedGame) -> bool {
        self.step_inner(
            game,
            Some(&mut |game: &mut FireRedGame| {
                game.script_lock = false;
                if game
                    .script_run
                    .as_ref()
                    .is_some_and(|run| run.engine == super::ScriptEngine::Native)
                {
                    game.native_script_enable();
                }
            }),
            false,
            false,
        )
    }
    /// item_use.c's FieldCB2_UseItemFromField / Task_ItemUseWaitForFade.
    /// This callback neither starts music nor resumes a stopped script.
    pub(super) fn step_item(&mut self, game: &mut FireRedGame) -> bool {
        self.step_inner(game,None,true,false)
    }
    /// MapPostLoadHook_ReturnToShopMenu starts no music/ContinueScript task.
    /// Its task8 callback runs before WeatherInit/Main80 and sprite callbacks.
    pub(super) fn step_shop(&mut self, game:&mut FireRedGame, mut on_ready:impl FnMut(&mut FireRedGame))->bool {
        self.step_inner(game,Some(&mut on_ready),false,false)
    }
    /// FieldCallback_PrepareFadeInFromMenu / Task_FieldMoveWaitForFade has
    /// the same priority8 weather gate, without a music or script-resume task.
    pub(super) fn step_field_move(&mut self, game:&mut FireRedGame, mut on_ready:impl FnMut(&mut FireRedGame))->bool {
        self.step_inner(game,Some(&mut on_ready),false,false)
    }
    fn step_inner(&mut self, game:&mut FireRedGame, mut shop_ready:Option<&mut dyn FnMut(&mut FireRedGame)>, item:bool, running_script:bool)->bool {
        let shop=shop_ready.is_some();
        let returning = self;
        match returning.state {
            // ReturnToFieldLocal states0..4, overworld.c1936. Actual engine
            // field objects/scripts/camera/tiles are rebuilt; resource work
            // remains the existing host renderer's projection, not ARM VRAM.
            0 => {
                let map = game.map.name().to_string();
                // ResumeMap calls ResetPaletteFade. Retire the former script
                // fade projection here; this owner still publishes black
                // until FieldCB starts the field's own palette fade.
                reset_field_palette_projection(game);
                // ResumeMap's ResetTasks retires the former forest task.
                // Local return never creates a new forest preview. The port
                // stores that task inside its warp presentation context.
                if let Some(warp) = &mut game.warp_anim {
                    warp.forest = None;
                }
                game.return_field_tileset_copies.clear();
                // ReturnToFieldLocal: InitOverworldBgs before ResumeMap.
                game.native_init_field_message_box();
                game.native_field_tasks.reset();
                // ResetTasks retires the former Task_ScriptMovement. New
                // movements created by the on_resume script below survive.
                game.movements.clear();
                game.reset_field_sprites();
                game.run_map_script_now(&map, "on_resume");
                game.recreate_field_object_sprites();
                game.run_map_script_now(&map, "on_return_to_field");
                game.init_field_camera_helper();
                game.seed_return_ground_effects();
                game.camera_locked = false;
                game.center_camera();
                game.camera.update(0.0);
            }
            1 => {}
            2 => {
                game.reset_return_field_tilesets();
                game.flash_screen.load(game.flash_screen.level);
                game.set_help_context_for_map();
            }
            3 => {
                // FieldCB_ContinueScriptHandleMusic, field_fadetransition.c155.
                if item {
                    game.freeze_field_item_objects();
                    game.script_lock = true;
                    game.quest_log_field.disable_stairs = false;
                } else if !shop && returning.return_task.as_ref().is_none_or(|t|matches!(t.kind,ReturnKind::WarpExit)) {game.play_special_map_music();}
                returning.weather = WeatherFadeIn::for_weather(crate::field_weather::weather_name(
                    game.field_weather,
                ));
                // FadeScreen(FADE_FROM_BLACK) chooses ONE palette processor.
                // Weather palettes use fadeScreenCounter, without starting
                // BeginNormalPaletteFade (field_weather.c735-754).
                returning.fade = returning
                    .weather
                    .is_none()
                    .then(|| PaletteFade::begin(0, 16, 0, FadeColor::Black, false));
                returning.weather_fading_in = true;
                if let Some(continuation)=&mut returning.return_task {
                    game.script_lock=true;
                    let function=match continuation.kind {
                        ReturnKind::ContinueScript(_)=>crate::field_tasks::Function::ContinueScript,
                        ReturnKind::WarpExit=>{
                            game.quest_log_field.disable_stairs=false;
                            crate::field_tasks::Function::ExitNonDoor
                        },
                    };
                    continuation.task=Some(game.native_field_tasks.pool.create(function,10));
                }
            }
            4 => {} // Return TRUE / install field VBlank and CB2_Overworld.
            _ => {
                // RunTasks: Task_ContinueScript (priority10) observes the
                // weather palProcessingState before WeatherInit/Main (80).
                // Ordinary callers stopped the VM. A running-script caller
                // already polled its palette before this task boundary.
                let continue_script = !returning.weather_fading_in
                    && (item || shop || game
                        .warp_anim
                        .as_ref()
                        .is_none_or(|warp| warp.forest.is_none()));
                let task_backed=returning.return_task.is_some();
                if continue_script && !task_backed {
                    if let Some(callback)=shop_ready.as_mut() {callback(game);}
                    if item {
                        game.unfreeze_npcs();
                        game.script_lock = false;
                    }
                    if running_script {
                        if game.script_run.as_ref().is_some_and(|run|run.engine==super::ScriptEngine::Native) {
                            game.native_script_enable();
                        }
                        game.script_overlay = None;
                    }
                }
                if task_backed {
                    game.tick_native_field_tasks_with_return_task(|game,id|
                        returning.run_return_task(game,id));
                } else if running_script { game.tick_native_field_tasks(); }
                if !returning.weather_main_ready {
                    // StartWeather created Task_WeatherInit in ResumeMap.
                    // FadeScreen made readyForInit TRUE. Changing its task
                    // pointer does not recursively execute WeatherMain.
                    returning.weather_main_ready = true;
                } else if returning.weather_fading_in {
                    if let Some(weather) = &mut returning.weather {
                        // The helper returns the preceding visible value;
                        // its advanced counter is this callback's CPU palette.
                        returning.weather_coefficient = weather.tick().saturating_sub(1);
                        if !weather.active() {
                            returning.weather_fading_in = false;
                        }
                    } else if returning.fade.as_ref().is_none_or(|fade| !fade.active()) {
                        // FadeInScreenWithWeather's ordinary-palette branch
                        // observes the old gPaletteFade.active at priority80,
                        // before UpdatePaletteFade later in this callback.
                        returning.weather_fading_in = false;
                    }
                }
                if returning.weather.is_none() {
                    returning.weather_coefficient = 0;
                }
                // OverworldBasic keeps AnimateSprites and camera/arrival
                // callbacks running while ContinueScript waits for weather.
                // Include the final enabling callback; the VM starts next CB.
                game.tick_restored_field_sprites();
                // OverworldBasic's UpdatePaletteFade follows RunTasks and
                // the sprite/camera/OAM tail. Do not use its newly inactive
                // result as this callback's ContinueScript predicate.
                if let Some(fade) = &mut returning.fade {
                    fade.tick();
                }
                // Native tileset callbacks queue real graphics after the
                // palette tail. Field VBlank transfers them on the next CB.
                game.queue_return_field_tileset_copies();
                if continue_script && !shop && !item && !running_script && !task_backed {
                    if game.script_run.as_ref().is_some_and(|run|run.engine==super::ScriptEngine::Native) {
                        game.native_script_enable();
                    }
                    game.script_overlay = None;
                }
                return returning.return_task.as_ref().map_or(continue_script,|c|c.completed);
            }
        }
        returning.state += 1;
        false
    }
    pub(super) fn new() -> Self {
        Self {state:0,fade:None,weather:None,weather_main_ready:false,
            weather_fading_in:false,weather_coefficient:16,visible:(16,16),return_task:None}
    }
    pub(super) fn vblank(&mut self,game:&mut FireRedGame) {
        if self.state>=5 {
            game.publish_return_field_tileset_copies();
            let weather=self.weather_coefficient;
            self.visible=self.fade.as_ref().map_or((weather,weather),|f|
                (f.bg_coeff().max(weather),f.obj_coeff().max(weather)));
        }
    }
}

impl FireRedGame {
    /// FreezeObjectEvents excludes the player and preserves active held moves.
    pub(super) fn freeze_field_item_objects(&mut self) {
        for owner in self.object_slots.into_iter().flatten() {
            if owner != ObjectSlotOwner::Player { self.freeze_object_animation(owner); }
        }
    }
}
