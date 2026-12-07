use super::*;

impl FireRedGame {
    /// Use the bag item at `index` on party member `mon` (0 = lead). The
    /// bag menu routes mon-targeted items here after the party chooser.
    #[cfg(test)]
    pub(super) fn use_bag_item_on_lead(&mut self, index: usize) -> String {
        self.use_bag_item_on(index, 0)
    }

    /// TELEPORT copies lastHealLocation; it does not recompute table coordinates.
    pub(super) fn last_heal_teleport_destination(&self) -> Option<(String, i32, i32)> {
        self.destination_from_warp_bytes(self.last_heal_warp.0).or_else(|| {
            let legacy=firered_data::heal_locations::LastHealWarp::from_legacy(self.last_heal.as_ref());
            self.destination_from_warp_bytes(legacy.0)
        })
    }

    pub(crate) fn set_escape_warp(&mut self, map:&str, id:i8, x:i32, y:i32) {
        if self.escape_warp_data.set_map(map,id,x,y) {self.sync_escape_warp_legacy();}
    }
    pub(super) fn sync_escape_warp_legacy(&mut self) {
        let (x,y)=self.escape_warp_data.coords();
        self.escape_warp=self.escape_warp_data.map().map(|m|(m.into(),i32::from(x),i32::from(y)));
    }

    pub(super) fn escape_destination(&self) -> Option<(String,i32,i32)> {
        if self.map.instance_allow_escaping()==Some(false){return None;}
        if let Some(target)=self.map.instance_escape_target(){
            let map=self.registry.find(&target.map)?;
            if target.x<0||target.y<0||target.x>=map.map_width() as i32||target.y>=map.map_height() as i32||map.is_blocked(target.x,target.y){return None;}
            return Some((target.map.clone(),target.x,target.y));
        }
        self.destination_from_warp_bytes(self.escape_warp_data.0)
    }

    pub(super) fn destination_from_warp_bytes(&self, bytes:[u8;8]) -> Option<(String,i32,i32)> {
        // Both save fields use the same native WarpData layout.
        let warp = firered_data::heal_locations::LastHealWarp(bytes);
        let name = warp.map()?;
        let map = self.registry.find(name)?;
        let event_tile = if warp.warp_id() >= 0 {
            MapEvents::parse(map.events_json()).ok()?.warp_tile(warp.warp_id() as usize)
        } else {None};
        let (raw_x,raw_y)=warp.coords();
        // SetPlayerCoordsFromWarp prefers a valid event, then nonnegative
        // raw coordinates, otherwise the map's midpoint. Retain raw bytes.
        let (x,y)=event_tile.unwrap_or_else(|| if raw_x>=0 && raw_y>=0 {
            (i32::from(raw_x),i32::from(raw_y))
        } else {(map.map_width() as i32/2,map.map_height() as i32/2)});
        Some((name.into(), x, y))
    }

