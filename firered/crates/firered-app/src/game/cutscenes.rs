use super::*;

impl FireRedGame {
    /// The cutscene clock: the next step runs once the field is quiet again
    /// (no movement in flight, no box up) — `waitmovement` + `closemessage`.
    pub(super) fn tick_cutscene(&mut self) {
        if let Some((map,local_id))=&self.native_movement_programs.cutscene_wait {
            if self.object_movement_pending(map,*local_id) {return;}
            self.native_movement_programs.cutscene_wait=None;
        }
        // The queue holds while a *waited-on* walk runs or a box is up — the
        // ROM's `waitmovement` only waits for the object it names, so an
        // un-waited `applymovement` does not stop the next step.
        if self.movements.iter().any(|t| t.waited)
            || self.dialogue.is_some()
            || self.scene_door.is_some()
            || self.cutscene_delay > 0
        {
            return;
        }
        let Some(mut cs) = self.cutscene.take() else {
            return;
        };
        if cs.map != self.map.name() {
            return; // a warp moved on; the scene is dropped
        }
        let Some(step) = cs.steps.pop_front() else {
            return;
        };
        match step {
            CutsceneStep::Move { who, label, wait } => {
                self.start_movement(who.as_deref(), label);
                if wait {
                    // `waitmovement 0` (the macro's default): the scene does
                    // not go on until the object finishes. The flag rides the
                    // task, and `tick_cutscene` holds the queue while any task
                    // still has it set.
                    self.native_movement_programs.cutscene_wait=Some((self.map.name().to_string(),self.last_movement_local_id));
                    if let Some(i) = self.object_movement_task(self.map.name(), self.last_movement_local_id) {
                        self.movements[i].waited = true;
                    }
                }
            }
            CutsceneStep::Say(text) => {
                let p = self.player_name.clone();
                let r = self.rival_name.clone();
                self.dialogue = Some(Dialogue::with_names(text, &p, &r));
            }
            CutsceneStep::Se(name) => {
                if let Some(id) = firered_data::sfx::id_of(name) {
                    self.sfx.play(id);
                }
            }
            CutsceneStep::Bgm(name) => {
                if let Some(id) = firered_data::sfx::id_of(name) {
                    self.sfx.bgm(id);
                }
            }
            CutsceneStep::Fanfare(name) => {
                // `playfanfare`: the same cue the item pickups ring
                // (`SfxSource::PlayFanfare`). `MUS_OBTAIN_KEY_ITEM` is the
                // key-item jingle; the port falls back to the plain item one
                // when the name is not in its table.
                let id = firered_data::sfx::id_of(name)
                    .or_else(|| firered_data::sfx::id_of("MUS_OBTAIN_ITEM"));
                if let Some(id) = id {
                    self.sfx.fanfare(id);
                }
            }
            CutsceneStep::Wait(who) => {
                let local_id = match who {
                    None => self.last_movement_local_id,
                    Some(handle) => self.local_id_number(&handle)
                        .or_else(|| self.live_scene_object(&handle).map(|i| self.npcs[i].local_id_num)).unwrap_or(0),
                };
                self.native_movement_programs.cutscene_wait=Some((self.map.name().to_string(),local_id));
                if let Some(i) = self.object_movement_task(self.map.name(), local_id) {
                    self.movements[i].waited = true;
                }
            }
            CutsceneStep::Delay(n) => self.cutscene_delay = n,
            CutsceneStep::Door { x, y, open } => {
                self.scene_door = Some(SceneDoor { x, y, opening: open, frame: 0, hold: false });
            }
            // The port's own scenes lock the camera the same way the scripts do
            // (`special SpawnCameraObject` / `RemoveCameraObject`, M757): the
            // object appears on the player's tile and the camera follows it.
            CutsceneStep::CameraLock(true) => self.spawn_camera_object(),
            CutsceneStep::CameraLock(false) => self.remove_camera_object(),
            CutsceneStep::Add(handle) => {
                self.add_object(&handle);
                self.center_camera();
            }
            CutsceneStep::Credits => self.start_credits_roll(),
            CutsceneStep::Ask(text, action) => {
                self.pending_choice = Some(action);
                self.dialogue = Some(Dialogue::with_choice(&text, &["YES", "NO"]));
            }
            CutsceneStep::Remove(handle) => self.remove_object(&handle),
            CutsceneStep::Flag(flag) => {
                if let Some(name) = flag.strip_prefix("hidden:") {
                    // The old "hide this object" spelling: the marker *is* the
                    // flag, so it goes to the flag layer now.
                    self.set_flag(name);
                } else {
                    self.set_flag(&flag);
                }
            }
            CutsceneStep::SetVar(name, value) => self.vars.set(name, value),
            CutsceneStep::Place { who, x, y, facing } => self.place_npc(&who, x, y, facing),
        }
        if !cs.steps.is_empty() {
            self.cutscene = Some(cs);
        }
    }

}

