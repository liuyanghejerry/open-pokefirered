use super::*;

impl FireRedGame {
    /// The box `SendMonToPC` would pick for a caught mon right now: the current
    /// box first, then the next ones, wrapping — `None` when every box is full
    /// (`MON_CANT_GIVE`).
    pub(super) fn pc_catch_destination(&self) -> Option<(usize, String)> {
        use firered_data::save::{PC_BOX_CAPACITY, TOTAL_PC_BOXES};
        let boxes = self.pc_boxes.len().min(TOTAL_PC_BOXES);
        if boxes == 0 { return None; }
        for step in 0..boxes {
            let b = (self.pc_box_cursor + step) % boxes;
            if self.pc_boxes[b].first_free_slot().is_some() {
                return Some((b, self.pc_boxes[b].name.clone()));
            }
        }
        None
    }

    /// ScriptGiveEgg -> CreateEgg(species, TRUE): a real egg, without
    /// recording its species in the Pokédex before hatching.
    pub(super) fn run_giveegg(&mut self, token: &str) {
        let species = self.species_token(token);
        let Some(entry) = self.pokedex.species(&species) else {
            self.vars.set("VAR_RESULT", 2);
            return;
        };
        let cycles = entry.egg_cycles;
        let growth = self.pokedex.growth();
        let moves = growth.initial_moveset_at_level(&species, 5);
        let personality = (self.rng.next(0x1_0000) << 16) | self.rng.next(0x1_0000);
        let iv1 = self.rng.next(0x1_0000);
        let iv2 = self.rng.next(0x1_0000);
        let ivs = [iv1 & 31, (iv1 >> 5) & 31, (iv1 >> 10) & 31,
            iv2 & 31, (iv2 >> 5) & 31, (iv2 >> 10) & 31].map(|iv| iv as u8);
        let mut egg = firered_data::Mon::new_with_ivs(&self.pokedex, &species, 5, &moves, ivs);
        egg.apply_personality(personality, &self.pokedex);
        self.stamp_mon_origin(&mut egg);
        egg.shiny = egg.shiny_value() < 8;
        egg.is_egg = true;
        egg.egg_steps = cycles;
        egg.friendship = cycles as u8;
        egg.met_level = 0;
        egg.met_place = "SPECIAL EGG".into();
        egg.met_location = Some(firered_data::summary_egg::SPECIAL_EGG);
        egg.nickname = "タマゴ".into();
        egg.language = 1; // LANGUAGE_JAPANESE, as CreateEgg writes.
        let result = if self.party.len() < 6 {
            self.party.push(egg);
            0
        } else if let Some((box_id, pos)) = self.pc_store_mon(egg) {
            self.vars.set("VAR_PC_BOX_TO_SEND_MON", box_id as u16);
            self.vars.set("VAR_MON_BOX_ID", box_id as u16);
            self.vars.set("VAR_MON_BOX_POS", pos as u16);
            1
        } else {
            2
        };
        self.vars.set("VAR_RESULT", result);
    }

    /// `SendMonToPC` (src/pokemon.c:3708-3740): a caught mon that does not fit
    /// the party goes to the current box; a full box moves the search on and
    /// wraps around, and only a completely full PC refuses (`MON_CANT_GIVE`).
    /// The line is `gCaughtMonStringIds`' — "Someone's PC", or "BILL'S PC" once
    /// `FLAG_SYS_NOT_SOMEONES_PC` is up.
    pub(super) fn send_caught_mon_to_pc(&mut self, mut mon: firered_data::pokedex::Mon) {
        // The box the ball script's own line named (decided when the battle
        // started); a map change in between is impossible, so it still holds.
        let target = self
            .pending_catch_box
            .filter(|b| *b < self.pc_boxes.len())
            .or_else(|| self.pc_catch_destination().map(|(b, _)| b));
        let Some(b) = target else {
            return; // every box full: nothing to do (the line said so)
        };
        self.pending_catch_box = None;
        if let Some(pos) = self.pc_boxes[b].first_free_slot() {
            // pokemon.c SendMonToPC calls MonRestorePP immediately before
            // copying BoxPokemon. Restore occupied physical move slots only;
            // party catches retain spent PP, and this does not heal HP/status.
            for (slot,(name,pp)) in mon.moves.iter_mut().enumerate().take(4) {
                if name.is_empty() || name=="NONE" {continue;}
                *pp=crate::bag_use::max_pp_with_bonus(
                    self.pokedex.move_(name).map_or(0,|m|m.pp),mon.pp_ups[slot]);
            }
            // SendMonToPC changes the delivery target, never currentBox.
            // The latter remains the player's last browsed storage box.
            let _ = self.pc_boxes[b].insert_slot(pos, mon);
        }
    }

