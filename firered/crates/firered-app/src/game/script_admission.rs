use super::*;

#[cfg(target_os = "none")]
#[derive(Clone, Copy)]
struct CachedOnFrameRow {
    var_code: Option<u16>,
    var_str: &'static str,
    const_val: Option<u16>,
    val_str: &'static str,
    dest: &'static str,
}

#[cfg(target_os = "none")]
struct CachedOnFrameMap {
    map_ptr: usize,
    map_len: usize,
    use_fallback: bool,
    authored: bool,
    label: &'static str,
    row_count: u8,
    rows: [CachedOnFrameRow; 8],
}

#[cfg(target_os = "none")]
impl CachedOnFrameMap {
    const EMPTY_ROW: CachedOnFrameRow = CachedOnFrameRow {
        var_code: None,
        var_str: "",
        const_val: None,
        val_str: "",
        dest: "",
    };
    const fn empty() -> Self {
        Self {
            map_ptr: 0,
            map_len: 0,
            use_fallback: false,
            authored: false,
            label: "",
            row_count: 0,
            rows: [Self::EMPTY_ROW; 8],
        }
    }
}

#[cfg(target_os = "none")]
static ON_FRAME_MAP_CACHE: std::sync::Mutex<CachedOnFrameMap> =
    std::sync::Mutex::new(CachedOnFrameMap::empty());

impl FireRedGame {
    /// Start the object script of `label` when the executor can run it whole
    /// (M565). Returns false for anything else, and the caller keeps its
    /// hand-written line: a half-executed scene would be worse than the one
    /// line the port shows today.
    pub(super) fn start_object_script(&mut self, label: &str, owner: Option<usize>) -> bool {
        if self.script_run.is_some() || (!firered_data::object_scripts::is_runnable_without_link(label) && !self.studio.scene_draft.as_ref().is_some_and(|draft|draft.branches.contains_key(label))) {
            return false;
        }
        if let Some(i) = owner {
            self.select_object_event(i);
            if let Some(npc) = self.npcs.get(i) {
                self.vars.set("VAR_LAST_TALKED", npc.local_id_num);
                self.last_talked_object = Some(if npc.local_id_num != 0 {npc.local_id_num.to_string()}else{npc.script.clone()});
            }
        }
        if !self.studio.scene_draft.as_ref().is_some_and(|draft|draft.branches.contains_key(label))
            && self.try_native_field_interaction(label,owner) {return true;}
        self.start_script(label, owner)
    }

    pub(super) fn start_authored_event_script(&mut self, label: &str) -> bool {
        let instance=self.studio.scene_draft.as_ref().is_some_and(|draft|draft.branches.contains_key(label));
        if !instance && !firered_data::object_scripts::get(label)
            .or_else(|| firered_data::object_scripts::get_trigger(label))
            .is_some_and(|script| script.runnable) { return false; }
        self.start_script(label, None)
    }

    /// A label the corpus does not carry: the miss is named here (once per
    /// label) instead of failing silently. A `msgbox`/`message` text (M742)
    /// ends the run where the box would have opened; an `applymovement`
    /// sequence (M746) is dropped. `verify_script_coverage.py` is the
    /// permanent record; this is the runtime's own, for a label that reached
    /// the field anyway.
    pub(super) fn note_script_gap(&mut self, label: &str) {
        if self.script_gaps.iter().any(|g| g == label) {
            return;
        }
        self.script_gaps.push(label.to_string());
        #[cfg(debug_assertions)]
        eprintln!("script gap: `{label}` is not in the corpus");
    }

