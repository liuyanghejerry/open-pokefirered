use super::*;

impl FireRedGame {
    /// A retained nonmodal field window does not own CB1 input.
    pub(super) fn input_owner_mode(&self, include_field_displays: bool) -> &'static str {
        if self.soft_reset_requested {
            "soft_reset"
        } else if self.native_mail_view.is_some() {
            "mail"
        } else if self.hall_of_fame_screen.is_some() {
            "hall_of_fame"
        } else if self.hall_of_fame_pc.as_ref().is_some_and(|pc| pc.owner() != crate::hall_of_fame_pc::Owner::FieldPrefix) {
            "hof_pc"
        } else if self.trainer_card_callback_owned() {
            "trainer_card"
        } else if self.egg_hatch.is_some() {
            "hatch"
        } else if self.evolution_scene.is_some() {
            // The evolution cutscene (decomp evolution_scene.c): a screen of
            // its own, entered by the bag's stones/Rare Candy and — since
            // M822 — by a level-up on the way back from a battle. A confirms
            // it; B stops a level-up one inside its window.
            "evolution"
        } else if let Some(link_mode) = self.link.mode_name().filter(|_| self.script_overlay.is_none()) {
            link_mode
        } else if self.sight_anim.is_some() {
            "sight"
        } else if self.encounter_intro.is_some() {
            "encounter"
        } else if self.trainer_intro.is_some() {
            // A trainer battle's own opening (M728): the battle exists but the
            // field still owns the frame.
            "trainer_intro"
        } else if self.warp_anim.is_some() {
            "warp"
        } else if self.new_game.is_some() || self.intro.is_some() {
            // M852：`StartNewGameScene` 之后那 11 格（`Task_NewGameScene`）也是
            // "新游戏过场自己的屏幕" —— 它在 `update()` 里就把这一帧拿走、把输入
            // 吞掉（src/oak_speech.c:708-795），所以这里要一起报 `intro`，否则
            // 抓状态的人会看到 11 帧假的"已经回到场地"（`newgame` 的驱动会在
            // 那 11 帧上误判）。
            "intro"
        } else if self.caught_naming.is_some() || self.field_naming.is_some() {
            "name"
        } else if self.battle.is_some() {
            "battle"
        } else if self.name_entry.is_some() {
            "name"
        } else if self.pc_menu.is_some() {
            "pc"
        } else if self.berry_rankings {
            // `special ShowBerryCrushRankings`'s table (M764): A or B takes it
            // down, the field stays locked while it is up.
            "berry"
        } else if self.vs_seeker_task.is_some() || self.vs_seeker_reset_pending {
            "vs_seeker"
        } else if self.itemfinder.is_some() {
            "itemfinder"
        } else if self.poke_flute.is_some() {
            "poke_flute"
        } else if self.fishing.is_some() {
            // The rod's own task (`Task_Fishing`, M766): its window takes no
            // input of its own, so a driver steps frames (a cast waits 60
            // frames, each dot 20) and reads the `fishing` detail below.
            "fishing"
        } else if self.elevator_menu.is_some() {
            "elevator"
        } else if self.easy_chat.is_some() || self.profile_chat.is_some() {
            "chat"
        } else if self.mail_view.is_some() {
            "mail"
        } else if self.pouch.is_some() {
            "pouch"
        } else if self.pokedex_screen.is_some() || self.pokedex_return.is_some() {
            "pokedex"
        } else if self.slot_machine_script_suspended() {
            // The slot machine screen (`playslotmachine`, M525).
            "slots"
        } else if self.shop.is_some() {
            "shop"
        } else if self.menu.is_some() {
            "menu"
        } else if self.studio.interface.is_some() {
            "studio_interface"
        } else if self.dialogue.is_some() || self.multichoice.is_some()
            || (include_field_displays && self.script_field_display_present()) || self.legacy_field_yes_no_pending() {
            // A `multichoice` ask (the nurses' YES/NO and friends) is the same
            // kind of window to a driver: A/B answers it, the field stays
            // locked while it is up. It rides "dialog" so every `mode ==
            // "dialog"` press loop in the harnesses can reach it — the
            // `mchoice` field carries the cursor and the row count.
            "dialog"
        } else if self.double_battle.is_some() {
            "dbattle"
        } else if self.credits.is_some() {
            "credits"
        } else if self.diploma.is_some() {
            "diploma"
        } else {
            "overworld"
        }
    }

    #[cfg(not(any(feature = "debug-state", feature = "studio", feature = "std", test)))]
    pub(crate) fn debug_state(&self) -> serde_json::Value {
        serde_json::Value::Null
    }

    /// Deterministic whole-game snapshot for the debug protocol (M264):
    /// every field that matters for a 1:1 replay comparison. The same
    /// script run twice must produce byte-identical `debug_state` values;
    /// field names are kept short and stable so traces diff cleanly.
    #[cfg(any(feature = "debug-state", feature = "studio", feature = "std", test))]
    pub(crate) fn debug_state(&self) -> serde_json::Value {
        use serde_json::json;
        let summary_debug = |m: &crate::battle::StartMenu| json!({
            "party_cursor": m.party_cursor,
            "summary_cursor": m.summary_cursor_row,
            "summary_page": match m.summary_page {
                crate::summary::Page::Info => "info",
                crate::summary::Page::Skills => "skills",
                crate::summary::Page::Moves => "moves",
                crate::summary::Page::MovesInfo => "moves_info",
            },
            "summary_flow": m.field_summary_flow.map(|flow| flow.name()),
            "summary_fade": m.summary_palette_fade.as_ref().map(|fade| json!({
                "bg": fade.bg_coeff(), "obj": fade.obj_coeff(), "active": fade.active(),
            })),
            "summary_swap": m.summary_swap,
            "summary_blink": m.summary_blink,
            "summary_pick_row": m.summary_pick_row,
            "summary_move_refresh": m.summary_move_refresh,
            "summary_detail_row": m.summary_detail_row,
            "summary_hm_warning": m.summary_hm_warning,
            "summary_move_cursors": {
                "red_row": m.summary_move_cursors.red_row,
                "blue_row": m.summary_move_cursors.blue_row,
                "red_visible": m.summary_move_cursors.red_visible,
                "blue_visible": m.summary_move_cursors.blue_visible,
                "red_counter": m.summary_move_cursors.red_counter,
            },
            "summary_details_transition": m.summary_details_transition.as_ref().map(|task| json!({
                "detail": format!("{task:?}"), "entering": task.entering,
                "pending": task.pending, "step": task.step, "hofs": task.hofs,
                "flipping": task.flipping, "locked": task.locked,
                "inhibited": task.inhibited, "layer": task.layer,
            })),
            // The views retain full window snapshots; expose only their presence.
            "summary_details_view": m.summary_details_view.is_some(),
            "summary_generic_view": m.summary_generic_view.is_some(),
            "summary_selection_task": m.summary_selection_task.as_ref().map(|task| json!({
                "detail": format!("{task:?}"), "phase": format!("{:?}", task.phase),
                "source_state": task.source_state(), "input_ready": task.input_ready(),
                "cursor": task.cursor, "picked": task.picked, "answer": task.answer,
            })),
            "summary_selection_setup": m.summary_selection_setup.map(|setup| format!("{setup:?}")),
            "summary_selection_external": m.summary_selection_external,
            "summary_selection_return": m.summary_selection_return.as_ref().map(|(_, row)| *row),
            "summary_queued_flip": m.summary_queued_flip,
            "move_select": m.move_select.as_ref().map(|select| json!({
                "target": select.target, "name": select.name, "item": select.item,
                "purpose": match select.purpose {
                    crate::battle::MovePurpose::Bag => "Bag",
                    crate::battle::MovePurpose::Learn => "Learn",
                    crate::battle::MovePurpose::Forget => "Forget",
                },
            })),
            "summary_flip": m.summary_flip.as_ref().map(|flip| json!({
                "frame": flip.frame, "back": flip.back,
                "from": match flip.from {
                    crate::summary::Page::Info => "info",
                    crate::summary::Page::Skills => "skills",
                    crate::summary::Page::Moves => "moves",
                    crate::summary::Page::MovesInfo => "moves_info",
                },
            })),
        });
        let dir = |d: Direction| {
            match d {
                Direction::Down => "down",
                Direction::Up => "up",
                Direction::Left => "left",
                Direction::Right => "right",
            }
        };
        let (tx, ty) = self.actor.tile();
        let r1 = |v: f32| (firered_data::platform::round_f32_i32(v * 10.0) as f64) / 10.0;
        let mut flags = self.story_flags.clone();
        flags.sort();
        // Read the same effective flags as map scripts, including legacy
        // aliases. A stopped layout alone does not prove both drains are filled.
        let seafoam_floor = |current: &str, rocks: [&str; 2]| json!({
            "current_stopped": self.has_flag(current),
            "drain_boulders": rocks.iter().filter(|flag| !self.has_flag(flag)).count(),
        });

        let mode = self.input_owner_mode(true);

        let mut v = json!({
            "map": self.map.name(),
            // MAP_* enum id (rom_maps.rs) — the cross-engine key: the mGBA
            // adapter's st.map is this same MAP_* name.
            "mid": firered_data::rom_maps::map_id_of(self.map.name()),
            "x": tx,
            "y": ty,
            "px": r1(self.actor.px()),
            "py": r1(self.actor.py()),
            "dir": dir(self.actor.facing()),
            "moving": self.actor.is_moving(),
            // A running object script holds the field (`lock`/`lockall`, the
            // port's own gate for both): drivers wait this out instead of
            // guessing frame counts.
            "script": self.script_run.is_some(),
            "locked": self.script_lock,
            "locked_all": self.script_lock_all,
            "mode": mode,
            // The evolution cutscene's own state while it holds the screen
            // (drivers wait for its closing page instead of guessing frame
            // counts). Phase numbers follow evolution_scene's EVO_* constants;
            // `waiting` is the congratulations printer parked on its cursor.
            "evo": self.evolution_scene.as_ref().map(|s| json!({
                "phase": s.phase,
                "t": s.t,
                "from": s.from,
                "to": s.to,
                "waiting": s.congrats_waiting(),
                "learn_stage": format!("{:?}", s.learn_stage),
                "summary_setup": s.summary_setup,
                "summary_substep": s.summary_substep,
                "summary_fade": s.fade.as_ref().map(|(fade, mask)| json!({
                    "bg": fade.bg_coeff(), "obj": fade.obj_coeff(),
                    "active": fade.active(), "mask": mask,
                })),
            })),
            "money": self.money,
            "coins": self.coins,
            "party": self.party.iter().map(|m| json!({
                "sp": m.species, "lv": m.level, "hp": m.hp, "max": m.max_hp,
                "identity": [m.ot_id, m.personality, m.species],
                "friendship": m.friendship,
                "status": m.status.map(|status| format!("{status:?}"))
                    .unwrap_or_else(|| "None".into()),
                // Native MON_DATA_SPECIES id, matching the ROM decrypted field.
                "id": self.pokedex.native_species_id(m.species_data()),
                "national": self.pokedex.national_no(&m.species),
                // Move names: the field tests (bag teach, field moves) read.
                "moves": m.moves.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>(),
                // …and the PP each of them has left, same order (M1084): a
                // long catch tour runs its lead dry and the harness's restock
                // policy reads this instead of guessing — a POKéMON CENTER is
                // the only refill on a fresh capture (the bag carries no PP
                // item and the marts sell none).
                "pp": m.moves.iter().map(|(_, pp)| *pp).collect::<Vec<_>>(),
                // The mon's own held item (`MON_DATA_HELD_ITEM`): the trade
                // mons carry one (FARFETCHD@STICK and friends, M807), and the
                // harness's item checks read it.
                "item": m.held_item,
                "markings": m.markings, "pokerus": m.pokerus, "evs": m.evs,
                "pokeball": m.pokeball,
                "pp_ups": m.pp_ups, "egg_steps": m.egg_steps,
                "is_egg": m.is_egg, "is_bad_egg": m.is_bad_egg,
            })).collect::<Vec<_>>(),
            "bag": self.bag.slots.iter()
                .map(|(n, c)| format!("{n}x{c}"))
                .collect::<Vec<_>>(),
            "flags": flags,
            // Numeric FlagSet, including writes by SetHiddenItemFlag. The
            // legacy readable mirror above is retained for old clients.
            "native_flags": self.flags.saved_names(),
            "seafoam": {
                "b3f": seafoam_floor("FLAG_STOPPED_SEAFOAM_B3F_CURRENT",
                    ["FLAG_HIDE_SEAFOAM_B3F_BOULDER_1", "FLAG_HIDE_SEAFOAM_B3F_BOULDER_2"]),
                "b4f": seafoam_floor("FLAG_STOPPED_SEAFOAM_B4F_CURRENT",
                    ["FLAG_HIDE_SEAFOAM_B4F_BOULDER_1", "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2"]),
            },
            "trainers": self.defeated_trainers.len(),
            "picked": self.picked_items.len(),
            "dex": [self.dex_seen.len(), self.dex_caught.len()],
            "rng": self.rng.state(),
            // The stream's own draw count (M738): a shifted *order* shows up
            // here even when the values happen to line up.
            "rng_calls": self.rng.calls(),
            // ── M317 sync: state introduced after M264 that traces must
            // carry so cross-run diffs see the whole persistent board. ──
            "tid": self.trainer_id,
            "flash": self.flash_active,
            "flash_screen": self.flash_screen.debug_state(),
            "flash_move": self.flash_move_debug_state(),
            "fly": self.fly_debug_state(),
            "repel": self.repel_steps,
            "steps": self.total_steps,
            "shoes": self.running_shoes,
            "bike": self.got_bike,
            // Mounted right now (`PLAYER_AVATAR_FLAG_MACH_BIKE`, M767): the
            // Cycling Road's `ForcePlayerOntoBike` and the bag's USE both land
            // here, so a driver needs to see it.
            "riding": self.bike_riding,
            "registered_item": self.registered_item,
            "berry_powder": self.berry_powder,
            "notice": self.notice,
            "tspeed": self.text_speed,
            "anim": self.battle_anim,
            "safari": [self.safari_active as u8, self.safari_steps],
            // `GAME_STAT_JUMPED_DOWN_LEDGES` (M563).
            "ledges": self.ledges_hopped,
            // The object script the executor is running (M565), if any.
            "script": self.script_run.as_ref().map(|r| r.label.as_str()),
            // Where the run actually is (M738): the current frame's label and
            // the statement it is on, so a differential run sees the first
            // script *position* that diverges instead of guessing from the
            // effects.
            "script_pos": self.script_run.as_ref().map(|r| {
                r.frames.last().map(|(label, at)| json!([label, at]))
            }),
            "hof": self.hall_of_fame.len(),
            "hof_entries": self.game_stats.get("GAME_STAT_ENTERED_HOF"),
            "pokecenter_uses": self.game_stats.get("GAME_STAT_USED_POKECENTER"),
            "shop_uses": self.game_stats.get("GAME_STAT_SHOPPED"),
            "hof_screen": self.hall_of_fame_screen.as_ref().map(|screen| screen.debug_state()),
            "hof_pc": self.hall_of_fame_pc.as_ref().map(|screen| screen.debug_state()),
            "hof_pc_pending": self.hall_of_fame_pc_pending,
            "trainer_card": self.trainer_card.as_ref().map(|card| card.debug_state()),
            "photo_flash": self.photo_flash.as_ref().map(|flash| flash.debug_state()),
            "photo_flash_starts": self.photo_flash_starts,
            "photo_flash_last": self.photo_flash_last,
            "pokedex_screen": self.debug_pokedex_screen(),
            "quest_log_playback": self.debug_quest_log_playback(),
            "legacy_script_field_message":self.legacy_field_text_debug(),
            "slot_machine": self.debug_slot_machine(),
            "photo_icons": (1..=6).map(|i| self.vars.get(&format!("VAR_TRAINER_CARD_MON_ICON_{i}"))).collect::<Vec<_>>(),
            "photo_tint": self.vars.get("VAR_TRAINER_CARD_MON_ICON_TINT_IDX"),
            "script_delay": self.script_run.as_ref().map(|run| run.delay),
            "money_box": self.money_box,
            "photo_dialog": self.script_run.as_ref().filter(|run| run.label == "CeladonCity_GameCorner_EventScript_PhotoPrinter").and_then(|_| self.dialogue.as_ref().map(|dialogue| json!({
                "page": dialogue.page, "pages": dialogue.pages.len(), "printer_done": dialogue.printer_done(),
                "waiting_press": dialogue.waiting_press(), "awaiting_choice": dialogue.awaiting_choice(),
                "choice_window_visible": dialogue.choice_window_visible(),
                "script_yes_no": dialogue.script_yes_no.as_ref().map(|task| task.debug_state()),
                "cursor": dialogue.cursor, "text": dialogue.current().iter().cloned().collect::<Vec<_>>().join(" "),
            }))),
            "trainer_card_entry": self.trainer_card_entry.as_ref().map(|fade| json!({
                "active":fade.active(), "bg":fade.bg_coeff(), "obj":fade.obj_coeff()})),
            "trainer_card_return": self.trainer_card_return.as_ref().map(|returning| json!({
                "state":returning.state, "drawing_menu":returning.drawing_menu,
                "fade":returning.fade.as_ref().map(|fade| json!({"active":fade.active(),"bg":fade.bg_coeff(),"obj":fade.obj_coeff()}))})),
            "hof_pc_resume_choice": self.hall_of_fame_pc_resume_choice,
            "hof_pc_return": self.hall_of_fame_pc_return.as_ref().map(|(state, fade)| json!({"state":state,
                "bg":fade.as_ref().map(|f|f.bg_coeff()),"obj":fade.as_ref().map(|f|f.obj_coeff()),
                "active":fade.as_ref().is_some_and(|f|f.active())})),
            "continue_warp_status": self.continue_game_warp_status,
            "credits_page": self.credits.as_deref().map(CreditsScreen::page),
            "credits_roll": self.credits.as_deref().map(CreditsScreen::debug_state),
            "credits_at_end": self.credits.as_deref().is_some_and(CreditsScreen::at_the_end),
            "credits_closing": self.credits.as_ref().and_then(|screen| {
                let state = screen.debug_state()["closing"].clone();
                (!state.is_null()).then_some(state)
            }),
            "pc": [
                self.pc_boxes.len(),
                self.pc_box_cursor,
                self.pc_boxes.get(self.pc_box_cursor).map(|b| b.mons.len()).unwrap_or(0),
            ],
            "boxed": self.pc_boxes.iter().map(|b| b.mons.len()).collect::<Vec<_>>(),
            "vss": self.vs_seeker_steps,
            "vs_seeker_ready_steps": self.vs_seeker_ready_steps,
            "trainer_rematches": self.trainer_rematches.bytes().as_slice(),
            "rematches": self.rematch_wins.len(),
            // On the field only: an object the map is holding back (its flag
            // is up, waiting for a scene's `addobject`) is not part of the
            // visible state.
            "npcs": self.npcs.iter().filter(|n| !n.hidden).map(|n| json!({
                "x": r1(n.px), "y": r1(n.py), "d": dir(n.facing),
            })).collect::<Vec<_>>(),
        });
        if let Some(teachy)=self.teachy_debug() {v["teachy_tv"]=teachy;}
        // Roamer (roamer.c state): species id / map id / activity.
        if let Some(r) = &self.roamer {
            v["roamer"] = json!({
                "sp": self.pokedex.native_species_id(&r.species),
                "map": firered_data::rom_maps::map_id_of(&r.location),
                "on": r.active,
            });
        }
        // Escape warp (SetWarpDestinationToEscapeWarp): DIG / Escape Rope
        // / Teleport target — (map id, x, y).
        if self.escape_warp.is_some() || self.escape_warp_data.0 != [0;8] {
            if let Some(map)=self.escape_warp_data.map() {
                let (x,y)=self.escape_warp_data.coords();
                v["escw"] = json!([firered_data::rom_maps::map_id_of(map),x,y]);
            }
        }
        // Day-Care slot: the deposited mon's species id + stored exp steps.
        if let Some(dc) = &self.daycare {
            v["daycare"] = json!({
                "sp": self.pokedex.native_species_id(dc.mon.species_data()),
                "steps": dc.steps,
            });
        }
        // Last heal point (map id) — Teleport / whiteout target.
        if let Some((m, _, _)) = &self.last_heal {
            v["lastheal"] = json!(firered_data::rom_maps::map_id_of(m));
        }
        if let Some(t)=&self.rope_task {
            v["escape_task"]=json!({"stage":format!("{:?}",t.stage),"data":t.data,
                "direction":self.teleport_facing(),"y2":self.player_jump_z,"priority":t.motion.priority,
                "subpriority":t.motion.subpriority,"subsprite":t.motion.subsprite,
                "fixed_priority":t.motion.fixed_priority,"controls_locked":self.script_lock,
                "weather_palette":self.teleport_weather_palette_state,"music_stopped":self.sfx.map_music_stopped()});
        }
        if self.rope_item_pending {v["escape_item_message"]=json!(true);}
        if let Some(t)=&self.fall_arrival {
            v["fall_arrival"]=json!({"data":t.data,"y2":t.y2,
                "subsprite":self.object_subsprite_mode(ObjectSlotOwner::Player),
                "priority":self.object_priority(ObjectSlotOwner::Player),
                "fixed_priority":self.player_elevation.as_ref().is_some_and(|e|e.fixed_priority),
                "hidden":self.player_script_hidden,"camera_pan":self.fall_camera_pan,
                "weather_palette":self.teleport_weather_palette_state,"controls_locked":self.script_lock});
        }
        if let Some(t)=&self.teleport_task {
            v["teleport"]=json!({"stage":format!("{:?}",t.stage),"data":t.phase.data,
                "direction":t.phase.direction,"sprite_y":t.phase.y,"y2":t.phase.y2,
                "base_offset":self.player_sprite_y_offset,"priority":self.object_priority(ObjectSlotOwner::Player),
                "subsprite":t.phase.subsprite,"weather_palette":self.teleport_weather_palette_state,
                "music_stopped":self.sfx.map_music_stopped(),"controls_locked":self.script_lock});
        }
        if let Some(w) = &self.warp_anim {
            let kind = match w.kind {
                WarpKind::Door => "door",
                WarpKind::DoorExit => "door_exit",
                WarpKind::Fade => "fade",
                WarpKind::CavePreview { .. } => "cave_preview",
                WarpKind::FlashEnter { .. } => "flash_enter",
                WarpKind::FlashExit { .. } => "flash_exit",
                WarpKind::DefaultExit { .. } => "default_exit",
                WarpKind::Stairs { .. } => "stairs",
                WarpKind::Fall => "fall",
                WarpKind::Escalator { .. } => "escalator",
            };
            v["warp"] = json!({ "kind": kind, "stage": w.stage, "frame": w.frame });
            if let Some(task)=&w.forest {
                v["map_preview"]=json!({"kind":"forest","section":task.screen.map_section,
                    "phase":task.phase,"timer":task.timer,"duration":task.duration,
                    "preview_alpha":task.preview_alpha,"field_alpha":task.field_alpha});
            }
            if let WarpKind::FlashExit {task}=&w.kind {
                v["flash_transition"]=json!({"kind":"exit","phase":task.phase,"count":task.count,"alpha":task.alpha,"timer":task.timer,"white_backdrop":task.white_backdrop});
            }
            if let WarpKind::FlashEnter {task}=&w.kind {
                v["flash_transition"]=json!({"kind":"enter","phase":task.phase,"count":task.count,"alpha":task.alpha});
            }
            if let WarpKind::CavePreview {task}=&w.kind {
                v["map_preview"]=json!({"section":task.screen.map_section,"phase":task.phase,
                    "timer":task.timer,"duration":task.duration});
            }
        }
        if let Some(m) = &self.menu {
            v["menu"] = json!({
                "age": m.root_age(),
                "locked": m.root_locked(),
                // The party page's own clock (M859): the bouncing icon's pose
                // is `party_age % 15` (0..6 → the raised frame), so a scene can
                // line the two sides' phases up instead of guessing.
                "party_age": m.party_age,
                "cursor": m.cursor,
                "root_items": m.root_items(),
                "region_map": matches!(m.state, crate::battle::MenuState::TownMap).then(|| json!({
                    "region": m.native_fly_map.as_ref().map_or(m.world_region.as_str(), |n| ["kanto", "sevii_123", "sevii_45", "sevii_67"][n.region]),
                    "fly_from_party": m.fly_map_from_party,
                    "cursor": m.fly_cursor,
                    "native": m.native_fly_map.as_ref().map(|n| json!({
                        "region": n.region, "cursor": [n.cursor.x,n.cursor.y],
                        "sprite": [n.cursor.sprite_x,n.cursor.sprite_y], "player": [n.player.0,n.player.1],
                        "section": n.section(), "ready": n.ready(), "party_slot": n.party_slot,
                    })),
                    "destinations": if m.fly_map_from_party { m.fly_destinations().iter().map(|s| s.id).collect::<Vec<_>>() } else { Vec::new() },
                })),
                "party_cursor": m.party_cursor,
                "sub_cursor": m.sub_cursor,
                "summary_cursor": m.summary_cursor_row,
                "summary_page": match m.summary_page {
                    crate::summary::Page::Info => "info",
                    crate::summary::Page::Skills => "skills",
                    crate::summary::Page::Moves => "moves",
                    crate::summary::Page::MovesInfo => "moves_info",
                },
                "summary_flow": m.field_summary_flow.map(|flow| flow.name()),
                "summary_flow_detail": m.field_summary_flow.map(|flow| format!("{flow:?}")),
                "summary_fade": m.summary_palette_fade.as_ref().map(|fade| json!({
                    "bg": fade.bg_coeff(), "obj": fade.obj_coeff(), "active": fade.active(),
                })),
                "target_bag_slot": m.target_bag_slot,
                "message": m.message,
                // The bag page's own tab and cursor (the harness drives the
                // BERRY POUCH through it).
                "pocket": m.bag_pocket,
                "state": match m.state {
                    crate::battle::MenuState::Root => "root",
                    crate::battle::MenuState::Bag => "bag",
                    crate::battle::MenuState::Party => "party",
                    crate::battle::MenuState::Summary => "summary",
                    crate::battle::MenuState::TownMap => "townmap",
                    // The Pokédex's own screens (M818: a new species opens its
                    // habitat page straight from the catch, so a driver has to
                    // be able to tell them from a mon's action window).
                    crate::battle::MenuState::Dex
                    | crate::battle::MenuState::DexArea
                    | crate::battle::MenuState::DexCategory
                    | crate::battle::MenuState::DexDetail => "dex",
                    _ => "other",
                },
                // A page's own entry (`MenuEntry`): its phase and the software
                // fade's `y`, so a driver can catch a mid-fade frame instead of
                // guessing the frame count (M655's option_menu_fade scene).
                "entry": m.menu_entry.map(|e| match e {
                    crate::battle::MenuEntry::FadeOut(_) => "fade-out",
                    crate::battle::MenuEntry::Load(_, _) => "load",
                    crate::battle::MenuEntry::FadeIn(_) => "fade-in",
                    crate::battle::MenuEntry::ReturnToRoot(_) => "return-to-field",
                }),
                "fade_y": m.fade_y(),
            });
            // These transient fields belong to SUMMARY; keep the ordinary
            // START-menu debug schema unchanged for its golden snapshots.
            if matches!(m.state, crate::battle::MenuState::Summary) {
                v["menu"].as_object_mut().unwrap().extend(summary_debug(m).as_object().unwrap().clone());
            }
            if matches!(m.state, crate::battle::MenuState::Party) && (m.party_grab.is_some() || m.party_slide.is_some()) {
                let menu_obj = v["menu"].as_object_mut().unwrap();
                menu_obj.insert("party_grab".into(), json!(m.party_grab));
                menu_obj.insert("party_slide".into(), json!(m.party_slide.as_ref().map(|s| json!({
                    "from": s.from,
                    "to": s.to,
                    "onscreen": s.onscreen,
                    "offsets": s.slot_x_offsets(),
                }))));
            }
        }
        if let Some(popup) = &self.native_field_tasks.map_name_popup {
            v["banner"] = popup.debug_snapshot();
        }
        if let Some(ScriptOverlay::TradeEntry(entry)) = &self.script_overlay {
            v["trade_entry"] = entry.debug();
        }
        if let Some(ScriptOverlay::Trade(scene)) = &self.script_overlay {
            v["trade_scene"] = json!({ "id": scene.id, "slot": scene.slot, "frame": scene.frame, "stage": scene.stage(),
                                      "phase": scene.now.phase as u16, "age": scene.now.age });
        }
        if let Some(ScriptOverlay::TradeReturn(returning)) = &self.script_overlay {
            v["trade_return"] = json!({"local_state": returning.local_state()});
        }
        if let Some(sa) = &self.sight_anim {
            v["sight"] = if let Some(id)=sa.task {
                let t=&self.native_field_tasks.pool.slots[usize::from(id)];
                json!({"phase":t.data[0],"left":t.data[3],"task":id,
                    "camera_steps":t.data[5],"function":format!("{:?}",t.function)})
            } else {json!({ "phase": sa.phase, "frame": sa.frame, "left": sa.remaining })};
        }
        if let Some(intro) = &self.encounter_intro {
            let mut enc = json!({ "frame": intro.frame, "x": intro.slice.effect_x,
                "id": intro.transition.id() });
            if let Some(wipe) = &intro.wipe {
                // The wipe's own cursor (`sClockwiseWipe_Funcs`' index), so a
                // driver can tell the turning wedge from the old blink.
                enc["phase"] = json!(wipe.phase());
            }
            v["enc"] = enc;
        }
        if let Some(intro) = &self.trainer_intro {
            let mut ti = json!({ "frame": intro.frame, "id": intro.transition.id() });
            if let Some(angled) = &intro.angled {
                // The body's own cursor: which of the seven sweeps is up and
                // how far into it (`sAngledWipes_Funcs`' index).
                ti["wipe"] = json!({ "id": angled.wipe(), "phase": angled.phase() });
            }
            if let Some(trail) = &intro.trail {
                // The five balls' own centres, so a driver can watch the
                // trail cross (M729).
                ti["balls"] = json!(trail.balls().iter().map(|b| b.x).collect::<Vec<i32>>());
            }
            v["tintro"] = ti;
        }
        if let Some(d) = &self.dialogue {
            // `turning` is up while a `\p` turn waits for its first glyph
            // (docs/regression-m897): the page and `shown` still name the page
            // on screen, which is the one the ROM's window still shows.
            v["dlg"] = json!({ "page": d.page, "pages": d.pages.len(),
                               "shown": d.revealed, "turning": d.turning_page() });
        }
        if let Some(b) = &self.battle {
            v["battle"] = json!({
                // Where the battle's own cursors sit (M590): a driver that
                // wants to throw a ball or use a potion has to *walk* these
                // menus, not mash A. `bag` rides along while the bag is up.
                "minimize_state": b.debug_minimize_state(),
                "turn_history": b.debug_turn_history(),
                "substitute_state": b.debug_substitute_state(),
                "cursor": b.debug_action_cursor(),
                "move_cursor": b.debug_move_cursor_dbg(),
                // How many moves the *active* mon has (M703): the driver's
                // move-menu walk needs this, not the party lead's count — a
                // switch-in with fewer moves is a different list.
                "move_count": b.debug_move_count(),
                // Field party data is frozen during the fight; switches and
                // Transform can change the active moves and remaining PP.
                "player_species": b.player.species,
                "moves": b.player.moves.iter().map(|(name,_)|name).collect::<Vec<_>>(),
                "pp": b.player.moves.iter().map(|(_,pp)|pp).collect::<Vec<_>>(),
                "usable_moves": b.debug_usable_moves(&self.pokedex),
                "item_target": b.debug_item_target(),
                "switch_cursor": b.debug_switch_cursor_dbg(),
                // …and the screen's own refusal line, if the row under the
                // cursor was turned down (M1079: without it a driver walking
                // the party screen cannot tell "the switch is resolving" from
                // "this row is refused and the screen is still up").
                "switch_msg": b.debug_switch_msg_dbg(),
                // The battle's own party order (`name, hp, max` a row): the
                // field's `party` above is frozen at the battle's start, so a
                // driver that has to switch a *particular* mon in reads the
                // row from here (M1079 — the m29 ladder's own aim).
                "party": b.debug_party_rows_dbg(),
                "bag": (b.debug_phase() == "bag").then(|| {
                    let rows: Vec<&str> = b
                        .bag_state
                        .rows(&self.bag, firered_data::ItemDb::shared())
                        .iter()
                        .map(|(n, _)| n.as_str())
                        .collect();
                    let menu = b.bag_state.menu.as_ref().map(|(rows, cur)| json!({
                        "rows": rows, "cursor": cur,
                    }));
                    json!({
                        "pocket": b.bag_state.pocket,
                        "pocket_name": crate::battle::StartMenu::POCKETS
                            .get(b.bag_state.pocket).copied().unwrap_or("?"),
                        "cursor": b.bag_state.cursor,
                        "rows": rows,
                        "menu": menu,
                    })
                }),
                "foe": b.enemy.species, "foe_lv": b.enemy.level,
                "genders": [format!("{:?}", b.player.gender()), format!("{:?}", b.enemy.gender())],
                // Turn order inputs (M583): the two effective speeds.
                "speeds": [b.debug_eff_speed(true), b.debug_eff_speed(false)],
                "player_first": b.debug_player_first(),
                "foe_hp": b.enemy.hp, "foe_max": b.enemy.max_hp,
                "phase": b.debug_phase(),
                "hp": b.player.hp, "max": b.player.max_hp,
                "trainer": b.trainer_name,
                "terrain": b.terrain,
                "pic": b.trainer_pic.clone(),
                // The box's line(s) flattened for the harness's own checks
                // (M868: the item party screen's band line is the box while it
                // is up, so the heal's "…restored by {n} point(s)." shows here
                // too).
                "msg": b
                    .item_party_line
                    .clone()
                    .unwrap_or_else(|| b.message.join(" | ")),
                // The send-out's clock (docs/regression-m420): null until the
                // greeting is paged, then the frame count of its timeline.
                "sendout": b.sendout_t,
                "foe_sendout": b.foe_sendout_t,
                // The running battle-anim script (M583): its label and how
                // many frames it has run, so an oracle scene can shoot the
                // same animation frame on both sides.  `terrain_x` is the
                // background's own horizontal scroll while the script runs
                // (`gBattle_BG3_X`, M877/M881) — a driver that wants the
                // shake's extreme frame reads it instead of guessing.
                "anim": b.move_anim.as_ref().map(|a| {
                    // What moves the two battler *sprites* this frame (M1017):
                    // `shake` is what the script's own `ShakeMon`/`ShakeMon2`/
                    // `ShakeMonInPlace` tasks have written, `shake_drawn` the
                    // same one frame on (the OAM buffer's own lag, which is
                    // what the frame draws of it), `drawn` the Lunge/Dip
                    // account (also lagged) and `off` the sum the renderer puts
                    // on each sprite.  A probe reads these instead of guessing
                    // which of the three moved a sprite.
                    let off = b.debug_mon_sprite_offsets();
                    let sh = a.live_mon_shake();
                    let shd = a.mon_shake();
                    let dr = a.drawn_mon_sprite_offsets();
                    // The tilt `RotateMon*` left on a battler's picture: `rot`
                    // is the task's own write (what the ROM's `gOamMatrices`
                    // carries on that frame), `rot_drawn` the same value one
                    // frame on — the one the frame draws (M1029).
                    let (rot, rotd) = (a.mon_rotation(), a.drawn_mon_rotation());
                    let (visual_count, sound_count) = a.live_task_counts();
                    json!({
                        "label": a.script_label(),
                        "attacker_is_player": a.attacker_is_player(),
                        "frame": a.frame,
                        "visual_count": visual_count,
                        "sound_count": sound_count,
                        "rng_state": b.rng.state(),
                        "terrain_x": a.terrain_x(),
                        "cpu_terrain_x": a.cpu_terrain_x(),
                        // `AnimTask_ShakeBattleTerrain`'s own register
                        // (`gBattle_BG3_Y`, M1027) — nothing renders it yet,
                        // so a driver reads the shake's vertical phase here.
                        "terrain_y": a.terrain_y(),
                        "off": {"enemy": [off.0, off.1], "player": [off.2, off.3]},
                        "shake": {"enemy": [sh.0, sh.1], "player": [sh.2, sh.3]},
                        "shake_drawn": {
                            "enemy": [shd.0, shd.1], "player": [shd.2, shd.3]
                        },
                        "drawn": {"enemy": [dr.0, dr.1], "player": [dr.2, dr.3]},
                        "rot": { "enemy": rot.0, "player": rot.1 },
                        "rot_drawn": { "enemy": rotd.0, "player": rotd.1 },
                    })
                }),
                // The resolving beat's own clock and the step's length (M1014):
                // the old fixed 60-frame hold is gone, so a driver that wants the
                // beat's end reads these instead of counting frames.
                "beat": { "t": b.debug_beat().0, "len": b.debug_beat().1 },
                // The first battle's Oak page while it owns the frame (M1014):
                // its clock (`t`, 0 = the foe's HP bar landing), whether the
                // window has swapped in, how many characters of its line are up
                // and whether the line has finished printing.
                "party_menu": b.single_party_debug(),
                "replacement": b.single_replacement_debug(),
                "oak_page": b.debug_oak_page().map(|(t, win, revealed, typed)| json!({
                    "t": t, "window": win, "revealed": revealed, "typed": typed,
                })),
                // The message box's current page (the battle's own text), so a
                // scene can see *when* it is up relative to the animation
                // (docs/regression-m685).  While the item's party screen is up
                // its own band line is what the box shows instead (M868: the
                // heal's "…'s HP was restored by {n} point(s)." lives there).
                "message": b
                    .item_party_line
                    .clone()
                    .map(|line| vec![line])
                    .unwrap_or_else(|| b.message.clone()),
            });
            if let Some(pending)=b.debug_pending_single_damage() {v["battle"]["data_hp"]=pending;}
            if let Some(text)=b.native_text_debug() {v["battle"]["printer"]=text;}
            if let Some(opening)=b.trainer_opening_debug() {v["battle"]["opening"]=opening;}
            if let Some(mut sendout)=b.native_sendout_debug() {
                sendout["primary_cry_active"]=json!(self.sfx.native_cry_primary_active());
                sendout["tasks"]=json!(self.native_field_tasks.pool.slots.iter().enumerate()
                    .filter(|(_,task)|task.active).map(|(id,task)|json!({
                        "id":id,"function":format!("{:?}",task.function),"priority":task.priority,
                        "prev":task.prev,"next":task.next,"data":task.data})).collect::<Vec<_>>());
                v["battle"]["native_sendout"]=sendout;
            }
        }
        if let Some(d) = &self.double_battle {
            v["dbattle"] = json!({
                "phase": d.debug_phase(),
                "anim": d.debug_animation(),
                "strike": d.debug_strike_controller(),
                "present": d.double_present_projection(),
                "action_finished": d.action_finished_projection(),
                "battlers": d.action_finished_battlers_projection(),
                "turn": d.turn,
                "weather": d.weather,
                "weather_permanent": d.weather_permanent,
                "abilities": [d.player[0].mon.ability.clone(),d.enemy[0].mon.ability.clone(),d.player[1].mon.ability.clone(),d.enemy[1].mon.ability.clone()],
                "hp": [d.player[0].mon.hp, d.player[1].mon.hp],
                "max": [d.player[0].mon.max_hp, d.player[1].mon.max_hp],
                "foe_hp": [d.enemy[0].mon.hp, d.enemy[1].mon.hp],
                "trainer": d.trainer_name,
                "cursor": d.cursor,
                "target_cursor": d.target_cursor,
                "action_list": d.action_list,
                "selection_page": d.debug_selection_page(),
                "party_menu": d.required_party_debug(),
                "players": d.player.iter().map(|p| json!({
                    "sp": p.mon.species, "lv": p.mon.level, "hp": p.mon.hp, "max": p.mon.max_hp,
                    "moves": p.mon.moves.iter().map(|(n, _)| n).collect::<Vec<_>>(),
                    "pp": p.mon.moves.iter().map(|(_, pp)| pp).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
                "foes": d.enemy.iter().map(|p| json!({
                    "sp": p.mon.species, "lv": p.mon.level, "hp": p.mon.hp, "max": p.mon.max_hp,
                })).collect::<Vec<_>>(),
                "usable_moves": [d.debug_usable_moves(&self.pokedex, 0), d.debug_usable_moves(&self.pokedex, 1)],
                "msg": d
                    .bag_state
                    .as_ref()
                    .and_then(|s| s.msg.clone())
                    .or_else(|| d.box_text())
                    .unwrap_or_default(),
            });
            if let Some(menu) = d.required_summary_menu() {
                let mut summary = summary_debug(menu);
                summary["summary_flow"] = if d.debug_phase() == "summary" {
                    serde_json::Value::Null
                } else { json!(d.debug_phase()) };
                summary["turn"] = json!(d.turn);
                summary["rng_calls"] = json!(d.rng.calls());
                summary["active_party_indices"] = json!(d.slot_party_index);
                v["dbattle"]["summary"] = summary;
            }
        }
        if let Some(i) = &self.intro {
            v["intro"] = json!({
                "page": i.page, "shown": i.revealed,
                "naming": i.name_entry.is_some(),
                "naming_ready": i.name_entry.is_some() && i.naming_transition.is_none(),
                // The Pikachu pieces' animation clock and the frame each is
                // showing: the oracle docks against these (M604).
                "pika_frames": i.pika_frames,
                "pika_body": i.pika_body.image(firered_data::sprite_anims::PIKACHU_BODY_ANIM),
                "pika_ears": i.pika_ears.image(firered_data::sprite_anims::PIKACHU_EARS_ANIM),
                "pika_eyes": i.pika_eyes.image(firered_data::sprite_anims::PIKACHU_EYES_ANIM),
                "pika_fade": i.pika_fade,
                // The printer's own place: which `\p` paragraph it is on and
                // how many the message has (the oracle's drive stops on the
                // last one, docs/regression-m611).
                "sub": i.sub,
                "subs": i.current_text(&IntroScene::page_texts(), "", "")
                    .map(|t| Dialogue::new(&t).pages.len())
                    .unwrap_or(0),
                "flip": i.flip.map(|f| f.frame),
                // 操作说明那条翻页链（M903）自己的帧号与入场淡入的系数：条数与
                // `exit` 同一条约定（press 那一帧 = 0）。驱动器靠这两条等
                // 「翻页走完」「入场淡入走完」——在那两段里按键会被整段吞掉。
                "guide_flip": i.guide_flip.map(|f| f.frame),
                "guide_entry": i.guide_entry,
                // 操作说明那颗 Ⓐ 光标自己的钟（`text_cursor_y2` 的输入）：驱动器
                // 靠它把按下 A 的那一帧摆到与真机同一相位上（翻页那条链的窗口
                // 里有它两次 bob）。
                "guide_frames": i.guide_frames,
                // 那颗 Ⓐ 光标**自己**的钟（`text_cursor_y2` 的输入，M904）：
                // 与 `guide_frames`/`pika_frames` 分开 —— 翻页那 9 帧它不走，
                // 皮卡丘页也在别处重起。驱动器靠它对齐相位。
                "cursor_frames": i.cursor_frames,
                // 离场链（M901）自己的帧号：`Some(n)` = 从皮卡丘第 3 页那次
                // 离场 press 起第 n 帧（press 那一帧 = 0），`None` = 不在链上。
                // 驱动器/探针靠它对齐那 289 帧。
                "exit": i.exit.as_ref().map(|e| e.frame),
                // M910：NidoranF 那一段（[`Nidoran`]）自己的帧号 —— 0 = 现身
                // 那一格（球建出来那一帧）。驱动器靠它锚定那 72 帧的窗口。
                "nidoran": i.nidoran.as_ref().map(|n| n.frame),
                // 链上那两个段位（探针用）：收回那一段的帧号、`tTimer` 那道门。
                "nidoran_recall": i.nidoran.as_ref().and_then(|n| n.recall.as_ref()).map(|r| r.frame),
                "nidoran_gate": i.nidoran_gate,
            });
        }
        if let Some(h) = &self.egg_hatch {
            v["hatch"] = json!({
                "phase": h.phase, "species": h.species,
                "egg_cb": h.egg.cb, "shards": h.shards.len(),
                "mon": h.mon_visible, "fade": h.palette.as_ref().map(|p|p.bg_coeff()),
                "prompt": h.message.as_ref().map(|p|p.debug_snapshot()), "choice": h.choice_cursor,
                "naming": h.naming.is_some(),
                "naming_state": h.naming.as_ref().map(|n|n.debug()),
            });
        }
        if let Some(healing) = &self.poke_heal {
            v["healing_native"] = healing.debug_state();
        }
        if self.ss_anne.task(&self.native_field_tasks).is_some() || !self.ss_anne_sprites.is_empty() {
            v["ss_anne"] = json!({
                "task": self.ss_anne.debug(&self.native_field_tasks),
                "sprites": self.ss_anne_sprites.iter().map(|s|s.debug()).collect::<Vec<_>>(),
                "hull_x2": self.npcs.iter().find(|n|n.sprite_name=="ss_anne").map(|n|n.sprite_x2),
            });
        }
        if self.map.name() == "NavelRock_Summit" || self.native_field_tasks.active_count() != 0 {
            v["navel_rock"] = self.navel_rock_debug_state();
        }
        if let Some(diploma)=&self.diploma {v["diploma"]=diploma.debug();}
        if self.map.name()=="BirthIsland_Exterior" {v["deoxys_triangle"]=self.deoxys_triangle.debug(&self.native_field_tasks);}
        v
    }

    /// Open the audio output device (M512, `audio` feature only) and start
    /// playing the rendered SEs. Returns the backend's status line
    /// (`"cpal default device @ 44100 Hz"`, or `"silent: …"` on a machine
    /// with no output device). Only the windowed run calls this.
    #[cfg(feature = "audio")]
    pub fn enable_audio(&mut self) -> String {
        self.sfx.enable_audio()
    }

    // ── debug-server observation helpers (server-only; never in traces) ──

    /// Debug position (server `get_position`): map name + rom map id +
    /// tile + facing, avoiding cross-module access to private fields.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_position(&self) -> serde_json::Value {
        use serde_json::json;
        let (x, y) = self.actor.tile();
        json!({
            "map": self.map.name(),
            "mid": firered_data::rom_maps::map_id_of(self.map.name()),
            "x": x,
            "y": y,
            "facing": format!("{:?}", self.actor.facing()).to_lowercase(),
        })
    }

    /// Whether a dialogue box is open (server skip_dialogue gate).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_dialogue_open(&self) -> bool {
        self.dialogue.is_some() || self.script_field_display_present() || self.legacy_field_yes_no_pending()
    }

    /// The server's `get_state`: the cross-engine [`Self::debug_state`]
    /// schema plus server-only extras (dialogue/shop text) that traces
    /// deliberately omit.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_server_state(&self) -> serde_json::Value {
        use serde_json::json;
        let mut v = self.debug_state();
        let obj = v.as_object_mut().expect("debug_state is an object");
        obj.insert("native_field_message".into(),self.native_field_message.debug());
        obj.insert("itemfinder".into(),self.itemfinder_debug());
        obj.insert("poke_flute".into(),json!(self.poke_flute.map(|t|format!("{:?}",t.phase))));
        obj.insert("field_interaction".into(),self.debug_field_interaction());
        obj.insert("native_script_ram".into(),self.script_run.as_ref().and_then(|run|run.ram_snapshot()).unwrap_or(serde_json::Value::Null));
        obj.insert("debug_last_input".into(), json!(self.debug_harness.last_input));
        obj.insert("location_warp_id".into(),json!(self.location_warp_id));
        obj.insert("surfing".into(),json!(self.surfing));
        obj.insert("water_action".into(),json!(self.surf_effect.is_some() || self.stop_surf.is_some() || self.waterfall.is_some()));
        obj.insert("darkness".into(),json!(self.darkness_active()));
        obj.insert("cut_uses".into(),json!(self.game_stats.get("GAME_STAT_USED_CUT")));
        obj.insert("rock_smash_uses".into(),json!(self.game_stats.get("GAME_STAT_USED_ROCK_SMASH")));
        obj.insert("grass_3x3".into(),json!(self.count_grass_around_player()));
        obj.insert("daycare_four_island".into(),json!([
            self.daycare_four_island.as_ref().map(|dc| json!({
                "sp": dc.mon.species,
                "lv": dc.mon.level,
                "steps": dc.steps,
                "mail": dc.mail.is_some(),
            })),
            self.daycare2.as_ref().map(|dc| json!({
                "sp": dc.mon.species,
                "lv": dc.mon.level,
                "steps": dc.steps,
                "mail": dc.mail.is_some(),
            })),
        ]));
        obj.insert("daycare_breeding".into(),json!({
            "offspring_personality": self.daycare_breeding.offspring_personality,
            "step_counter": self.daycare_breeding.step_counter,
        }));
        obj.insert("daycare_uses".into(),json!(self.game_stats.get("GAME_STAT_USED_DAYCARE")));
        obj.insert("hatched_eggs".into(),json!(self.game_stats.get("GAME_STAT_HATCHED_EGGS")));
        obj.insert("pokemon_trades".into(),json!(self.game_stats.get("GAME_STAT_POKEMON_TRADES")));
        obj.insert("trainer_card_stars".into(),json!(self.generated_trainer_card().stars));
        obj.insert("options".into(),json!({
            "text_speed": self.text_speed,
            "battle_anim": self.battle_anim,
            "battle_style_set": self.battle_style_set,
            "sound_stereo": self.sfx.sound_stereo(),
            "button_mode": self.button_mode,
            "frame_type": self.frame_type,
        }));
        if let Some(task) = self.vs_seeker_task.as_ref() {
            obj.insert("vs_seeker_task".into(), json!({"phase":task.phase,"effect":task.effect,
                "delay":task.delay,"beep_delay":task.beep_delay,"beeps":task.beeps,"response":task.response}));
        }
        if self.vs_seeker_reset_pending {
            obj.insert("vs_seeker_task".into(),json!({"phase":4,"effect":3,"response":0,"beeps":0}));
        }
        let idle_objects:Vec<_>=self.npcs.iter().filter(|n|n.active && n.trainer_idle.is_some())
            .map(|n|{let idle=n.trainer_idle.unwrap();json!({"local_id":n.local_id_num,"movement_type":n.movement_type,
                "x2":n.sprite_x2,"y2":n.jump_z,"movement_step":idle.movement_step,"action_step":idle.action_step,
                "phase":idle.phase,"timer":idle.timer,"angle":idle.angle,"single_active":idle.single_active,
                "number":n.animation.number,"image":n.animation.image,"error":n.animation_error.map(|e|format!("{e:?}"))})}).collect();
        if !idle_objects.is_empty() {obj.insert("trainer_idle_objects".into(),json!(idle_objects));}
        obj.insert("player_animation".into(),json!({"graphics":self.player_animation_graphics,
            "number":self.player_animation.number,"command":self.player_animation.command,"delay":self.player_animation.delay,
            "image":self.player_animation.image,"loop":self.player_animation.loop_counter,"beginning":self.player_animation.beginning,
            "ended":self.player_animation.ended,"paused":self.player_animation.paused,"h_flip":self.player_animation.h_flip,
            "v_flip":self.player_animation.v_flip,"error":self.player_animation_error.map(|e|format!("{:?}",e))}));
        obj.insert("camera_objects".into(),json!(self.camera_events.iter().filter(|c|c.active).map(|c|json!({
            "map":c.map,"current":c.current,"position":c.position,
            "facing":format!("{:?}",c.facing).to_lowercase(),"inanimate":c.inanimate,
            "frozen":c.animation_pause_before_freeze.is_some(),
            "animation":{"number":c.animation.number,"command":c.animation.command,"delay":c.animation.delay,
                "image":c.animation.image,"loop":c.animation.loop_counter,"beginning":c.animation.beginning,
                "ended":c.animation.ended,"paused":c.animation.paused,"h_flip":c.animation.h_flip,
                "v_flip":c.animation.v_flip,"error":c.animation_error.map(|e|format!("{:?}",e))}
        })).collect::<Vec<_>>()));
        // The Trainer Tower run (M579): the mode, the floor the player is on,
        // the floors cleared, the clock and the owner flags — what a content
        // case checks the tower by.
        obj.insert(
            "tower".to_string(),
            match &self.tower {
                Some(tw) => json!({
                    "mode": tw.mode,
                    "floor": tw.floor,
                    "floors_cleared": tw.floors_cleared,
                    "clock_frames": tw.clock_frames,
                    "spoke_to_owner": tw.spoke_to_owner,
                    "received_prize": tw.received_prize,
                    "checked_final_time": tw.checked_final_time,
                    "has_lost": tw.has_lost,
                }),
                None => serde_json::Value::Null,
            },
        );
        // Every PlaySE since boot: `[{frame, id, name}, …]`, newest last
        // (M510). The window is capped, so `sfx_total` is what counts them all.
        // The script's `multichoice` window (M575) — a screen that owns input
        // but sits outside the `mode` chain above (the script tick keeps it up
        // while the field is otherwise idle), so a harness driving a business
        // that answers one (the Poké Center nurses' YES/NO) has to be able to
        // see it: rows + cursor, the two things answering needs (M588) — and,
        // since M1080, the rows' own labels: whose list it is is the other
        // half of a gate the *same* command arm picks between
        // (`MULTICHOICE_ISLAND_23` vs `MULTICHOICE_SEAGALLOP_V23` is one
        // VERMILION row).
        if let Some(mc) = &self.multichoice {
            obj.insert(
                "mchoice".into(),
                json!({
                    "rows": mc.row_count(),
                    "cursor": mc.row_cursor(),
                    "items": mc.row_labels(),
                }),
            );
        }
        // The rod's own task (M766): its state, the round's dots and the
        // window — what a driver waits on instead of guessing frame counts
        // (the cast waits 60 frames, a dot lands every 20).
        if let Some(f) = &self.fishing {
            obj.insert(
                "fishing".into(),
                json!({
                    "rod": f.rod,
                    "step": f.step,
                    "dots": f.num_dots,
                    "dots_required": f.dots_required,
                    "window": f.msgbox,
                    "line": f.text.as_ref().map(|d| {
                        d.pages
                            .iter()
                            .map(|p| p.iter().cloned().collect::<Vec<_>>().join(" "))
                            .collect::<Vec<_>>()
                    }),
                }),
            );
        }
        // The whiteout count (see `FireRedGame::whiteouts`): the one signal
        // that tells a driver "that jump was a fainted party, not a warp".
        obj.insert("whiteouts".into(), serde_json::json!(self.whiteouts));
        if let Some(text) = &self.whiteout_text {
            // The wake-up message (M705): the field is locked while it prints.
            obj.insert(
                "whiteout".into(),
                text.debug(),
            );
        }
        // The field-poison chain (M710): its boxes come *before* the warp, so
        // a driver has to page them while the whiteout count is still old.
        let poison_script = self
            .script_run
            .as_ref()
            .map(|r| r.label == "EventScript_FieldPoison")
            .unwrap_or(false);
        if poison_script || self.pending_cb2_whiteout || self.whiteout_recovery_fade.is_some() {
            obj.insert("whiteout_pending".into(), serde_json::json!(true));
        }
        if let Some(f) = self.whiteout_blackout {
            obj.insert("whiteout_blackout".into(), serde_json::json!(f));
        }
        obj.insert("sfx".into(), self.sfx.json());
        obj.insert("sfx_total".into(), json!(self.sfx.total()));
        if let Some(d) = &self.dialogue {
            let full: Vec<String> = d
                .pages
                .iter()
                .map(|p| p.iter().cloned().collect::<Vec<_>>().join(" "))
                .collect();
            obj.insert("dtext".into(), json!(full));
            obj.insert("dpage".into(), json!(d.page));
            obj.insert("dready".into(), json!(d.finished_page()));
            // The `\l` window scroll (M550): how many scrolls have run on this
            // page, how far the running one has lifted the window, whether it
            // is parked on the down arrow (`wait` = the line whose `\l` it
            // is), and which page line sits in the box's first row.
            obj.insert(
                "dscroll".into(),
                json!({
                    "done": d.scrolls_done,
                    "px": d.scroll_px,
                    "running": d.scroll_running,
                    "start": d.scroll_start,
                    "settle": d.scroll_settle,
                    "wait": d.scroll_wait(),
                    "top": d.top_line(),
                }),
            );
            // MSGBOX_YESNO prompt state (the Cinnabar quiz doors): the option
            // row and which entry the cursor is on.
            if let Some(choice) = &d.choice {
                obj.insert("dchoice".into(), json!(choice));
                obj.insert("dchoice_cursor".into(), json!(d.cursor));
                obj.insert("dchoice_live".into(), json!(d.awaiting_choice()));
            }
        }
        if let Some(p) = &self.pc_menu {
            obj.insert("pc_page".into(), json!(p.page));
            obj.insert("pc_enter".into(), json!(p.enter.is_some()));
            obj.insert("pc_exit".into(), json!(p.exit.is_some()));
            if let Some(storage) = &p.storage {
                obj.insert("pc_storage".into(), storage.debug());
            }
            // M890: `CreatePCMenu`'s selector is up (the field terminal's
            // first screen, page 0 as well)…
            obj.insert("pc_select".into(), json!(p.selecting));
            obj.insert("pc_cursor".into(), json!(p.cursor));
            obj.insert("pc_hof_return_wait".into(), json!(p.hof_return_wait));
            // …and `Task_OnBPressed`'s 「Continue BOX?」, whose YES is the
            // default (`row == 0`): a driver that only wants the field has to
            // answer it rather than press B again.
            obj.insert("pc_leaving".into(), json!(p.leaving));
            // M891: the `msgbox` page that is up (the boot line, the
            // "Accessed…" ones), if any — each is one A (or B).
            obj.insert("pc_msg".into(), json!(p.msgs.first()));
            obj.insert("pc_item_msg".into(), json!(p.message));
            obj.insert("pc_submenu".into(), json!(p.submenu));
            obj.insert("pc_qty".into(), json!(p.quantity));
        }
        obj.insert(
            "pc_items".into(),
            json!(self.pc_items.slots.iter().map(|(n, c)| format!("{n}x{c}")).collect::<Vec<_>>()),
        );
        if let Some(b) = &self.battle {
            if let Some(bobj) = obj.get_mut("battle").and_then(|v| v.as_object_mut()) {
                if let Some(extra) = b.debug_server_extras().as_object() {
                    bobj.extend(extra.clone());
                }
            }
        }
        if let Some(pouch) = &self.pouch {
            let pouch_rows = PouchMenu::rows(&self.bag, &self.items);
            let (stage_name, menu_row, qty, yes) = match &pouch.stage {
                PouchStage::List => ("List", None, None, None),
                PouchStage::Menu { row } => ("Menu", Some(*row), None, None),
                PouchStage::TossHowMany { qty, .. } => ("TossHowMany", None, Some(*qty), None),
                PouchStage::TossConfirm { qty, yes, .. } => ("TossConfirm", None, Some(*qty), Some(*yes)),
                PouchStage::TossDone { qty, .. } => ("TossDone", None, Some(*qty), None),
            };
            obj.insert(
                "pouch".into(),
                json!({
                    "cursor": pouch.cursor,
                    "row": pouch.row,
                    "scroll": pouch.scroll,
                    "rows": pouch_rows.len(),
                    "items": pouch_rows,
                    "stage": stage_name,
                    "menu_row": menu_row,
                    "qty": qty,
                    "yes": yes,
                    "notice": pouch.notice,
                }),
            );
        }
        if let Some(write) = &self.easy_chat {
            obj.insert(
                "chat".into(),
                json!({
                    "mon": write.mon,
                    "item": write.item,
                    "from_bag": write.from_bag,
                    "stage": match write.screen.stage {
                        crate::easy_chat::Stage::Field => "field",
                        crate::easy_chat::Stage::Footer => "footer",
                        crate::easy_chat::Stage::Group => "group",
                        crate::easy_chat::Stage::Word => "word",
                    },
                    "fields": (0..9)
                        .map(|i| write.screen.field_text(i).map(|w| w.to_string()))
                        .collect::<Vec<_>>(),
                    "group": write.screen.group_id(),
                    "word": write.screen.selected_word(),
                    "message": match write.screen.message() {
                        crate::easy_chat::Message::Instructions => "instructions",
                        crate::easy_chat::Message::Confirm => "confirm",
                        crate::easy_chat::Message::Cancel => "cancel",
                        crate::easy_chat::Message::DeleteAll => "delete-all",
                    },
                }),
            );
        }
        if let Some(view) = &self.mail_view {
            obj.insert(
                "mail".into(),
                json!({
                    "item": view.item,
                    "message": view.message,
                    "words": view.words,
                    "author": view.author,
                    "stage": match view.stage {
                        MailStage::FadeIn(_) => "fade-in",
                        MailStage::Shown => "shown",
                        MailStage::FadeOut(_) => "fade-out",
                    },
                    "fade": view.fade(),
                    "back": match view.back {
                        MailBack::Bag => "bag",
                        MailBack::Party => "party",
                        MailBack::Mailbox => "mailbox",
                    },
                }),
            );
        }
        if let Some(view) = &self.native_mail_view {
            obj.insert("mail_native".into(), view.reader.debug_snapshot());
        }
        if self.native_mailbox.is_some() {
            obj.insert("mailbox_native".into(), self.native_mailbox_debug());
        }
        if let Some(host) = &self.native_party_mail_take {
            obj.insert("party_mail_native".into(), host.debug());
        }
        if let Some(host) = &self.native_party_item_give {
            obj.insert("party_item_native".into(), host.debug());
        }
        if let Some(host) = &self.native_party_bag_parent {
            obj.insert("native_party_bag_parent".into(), host.debug());
        }
        let memory=&self.bag_menu_memory;
        obj.insert("bag_navigation".into(),json!({"pocket":memory.pocket,"bag_open":memory.bag_open,
            "main":memory.main.map(|p|json!({"row":p.row,"scroll":p.scroll})),
            "tm":{"row":memory.tm.row,"scroll":memory.tm.scroll},
            "berry":{"row":memory.berry.row,"scroll":memory.berry.scroll}}));
        if let Some(scene) = &self.native_fame_checker {
            obj.insert("fame_checker_native".into(),scene.debug());
        }
        // Shared read-only observation for native and browser HELP playback.
        obj.insert("help".into(),self.help.debug_state());
        let help_owner = self.debug_help_owner();
        obj.insert("help_seen_intro_flag".into(), help_owner["seen_intro_flag"].clone());
        obj.insert("help_owner_key".into(), help_owner["key"].clone());
        obj.insert("help_save_owner".into(), help_owner);
        obj.insert("help_audio".into(), json!({
            "bgm_volume": self.sfx.bgm_volume(),
            "tasks_suspended": self.sfx.tasks_suspended(),
            "volume_reduction_disabled": self.sfx.help_volume_reduction_disabled(),
        }));
        if let Some(host) = &self.native_field_tutor {
            obj.insert("field_tutor_native".into(), host.debug());
        }
        if let Some(host) = &self.native_party_choose {
            obj.insert("party_choose_native".into(), host.debug());
        }
        if let Some(host) = &self.native_move_relearner {
            obj.insert("move_relearner_native".into(), host.debug());
        }
        if let Some(host) = &self.native_move_deleter {
            obj.insert("move_deleter_native".into(), host.debug());
        }
        if let Some(host) = &self.field_naming {
            obj.insert("field_naming".into(), host.debug());
        }
        if let Some(host) = &self.caught_naming {
            obj.insert("caught_naming".into(), host.debug());
        }
        if let Some(write) = &self.easy_chat {
            obj.insert("easy_chat_native".into(), write.screen.debug_snapshot());
        }
        if let Some(chat) = &self.profile_chat {
            obj.insert("profile_chat_native".into(), chat.debug_snapshot());
        }
        if let Some(vm) = &self.vending {
            obj.insert(
                "vending".into(),
                json!({
                    "cursor": vm.menu.cursor,
                    "stage": counter_stage_name(vm.stage),
                    "rows": vm
                        .menu
                        .rows
                        .iter()
                        .map(|r| json!({ "label": r.label, "tail": r.tail }))
                        .collect::<Vec<_>>(),
                    "window": vm.menu.window(),
                }),
            );
        }
        if let Some(tg) = &self.thirsty_girl {
            obj.insert(
                "thirsty_girl".into(),
                json!({
                    "cursor": tg.menu.cursor,
                    "stage": counter_stage_name(tg.stage),
                    "rows": tg.menu.rows.iter().map(|r| json!({ "label": r.label })).collect::<Vec<_>>(),
                    "window": tg.menu.window(),
                }),
            );
        }
        if let Some(cc) = &self.coin_counter {
            obj.insert(
                "coin_counter".into(),
                json!({
                    "cursor": cc.menu.cursor,
                    "stage": counter_stage_name(cc.stage),
                    "rows": cc
                        .menu
                        .rows
                        .iter()
                        .map(|r| json!({ "label": r.label, "tail": r.tail }))
                        .collect::<Vec<_>>(),
                    "window": cc.menu.window(),
                }),
            );
        }
        if let Some(pm) = &self.prize_menu {
            obj.insert(
                "prize".into(),
                json!({
                    "kind": match pm.kind {
                        PrizeKind::Mons => "mons",
                        PrizeKind::Tms => "tms",
                        PrizeKind::Items => "items",
                    },
                    "rows": pm
                        .rows
                        .iter()
                        .map(|(key, coins)| json!({ "key": key, "coins": coins }))
                        .collect::<Vec<_>>(),
                    "cursor": pm.menu.cursor,
                    "stage": match pm.stage {
                        CounterStage::Greeting => "greeting",
                        CounterStage::Choose => "choose",
                        CounterStage::Confirm => "confirm",
                        CounterStage::Result => "result",
                    },
                }),
            );
        }
        if let Some(s) = &self.shop {
            obj.insert(
                "shop".into(),
                json!({
                    "phase": format!("{:?}", s.phase),
                    "field_task": s.field_task.and_then(|id| {
                        let task=&self.native_field_tasks.pool.slots[usize::from(id)];
                        task.active.then(||json!({"id":id,"priority":task.priority,"function":format!("{:?}",task.function)}))
                    }),
                    "entry_cursor": s.entry_cursor,
                    "buy_ready": s.buy_ready(),
                    "video": s.video.debug(),
                    "return_message_started": s.return_message_started,
                    "field_return": s.returning.as_ref().map(|r|json!({"state":r.state,"callback_pending":s.return_callback_pending,
                        "weather_fading_in":r.weather_fading_in,"weather_main_ready":r.weather_main_ready,
                        "visible_bg":r.visible.0,"visible_obj":r.visible.1,
                        "palette_active":r.fade.as_ref().is_some_and(|f|f.active()),
                        "cpu_bg":r.fade.as_ref().map_or(r.weather_coefficient,|f|f.bg_coeff()),
                        "cpu_obj":r.fade.as_ref().map_or(r.weather_coefficient,|f|f.obj_coeff())})),
                    "inventory": s.inventory.as_ref().map(|i| i.debug()),
                    "buy_text": s.buy_text.map(|stage|format!("{:?}",stage)),
                    "buy_charge": s.buy_charge,
                    "buy_windows": s.buy_windows.debug(),
                    "buy_list": s.buy_list.debug(),
                    "buy_viewport": s.buy_viewport.as_ref().map(|v|v.debug()),
                    "scroll_top": s.scroll_top,
                    "buy_printer": s.buy_printer.as_ref().map(crate::mail_message::MailMessage::debug_snapshot),
                    "sell_windows": s.sell_windows.debug(),
                    "sell_text": s.sell_text.map(|stage| format!("{:?}",stage)),
                    "sell_printer": s.sell_printer.as_ref().map(crate::mail_message::MailMessage::debug_snapshot),
                    "map_section": s.map_section,
                    "history": s.history.entries().map(|e|json!({"kind":e.kind,"item":e.last_item,
                        "quantity":e.quantity,"money":e.total_money,"multiple":e.multiple_transactions})),
                    "stock": s.stock,
                    "cursor": s.cursor,
                    "message": s.message,
                    "sell": s.sell,
                    "tm_mart": s.tm_mart,
                    // The live amount dialogue, if any: item, how many, the
                    // ceiling, and whether the "…Okay?" row is up.
                    "prompt": s.prompt.as_ref().map(|p| json!({
                        "item": p.item,
                        "qty": p.qty,
                        "max": p.max,
                        "confirm": p.confirm,
                        "yes": p.yes,
                    })),
                    "await_ack": s.await_ack,
                }),
            );
        }
        if let Some(i) = &self.intro {
            if let Some(ne) = &i.name_entry {
                obj.insert(
                    "name".into(),
                    json!({
                        "name": ne.name,
                        "rival": ne.rival,
                        "x": ne.x,
                        "y": ne.y,
                        "page": ne.page,
                        "max": ne.max,
                        "ready": ne.keyboard_ready() && i.naming_transition.is_none(),
                    }),
                );
            }
            obj.insert(
                "intro_detail".into(),
                json!({
                    "gender_menu_open": i.gender_menu_open,
                    "player_female": i.player_female,
                    "name_confirm_open": i.name_confirm_open,
                    "name_confirm_cursor": i.name_confirm_cursor,
                    "rival_choices": i.rival_choices,
                    "finale": i.finale.is_some(),
                    "guide_exit": i.guide_exit.is_some(),
                    "printer_idle": i.printer_idle(),
                    "current_text": i.current_text(&IntroScene::page_texts(), &self.player_name, &self.rival_name),
                }),
            );
        }
        obj.insert("new_game_scene".into(), json!(self.new_game.is_some()));
        obj.insert("new_game_arrival".into(), json!(self.new_game_arrival.is_some()));
        obj.insert("player_female".into(), json!(self.player_female));
        obj.insert("trainer_id".into(), json!(self.trainer_id));
        obj.insert("different_save_file".into(), json!(self.different_save_file));
        obj.insert("script_strings".into(), json!([
            &self.script_strings[0], &self.script_strings[1], &self.script_strings[2],
        ]));
        obj.insert("party_ot".into(), json!(self.party.iter().map(|m| json!({
            "sp": m.species,
            "ot_name": m.ot_name,
            "ot_id": m.ot_id,
            "ot_female": m.ot_female,
            "female": m.female,
            "traded": m.traded,
            "is_egg": m.is_egg,
            "evs": m.evs,
            "pokerus": m.pokerus,
            "friendship": m.friendship,
            "exp": m.exp,
            "pp_ups": m.pp_ups,
        })).collect::<Vec<_>>()));
        obj.insert("struggle_uses".into(), json!(self.game_stats.get("GAME_STAT_USED_STRUGGLE")));
        obj.insert("vermilion_switches".into(), json!([self.vermilion_switches.0, self.vermilion_switches.1]));
        obj.insert("slope_roll".into(), json!(self.slope_roll));
        obj.insert("berry_powder".into(), json!(self.berry_powder));
        obj.insert("roamer".into(), json!(self.roamer.as_ref().map(|r| json!({
            "sp": self.pokedex.native_species_id(&r.species),
            "map": firered_data::rom_maps::map_id_of(&r.location),
            "on": r.active,
            "active": r.active,
            "species": r.species,
            "level": r.level,
            "hp": r.hp,
            "status": r.status.as_ref().map(|s| format!("{:?}", s)),
            "location": r.location,
            "history": r.history,
        }))));
        obj.insert("summary_item".into(), json!(self.menu.as_ref().map(|m| {
            m.summary_text(self.party.get(m.party_cursor), &self.player_name, self.trainer_id).item
        })));
        obj.insert("gender_ui".into(), json!({
            "player_graphics": self.player_graphics_id(),
            "fishing_graphics": self.player_fishing_graphics,
            "fishing_offset": [self.player_fishing_offset.0, self.player_fishing_offset.1],
            "battle": self.battle.as_ref().map(|b| b.gender_debug()),
            "double_battle": self.double_battle.as_ref().map(|d| json!({
                "player_female": d.player_female,
                "bag_female": d.player_female,
            })),
            "fly_map_female": self.menu.as_ref().and_then(|m| m.native_fly_map.as_ref()).map(|f| f.is_female()),
            "trainer_card_female": self.trainer_card.is_some().then(|| self.generated_trainer_card().female),
            "hall_of_fame_female": self.hall_of_fame_screen.as_ref().map(|h| h.is_female()),
            "credits_female": self.credits.as_ref().map(|c| c.is_female()),
            "credits_character": self.credits.as_ref().and_then(|c| c.character_kind()),
        }));
        // The NAME RATER's keyboard is the game-level one (docs/regression-m479).
        if let Some(ne) = &self.name_entry {
            obj.insert(
                "name".into(),
                json!({ "name": ne.name, "rival": ne.is_rival(), "renaming": self.nickname_target.is_some() }),
            );
        }
        if self.dialogue.as_ref().is_some_and(|dialogue| dialogue.braille) {
            if let Some(text) = &self.braille_window {
                obj.insert("braille".into(), json!(text));
            }
        }
        if let Some(n) = &self.notice {
            obj.insert("notice".into(), json!(n));
        }
        if let Some(popup) = &self.native_field_tasks.map_name_popup {
            let (text, width, screen_y, reshow_text) = popup.server_debug_fields();
            if let Some(b) = obj.get_mut("banner").and_then(|b| b.as_object_mut()) {
                b.insert("text".into(), json!(text));
                b.insert("width".into(), json!(width));
                b.insert("screen_y".into(), json!(screen_y));
                b.insert("reshow_text".into(), json!(reshow_text));
            }
        }
        if let Some(w) = &self.warp_anim {
            if let WarpKind::CavePreview { task } = &w.kind {
                if let Some(mp) = obj.get_mut("map_preview").and_then(|m| m.as_object_mut()) {
                    mp.insert("kind".into(), json!("cave"));
                    mp.insert("from_underground".into(), json!(task.from_underground));
                }
            }
        }
        if self.quest_log_playback.is_some() {
            obj.insert("quest_log_windows".into(), self.quest_log_field.graphics.debug_windows());
        }
        {
            let box_names: [String; 14] = std::array::from_fn(|i| {
                self.pc_boxes.get(i).map(|b| b.name.clone()).unwrap_or_else(|| format!("BOX{}", i + 1))
            });
            let badges: [bool; 8] = std::array::from_fn(|i| self.has_flag(&format!("FLAG_BADGE0{}_GET", i + 1)));
            let mut ql_ctx = firered_data::quest_log::text::TextContext::from_names(
                &self.player_name, &self.rival_name, &box_names, badges,
            );
            ql_ctx.female = self.player_female;
            if let Some(eb) = self.enigma_berry.as_ref().filter(|e| e.is_valid()) {
                ql_ctx.enigma_berry_name = firered_data::quest_log::text::encode_name(&eb.name);
            }
            let scenes = self.quest_log.scenes().iter().enumerate().map(|(slot, scene)| {
                let decoded = firered_data::quest_log::decode_script(scene.script());
                let mut events = Vec::new();
                for cmd in &decoded.commands {
                    if let firered_data::quest_log::Command::Event { header, payloads, .. } = cmd {
                        let id = header & firered_data::quest_log::EVENT_MASK;
                        let count = if id == 33 { 3 } else { payloads.len() };
                        for rep in 0..count {
                            let text = firered_data::quest_log::text::format_event(cmd, rep as u8, &ql_ctx)
                                .map(|nt| firered_data::quest_log::text::decode_bytes(&nt.bytes))
                                .unwrap_or_default();
                            events.push(json!({"id": id, "repeat": rep, "text": text}));
                        }
                    }
                }
                let (mg, mn) = scene.map();
                let (sx, sy) = scene.position();
                json!({
                    "slot": slot,
                    "start_type": scene.start_type(),
                    "map_group": mg,
                    "map_num": mn,
                    "x": sx,
                    "y": sy,
                    "events": events,
                })
            }).collect::<Vec<_>>();
            obj.insert("quest_log".into(), json!({
                "state": self.quest_log_state(),
                "next_slot": self.quest_log.next_scene(),
                "recording": self.quest_log_recording.as_ref().is_some_and(|r| r.state() != 0),
                "scenes": scenes,
            }));
        }
        obj.insert("massage_cooldown_steps".into(), json!(self.vars.get("VAR_MASSAGE_COOLDOWN_STEP_COUNTER")));
        {
            let mk = self.vars.get(firered_data::size_record::MAGIKARP_RECORD_VAR);
            let hc = self.vars.get(firered_data::size_record::HERACROSS_RECORD_VAR);
            obj.insert("size_records".into(), json!({
                "magikarp_raw": mk,
                "magikarp_inches": firered_data::size_record::record_size_text(firered_data::size_record::MAGIKARP_KEEPER, mk),
                "heracross_raw": hc,
                "heracross_inches": firered_data::size_record::record_size_text(firered_data::size_record::HERACROSS_KEEPER, hc),
            }));
        }
        obj.insert("brag_stickers".into(), json!({
            "hof": self.vars.get("VAR_HOF_BRAG_STATE"),
            "egg": self.vars.get("VAR_EGG_BRAG_STATE"),
            "link_win": self.vars.get("VAR_LINK_WIN_BRAG_STATE"),
            "link_battle_wins": self.game_stats.get("GAME_STAT_LINK_BATTLE_WINS"),
        }));
        if self.trainer_card.is_some() {
            let gc = self.generated_trainer_card();
            obj.insert("trainer_card_back".into(), json!({
                "stickers": gc.stickers,
                "mon_species": gc.mon_species,
                "mon_icon_tint": gc.mon_icon_tint,
            }));
        }
        {
            let fc = self.fan_counter();
            obj.insert("fan_club".into(), json!({
                "scene": self.fan_club_scene(),
                "counter": fc,
                "timer": firered_data::fan_club::timer(fc),
                "got_initial_fans": firered_data::fan_club::got_initial_fans(fc),
                "num_fans": firered_data::fan_club::num_fans(fc),
                "fans": (0..8).map(|m| firered_data::fan_club::is_fan(fc, m)).collect::<Vec<_>>(),
                "lose_fan_timer": self.vars.get(firered_data::fan_club::LOSE_FAN_TIMER_VAR),
                "play_hours": self.play_hours(),
            }));
        }
        {
            let total_wins = self.game_stats.get("GAME_STAT_LINK_BATTLE_WINS");
            let total_losses = self.game_stats.get("GAME_STAT_LINK_BATTLE_LOSSES");
            let total_draws = self.game_stats.get("GAME_STAT_LINK_BATTLE_DRAWS");
            let saved_entries: Vec<serde_json::Value> = self
                .link_battle_records
                .iter()
                .map(|r| {
                    json!({
                        "empty": r.is_empty(),
                        "name": r.name,
                        "trainer_id": r.trainer_id,
                        "wins": r.wins,
                        "losses": r.losses,
                        "draws": r.draws,
                        "language": r.language,
                    })
                })
                .collect();
            let screen_json = match &self.script_overlay {
                Some(ScriptOverlay::TowerRecords(scr)) => match &scr.content {
                    crate::trainer_tower_records::Content::Link {
                        player_name,
                        total_wins,
                        total_losses,
                        total_draws,
                        entries,
                    } => json!({
                        "open": true,
                        "kind": "link",
                        "phase": scr.phase_name(),
                        "ready": scr.input_ready(),
                        "title": format!("{}'s BATTLE RESULTS", if player_name.is_empty() { "RED" } else { player_name }),
                        "total_line": crate::trainer_tower_records::format_total_record_line(
                            *total_wins,
                            *total_losses,
                            *total_draws,
                        ),
                        "rows": entries.iter().map(|e| {
                            if e.is_empty() {
                                json!({
                                    "empty": true,
                                    "name": "-------",
                                    "wins": "----",
                                    "losses": "----",
                                    "draws": "----",
                                })
                            } else {
                                json!({
                                    "empty": false,
                                    "name": e.name,
                                    "wins": format!("{:>4}", e.wins.min(9999)),
                                    "losses": format!("{:>4}", e.losses.min(9999)),
                                    "draws": format!("{:>4}", e.draws.min(9999)),
                                })
                            }
                        }).collect::<Vec<_>>(),
                    }),
                    crate::trainer_tower_records::Content::Tower => json!({
                        "open": true,
                        "kind": "tower",
                        "phase": scr.phase_name(),
                        "ready": scr.input_ready(),
                    }),
                },
                _ => json!({ "open": false }),
            };
            obj.insert(
                "battle_records".into(),
                json!({
                    "total_wins": total_wins,
                    "total_losses": total_losses,
                    "total_draws": total_draws,
                    "entries": saved_entries,
                    "screen": screen_json,
                }),
            );
        }
        {
            let task = match &self.league_lighting {
                Some(LeagueLighting::Running {
                    champion_room,
                    timer,
                    step,
                }) => json!({
                    "state": "Running",
                    "champion_room": champion_room,
                    "timer": timer,
                    "step": step,
                }),
                Some(LeagueLighting::Cancelling { champion_room }) => json!({
                    "state": "Cancelling",
                    "champion_room": champion_room,
                }),
                None => json!({ "state": "None" }),
            };
            let bank7 = self.league_lighting_bank7.map(|(champ, step)| {
                let row = league_lighting_rgb555_row(champ, step);
                json!({
                    "champion_room": champ,
                    "step": step,
                    "col3_rgb555": row[3],
                    "col14_rgb555": row[14],
                    "col15_rgb555": row[15],
                })
            });
            obj.insert(
                "league_lighting".into(),
                json!({
                    "task": task,
                    "bank7": bank7,
                }),
            );
        }
        obj.insert(
            "union_room_registered_texts".into(),
            json!(self.union_room_registered_texts),
        );
        obj.insert("party_mail_ids".into(), json!(self.party.iter().map(|m| m.mail_id).collect::<Vec<_>>()));
        obj.insert("party_shiny".into(), json!(self.party.iter().map(|m| m.shiny).collect::<Vec<_>>()));
        obj.insert("native_mail".into(), json!(self.native_mail.as_ref().map(|bank| {
            bank.0.iter().map(|m| json!({
                "item": m.item(),
                "species": m.species(),
                "words": m.words(),
                "trainer_id": m.trainer_id(),
            })).collect::<Vec<_>>()
        })));
        obj.insert("daycare_mail".into(), json!([
            &self.daycare, &self.daycare_four_island, &self.daycare2
        ].into_iter().map(|slot| {
            slot.as_ref().and_then(|s| s.mail.as_ref()).map(|dm| json!({
                "item": dm.message.item(),
                "species": dm.message.species(),
                "words": dm.message.words(),
                "trainer_id": dm.message.trainer_id(),
            }))
        }).collect::<Vec<_>>()));
        obj.insert("pc_box_current_mons".into(), json!(
            self.pc_boxes.get(self.pc_box_cursor).map(|bx| {
                (0..firered_data::save::PC_BOX_CAPACITY).filter_map(|slot| {
                    bx.get_slot(slot).map(|m| json!({
                        "slot": slot,
                        "sp": m.species,
                        "nick": m.nickname,
                        "item": m.held_item,
                        "markings": m.markings,
                        "shiny": m.shiny,
                    }))
                }).collect::<Vec<_>>()
            })
        ));
        if let Some(db) = &self.double_battle {
            obj.insert("double_trainer_items".into(), json!({
                "slots": db.trainer_items.slots,
                "remaining": db.trainer_items.len(),
                "initial": db.trainer_items.no(),
            }));
        }
        obj.insert("field_weather".into(), json!(self.field_weather));
        obj.insert("elevator_floor_window".into(), json!(self.elevator_floor_window));
        obj.insert("field_shake".into(), json!(self.field_shake.active(&self.native_field_tasks)));
        obj.insert("music".into(), json!({
            "current_id": self.sfx.current_bgm(),
            "current_name": self.sfx.current_bgm().map(firered_data::sfx::name_of),
            "saved_id": self.saved_bgm,
            "saved_name": self.saved_bgm.map(firered_data::sfx::name_of),
            "paused": self.sfx.music_paused(),
            "active": self.sfx.native_bgm_playing(),
            "fanfare_active": self.sfx.fanfare_task_active(),
            "polled_fanfare_counter": self.sfx.polled_fanfare_counter(),
            "cry_primary_active": self.sfx.native_cry_primary_active(),
        }));
        obj.insert("pname".into(), json!(self.player_name));
        obj.insert("rname".into(), json!(self.rival_name));
        v
    }
}