    /// A field-move row of the field's own party page (`CursorCB_FieldMove`,
    /// src/party_menu.c:3905-3990). Returns the message the page shows when the
    /// move refuses; `None` means the move took over (the page is closed and
    /// the scene runs).
    ///
    /// The ROM's order is the badge gate first — every field move before
    /// WATERFALL is an HM, and their badge is `FLAG_BADGE01_GET + the move's
    /// index` — then the move's own `SetUpFieldMove_*`, which looks at what the
    /// player is facing. All twelve rows are built now: the three HM obstacles
    /// (CUT, ROCK SMASH, STRENGTH, M808/M809) run the corpus' own
    /// `EventScript_FldEff*` with the obstacle as the script's owner, which is
    /// the ROM's `gSpecialVar_LastTalked = the object's localId`
    /// (`CheckObjectGraphicsInFrontOfPlayer`, src/fldeff_rocksmash.c:21-32);
    /// the six that need no obstacle (FLASH / TELEPORT / DIG / SWEET SCENT /
    /// SOFT BOILED / MILK DRINK, M811/M812) and the three water-and-sky ones
    /// (FLY / SURF / WATERFALL, M847) each follow their own setup and hand
    /// over to the effect the port has for it.
    pub(super) fn field_move_from_party(&mut self, name: &str, mon: usize) -> Option<String> {
        let index = firered_data::party_menu::field_move_index(name)?;
        // `CursorCB_FieldMove`'s badge gate (src/party_menu.c:3924-3928).
        if let Some(badge) = firered_data::party_menu::field_move_badge(index) {
            if self.flags.get(&badge) != Some(true) {
                return Some(firered_data::party_menu::CANT_USE_UNTIL_BADGE.into());
            }
        }
        // ── the moves that need no obstacle in front (M811) ──
        match name {
            // SetUpFieldMove_Flash only admits the use. FldEff_UseFlash
            // sets the flag and starts the original script after ShowMon.
            "FLASH" => {
                if self.flash_active {
                    // `DisplayCantUseFlashMessage` (src/party_menu.c:4047-4053):
                    // lit already → PARTY_MSG_ALREADY_IN_USE.
                    return Some(firered_data::party_menu::ALREADY_IN_USE.into());
                }
                if !self.map.instance_requires_flash() {
                    return Some(firered_data::party_menu::CANT_USE_HERE.into());
                }
                self.begin_flash_from_party(mon);
                return None;
            }
            // `SetUpFieldMove_Teleport` (src/fldeff_teleport.c:11-21): the map
            // type has to allow it (`Overworld_MapTypeAllowsTeleportAndFly`),
            // and the save needs a heal spot to go back to. The ROM asks
            // first, naming the place (`GetMapNameGeneric(gStringVar1,
            // mapHeader->regionMapSectionId)`).
            "TELEPORT" => {
                if !self.map_allows_teleport_and_fly(self.map.name()) {
                    return Some(firered_data::party_menu::CANT_USE_HERE.into());
                }
                let Some((map, x, y)) = self.last_heal_teleport_destination() else {
                    return Some(firered_data::party_menu::CANT_USE_HERE.into());
                };
                self.menu = None;
                let ask = firered_data::party_menu::teleport_question(&place_of(&map));
                self.field_effect_args.insert(0,mon as u16);
                self.pending_choice = Some(ChoiceAction::FieldMoveTeleport(map, x, y));
                // GameText decodes the native escaped newline marker; literal
                // formatting newlines are source whitespace and would disappear.
                self.dialogue = Some(Dialogue::with_choice(&ask.replace('\n', "\\n"), &["YES", "NO"]));
                return None;
            }
            // `SetUpFieldMove_Dig` (src/fldeff_dig.c:12-21): the escape point
            // and the current map's allowEscaping bit, then its own ask.
            "DIG" => {
                if !self.map.instance_allow_escaping().unwrap_or_else(||GameMap::allow_escaping(self.map.name())) {
                    return Some(firered_data::party_menu::CANT_USE_HERE.into());
                }
                let Some((map, x, y)) = self.escape_destination() else {
                    return Some(firered_data::party_menu::CANT_USE_HERE.into());
                };
                self.menu = None;
                let ask = firered_data::party_menu::dig_question(&place_of(&map));
                self.field_effect_args.insert(0,mon as u16);
                self.pending_choice = Some(ChoiceAction::FieldMoveDig(map, x, y));
                // GameText decodes the native escaped newline marker; literal
                // formatting newlines are source whitespace and would disappear.
                self.dialogue = Some(Dialogue::with_choice(&ask.replace('\n', "\\n"), &["YES", "NO"]));
                return None;
            }
            // `SetUpFieldMove_SweetScent` (src/fldeff_sweetscent.c:26-32) never
            // refuses: the effect plays SE_M_SWEET_SCENT and rolls the tile's
            // own encounter table.
            "SWEET_SCENT" => {
                self.record_quest_log_field_move(mon, "SWEET_SCENT", None);
                self.menu = None;
                self.field_effect_args.insert(0,mon as u16);
                self.run_field_effect("FLDEFF_SWEET_SCENT");
                return None;
            }
            // `SetUpFieldMove_SoftBoiled` (src/fldeff_softboiled.c:16-24) — the
            // function MILK DRINK shares: the *user* must be above a fifth of
            // its own HP, else the page prints `PARTY_MSG_NOT_ENOUGH_HP`. On
            // success `ChooseMonForSoftboiled` asks who gets it, on the same
            // page (`PARTY_MSG_USE_ON_WHICH_MON`).
            "SOFT_BOILED" | "MILK_DRINK" => {
                let Some(user) = self.party.get(mon) else {
                    return None;
                };
                if user.hp <= user.max_hp / 5 {
                    return Some(firered_data::party_menu::NOT_ENOUGH_HP.into());
                }
                self.menu = None;
                self.open_party_pick(
                    crate::battle::PartyPick::FieldMoveSoftBoiled(mon),
                    firered_data::party_menu::USE_ON_WHICH_MON,
                );
                return None;
            }
            // `SetUpFieldMove_Fly` (src/party_menu.c:4099-4107): the map type
            // alone decides (`Overworld_MapTypeAllowsTeleportAndFly`), and the
            // success arm is `gPartyMenu.exitCallback = CB2_OpenFlyMap` +
            // `Task_ClosePartyMenu` — the page folds away and the fly map
            // (`InitRegionMap(REGIONMAP_TYPE_FLY)`, src/region_map.c:3873-3875)
            // takes over. The port's fly page is its own TOWN MAP screen; B
            // there comes back to this page (`CB2_ReturnToPartyMenuFromFlyMap`).
            "FLY" => {
                if !self.map_allows_teleport_and_fly(self.map.name()) {
                    return Some(firered_data::party_menu::CANT_USE_HERE.into());
                }
                let current =
                    firered_data::region_map::section_of_map(self.map.name()).map(|s| s.id);
                let native = self.make_native_region_map(mon, false);
                if let Some(m) = self.menu.as_mut() {
                    m.native_fly_map = native;
                    // `gPartyMenu.exitCallback = CB2_OpenFlyMap` +
                    // `Task_ClosePartyMenu` (src/party_menu.c:3969-3972): the
                    // page folds away through `ExitPartyMenu`'s own fade
                    // (`BeginNormalPaletteFade(PALETTES_ALL, -2, 0, 16,
                    // RGB_BLACK)`, :611) and the fly map comes up when it
                    // lands (:1088-1106).
                    // `CursorCB_FieldMove` removed both of its windows
                    // before this point, so the fade runs over the bare page
                    // (src/party_menu.c:3929-3940).
                    m.state = crate::battle::MenuState::Party;
                    m.message.clear();
                    m.after_fade = Some(crate::battle::AfterFade::FlyMap(current));
                    m.begin_exit_fade();
                }
                return None;
            }
            // `SetUpFieldMove_Surf` (src/party_menu.c:4061-4076) — the one
            // field move whose setup checks the *party* instead of what the
            // page's own mon knows: a current in front is out; `PartyHasMon
            // WithSurf` must be TRUE (it is FALSE while the player already
            // rides the water) and the tile in front has to be water he can
            // step down onto (`IsPlayerFacingSurfableFishableWater`).
            "SURF" => {
                let (fx, fy) = self.facing_tile();
                if self.map.behavior_at(fx, fy) == firered_data::battle_bg::behavior::FAST_WATER
                    || !(self.party_has_mon_with_surf() && self.facing_surfable_fishable_water())
                {
                    return Some(self.cant_use_surf_message().into());
                }
                // `FieldCallback_Surf` arms `gPostMenuFieldCallback`; the
                // field runs it once the page's exit fade has landed
                // (`Task_FieldMoveWaitForFade` → `FldEff_UseSurf`).
                self.record_quest_log_field_move(mon, "SURF", None);
                self.field_effect_args.insert(0, mon as u16);
                if let Some(m) = self.menu.as_mut() {
                    m.state = crate::battle::MenuState::Party;
                    m.message.clear();
                    m.after_fade = Some(crate::battle::AfterFade::Surf);
                    m.begin_exit_fade();
                }
                return None;
            }
            // `SetUpFieldMove_Waterfall` (src/party_menu.c:4118-4129): a
            // waterfall in front *and* the player surfing north
            // (`IsPlayerSurfingNorth`) — the current pushes him out otherwise.
            "WATERFALL" => {
                let (fx, fy) = self.facing_tile();
                if self.map.behavior_at(fx, fy) != MB_WATERFALL || !self.surfing_north() {
                    return Some(firered_data::party_menu::CANT_USE_HERE.into());
                }
                // `FieldCallback_Waterfall` (`gPostMenuFieldCallback`,
                // src/party_menu.c:4111-4115): the climb runs once the page's
                // exit fade has landed, and `gFieldEffectArguments[0]` carries
                // the slot the row named (the beat's own mon).
                self.record_quest_log_field_move(mon, "WATERFALL", None);
                self.field_effect_args.insert(0, mon as u16);
                if let Some(m) = self.menu.as_mut() {
                    m.state = crate::battle::MenuState::Party;
                    m.message.clear();
                    m.after_fade = Some(crate::battle::AfterFade::Waterfall);
                    m.begin_exit_fade();
                }
                return None;
            }
            _ => {}
        }
        // SetUpFieldMove_Cut tests the braille door before trees/grass.
        if name == "CUT" && self.can_cut_dotted_hole() {
            self.record_quest_log_field_move(mon, "CUT", None);
            self.field_effect_args.insert(0, mon as u16);
            if let Some(menu) = self.menu.as_mut() {
                menu.state = crate::battle::MenuState::Party;
                menu.message.clear();
                menu.after_fade = Some(crate::battle::AfterFade::DottedHoleCut);
                menu.begin_exit_fade();
            }
            return None;
        }
        let ahead = self.object_in_front();
        let (label, owner) = match name {
            "CUT" => {
                let Some(i) = ahead.filter(|i| self.npcs[*i].is_cut_tree) else {
                    if self.can_cut_grass_around_player() {
                        self.record_quest_log_field_move(mon, "CUT", None);
                        self.field_effect_args.insert(0, mon as u16);
                        if let Some(menu) = self.menu.as_mut() {
                            menu.state = crate::battle::MenuState::Party;
                            menu.message.clear();
                            menu.after_fade = Some(crate::battle::AfterFade::CutGrass);
                            menu.begin_exit_fade();
                        }
                        return None;
                    }
                    // `PARTY_MSG_NOTHING_TO_CUT` (src/data/party_menu.h:1171).
                    return Some(firered_data::party_menu::NOTHING_TO_CUT.into());
                };
                ("EventScript_FldEffCut", Some(i))
            }
            "ROCK_SMASH" => {
                let Some(i) = ahead.filter(|i| self.npcs[*i].sprite_name == "rock_smash_rock")
                else {
                    return Some(firered_data::party_menu::CANT_USE_HERE.into());
                };
                ("EventScript_FldEffRockSmash", Some(i))
            }
            "STRENGTH" => {
                let Some(i) = ahead.filter(|i| self.npcs[*i].sprite_name == "pushable_boulder")
                else {
                    return Some(firered_data::party_menu::CANT_USE_HERE.into());
                };
                ("EventScript_FldEffStrength", Some(i))
            }
            _ => return None, // still to build: the row does nothing
        };
        // `Task_ClosePartyMenu`: the page folds away and the field owns the
        // scene (`gPartyMenu.exitCallback = CB2_ReturnToField`).
        // Each obstacle callback copies GetCursorSelectionMonId before
        // starting its script. ShowMon and Strength's nickname read this slot.
        self.record_quest_log_field_move(mon, name, None);
        self.field_effect_args.insert(0, mon as u16);
        self.menu = None;
        self.start_object_script(label, owner);
        None
    }