    /// `DexScreen_RegisterMonToPokedex` (src/pokedex_screen.c:3306-3324): a
    /// species that was not in the Pokédex opens the habitat page that carries
    /// it, with the selection cursor on the new plate (`DexScreen_CreateCategory
    /// ListGfx(TRUE)` + `DexScreen_CreateCategoryPageSelectionCursor`) — and
    /// then walks the screen itself through the task's own beats (M846): the
    /// white-out `displaydexinfo` faded the battle into, the page coming back
    /// out of the white, thirty frames of cursor on the new plate, the mon
    /// page, the panel zooming open out of that plate and the cry. A or B
    /// closes the whole screen once the mon page is up — there is no START-menu
    /// ladder to walk, and B does not back out to the table of contents.
    pub(super) fn open_dex_entry(&mut self, species: &str) {
        let Some((category,page,slot))=self.pokedex.habitats().locate(species) else{return;};
        if self.menu.is_none() {
            self.menu = Some(self.new_start_menu());
        }
        if let Some(m) = self.menu.as_mut() {
            m.state = crate::battle::MenuState::DexCategory;
            m.dex_category = category;
            m.dex_page = page;
            m.dex_slot = slot;
            m.menu_entry = None;
            // The beats swallow their own buttons (`case 11` is the task's only
            // input state), so nothing else may sit in front of them.
            m.swallow_input = 0;
            m.dex_registration = Some(crate::battle::DexRegistration {
                category,
                page,
                slot,
                species: species.to_string(),
                t: 0,
            });
        }
        self.dex_entry_open = true;
    }

    /// Take a member's held item back into the bag (party menu ITEM → take;
    /// for a member holding mail, the party page's MAIL → TAKE).
    pub(super) fn take_held_item(&mut self, mon: usize) -> String {
        let Some(member) = self.party.get(mon) else { return "Nothing to take!".into(); };
        let Some(held) = member.held_item.clone() else { return "Nothing to take!".into(); };
        let mail = firered_data::mail::index_of(&held).is_some();
        if mail && member.mail_id.is_some_and(|id| id != firered_data::native_mail::NO_MAIL) {
            let valid = self.native_mail.as_ref().is_some_and(|bank|
                bank.slot(member.mail_id.unwrap()).is_ok())
                && self.pokedex.native_species_id(&member.species).is_some();
            if !valid { return "This MAIL has no removable record.".into(); }
        }
        if !self.add_bag_item(&held, 1) {
            return format!("The BAG is full.\nThe {held} can't be taken.");
        }
        if mail {
            self.erase_native_held_mail(mon).expect("validated before bag mutation");
        }
        if let Some(member) = self.party.get_mut(mon) {
            member.held_item = None;
            if mail { member.mail = None; }
        }
        if mail {
            "MAIL was taken from the\nPOKéMON.".into()
        } else {
            format!("Took the {}!", held)
        }
    }

    /// `ReadMail` (src/mail.c:440): open the MAIL view on `item`. `message`
    /// is the caller's own `messageExists` — the bag's read passes false, the
    /// party page's READ true — and `holder` the member whose icon a BEAD or
    /// DREAM mail prints.
    pub(super) fn open_mail_read(
        &mut self,
        item: &str,
        message: bool,
        words: Vec<String>,
        holder: Option<&str>,
        back: MailBack,
    ) {
        // String-only legacy MonMail did not store the sender. Native records
        // use their saved eight bytes through read_native_held_mail instead.
        let author = String::new();
        // The page that opened the screen stays behind it: the ROM hands the
        // close back to `CB2_BagMenuFromStartMenu` / `CB2_ReturnToPartyMenu
        // FromReadingMail`; the latter recreates the mon's action window
        // (`Task_TryCreateSelectionWindow`, SELECTWINDOW_ACTIONS), cursor0.
        if self.menu.is_none() {
            self.menu = Some(self.new_start_menu());
        }
        if let Some(menu) = self.menu.as_mut() {
            menu.state = match back {
                MailBack::Bag => crate::battle::MenuState::Bag,
                MailBack::Party => crate::battle::MenuState::MonMenu,
                MailBack::Mailbox => crate::battle::MenuState::Root,
            };
            if back == MailBack::Party {
                menu.sub_cursor = 0;
            }
        }
        self.mail_view = Some(MailView::new(
            item,
            message,
            words,
            &author,
            holder,
            self.player_female,
            back,
        ));
    }