/// One step of a hand-written cutscene (M560). The ROM's scenes are chains
/// of `msgbox` / `applymovement` + `waitmovement` / `removeobject` /
/// `setflag`, so the port runs them off this queue: a step is taken when
/// nothing is moving and no box is up, which is `waitmovement`'s own rule.
pub(crate) enum CutsceneStep {
    /// `applymovement`: `who` is the object's script label, `None` the
    /// player. `wait` is the `waitmovement 0` that follows it — and
    /// [`CutsceneStep::Wait`] is the one that names an object.
    Move { who: Option<String>, label: &'static str, wait: bool },
    /// `waitmovement <object>` (asm/macros/event.inc:616-628): block until
    /// *that* object's walk is over. `None` is the macro's `0`
    /// (`LOCALID_NONE`: the last object an `applymovement` moved).
    Wait(Option<String>),
    /// `msgbox … MSGBOX_YESNO` behind a walk: the box opens only once the
    /// movement before it is over (the museum turns the player to its counter
    /// first, `PewterCity_Museum_1F/scripts.inc:34-56`).
    Ask(String, ChoiceAction),
    /// `msgbox …` — blocks until the box is closed.
    Say(&'static str),
    /// `playse`.
    Se(&'static str),
    /// `playbgm` (the follow-me jingles).
    Bgm(&'static str),
    /// `playfanfare` (the item jingles: `MUS_OBTAIN_KEY_ITEM` for the shoes).
    Fanfare(&'static str),
    /// `delay N` — exactly N frames (`ScrCmd_delay`). The credits scene's
    /// beats are timed to the music this way (105, 100, 160, …).
    Delay(u32),
    /// `opendoor x, y` / `closedoor x, y` **plus** its `waitdooranim`
    /// (src/scrcmd.c:2119-2160): a door animation with no warp behind it, and
    /// the queue holds until the 16-frame stage is over.
    Door { x: i32, y: i32, open: bool },
    /// `special SpawnCameraObject` / `RemoveCameraObject`: park / release the
    /// field camera for the rest of the scene.
    CameraLock(bool),
    /// `addobject <object>`: put an object that the map spawns hidden onto the
    /// field (the credits rival / Oak appear at the door this way).
    Add(String),
    /// `removeobject` (by the object's script label or localId).
    Remove(String),
    /// `special DoCredits` (src/credits.c): start the staff roll. The scene
    /// ends here — the credits screen owns the frame from the next tick.
    Credits,
    /// `setflag`.
    Flag(String),
    /// `setvar`.
    SetVar(&'static str, u16),
    /// `setobjectxyperm` + `setobjectmovementtype` + `addobject`: put the
    /// object on a tile mid-scene (the lab's Oak steps out of the doorway onto
    /// his desk this way — the ROM's `removeobject` + `setobjectxyperm` pair,
    /// scripts.inc:203-207).
    Place { who: String, x: i32, y: i32, facing: Direction },
}

/// A running cutscene: its steps and the map it started on (a warp ends it).
pub(crate) struct Cutscene {
    pub(super) steps: std::collections::VecDeque<CutsceneStep>,
    pub(super) map: String,
}

impl Cutscene {
    #[cfg(test)]
    pub fn remaining(&self) -> usize {
        self.steps.len()
    }
}
