use super::*;

impl FireRedGame {
    /// item_menu.c::UseRegisteredKeyItemOnField admits the original sign
    /// message when SELECT has no usable registration. Keep setup in CB1 so
    /// its script/freezing tasks run before this frame's sprite pass.
    pub(super) fn process_unregistered_select(&mut self, input: &InputState) -> bool {
        if !input.is_just_pressed(GbButton::Select) || input.is_just_pressed(GbButton::Start)
            || self.map.name() == "UnionRoom"
            || self.registered_item.as_ref().is_some_and(|item| self.bag.count(item) > 0)
        {
            return false;
        }
        self.registered_item = None;
        let admitted = self.start_object_script("EventScript_BagItemCanBeRegistered", None);
        if admitted { self.record_quest_log_field_trigger(0x08, Self::held_direction(input), true); }
        admitted
    }

    pub(super) fn process_a_field_interaction(&mut self, input: &InputState) -> bool {
        // A button: talk to the NPC one tile ahead. A running object script
        // owns the field (`lock`/`lockall`), so no new interaction starts
        // under one — the box it opened is paged by the dialogue code above.
        if input.is_just_pressed(GbButton::A)
            && self.script_run.is_none()
            && self.boulder_push.is_none()
        {
            // `ResetFacingNpcOrSignpostVars` (src/script.c:298-302): the box's
            // colour and its frame are decided per interaction — the speaker's
            // own from its sprite, and the signpost plaque from the metatile
            // the player faces. `ResetContextNpcTextColor` also drops the
            // colour a previous script asked for (field_specials.c:1542-1546).
            self.selected_object_slot = 0;
            self.set_var("VAR_TEXT_COLOR", 255);
            self.speaker_color = firered_data::SpeakerColor::Neutral;
            self.msg_signpost = self.faced_signpost();
            // Elevator maps: A on the pad runs the pad's **own** script — the
            // floor list is a bg event (`…_EventScript_FloorSelect`,
            // `GetInteractedBackgroundEventScript`, src/field_control_avatar.c:
            // 462-512) and the generic sign branch below starts it. The
            // Legacy fallback applies only when this map has no admitted
            // floor-selector script. Off-pad A in native elevator rooms must
            // follow ordinary background/object interaction, including gates.
            if let Some(menu) = ElevatorMenu::new(self.map.name()) {
                let (tx, ty) = self.actor.tile();
                let (fx, fy) = match self.actor.facing() {
                    Direction::Down => (tx, ty + 1),
                    Direction::Up => (tx, ty - 1),
                    Direction::Left => (tx - 1, ty),
                    Direction::Right => (tx + 1, ty),
                };
                let scripted = self
                    .events
                    .bg_at(fx, fy)
                    .is_some_and(|b| firered_data::object_scripts::is_trigger_runnable(&b.script));
                let has_floor_script = self.events.bg_events.iter().any(|event|
                    event.script.ends_with("_EventScript_FloorSelect")
                    && firered_data::object_scripts::is_trigger_runnable(&event.script));
                if !scripted && !has_floor_script {
                    self.elevator_menu = Some(menu);
                    return true;
                }
            }
            // GetInteractionScript tries objects before background events,
            // metatiles and water. A null object script must allow those
            // later lookups (e.g. the letter under Vermilion's clipboard),
            // while still recording the selected object and facing vars.
            let facing = self.actor.facing();
            let (dx, dy) = match facing {
                Direction::Down => (0, 1),
                Direction::Up => (0, -1),
                Direction::Left => (-1, 0),
                Direction::Right => (1, 0),
            };
            let (tx, ty) = self.actor.tile();
            let (fx, fy) = (tx + dx, ty + dy);
            // Talking across a counter (`GetInteractedObjectEventScript`,
            // src/field_control_avatar.c:432-444): with no object event on the
            // facing tile and that tile a MB_COUNTER, the object the A press
            // is for stands one further along the same line. The mart clerks
            // stand behind one in most marts — PewterCity_Mart's is at (2,3)
            // behind the counter at (2,4), so without this rule its shop never
            // opened.
            let (fx, fy) = if self.map.behavior_at(fx, fy) == MB_COUNTER
                && !self.npcs.iter().any(|n| !n.hidden && n.tile() == (fx, fy))
            {
                (fx + dx, fy + dy)
            } else {
                (fx, fy)
            };
            // Off-field objects do not answer: a flag is up and no scene has
            // run `addobject` for them yet (`TrySpawnObjectEvents` never built
            // the sprite in the reference either).
            if let Some(i) = self
                .npcs
                .iter()
                .position(|n| !n.hidden && n.tile() == (fx, fy))
            {
                let has_object_script =
                    !matches!(self.npcs[i].script.as_str(), "" | "0" | "0x0" | "NULL");
                if has_object_script {
                    self.record_quest_log_field_trigger(0x01,Self::held_direction(input),false);
                }
                self.vars.set("VAR_LAST_TALKED", self.npcs[i].local_id_num);
                self.select_object_event(i);
                // The speaker's colour rides its sprite (`sTextColorTable`) —
                // the English release's stand-in for the Japanese fonts.
                // A `textcolor` a script left behind still wins until the next
                // interaction clears it (`ContextNpcGetTextColor`'s first
                // branch, field_specials.c:1551-1554).
                self.speaker_color = self
                    .text_color
                    .unwrap_or_else(|| firered_data::npc_text_color(&self.npcs[i].sprite_name));
                // NPC turns to face the player, and the player's own facing
                // lands in VAR_FACING (`Cmd_faceplayer` writes
                // `gSpecialVar_Facing`): DIR_SOUTH 1 / DIR_NORTH 2 /
                // DIR_WEST 3 / DIR_EAST 4. Scripts read it to tell which side
                // of a counter they were approached from.
                // Compiled object scripts issue their own faceplayer after
                // lock. A blanket write here bypasses busy/finished held state.
                if has_object_script
                    && !firered_data::object_scripts::is_runnable(&self.npcs[i].script)
                {
                    self.npcs[i].facing = opposite(facing);
                }
                self.vars.set(
                    "VAR_FACING",
                    match facing {
                        Direction::Down => 1,
                        Direction::Up => 2,
                        Direction::Left => 3,
                        Direction::Right => 4,
                    },
                );
                let authored_script=self.npcs[i].script.clone();
                // Admit the whole original object-script closure before role
                // metadata, flattened story branches or inferred Fame grants.
                // start_object_script preserves instance-authored overrides and
                // chooses the native field executor when its services suffice;
                // otherwise the decoded script runner owns the complete scene.
                // Unsupported closures return false without executing anything.
                if self.start_object_script(&authored_script, Some(i)) {
                    return true;
                }
                if let Some(kind)=self.npcs[i].prize_counter.as_deref().and_then(|k|match k {"mons"=>Some(PrizeKind::Mons),"tms"=>Some(PrizeKind::Tms),"items"=>Some(PrizeKind::Items),_=>None}) {
                    if self.bag.count("COIN_CASE")==0 {self.dialogue=Some(Dialogue::new("A COIN CASE is required…"));return true;}
                    if let Some(prizes)=self.prizes.get(self.map.name()) {
                        self.prize_menu=Some(PrizeMenu::new(kind,prizes));
                        self.dialogue=Some(Dialogue::new("We exchange your COINS for prizes."));
                    }else{self.dialogue=Some(Dialogue::new("This prize counter is not configured."));}
                    return true;
                }
                // FAME CHECKER grants (fame_checker FAMECHECKER_X, N in the
                // decomp scripts): meeting/talking a notable records pages.
                for (key, page) in
                    firered_data::fame_checker::FameChecker::grants_for(&self.npcs[i].script)
                {
                    if let Some(person) = firered_data::fame_checker::PEOPLE.iter().position(|p| p.0 == key) {
                        self.grant_fame_flavor(person, page as u16);
                    }
                }
                // Mt. Moon's fossil pair is not a pair of ground picks: each
                // one asks first and taking it sends the other off with
                // MIGUEL (MtMoon_B2F_EventScript_DomeFossil/…HelixFossil).
                if let Some(dome) = match self.npcs[i].script.as_str() {
                    "MtMoon_B2F_EventScript_DomeFossil" => Some(true),
                    "MtMoon_B2F_EventScript_HelixFossil" => Some(false),
                    _ => None,
                } {
                    // The pair's own scripts run this whole scene now (M750):
                    // the ask, `removeobject` of the one taken,
                    // `giveitem_msg` of the other, MIGUEL's walk to the one he
                    // keeps and his `copyobjectxytoperm` — and the two
                    // sequences M746 brought into the movement asset
                    // (`MtMoon_B2F_Movement_MiguelTo…Fossil`). The hand-written
                    // pair below stays for a corpus that does not carry them.
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    self.mtmoon_fossil_ask(dome);
                    return true;
                }
                // Oak's five AIDES (one per gate house): the POKéDEX-count
                // reward runs off the aide's own script now (M754) — the
                // `call …_EventScript_GetAideRequestInfo` string buffers, the
                // `specialvar … GetPokedexCount` behind the `goto_if_lt` rows,
                // the `checkitemspace`/`giveitem_msg` pair and the flag. The
                // hand-written ask/answer below stays for a corpus that does
                // not carry it.
                if let Some(idx) = Self::OAKS_AIDES
                    .iter()
                    .position(|(s, ..)| *s == self.npcs[i].script)
                {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    let ask = self.npcs[i].text.clone();
                    self.oaks_aide_interact(idx, ask);
                    return true;
                }
                // Vermilion's Oak AIDE points you at the ROUTE 2 package and
                // then leaves for good (`VermilionCity/scripts.inc:222-227`
                // setflag FLAG_TALKED_TO_OAKS_AIDE_IN_VERMILION; the map's
                // OnTransition hides him from then on). His script runs it now
                // (M754); the hand-written pair below stays for a corpus that
                // does not carry it.
                if self.npcs[i].script == "VermilionCity_EventScript_OaksAide" {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if !self
                        .story_flags
                        .iter()
                        .any(|f| f == "FLAG_TALKED_TO_OAKS_AIDE_IN_VERMILION")
                    {
                        self.story_flags
                            .push("FLAG_TALKED_TO_OAKS_AIDE_IN_VERMILION".into());
                        self.story_flags
                            .push("hidden:FLAG_HIDE_VERMILION_CITY_OAKS_AIDE".into());
                    }
                    if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::with_names(
                            &text,
                            &self.player_name,
                            &self.rival_name,
                        ));
                    }
                    return true;
                }
                // Ground item (item ball / fossil): pick it up directly.
                // Story givers also carry a scripted giveitem — their gift is
                // granted by the dedicated branch below, not as a ground pick.
                if let Some(item) = self.npcs[i].item.clone() {
                    if !(self.npcs[i].is_president
                        || self.npcs[i].is_lapras_guy
                        // The captain's HM01 is handed over by his own scene
                        // (and he stays aboard for the farewell line).
                        || self.npcs[i].is_captain
                        || self.npcs[i].script.contains("MrFuji")
                        || self.npcs[i].script.contains("TeaWoman")
                        // MR. PSYCHIC's TM29 is his own scene (he explains
                        // it on every later visit), and so is the berry
                        // powder man's POWDER JAR (his pouch check gates it).
                        || self.npcs[i].script.contains("MrPsychic")
                        || self.npcs[i].script.contains("BerryPowderMan")
                        // …and so are the museum's OLD AMBER and Route 12's
                        // gate girl's TM27 (their own scenes hand them over).
                        || self.npcs[i].script.contains("OldAmberScientist")
                        || self.npcs[i].script.contains("Route12_NorthEntrance_2F_EventScript_Lass")
                        // Berry Forest Lostelle: her IAPAPA BERRY is the
                        // post-battle rescue reward, not a ground pick.
                        || self
                            .npcs[i]
                            .script
                            .contains("BerryForest_EventScript_Lostelle"))
                    {
                        // The ball's own script is `finditem ITEM_X` (M745) —
                        // the ROM's pickup scene: `checkitemspace`, the fanfare,
                        // "found one X!" and the put-away box, and the
                        // `removeobject` that only a *successful* pickup runs.
                        // The executor takes it when the whole script is
                        // runnable; the hand-written shortcut below stays for a
                        // ball whose script the corpus does not carry.
                        if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                            return true;
                        }
                        self.pick_up_item(i, &item);
                        return true;
                    }
                }
                // The six original static-mon scripts own cry/text waits,
                // special battle identity and each outcome's removal flags.
                // Capture also needs FLAG_SYS_SPECIAL_WILD_BATTLE during the
                // map's OnResume; an immediate encounter bypasses that owner.
                if matches!(self.npcs[i].script.as_str(),
                    "CeruleanCave_B1F_EventScript_Mewtwo" |
                    "PowerPlant_EventScript_Zapdos" |
                    "PowerPlant_EventScript_Electrode1" |
                    "PowerPlant_EventScript_Electrode2" |
                    "SeafoamIslands_B4F_EventScript_Articuno" |
                    "MtEmber_Summit_EventScript_Moltres")
                {
                    self.start_object_script(&self.npcs[i].script.clone(),Some(i));
                    return true;
                }
                // Trainer: battle (gym leaders too, even with TRAINER_TYPE_NONE).
                if let Some(tid) = self.npcs[i].trainer_id.clone() {
                    let battles = self.npcs[i].trainer_type == "TRAINER_TYPE_NORMAL"
                        || self.npcs[i].is_gym_leader
                        // Talk-battle trainers (decomp trainerbattle_no_intro
                        // on a TRAINER_TYPE_NONE object, e.g. Mt. Moon's
                        // SUPER_NERD_MIGUEL and Cerulean's robbed-yard GRUNT).
                        || self.npcs[i].script.contains("Miguel")
                        || self.npcs[i].script.ends_with("EventScript_Grunt")
                        && self.map.name() == "CeruleanCity";
                    if battles && !self.defeated_trainers.contains(&tid) {
                        // M588: when the object's own script carries a
                        // `trainerbattle_*` **with an event script** (the gym
                        // leaders' badge blocks), the script is the authority —
                        // the shortcut below cannot see that block. Every other
                        // trainer keeps this hand-written path (their scenes
                        // have their own port-side bookkeeping).
                        //
                        // M1066: the four Elite Four rooms are the exception
                        // that check cannot see. Their leaders' macros are
                        // `trainerbattle_no_intro` — a form with **no** event
                        // script argument, so `object_event_script` answers
                        // `None` — while the script around it is the whole
                        // ladder: the intro box, the battle, and (the half a
                        // battle-only path never runs) `setflag
                        // FLAG_DEFEATED_<LEADER>` + `OpenDoor`'s metatiles,
                        // which are what opens the door north. Without it the
                        // ladder cannot be *walked* at all: LORELEI falls, the
                        // room stays shut and the party stands at her tile.
                        let label = self.npcs[i].script.clone();
                        let league_leader = self.map.name().starts_with("PokemonLeague_")
                            && label.contains("_EventScript_");
                        if (Self::object_event_script(&label).is_some() || league_leader)
                            && self.start_object_script(&label, Some(i))
                        {
                            return true;
                        }
                        self.start_trainer_battle(&tid);
                        return true;
                    }
                    // VS SEEKER: talking to a READY rematchable trainer
                    // starts the rematch at the next stage (GetRematchTrainerId);
                    // winning advances the stage (ClearRematchState...).
                    if battles
                        && self.trainer_ready_for_rematch(&tid, self.npcs[i].local_id_num as usize)
                    {
                        let stage = self.native_rematch_opponent(&tid).unwrap_or_else(|| tid.clone());
                        self.start_trainer_battle(&stage);
                        self.active_rematch_base = Some(Self::base_trainer_id(&tid));
                        self.rematch_battle_callback = self.battle.is_some() || self.double_battle.is_some();
                        return true;
                    }
                }
                // Rock Smash rock: break it with a mon knowing ROCK SMASH.
                if self.npcs[i].sprite_name == "rock_smash_rock" {
                    // The corpus script drives the boulder now (M773:
                    // `EventScript_RockSmash` — the badge gate, the party
                    // check, the message, the break movement and the
                    // encounter roll); the hand-written branch below stays as
                    // the corpus-missing fallback.
                    let label = self.npcs[i].script.clone();
                    if firered_data::object_scripts::is_runnable(&label) {
                        self.start_object_script(&label, Some(i));
                        return true;
                    }
                    if self.has_flag("FLAG_BADGE06_GET") && self
                        .party
                        .iter()
                        .any(|m| m.moves.iter().any(|(n, _)| n == "ROCK_SMASH"))
                    {
                        // The rock's own `FLAG_TEMP_1x`, exactly like the cut
                        // tree above (`EventScript_RockSmash` → `removeobject`).
                        let flag = self.npcs[i].object_flag.clone();
                        if let Some(flag) = flag {
                            self.set_flag(&flag);
                        }
                        self.deactivate_object(i);
                        self.notice = Some("Smash! The rock broke apart!".into());
                        self.prepare_rock_smash_encounter();
                    } else {
                        self.notice =
                            Some("It's a rock... you'd need ROCK SMASH to break it!".into());
                    }
                    return true;
                }
                // Cut tree: the corpus script fells it (M808) — the same shape
                // the boulder took in M773. `EventScript_CutTree` is the badge
                // gate, the party check, the YES/NO, the "used CUT" line, the
                // `dofieldeffect`, the fall movement and the `removeobject`.
                if self.npcs[i].is_cut_tree {
                    let label = self.npcs[i].script.clone();
                    if firered_data::object_scripts::is_runnable(&label) {
                        // The script is the authority. A start that *fails*
                        // means another script owns the field (the press is
                        // re-read next frame) — never a silent instant cut,
                        // which would skip the badge gate.
                        self.start_object_script(&label, Some(i));
                        return true;
                    }
                    // A tree whose label the corpus does not carry keeps the
                    // port's own path.
                    self.try_cut_tree(i);
                    return true;
                }
                // The captain's own script owns the seasickness, neutral
                // back-rub narration, MUS_HEAL, delayed turn, HM01 receipt
                // and CUT explanation. Its final flag/scene write arms the
                // departure only after the player finishes reading.
                if self.npcs[i].is_captain {
                    self.start_object_script(&self.npcs[i].script.clone(),Some(i));
                    return true;
                }
                // Silph president: one-time MASTER BALL (FRLG SilphCo 11F).
                if self.npcs[i].is_president {
                    // The original scene owns gender-specific thanks, bag
                    // space, item/fanfare, prototype text and the native flag.
                    // Never replace it with an immediate grant or alias flag.
                    self.start_object_script(&self.npcs[i].script.clone(), Some(i));
                    return true;
                }
                // Silph employee: one-time LAPRAS Lv25 (FRLG SilphCo 7F).
                if self.npcs[i].is_lapras_guy {
                    // givemon's party/PC/full-storage result, nickname ask,
                    // transfer text and native flag all belong to this scene.
                    self.start_object_script(&self.npcs[i].script.clone(), Some(i));
                    return true;
                }
                // Pokemon Tower 7F Mr. Fuji: once the ghost is calmed he
                // escorts you to his house (FRLG warp), where the flute waits.
                if self.npcs[i].script == "PokemonTower_7F_EventScript_MrFuji" {
                    // His own row runs now (M1042): `setflag FLAG_HIDE_TOWER_FUJI`
                    // + `clearflag FLAG_HIDE_POKEHOUSE_FUJI` + `setflag
                    // FLAG_RESCUED_MR_FUJI`, the box and the escort `warp`
                    // (`PokemonTower_7F/scripts.inc:4-17`). The three flags are
                    // the whole point: the Tower's Fuji leaves the map with the
                    // first, the house has him with the second, and Saffron's
                    // door guard, Lavender's CooltrainerF and the house's
                    // Youngster all branch on the third. The hand-written pair
                    // below stays as the fallback.
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if self.story_flags.iter().any(|f| f == "marowak_calmed") {
                        // `PokemonTower_7F/scripts.inc:8-10`'s three writes, in
                        // the row's own order.
                        self.set_flag("FLAG_HIDE_TOWER_FUJI");
                        self.clear_flag("FLAG_HIDE_POKEHOUSE_FUJI");
                        self.set_flag("FLAG_RESCUED_MR_FUJI");
                        self.enter_map("LavenderTown_VolunteerPokemonHouse", 4, 7);
                    } else if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return true;
                }
                // Mr. Fuji at the Volunteer Pokemon House: one-time POKé FLUTE.
                if self.npcs[i].script == "LavenderTown_VolunteerPokemonHouse_EventScript_MrFuji" {
                    // His own script runs now (M778): the `FLAG_GOT_POKE_FLUTE`
                    // gate, the ask, `checkitemspace`, `setflag`,
                    // `giveitem_msg` with `MUS_OBTAIN_KEY_ITEM` and the
                    // explanation. The hand-written pair below stays as the
                    // fallback.
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if self.story_flags.iter().any(|f| f == "poke_flute") {
                        self.dialogue = Some(Dialogue::new(
                            "MR. FUJI: Has my POKé FLUTE\\nhelped you?",
                        ));
                    } else {
                        if !self.give_item_or(
                            "POKE_FLUTE",
                            1,
                            "LavenderTown_VolunteerPokemonHouse_EventScript_NoRoomForPokeFlute",
                        ) {
                            return true;
                        }
                        self.story_flags.push("poke_flute".into());
                        self.notice = Some("Obtained the POKE FLUTE!".into());
                        let text = "MR. FUJI: {P}…\\pYour POKéDEX quest is one that\\nrequires strong dedication.\\pWithout deep love for POKéMON,\\nyour quest may fail.\\pI'm not sure if this will help you,\\nbut I'd like you to have it.\\p{P} received a POKé FLUTE\\nfrom MR. FUJI.\\pUpon hearing the POKé FLUTE,\\nsleeping POKéMON will spring awake.\\pTry using it on POKéMON that are\\nsleeping obstacles.";
                        self.dialogue =
                            Some(Dialogue::new(&text.replace("{P}", &self.player_name)));
                    }
                    return true;
                }
                // These original scripts own the National-Dex gift gate,
                // bag refusal/receipt, and each shop introduction/expansion.
                if matches!(self.npcs[i].script.as_str(),
                    "ThreeIsland_DunsparceTunnel_EventScript_Prospector" |
                    "TwoIsland_EventScript_Clerk") {
                    self.start_object_script(&self.npcs[i].script.clone(), Some(i));
                    return true;
                }
                // The original scientist owns fossil choice/confirmation,
                // handover, the entrance's revival delay, gift/PC delivery,
                // nickname and FLAG_REVIVED_* receipt. Never revive on A.
                if self.npcs[i].script == "CinnabarIsland_PokemonLab_ExperimentRoom_EventScript_FossilScientist" {
                    self.start_object_script(&self.npcs[i].script.clone(), Some(i));
                    return true;
                }