    /// `DoEasyChatScreen(EASY_CHAT_TYPE_MAIL, mail.words, cb)`: open the write
    /// screen for the mail `mon` has just been handed. The ROM's entry points
    /// are the party page's give (`CB2_WriteMailToGiveMon`, src/party_menu.c:
    /// 3539) and the bag's (`CB2_WriteMailToGiveMonFromBag`, :5518); both run
    /// the EASY CHAT screen the player picks the nine phrases on.
    pub(super) fn open_mail_write(&mut self, mon: usize, item: &str, from_bag: bool) {
        // `PopulateECGroups` reads the dex: the seen species gate EC_GROUP_
        // POKEMON, the National Dex adds POKéMON2, the league adds the EVENTS
        // and MOVE groups (src/easy_chat.c:483). `FLAG_SYS_GAME_CLEAR` is the
        // port's `game_clear` story flag.
        let seen: Vec<String> = self.dex_seen.clone();
        let clear = self.has_flag("FLAG_SYS_GAME_CLEAR") || self.story_flags.iter().any(|f| f == "game_clear");
        // `IsNationalPokedexEnabled` (src/event_data.c:106-113) reads the flag
        // (`EnableNationalPokedex`, :99-104) — the port's own marker since the
        // dex chain runs the ROM's scripts (M718).
        let national = self.national_dex_enabled();
        let existing = self
            .party
            .get(mon)
            .and_then(|m| m.mail.clone())
            .unwrap_or_default();
        let native_id = self.party.get(mon).and_then(|member| member.mail_id)
            .filter(|id| *id != firered_data::native_mail::NO_MAIL);
        let screen = crate::easy_chat::EasyChat::new(&seen, clear, national).with_frame_type(self.frame_type);
        let screen = if let Some(id) = native_id {
            let Some(raw) = self.native_mail.as_ref().and_then(|bank| bank.slot(id).ok()) else {
                self.notice = Some("This MAIL has no writable record.".into());
                return;
            };
            screen.with_native_words(&raw.words())
        } else {
            screen.with_words_and_native_hints(&existing.words, existing.native_word_hints.as_ref())
        };
        let previous_item = self.pending_mail_give.take()
            .filter(|give| give.mon == mon && give.item == item)
            .and_then(|give| give.previous_item);
        self.easy_chat = Some(Box::new(MailWrite {
            screen,
            mon,
            item: item.to_string(),
            from_bag,
            native_id,
            previous_item,
            copy_applied: false,
        }));
    }