    pub(super) fn can_cut_dotted_hole(&self) -> bool {
        !self.has_flag("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE")
            && self.map.name() == "SixIsland_RuinValley"
            && self.actor.tile() == (24, 25)
            && self.actor.facing() == Direction::Up
    }

    pub(super) fn start_dotted_hole_cut(&mut self) {
        self.game_stats.increment("GAME_STAT_USED_CUT");
        self.start_show_mon(Some(ShowMonAfter::OpenDottedHole));
    }

    pub(super) fn open_dotted_hole(&mut self) {
        // CutMoveOpenDottedHoleDoor: metatile, SE_BANG, flag, unlock.
        let old = self.map.block_at(24, 24);
        self.map.set_block(24, 24, (old & 0xF000) | 0x358);
        self.sfx.play(firered_data::sfx::SE_BANG);
        self.set_flag("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE");
    }

    /// `Overworld_MapTypeAllowsTeleportAndFly` (src/overworld.c:1240-1249):
    /// the four map types TELEPORT and FLY work from.
    pub(super) fn map_allows_teleport_and_fly(&self, name: &str) -> bool {
        matches!(
            self.registry.get(name).instance_map_type(),
            "MAP_TYPE_ROUTE" | "MAP_TYPE_TOWN" | "MAP_TYPE_OCEAN_ROUTE" | "MAP_TYPE_CITY"
        )
    }