    /// Start any compiled script — object event or coord/bg trigger (M579).
    /// The runner resolves whichever table carries the label
    /// (`script_for`), so the tower's entry trigger and battle rows run the
    /// same way an object's script does.
    pub(super) fn start_script(&mut self, label: &str, owner: Option<usize>) -> bool {
        let draft_entry=self.studio.scene_draft.as_ref().is_some_and(|draft|draft.branches.contains_key(label));
        if self.script_run.is_some()
            || (!draft_entry && firered_data::object_scripts::get(label).is_none()
                && firered_data::object_scripts::get_trigger(label).is_none())
        {
            return false;
        }
        // `ScriptContext_SetupScript` (src/script.c:347-351) clears the
        // walk-away state with every new script: both belong to one box.
        if !self.immediate_script_context {
            self.msgbox_cancelable = false;
            self.msgbox_walkaway_disabled = false;
            self.native_script.input.setup();
        }
        self.reset_script_debug_progress();
        if let Some(npc) = owner.and_then(|i|self.npcs.get(i)) {
            self.last_talked_object = Some(if npc.local_id_num != 0 {npc.local_id_num.to_string()} else {npc.script.clone()});
            self.vars.set("VAR_LAST_TALKED",npc.local_id_num);
        }
        if !self.immediate_script_context {self.script_lock=true;}
        self.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: if draft_entry{studio_scene_preview::DRAFT_LABEL.to_string()}else{label.to_string()},
            owner,
            frames: vec![(label.to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        if !self.cb1_script_setup_only { self.tick_script_run_budget(SCRIPT_SANITY_CMDS); }
        true
    }

    /// Start a run at one *entry label* inside a compiled root (M586): a map
    /// script's `ON_FRAME_TABLE` rows name blocks of the table label's own
    /// closure (`map_script_2 VAR, VALUE, DEST`), and the executor resolves
    /// sub-labels inside the root's statement map.
    pub(super) fn start_script_at(&mut self, root: &str, entry: &str, owner: Option<usize>) -> bool {
        if self.script_run.is_some() {
            return false;
        }
        let Some(script) = firered_data::object_scripts::get(root)
            .or_else(|| firered_data::object_scripts::get_trigger(root))
        else {
            return false;
        };
        if !script.stmts.contains_key(entry) {
            return false;
        }
        // `ScriptContext_SetupScript`'s own reset (src/script.c:347-351).
        self.msgbox_cancelable = false;
        self.msgbox_walkaway_disabled = false;
        if !self.immediate_script_context { self.native_script.input.setup(); }
        self.reset_script_debug_progress();
        if let Some(npc) = owner.and_then(|i|self.npcs.get(i)) {
            self.last_talked_object = Some(if npc.local_id_num != 0 {npc.local_id_num.to_string()} else {npc.script.clone()});
            self.vars.set("VAR_LAST_TALKED",npc.local_id_num);
        }
        if !self.immediate_script_context {self.script_lock=true;}
        self.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: root.to_string(),
            owner,
            frames: vec![(entry.to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        if !self.cb1_script_setup_only { self.tick_script_run_budget(SCRIPT_SANITY_CMDS); }
        true
    }


    /// Whether `map`'s `tag` script may run from data (see
    /// [`Self::MAP_SCRIPTS_HAND_WRITTEN`]).
    pub(super) fn map_script_wired(map: &str, tag: &str) -> bool {
        if firered_data::object_scripts::is_authored_map_hook(map,tag) {return true;}
        if map=="FourIsland_IcefallCave_1F" {return true;}

        if map == "TrainerTower_Lobby" && matches!(tag,
            "on_transition" | "on_load" | "on_resume" | "on_frame" | "on_return_to_field") {
            return true;
        }
        // Floor and roof callbacks run from native data; Lobby has left
        // the hand-written table. Elevator wiring remains separate.
        if matches!(tag, "on_transition" | "on_resume" | "on_frame") && matches!(map,
            "TrainerTower_1F" | "TrainerTower_2F" | "TrainerTower_3F" | "TrainerTower_4F"
            | "TrainerTower_5F" | "TrainerTower_6F" | "TrainerTower_7F" | "TrainerTower_8F"
            | "TrainerTower_Roof") {
            return true;
        }
        // The tower's own scripts are shared by a whole family of maps
        // (`TrainerTower_OnResume` / `_OnFrame` live in the floors' data), so
        // only that entry covers a family. A town scene must not suppress
        // its unrelated interiors (including Icefall Cave's own callbacks).
        !Self::MAP_SCRIPTS_HAND_WRITTEN.iter().any(|(m, _)| {
            (map == *m || (*m == "TrainerTower" && map.starts_with("TrainerTower_")))
                && matches!(
                    tag,
                    "on_frame"
                        | "on_load"
                        | "on_transition"
                        | "on_resume"
                        | "on_return_to_field"
                        | "on_warp_into_map"
                )
        })
    }

    /// Where a `setrespawn HEAL_LOCATION_*` wakes the player up: the heal
    /// table's centre map with the ROM's own tile for it
    /// (`SetWhiteoutRespawnWarpAndHealerNpc`, src/heal_location.c:80-120 —
    /// the default is (7, 4); the player's house, Indigo Plateau, One Island's
    /// centre and the Trainer Tower lobby each have their own).
    pub(super) fn heal_location_spawn(&self, token: &str) -> Option<(String, i32, i32)> {
        let id = token.trim_start_matches("HEAL_LOCATION_");
        let table = firered_data::heal_locations::table();
        let entry = table.get(id)?;
        let center = entry.center.clone()?;
        let (x, y) = entry.respawn.unwrap_or((entry.x, entry.y));
        Some((center, x, y))
    }

    /// The localId a template-writing command names. `VAR_LAST_TALKED` is the
    /// object the script was started from — the only handle that cannot be
    /// read off the token itself.
    pub(super) fn template_target(&self, token: &str, owner: Option<usize>) -> Option<String> {
        if token == "VAR_LAST_TALKED" || token.is_empty() {
            return match self.script_object_arg(token,owner) {
                ScriptObject::Npc(i)=>self.npcs.get(i).and_then(|n|n.local_id.clone()),
                _=>None,
            };
        }
        if self.events.objects.iter().any(|o| o.local_id.as_deref() == Some(token)) {
            return Some(token.to_string());
        }
        // A native named local ID absent from a replacement event list must
        // not alias an unrelated authored object occupying the same row.
        if token.starts_with("LOCALID_") && self.studio.map_events.contains_key(self.map.name()) {
            return None;
        }
        let number = self.local_id_number(token)? as u8;
        // Resolve template IDs from this map's templates, not old live NPCs:
        // OnTransition has loaded the new templates before spawning objects.
        self.events.objects.iter().enumerate()
            .find(|(i,_)| *i + 1 == number as usize)
            .and_then(|(_,o)| o.local_id.clone())
    }

    /// `SetObjEventTemplateCoords` / `SetObjEventTemplateMovementType`
    /// (src/overworld.c:438-478): both scan the template list for the localId
    /// and write it. The port's template list is the map it just loaded
    /// (`self.events` — the loader puts the map's own data in place before the
    /// map's `OnTransition` runs, our own order too), and the spawn right after
    /// the script spends the write. A localId the map does not have is a write
    /// into nothing, like the ROM's scan that finds no row.
    pub(super) fn record_template_write(&mut self, local_id: &str, write: ObjectTemplateWrite) {
        if !self
            .events
            .objects
            .iter()
            .any(|o| o.local_id.as_deref() == Some(local_id))
        {
            return;
        }
        let map = self.map.name().to_string();
        let local = local_id.to_string();
        self.object_template_writes
            .retain(|(m, l, w)| !(m == &map && l == &local && std::mem::discriminant(w) == std::mem::discriminant(&write)));
        let local_num = self.events.objects.iter().position(|o| o.local_id.as_deref() == Some(local_id))
            .map(|i| (i + 1) as u8).expect("checked template local ID");
        self.write_native_object_template(local_num, &write);
        self.object_template_writes.push((map, local, write));
    }

    pub(super) fn native_template_local_id(&self, token: &str, owner: Option<usize>) -> Option<u8> {
        if token == "VAR_LAST_TALKED" || token.is_empty() {
            return owner.and_then(|i| self.npcs.get(i)).map(|n| n.local_id_num as u8)
                .or_else(|| (token == "VAR_LAST_TALKED").then(|| self.vars.get(token) as u8));
        }
        firered_data::local_ids::number_of(token)
            .or_else(|| token.strip_prefix("0x").and_then(|n| u16::from_str_radix(n, 16).ok()))
            .or_else(|| token.parse::<u16>().ok())
            .or_else(|| token.starts_with("VAR_").then(|| self.vars.get(token)))
            .map(|n| n as u8)
    }

    pub(super) fn write_native_object_template(&mut self, local_id: u8, write: &ObjectTemplateWrite) {
        match write {
            ObjectTemplateWrite::Position(x, y) => {
                self.object_templates.set_coordinates(local_id, *x as i16, *y as i16);
            }
            ObjectTemplateWrite::Movement(name) => {
                if let Some(value) = firered_data::object_templates::movement_type_number(name) {
                    self.object_templates.set_movement_type(local_id, value);
                } else { self.note_script_gap(&format!("native_template_movement_{name}")); }
            }
        }
    }

    /// `DoPokemonLeagueLightingEffect` (src/field_specials.c:2133-2158): arm
    /// the room's lighting task — unless `FLAG_TEMP_3` is up, in which case
    /// the ROM takes the cancel branch instead (the room is being left; the
    /// final palette goes back once the room's own `FLAG_TEMP_4` says the
    /// fade is over).
    pub(super) fn start_league_lighting(&mut self) {
        let champion_room = league_room_is_champion_room(self.map.name());
        if self.flags.get("FLAG_TEMP_3") == Some(true) {
            self.league_lighting = Some(LeagueLighting::Cancelling { champion_room });
            return;
        }
        let timer = league_timers(champion_room)[0];
        self.league_lighting_bank7 = Some((champion_room, 0));
        self.league_lighting = Some(LeagueLighting::Running {
            champion_room,
            timer,
            step: 0,
        });
    }

    /// One frame of the lighting task. `Task_RunPokemonLeagueLightingEffect`
    /// only spends its timer while the field is calm —
    /// `!gPaletteFade.active && FlagGet(FLAG_TEMP_2) != FALSE &&
    /// FlagGet(FLAG_TEMP_5) != TRUE && gGlobalFieldTintMode !=
    /// QL_TINT_BACKUP_GRAYSCALE` (:2161-2165). The cancel branch waits for
    /// `FLAG_TEMP_4` (:2189-2201), loads the unlocked-door cyan palette
    /// (`sChampionRoomLightingPalettes[8]` / `sEliteFourLightingPalettes[11]`),
    /// and destroys the task.
    pub(super) fn tick_league_lighting(&mut self) {
        let Some(state) = self.league_lighting.take() else {
            return;
        };
        match state {
            LeagueLighting::Running {
                champion_room,
                timer,
                step,
            } => {
                let calm = self.screen_fade.is_none()
                    && self.field_fade_in.is_none()
                    && self.quest_log_playback.is_none()
                    && self.flags.get("FLAG_TEMP_2") == Some(true)
                    && self.flags.get("FLAG_TEMP_5") != Some(true);
                if !calm {
                    self.league_lighting = Some(LeagueLighting::Running {
                        champion_room,
                        timer,
                        step,
                    });
                    return;
                }
                let timer = timer - 1;
                if timer > 0 {
                    self.league_lighting = Some(LeagueLighting::Running {
                        champion_room,
                        timer,
                        step,
                    });
                    return;
                }
                let timers = league_timers(champion_room);
                let step = (step as usize + 1) % timers.len();
                self.league_lighting_bank7 = Some((champion_room, step as u8));
                self.league_lighting = Some(LeagueLighting::Running {
                    champion_room,
                    timer: timers[step],
                    step: step as u8,
                });
            }
            LeagueLighting::Cancelling { champion_room } => {
                if self.flags.get("FLAG_TEMP_4") != Some(true) {
                    self.league_lighting = Some(LeagueLighting::Cancelling { champion_room });
                } else {
                    self.league_lighting_bank7 =
                        Some((champion_room, if champion_room { 8 } else { 11 }));
                }
            }
        }
    }

    /// A map script that runs *immediately* (`MapHeaderRunScriptType` →
    /// `RunScriptImmediately`, src/script.c:375-405): no player press, no
    /// field lock of its own — the statements are data juggling
    /// (`setvar`/`call`/`setobjectxyperm`…), and the port runs them through
    /// the same executor as everything else. Returns true when the script was
    /// taken over (the caller's hand-written path then stands down).
    pub(super) fn run_map_script_now(&mut self, map: &str, tag: &str) -> bool {
        if self.map.instance_callback(tag).is_none() {
            if !Self::map_script_wired(map, tag) { return false; }
            let Some(label) = firered_data::object_scripts::map_script_label(map, tag) else { return false; };
            if !firered_data::object_scripts::is_map_label_runnable(label) { return false; }
            return self.run_script_now(label);
        }
        let label = match self.map.instance_callback(tag) {
            Some(Some(firered_data::maps::MapCallback::Script(label)))=>label,
            Some(_)=>return true, // Explicitly disabled: suppress handwritten fallback too.
            None=>{
                if !Self::map_script_wired(map,tag){return false;}
                let Some(label)=firered_data::object_scripts::map_script_label(map,tag) else{return false;};
                if !firered_data::object_scripts::is_map_label_runnable(label){return false;}
                label.to_string()
            }
        };
        if self.script_execution_depth>0 || (self.map_callback_active && self.script_run.as_ref().is_some_and(|run|!matches!(run.wait,ScriptWait::Battle(_)))) {
            self.pending_map_callbacks.push_back(tag.to_string());
            return true;
        }
        // Return-to-field callbacks precede the object script waiting on battle.
        // Keep its owner and lock across callbacks, including ones that yield.
        if matches!(tag,"on_resume"|"on_return_to_field")
            && self.field_callback_continuation.is_none()
            && self.script_run.as_ref().is_some_and(|run|matches!(run.wait,ScriptWait::Battle(_))) {
            let waiting=self.script_run.take().unwrap();
            let owner=waiting.owner;
            self.field_callback_continuation=Some((waiting,self.script_lock));
            let started=self.start_map_callback(&label,owner);
            self.resume_field_callback_continuation();
            return started;
        }
        self.start_map_callback(&label, None)
    }

    pub(super) fn start_map_callback(&mut self,label:&str,owner:Option<usize>)->bool {
        if self.script_run.is_some(){return false;}
        self.map_callback_active=true;
        let started=self.start_script(label,owner);
        if self.script_run.is_none(){self.map_callback_active=false;}
        started
    }

    pub(super) fn drain_map_callbacks(&mut self) {
        // Initialization has finitely many phases; bound reentrant map changes.
        for _ in 0..16 {
            if self.script_run.is_some(){return;}
            self.map_callback_active=false;
            let Some(tag)=self.pending_map_callbacks.pop_front() else{return;};
            let map=self.map.name().to_string();
            if tag=="__spawn_npcs" {
                if let Some((x,y,via,delta))=self.pending_map_spawn.take(){self.spawn_current_map_npcs(x,y,via,delta);}
            } else if tag=="on_warp_into_map"{self.run_map_warp_into_table(&map);}
            else {self.run_map_script_now(&map,&tag);}
        }
    }

    pub(super) fn resume_map_warp_continuation(&mut self) {
        if self.script_run.is_none() && self.pending_map_callbacks.is_empty() {
            if let Some((run,locked,lock_all,callback))=self.map_warp_continuations.pop(){
                self.script_run=Some(run);self.script_lock=locked;self.script_lock_all=lock_all;
                self.map_callback_active=callback;
            }
        }
    }

    pub(super) fn resume_field_callback_continuation(&mut self) {
        if self.script_run.is_none() && self.pending_map_callbacks.is_empty() && self.map_warp_continuations.is_empty() {
            if let Some((run,locked))=self.field_callback_continuation.take() {
                self.script_run=Some(run);self.script_lock=locked;
            }
        }
    }

    /// Engine and map immediate scripts share sImmediateScriptContext.
    /// Preserve the ordinary context waiting on a battle or field callback.
    pub(super) fn run_script_now(&mut self, label: &str) -> bool {
        // RunScriptImmediately uses sImmediateScriptContext, independently
        // of an object/coordinate script waiting on the battle callback.
        let pending = self.script_run.take();
        let walkaway = (self.msgbox_cancelable, self.msgbox_walkaway_disabled);
        let previous_context = self.immediate_script_context;
        self.immediate_script_context = true;
        let started = self.start_script(label, None);
        self.immediate_script_context = previous_context;
        if pending.is_some() {
            assert!(self.script_run.is_none(), "immediate map callback must finish: {label}");
            self.script_run = pending;
            (self.msgbox_cancelable, self.msgbox_walkaway_disabled) = walkaway;
        }
        started
    }

    /// `TryRunOnWarpIntoMapScript` (src/script.c:479-490 →
    /// `MapHeaderCheckScriptTable(MAP_SCRIPT_ON_WARP_INTO_MAP_TABLE)`): the
    /// same variable comparison as the frame table, run once when the objects
    /// have just been spawned.
    pub(super) fn run_configured_map_conditions(&mut self,tag:&str)->Option<bool> {
        let binding=self.map.instance_callback(tag)?;
        let Some(firered_data::maps::MapCallback::Conditions(rows))=binding else{return Some(false);};
        for row in rows {
            let value=match row.value {
                firered_data::maps::MapCallbackValue::Number(n)=>n,
                firered_data::maps::MapCallbackValue::Variable(name)=>self.var_value(&name),
            };
            if self.var_value(&row.var)==value{return Some(if tag=="on_warp_into_map"{self.start_map_callback(&row.script,None)}else{self.start_script(&row.script,None)});}
        }
        Some(false)
    }

    pub(super) fn run_map_warp_into_table(&mut self, map: &str) -> bool {
        if self.script_execution_depth>0 {
            self.pending_map_callbacks.push_back("on_warp_into_map".into());return true;
        }
        if self.script_run.is_some(){
            if self.map_callback_active {self.pending_map_callbacks.push_back("on_warp_into_map".into());return true;}
            return false;
        }
        if let Some(result)=self.run_configured_map_conditions("on_warp_into_map"){return result;}
        if !Self::map_script_wired(map, "on_warp_into_map") {
            return false;
        }
        let Some(label) = firered_data::object_scripts::map_script_label(map, "on_warp_into_map")
        else {
            return false;
        };
        if !firered_data::object_scripts::is_map_label_runnable(label) {
            return false;
        }
        for (var, value, dest) in firered_data::object_scripts::map_script_table(label) {
            let left = if firered_data::object_scripts::is_authored_condition(label) { self.token_value(var) } else { self.var_value(var) };
            if left == self.token_value(value) {
                let dest = dest.to_string();
                if firered_data::object_scripts::is_authored_condition(label) { return self.start_map_callback(&dest, None); }
                let root = label.to_string();
                self.map_callback_active=true;
                let started=self.start_script_at(&root,&dest,None);
                if self.script_run.is_none(){self.map_callback_active=false;}
                return started;
            }
        }
        false
    }

    /// `TryRunOnFrameMapScript` (src/script.c:463-475), called every frame
    /// from the field (`src/field_control_avatar.c:212`): walk the map's
    /// `ON_FRAME_TABLE` rows — `MapHeaderCheckScriptTable`, :407-432 — and
    /// start the first whose two values match (`VarGet(var1) == VarGet(var2)`,
    /// where a value that is not a var reads as itself). The script then owns
    /// the field until it ends, exactly like the ROM's
    /// `ScriptContext_SetupScript`.
    ///
    /// …and only while the field is the player's: that `:212` sits inside
    /// `ProcessPlayerFieldInput`, which `DoCB1_Overworld` skips while
    /// `ArePlayerFieldControlsLocked()` (src/overworld.c:1403-1416). A warp
    /// holds that lock from the doorway press until its fade-in ends
    /// (`FieldCB_WarpExitFadeFromBlack` locks, `ExitWarpFadeInScreen`'s task
    /// unlocks — src/field_fadetransition.c:299-305, :475), so no row may fire
    /// between the press and the landing (M1054: the Safari house's
    /// `ExitEarly` was firing while the player was still standing in the
    /// house, mid-fade, on the way *into* the ZONE).
    pub(super) fn pending_on_frame_map_script(&self) -> Option<(String, String)> {
        if self.script_run.is_some() || self.warp_anim.is_some() || self.field_controls_locked() { return None; }
        if let Some(binding) = self.map.instance_callback("on_frame") {
            let Some(firered_data::maps::MapCallback::Conditions(rows)) = binding else { return None; };
            return rows.into_iter().find_map(|row| {
                let value = match row.value {
                    firered_data::maps::MapCallbackValue::Number(n) => n,
                    firered_data::maps::MapCallbackValue::Variable(name) => self.var_value(&name),
                };
                (self.var_value(&row.var) == value).then(||(row.script.clone(),row.script))
            });
        }
        let map = self.map.name();
        if !Self::map_script_wired(map, "on_frame") { return None; }
        let label = firered_data::object_scripts::map_script_label(map, "on_frame")?;
        if !firered_data::object_scripts::is_map_label_runnable(label) { return None; }
        let authored=firered_data::object_scripts::is_authored_condition(label);
        firered_data::object_scripts::map_script_table(label).into_iter()
            .find(|(var,value,_)| (if authored {self.token_value(var)} else {self.var_value(var)})==self.token_value(value))
            .map(|(_,_,dest)| (if authored {dest.to_string()} else {label.to_string()},dest.to_string()))
    }

    pub(super) fn try_run_on_frame_map_script(&mut self) -> bool {
        if self.script_run.is_some() || self.warp_anim.is_some() || self.field_controls_locked() { return false; }
        #[cfg(target_os = "none")]
        if self.map.preview_display_name().is_none() {
            let map = self.map.name();
            let map_ptr = map.as_ptr() as usize;
            let map_len = map.len();
            let fast_action: Result<Option<(&'static str, &'static str)>, ()> = {
                let mut cache = ON_FRAME_MAP_CACHE.lock().expect("on_frame cache");
                if cache.map_ptr != map_ptr || cache.map_len != map_len {
                    cache.map_ptr = map_ptr;
                    cache.map_len = map_len;
                    cache.row_count = 0;
                    cache.label = "";
                    cache.authored = false;
                    cache.use_fallback = self.map.instance_callback("on_frame").is_some();
                    if !cache.use_fallback && Self::map_script_wired(map, "on_frame") {
                        if let Some(label) = firered_data::object_scripts::map_script_label(map, "on_frame") {
                            if firered_data::object_scripts::is_map_label_runnable(label) {
                                let authored = firered_data::object_scripts::is_authored_condition(label);
                                let rows = firered_data::object_scripts::map_script_table(label);
                                if rows.len() <= cache.rows.len() {
                                    cache.label = label;
                                    cache.authored = authored;
                                    cache.row_count = rows.len() as u8;
                                    for (idx, (var, val, dest)) in rows.into_iter().enumerate() {
                                        let var_code = if !authored {
                                            firered_data::vars::Vars::shared().num(var).filter(|&id| {
                                                (firered_data::vars::VARS_START
                                                    ..firered_data::vars::VARS_START
                                                        + firered_data::vars::VARS_COUNT as u16)
                                                    .contains(&id)
                                                    || (firered_data::vars::SPECIAL_VARS_START
                                                        ..=firered_data::vars::SPECIAL_VARS_END)
                                                        .contains(&id)
                                            })
                                        } else {
                                            None
                                        };
                                        let const_val = match val {
                                            "FALSE" => Some(0),
                                            "TRUE" => Some(1),
                                            _ => val.parse::<u16>().ok(),
                                        };
                                        cache.rows[idx] = CachedOnFrameRow {
                                            var_code,
                                            var_str: var,
                                            const_val,
                                            val_str: val,
                                            dest,
                                        };
                                    }
                                } else {
                                    cache.use_fallback = true;
                                }
                            }
                        }
                    }
                }
                if cache.use_fallback {
                    Err(())
                } else {
                    let mut hit = None;
                    let authored = cache.authored;
                    let label = cache.label;
                    for r in &cache.rows[..usize::from(cache.row_count)] {
                        let left = match r.var_code {
                            Some(code) => self.vars.get_code(code),
                            None if authored => self.token_value(r.var_str),
                            None => self.var_value(r.var_str),
                        };
                        let right = match r.const_val {
                            Some(v) => v,
                            None => self.token_value(r.val_str),
                        };
                        if left == right {
                            let root = if authored { r.dest } else { label };
                            hit = Some((root, r.dest));
                            break;
                        }
                    }
                    Ok(hit)
                }
            };
            match fast_action {
                Ok(Some((root, dest))) => return self.start_script_at(root, dest, None),
                Ok(None) => return false,
                Err(()) => {}
            }
        }
        if let Some(result) = self.run_configured_map_conditions("on_frame") { return result; }
        self.pending_on_frame_map_script().is_some_and(|(root, dest)|
            self.start_script_at(&root, &dest, None))
    }

    /// One frame of the running object script: it runs until the script waits
    /// (`ScriptContext_RunScript`'s own loop) or the sanity cap is reached.
    pub(super) fn tick_script_run(&mut self) {
        self.tick_script_run_budget(SCRIPT_SANITY_CMDS);
        self.drain_map_callbacks();
        self.resume_map_warp_continuation();
        self.resume_field_callback_continuation();
    }

    /// Run statements until the script wants to wait (or `budget` is spent —
    /// the port's safety valve, see [`SCRIPT_SANITY_CMDS`]).
    pub(super) fn tick_script_run_budget(&mut self,budget:usize) {
        let native=self.script_run.as_ref().is_some_and(|run|run.engine==ScriptEngine::Native);
        if native {self.tick_native_script_run_budget(budget);}
        else {self.tick_legacy_script_run_budget(budget);}
    }

    /// Execute the statement the run points at. Returns what the caller should
    /// do next (keep going, wait for the field, or stop).
    /// The statement to run: the asset's own, unless a test stubbed one
    /// (M578).
    #[cfg(test)]
    pub(super) fn stmt_override(&mut self, from_asset: firered_data::object_scripts::Stmt) -> firered_data::object_scripts::Stmt {
        self.stub_stmt.take().unwrap_or(from_asset)
    }

    #[cfg(not(test))]
    pub(super) fn stmt_override(&mut self, from_asset: firered_data::object_scripts::Stmt) -> firered_data::object_scripts::Stmt {
        from_asset
    }

    /// Opt-in execution history shared by native and browser editor adapters.
    /// Reconfiguration clears history; debugger state is never saved with the game.
    pub fn configure_script_trace(&mut self, enabled: bool, watch: Vec<String>) {
        self.script_debugger.trace = enabled.then(std::collections::VecDeque::new);
        self.script_debugger.trace_sequence = 0;
        self.script_debugger.trace_watch = watch.into_iter()
            .filter(|s| s.len() <= 128 && (s.starts_with("VAR_") || s.starts_with("FLAG_")))
            .take(64).collect();
        self.script_debugger.trace_watch.sort();
        self.script_debugger.trace_watch.dedup();
    }

    /// Breakpoints are scoped to an entry and label, before the zero-based instruction.
    /// Validate the entire list before replacing existing breakpoints.
    pub fn configure_script_breakpoints(
        &mut self, points: Vec<(String, String, usize)>,
    ) -> Result<(), String> {
        if points.len() > 128 { return Err("At most 128 script breakpoints".into()); }
        for (entry, label, pc) in &points {
            let valid = firered_data::object_scripts::get(entry)
                .or_else(|| firered_data::object_scripts::get_trigger(entry))
                .and_then(|s| s.stmts.get(label.as_str()))
                .is_some_and(|s| *pc < s.len());
            if !valid { return Err(format!("Invalid script breakpoint: {entry}/{label}:{pc}")); }
        }
        self.script_debugger.breakpoints = points;
        Ok(())
    }

    pub(super) fn reset_script_debug_progress(&mut self) {
        self.legacy_field_text.fault=None;
        self.script_debugger.paused = false;
        self.script_debugger.step = false;
        self.script_debugger.advance = None;
        self.script_debugger.skip_breakpoint = false;
    }

    /// Controls script instructions only. Field animation and dialogue input
    /// remain live; a pending step waits for the original game's wait condition.
    pub fn control_script_debugger(&mut self, action: &str) -> Result<(), String> {
        match action {
            "pause" | "step" | "step_over" | "step_out" if self.script_run.is_none() =>
                return Err("No active script".into()),
            "pause" => {
                self.script_debugger.paused = true;
                self.script_debugger.step = false;
                self.script_debugger.advance = None;
                self.script_debugger.skip_breakpoint = false;
            }
            "step" => {
                self.script_debugger.paused = true;
                self.script_debugger.step = true;
                self.script_debugger.advance = None;
                self.script_debugger.skip_breakpoint = true;
            }
            "step_over" | "step_out" => {
                let depth = self.script_run.as_ref().unwrap().return_depth();
                self.script_debugger.advance = Some(if action == "step_over" {
                    ("over", depth)
                } else {
                    ("out", depth.saturating_sub(1))
                });
                self.script_debugger.skip_breakpoint = self.script_debugger.paused;
                self.script_debugger.paused = false;
                self.script_debugger.step = false;
            }
            "continue" => {
                self.script_debugger.skip_breakpoint = self.script_debugger.paused;
                self.script_debugger.paused = false;
                self.script_debugger.step = false;
                self.script_debugger.advance = None;
            }
            "detach" => {
                self.script_debugger.paused = false;
                self.script_debugger.step = false;
                self.script_debugger.advance = None;
                self.script_debugger.skip_breakpoint = false;
                self.script_debugger.breakpoints.clear();
                self.configure_script_trace(false, vec![]);
            }
            _ => return Err("Unknown script debugger action".into()),
        }
        Ok(())
    }

    /// Shared, narrowly scoped browser debug protocol; no save or content writes.
    pub fn studio_script_debug(&mut self, request: &serde_json::Value) -> Result<serde_json::Value, String> {
        let parse_error = |e: serde_json::Error| e.to_string();
        match request["cmd"].as_str().unwrap_or("") {
            "get_battle_state" => return Ok(serde_json::json!({
                "map":self.map.name(),
                "double_battle":self.double_battle.as_ref().map(|battle| battle.studio_snapshot())
            })),
            "get_script_source" => {
                let entry = request["entry"].as_str().ok_or("entry must be a string")?;
                let script = firered_data::object_scripts::get(entry)
                    .or_else(|| firered_data::object_scripts::get_trigger(entry))
                    .ok_or("Script not present in this game build")?;
                let stmts: std::collections::BTreeMap<_, _> = script.stmts.iter()
                    .map(|(label, rows)| (*label, rows.iter()
                        .map(|row| serde_json::json!([row.cmd, row.args]))
                        .collect::<Vec<_>>())).collect();
                return Ok(serde_json::json!({"entry":entry, "stmts":stmts}));
            }
            "get_script_trace" => {}
            "script_trace" => {
                let enabled = request["enabled"].as_bool().ok_or("enabled must be boolean")?;
                let watch: Vec<String> = serde_json::from_value(
                    request.get("watch").cloned().unwrap_or(serde_json::json!([]))).map_err(parse_error)?;
                self.configure_script_trace(enabled, watch);
            }
            "script_breakpoints" => {
                let points = serde_json::from_value(request["points"].clone()).map_err(parse_error)?;
                self.configure_script_breakpoints(points)?;
            }
            "script_control" => self.control_script_debugger(
                request["action"].as_str().ok_or("action must be a string")?)?,
            _ => return Err("Unknown script debug command".into()),
        }
        Ok(self.script_trace_snapshot())
    }

    pub(super) fn script_watch_values(&self) -> serde_json::Value {
        let mut values = serde_json::Map::new();
        for key in &self.script_debugger.trace_watch {
            let value = if key.starts_with("FLAG_") {
                serde_json::json!(self.has_flag(key))
            } else {
                serde_json::json!(self.var_value(key))
            };
            values.insert(key.clone(), value);
        }
        serde_json::Value::Object(values)
    }

    pub fn script_trace_snapshot(&self) -> serde_json::Value {
        serde_json::json!({
            "enabled": self.script_debugger.trace.is_some(),
            "sequence": self.script_debugger.trace_sequence,
            "capacity": 256,
            "paused": self.script_debugger.paused,
            "step_pending": self.script_debugger.step,
            "advance_pending": self.script_debugger.advance.map(|(mode, _)| mode),
            "breakpoints": self.script_debugger.breakpoints,
            "entries": self.script_debugger.trace,
            "watch": self.script_watch_values(),
            "active": self.script_run.as_ref().map(|r| serde_json::json!({
                "entry": r.label, "stack": r.frames, "ram":r.ram_snapshot(),
                "delay": r.delay, "waiting": r.wait != ScriptWait::None
            }))
        })
    }

    pub(super) fn step_script(&mut self, run: &mut ScriptRun) -> ScriptFlow {
        if self.script_debugger.trace.is_none() {
            return self.step_script_inner(run);
        }
        let statement = run.frames.last().and_then(|(label, pc)| {
            firered_data::object_scripts::get(&run.label)
                .or_else(|| firered_data::object_scripts::get_trigger(&run.label))
                .and_then(|s| s.stmts.get(label.as_str()).map(|v| &v[..]))
                .or_else(|| field_message_game::standard_statements(label))
                .or_else(|| trainer_common_game::statements(label))
                .and_then(|s| s.get(*pc)).cloned()
        });
        #[cfg(test)]
        let statement = self.stub_stmt.clone().or(statement);
        let before_stack = run.frames.clone();
        let ram_before=run.ram_snapshot();
        let before = self.script_watch_values();
        let entry = run.label.clone();
        let map = self.map.name().to_owned();
        self.script_debugger.trace_branch = None;
        let result = self.step_script_inner(run);
        self.script_debugger.trace_sequence += 1;
        let event = serde_json::json!({
            "sequence": self.script_debugger.trace_sequence, "map": map, "entry": entry,
            "before_stack": before_stack, "after_stack": run.frames,
            "ram_before":ram_before,"ram_after":run.ram_snapshot(),
            "command": statement.as_ref().map(|s| s.cmd),
            "args": statement.as_ref().map(|s| &s.args),
            "branch_taken": self.script_debugger.trace_branch,
            "before": before, "after": self.script_watch_values(),
            "result": match result {
                ScriptFlow::Continue => "continue",
                ScriptFlow::Wait => "wait",
                ScriptFlow::MapWarp{..} => "map_warp",
                ScriptFlow::Done => "done",
            },
            "delay": run.delay, "waiting": run.wait != ScriptWait::None,
        });
        let trace = self.script_debugger.trace.as_mut().unwrap();
        if trace.len() == 256 { trace.pop_front(); }
        trace.push_back(event);
        result
    }

    pub(super) fn step_script_inner(&mut self, run: &mut ScriptRun) -> ScriptFlow {
        if run.ram.pc.is_some() {
            return self.step_ram_script(run);
        }
        let Some((label, pc)) = run.frames.last().cloned() else {
            return ScriptFlow::Done;
        };
        if run.label==studio_scene_preview::DRAFT_LABEL {
            if let Some(draft)=self.studio.scene_draft.clone(){
                let Some(rows)=draft.branches.get(&label) else {
                    // A draft msgbox calls the same original Std_* frame;
                    // retain the draft caller/text catalog rather than trying
                    // to resolve DRAFT_LABEL as a built object script.
                    let Some(rows)=field_message_game::standard_statements(&label)
                        .or_else(||trainer_common_game::statements(&label)) else{return ScriptFlow::Done;};
                    let Some(stmt)=rows.get(pc).cloned() else{return run.script_return();};
                    let stmt=self.stmt_override(stmt);
                    run.frames.last_mut().unwrap().1+=1;
                    return self.execute_script_statement(run,stmt.cmd,&stmt.args,Some(&stmt),
                        &|target|draft.branches.contains_key(target)||field_message_game::standard_statements(target).is_some());
                };
                let Some((cmd,values))=rows.get(pc) else{run.frames.pop();return if run.frames.is_empty(){ScriptFlow::Done}else{ScriptFlow::Continue};};
                let legendary=cmd=="special"&&values.first().is_some_and(|v|matches!(v.as_str(),"StartLegendaryBattle"|"StartMarowakBattle"));
                if legendary||matches!(cmd.as_str(),"trainerbattle_single"|"trainerbattle_no_intro"|"dowildbattle") {
                    let required=self.trainer_db().get(values.first().map_or("",String::as_str).trim_start_matches("TRAINER_")).map_or(1,|t|if t.double_battle{2}else{1});
                    let eligible=if required==2 {firered_data::battle::party::doubles_state(&self.party)==firered_data::battle::party::DoublesState::TwoUsable}
                        else {self.party.iter().any(|m|m.hp>0)};
                    if !eligible{self.studio.scene_error=Some(format!("此战斗需要至少{required}只可战斗宝可梦，请设置初始队伍"));return ScriptFlow::Done;}
                }
                if (cmd=="dowildbattle"||legendary) && self.scripted_wild.is_none(){self.studio.scene_error=Some("野生战斗前需要执行 setwildbattle 或 seteventmon".into());return ScriptFlow::Done;}
                if cmd=="applymovement" && (values.len()!=2||self.movement_sequence(&values[1]).is_none()||!matches!(self.script_object_arg(&values[0],run.owner),ScriptObject::Player|ScriptObject::Camera(_)|ScriptObject::Npc(_))){
                    self.studio.scene_error=Some(format!("当前地图缺少移动对象或序列：{values:?}"));return ScriptFlow::Done;
                }
                let args:Vec<&str>=values.iter().map(String::as_str).collect();
                run.frames.last_mut().unwrap().1+=1;
                return self.execute_script_statement(run,cmd,&args,None,&|target|draft.branches.contains_key(target));
            }
        }
        let Some(script) = self.native_script_source(&run.label)
        else {
            return ScriptFlow::Done;
        };
        let root_label=run.label.clone();
        let authored=firered_data::object_scripts::is_authored(&root_label);
        let Some(stmts) = script.stmts.get(label.as_str()).map(|v| &v[..])
            .or_else(||field_message_game::standard_statements(&label))
            .or_else(||trainer_common_game::statements(&label))
            .or_else(||(authored || run.ram.active).then(||firered_data::object_scripts::statements(&run.label,&label)).flatten()) else {
            return ScriptFlow::Done;
        };
        if pc >= stmts.len() {
            // Falling off the end behaves like `return`.
            return run.script_return();
        }
        let stmt = self.stmt_override(stmts[pc].clone());
        run.frames.last_mut().unwrap().1 += 1;
        let shared_standard=run.ram.active;
        self.execute_script_statement(run, stmt.cmd, &stmt.args, Some(&stmt), &|target|script.stmts.contains_key(target) || ((authored || shared_standard) && firered_data::object_scripts::statements(&root_label,target).is_some()))
    }

}