    /// `CB2_ReturnToPartyMenuFromWritingMail` / `CB2_ReturnToPartyOrBagMenu
    /// FromWritingMail`: the screen is done. `gSpecialVar_Result` decides — a
    /// *changed* message keeps the mail on the member and writes the words into
    /// its mail slot, anything else takes the mail off them and puts the
    /// stationery back in the bag (`TakeMailFromMon` + `RemoveBagItem` +
    /// `AddBagItem(item)`); the page that opened the screen comes back.
    pub(super) fn finish_mail_write(&mut self, write: impl std::borrow::Borrow<MailWrite>) {
        let write = write.borrow();
        if write.screen.wrote {
            let words = write.screen.committed();
            if let Some(id) = write.native_id {
                if !self.write_native_mail_words(write.mon, id, write.screen.committed_native_words()) {
                    self.notice = Some("This MAIL has no writable record.".into());
                    return;
                }
            }
            if let Some(m) = self.party.get_mut(write.mon) {
                let mut mail = firered_data::pokedex::MonMail::new(words);
                mail.native_word_hints = Some(write.screen.committed_native_hints());
                m.mail = Some(mail);
            }
        } else {
            // Canceled writing: the mail comes off the member and the
            // stationery goes back to the bag.
            if self.erase_native_held_mail(write.mon).is_err() {
                self.notice = Some("This MAIL has no writable record.".into());
                return;
            }
            if let Some(m) = self.party.get_mut(write.mon) {
                m.mail = None;
                m.held_item = write.previous_item.clone();
            }
            if let Some(previous) = &write.previous_item { self.bag.take(previous); }
            self.add_bag_item(&write.item, 1);
        }
        if self.menu.is_none() { self.menu = Some(self.new_start_menu()); }
        if self.native_parent_mail_finished(write.screen.wrote, write.previous_item.clone()) {
            return;
        }
        if write.screen.wrote {
            self.native_written_mail_return(write.mon,write.item.clone(),write.previous_item.clone(),write.from_bag);
        } else {
            self.native_written_mail_cancel(write.mon,write.item.clone(),write.from_bag);
        }
    }

    /// The party page's MAIL → READ (`CursorCB_Read` → `CB2_ReadHeldMail`):
    /// the mon's own mail, message and all.
    pub(super) fn read_held_mail(&mut self, mon: usize) {
        if self.read_native_held_mail(mon) { return; }
        let Some(member) = self.party.get(mon) else {
            return;
        };
        let Some(item) = member.held_item.clone() else {
            return;
        };
        if firered_data::mail::index_of(&item).is_none() {
            return;
        }
        let (author, words) = match &member.mail {
            Some(mail) => (mail.author.clone(), mail.words.clone()),
            None => (None, Vec::new()),
        };
        let holder = member.species.clone();
        self.open_mail_read(&item, true, words, Some(&holder), MailBack::Party);
        if let (Some(author), Some(view)) = (author, self.mail_view.as_mut()) { view.author = author; }
    }

    /// Give a bag item to a member (swap out any held one back to the bag).
    pub(super) fn give_held_item(&mut self, mon: usize, slot: usize) -> String {
        let Some((name, _)) = self.bag.slots.get(slot) else {
            return String::new();
        };
        let name = name.clone();
        self.pending_mail_give = None;
        let Some(target) = self.party.get(mon) else { return String::new(); };
        if target.held_item.as_deref().is_some_and(|item| firered_data::mail::index_of(item).is_some()) {
            return "MAIL must be removed before\nholding an item.".into();
        }
        if firered_data::mail::index_of(&name).is_some() {
            return self.give_native_mail(mon, &name);
        }
        if !self.bag.take(&name) {
            return String::new();
        }
        let who = self
            .party
            .get(mon)
            .map(|m| m.species.clone())
            .unwrap_or_default();
        let Some(target) = self.party.get(mon) else {
            self.add_bag_item(&name, 1);
            return String::new();
        };
        let swap_note = match target.held_item.clone() {
            Some(old) => {
                if !self.add_bag_item(&old, 1) {
                    self.add_bag_item(&name, 1);
                    return format!("The BAG is full.\nThe {old} can't be taken.");
                }
                format!(" (swapped for the {})", old)
            }
            None => String::new(),
        };
        self.party[mon].held_item = Some(name.clone());
        self.party[mon].bind_enigma_berry(self.enigma_berry.clone().map(std::sync::Arc::new));
        format!("The {who} is now holding {name}!{swap_note}")
    }