    /// `sCutGrassMetatileMapping` (`src/fldeff_cut.c:36-68`): maps tall-grass
    /// metatiles across General, Celadon Cycling Road, Safari Zone, and
    /// Viridian Forest to their mowed counterparts.
    pub(super) fn cut_grass_mowed_metatile(id: u16) -> Option<u16> {
        match id {
            0x00D => Some(0x001), // General Plain_Grass -> Plain_Mowed
            0x00A => Some(0x013), // General ThinTreeTop_Grass -> ThinTreeTop_Mowed
            0x00B => Some(0x00E), // General WideTreeTopLeft_Grass -> WideTreeTopLeft_Mowed
            0x00C => Some(0x00F), // General WideTreeTopRight_Grass -> WideTreeTopRight_Mowed
            0x352 => Some(0x33E), // CeladonCity CyclingRoad_Grass -> CyclingRoad_Mowed
            0x300 => Some(0x310), // FuchsiaCity SafariZoneTreeTopLeft_Grass -> Mowed
            0x301 => Some(0x311), // FuchsiaCity SafariZoneTreeTopMiddle_Grass -> Mowed
            0x302 => Some(0x312), // FuchsiaCity SafariZoneTreeTopRight_Grass -> Mowed
            0x284 => Some(0x281), // ViridianForest HugeTreeTopMiddle_Grass -> Mowed
            _ => None,
        }
    }