#[cfg(any(feature = "debug-state", feature = "studio", feature = "std", test))]
impl FireRedGame {
    /// Rich per-NPC observation for the debug server (script identity is
    /// the object-event script label — the pickup/defeat key).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_npc_snapshot(&self) -> serde_json::Value {
        use serde_json::json;
        let dir = |d: Direction| match d {
            Direction::Down => "down",
            Direction::Up => "up",
            Direction::Left => "left",
            Direction::Right => "right",
        };
        json!(self
            .npcs
            .iter()
            // Off-field objects (a flag is up and no scene has run `addobject`
            // yet) are not part of what a player can see or walk into.
            .filter(|n| !n.hidden)
            .map(|n| json!({
                "script": n.script,
                "sprite": n.sprite_name,
                "sprite_invisible": n.sprite_invisible,
                "obstacle": n.obstacle.map(|o|json!({"phase":o.phase,"delay":o.delay})),
                "animation": { "number": n.animation.number, "command": n.animation.command,
                    "delay": n.animation.delay, "image": n.animation.image,
                    "beginning": n.animation.beginning, "ended": n.animation.ended,
                    "paused": n.animation.paused, "h_flip": n.animation.h_flip, "v_flip": n.animation.v_flip,
                    "error": n.animation_error.map(|e| format!("{e:?}")) },
                "x": n.tile().0,
                "y": n.tile().1,
                "facing": dir(n.facing),
                "text": n.text,
                "item": n.item,
                "trainer": n.trainer_id,
                "defeated": n.trainer_id.as_ref().is_some_and(|id| self.defeated_trainers.contains(id)),
                "trainer_type": n.trainer_type,
                "sight": n.sight,
                "nurse": n.is_nurse,
                "clerk": n.is_clerk,
                "mart": n.mart_label,
                "gym_leader": n.is_gym_leader,
            }))
            .collect::<Vec<_>>())
    }

    /// Walkability grid for out-of-process BFS navigation: one char per
    /// tile. `#` solid, `.` walkable, `g` tall grass (encounter table 1),
    /// `w` warp-behavior tile, `a` arrow warp, `l` ledge, `i` ice,
    /// `~` deep water. NPC occupancy is NOT marked (they wander; the
    /// driver re-checks at interaction time).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_map_snapshot(&self) -> serde_json::Value {
        use serde_json::json;
        let w = self.map.map_width() as i32;
        let h = self.map.map_height() as i32;
        let mut rows: Vec<String> = Vec::with_capacity(h as usize);
        for y in 0..h {
            let mut row = String::with_capacity(w as usize);
            for x in 0..w {
                let b = self.map.behavior_at(x, y);
                // Ledges come first: they are `is_blocked` (you cannot *walk*
                // onto one), so a driver that only saw `#` could not tell a
                // hop from a wall — Route 4's descent to Cerulean is one
                // (M590).
                let ch = if ledge_jump_direction(b).is_some() {
                    'l'
                } else if self.map.is_blocked(x, y) {
                    '#'
                } else if is_standing_warp(b) || b == MB_WARP_DOOR || b == MB_CAVE_DOOR {
                    'w'
                } else if matches!(b, 0x62..=0x65) {
                    'a'
                } else if b == MB_ICE {
                    'i'
                } else if is_water_behavior(b) {
                    // Any water, not just deep water: with the elevation layer
                    // (M370) the driver must not route through the sea.
                    '~'
                } else if self.map.encounter_type_at(x, y) == 1 {
                    'g'
                } else {
                    '.'
                };
                row.push(ch);
            }
            rows.push(row);
        }
        // The elevation layer (M370's `IsElevationMismatchAt` rule), one hex
        // digit per tile, rows in `grid`'s own order.  A driver that plans on
        // collision alone cannot see the cliffs the engine refuses: at
        // SafariZone_West's plateau it keeps finding the same 61-tile line
        // through an unsatisfiable 4 -> 3 step, learns one cliff tile per
        // replan and never converges (M1049's 11-tile stall, M1050's fix).
        let elev_rows: Vec<String> = (0..h)
            .map(|y| {
                (0..w)
                    .map(|x| format!("{:x}", self.map.elevation_at(x, y)))
                    .collect()
            })
            .collect();
        // Four directed crossing refusals per cell: south=1, north=2,
        // west=4, east=8. Use the runtime's native behavior checks on both
        // sides of each edge; collision-zero fence tiles are not plain floor.
        let edge_rows: Vec<String> = (0..h).map(|y| {
            (0..w).map(|x| {
                let view = Collide { registry: &self.registry, map: &self.map,
                    events: &self.events, npcs: &[], from: (x, y),
                    elevation: None, objects: None };
                let mut mask = 0u32;
                for (dx, dy, bit) in [(0, 1, 1), (0, -1, 2), (-1, 0, 4), (1, 0, 8)] {
                    if view.directionally_blocked(x + dx, y + dy) { mask |= bit; }
                }
                char::from_digit(mask, 16).unwrap()
            }).collect()
        }).collect();
        json!({
            "map": self.map.name(),
            "w": w,
            "h": h,
            "grid": rows,
            "elev": elev_rows,
            "edges": edge_rows,
            // Read-only native metatile behavior, including arrow direction
            // and stop tiles that the collision glyph alone cannot express.
            "behaviors": (0..h).map(|y| (0..w)
                .map(|x| self.map.behavior_at(x, y)).collect::<Vec<_>>())
                .collect::<Vec<_>>(),
            "forced_movement": self.current_push.is_some() || self.player_forced_movement_active,
            "warps": self.events.warps.iter().map(|wp| json!({
                "x": wp.x, "y": wp.y, "dest": wp.dest_map_name,
            })).collect::<Vec<_>>(),
        })
    }

    /// Debug warp: switch to `map` and place the player at `(x, y)` —
    /// the server-side counterpart of `enter_map` with validation.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_warp_to(&mut self, map: &str, x: i32, y: i32) -> Result<(), String> {
        let m = self
            .registry
            .find(map)
            .ok_or_else(|| format!("unknown map '{map}'"))?;
        if x < 0 || y < 0 || x >= m.map_width() as i32 || y >= m.map_height() as i32 {
            return Err(format!("({x},{y}) out of bounds for {map} {}x{}", m.map_width(), m.map_height()));
        }
        // Drop transient screens first: a warp out of a dialogue/menu
        // leaves them pointing at stale state.
        self.dialogue = None;
        self.menu = None;
        self.pokedex_screen = None;
        self.pokedex_entry = None;
        self.pokedex_return = None;
        self.trainer_card = None;
        self.trainer_card_entry = None;
        self.trainer_card_return = None;
        self.native_party_bag_parent = None;
        self.native_party_choose = None;
        self.native_party_item_give = None;
        self.native_party_mail_take = None;
        self.native_mailbox = None;
        self.native_fame_checker = None;
        self.teachy_tv = None;
        self.mail_view = None;
        self.native_mail_view = None;
        self.easy_chat = None;
        self.profile_chat = None;
        self.diploma = None;
        self.elevator_menu = None;
        self.save_dialog = None;
        self.shop = None;
        self.prize_menu = None;
        self.coin_counter = None;
        self.vending = None;
        self.thirsty_girl = None;
        self.pouch = None;
        self.warp_anim = None;
        self.encounter_intro = None;
        self.trainer_intro = None;
        self.trainer_party_ot_pending = false;
        self.sight_anim = None;
        self.fade_level = 0.0;
        // A warp is a map load, and a map load leaves the avatar facing south:
        // `ResetInitialPlayerAvatarState` seeds `sInitialPlayerAvatarState.
        // direction = DIR_SOUTH` (src/overworld.c:834-839) and every load
        // without a `StoreInitialPlayerAvatarState` in front of it
        // (`InitObjectEventsLocal` → `InitPlayerAvatar(x, y, player->direction,
        // …)`, :2141-2146) spawns the player facing it. The field's own warps
        // store the stepped-in facing first (`TryStartWarpEventScript`,
        // src/field_control_avatar.c:861-862), which is what `enter_map`'s
        // keep-the-facing does; a debug warp has no step behind it, so it takes
        // the loader's own default.
        self.enter_map(map, x, y);
        self.actor.place(x, y, Direction::Down);
        self.teachy_camera.reset_ground();
        self.teachy_camera.new_helper();
        self.center_camera();
        self.camera.update(0.0);
        Ok(())
    }

    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_set_rng(&mut self, seed: u32) {
        self.rng = firered_data::EncounterRng::from_native_state(seed);
        self.wild_encounter = Default::default();
        if let Some(b) = self.battle.as_mut() {
            b.rng = firered_data::EncounterRng::from_native_state(seed);
        }
        if let Some(b) = self.double_battle.as_mut() {
            b.rng = firered_data::EncounterRng::from_native_state(seed);
        }
    }

    /// Debug give-mon: builds with the species' initial moveset at `level`
    /// (`GiveBoxMonInitialMoveset`'s own rule, src/pokemon.c:2265) when moves
    /// are omitted.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_give_pokemon(
        &mut self,
        species: &str,
        level: u8,
        moves: Option<Vec<String>>,
        ivs: Option<Vec<u8>>,
        meta: firered_data::pokedex::MonMeta,
    ) -> Result<(), String> {
        if self.pokedex.species(species).is_none() {
            return Err(format!("unknown species '{species}'"));
        }
        if let Some(item) = &meta.held_item {
            if self.items.get(item).is_none() { return Err(format!("unknown held item '{item}'")); }
        }
        let owned: Vec<String> = match moves {
            Some(m) => m,
            None => {
                // The same rule a freshly created mon follows: the level's
                // *initial* moveset (`GiveBoxMonInitialMoveset`,
                // src/pokemon.c:2265), not the learnset's last four raw rows.
                let growth = self.pokedex.growth();
                growth
                    .initial_moveset_at_level(species, level)
                    .into_iter()
                    .map(String::from)
                    .collect()
            }
        };
        if owned.is_empty() {
            return Err(format!("no moves derivable for {species} Lv{level}"));
        }
        let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
        let mut mon = match ivs {
            Some(v) if v.len() == 6 => Mon::new_with_ivs(
                &self.pokedex,
                species,
                level,
                &refs,
                [v[0], v[1], v[2], v[3], v[4], v[5]],
            ),
            _ => Mon::new(&self.pokedex, species, level, &refs),
        };
        if let Some(exp) = meta.exp {
            mon.exp = exp;
        }
        // The engine's own minting rules, like every other mon the
        // game makes; the harness's explicit values win over them.
        self.stamp_mon_origin(&mut mon);
        if let Some(pid) = meta.personality {
            mon.apply_personality(pid, &self.pokedex);
        }
        if let Some(name) = meta.ot_name {
            mon.ot_name = name;
        }
        if let Some(ot_f) = meta.ot_female {
            mon.ot_female = Some(ot_f);
        }
        if let Some(place) = meta.met_place {
            mon.met_place = place;
        }
        if let Some(loc) = meta.met_location {
            mon.met_location = Some(loc);
        }
        if let Some(met) = meta.met_level {
            mon.met_level = met;
        }
        if let Some(mg) = meta.met_game {
            mon.met_game = mg;
        }
        if let Some(id) = meta.ot_id {
            mon.ot_id = id;
        }
        if let Some(pb) = meta.pokeball {
            mon.pokeball = pb;
        }
        if let Some(mk) = meta.markings {
            mon.markings = mk;
        }
        if let Some(cr) = meta.champion_ribbon {
            mon.champion_ribbon = cr;
        }
        if let Some(rb) = meta.ribbons {
            mon.ribbons = rb;
        }
        if let Some(fe) = meta.modern_fateful_encounter {
            mon.modern_fateful_encounter = fe;
        }
        mon.traded = mon.ot_id != self.trainer_id || mon.ot_name != self.player_name;
        if let Some(hp) = meta.hp {
            mon.hp = hp.min(mon.max_hp);
        }
        mon.status = meta.status;
        if let Some(friendship) = meta.friendship { mon.friendship = friendship; }
        mon.held_item = meta.held_item;
        if meta.egg {
            mon.is_egg = true;
            mon.egg_steps = meta
                .egg_cycles_left
                .or_else(|| self.pokedex.species(species).map(|s| s.egg_cycles))
                .unwrap_or(1);
        }
        self.party.push(mon);
        Ok(())
    }

    /// Debug party reset: empty the party (the visual oracle's scene
    /// isolation — a scene that hands out mons rolls them back).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_reset_party(&mut self) {
        self.party.clear();
    }

    /// Put a freshly minted mon straight into a storage box (the storage
    /// scene's fixture, M887): the box screen only ever draws a box icon once
    /// its box is not empty, and the party's own block is the port's layout,
    /// so a scene that wants "a mon in the box" must not leave one in the
    /// party.  The mon is minted through `debug_give_pokemon`'s own rules
    /// (species, level, level-up moves, `stamp_mon_origin`) and then moved out
    /// of the party — the port-side twin of the ROM driver's
    /// `grab_box_mon`/`put_box_mon` pair, which carries the lab battle's
    /// starter into the Viridian box.
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_box_mon(
        &mut self,
        box_id: usize,
        pos: usize,
        species: &str,
        level: u8,
    ) -> Result<(), String> {
        if box_id >= self.pc_boxes.len() {
            return Err(format!(
                "box {box_id} out of range (0..{})",
                self.pc_boxes.len()
            ));
        }
        let before = self.party.len();
        self.debug_give_pokemon(species, level, None, None, Default::default())?;
        let mon = self
            .party
            .pop()
            .ok_or_else(|| format!("give_pokemon left no mon for {species}"))?;
        debug_assert_eq!(self.party.len(), before);
        if pos >= firered_data::save::PC_BOX_CAPACITY || self.pc_boxes[box_id].get_slot(pos).is_some() {
            self.party.push(mon);
            return Err(format!("box {box_id} slot {pos} is occupied or out of range"));
        }
        self.pc_boxes[box_id].insert_slot(pos, mon).map_err(|_| "invalid box slot mapping".to_string())?;
        Ok(())
    }

    /// Debug party heal: full HP + status clear (Poké Center semantics).
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) fn debug_heal_party(&mut self) {
        // Poké Center semantics: HP, status AND PP (the nurse restores all
        // three; the scenario harness relies on it between league rooms).
        self.heal_party();
    }

}