    pub(super) fn make_native_region_map(
        &self,
        slot: usize,
        browse: bool,
    ) -> Option<crate::fly_map::FlyMap> {
        let header =
            firered_data::dex_area::map_section(self.map.name())?.strip_prefix("MAPSEC_")?;
        let mut section = header;
        let mut tile = self.actor.tile();
        let mut dimensions = (self.map.map_width(), self.map.map_height());
        if browse {
            let ty = self.map.instance_map_type();
            let dynamic = ty == "MAP_TYPE_SECRET_BASE" || header == "SPECIAL_AREA";
            let entrance = if dynamic {
                self.dynamic_warp_origin.as_ref()
            } else if matches!(
                ty,
                "MAP_TYPE_INDOOR" | "MAP_TYPE_UNDERGROUND" | "MAP_TYPE_UNKNOWN"
            ) {
                self.escape_warp.as_ref()
            } else {
                None
            };
            if let Some((name, x, y)) = entrance {
                if let Some(map) = self.registry.find(name) {
                    dimensions = (map.map_width(), map.map_height());
                    tile = (*x, *y);
                    if dynamic || ty != "MAP_TYPE_INDOOR" {
                        section =
                            firered_data::dex_area::map_section(name)?.strip_prefix("MAPSEC_")?;
                    }
                }
            }
        }
        let flags = crate::fly_map::flag_names()
            .filter(|f| self.has_flag(f))
            .map(str::to_owned)
            .collect();
        let mut map = crate::fly_map::FlyMap::new(
            section,
            self.map.name(),
            tile,
            dimensions,
            self.player_female,
            slot,
            flags,
        )?;
        if browse {
            map.browse(
                crate::fly_map::region_of(header).unwrap_or(map.region),
                self.menu.is_none(),
            );
        }
        Some(map)
    }

    pub(super) fn open_item_town_map(&mut self) {
        let native = self.make_native_region_map(0, true);
        let region = firered_data::region_map::region_of_map(self.map.name());
        let mut menu = self.menu.take().unwrap_or_else(|| self.new_start_menu());
        menu.fly_cursor = 0;
        menu.fly_map_from_party = false;
        menu.world_region = region.into();
        menu.native_fly_map = native;
        menu.state = crate::battle::MenuState::TownMap;
        self.menu = Some(menu);
    }