                // One Island's Celio (M1074): every branch of his talk — the
                // Bill facts, the National-Dex request, the RUBY hand-over
                // (RAINBOW PASS + `special InitRoamer`) and the SAPPHIRE
                // scene — is his own compiled script now, so the generic
                // `start_object_script` last stop handles him and the
                // hand-written reconstruction that used to live here is gone
                // (it also handed over the two event tickets, which the Hall
                // of Fame now does the way `post_battle_event_funcs.c` does).
                // Mt. Ember RubyPath: the ruby the rockets were digging for
                // (FRLG FLAG_GOT_RUBY; picked_items persists the pickup).
                if self.npcs[i].script == "MtEmber_RubyPath_B5F_EventScript_Ruby" {
                    // The ROM's scene is `setflag FLAG_GOT_RUBY` +
                    // `removeobject` + `giveitem_msg`
                    // (`MtEmber_RubyPath_B5F_EventScript_Ruby`, which lives in
                    // the B3F file, scripts.inc:4-10): Celio's compiled talk
                    // branches on exactly that flag, so the pickup has to
                    // raise it too.
                    self.set_flag("FLAG_GOT_RUBY");
                    self.pick_up_item(i, "RUBY");
                    return true;
                }
                // The Sapphire pickup uses the original object script below:
                // its drop-in, shake, facing branches, taunt, exit and final
                // password flag must finish before the warehouse is unlocked.
                // M1079: the Lostelle chain's four hand-written scenes left
                // here — Berry Forest's Lostelle (the plea, the `setwildbattle
                // SPECIES_HYPNO, 30`, the IAPAPA BERRY thanks and the warp home
                // to the Joyful Game Corner), the father's two moods, Lostelle
                // at home, and the Two Island AntiBiker pair's "those BIKERS"
                // lines.  All four labels are `runnable` and the executor runs
                // them from `data/maps/*/scripts.inc` now, which is the point:
                // the hand-written copies double-fired the scenes the compiled
                // ones start (the same shape M1067 removed from the League's
                // champion room).  What is left of them is the generic
                // `start_object_script` stop below.
                // Memorial Pillar elder (FRLG): the first visit he rates
                // your party; the next visit he hands over TM42.
                if self.npcs[i].script
                    == "FiveIsland_MemorialPillar_EventScript_MemorialMan"
                {
                    if !self
                        .story_flags
                        .iter()
                        .any(|f| f == "met_memorial_man")
                    {
                        self.story_flags.push("met_memorial_man".into());
                        let strongest = self
                            .party
                            .iter()
                            .max_by_key(|m| m.level)
                            .map(|m| format!("{} L{}", m.display_name(), m.level))
                            .unwrap_or_else(|| "nothing".into());
                        self.dialogue = Some(Dialogue::new(&format!(
                            "I polish this memorial...\\pYour strongest partner is\\n{S}, hm? Raise it with care.",
                            S = strongest
                        )));
                    } else if !self.story_flags.iter().any(|f| f == "got_tm42_memorial")
                    {
                        self.add_bag_item("TM42", 1);
                        self.story_flags.push("got_tm42_memorial".into());
                        self.dialogue = Some(Dialogue::new(
                            "Your POKéMON shine with trust.\\nTake this in memoriam.\\pReceived TM42!",
                        ));
                    } else {
                        self.dialogue = Some(Dialogue::new(
                            "I polish the memorial...\\nMay your journey honor it.",
                        ));
                    }
                    return true;
                }
                // Pallet lab Prof. Oak: after the champion run he upgrades the
                // POKéDEX to the National Mode; once upgraded he rates it
                // (FRLG PokedexRating: seen/caught counts vs Kanto tiers).
                // The lab's rival talks off his own script now (M719): he
                // challenges from the row-8 trigger, not from a talk.
                // Mom: before the lab rival is beaten she points to Prof. Oak
                // (FRLG Text_AllBoysLeaveOakLookingForYou); afterwards she
                // heals the party (MomHeal: rest + LookingGreatTakeCare). Her
                // script runs both arms now (M754) — the
                // `goto_if_set FLAG_BEAT_RIVAL_IN_OAKS_LAB` row, the
                // `checkplayergender` pair, and `MomHeal`'s
                // `call EventScript_OutOfCenterPartyHeal`. The hand-written
                // pair below stays for a corpus that does not carry it.
                if self.npcs[i].script == "PalletTown_PlayersHouse_1F_EventScript_Mom" {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if self.story_flags.iter().any(|f| f == "beat_rival_in_oaks_lab") {
                        self.heal_party();
                        // Home is the default heal location.
                        self.last_heal =
                            Some((self.map.name().to_string(), tx, ty));
                        self.dialogue = Some(Dialogue::new(&format!(
                            "MOM: {}!\\nYou should take a quick rest.\\pMOM: Oh, good! You and your\\nPOKéMON are looking great.\\lTake care now!",
                            self.player_name,
                        )));
                    } else {
                        self.dialogue = Some(Dialogue::new(
                            "MOM: ...Right.\\nAll boys leave home someday.\\lIt said so on TV.\\pOh, yes. PROF. OAK, next door, was\\nlooking for you.",
                        ));
                    }
                    return true;
                }
                // Fan-club chairman: he asks whether the player came to hear
                // about his POKéMON, tells the story, and the BIKE VOUCHER
                // comes out of it (VermilionCity_PokemonFanClub/scripts.inc:
                // 7-35). The yes/no is the script's own `MSGBOX_YESNO`, so the
                // two replies are the `VAR_RESULT` rows in `story_text`.
                if self.npcs[i].script == "VermilionCity_PokemonFanClub_EventScript_Chairman" {
                    // The corpus script drives him now (M776): his own
                    // `MSGBOX_YESNO`, the `checkitemspace ITEM_BIKE_VOUCHER`
                    // row, `setflag FLAG_GOT_BIKE_VOUCHER` and the
                    // `giveitem_msg`. The hand-written pair below stays as the
                    // fallback.
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if self.bag.count("BIKE_VOUCHER") > 0
                        || self.story_flags.iter().any(|f| f == "got_bike_voucher")
                    {
                        self.say_branch_line("VermilionCity_PokemonFanClub_EventScript_Chairman");
                    } else {
                        let ask = self.npcs[i].text.clone().unwrap_or_default();
                        self.pending_choice = Some(ChoiceAction::FanClubChairman);
                        self.dialogue = Some(Dialogue::with_choice(&ask, &["YES", "NO"]));
                    }
                    return true;
                }
                // The club regulars: the WOMAN and the FAT MAN trade barbs
                // about their own mon. Each one's "spoke last" marker is a
                // *temp* flag (SPOKE_TO_WOMAN_LAST = FLAG_TEMP_2,
                // SPOKE_TO_FAT_MAN_LAST = FLAG_TEMP_3 — scripts.inc:1-2), so
                // the lines only flip while both stay in the room; the map
                // loader wipes the temp block on every load.
                if self.npcs[i].script == "VermilionCity_PokemonFanClub_EventScript_Woman" {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if self.vars.get("FLAG_TEMP_3") != 0 {
                        self.say_branch_line("VermilionCity_PokemonFanClub_EventScript_Woman");
                        self.vars.set("FLAG_TEMP_3", 0);
                    } else {
                        if let Some(text) = self.npcs[i].text.clone() {
                            self.dialogue = Some(Dialogue::new(&text));
                        }
                        self.vars.set("FLAG_TEMP_2", 1);
                    }
                    return true;
                }
                if self.npcs[i].script == "VermilionCity_PokemonFanClub_EventScript_FatMan" {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if self.vars.get("FLAG_TEMP_2") != 0 {
                        self.say_branch_line("VermilionCity_PokemonFanClub_EventScript_FatMan");
                        self.vars.set("FLAG_TEMP_2", 0);
                    } else {
                        if let Some(text) = self.npcs[i].text.clone() {
                            self.dialogue = Some(Dialogue::new(&text));
                        }
                        self.vars.set("FLAG_TEMP_3", 1);
                    }
                    return true;
                }
                // The club's PIKACHU and SEEL: `playmoncry SPECIES_X,
                // CRY_MODE_NORMAL` before their line (scripts.inc:93-111).
                if self.npcs[i].script == "VermilionCity_PokemonFanClub_EventScript_Pikachu"
                    || self.npcs[i].script == "VermilionCity_PokemonFanClub_EventScript_Seel"
                {
                    // Their own scripts: `waitse` + `playmoncry SPECIES_X,
                    // CRY_MODE_NORMAL` + the line + `waitmoncry` (M776).
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    let species =
                        if self.npcs[i].script.ends_with("Pikachu") { "PIKACHU" } else { "SEEL" };
                    self.sfx.cry(species, firered_data::cries::CryMode::Normal, 0);
                    if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return true;
                }
                // Bike shop clerk: exchange the voucher for the MACH BIKE
                // (FRLG CeruleanCity_BikeShop).
                if self.npcs[i].script == "CeruleanCity_BikeShop_EventScript_Clerk" {
                    // The corpus script drives him now (M777): the money box +
                    // `multichoice MULTICHOICE_BIKE_SHOP`, the "you can't
                    // afford it" row and the voucher exchange
                    // (`msgreceiveditem` + `setflag FLAG_GOT_BICYCLE` +
                    // `additem` + `removeitem`). The hand-written branch below
                    // stays as the fallback.
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if self.got_bike {
                        self.dialogue = Some(Dialogue::new(
                            "CLERK: How do you like the new bicycle? \nWear that helmet and ride safely!",
                        ));
                    } else if self.bag.count("BIKE_VOUCHER") > 0 {
                        self.bag.take("BIKE_VOUCHER");
                        self.add_bag_item("BICYCLE", 1);
                        self.got_bike = true;
                        // FLAG_GOT_BICYCLE: the shop youngster and the Cycling
                        // Road gates branch on it (CeruleanCity_BikeShop/
                        // scripts.inc:59, Route16_NorthEntrance_1F/scripts.inc:8).
                        self.story_flags.push("got_bicycle".into());
                        self.dialogue = Some(Dialogue::new(
                            "CLERK: Awesome! Your BIKE VOUCHER is legit! \\pYou got the MACH BIKE! \\pYou can ride it off road. Hold the B Button to mount!",
                        ));
                    } else if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return true;
                }
                // Oak's own script runs from the corpus now (M718): the
                // parcel handout, the rival's burst-in, the POKéDEX and the
                // five POKé BALLs are `PalletTown_ProfessorOaksLab_EventScript_
                // ProfOak` → `…_ReceiveDexScene` (PalletTown_ProfessorOaksLab/
                // scripts.inc:560-700), so the hand-written reconstruction
                // that stood here is gone.
                // Rival's house Daisy runs her own script now (M722):
                // `PalletTown_RivalsHouse_EventScript_Daisy` — the staged
                // greeting, the TOWN MAP errand reward, the friendship
                // rating's seven tiers and (post-game) the massage.
                // Celadon Condominiums tea lady (FRLG EventScript_TeaWoman):
                // she hands over the TEA that opens Saffron's gate guards.
                if self.npcs[i].script == "CeladonCity_Condominiums_1F_EventScript_TeaWoman" {
                    // Her own script runs now (M777): the three gates
                    // (`FLAG_TALKED_TO_TEA_LADY_AFTER_HOF`, `FLAG_SYS_GAME_CLEAR`
                    // for the Daisy hint, `FLAG_GOT_TEA`), the `giveitem`
                    // ITEM_TEA and its `EventScript_BagIsFull` row.
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if self.bag.count("TEA") > 0
                        || self.story_flags.iter().any(|f| f == "got_tea")
                    {
                        self.dialogue = Some(Dialogue::new(
                            "My dear POKéMON keep me company.\\nMEOWTH even brings money home!",
                        ));
                    } else {
                        self.story_flags.push("got_tea".into());
                        self.add_bag_item("TEA", 1);
                        self.dialogue = Some(Dialogue::new(&format!(
                            "You shouldn't spend all your money\\non drinks.\\pTry this instead.\\p{} received the TEA!\\pNothing beats thirst like some hot\\nTEA.\\pIt really is the best.",
                            self.player_name,
                        )));
                    }
                    return true;
                }
                // Game Freak development room game designer (FRLG
                // EventScript_Designer): with every Kanto dex entry caught
                // (HasAllKantoMons — Mew excluded) he shows the DIPLOMA.
                if self.npcs[i].script == "CeladonCity_Condominiums_3F_EventScript_Designer" {
                    if self.start_object_script(&self.npcs[i].script.clone(),Some(i)) { return true; }
                    if self.has_all_kanto_mons() {
                        self.diploma_shown = true;
                        // special ShowDiploma: the full-screen certificate
                        // (KANTO title, upgraded to NATIONAL by
                        // HasAllMons — pokedex.c:123 event-mons excluded).
                        self.diploma = Some(DiplomaScreen::new(
                            self.has_all_mons(),
                            self.player_name.clone(),
                        ));
                    } else {
                        self.dialogue = Some(Dialogue::new(
                            "I'm the game designer!\\pFilling up your POKéDEX is tough,\\nbut don't quit!\\pWhen you finish, come tell me!",
                        ));
                    }
                    return true;
                }
                // Viridian tutorial old man (FRLG EventScript_TutorialOldMan):
                // pre-dex he lies in front of the road ("This is private
                // property!"), post-dex the lesson runs, and post-tutorial he
                // repeats the weakening advice. His script decides now (M754)
                // — the `goto_if_set FLAG_BADGE01_GET` row first, then the map
                // var's three arms (1 is the lesson itself, `special
                // StartOldManTutorialBattle`); the hand-written scene below
                // stays for a corpus that does not carry it.
                if self.npcs[i].script == "ViridianCity_EventScript_TutorialOldMan" {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    // `goto_if_set FLAG_BADGE01_GET, …_AskIfTeachyTVHelpful`
                    // comes first (ViridianCity/scripts.inc:262-267): with the
                    // BOULDER BADGE in hand he only asks about the TEACHY TV,
                    // and its two replies are the `VAR_RESULT` rows in
                    // `story_text`.
                    if self.defeated_trainers.iter().any(|t| t == "LEADER_BROCK") {
                        let ask = "Well, now, I've had my coffee, and\\nthat's what I need to get going!\\pBut I made it too strong.\\nIt gave me a headache…\\pIncidentally, is my old TEACHY TV\\nhelping you?";
                        self.pending_choice =
                            Some(ChoiceAction::StoryQuestion(self.npcs[i].script.clone()));
                        self.dialogue = Some(Dialogue::with_choice(ask, &["YES", "NO"]));
                        return true;
                    }
                    if self.story_flags.iter().any(|f| f == "old_man_tutorial_done") {
                        if self.story_flags.iter().any(|f| f == "got_teachy_tv") {
                            self.dialogue = Some(Dialogue::new(
                                "Well, now, I've had my coffee, and\\nthat's what I need to get going!\\pBut I made it too strong.\\nIt gave me a headache...\\pIncidentally, are you filling your\\nPOKéDEX?\\pAt first, focus on weakening the\\nPOKéMON before trying to catch it.",
                            ));
                        } else {
                            self.add_bag_item("TEACHY_TV", 1);
                            self.story_flags.push("got_teachy_tv".into());
                            self.dialogue = Some(Dialogue::new(&format!(
                                "That was educational!\\p{} received TEACHY TV!\\pWatching it should teach you\\na thing or two about battle!",
                                self.player_name,
                            )));
                        }
                    } else {
                        self.dialogue = Some(Dialogue::new(
                            "Well, now, I've had my coffee, and\\nthat's what I need to get going!\\pHm?\\nWhat is that red box you have?\\pAh, so you're working on your\\nPOKéDEX.\\pThen let me give you a word of\\nadvice.\\pWhenever you catch a POKéMON,\\nthe POKéDEX automatically updates\\lits data.\\p...You don't know how to catch\\na POKéMON?\\pI suppose I had better show you\\nthen!",
                        ));
                        if self.story_flags.iter().any(|f| f == "got_pokedex") {
                            self.story_flags.push("old_man_tutorial_done".into());
                        }
                    }
                    return true;
                }
                // Rival's house wall map: once Daisy's copy is taken it reads
                // as the Kanto map (FRLG Text_ItsBigMapOfKanto).
                if self.npcs[i].script == "PalletTown_RivalsHouse_EventScript_TownMap" {
                    self.dialogue = Some(Dialogue::new(
                        "It's a big map of the KANTO region.\\nNow this would be useful!",
                    ));
                    return true;
                }
                // Saffron Dojo pedestals: one Hitmon Lv25 from the Master
                // (FRLG FLAG_GOT_HITMON_FROM_DOJO — once per save).
                if self.npcs[i].script.contains("HitmonleeBall")
                    || self.npcs[i].script.contains("HitmonchanBall")
                {
                    // Original preview, YESNO, gift/PC result, receipt and
                    // nickname script own this interaction when compiled.
                    let label=self.npcs[i].script.clone();
                    if self.start_object_script(&label,Some(i)) {return true;}
                    let species = if self.npcs[i].script.contains("HitmonleeBall") {
                        "HITMONLEE"
                    } else {
                        "HITMONCHAN"
                    };
                    if self.story_flags.iter().any(|f| f == "hitmon_dojo") {
                        self.notice = Some("You already chose your HITMON!".into());
                    } else if self.party.len() >= 6 {
                        self.notice = Some("Your team is full — no room for a HITMON!".into());
                    } else {
                        // `SaffronCity_Dojo_EventScript_…`'s `givemon
                        // VAR_TEMP_1, 25` (scripts.inc:59) — `CreateMon` again,
                        // so the L25 initial set (HITMONLEE: ROLLING KICK /
                        // JUMP KICK / BRICK BREAK / FOCUS ENERGY, not REVENGE /
                        // DOUBLE KICK / MEDITATE / ROLLING KICK).
                        let growth = self.pokedex.growth();
                        let moves = growth.initial_moveset_at_level(species, 25);
                        let mut hitmon =
                            firered_data::Mon::new(&self.pokedex, species, 25, &moves);
                        self.roll_gift_personality(&mut hitmon);
                        self.party.push(hitmon);
                        self.story_flags.push("hitmon_dojo".into());
                        self.dex_catch(species);
                        self.notice = Some(format!("Obtained {}!", species));
                    }
                    return true;
                }
                // Move tutors (Counter machine, museum Seismic Toss, etc.):
                // teach the move to the lead mon, once per mon.
                if let Some((_, mv)) = Self::TUTORS
                    .iter()
                    .find(|(frag, _)| self.npcs[i].script.contains(frag))
                {
                    if self.party.is_empty() {
                        self.notice = Some("You have no POKéMON!".into());
                        return true;
                    }
                    let lead = &mut self.party[0];
                    if lead.moves.iter().any(|(n, _)| n == mv) {
                        self.notice = Some(format!(
                            "The lead POKéMON already knows {}!",
                            crate::battle::move_label(&mv)
                        ));
                    } else {
                        let pp = self.pokedex.move_(mv).map(|m| m.pp).unwrap_or(10);
                        if lead.moves.len() >= 4 {
                            let old_name = lead.remove_move_slot(0).expect("full moveset").0;
                            if !lead.known_moves.iter().any(|k| k == &old_name) {
                                lead.known_moves.push(old_name);
                            }
                        }
                        lead.moves.push((mv.to_string(), pp));
                        self.notice =
                            Some(format!("The TUTOR taught your lead POKéMON {}!", mv));
                    }
                    return true;
                }
                // In-game trades: offer a party mon, receive the trade (once).
                if let Some((_, request, receive, held)) = Self::TRADES
                    .iter()
                    .find(|t| t.0 == self.npcs[i].script)
                    .copied()
                {
                    // The trader's own script is the authority when the executor
                    // can run it (M805): the ROM's flow asks with
                    // `MSGBOX_YESNO`, opens `EventScript_ChooseMonForInGameTrade`'s
                    // party page and runs `EventScript_DoInGameTrade`'s scene.
                    // The instant hand-written trade below is the corpus-missing
                    // fallback — it used to fire first, which traded the mon with
                    // no ask, no page and no scene (M802/M804).
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    let key = format!("trade_{}", request);
                    if self.story_flags.iter().any(|f| f == &key) {
                        self.notice =
                            Some(format!("You already traded for a {}!", receive));
                    } else if let Some(idx) = self.party.iter().position(|m| m.species == request)
                    {
                        let level = self.party[idx].level;
                        self.party.remove(idx);
                        // The hand-written fallback for a trader whose script
                        // is not in the corpus: same `CreateInGameTradePokemon`
                        // → `CreateMon` rule as the script path above
                        // (src/trade_scene.c:2464).
                        let growth = self.pokedex.growth();
                        let moves = growth.initial_moveset_at_level(receive, level);
                        let mut received = firered_data::Mon::new(
                            &self.pokedex,
                            receive,
                            level,
                            &moves,
                        );
                        // CreateMon with a random personality (the decomp
                        // trade builds are not personality-locked); the
                        // partner's OT word isn't modelled, so the player's
                        // id stands in for the shiny check.
                        self.roll_gift_personality(&mut received);
                        // Another trainer's OT: IsTradedMon true — its exp
                        // gains carry the ×1.5 traded boost.
                        received.traded = true;
                        self.party.push(received);
                        if held != "NONE" {
                            self.add_bag_item(held, 1);
                        }
                        self.story_flags.push(key);
                        self.dex_catch(receive);
                        self.notice = Some(format!(
                            "Traded! Received {} for your {}!",
                            receive, request
                        ));
                    } else {
                        self.notice = Some(format!(
                            "You don't have a {} to trade...",
                            request
                        ));
                    }
                    return true;
                }
                // Pewter City aide: hands over the RUNNING SHOES (FRLG
                // EventScript_AideGiveRunningShoes full text chain).
                if self.npcs[i].script == "PewterCity_EventScript_RunningShoesAide" {
                    // Talked to (the walking-up triggers are the map's own
                    // coord rows, below): the aide's script is
                    // `setvar VAR_TEMP_1, 0` + `call …AideGiveRunningShoes` —
                    // the ask, the `special` and the flag — and the executor
                    // runs it whole (M751). The hand-written scene stays as the
                    // fallback.
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    self.running_shoes_aide_scene(0);
                    return true;
                }
                // Fishing rod givers (one-time, FRLG): Guru gives the Old
                // Rod, his brothers the Good/Super rods. All three run from
                // the corpus now (M775): his own script asks "Do you like to
                // fish?" before handing the rod over, checks the bag has room
                // and sets `FLAG_GOT_OLD_ROD`; the brother's is the same shape
                // with `giveitem_msg` for the GOOD ROD. The hand-written
                // branches below stay as the fallback.
                if self.npcs[i].script == "VermilionCity_House1_EventScript_FishingGuru" {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if !self.story_flags.iter().any(|f| f == "rod_old") {
                        self.add_bag_item("OLD_ROD", 1);
                        self.story_flags.push("rod_old".into());
                        self.notice = Some("Obtained OLD ROD!".into());
                    } else if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return true;
                }
                if self.npcs[i].script == "FuchsiaCity_House2_EventScript_FishingGurusBrother" {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if !self.story_flags.iter().any(|f| f == "rod_good") {
                        self.add_bag_item("GOOD_ROD", 1);
                        self.story_flags.push("rod_good".into());
                        self.notice = Some("Obtained GOOD ROD!".into());
                    } else if let Some(text) = self.npcs[i].text.clone() {
                        self.dialogue = Some(Dialogue::new(&text));
                    }
                    return true;
                }
                if self.npcs[i].script == "Route12_FishingHouse_EventScript_FishingGuruBrother" {
                    // The corpus script drives him now (M774: the SUPER ROD
                    // gift, `GetMagikarpSizeRecordInfo`, `ChoosePartyMon`,
                    // `CompareMagikarpSize` and the NET BALL for a record);
                    // the hand-written branch below stays as the fallback.
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if !self.story_flags.iter().any(|f| f == "rod_super") {
                        if !self.give_item_or(
                            "SUPER_ROD",
                            1,
                            "Route12_FishingHouse_EventScript_NoRoomForSuperRod",
                        ) {
                            return true;
                        }
                        self.story_flags.push("rod_super".into());
                        self.notice = Some("Obtained SUPER ROD!".into());
                    } else if !self.party.iter().any(|m| m.species == "MAGIKARP") {
                        // `setvar VAR_0x8004, SPECIES_MAGIKARP` +
                        // `DoesPlayerPartyContainSpecies` → FALSE. The
                        // answer rides VAR_TEMP_1 (0), the same slot the
                        // comparison verdicts below use.
                        self.vars.set("VAR_TEMP_1", 0);
                        self.say_branch_line("Route12_FishingHouse_EventScript_NoMagikarpInParty");
                    } else {
                        // `special GetMagikarpSizeRecordInfo` + the greeting,
                        // then `special ChoosePartyMon`.
                        let message = format!(
                            "Oh? {P}?\\nWhy, if it isn't a MAGIKARP!\\pAllow me to see it, quick!",
                            P = self.player_name,
                        );
                        self.open_party_pick(crate::battle::PartyPick::SizeRecord(false), &message);
                    }
                    return true;
                }
                // Six Island Water Path's HERACROSS lover
                // (`SixIsland_WaterPath_House1/scripts.inc:3-31`): the same
                // measuring scene, with a NEST BALL for a new record.
                if self.npcs[i].script == "SixIsland_WaterPath_House1_EventScript_Beauty" {
                    // The corpus script drives her too (M774); the hand-written
                    // branch below stays as the fallback.
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if !self.party.iter().any(|m| m.species == "HERACROSS") {
                        self.vars.set("VAR_TEMP_1", 0);
                        self.say_branch_line("SixIsland_WaterPath_House1_EventScript_NoHeracrossInParty");
                    } else {
                        self.open_party_pick(
                            crate::battle::PartyPick::SizeRecord(true),
                            "Eeeeek!\\nThat's a HERACROSS!\\pPlease, please, may I measure how\\nbig it is?",
                        );
                    }
                    return true;
                }
                // Use the original clerk script, including checkitemspace,
                // fanfare, obtained/put-away messages and the one-time flag.
                if self.npcs[i].script == "Route1_EventScript_MartClerk" {
                    return self.start_object_script(&self.npcs[i].script.clone(), Some(i));
                }
                // The Pallet lab's three starter balls used to be rebuilt here;
                // they run the corpus now (M719) — `…_BulbasaurBall`'s
                // `showmonpic` + MSGBOX_YESNO, `ChoseStarter`'s `givemon` and
                // the nickname ask, `RivalPicksStarter`'s walk to *its* ball
                // (`removeobject VAR_TEMP_4`, data/maps/PalletTown_ProfessorOaksLab/
                // scripts.inc:1085-1180).
                // Two Island MOVE MANIAC (`TwoIsland_House_Event_Script_
                // MoveManiac` — the mushroom check, the YES/NO ask, the
                // party page and the relearnable list).
                if self.npcs[i].script == "TwoIsland_House_EventScript_MoveManiac" {
                    if self.party.is_empty() {
                        self.notice = Some("You have no POKéMON!".into());
                        return true;
                    }
                    self.move_maniac_interact();
                    return true;
                }
                // Fuchsia's MOVE DELETER: the corpus script drives him now
                // (M771) — the ask, the party page, the egg/one-move refusals,
                // `SelectMoveDeleterMove`'s summary and the confirmation
                // (FuchsiaCity_House3_EventScript_MoveDeleter). The
                // hand-written greeting stays as the corpus-missing fallback.
                if self.npcs[i].script == "FuchsiaCity_House3_EventScript_MoveDeleter" {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if self.party.is_empty() {
                        self.notice = Some("You have no POKéMON!".into());
                        return true;
                    }
                    self.move_deleter_interact();
                    return true;
                }
                // Lavender's NAME RATER: the corpus script drives him now
                // (M770) — the ask, the party page's `ChoosePartyMon`, the
                // trade/egg refusals (`IsMonOTIDNotPlayers` /
                // `IsMonOTNameNotPlayers`) and the naming screen
                // (`LavenderTown_House2_EventScript_NameRater`). The
                // hand-written greeting stays as the corpus-missing fallback.
                if self.npcs[i].script == "LavenderTown_House2_EventScript_NameRater" {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if self.party.is_empty() {
                        self.notice = Some("You have no POKéMON!".into());
                        return true;
                    }
                    self.name_rater_interact();
                    return true;
                }
                // Route 24 mystery trainer: NUGGET first, then the fight
                // (FRLG Route24_EventScript_Rocket: giveitem then battle). His
                // script runs the whole exchange now (M754) — the ask, the
                // `checkitemspace` refusal, `giveitem_msg`, the
                // `playbgm MUS_ENCOUNTER_ROCKET`, `trainerbattle_no_intro` and
                // the post-battle line in the same run; the hand-written pair
                // below stays for a corpus that does not carry it.
                if self.npcs[i].script == "Route24_EventScript_Rocket" {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if self.story_flags.iter().any(|f| f == "route24_nugget") {
                        // Post-battle line (`goto_if_eq VAR_MAP_SCENE_ROUTE24,
                        // 1, …_RocketPostBattle`, Route24/scripts.inc:7 and
                        // :20-22): the row in `story_text` carries the whole
                        // four-line pitch (the old inline copy dropped its
                        // last line).
                        if self.defeated_trainers.iter().any(|t| t == "TEAM_ROCKET_GRUNT_6") {
                            self.vars.set("VAR_MAP_SCENE_ROUTE24", 1);
                            self.say_branch_line("Route24_EventScript_RocketPostBattle");
                        } else if let Some(text) = self.npcs[i].text.clone() {
                            self.dialogue = Some(Dialogue::new(&text));
                        }
                    } else {
                        self.add_bag_item("NUGGET", 1);
                        self.story_flags.push("route24_nugget".into());
                        self.start_trainer_battle("TEAM_ROCKET_GRUNT_6");
                    }
                    return true;
                }
                // Trainer Tower (M579): the floor trainers, the receptionist
                // and the owner are all scripts of their own now — the floor
                // battle comes from the floor's approach row
                // (`TrainerTower_EventScript_SingleBattleTrigger`), the
                // receptionist only says her line, and the owner runs
                // `ttower_getownerstate` / `ttower_giveprize` /
                // `ttower_checkfinaltime` themselves. The compiled scripts run
                // through `start_object_script` below.
                // Day-Care man: deposit / pick up the boarded mon.
                // Day-Care man: the corpus script drives the Route 5 counter
                // now (M768) — the ask, the party page's own chooser, the cry,
                // the "grew by N levels" lines, the fee
                // (`data/scripts/day_care.inc`). Four Island's woman still has
                // her own gaps (`IsEnoughForCostInVar0x8005` now lands, but her
                // two-slot lines need `GetDaycareMonNicknames`), so the
                // hand-written routine stays as that fallback.
                if self.npcs[i].is_daycare_man {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    self.daycare_interact();
                    return true;
                }
                // Item-chain conversations: the WARDEN trades HM04 for the
                // GOLD TEETH, BILL trades the S.S. TICKET for freeing him.
                if self.npcs[i].script == "FuchsiaCity_WardensHouse_EventScript_Warden" {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    self.warden_interact();
                    return true;
                }
                if self.npcs[i].script == "Route25_SeaCottage_EventScript_Bill" {
                    // BILL's whole scene runs off his own script now (M754):
                    // the help request with its two replies, the four-way walk
                    // into the teleporter with the door animation and the SE,
                    // and the `BillGiveSSTicket` branch — which is where the
                    // S.S. TICKET and his thanks live. The hand-written pair
                    // below stays for a corpus that does not carry it.
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    self.bill_interact();
                    return true;
                }
                // Both Snorlax encounters own their flute/fanfare, wake-up
                // cry, original flags, on-resume removal and outcome text.
                if self.npcs[i].sprite_name == "snorlax" {
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    self.snorlax_interact();
                    return true;
                }
                // The Game Corner's coin counter (`…_EventScript_CoinsClerk`):
                // the money box and the coin case come up, then the clerk
                // offers 50 or 500 coins.
                if self.npcs[i].is_coin_clerk {
                    self.coin_counter = Some(CoinCounter::new());
                    self.dialogue = Some(Dialogue::new(
                        "Welcome to ROCKET GAME CORNER!\\pDo you need some game COINS?\\nWould you like to buy some?",
                    ));
                    return true;
                }
                // Mart clerk: open the shop (their own stock list first).
                // A clerk's own branch line comes before the counter
                // (`ViridianCity_Mart_EventScript_Clerk` stops selling once the
                // parcel scene has run and just says "Say hi to OAK" —
                // ViridianCity_Mart/scripts.inc:43-52).
                if self.npcs[i].is_clerk && self.say_branch_line(&self.npcs[i].script.clone()) {
                    return true;
                }
                if self.npcs[i].is_clerk && !self.events.mart.is_empty() {
                    let stock = self.npcs[i]
                        .mart_label
                        .as_ref()
                        .and_then(|l| self.events.marts.get(l))
                        .filter(|v| !v.is_empty())
                        .cloned()
                        .unwrap_or_else(|| self.events.mart.clone());
                    self.shop = Some(ShopMenu::new(stock, self.map.name(), self.shop_message_font()));
                    return true;
                }
                // Game Corner prize counters: each clerk runs his own list
                // (`…_EventScript_PrizeClerkMons` / `…TMs` / `…Items`), and all
                // three need the COIN CASE first.
                if self.map.name() == "CeladonCity_GameCorner_PrizeRoom" {
                    let kind = if self.npcs[i].script.contains("PrizeClerkMons") {
                        Some(PrizeKind::Mons)
                    } else if self.npcs[i].script.contains("PrizeClerkTMs") {
                        Some(PrizeKind::Tms)
                    } else if self.npcs[i].script.contains("PrizeClerkItems") {
                        Some(PrizeKind::Items)
                    } else {
                        None
                    };
                    if let Some(kind) = kind {
                        // `goto_if_unset FLAG_GOT_COIN_CASE, …_NeedCoinCase` —
                        // the port has no flag: holding the CASE is the same
                        // thing (nothing else consumes it).
                        if self.bag.count("COIN_CASE") == 0 {
                            self.dialogue = Some(Dialogue::new("A COIN CASE is required…"));
                            return true;
                        }
                        if let Some(prizes) = self.prizes.get(&self.map.name().to_string()) {
                            self.prize_menu = Some(PrizeMenu::new(kind, prizes));
                            self.dialogue = Some(Dialogue::new(
                                "We exchange your COINS for prizes.",
                            ));
                            return true;
                        }
                    }
                }
                // The Game Corner's gamblers (`CeladonCity_GameCorner/
                // scripts.inc`: Fisher 4-26, Scientist 45-67, Gentleman
                // 69-91): each hands over coins once, and only to a player
                // carrying the COIN CASE. The coin-cap check is skipped —
                // this port's coin box has no full state.
                if let Some((_, amount, flag)) = Self::GAMBLERS
                    .iter()
                    .find(|(s, ..)| *s == self.npcs[i].script)
                {
                    // `checkcoins VAR_TEMP_1`: a coin case with no room for
                    // the hand-out turns the gambler away
                    // (`goto_if_ge VAR_TEMP_1, (MAX_COINS + 1) - <amount>,
                    // …_*NoRoomForCoins`).
                    self.vars.set("VAR_TEMP_1", self.coins.min(MAX_COINS) as u16);
                    if self.story_flags.iter().any(|f| f == flag) {
                        self.say_branch_line(&self.npcs[i].script.clone());
                        return true;
                    }
                    if self.coins >= MAX_COINS + 1 - amount {
                        self.say_branch_line(&format!("{}NoRoomForCoins", self.npcs[i].script));
                        return true;
                    }
                    if self.bag.count("COIN_CASE") == 0 {
                        self.dialogue = Some(Dialogue::new("Oops!\nDon't have the COIN CASE!"));
                        return true;
                    }
                    self.coins += amount;
                    self.story_flags.push((*flag).to_string());
                    self.notice = Some(format!(
                        "{} received {amount} COINS\nfrom the man.",
                        self.player_name,
                    ));
                    let ask = self.npcs[i].text.clone().unwrap_or_default();
                    self.dialogue = Some(Dialogue::new(&format!(
                        "{ask}\\p{player} received {amount} COINS\nfrom the man.",
                        player = self.player_name,
                    )));
                    return true;
                }
                // Mr. Psychic (SaffronCity_MrPsychicsHouse/scripts.inc:4-19):
                // he hands over TM29 the moment he is first spoken to, and
                // explains it from then on (`FLAG_GOT_TM29_FROM_MR_PSYCHIC`).
                if self.npcs[i].script == "SaffronCity_MrPsychicsHouse_EventScript_MrPsychic" {
                    // His own script runs now (M778): the
                    // `FLAG_GOT_TM29_FROM_MR_PSYCHIC` gate, `checkitemspace`,
                    // `giveitem_msg` and the TM29 explanation.
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if self.story_flags.iter().any(|f| f == "got_tm29") {
                        self.say_branch_line("SaffronCity_MrPsychicsHouse_EventScript_MrPsychic");
                        return true;
                    }
                    if !self.give_item_or(
                        "TM29",
                        1,
                        "SaffronCity_MrPsychicsHouse_EventScript_NoRoomForTM29",
                    ) {
                        return true;
                    }
                    self.story_flags.push("got_tm29".into());
                    self.notice = Some(format!(
                        "{} received TM29\nfrom MR. PSYCHIC.",
                        self.player_name,
                    ));
                    self.dialogue = Some(Dialogue::with_names(
                        "…Wait! Don't say a word!\\pYou wanted this!\\p{PLAYER} received TM29\\nfrom MR. PSYCHIC.\\pYou already know, don't you?\\nTM29 is PSYCHIC.\\pIt's an attack that may also lower\\nthe target's special stats.",
                        &self.player_name,
                        &self.rival_name,
                    ));
                    return true;
                }
                // The rooftop's thirsty girl (`CeladonCity_DepartmentStore_
                // Roof/scripts.inc:3-19`): without a drink on hand she just
                // complains (`goto_if_eq VAR_TEMP_1, 0, …_IWantDrink`), with
                // one she asks for it.
                if self.npcs[i].script
                    == "CeladonCity_DepartmentStore_Roof_EventScript_ThirstyGirl"
                {
                    let mask = ThirstyGirl::drinks_mask(&self.bag);
                    self.vars.set("VAR_TEMP_1", mask);
                    if mask == 0 {
                        self.say_branch_line(
                            "CeladonCity_DepartmentStore_Roof_EventScript_ThirstyGirl",
                        );
                    } else {
                        self.pending_choice = Some(ChoiceAction::ThirstyGirlAsk);
                        self.dialogue = Some(Dialogue::with_choice(
                            "I'm thirsty!\\nI want something to drink!\\pGive her a drink?",
                            &["YES", "NO"],
                        ));
                    }
                    return true;
                }
                // The S.S. ANNE room 6 lady (`SSAnne_1F_Room6/scripts.inc:
                // 4-28`): YES puts the party up for a short rest
                // (`EventScript_OutOfCenterPartyHeal`), NO runs
                // `…_DeclineHeal`, whose `checkplayergender` picks the
                // "brother" line for this port's hero (the row in
                // `story_text`).
                if self.npcs[i].script == "SSAnne_1F_Room6_EventScript_Woman" {
                    self.pending_choice = Some(ChoiceAction::SsnRestAsk);
                    self.dialogue = Some(Dialogue::with_choice(
                        "You look tired. Would you like to\\ntake a short rest?",
                        &["YES", "NO"],
                    ));
                    return true;
                }
                // The Pewter Museum's greeter (`PewterCity/scripts.inc:
                // 63-100`): his own YES/NO, answered through the rows.
                if self.npcs[i].script == "PewterCity_EventScript_MuseumGuide" {
                    // His own script runs now (M778): the YES row
                    // (`CheckedOutMuseum`), the four-way `VAR_FACING` dispatch
                    // into `LeadToMuseum*` (guide + player `applymovement`,
                    // `waitmovement 0`) and the walk back inside with
                    // `MUS_FOLLOW_ME` → `fadedefaultbgm`, `removeobject` and
                    // `clearflag FLAG_HIDE_PEWTER_MUSEUM_GUIDE`. The
                    // hand-written choice below stays as the fallback.
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    // (the NO answer below runs the guide's lead walk, M560)
                    self.pending_choice = Some(ChoiceAction::MuseumGuide);
                    self.dialogue = Some(Dialogue::with_choice(
                        "Did you check out the MUSEUM?",
                        &["YES", "NO"],
                    ));
                    return true;
                }
                // The Pewter Museum's back room (`PewterCity_Museum_1F/
                // scripts.inc:139-157`): the scientist hands the OLD AMBER
                // over once, and the display object goes with it.
                if self.npcs[i].script == "PewterCity_Museum_1F_EventScript_OldAmberScientist" {
                    // The scientist's own script is the whole scene (M752):
                    // the ask, `checkitemspace` with its own no-room row,
                    // `setflag FLAG_GOT_OLD_AMBER`, `removeobject` of the
                    // display and `giveitem_msg`. The hand-written version
                    // below stays as the fallback.
                    if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                        return true;
                    }
                    if self.story_flags.iter().any(|f| f == "got_old_amber") {
                        self.say_branch_line(
                            "PewterCity_Museum_1F_EventScript_AlreadyGotOldAmber",
                        );
                        return true;
                    }
                    if !self.give_item_or(
                        "OLD_AMBER",
                        1,
                        "PewterCity_Museum_1F_EventScript_NoRoomForOldAmber",
                    ) {
                        return true;
                    }
                    self.story_flags.push("got_old_amber".into());
                    self.npcs
                        .retain(|n| n.script != "PewterCity_Museum_1F_EventScript_OldAmber");
                    self.notice = Some("Obtained the OLD AMBER!".into());
                    self.dialogue = Some(Dialogue::with_names(
                        "This is a find from MT. MOON…\\pIt's OLD AMBER!\nTake it, please!\\p{PLAYER} received the OLD AMBER\nfrom the man.",
                        &self.player_name,
                        &self.rival_name,
                    ));
                    return true;
                }
                // Route 12's Lass owns the whole gift script: the gender
                // branch, offer, space check, received-item fanfare and final
                // RETURN explanation. FLAG_GOT_TM27 is set only after that
                // explanation is acknowledged (original scripts.inc:12-28).
                if self.npcs[i].script == "Route12_NorthEntrance_2F_EventScript_Lass"
                    && self.start_object_script(&self.npcs[i].script.clone(),Some(i))
                {
                    return true;
                }
                // The original guard script reads the full National-Dex
                // magic/flag state and the native network-completion flag.
                if self.npcs[i].script == "IndigoPlateau_PokemonCenter_1F_EventScript_DoorGuard" {
                    self.start_object_script(&self.npcs[i].script.clone(), Some(i));
                    return true;
                }
                // The Saffron trainer fan club's eight members
                // (`SaffronCity_PokemonTrainerFanClub/scripts.inc:96-330`):
                // one flow, eight talkers.
                if let Some(member) = firered_data::fan_club::member_of(&self.npcs[i].script) {
                    self.fan_club_member(member);
                    return true;
                }
                // The Cerulean berry-powder man
                // (`CeruleanCity_House5/scripts.inc:3-29`): he lends the
                // POWDER JAR to a player carrying a BERRY POUCH, and every
                // later visit opens on the exchange counter's line. BERRY
                // POWDER itself only comes out of the DIRECT CORNER's Berry
                // Crusher (src/berry_crush.c), which is wireless play — out of
                // this port's reach, so the counter has nothing to trade.
                // A bare `MSGBOX_YESNO` NPC whose replies are branch lines:
                // ask the question (the asset's own first msgbox) and look the
                // reply up once the answer is in.
                // The ferry sailor's complete original script owns the
                // S.S. Anne/Tri Pass/Rainbow Pass/event-ticket branches. The
                // old story-text fallback only knew "The ship set sail" and
                // otherwise swallowed every legitimate postgame voyage.
                if self.npcs[i].script == "VermilionCity_EventScript_FerrySailor"
                    && self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                    return true;
                }
                if self.try_native_field_interaction(&self.npcs[i].script.clone(),Some(i)) {return true;}
                if firered_data::story_text::is_question(&self.npcs[i].script) {
                    let ask = self.npcs[i].text.clone().unwrap_or_default();
                    let script = self.npcs[i].script.clone();
                    self.pending_choice = Some(ChoiceAction::StoryQuestion(script));
                    self.dialogue = Some(Dialogue::with_choice(&ask, &["YES", "NO"]));
                    return true;
                }
                // The line this NPC says once the story has moved on: the
                // assets only carry each script's first `msgbox`, so the
                // branch rows live in `firered_data::story_text` (checked
                // against the decomp by scripts/verify_story_text.py). Last
                // stop before the plain first line, so a dedicated handler
                // always wins.
                if self.say_branch_line(&self.npcs[i].script.clone()) {
                    return true;
                }
                // M565: an object whose **whole** script the executor can run
                // gets the ROM's own statements — every page, its branches and
                // calls, its trainer battle. Nothing is half-run: a script with
                // any unsupported command keeps the hand-written line below.
                if self.start_object_script(&self.npcs[i].script.clone(), Some(i)) {
                    return true;
                }
                if let Some(text) = self.npcs[i].text.clone() {
                    self.dialogue =
                        Some(Dialogue::with_names(&text, &self.player_name, &self.rival_name));
                    return true;
                }
                if has_object_script {
                    return true;
                }
            }
            // Nurses work behind the counter: the tile straight ahead is the
            // counter itself, so look one tile deeper for a nurse.
            if let Some(i) = self
                .npcs
                .iter()
                .position(|n| n.is_nurse && n.tile() == (tx + dx * 2, ty + dy * 2))
            {
                self.npcs[i].facing = opposite(facing);
                self.vars.set(
                    "VAR_FACING",
                    match facing {
                        Direction::Down => 1,
                        Direction::Up => 2,
                        Direction::Left => 3,
                        Direction::Right => 4,
                    },
                );
                // The nurse's own script is runnable since M575, so it is the
                // authority: `multichoice` YES/NO -> `dofieldeffect
                // FLDEFF_POKECENTER_HEAL` -> `special HealPlayerParty` (which
                // heals and re-arms the whiteout point, heal_location.c's
                // SetHealLocation). The direct heal below is the fallback for
                // a center whose script is not in the runnable set.
                let script = self.npcs[i].script.clone();
                if self.start_object_script(&script, Some(i)) {
                    return true;
                }
                self.heal_party();
                self.last_heal = Some((self.map.name().to_string(), tx, ty));
                return true;
            }
            // The storage PC: `MetatileBehavior_IsPC` (src/metatile_behavior.c:
            // 408-412 → `GetInteractedMetatileScript`, field_control_avatar.c:
            // 517-518) hands back `EventScript_PC` for an **MB_PC** tile.  M884
            // scanned every tileset with the attribute format this port itself
            // decodes (4 bytes a metatile, behavior `a & 0x1FF`): only
            // `gTileset_Building`'s ids **98/99** carry it, and the layouts
            // that place them are the 1F Centers at (11,1) (`PokemonCenter_1F_
            // Layout`, all seventeen of them), the 2F Centers at (3,3), the
            // houses of `House5_Layout` (Celadon/Lavender/Saffron) and
            // Copycat's, plus the Cinnabar lab, the day-cares, SilphCo 11F,
            // Indigo Plateau's lobby and the two island corners — see
            // docs/regression-m884/mb_pc_scan.txt.  The old
            // `_PokemonCenter_1F && (12,7)` hard-code opened a terminal on a
            // tile the ROM answers nothing on (the Center's real terminal is
            // (11,1), reached from (11,2) facing up).
            if self.try_questionnaire_paper(fx, fy) { return true; }
            if self.map.behavior_at(fx, fy) == MB_PC {
                self.record_quest_log_field_trigger(0x01,Self::held_direction(input),false);
                if self.has_flag("FLAG_SYS_PC_STORAGE_DISABLED") {
                    // pc.inc checks this before any power-on animation,
                    // sound or menu. Run its entry so lockall, the original
                    // unavailable message and releaseall retain their order.
                    return self.start_script("EventScript_PC", None);
                }
                // `EventScript_PC` (data/scripts/pc.inc:1-12): `AnimatePcTurnOn`
                // lights the machine the player faces — `setvar VAR_0x8004, 0`
                // picks the plain PC metatile (src/field_specials.c:212-222) —
                // then `playse SE_PC_ON` and the boot line.  The *storage*
                // screen's own cue (SE_PC_LOGIN, `Task_ShowPokeStorage`,
                // pokemon_storage_system_tasks.c:615) follows when the player
                // picks "someone's PC", and the menu itself is M890's selector
                // (`CreatePCMenu`) before M889's five rows.
                //
                // The `setvar` is load-bearing: `PcTurnOnUpdateMetatileId`
                // reads the var, and the *bedroom* PC's script leaves 1 in it
                // (`PalletTown_PlayersHouse_2F/scripts.inc:38`), so without
                // this the field machine would take the player's-own-PC art.
                self.vars.set("VAR_0x8004", 0);
                self.start_pc_turn_on();
                self.sfx.play(firered_data::sfx::SE_PC_ON);
                // `msgbox Text_BootedUpPC` (data/scripts/pc.inc:10): the boot
                // line is the chain's first page — `Std_MsgboxDefault`, so it
                // waits for A — and `EventScript_PCMainMenu`'s selector comes
                // up when it is dismissed (M891).
                let mut pc = PcMenu::new(PcKind::Field);
                pc.msgs
                    .push(format!("{} booted up the PC.", self.player_name));
                pc.msg_after = PcAfter::Selector;
                self.pc_menu = Some(pc);
                return true;
            }
            // Fishing is a bag action, not a field one: the rods are used from
            // the KEY ITEMS page (`FieldUseFunc_Rod`) — A on the water itself
            // does nothing in FRLG (M766).
            // GetInteractedBackgroundEventScript refuses underfoot-only items;
            // their sole entry is the Itemfinder's dig callback.
            if let Some((flag,item,qty))=self.uncollected_hidden_item_at(fx,fy,false) {
                let name=item.trim_start_matches("ITEM_");
                let item_id=self.items.iter().position(|i|i.name==name);
                if let (Some(flag),Some(item))=(self.flags.num(&flag),item_id) {
                    self.vars.set("VAR_0x8004",flag);
                    self.vars.set("VAR_0x8005",item as u16);
                    self.vars.set("VAR_0x8006",qty as u16);
                    return self.start_script("EventScript_HiddenItemScript",None);
                }
            }
            // Vermilion Gym trash cans (FRLG EventScript_TrashCan1-15): two
            // cans hide the electric locks — and each can's own script is the
            // whole puzzle now (M760): the shared `…_TrashCan` reads
            // `VAR_TEMP_0/1` (the pair this visit's OnTransition rolled) and
            // `FLAG_TEMP_1` (the first lock found), moves the wall with
            // `setmetatile` (`…_SetOneBeamOff` / `…_SetBeamsOff` /
            // `…_SetBeamsOn`) and re-rolls with `special SetVermilionTrashCans`
            // on a wrong can. The hand-written branch that used to live here was
            // a second copy of exactly those scripts.
            if let Some(sign) = self.events.bg_at(fx, fy) {
                if sign.script.starts_with("VermilionCity_Gym_EventScript_TrashCan")
                    && self.start_script(&sign.script.clone(), None)
                {
                    return true;
                }
            }
            // Player's house TV (FRLG EventScript_TV): facing north reads the
            // movie; any other side gets the wrong-side line.
            if let Some(sign) = self.events.bg_at(fx, fy) {
                if sign.script == "PalletTown_PlayersHouse_1F_EventScript_TV" {
                    if facing == Direction::Up {
                        self.dialogue = Some(Dialogue::new(
                            "There's a movie on TV.\\nFour boys are walking on railroad\\ltracks.\\p…I better go, too.",
                        ));
                    } else {
                        self.dialogue = Some(Dialogue::new("Oops, wrong side..."));
                    }
                    return true;
                }
            }
            // BILL's PC (Route25_SeaCottage_EventScript_Computer): the Cell
            // Separation System frees the POKéMON-shaped BILL. The row is a
            // compiled script of its own since M757 — the camera object, the
            // teleporter task and Bill's walk-out are all in it; the
            // hand-written scene stays for a corpus that does not carry it.
            if let Some(sign) = self.events.bg_at(fx, fy) {
                if sign.script == "Route25_SeaCottage_EventScript_Computer" {
                    if self.start_script("Route25_SeaCottage_EventScript_Computer", None) {
                        return true;
                    }
                    self.bill_pc_interact();
                    return true;
                }
            }
            // Game Corner slot machines (`…_EventScript_SlotMachine`) are
            // signs with scripts of their own since M580: "A slot machine!
            // Want to play?", then `specialvar VAR_RESULT,
            // GetRandomSlotMachineId` + `playslotmachine VAR_RESULT`
            // (data/maps/CeladonCity_GameCorner/scripts.inc:243-261). They run
            // through the generic branch below; the hand-written prompt that
            // used to sit here is gone, so there is only one path.
            // Route signs / trainer tips (bg events): read the text.
            let sign = self
                .events
                .bg_at(fx, fy)
                .map(|s| (s.script.clone(), s.text.clone()));
            if let Some((script, text)) = sign {
                if !matches!(script.as_str(),""|"0"|"0x0"|"NULL") {
                    self.record_quest_log_field_trigger(0x01,Self::held_direction(input),false);
                }
                if (self.studio_scene_draft.as_ref().is_some_and(|d|d.branches.contains_key(&script))
                    || firered_data::object_scripts::is_authored(&script))
                    && self.start_authored_event_script(&script) { return true; }
                if script == "Johto_Berry" {
                    let picked="johto_route29_berry";
                    let message=if self.picked_items.iter().any(|s|s==picked) {
                        "The tree has no more BERRIES today."
                    } else if self.add_bag_item("ORAN_BERRY",1) {
                        self.picked_items.push(picked.into());
                        "Picked an ORAN BERRY!"
                    } else { "The BAG is full." };
                    self.dialogue=Some(Dialogue::new(message));
                    return true;
                }
                // FAME CHECKER grants on signs too (PewterCity gym sign →
                // BROCK page 0, famechecker script calls in the decomp).
                for (key, page) in firered_data::fame_checker::FameChecker::grants_for(&script)
                {
                    if let Some(person) = firered_data::fame_checker::PEOPLE.iter().position(|p| p.0 == key) {
                        self.grant_fame_flavor(person, page as u16);
                    }
                }
                // The two record charts (`Route12_FishingHouse/scripts.inc:
                // 90-100` and `SixIsland_WaterPath_House1/scripts.inc:64-76`):
                // blank until the keeper has written a record, then the
                // biggest one, printed through the same size formula.
                if script == "Route12_FishingHouse_EventScript_MagikarpRecordSign"
                    || script == "SixIsland_WaterPath_House1_EventScript_SizeRecord"
                {
                    let hera = script.contains("Heracross") || script.contains("SizeRecord");
                    let keeper = if hera {
                        firered_data::size_record::HERACROSS_KEEPER
                    } else {
                        firered_data::size_record::MAGIKARP_KEEPER
                    };
                    let flag = if hera {
                        "got_nest_ball_from_water_path_house_1"
                    } else {
                        "got_record_setting_magikarp"
                    };
                    let set = self.story_flags.iter().any(|f| f == flag);
                    let key = match (hera, set) {
                        (false, false) => "Route12_FishingHouse_EventScript_MagikarpRecordSign",
                        (false, true) => {
                            "Route12_FishingHouse_EventScript_MagikarpRecordSignRecordSet"
                        }
                        (true, false) => "SixIsland_WaterPath_House1_EventScript_SizeRecord",
                        (true, true) => {
                            "SixIsland_WaterPath_House1_EventScript_SizeRecordNonEmpty"
                        }
                    };
                    let record = firered_data::size_record::record_size_text(
                        keeper,
                        self.vars.get(keeper.record_var),
                    );
                    self.say_branch_line_buffers(key, &[("STR_VAR_3", &record)]);
                    return true;
                }
                // Sign scripts own their branches and message windows. Gym
                // statues use their original badge check, lockall/releaseall
                // and player/rival text; vending machines own their price
                // checks, receipt acknowledgement and repeated drink menu.
                if self.try_native_field_interaction(&script,None) {return true;}
                if firered_data::object_scripts::is_trigger_runnable(&script)
                    && self.start_script(&script,None) {return true;}
                if self.say_branch_line(&script) {
                    return true;
                }
                // M565: an object whose **whole** script the executor can run
                // gets the ROM's own statements — multi-page lines, branches,
                // calls, trainer battles. Nothing here is half-run: a script
                // with any unsupported command keeps the hand-written line.
                // M580: signs read the same way, and their labels live in
                // the coord/bg trigger table, so `start_script` looks in both.
                if self.start_script(&script, None) {
                    return true;
                }
                if let Some(text) = text {
                    self.dialogue =
                        Some(Dialogue::with_names(&text, &self.player_name, &self.rival_name));
                    return true;
                }
            }
            // `GetInteractedMetatileScript` (src/field_control_avatar.c:515):
            // last in the dispatcher's order, the map's own *furniture* — the
            // bookshelf, the kitchen counter, the mart's shelves, the two
            // boards whose metatiles are the sign itself. Only the two boards
            // (and the Indigo pair) set the signpost flag, so the others print
            // in the blue dialogue box.
            if let Some(script) = self.metatile_sign_script() {
                if self.start_object_script(script, None) {
                    self.vars.set("VAR_FACING", u16::from(Self::saved_direction(facing)) + 1);
                    self.msg_signpost = true;
                    self.record_quest_log_field_trigger(0x01, Self::held_direction(input), true);
                    return true;
                }
            }
            if let Some(flavor) = firered_data::metatile_texts::for_behavior(
                self.map.behavior_at(fx, fy),
                facing == Direction::Up,
            ) {
                if let Some(text) = firered_data::text_lines::line(flavor.text) {
                    self.record_quest_log_field_trigger(0x01,Self::held_direction(input),false);
                    self.msg_signpost = flavor.signpost;
                    self.dialogue =
                        Some(Dialogue::with_names(&text, &self.player_name, &self.rival_name));
                    return true;
                }
            }
            // GetInteractedWaterScript: currents win even without a badge;
            // ordinary Surf requires the fifth badge and a shore elevation step.
            let (wx,wy)=self.facing_tile();
            let water=self.map.behavior_at(wx,wy);
            if self.party_has_mon_with_surf() {
                if water==firered_data::battle_bg::behavior::FAST_WATER {
                    if self.start_script("EventScript_CurrentTooFast",None) {return true;}
                } else if self.has_flag("FLAG_BADGE05_GET") && self.facing_surfable_fishable_water() {
                    if self.start_script("EventScript_UseSurf",None) {return true;}
                }
            }
            if water==MB_WATERFALL {
                let label=if self.has_flag("FLAG_BADGE07_GET") && self.surfing_north() {
                    "EventScript_Waterfall"
                } else {"EventScript_CantUseWaterfall"};
                if self.start_script(label,None) {return true;}
            }
        }
        false
    }

}