    /// `SetUpFieldMove_Cut` (`src/fldeff_cut.c:138-159`): counts how many tiles
    /// in the 3x3 square around the player share the player's elevation and
    /// carry `TILE_TERRAIN_GRASS` (`terrain_at == 1`).
    pub(super) fn count_grass_around_player(&self) -> usize {
        let (px, py) = self.actor.tile();
        let elev = self.map.elevation_at(px, py);
        let mut count = 0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (tx, ty) = (px + dx, py + dy);
                if self.map.elevation_at(tx, ty) == elev && self.map.terrain_at(tx, ty) == 1 {
                    count += 1;
                }
            }
        }
        count
    }

    pub(super) fn can_cut_grass_around_player(&self) -> bool {
        self.count_grass_around_player() > 0
    }

    /// `FldEff_UseCutOnGrass` (`src/fldeff_cut.c:169-175`): increments
    /// `GAME_STAT_USED_CUT` and runs `CreateFieldEffectShowMon` before mowing.
    pub(super) fn start_cut_grass(&mut self) {
        self.game_stats.increment("GAME_STAT_USED_CUT");
        self.start_show_mon(Some(ShowMonAfter::CutGrass));
    }

    /// `FldEff_CutGrass` (`src/fldeff_cut.c:200-252`): plays `SE_M_CUT` and
    /// replaces every grass metatile in the 3x3 square at the player's
    /// elevation using `sCutGrassMetatileMapping`.
    pub(super) fn cut_grass_around_player(&mut self) {
        if let Some(se) = firered_data::sfx::id_of("SE_M_CUT") {
            self.sfx.play(se);
        }
        let (px, py) = self.actor.tile();
        let elev = self.map.elevation_at(px, py);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (tx, ty) = (px + dx, py + dy);
                if self.map.elevation_at(tx, ty) == elev && self.map.terrain_at(tx, ty) == 1 {
                    let old = self.map.block_at(tx, ty);
                    let id = GameMap::block_metatile_id(old);
                    if let Some(mowed) = Self::cut_grass_mowed_metatile(id) {
                        self.map.set_block(tx, ty, (old & 0xFC00) | mowed);
                    }
                }
            }
        }
    }

    /// SweetScentWildEncounter: a valid encounter tile/header checks the
    /// roamer first, then generates slot/level directly, bypassing walking
    /// encounter-rate and repel tests. It does not require a SURF party mon.
    pub(super) fn sweet_scent_encounter(&mut self) -> bool {
        let (px, py) = self.actor.tile();
        let map_name = self.map.name().to_string();
        let enc_type = self.map.encounter_type_at(px, py);
        let water = enc_type == 2
            || (self.surfing && firered_data::battle_bg::is_bridge(self.map.behavior_at(px, py)));
        let land = enc_type == 1 && !water;
        if !land && !water {
            return false;
        }
        if land
            && map_name.starts_with("SevenIsland_TanobyRuins_")
            && map_name.ends_with("Chamber")
            && !self.has_flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS")
        {
            return false;
        }
        let Some(table) = self.encounters.land_for_set(&map_name, self.vars.get("VAR_ALTERING_CAVE_WILD_SET")) else { return false; };
        if (land && table.mons.is_empty())
            || (water && table.water.as_ref().map_or(true, |w| w.mons.is_empty()))
        {
            return false;
        }
        self.pending_roamer = self.roamer.as_ref()
            .map(|r| r.try_encounter(&map_name, &mut self.rng)).unwrap_or(false);
        if self.pending_roamer {
            let r = self.roamer.as_ref().unwrap();
            let pair = (r.species.clone(), r.level);
            self.queue_field_wild_battle(pair, true);
            self.pending_encounter_slot = None;
            return true;
        }
        let rolled = if land {
            self.encounters.generate_land_from(table, &mut self.rng)
        } else {
            self.encounters.generate_water_from(table, &mut self.rng)
        };
        let Some((species, level, slot)) = rolled else { return false; };
        self.prepared_enemy_mon = Some(self.create_field_wild_mon(&species, level, slot));
        self.queue_field_wild_battle((species, level), !self.safari_active);
        self.pending_encounter_slot = land.then_some(slot);
        true
    }

    /// `MetatileBehavior_IsRunningDisallowed` (src/metatile_behavior.c:695-700):
    /// the one behavior the map grid marks as no-running (`MB_RUNNING_DISALLOWED`,
    /// constants/metatile_behaviors.h:10).
    pub(super) fn running_disallowed_tile(&self) -> bool {
        let (tx, ty) = self.actor.tile();
        self.map.behavior_at(tx, ty) == MB_RUNNING_DISALLOWED
    }

    /// `Overworld_IsBikingAllowed` (src/overworld.c:948-954): the header's own
    /// `bikingAllowed`. The bag's USE refuses with `PrintNotTheTimeToUseThat`
    /// when it is off, and the avatar drops to on-foot (`src/item_use.c:267`,
    /// `src/overworld.c:887-889`).
    pub(super) fn biking_allowed_here(&self) -> bool {
        self.map.instance_allow_cycling()
    }

    /// The object one tile in front of the player
    /// (`CheckObjectGraphicsInFrontOfPlayer`, src/fldeff_rocksmash.c:21-32):
    /// whatever stands on the facing tile, whatever its elevation.
    pub(super) fn object_in_front(&self) -> Option<usize> {
        let (fx, fy) = self.facing_tile();
        self.npcs
            .iter()
            .position(|n| !n.hidden && n.tile() == (fx, fy))
    }

    /// The tile the player faces (one step along the facing direction).
    pub(super) fn facing_tile(&self) -> (i32, i32) {
        let (tx, ty) = self.actor.tile();
        match self.actor.facing() {
            Direction::Down => (tx, ty + 1),
            Direction::Up => (tx, ty - 1),
            Direction::Left => (tx - 1, ty),
            Direction::Right => (tx + 1, ty),
        }
    }

    /// The facing's own `(dx, dy)` — the jumps' one-pixel-per-other-frame
    /// slides (`DoJumpSpecialSpriteMovement`) nudge by this.
    pub(super) fn facing_delta(&self) -> (i32, i32) {
        match self.actor.facing() {
            Direction::Down => (0, 1),
            Direction::Up => (0, -1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }

    pub(super) fn prepare_encounter_flute(&mut self, name: &str) -> String {
        let white = name == "WHITE_FLUTE";
        self.set_flag(if white { "FLAG_SYS_WHITE_FLUTE_ACTIVE" } else { "FLAG_SYS_BLACK_FLUTE_ACTIVE" });
        self.clear_flag(if white { "FLAG_SYS_BLACK_FLUTE_ACTIVE" } else { "FLAG_SYS_WHITE_FLUTE_ACTIVE" });
        format!("{} used the\\n{}.\\pWild POKéMON will be {}.{{PAUSE_UNTIL_PRESS}}",
            self.player_name, self.items.display_name(name), if white { "lured" } else { "repelled" })
    }

    pub(super) fn begin_encounter_flute(&mut self, name: &str) -> String {
        let text = self.prepare_encounter_flute(name);
        let mut dialogue = Dialogue::new(&text);
        dialogue.box_age = FIELD_BOX_DRAW_FRAMES;
        self.encounter_flute_message = Some((0, dialogue));
        String::new()
    }

    #[inline(never)]
    pub(super) fn use_bag_item_on(&mut self, index: usize, mon: usize) -> String {
        // BERRY POUCH (FieldUseFunc_BerryPouch -> `InitBerryPouchFromBag`): the
        // pouch gets its own screen over the field. It opens with an empty
        // party too, so this sits ahead of the party check.
        if let Some((name, _)) = self.bag.slots.get(index) {
            if self.items.get(name).and_then(|i|i.field_use_func.as_deref())==Some("FieldUseFunc_VsSeeker") {
                self.begin_vs_seeker(self.items.index_of(name).unwrap() as u16);
                return String::new();
            }
            if name == "FAME_CHECKER" {
                self.begin_native_fame_checker();
                return String::new();
            }
            if name == "TM_CASE" {
                self.begin_native_field_tm();
                return String::new();
            }
            if self.items.get(name).and_then(|item|item.field_use_func.as_deref())==Some("FieldUseFunc_TeachyTv") {
                self.begin_teachy_tv(crate::teachy_tv::ReturnTo::Bag);
                return String::new();
            }
            if self.items.get(name).and_then(|item| item.field_use_func.as_deref()) == Some("FieldUseFunc_BlackWhiteFlute") {
                let name = name.clone();
                return self.begin_encounter_flute(&name);
            }
            if name == "BERRY_POUCH" {
                // `SortAndCountBerries` sorts the pocket before the list is
                // built (`SortAndCompactBagPocket`: item order).
                self.bag.sort_pocket(&self.items, "BERRY_POUCH");
                self.pouch = Some(PouchMenu::reopen(0, &self.bag, &self.items));
                return String::new();
            }
            // MAIL's own field use is `ReadMail` (src/item_use.c:239) and never
            // looks at the party either — a bag with a mail in it and no
            // POKéMON still reads the stationery (the ROM's own frame is
            // captured that way, docs/regression-m507).
            if firered_data::mail::index_of(name).is_some() {
                let name = name.clone();
                self.open_mail_read(&name, false, Vec::new(), None, MailBack::Bag);
                return String::new();
            }
            if matches!(
                self.items.behavior_name(name),
                "COIN_CASE" | "POWDER_JAR" | "OLD_ROD" | "GOOD_ROD" | "SUPER_ROD"
            ) || matches!(
                self.items.get(name).and_then(|item| item.field_use_func.as_deref()),
                Some("FieldUseFunc_Bike" | "ItemUseOutOfBattle_Itemfinder" | "FieldUseFunc_PokeFlute")
            ) {
                let name = name.clone();
                return self.use_bag_item_on_mon(&name, 0);
            }
        }
        if self.party.is_empty() {
            return "You have no POKéMON!".into();
        }
        let Some((name, _)) = self.bag.slots.get(index) else {
            return String::new();
        };
        let name = name.clone();
        self.use_bag_item_on_mon(&name, mon)
    }

}