    pub(super) fn use_bag_item_on_mon(&mut self, name: &str, mon: usize) -> String {
        let name = name.to_string();
        let Some(item) = self.items.get(&name).cloned() else {
            return format!("{}? Nothing happens!", name);
        };
        let effect_name=self.items.behavior_name(&name).to_string();
        if item.field_use_func.as_deref() == Some("FieldUseFunc_BlackWhiteFlute") {
            return self.begin_encounter_flute(&name);
        }
        // BICYCLE (`FieldUseFunc_Bike`, src/item_use.c:276-283): every bike row
        // in the item table shares the one field function (`BICYCLE`,
        // `MACH_BIKE`, `ACRO_BIKE` — the shop hands out `MACH_BIKE`). The USE
        // rings SE_BIKE_BELL when mounting and hands the avatar and the music
        // to `GetOnOffBike`; the ROM prints no line either way.
        if item.field_use_func.as_deref() == Some("FieldUseFunc_Bike") {
            // `ItemUseOutOfBattle_Bicycle` (src/item_use.c:255-272): the
            // refusal first — on the Cycling Road the bag's USE cannot get off
            // (`gText_CantDismountBike`; FRLG's rail checks are the RSE
            // leftovers and `MetatileBehavior_IsVerticalRail` is a stub, so the
            // road flag is the whole test) — and then the header's own
            // `bikingAllowed` (`Overworld_IsBikingAllowed` →
            // `PrintNotTheTimeToUseThat`).
            if self.bike_riding && self.has_flag("FLAG_SYS_ON_CYCLING_ROAD") {
                return "You can't dismount your BIKE here.".into();
            }
            if !self.biking_allowed_here() {
                return crate::bag_use::NOT_THE_TIME_MESSAGE.to_string();
            }
            if !self.bike_riding {
                self.sfx.play(firered_data::sfx::SE_BIKE_BELL);
            }
            self.toggle_bike();
            return String::new();
        }
        // Fishing rods (`FieldUseFunc_Rod`, src/item_use.c:286-295): `CanFish`
        // first — facing anything but fishable water is Oak's refusal — and a
        // cast from there hands the field to `Task_Fishing` (M766).
        if effect_name == "OLD_ROD" || effect_name == "GOOD_ROD" || effect_name == "SUPER_ROD" {
            if self.can_fish() {
                self.start_fishing(&effect_name);
                return String::new();
            }
            return crate::bag_use::NOT_THE_TIME_MESSAGE.to_string();
        }
        if item.field_use_func.as_deref() == Some("ItemUseOutOfBattle_Itemfinder") {
            self.game_stats.increment("GAME_STAT_USED_ITEMFINDER");
            self.begin_itemfinder();
            return String::new();
        }
        if item.field_use_func.as_deref() == Some("FieldUseFunc_PokeFlute") {
            let item_id = self.items.iter().position(|i| i.name == name).unwrap() as u16;
            self.begin_poke_flute(item_id);
            return String::new();
        }
        if item.field_use_func.as_deref() == Some("FieldUseFunc_VsSeeker") {
            self.begin_vs_seeker(self.items.index_of(&name).unwrap() as u16);
            return String::new();
        }
        let authored_escape=match self.pokedex.item_effect(&name) {
            Some(firered_data::studio_items::Effect::Escape{all_maps,maps,consume})=>Some((*all_maps || maps.iter().any(|m|m==self.map.name()),*consume)),
            _=>None,
        };
        if authored_escape.is_some() || (name == "ESCAPE_ROPE" && self.pokedex.item_effect(&name).is_none()) {
            if matches!(authored_escape,Some((false,_))) {return "Can't use that here!".into();}
            if authored_escape.is_none() && !self.map.instance_allow_escaping().unwrap_or_else(||GameMap::allow_escaping(self.map.name())) { return "Can't use that here!".into(); }
            let Some((_map, _x, _y)) = self.escape_destination() else {
                return "Can't use that here!".into();
            };
            if self.bag.count(&name)==0 || (authored_escape.map(|(_,consume)|consume).unwrap_or(true) && !self.bag.take(&name)) {
                return String::new();
            }
            self.reset_state_after_escape();
            self.menu=None;
            self.rope_item_pending=true;
            let mut message=Dialogue::new(&format!("{} used the\\nESCAPE ROPE.{{PAUSE_UNTIL_PRESS}}",self.player_name));
            // DisplayItemMessageOnField copies its dialogue window immediately;
            // this is not Task_DrawFieldMessageBox's deferred draw clock.
            message.box_age=FIELD_BOX_DRAW_FRAMES;
            self.dialogue=Some(message);
            return String::new();
        }
        // FAME CHECKER (never consumed): opens the notable-trainer pages
        // (fame_checker.c — the item use re-enters the checker screen).
        if effect_name == "FAME_CHECKER" {
            self.begin_native_fame_checker();
            return String::new();
        }
        // TOWN MAP is a read-only region view. Only the party field-move
        // flow opens the destination picker, after checking FLY requirements.
        if effect_name == "TOWN_MAP" {
            self.open_item_town_map();
            return String::new();
        }
        // COIN CASE (FieldUseFunc_CoinCase): shows the coin balance.
        if effect_name == "COIN_CASE" {
            if let Some(item_id) = self.items.index_of(&name) {
                let payload = firered_data::quest_log::UsedItem {
                    item: item_id as u16,
                    species: 0xffff,
                    param: 0xffff,
                }
                .payload();
                self.record_quest_log_event(firered_data::quest_log::USED_ITEM_EVENT, &payload);
            }
            return format!("Your COINS:\n{}", self.coins);
        }
        // POWDER JAR (FieldUseFunc_PowderJar): shows the Berry Powder balance.
        if effect_name == "POWDER_JAR" {
            if let Some(item_id) = self.items.index_of(&name) {
                let payload = firered_data::quest_log::UsedItem {
                    item: item_id as u16,
                    species: 0xffff,
                    param: 0xffff,
                }
                .payload();
                self.record_quest_log_event(firered_data::quest_log::USED_ITEM_EVENT, &payload);
            }
            return format!("POWDER QTY: {}", self.berry_powder);
        }
        // Repel (decomp FieldUseFunc_Repel): an active repel refuses a new
        // one ("The effects of a repel lingered!"); otherwise consume and
        // set the step counter (REPEL 100 / SUPER 200 / MAX 250 steps).
        if let Some((steps,consume)) = match self.pokedex.item_effect(&name) {
            Some(firered_data::studio_items::Effect::Repel{steps,consume})=>Some((*steps,*consume)),
            Some(_)=>None,
            None=>match name.as_str() {
            "REPEL" => Some((100,true)),
            "SUPER_REPEL" => Some((200,true)),
            "MAX_REPEL" => Some((250,true)),
            _ => None,
        }} {
            if self.repel_steps > 0 {
                return "The effects of a REPEL\nlingered!".to_string();
            }
            if self.bag.count(&name)==0 || (consume && !self.bag.take(&name)) {
                return String::new();
            }
            self.repel_steps = steps;
            return format!("Used {}!", name);
        }
        // Everything else routes through the decomp classification
        // (crate::bag_use): PARTY_MENU items apply to the chosen mon with
        // structured outcomes, BAG_MENU rows refuse with Oak's line.
        match crate::bag_use::classify_bag_use(&item) {
            crate::bag_use::BagUseKind::OnPokemon => {
                if mon >= self.party.len() {
                    return String::new();
                }
                if effect_name == "SACRED_ASH" {
                    // FieldUseFunc_SacredAsh targets the WHOLE party.
                    let outcome = crate::bag_use::apply_sacred_ash(&mut self.party);
                    return self.handle_apply_outcome(&name, mon, outcome);
                }
                let growth = self.pokedex.growth();
                let mut target = self.party[mon].clone();
                let outcome = crate::bag_use::apply_item_to_pokemon(
                    &name,
                    &mut target,
                    &growth,
                    &self.pokedex,
                );
                self.party[mon] = target;
                if matches!(
                    outcome,
                    crate::bag_use::ItemApplyOutcome::Used { .. }
                        | crate::bag_use::ItemApplyOutcome::EvolutionPending { .. }
                ) {
                    self.apply_item_friendship(mon, &name);
                }
                self.handle_apply_outcome(&name, mon, outcome)
            }
            _ => crate::bag_use::NOT_THE_TIME_MESSAGE.to_string(),
        }
    }

    /// Route an [`crate::bag_use::ItemApplyOutcome`] after a bag use:
    /// consume on success only, open the move chooser for Ether/PP-Up/TM
    /// forget flows, and start the evolution cutscene for pending
    /// evolutions.
    pub(super) fn handle_apply_outcome(
        &mut self,
        name: &str,
        mon: usize,
        outcome: crate::bag_use::ItemApplyOutcome,
    ) -> String {
        match outcome {
            crate::bag_use::ItemApplyOutcome::Used { message, consume, sfx } => {
                if consume && !self.bag.take(name) {
                    return String::new();
                }
                if sfx == Some(crate::bag_use::ItemUseSfx::GlassFlute) {
                    self.sfx.play(firered_data::sfx::SE_GLASS_FLUTE);
                }
                message
            }
            crate::bag_use::ItemApplyOutcome::NoEffect { message } => message,
            crate::bag_use::ItemApplyOutcome::OpenMoveChoice { item } => {
                if let Some(m) = self.menu.as_mut() {
                    m.sub_cursor = 0;
                    m.move_ctx = Some((item, mon));
                    m.state = crate::battle::MenuState::MoveChoice;
                }
                String::new()
            }
            crate::bag_use::ItemApplyOutcome::NeedsMoveReplace { item, move_name } => {
                // The ROM runs this choice on the summary screen itself
                // (`ShowSelectMovePokemonSummaryScreen`): the picked-move page
                // with the incoming move in its fifth slot.
                if let Some(m) = self.menu.as_mut() {
                    m.sub_cursor = 0;
                    m.party_cursor = mon;
                    m.move_ctx = Some((item.clone(), mon));
                    m.move_select = Some(crate::battle::MoveSelect {
                        target: mon,
                        name: move_name,
                        item: Some(item),
                        purpose: crate::battle::MovePurpose::Bag,
                    });
                    m.summary_move_refresh=0;m.summary_detail_row=None;m.summary_hm_warning=0;
                    m.summary_cursor_row = 0;
                    m.summary_page = crate::summary::Page::MovesInfo;
                    m.state = crate::battle::MenuState::Summary;
                    m.begin_move_selection(false);
                }
                String::new()
            }
            crate::bag_use::ItemApplyOutcome::EvolutionPending {
                pre_text,
                from,
                to,
                force,
                consume,
            } => {
                self.help.disable();
                self.evolution_scene = Some(Box::new(EvolutionScene::new(
                    mon, from, to, force, consume.then(|| name.to_string()), pre_text,
                )));
                String::new()
            }
        }
    }
}
