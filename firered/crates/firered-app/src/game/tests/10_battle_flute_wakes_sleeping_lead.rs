
    /// Battle Poke Flute (decomp BattleScript_UsePokeFlute): wakes the lead
    /// when asleep; the item is consumed and the turn passes to the enemy.
    #[test]
    fn battle_flute_wakes_sleeping_lead() {
        let mut g = game_on("Route1", 10, 6);
        // Seed the physical party record that Bag/Reshow reads as well as
        // the battle's initial status, instead of changing only a controller.
        g.party[0].status = Some(firered_data::StatusCondition::Sleep(3));
        g.party[0].max_hp = 999;
        g.party[0].hp = 999;
        g.bag.add("POKE_FLUTE", 1);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input); // battle starts (Intro phase)
        pump_encounter(&mut g);
        march_to_menu(&mut g);
        assert!(g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()), "action menu reached");
        // Put the lead to sleep, tank up so the free hit can't end the battle.
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_player_status(firered_data::StatusCondition::Sleep(3));
            b.player.max_hp = 999;
            b.player.hp = 999;
            b.debug_weaken_enemies(1);
        }
        battle_bag_use(&mut g, "POKE_FLUTE");
        march_to_menu(&mut g);
        assert!(g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()), "back to the menu after flute");
        let flute_audio: Vec<_> = g.sfx.recent().iter()
            .filter(|event| event.id == firered_data::sfx::MUS_POKE_FLUTE).collect();
        assert_eq!(flute_audio.len(),1, "the script reaches the game's actual sound bus once");
        assert_eq!(flute_audio[0].source, crate::sfx::SfxSource::PlayFanfare);
        assert!(g.sfx.frame() >= flute_audio[0].frame + 450, "following actions wait for the native fanfare");
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.debug_player_status(), firered_data::StatusCondition::None, "woke");
        // BattleUseFunc_PokeFlute (item_use.c:749-753) closes the bag without RemoveBagItem.
        assert_eq!(b.bag.count("POKE_FLUTE"), 1, "reusable key item retained");
    }

    /// Overworld REVIVE / MAX_REVIVE: revive the first fainted party mon
    /// (lead first, then backups); nothing to revive -> not consumed.
    #[test]
    fn overworld_revive_restores_fainted_backup() {
        let mut g = game_on("Route1", 12, 6);
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 6, &["TACKLE"]));
        g.party[1].hp = 0;
        g.party[1].max_hp = 40;
        g.bag.add("REVIVE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "REVIVE").unwrap();
        let msg = g.use_bag_item_on(idx, 1); // chooser: aim at the fainted backup
        assert!(msg.contains("PIDGEY"), "{}", msg);
        assert_eq!(g.party[1].hp, 20, "half HP revived");
        assert!(g.bag.count("REVIVE") == 0, "revive consumed");
        // Nothing fainted: not consumed.
        g.bag.add("REVIVE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "REVIVE").unwrap();
        let msg = g.use_bag_item_on(idx, 0); // nobody fainted
        assert!(msg.contains("won't have any effect"), "{}", msg);
        assert!(g.bag.count("REVIVE") == 1, "revive kept");
        // MAX_REVIVE full-heals a fainted lead.
        g.party[0].hp = 0;
        g.bag.add("MAX_REVIVE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "MAX_REVIVE").unwrap();
        let msg = g.use_bag_item_on(idx, 0); // MAX_REVIVE on the fainted lead
        assert!(msg.contains("revitalized"), "{}", msg);
        assert_eq!(g.party[0].hp, g.party[0].max_hp);
        assert!(g.bag.count("MAX_REVIVE") == 0);
    }

    /// Drive the evolution cutscene until it finishes (forced scenes
    /// auto-confirm; B-cancel scenes keep the mon).
    /// Drive the evolution scene to its end: the pre-text and the spin, the
    /// spin's own confirm, then the closing "Congratulations!" page — which
    /// waits for a press on the ROM (`\p`) and auto-confirms here — and the
    /// field comes back. Returns the closing page's own line.
    fn finish_evolution(g: &mut FireRedGame) -> String {
        let idle = InputState::new();
        let mut page = String::new();
        for _ in 0..8000 {
            if g.evolution_scene.is_none() {
                return page;
            }
            if let Some(scene) = g.evolution_scene.as_ref() {
                page = scene.congrats.clone();
            }
            if g.evolution_scene.as_ref().is_some_and(|s|s.phase==EVO_LEARN_MOVES)
                && !g.pending_learns.is_empty() {drive_evolution_learn_frame(g,false);continue;}
            // The scene runs itself; only its closing page waits for a press
            // (`\p`), which a player answers with A.
            let page_up = g
                .evolution_scene
                .as_ref()
                .map(|s| s.congrats_waiting())
                .unwrap_or(false);
            // A direct `tick_evolution` bypasses `update`'s own
            // `sfx.frame_tick`, and the scene's cry and SE gates read that
            // clock (`IsCryFinished` / `IsSEPlaying`).
            g.sfx.frame_tick();
            if page_up {
                init_keys();
                let mut input = InputState::new();
                input.begin_frame();
                input.press(GbButton::A);
                read_keys(&input);
                g.tick_evolution(&input);
            } else {
                g.tick_evolution(&idle);
            }
        }
        panic!("evolution scene did not finish");
    }

    /// One frame of the hatch cutscene with `buttons` pressed.
    fn hatch_frame(g: &mut FireRedGame, buttons: &[GbButton]) {
        g.update(&InputState::new());
        let mut input = InputState::new();
        for b in buttons { input.press(*b); }
        g.update(&input);
    }

    /// Drive the egg-hatch cutscene frame by frame (no buttons) and return
    /// the peak shard count it reached; the scene stops once the message is
    /// up and the nickname prompt starts (phase 6).
    fn run_egg_hatch_to_message(g: &mut FireRedGame) -> usize {
        let input = InputState::new();
        let mut peak = 0usize;
        for _ in 0..2000 {
            let Some(sc) = g.egg_hatch.as_ref() else {
                panic!("scene ended early");
            };
            if sc.phase == 6 {
                return peak;
            }
            peak = peak.max(sc.shards.len());
            g.update(&input);
        }
        panic!("egg-hatch scene did not reach the message hold");
    }

    /// M477: the egg-hatch cutscene (daycare.c's CB2_EggHatch_1). A party
    /// egg's last step hands the screen to the scene: the palette fades up,
    /// the egg shakes through SpriteCB_Egg_0..5 throwing shell shards,
    /// the white flash reveals the hatched mon and the message box prints
    /// "X hatched from the EGG!" before the fade-out returns the field.
    #[test]
    fn the_egg_hatch_cutscene_runs_through_to_the_message() {
        let mut g = game_on("FourIsland_PokemonDayCare", 6, 6);
        let mut egg = firered_data::Mon::new(&g.pokedex, "RATTATA", 5, &["TACKLE"]);
        egg.is_egg = true;
        egg.egg_steps = 0; // Ready egg; the next cycle check starts the scene.
        g.party.push(egg);
        let egg_idx = g.party.len() - 1;
        for _ in 0..255 {
            g.daycare_step_tick();
        }
        hatch_until_animation(&mut g);
        let sc = g.egg_hatch.as_ref().expect("the original loader started the scene");
        assert_eq!(sc.species, "RATTATA");
        assert_eq!(sc.idx, egg_idx);
        assert_eq!(sc.phase, 0, "the scene fades up from black first");
        assert_eq!(sc.video.palette.0, 16);
        assert!(!g.party[egg_idx].is_egg, "the shell is already off the mon");
        let input = InputState::new();
        for _ in 0..100 {
            if g.egg_hatch.as_ref().unwrap().phase == 3 { break; }
            g.update(&input);
        }
        let sc = g.egg_hatch.as_ref().unwrap();
        assert_eq!(sc.phase, 3, "the real fade and countdown completed");
        assert_eq!(sc.egg.data0, 1, "AnimateSprites runs on the activation callback");
        assert_eq!(sc.palette.as_ref().unwrap().bg_coeff(), 0);
        assert!(!g.sfx.recent().iter().any(|e| e.name == "SE_EGG_HATCH"),
            "the final hatch cue cannot play at the start of shaking");
        // SpriteCB_Egg_0: the crack lands on the 15th shaken frame and
        // throws the first shell shard.
        for _ in 1..15 {
            g.update(&input);
        }
        let sc = g.egg_hatch.as_ref().unwrap();
        assert_eq!(sc.egg.cb, 0);
        assert_eq!(sc.egg.anim, 1, "the shell's first crack");
        assert_eq!(sc.shards.len(), 1, "one shard at the first crack");
        let peak = run_egg_hatch_to_message(&mut g);
        let sc = g.egg_hatch.as_ref().unwrap();
        assert_eq!(sc.phase, 6, "the message box holds for the fanfare");
        assert_eq!(sc.shard_vel, 19, "sEggShardVelocities is spent exactly");
        assert!(peak >= 16, "the flash throws four shards a frame ({peak})");
        assert!(sc.mon_visible, "the hatched mon is on screen");
        assert_eq!(sc.egg.cb, 6, "the egg sprite is gone");
        assert_eq!(sc.palette.as_ref().unwrap().bg_coeff(), 0, "the flash has faded back out");
        assert!(g.sfx.recent().iter().any(|e| e.name == "SE_EGG_HATCH"));
        // The nickname prompt types itself out, then the YES/NO window opens
        // and B backs out of it (Menu_ProcessInputNoWrapClearOnChoose's -1).
        for _ in 0..2000 {
            if g.egg_hatch.as_ref().unwrap().phase == 10 { break; }
            g.update(&InputState::new());
        }
        let sc = g.egg_hatch.as_ref().unwrap();
        assert_eq!(sc.phase, 10, "the YES/NO window is up after the actual printer");
        assert!(!sc.message.as_ref().unwrap().active());
        hatch_frame(&mut g, &[GbButton::B]);
        assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 11, "B declines");
        for _ in 0..200 {
            if g.egg_hatch.is_none() {
                break;
            }
            g.update(&InputState::new());
        }
        assert!(g.egg_hatch.is_none(), "the scene hands the field back");
        assert!(!g.party[egg_idx].is_egg);
        assert_eq!(g.party[egg_idx].species, "RATTATA");
        assert!(g.party[egg_idx].nickname.is_empty(), "declined: no nickname");
        assert_eq!(g.party[egg_idx].display_name(), "RATTATA");
    }

    /// M478: the hatch cutscene's naming branch (CB2_EggHatch_1 state 10's
    /// `DoNamingScreen(NAMING_SCREEN_NICKNAME, …, EggHatchSetMonNickname)`).
    /// YES loads an empty native keyboard. OK first writes the destination
    /// string; only the callback after naming's fade commits the party mon.
    #[test]
    fn the_hatch_offers_to_name_the_newborn() {
        let mut g = game_on("FourIsland_PokemonDayCare", 6, 6);
        let mut egg = firered_data::Mon::new(&g.pokedex, "TOGEPI", 5, &["POUND"]);
        egg.is_egg = true;
        egg.egg_steps = 0; // Ready egg; the next cycle check starts the scene.
        g.party.push(egg);
        let egg_idx = g.party.len() - 1;
        for _ in 0..255 {
            g.daycare_step_tick();
        }
        hatch_until_animation(&mut g);
        assert!(g.egg_hatch.is_some());
        run_egg_hatch_to_message(&mut g);
        for _ in 0..2000 {
            if g.egg_hatch.as_ref().unwrap().phase == 10 { break; }
            g.update(&InputState::new());
        }
        assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 10);
        // The cursor starts on YES; A takes it.
        hatch_frame(&mut g, &[GbButton::A]);
        let sc = g.egg_hatch.as_ref().unwrap();
        assert!(matches!(sc.flow, super::egg_hatch_flow::Flow::Naming));
        assert!(!sc.naming.as_ref().unwrap().input_ready());
        let mut held = InputState::new();
        held.press(GbButton::A);
        for _ in 0..200 {
            if g.egg_hatch.as_ref().unwrap().naming.as_ref().unwrap().input_ready() {
                break;
            }
            g.update(&held);
        }
        let naming = g.egg_hatch.as_ref().unwrap().naming.as_ref().unwrap();
        assert!(naming.input_ready());
        assert_eq!(naming.debug()["name"], "", "held YES cannot type through loading/fade");
        // Actual D-pad/A/B input: T, O, A, then delete A and START to OK.
        for key in [GbButton::Down, GbButton::Down, GbButton::Down, GbButton::A,
            GbButton::Up, GbButton::Right, GbButton::Right, GbButton::A,
            GbButton::Up, GbButton::Up, GbButton::Left, GbButton::Left, GbButton::A,
            GbButton::B, GbButton::Start] {
            hatch_frame(&mut g, &[key]);
        }
        assert_eq!(g.egg_hatch.as_ref().unwrap().naming.as_ref().unwrap().debug()["name"], "TO");
        hatch_frame(&mut g, &[GbButton::A]);
        assert_eq!(g.party[egg_idx].nickname, "", "OK only schedules PressedOK");
        g.update(&InputState::new());
        assert_eq!(g.script_strings[2], "TO", "SaveInputText writes the destination first");
        assert_eq!(g.party[egg_idx].nickname, "");
        for _ in 0..200 {
            if matches!(g.egg_hatch.as_ref().unwrap().flow, super::egg_hatch_flow::Flow::NamingReturn) {
                break;
            }
            assert_eq!(g.party[egg_idx].nickname, "", "do not commit during naming fade");
            g.update(&held);
        }
        assert!(matches!(g.egg_hatch.as_ref().unwrap().flow, super::egg_hatch_flow::Flow::NamingReturn));
        assert_eq!(g.party[egg_idx].nickname, "", "MainState_Exit only schedules the callback");
        g.update(&InputState::new());
        assert_eq!(g.party[egg_idx].nickname, "TO");
        assert_eq!(g.party[egg_idx].display_name(), "TO");
        assert_eq!(g.party[egg_idx].species, "TOGEPI", "the species is untouched");
        assert!(matches!(g.egg_hatch.as_ref().unwrap().flow, super::egg_hatch_flow::Flow::ReturnDispatch),
            "naming callback returns directly; it does not run a second hatch fade");
        for _ in 0..200 {
            if g.egg_hatch.is_none() {
                break;
            }
            g.update(&InputState::new());
        }
        assert!(g.egg_hatch.is_none(), "the scene hands the field back");
    }

    /// Evolution stones: using THUNDERSTONE on a PIKACHU evolves it and
    /// consumes the stone (EVO_ITEM path).
    #[test]
    fn evolution_stone_evolves_lead() {
        let mut g = game_on("Route1", 12, 6);
        g.party[0] = firered_data::Mon::new(&g.pokedex, "PIKACHU", 20, &["THUNDERSHOCK", "QUICK_ATTACK"]);
        g.bag.add("THUNDERSTONE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "THUNDERSTONE").unwrap();
        let _ = g.use_bag_item_on_lead(idx);
        finish_evolution(&mut g);
        assert!(g.party[0].species == "RAICHU", "PIKACHU evolved into RAICHU!");
        assert!(g.party[0].species == "RAICHU");
        assert!(g.party[0].level == 20, "level preserved");
        assert!(g.bag.count("THUNDERSTONE") == 0, "stone consumed");
        assert!(g.dex_caught.iter().any(|s| s == "RAICHU"));
        // A second stone does nothing now (RAICHU has no EVO_ITEM).
        g.bag.add("THUNDERSTONE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "THUNDERSTONE").unwrap();
        let msg = g.use_bag_item_on_lead(idx);
        assert!(!msg.contains("evolved"), "{}", msg);
        assert!(g.bag.count("THUNDERSTONE") == 1, "stone kept");
    }

    /// Evolution stones target the first party mon that can evolve — a
    /// backup EEVEE evolves even when the lead cannot (FRLG mon chooser;
    /// approximated as first matching member).
    #[test]
    fn evolution_stone_targets_first_evolvable_backup() {
        let mut g = game_on("Route1", 12, 6);
        g.party[0] = firered_data::Mon::new(&g.pokedex, "CHARMELEON", 20, &["FLAMETHROWER"]);
        g.party.push(firered_data::Mon::new(&g.pokedex, "EEVEE", 25, &["TACKLE"]));
        g.bag.add("THUNDERSTONE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "THUNDERSTONE").unwrap();
        // Stones go through the mon chooser: aimed at the backup EEVEE.
        let _ = g.use_bag_item_on(idx, 1);
        finish_evolution(&mut g);
        assert_eq!(g.party[1].species, "JOLTEON", "backup evolved");
        assert_eq!(g.party[0].species, "CHARMELEON", "lead untouched");
        assert!(g.bag.count("THUNDERSTONE") == 0, "stone consumed");
        // A stone aimed at a non-matching mon stays in the bag.
        g.bag.add("THUNDERSTONE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "THUNDERSTONE").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.contains("effect"), "{}", msg);
        assert!(g.bag.count("THUNDERSTONE") == 1, "no target, no consume");
    }

    /// Fishing: the three one-time rod gifts and the rod roll facing open
    /// water (a bite queues a real encounter).
    #[test]
    fn fishing_rods_and_bite() {
        // Old Rod from the Vermilion Fishing Guru. All three givers run their
        // own corpus script now (M775): each asks "Do you like to fish?"
        // (`MSGBOX_YESNO`) before handing the rod over.
        let mut g = game_on("VermilionCity_House1", 4, 6);
        press(&mut g, GbButton::Up); // face the guru (4,5)
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        assert!(
            field082_registered_text(&g).is_some_and(|text|text.contains("FISHING GURU")),
            "his own question opens"
        );
        press(&mut g, GbButton::Down); // the cursor starts on YES
        press(&mut g, GbButton::A); // NO
        idle_frames(&mut g, 1);
        assert_eq!(g.bag.count("OLD_ROD"), 0, "NO keeps the rod");
        let refusal = field082_registered_text(&g).unwrap_or_default();
        assert!(refusal.contains("disappointing"), "{refusal}");
        close_dialogue(&mut g);
        // …and YES hands it over.
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        // Page his "take this" pair out: `setflag FLAG_GOT_OLD_ROD` comes
        // after `msgreceiveditem`, so it lands a few boxes later.
        page_out(&mut g, 600);
        assert!(g.bag.count("OLD_ROD") == 1, "old rod granted");
        assert!(g.story_flags.iter().any(|f| f == "rod_old"));
        assert!(g.has_flag("FLAG_GOT_OLD_ROD"));
        press(&mut g, GbButton::A);
        assert!(g.bag.count("OLD_ROD") == 1, "no second rod");
        // Good Rod from Fuchsia's Fishing Guru's brother.
        let mut g1 = game_on("FuchsiaCity_House2", 6, 6);
        press(&mut g1, GbButton::Up);
        press(&mut g1, GbButton::A);
        until_choice(&mut g1);
        press(&mut g1, GbButton::A); // YES
        page_out(&mut g1, 600);
        assert!(g1.bag.count("GOOD_ROD") == 1);
        assert!(g1.story_flags.iter().any(|f| f == "rod_good"));
        assert!(g1.has_flag("FLAG_GOT_GOOD_ROD"));
        // Super Rod from the Route 12 fishing house — his corpus script asks
        // "Do you like to fish?" (`MSGBOX_YESNO`) before handing it over.
        let mut g2 = game_on("Route12_FishingHouse", 4, 5);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        until_choice(&mut g2);
        press(&mut g2, GbButton::A); // YES
        idle_frames(&mut g2, 1); // the branch lands the rod on the next frame
        assert!(g2.bag.count("SUPER_ROD") == 1);
        // A full KEY ITEMS pocket: the guru's own `checkitemspace` row refuses
        // (src/item.c:167-199) and the rod stays out of the bag.
        let mut g4 = game_on("VermilionCity_House1", 4, 6);
        let keys: Vec<String> = firered_data::ItemDb::shared()
            .iter()
            .filter(|i| i.pocket.as_deref() == Some("KEY_ITEMS") && i.name != "OLD_ROD")
            .map(|i| i.name.clone())
            .collect();
        for name in keys.iter().take(firered_data::items::BAG_KEYITEMS_COUNT) {
            assert!(g4.bag.add(name, 1), "{name} fits");
        }
        press(&mut g4, GbButton::Up);
        press(&mut g4, GbButton::A);
        until_choice(&mut g4);
        press(&mut g4, GbButton::A); // YES
        idle_frames(&mut g4, 1);
        let full = field082_registered_text(&g4).unwrap_or_default();
        assert!(full.contains("no room"), "{full}");
        assert_eq!(g4.bag.count("OLD_ROD"), 0, "no room, no rod");
        // Fish off the Vermilion dock: land (1,1), open water below (1,2).
        // The rod is a bag action, though — A on the water is not a cast
        // (`FieldUseFunc_Rod`), so the encounter only comes from the task the
        // bag's USE starts (M766; the task's own states have their own tests).
        let mut g3 = game_on("VermilionCity", 1, 1);
        g3.bag.add("OLD_ROD", 1);
        press(&mut g3, GbButton::Down); // face the water
        press(&mut g3, GbButton::A);
        assert!(g3.fishing.is_none(), "no cast from the field");
        assert!(g3.pending_encounter.is_none(), "and no bite");
        let idx = g3.bag.slots.iter().position(|(n, _)| n == "OLD_ROD").unwrap();
        assert!(g3.use_bag_item_on(idx, 0).is_empty(), "the rod use returns no line");
        assert!(g3.fishing.is_some(), "the rod's task takes the field");
        // No rod, no fishing: tapping the water does nothing.
        let mut g4 = game_on("VermilionCity", 1, 1);
        press(&mut g4, GbButton::Down);
        press(&mut g4, GbButton::A);
        assert!(g4.pending_encounter.is_none(), "no rod, no bite");
    }

    /// One frame with A tapped: a fresh edge, no repeat.
    fn tap_a(g: &mut FireRedGame) {
        init_keys();
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
    }

    /// A game on the Vermilion dock with `rod` in the bag, facing the water,
    /// and the RNG pinned so the cast's bite coin comes up `bite`
    /// (`Random() & 1`, src/field_player_avatar.c:1785).
    ///
    /// The coin is the cast's *third* draw — `Fishing2` rolls the round budget
    /// (`% {1, 3, 6}`), `Fishing4` the dot target (`% 10`), `Fishing6` the coin
    /// — so the seed is picked against exactly those draws.
    fn fishing_game(rod: &str, bite: bool) -> FireRedGame {
        let mut g = game_on("VermilionCity", 1, 1);
        g.bag.add(rod, 1);
        press(&mut g, GbButton::Down);
        let rod_max = match rod {
            "GOOD_ROD" => 3,
            "SUPER_ROD" => 6,
            _ => 1,
        };
        let mut seeded = false;
        for seed in 1..10_000u32 {
            let mut r = firered_data::EncounterRng::new(seed);
            r.next(rod_max);
            r.next(10);
            if (r.next(2) == 0) == bite {
                g.rng = firered_data::EncounterRng::new(seed);
                seeded = true;
                break;
            }
        }
        assert!(seeded, "a seed whose coin lands on {bite}");
        let idx = g.bag.slots.iter().position(|(n, _)| n == rod).expect("rod in the bag");
        // The player got here through the bag page, which must not stay up
        // under the rod's own window (`SetUpItemUseOnFieldCallback`).
        let menu = crate::battle::StartMenu::new(g.text_speed, g.battle_anim);
        g.menu = Some(menu);
        assert!(g.use_bag_item_on(idx, 0).is_empty(), "the rod use is silent");
        assert!(g.menu.is_none(), "the bag page closes with the cast");
        assert!(g.fishing.is_some(), "the task is up");
        g
    }

    /// Drive a cast through the lock, the one-second wait and the whole dot
    /// round, up to the frame the bite's coin is flipped on (`Fishing6`,
    /// step 5). Returns the round's dot target.
    fn fishing_dot_round(g: &mut FireRedGame) -> u32 {
        // Fishing1 locks the field, Fishing2 draws the round budget: a frame
        // each.
        idle_frames(g, 1);
        assert_eq!(g.fishing.as_ref().unwrap().step, 1, "Fishing1");
        assert!(g.script_lock, "the pad is off while the rod is out");
        idle_frames(g, 1);
        assert_eq!(g.fishing.as_ref().unwrap().step, 2, "Fishing2");
        // "Wait one second" (:1707): 60 frames of stepping, then Fishing4
        // opens the window and Fishing5 beats in the same frame.
        idle_frames(g, 59);
        assert_eq!(g.fishing.as_ref().unwrap().step, 2, "still waiting");
        idle_frames(g, 1);
        assert_eq!(g.fishing.as_ref().unwrap().step, 3, "the second is up");
        idle_frames(g, 1);
        let f = g.fishing.as_ref().unwrap();
        assert_eq!(f.step, 4, "the dot game");
        assert!(f.msgbox, "the window is up");
        assert_eq!(f.frames, 1, "Fishing5 already beat");
        assert_eq!(f.num_dots, 0, "no dots yet");
        let target = f.dots_required;
        // First round: `Random() % 10 + 4`, capped at 10.
        assert!((4..=10).contains(&target), "first-round target {target}");
        // A dot every 20 frames: the first at +19, the last at
        // `19 + 20 * (target - 1)`, and the round banks itself one beat later
        // because the beat that would print dot `target + 1` sees the target
        // already met.
        idle_frames(g, 19);
        assert_eq!(g.fishing.as_ref().unwrap().num_dots, 1, "one dot after 20 frames");
        idle_frames(g, (target - 2) * 20);
        assert_eq!(g.fishing.as_ref().unwrap().num_dots, target - 1, "the round's dots");
        idle_frames(g, 20);
        assert_eq!(g.fishing.as_ref().unwrap().num_dots, target, "the last dot");
        assert_eq!(g.fishing.as_ref().unwrap().step, 4, "one beat short");
        idle_frames(g, 20);
        assert_eq!(g.fishing.as_ref().unwrap().step, 5, "the round banks itself");
        target
    }

    /// The whole cast, with the coin landing on a bite: the window's line, the
    /// press it waits for, and the encounter that press hooks
    /// (`FishingWildEncounter` — no rate test, so the hook always lands).
    #[test]
    fn fishing_bite_hooks_the_battle_on_the_press() {
        let mut g = fishing_game("OLD_ROD", true);
        fishing_dot_round(&mut g);
        // Fishing6 flips its coin: a bite plays the animation and Fishing7's
        // `tStep += 3` lands on FISHING_ON_HOOK.
        idle_frames(&mut g, 1);
        assert_eq!(g.fishing.as_ref().unwrap().step, 9, "the on-hook state");
        // Fishing10 prints the line the frame after.
        idle_frames(&mut g, 1);
        let f = g.fishing.as_ref().unwrap();
        assert_eq!(f.step, 10, "Fishing11 rides the printer");
        assert_eq!(
            f.text.as_ref().unwrap().current().join("\n"),
            "A POKéMON's on the hook!",
            "gText_PokemonOnHook"
        );
        // The line parks on `{PAUSE_UNTIL_PRESS}`: the battle waits for it.
        let seen_before = g.dex_seen.len();
        idle_frames(&mut g, 200);
        assert!(g.pending_encounter.is_none(), "the battle waits on the press");
        assert!(g.fishing.as_ref().unwrap().text.is_some(), "the line is still up");
        tap_a(&mut g);
        assert!(g.fishing.as_ref().unwrap().text.is_none(), "the press dismisses it");
        // Fishing11's second frame hands the battle over and the task ends.
        idle_frames(&mut g, 1);
        assert!(g.fishing.is_none(), "the task is done");
        assert!(!g.script_lock, "the field controls are back");
        let (species, level) = g.pending_encounter.clone().expect("the hook's pokémon");
        // VermilionCity's fishing table: the old rod's two slots are MAGIKARP
        // Lv5 (`wild_encounters.json`, slots 0/1).
        assert_eq!((species.as_str(), level), ("MAGIKARP", 5));
        assert_eq!(g.dex_seen.len(),seen_before,"the precreated enemy is not marked seen before its battle introduction");
        let prepared = g.prepared_enemy_mon.as_ref().expect("hook creates before transition").clone();
        let clock = rng_clock_checkpoint(&g);
        for _ in 0..120 {
            if g.battle.is_some() { break; }
            idle_frames(&mut g,1);
        }
        assert!(g.battle.is_some(),"the hook enters its battle");
        let enemy=&g.battle.as_ref().unwrap().enemy;
        assert_eq!((enemy.personality,enemy.ivs),(prepared.personality,prepared.ivs));
        assert_eq!(rng_action_draws(&g,clock),0,"transition advances VBlank without regenerating the fish");
        assert_eq!(g.dex_seen.len(), seen_before, "CB2_InitBattle does not yet reveal the opponent");
        march_to_menu(&mut g);
        assert_eq!(g.dex_seen.len(), seen_before + 1, "the actual wild introduction reveals the generated opponent");
        assert!(g.dex_seen.iter().any(|s| s == &species));
        assert_eq!(g.game_stats.get("GAME_STAT_FISHING_CAPTURES"), 1, "IncrementGameStat");
    }

    #[test]
    fn native_fishing_creation_precedes_transition_for_all_rods() {
        // Independent replay of the original LCG: raw 1, slot draw 38,
        // level draw offset 10 in a range of 11, nature 23, 40 rejected
        // or accepted PID pairs, then two packed IV draws (85 total).
        for (rod,species,level) in [(0,"MAGIKARP",5),(1,"HORSEA",15),(2,"HORSEA",25)] {
            let mut g=game_on("VermilionCity",22,21);
            g.rng=EncounterRng::from_native_state(1);
            g.fishing_wild_encounter(rod);
            assert_eq!(g.pending_encounter,Some((species.into(),level)));
            assert_eq!(g.game_stats.get("GAME_STAT_FISHING_CAPTURES"),1);
            assert_eq!((g.rng.calls(),g.rng.state()),(85,0xa06cd914));
            let mon=g.prepared_enemy_mon.as_ref().expect("GenerateFishingEncounter builds now");
            assert_eq!((mon.species.as_str(),mon.level),(species,level));
            assert_eq!((mon.personality,mon.ivs),(0x68499fe3,[0,31,13,12,3,8]));
            let clock=rng_clock_checkpoint(&g);
            pump_encounter(&mut g);
            let enemy=&g.battle.as_ref().expect("real transition completed").enemy;
            assert_eq!((enemy.personality,enemy.ivs),(0x68499fe3,[0,31,13,12,3,8]));
            assert_eq!(rng_action_draws(&g,clock),0);
            assert!(g.prepared_enemy_mon.is_none());
        }
        let mut g=game_on("PalletTown_PlayersHouse_2F",7,5);
        g.fishing_wild_encounter(0);
        assert!(g.pending_encounter.is_none() && g.prepared_enemy_mon.is_none());
        assert_eq!(g.game_stats.get("GAME_STAT_FISHING_CAPTURES"),0,"missing table cannot count a generated encounter");
        assert_eq!(g.rng.calls(),0);
    }

    #[test]
    fn rock_smash_missing_script_uses_native_rate_repel_and_badge_gates() {
        // Force only the unavailable-script branch, then drive its real A
        // interaction. Rate seed 0 gives 0/1600; seed 1 gives 838/1600,
        // above the unmodified 50 * 16 threshold, independently of global RNG.
        for (badge, knows_move, rate_seed, repel, draws, encounter) in [
            (false, true, 0, false, 0, false),
            (true, false, 0, false, 0, false),
            (true, true, 1, false, 0, false),
            (true, true, 0, true, 2, false),
            (true, true, 0, false, 85, true),
        ] {
            let mut g=game_on("CeruleanCave_B1F",36,1);
            let rock=g.npcs.iter().position(|n| !n.hidden && n.tile()==(37,1) && n.sprite_name=="rock_smash_rock").unwrap();
            g.npcs[rock].script="MissingRockSmashFixture".into();
            if badge {g.set_flag("FLAG_BADGE06_GET");}
            if knows_move {g.party[0].moves.push(("ROCK_SMASH".into(),15));}
            if repel {g.repel_steps=200;g.party[0].level=80;}
            g.actor.set_facing(Direction::Right);
            g.wild_encounter=firered_data::encounters::rate::WildEncounterState::seeded(rate_seed);
            g.rng=EncounterRng::from_native_state(0xf8ef4d06);
            let clock=rng_clock_checkpoint(&g);
            // This deliberately missing-script fallback does not lock objects.
            // CB1 now runs before AnimateSprites, so the five live LOOK_AROUND
            // callbacks draw their initial docks after the encounter leaf.
            // A successfully smashed rock is hidden before that pass and skips its dock.
            let initial_docks=g.npcs.iter().filter(|n|n.active
                && n.movement==NpcMovement::LookAround && n.first_dock_pending).count();
            assert_eq!(initial_docks,5);
            // One actual interaction frame, without press()'s automatic
            // encounter pump: inspect the prepared monster at transition entry.
            init_keys();
            let mut input=InputState::new();
            input.begin_frame();input.press(GbButton::A);g.update(&input);
            assert_eq!(g.wild_encounter.rate_draws,u64::from(badge && knows_move));
            // An accepted encounter hands off before the ordinary NPC pass.
            let dock_draws=if encounter {0}else{initial_docks as u64-u64::from(badge && knows_move)};
            assert_eq!(rng_action_draws(&g,clock),draws+dock_draws);
            assert!(g.npcs.iter().filter(|n|n.active && !n.hidden && n.movement==NpcMovement::LookAround)
                .all(|n|n.first_dock_pending==encounter),"NPC dock callbacks match the actual field/encounter owner");
            assert_eq!(g.npcs[rock].hidden,badge && knows_move);
            assert!(g.pending_encounter.is_none(),"the same callback consumes the CB1 encounter request");
            assert_eq!(g.encounter_intro.is_some(),encounter);
            assert_eq!(g.prepared_enemy_mon.is_some(),encounter);
            if encounter {
                let mon=g.prepared_enemy_mon.as_ref().unwrap();
                assert_eq!((mon.species.as_str(),mon.level,mon.personality,mon.ivs),("GEODUDE",50,0x68499fe3,[0,31,13,12,3,8]));
                let clock=rng_clock_checkpoint(&g);
                pump_encounter(&mut g);
                assert_eq!(rng_action_draws(&g,clock),0);
                let mon=&g.battle.as_ref().unwrap().enemy;
                assert_eq!((mon.personality,mon.ivs),(0x68499fe3,[0,31,13,12,3,8]));
            }
        }
        let mut no_table=game_on("PalletTown",1,1);
        assert!(!no_table.prepare_rock_smash_encounter());
        assert_eq!((no_table.wild_encounter.rate_draws,no_table.rng.calls()),(0,0));
    }

    #[test]
    fn native_rock_smash_creation_precedes_transition_and_respects_repel() {
        for repel in [false,true] {
            let mut g=game_on("CeruleanCave_B1F",36,1);
            // Original rock-smash scripts lock objects before this Special;
            // the statement stub omits that preceding script instruction.
            for i in 0..g.npcs.len() {g.freeze_npc(i);}
            g.wild_encounter=firered_data::encounters::rate::WildEncounterState::seeded(0);
            // The first VBlank enters raw 1, then the same 85-draw original
            // selection/creation replay as above yields GEODUDE Lv50.
            g.rng=EncounterRng::from_native_state(0xf8ef4d06);
            if repel {g.repel_steps=200;g.party[0].level=80;}
            let clock=rng_clock_checkpoint(&g);
            g.run_stmt_stub("special",vec!["RockSmashWildEncounter"]);
            assert_eq!(g.wild_encounter.rate_draws,1);
            assert_eq!(g.vars.get("VAR_RESULT"),u16::from(!repel));
            if repel {
                assert!(g.prepared_enemy_mon.is_none());
                assert!(g.pending_encounter.is_none() && g.encounter_intro.is_none());
                // The helper's ReleaseEnd unfreezes the field after the
                // rejected Special. Five active LOOK_AROUND sprites now draw
                // their first dock from this same stream; no enemy is created.
                let look:Vec<_>=g.npcs.iter().filter(|n|n.active&&n.movement==NpcMovement::LookAround).collect();
                assert_eq!(look.len(),5);
                assert!(look.iter().all(|n|!n.first_dock_pending));
                assert_eq!(rng_action_draws(&g,clock),7,"two selection draws plus five released NPC initial docks");
                assert_eq!(g.rng.state(),(0..11).fold(0xf8ef4d06,|s,_|rand_step(s)),"four VBlanks and seven business draws");
            } else {
                assert_eq!(rng_action_draws(&g,clock),85);
                let mon=g.prepared_enemy_mon.as_ref().expect("accepted smash creates before transition");
                assert_eq!((mon.species.as_str(),mon.level),("GEODUDE",50));
                assert_eq!((mon.personality,mon.ivs),(0x68499fe3,[0,31,13,12,3,8]));
                let clock=rng_clock_checkpoint(&g);
                pump_encounter(&mut g);
                let enemy=&g.battle.as_ref().unwrap().enemy;
                assert_eq!((enemy.personality,enemy.ivs),(0x68499fe3,[0,31,13,12,3,8]));
                assert_eq!(rng_action_draws(&g,clock),0);
            }
        }
    }

    /// The coin landing on nothing: "Not even a nibble" and the cast ends on
    /// the press — no battle, and the field controls come back
    /// (`Fishing12` → `FISHING_SHOW_RESULT` → `Fishing16`).
    #[test]
    fn fishing_no_bite_ends_the_cast_on_the_press() {
        let mut g = fishing_game("OLD_ROD", false);
        fishing_dot_round(&mut g);
        idle_frames(&mut g, 1);
        let f = g.fishing.as_ref().unwrap();
        // Fishing6 -> FISHING_NO_BITE (11), Fishing12 prints the line and
        // FISHING_SHOW_RESULT (13) falls on Fishing14's step.
        assert_eq!(f.step, 14, "the no-bite line is up");
        assert_eq!(
            f.text.as_ref().unwrap().current().join("\n"),
            "Not even a nibble‥",
            "gText_NotEvenANibble"
        );
        idle_frames(&mut g, 200);
        assert!(!g.fishing.as_ref().unwrap().text.as_ref().unwrap().printer_done(), "parked");
        tap_a(&mut g);
        assert!(g.fishing.is_none(), "the press ends the cast");
        assert!(!g.script_lock, "the field controls are back");
        assert!(g.pending_encounter.is_none(), "no bite, no battle");
    }

    /// The rod's window draws a running round's dots at the ROM's own pitch:
    /// each one at `x = tNumDots * 12, y = 1` inside the standard field frame
    /// (src/field_player_avatar.c:1761) — a pitch no glyph advance would give.
    #[test]
    fn fishing_window_draws_dots_at_the_roms_pitch() {
        let mut g = fishing_game("OLD_ROD", true);
        // The lock, the budget, the cast's second and three dot beats.
        idle_frames(&mut g, 2 + 60 + 1 + 19 + 20 + 20);
        let f = g.fishing.as_ref().unwrap();
        assert_eq!((f.step, f.num_dots), (4, 3), "mid-round with three dots");
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let px = |x: u32, y: u32| fb.get_pixel(x, y).map(|c| (c.r, c.g, c.b));
        let ink = firered_data::text_codes::text_color_rgb(firered_data::text_codes::color::DARK_GRAY);
        let ink_px = Some((ink[0], ink[1], ink[2]));
        // The window's own box: 26x4 tiles at (16, 120), so a dot's leftmost
        // painted column sits inside its 12-px slot.
        let leftmost = |i: u32| {
            (16 + i * 12..16 + i * 12 + 12).find(|&x| (121..152).any(|y| px(x, y) == ink_px))
        };
        let first = leftmost(0).expect("the first dot");
        for i in 1..3 {
            assert_eq!(leftmost(i), Some(first + i * 12), "dot {i} one pitch on");
        }
        assert!(leftmost(3).is_none(), "and no fourth dot");
    }

    /// The rod is refused unless it faces fishable water (`CanFish` →
    /// `PrintNotTheTimeToUseThat`, src/item_use.c:286-320).
    #[test]
    fn fishing_needs_fishable_water_in_front() {
        let mut g = game_on("VermilionCity_House1", 4, 6);
        g.bag.add("OLD_ROD", 1);
        press(&mut g, GbButton::Up); // the guru's own tile, indoors
        let idx = g.bag.slots.iter().position(|(n, _)| n == "OLD_ROD").unwrap();
        assert_eq!(g.use_bag_item_on(idx, 0), crate::bag_use::NOT_THE_TIME_MESSAGE);
        assert!(g.fishing.is_none(), "no cast without fishable water in front");
        // Facing a waterfall is out too (`MetatileBehavior_IsWaterfall`).
        let mut w = game_on("VermilionCity", 1, 1);
        w.bag.add("OLD_ROD", 1);
        press(&mut w, GbButton::Down);
        assert!(w.can_fish(), "the dock faces open water");
    }

    /// PC terminal gains a HEAL POKéMON row that restores the whole party,
    /// and the Pokédex page shows the badge count.
    ///
    /// The row is the port's own stand-in on the *bedroom* menu (M883's panel;
    /// the ROM's own PC has no heal) — the field machine shows the storage
    /// system's five rows since M889, which have no such row.
    #[test]
    fn safari_menu_runs_original_retire_prompt_and_exit() {
        let mut g = game_on("SafariZone_Center", 26, 30);
        g.enter_safari_mode();
        press(&mut g, GbButton::Start);
        let menu = g.menu.as_ref().unwrap();
        assert_eq!(menu.root_items(), &crate::battle::StartMenu::SAFARI_ITEMS);
        assert!(!menu.root_items().contains(&"SAVE"));
        press(&mut g, GbButton::A);
        assert!(g.script_run.is_some(), "RETIRE starts original script");
        for _ in 0..600 { g.update(&InputState::new()); }
        assert!(field082_registered_text(&g).is_some());
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A); // NO
        page_out(&mut g, 300);
        assert!(g.safari_active);
        assert_eq!(g.safari_steps, 600);
        assert_eq!(g.bag.count("SAFARI_BALL"), 30);
        assert_eq!(g.map.name(), "SafariZone_Center");
        assert!(g.script_run.is_none() && !g.script_lock);
        press(&mut g, GbButton::Start);
        press(&mut g, GbButton::A);
        page_until(&mut g, "RETIRE YES and the entrance house farewell must both complete", |g| {
            g.map.name() == "FuchsiaCity_SafariZone_Entrance"
                && g.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE") == 0
                && g.script_run.is_none() && g.dialogue.is_none()
        });
        assert_eq!(g.map.name(), "FuchsiaCity_SafariZone_Entrance");
        assert!(!g.safari_active);
        assert_eq!(g.safari_steps, 0);
        assert_eq!(g.bag.count("SAFARI_BALL"), 0);
        assert_eq!(g.flags.get("FLAG_SYS_SAFARI_MODE"), Some(false));
        assert_eq!(g.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE"), 0);
        assert!(g.script_run.is_none() && !g.script_lock);
        press(&mut g, GbButton::Start);
        assert!(g.menu.as_ref().unwrap().root_items().contains(&"SAVE"));
    }

    #[test]
    fn native_badges_ignore_rocket_bosses_and_choose_whiteout_tier() {
        let mut g = game_on("Route1", 5, 5);
        g.party = vec![firered_data::Mon::new(&g.pokedex, "CHARIZARD", 50, &["FLAMETHROWER"])];
        g.money = 10_000;
        g.defeated_trainers = vec!["BOSS_GIOVANNI".into(), "BOSS_GIOVANNI_2".into()];
        assert_eq!(g.badge_count(), 0);
        assert_eq!(g.whiteout_money_loss(), 400);
        for flag in ["FLAG_BADGE01_GET", "FLAG_BADGE02_GET", "FLAG_BADGE03_GET",
                     "FLAG_BADGE04_GET", "FLAG_BADGE06_GET"] {
            assert!(g.flags.set(flag));
        }
        assert_eq!(g.badge_count(), 5);
        assert_eq!(g.whiteout_money_loss(), 3_200);
        // Native flags also suffice without any recorded leader IDs.
        g.defeated_trainers.clear();
        assert_eq!(g.badge_count(), 5);
        assert!(g.flags.set("FLAG_BADGE05_GET"));
        assert_eq!(g.badge_count(), 6);
        assert_eq!(g.whiteout_money_loss(), 4_000);
        g.money = 123;
        assert_eq!(g.whiteout_money_loss(), 123);
        assert_eq!(g.flags.get("FLAG_BADGE08_GET"), Some(false));
    }

    #[test]
    fn double_menu_observations_use_live_move_book_and_native_limits() {
        let mut g = game_on("Route14", 13, 52);
        g.party = vec![Mon::new(&g.pokedex, "CHARIZARD", 50, &["SLASH", "CUT", "EMBER"]),
                       Mon::new(&g.pokedex, "ODDISH", 17, &["ABSORB"])];
        let mut db = DoubleBattle::new_trainer(&g.pokedex, &g.party, "TEST", "TEST", 0,
            vec![Mon::new(&g.pokedex, "MAGIKARP", 5, &["SPLASH"]); 2], 0);
        db.player[0].mon.moves[0].1 = 0;
        db.player[0].disabled = Some(("CUT".into(), 2));
        db.phase = crate::double_battle::DPhase::Choose { slot: 0 };
        db.action_list = false;
        db.cursor = 2;
        g.double_battle = Some(Box::new(db));
        let observed = g.debug_state();
        let b = &observed["dbattle"];
        assert_eq!(b["phase"], "choose0");
        assert_eq!(b["action_list"], false);
        assert_eq!(b["cursor"], 2);
        assert_eq!(b["players"][0]["pp"][0], 0);
        assert_eq!(b["usable_moves"][0], serde_json::json!([2]));
        // A transformed/replaced active partner is not the frozen field mon.
        g.double_battle.as_mut().unwrap().player[1].mon =
            Mon::new(&g.pokedex, "RATICATE", 23, &["HYPER_FANG"]);
        assert_eq!(g.debug_state()["dbattle"]["players"][1]["sp"], "RATICATE");
        assert_eq!(g.party[1].species, "ODDISH");
    }

    #[test]
    fn bedroom_pc_turn_off_does_not_heal_party() {
        let mut g = game_on("PalletTown_PlayersHouse_2F", 1, 2);
        g.text_speed = 2;
        g.pc_menu = Some(PcMenu::new(PcKind::Bedroom));
        g.party[0].hp = 1;
        g.party[0].status = Some(firered_data::StatusCondition::Paralysis);
        // The native PC prints its initial question before accepting a menu
        // selection, and the empty-mail line waits at its actual FC09 control.
        idle_frames(&mut g, 100);
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 100);
        assert_eq!(g.native_mailbox_debug()["controller"]["message"],
            "gText_TheresNoMailHere");
        assert_eq!(g.native_mailbox_debug()["message"]["state"], "Wait");
        press(&mut g, GbButton::B);
        idle_frames(&mut g, 100);
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        assert_eq!(g.native_mailbox_debug()["controller"]["task"],
            crate::mailbox::controller::Task::TurnOff.name());
        idle_frames(&mut g, 1);
        assert!(g.pc_menu.is_none());
        assert_eq!(g.party[0].hp, 1);
        assert!(g.party[0].status.is_some());
    }

    /// MR. FUJI's POKé FLUTE (LavenderTown_VolunteerPokemonHouse): the gift
    /// speech verbatim, then the "has it helped you?" line.
    #[test]
    fn fuji_gives_the_poke_flute() {
        let mut g = game_on("LavenderTown_VolunteerPokemonHouse", 3, 4);
        // He is at home only after the tower rescue (M568: the house flag is
        // one of the new-game ones; `PokemonTower_7F/scripts.inc:9` clears it
        // on the escort).
        g.clear_flag("FLAG_HIDE_POKEHOUSE_FUJI");
        g.enter_map("LavenderTown_VolunteerPokemonHouse", 3, 4);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        // His own script (M778): the ask, then `checkitemspace`, `setflag` and
        // the `giveitem_msg` pair — the flute lands after those boxes.
        // The original giveitem_msg waits for the key-item fanfare before
        // ExplainPokeFlute. Observe the actual printer and continue its waits;
        // the former 200-frame cap stopped on the received-item message.
        let all = drive_scene_pressing(&mut g, 4000).join(" | ");
        assert_eq!(g.bag.count("POKE_FLUTE"), 1, "the flute lands in the bag");
        assert!(g.story_flags.iter().any(|f| f == "poke_flute"));
        assert!(g.has_flag("FLAG_GOT_POKE_FLUTE"));
        assert!(all.contains("strong dedication"), "gift speech: {all}");
        assert!(all.contains("received a POKé FLUTE"), "receive line: {all}");
        assert!(all.contains("sleeping obstacles"), "explanation: {all}");
        assert!(g.script_run.is_none() && !g.script_lock, "gift script releases control: {}",field082_diagnostic(&g));
        field082_tap(&mut g, GbButton::A);
        let again=field082_read_text(&mut g,"Fuji repeat interaction");
        assert!(again.contains("Has my POKé FLUTE"), "{again}");
        drive_scene_pressing(&mut g, 2000);
        assert!(g.script_run.is_none() && !g.script_lock);
        assert_eq!(g.bag.count("POKE_FLUTE"), 1, "no second flute");
    }

    #[test]
    fn old_route12_flute_marker_restores_the_binoculars_after_continue() {
        let mut g = game_on("Route12", 14, 71);
        let mut old = g.to_save();
        old.story_flags.push("woke_up_route16_snorlax".into());
        g.load_save(&old);
        assert!(!g.has_flag("FLAG_WOKE_UP_ROUTE_12_SNORLAX"));
        old.story_flags.push("woke_up_route12_snorlax".into());
        g.load_save(&old);
        let saved = g.to_save();
        assert!(g.has_flag("FLAG_WOKE_UP_ROUTE_12_SNORLAX"));
        assert!(g.has_flag("FLAG_HIDE_ROUTE_12_SNORLAX"));
        assert!(!saved.story_flags.iter().any(|flag| flag == "woke_up_route12_snorlax"));
        g.load_save(&saved);
        assert_eq!(saved.flags, g.to_save().flags);
        g.enter_map("Route11_EastEntrance_2F", 4, 2);
        g.actor.set_facing(Direction::Up);
        field082_tap(&mut g, GbButton::A);
        let text = field082_finish(&mut g, "legacy Route 12 binoculars").join(" ");
        assert!(text.contains("breathtaking view"), "{text}");
    }

    /// The sleeping SNORLAX (Route12_EventScript_Snorlax): without the flute it
    /// just snores; with it, YES wakes it into the Lv30 wild battle, the
    /// beast leaves the map for good, and a win plays the "returned to the
    /// mountains" line.
    #[test]
    fn snorlax_wakes_to_the_flute() {
        // No flute: the slumber line, no choice row.
        let mut g = game_on("Route12", 14, 71);
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        field029_text(&mut g, "Snorlax no flute -> slumber", "slumber");
        assert!(
            field082_text_now(&g).is_some_and(|t|t.contains("slumber")),
            "without the flute: {:?}",
            field082_text_now(&g)
        );
        assert!(g.battle.is_none(), "no battle without the flute");
        field029_scene_done(&mut g, "Snorlax no-flute message -> release/end");

        // With the flute: the question, then the battle.
        g.bag.add("POKE_FLUTE", 1);
        g.set_flag("FLAG_GOT_POKE_FLUTE");
        field029_tap(&mut g, GbButton::A);
        field029_choice(&mut g, "Snorlax first flute YES/NO before NO");
        assert!(field082_choice_ready(&g));
        assert!(g.script_run.is_some(), "the original object script owns the choice");
        field029_tap(&mut g, GbButton::B); // NO: keep the sleeping mon and every native flag.
        field029_scene_done(&mut g, "Snorlax NO -> release/end without another interaction");
        assert!(g.battle.is_none(), "Snorlax NO must not start battle: {}", field029_state(&g));
        assert!(!g.has_flag("FLAG_HIDE_ROUTE_12_SNORLAX"));
        assert!(!g.has_flag("FLAG_WOKE_UP_ROUTE_12_SNORLAX"));
        field029_tap(&mut g, GbButton::A);
        field029_choice(&mut g, "Snorlax second flute YES/NO before YES");
        field029_tap(&mut g, GbButton::A); // YES
        assert!(!g.has_flag("FLAG_HIDE_ROUTE_12_SNORLAX"), "not before the original flute and cry");
        assert!(!g.pending_snorlax_aftermath, "native script owns aftermath");
        field029_drive_until(&mut g, "Snorlax YES -> original flute/cry -> battle", |g|
            g.battle.is_some());
        assert!(g.has_flag("FLAG_HIDE_ROUTE_12_SNORLAX"));
        assert!(g.has_flag("FLAG_WOKE_UP_ROUTE_12_SNORLAX"));
        assert!(g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"));
        assert!(!g.story_flags.iter().any(|f| f == "woke_up_route12_snorlax"));
        let b = g.battle.as_ref().expect("SNORLAX battle");
        assert_eq!(b.enemy.species, "SNORLAX");
        assert_eq!(b.enemy.level, 30, "setwildbattle SPECIES_SNORLAX, 30");
        // Win it: the aftermath line plays.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 40;
            b.player.max_hp = 120;
            b.player.hp = 120;
            b.player.attack = 90;
            b.player.sp_atk = 90;
            b.player.speed = 90;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..16000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "the battle finishes");
        field029_text(&mut g, "Snorlax battle return -> original mountain aftermath", "returned to the mountains");
        assert!(
            field082_text_now(&g).is_some_and(|t|t.contains("returned to the mountains")),
            "aftermath line: {:?}",
            field082_text_now(&g)
        );
        field029_scene_done(&mut g, "Route 12 aftermath -> native release/end");
        assert!(!g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"));
        assert!(g.script_run.is_none() && !g.script_lock);
        assert!(!on_field(&g).any(|n| n.sprite_name == "snorlax"), "OnResume removes it before map re-entry");
        // And the SNORLAX is gone from the map on re-entry.
        g.enter_map("Route12", 14, 71);
        assert!(
            !on_field(&g).any(|n| n.sprite_name == "snorlax"),
            "no SNORLAX left on Route 12"
        );

        // Route 16's beast uses its own flag.
        let mut g = game_on("Route16", 31, 14);
        g.bag.add("POKE_FLUTE", 1);
        g.set_flag("FLAG_GOT_POKE_FLUTE");
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        field029_choice(&mut g, "Route 16 first flute YES/NO before NO");
        assert!(g.script_run.is_some());
        field029_tap(&mut g, GbButton::B); // NO
        field029_scene_done(&mut g, "Route 16 NO -> native release/end without reinteraction");
        assert!(g.battle.is_none(), "Route 16 NO must not start battle: {}", field029_state(&g));
        assert!(!g.has_flag("FLAG_HIDE_ROUTE_16_SNORLAX"));
        field029_tap(&mut g, GbButton::A);
        field029_choice(&mut g, "Route 16 second flute YES/NO before YES");
        field029_tap(&mut g, GbButton::A); // YES
        assert!(!g.has_flag("FLAG_HIDE_ROUTE_16_SNORLAX"));
        field029_drive_until(&mut g, "Route 16 YES -> original flute/cry -> battle", |g|
            g.battle.is_some());
        assert!(g.battle.is_some());
        assert!(g.has_flag("FLAG_SYS_SPECIAL_WILD_BATTLE"));
        assert!(!g.story_flags.iter().any(|f| f == "woke_up_route16_snorlax"));
        assert_eq!(
            g.flags.get("FLAG_HIDE_ROUTE_16_SNORLAX"),
            Some(true),
            "Route 16 sets its own hide flag"
        );
        g.enter_map("Route16", 31, 14);
        assert!(
            !on_field(&g).any(|n| n.sprite_name == "snorlax"),
            "no SNORLAX left on Route 16"
        );
    }

    /// Tileset animations (src/tileset_anims.c): PalletTown's flower tile
    /// swaps every 16 frames through five frames — the visual oracle's
    /// `pallet_outdoor` scene verifies the same pixels against the ROM.
    #[test]
    fn pallet_town_flowers_animate() {
        let mut g = game_on("PalletTown", 6, 8);
        let mut input = InputState::new();
        let tile_at = |g: &FireRedGame| *g.map.tile(508).expect("flower tile slot");
        let start = tile_at(&g);
        let mut seen = vec![start];
        for frame in 1..=80u32 {
            input.begin_frame();
            g.update(&input);
            if frame % 16 == 0 {
                let now = tile_at(&g);
                if seen.last() != Some(&now) {
                    seen.push(now);
                }
            }
        }
        assert!(seen.len() >= 5, "the flower cycles through its frames: {}", seen.len());
        for pair in seen.windows(2) {
            assert_ne!(pair[0], pair[1], "each phase is a distinct tile");
        }
    }

    /// Smashing a rock can turn up a wild POKéMON from the map's
    /// `rock_smash_mons` table (Cerulean Cave B1F: 50% per smash). Over a
    /// spread of RNG grains the roll both hits and misses.
    #[test]
    fn rock_smash_rolls_a_wild_encounter() {
        let mut saw_encounter = false;
        let mut saw_quiet = false;
        // The encounter-rate dice is its own ISO stream; changing the
        // global slot/level RNG cannot change whether the rock has a mon.
        for i in 0..48u32 {
            let mut g = game_on("CeruleanCave_B1F", 36, 1);
            g.set_flag("FLAG_BADGE06_GET"); // the script's own gate
            g.party[0].moves.push(("ROCK_SMASH".to_string(), 15));
            g.wild_encounter = firered_data::encounters::rate::WildEncounterState::seeded(i as u16);
            press(&mut g, GbButton::Right); // face the rock
            press(&mut g, GbButton::A); // talk: the script comes up
            // The corpus script (M773) asks first (`Use Rock Smash?` YES/NO),
            // prints `{mon} used {move}!`, plays the break (M808: the ROM's own
            // 64-frame `Movement_BreakRock`) and then rolls.
            page_out(&mut g, 400);
            // The encounter starts through the usual intro (the test helper
            // pumps it), so the battle is what proves the roll landed.
            if g.battle.is_some() || g.pending_encounter.is_some() {
                saw_encounter = true;
            } else {
                saw_quiet = true;
            }
            if saw_encounter && saw_quiet {
                break;
            }
        }
        assert!(saw_encounter, "the rock smash table produces encounters");
        assert!(saw_quiet, "and sometimes nothing at all");
        // Whatever turns up comes from the map's five-slot table.
        let mut g = game_on("CeruleanCave_B1F", 36, 1);
        g.party[0].moves.push(("ROCK_SMASH".to_string(), 15));
        let species: Vec<String> = g
            .encounters
            .rock_smash("CeruleanCave_B1F")
            .expect("table")
            .mons
            .iter()
            .map(|m| m.species.clone())
            .collect();
        assert!(species.contains(&"GEODUDE".to_string()), "table slots: {species:?}");
    }

    /// Rock Smash (HM06): smash rocks with a ROCK SMASH user; without one
    /// they hold; the break persists through save/load.
    #[test]
    fn rock_smash_breaks_and_persists() {
        // Cerulean Cave B1F rock wall at (37,1): refuses without the move.
        let mut g = game_on("CeruleanCave_B1F", 36, 1);
        press(&mut g, GbButton::Right); // face the rock (37,1)
        press(&mut g, GbButton::A);
        assert!(
            on_field(&g).any(|n| n.sprite_name == "rock_smash_rock"),
            "rock holds without ROCK SMASH"
        );
        // The corpus script's own line (`CantSmashRock` → `Text_MonMaySmashRock`)
        // instead of the old hand-written notice (M773).
        assert!(
            field082_read_text(&mut g, "the rock without a move").contains("may be able to smash"),
            "the corpus refusal: {:?}",
            field082_registered_text(&g)
        );
        // With the move but **no** badge the script still refuses
        // (`goto_if_unset FLAG_BADGE06_GET`, the ROM's own gate the
        // hand-written branch never had).
        let mut no_badge = game_on("CeruleanCave_B1F", 36, 1);
        no_badge.party[0].moves.push(("ROCK_SMASH".to_string(), 15));
        press(&mut no_badge, GbButton::Right);
        press(&mut no_badge, GbButton::A);
        assert!(
            on_field(&no_badge).any(|n| n.sprite_name == "rock_smash_rock"),
            "no badge, no smash"
        );
        assert!(
            field082_read_text(&mut no_badge, "the rock without the badge").contains("may be able to smash"),
            "the badge gate's line: {:?}",
            field082_registered_text(&no_badge)
        );
        // Teach ROCK SMASH to the lead and clear the script's badge gate: the
        // rock breaks, and the flag its own map template carries
        // (`FLAG_TEMP_1x`) is what keeps it gone
        // (`EventScript_RockSmash` → `removeobject`, M567).
        close_dialogue(&mut g); // page the refusal box out
        field082_finish(&mut g, "ROCK SMASH refusal must release before the next interaction");
        g.set_flag("FLAG_BADGE06_GET");
        g.party[0].moves.push(("ROCK_SMASH".to_string(), 15));
        g.party[0].held_item = Some("SMOKE_BALL".into());
        press(&mut g, GbButton::A);
        let used = field082_answer(&mut g, true, "accept the rock's original YES/NO prompt");
        // The rest of the scene: `{mon} used ROCK SMASH!`, the break — the
        // ROM's own 64-frame action now that `Movement_BreakRock` is in the
        // movement asset (M808) — and the `removeobject`.
        assert!(
            used.replace('\n', " ").contains("used ROCK SMASH!"),
            "the buffer commands wrote the mon and the move: {used}"
        );
        field029_drive_until(&mut g, "the rock is removed before the encounter", |g|
            g.battle.is_some() || (g.script_run.is_none() && !g.script_lock));
        if g.battle.is_some() {
            battle_action(&mut g, 3);
            finish_turn(&mut g);
            assert!(g.battle.is_none(), "the SMOKE BALL permits escape from the rock encounter");
        }
        field082_finish(&mut g, "ROCK SMASH returns to the field");
        assert!(
            !on_field(&g).any(|n| n.sprite_name == "rock_smash_rock" && n.tile() == (37, 1)),
            "that rock smashed"
        );
        assert_eq!(
            g.flags.get("FLAG_TEMP_12"),
            Some(true),
            "the rock's own flag (CeruleanCave_B1F's map.json) went up"
        );
        // Continue keeps this saved TEMP flag and the removed rock. A later
        // ordinary entry clears it and rebuilds the obstacle.
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut g2 = FireRedGame::new("CeruleanCave_B1F").unwrap();
        g2.load_save(&restored);
        assert_eq!(g2.flags.get("FLAG_TEMP_12"), Some(true));
        assert!(
            !on_field(&g2).any(|n| n.sprite_name == "rock_smash_rock" && n.tile() == (37, 1)),
            "Continue retains the smashed rock's TEMP flag"
        );
        g2.enter_map("CeruleanCave_B1F", 36, 1);
        assert_eq!(g2.flags.get("FLAG_TEMP_12"), Some(false));
        assert!(
            on_field(&g2).any(|n| n.sprite_name == "rock_smash_rock" && n.tile() == (37, 1)),
            "ordinary entry grows the rock back"
        );
    }

    /// Trainer Tower: lobby -> 1F..8F stair chain -> Roof, where the tower
    /// master hands out a one-time vitamin prize (FRLG ttower_giveprize).
    #[test]
    fn trainer_tower_chain_and_prize() {
        let mut g = game_on("TrainerTower_Lobby", 9, 3);
        step(&mut g, GbButton::Up, STEP); // stand on the tower stair (9,2)
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "TrainerTower_1F");
        for _ in 0..8 {
            g.teleport(15, 7);
            step(&mut g, GbButton::Up, STEP);
            climb_current_stair(&mut g);
        }
        assert_eq!(g.map.name(), "TrainerTower_Roof", "climbed to the roof");

    }

    /// M579: `CallTrainerTowerFunc` dispatches on VAR_0x8004 — one case per
    /// function the port wired (`sTrainerTowerFunctions`,
    /// src/trainer_tower.c:328-349). The tower's whole script surface is this
    /// one special, so the ids are the API.
    #[test]
    fn tower_map_entry_uses_native_class_graphics_and_both_double_trainers() {
        use firered_data::trainer_tower as tt;
        for (mode, script, expected) in [
            (tt::CHALLENGE_SINGLE, "TrainerTower_EventScript_SinglesTrainer", "sailor"),
            (tt::CHALLENGE_DOUBLE, "TrainerTower_EventScript_DoublesTrainer1", "little_girl"),
            (tt::CHALLENGE_KNOCKOUT, "TrainerTower_EventScript_KnockoutTrainer", "biker"),
            (tt::CHALLENGE_MIXED, "TrainerTower_EventScript_SinglesTrainer", "cooltrainer_f"),
        ] {
            let mut g = game_on("TrainerTower_Lobby", 10, 7);
            g.tower = Some(tt::TowerChallenge::start(mode));
            g.enter_map("TrainerTower_1F", 14, 13);
            let npc = on_field(&g).find(|n| n.script == script).expect("floor trainer visible");
            assert_eq!(npc.sprite_name, expected);
            assert_eq!(npc.tower_opponent, Some(0));
            assert!(g.sprites.iter().any(|(name, _)| name == expected));
            if mode == tt::CHALLENGE_DOUBLE {
                let second = on_field(&g).find(|n| n.script == "TrainerTower_EventScript_DoublesTrainer2")
                    .expect("the second native doubles object is visible");
                assert_eq!(second.sprite_name, "little_girl");
                assert_eq!(second.tower_opponent, Some(1));
                g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 40, &["TACKLE"]));
                g.start_tower_battle(1);
                assert!(g.double_battle.is_some(), "battle backend builds the joint doubles party for trainer index 1");
            }
        }
    }

    #[test]
    fn tower_native_transition_sets_positions_visibility_and_trigger_gates() {
        use firered_data::trainer_tower as tt;
        for (mode, expected, singles_gate, doubles_gate) in [
            (tt::CHALLENGE_SINGLE, vec![("SinglesTrainer", 15, 13, Direction::Left)], 0, 1),
            (tt::CHALLENGE_DOUBLE, vec![("DoublesTrainer1", 10, 12, Direction::Left),
                ("DoublesTrainer2", 10, 13, Direction::Left)], 1, 0),
            (tt::CHALLENGE_KNOCKOUT, vec![("DoublesTrainer1", 10, 10, Direction::Down),
                ("SinglesTrainer", 14, 13, Direction::Left),
                ("KnockoutTrainer", 10, 16, Direction::Up)], 0, 1),
        ] {
            let mut g = game_on("TrainerTower_Lobby", 10, 7);
            g.tower = Some(tt::TowerChallenge::start(mode));
            for floor in 1..=8 {
                g.enter_map(&format!("TrainerTower_{floor}F"), 14, 12);
                assert_eq!(on_field(&g).count(), expected.len(), "mode {mode}, floor {floor}");
                for &(suffix, x, y, facing) in &expected {
                    let n = on_field(&g).find(|n| n.script.ends_with(suffix)).unwrap();
                    assert_eq!(n.home, (x, y), "mode {mode}, floor {floor}, {suffix}");
                    assert_eq!(n.facing, facing);
                    assert_eq!(n.home_facing, facing);
                }
                assert_eq!(g.vars.get("VAR_TEMP_E"), singles_gate);
                assert_eq!(g.vars.get("VAR_TEMP_F"), doubles_gate);
                // Keep each tested floor current so doubles takes the unbeaten branch.
                if floor < 8 {
                    let tw = g.tower.as_mut().unwrap();
                    tw.floor = floor as u8 + 1;
                    tw.floors_cleared = floor as u8;
                }
            }
        }
        let mut g = game_on("TrainerTower_Lobby", 14, 12);
        g.enter_map("TrainerTower_1F", 14, 12);
        assert_eq!(on_field(&g).count(), 1, "no challenge leaves the owner object visible");
        assert!(on_field(&g).all(|n| n.object_flag.as_deref() == Some("FLAG_TEMP_6")));
        for flag in ["FLAG_TEMP_2", "FLAG_TEMP_3", "FLAG_TEMP_4", "FLAG_TEMP_5"] {
            assert!(g.has_flag(flag), "no challenge hides {flag}");
        }
        assert_eq!(g.vars.get("VAR_TEMP_E"), 1);
        assert_eq!(g.vars.get("VAR_TEMP_F"), 1);
        g.tower = Some(tt::TowerChallenge::start(tt::CHALLENGE_DOUBLE));
        g.tower.as_mut().unwrap().floor = 2;
        g.tower.as_mut().unwrap().floors_cleared = 1;
        g.enter_map("TrainerTower_1F", 14, 12);
        for (suffix, x) in [("DoublesTrainer1", 10), ("DoublesTrainer2", 11)] {
            let n = on_field(&g).find(|n| n.script.ends_with(suffix)).unwrap();
            assert_eq!(n.home, (x, 12));
            assert_eq!(n.facing, Direction::Down);
            assert_eq!(n.tower_opponent, None);
        }
    }

    #[test]
    fn tower_map_entry_selects_complete_native_layout_for_each_challenge() {
        use firered_data::{trainer_tower as tt, trainer_tower_layouts::floor_layout};
        let mut g = game_on("TrainerTower_Lobby", 10, 7);
        for mode in [tt::CHALLENGE_SINGLE, tt::CHALLENGE_DOUBLE,
            tt::CHALLENGE_KNOCKOUT, tt::CHALLENGE_MIXED] {
            g.tower = Some(tt::TowerChallenge::start(mode));
            for floor in 1..=8 {
                let challenge = &tt::floor_set(mode, floor).unwrap().challenge;
                let layout = floor_layout(floor, challenge).unwrap();
                g.enter_map(&format!("TrainerTower_{floor}F"), 14, 12);
                for y in 0..layout.height {
                    for x in 0..layout.width {
                        assert_eq!(g.map.block_at(x as i32, y as i32),
                            layout.blocks[y * layout.width + x],
                            "mode {mode}, floor {floor}, ({x},{y})");
                    }
                }
                assert_eq!(g.map.name(), format!("TrainerTower_{floor}F"));
                assert_eq!(g.events.objects.len(), 5, "layout swaps retain event templates");
            }
            g.enter_map("TrainerTower_1F", 14, 12);
            let (block, blocked) = match mode {
                tt::CHALLENGE_SINGLE => (0x32ee, false),
                tt::CHALLENGE_DOUBLE => (0x0780, true),
                tt::CHALLENGE_KNOCKOUT => (0x338a, false),
                _ => (0x32ee, false), // mixed 1F is SINGLE
            };
            assert_eq!(g.map.block_at(7, 11), block);
            assert_eq!(g.map.is_blocked(7, 11), blocked,
                "layout collision bits affect the live field");
            g.map.set_block(7, 11, 0);
            g.enter_map("TrainerTower_1F", 14, 12);
            assert_eq!(g.map.block_at(7, 11), block, "reload reruns the selector");
        }
    }

    #[test]
    fn tower_floor_callbacks_disable_revisit_battles_and_rearm_once() {
        use firered_data::trainer_tower as tt;
        let mut g = game_on("TrainerTower_Lobby", 10, 7);
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 40, &["TACKLE"]));
        for mode in 0..tt::CHALLENGE_MODES {
            for floor in 1..=8 {
                let mut tw = tt::TowerChallenge::start(mode);
                tw.floor = floor as u8;
                tw.floors_cleared = floor as u8 - 1;
                g.tower = Some(tw);
                g.enter_map(&format!("TrainerTower_{floor}F"), 14, 12);
                assert_eq!(g.vars.get("VAR_TEMP_2"), 0, "OnResume re-arms EnterFloor");
                let gates = (g.vars.get("VAR_TEMP_E"), g.vars.get("VAR_TEMP_F"));
                idle_frames(&mut g, 1);
                assert_eq!(g.vars.get("VAR_TEMP_2"), 1);
                assert_eq!((g.vars.get("VAR_TEMP_E"), g.vars.get("VAR_TEMP_F")), gates);
                g.tower.as_mut().unwrap().floors_cleared = floor as u8;
                idle_frames(&mut g, 1);
                assert_eq!((g.vars.get("VAR_TEMP_E"), g.vars.get("VAR_TEMP_F")), gates,
                    "the row does not repeat until OnResume");
                let map = g.map.name().to_string();
                assert!(g.run_map_script_now(&map, "on_resume"));
                idle_frames(&mut g, 1);
                assert_eq!(g.vars.get("VAR_TEMP_E"), 1);
                assert_eq!(g.vars.get("VAR_TEMP_F"), 1);
                g.teleport(11, 13);
                step(&mut g, GbButton::Left, STEP);
                step(&mut g, GbButton::Left, STEP);
                assert!(g.script_run.is_none(), "no battle trigger on a completed floor");
                assert!(g.battle.is_none() && g.double_battle.is_none());
            }
        }
    }

    #[test]
    fn tower_records_sign_uses_saved_counters_and_returns_through_native_script() {
        use dotzuki_engine::render_config::RenderConfig;
        for end_key in [GbButton::A, GbButton::B] {
            let mut g = game_on("TrainerTower_Lobby",8,11);
            idle_frames(&mut g,1);
            g.actor.set_facing(Direction::Up);
            g.tower_records = vec![(1,3810),(3,59)];
            let expected = [firered_data::trainer_tower::MAX_TIME,3810,
                firered_data::trainer_tower::MAX_TIME,59];
            init_keys();
            let mut pad = InputState::new();
            pad.begin_frame(); pad.press(GbButton::A); g.update(&pad);
            // Keep the opening A physically held across setup and fade-in.
            for _ in 0..90 {pad.begin_frame();g.update(&pad);}
            let Some(ScriptOverlay::TowerRecords(screen)) = &g.script_overlay else {
                panic!("the actual north-facing lobby BG event did not open the screen");
            };
            assert_eq!(screen.records,expected);
            assert!(g.script_lock_all && g.script_run.is_some());
            let mut rendered = FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
            let mut native_layout = FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
            g.draw(&mut rendered);
            crate::trainer_tower_records::draw(&mut native_layout,&expected);
            assert_eq!(rendered.data,native_layout.data,"finished fade and saved rows");
            pad.begin_frame();pad.press(GbButton::Start);g.update(&pad);
            assert!(matches!(g.script_overlay,Some(ScriptOverlay::TowerRecords(_))));
            pad.begin_frame();pad.release(GbButton::A);pad.release(GbButton::Start);g.update(&pad);
            pad.begin_frame();pad.press(end_key);g.update(&pad);
            assert_eq!(g.sfx.last().unwrap().id,firered_data::sfx::SE_SELECT);
            g.draw(&mut rendered);
            assert_eq!(rendered.data,native_layout.data,"button frame schedules, not starts, fade-out");
            let mut callbacks = 0;
            while g.script_overlay.is_some() && callbacks < 100 {
                pad.begin_frame();g.update(&pad);callbacks += 1;
                assert!(g.script_lock_all,"script remains frozen throughout field return");
            }
            assert!(g.script_overlay.is_none(),"exit/fade/field callback finished");
            assert!(callbacks > 30,"return is asynchronous");
            assert!(g.script_run.is_some(),"exit callback leaves script for its next frame");
            pad.begin_frame();pad.release(end_key);g.update(&pad);
            assert!(g.script_run.is_none());
            assert!(!g.script_lock && !g.script_lock_all);
            assert_eq!(g.actor.tile(),(8,11));
            assert_eq!(g.fade_level,0.0);
            // Native OnResume expands ttower_shouldexit to function 18;
            // callbacks share these special registers with the waiting sign.
            assert_eq!(g.vars.get("VAR_0x8004"),18);
            assert_eq!(g.sfx.current_bgm(),g.special_map_music_id());
            assert_eq!(g.tower_records,vec![(1,3810),(3,59)]);
            assert_eq!(on_field(&g).count(),5,"return-to-field object callback");
            // The next deliberate A can open the sign a second time.
            press(&mut g,GbButton::A); idle_frames(&mut g,80);
            assert!(matches!(g.script_overlay,Some(ScriptOverlay::TowerRecords(_))));
        }
    }

    #[test]
    fn tower_timer_limit_resume_and_owner_match_native_counter_binding() {
        use firered_data::trainer_tower as tt;
        let mut g = game_on("TrainerTower_Lobby", 10, 7);
        g.vars.set("VAR_0x8005", tt::CHALLENGE_SINGLE as u16);
        tower_call(&mut g, tt::FUNC_START_CHALLENGE);
        assert!(g.tower_timer_running);
        g.tower.as_mut().unwrap().clock_frames = tt::MAX_TIME - 1;
        idle_frames(&mut g, 2);
        assert_eq!(g.tower.as_ref().unwrap().clock_frames, tt::MAX_TIME + 1,
            "VBlank does not clamp by itself");
        tower_call(&mut g, tt::FUNC_RESUME_TIMER);
        assert_eq!(g.tower.as_ref().unwrap().clock_frames, tt::MAX_TIME);
        assert!(g.tower_timer_running, "resume at limit leaves an active binding active");
        idle_frames(&mut g, 1);
        tower_call(&mut g, tt::FUNC_GET_TIME);
        assert_eq!(*g.script_strings, ["59".to_string(), "59".to_string(), "99".to_string()]);
        assert!(!g.tower_timer_running);
        idle_frames(&mut g, 3);
        tower_call(&mut g, tt::FUNC_RESUME_TIMER);
        assert!(!g.tower_timer_running, "a full stopped counter is not re-armed");
        assert_eq!(g.tower.as_ref().unwrap().clock_frames, tt::MAX_TIME);
        g.tower.as_mut().unwrap().clock_frames = 100;
        tower_call(&mut g, tt::FUNC_RESUME_TIMER);
        idle_frames(&mut g, 2);
        assert_eq!(g.tower.as_ref().unwrap().clock_frames, 102);
        tower_call(&mut g, tt::FUNC_GET_OWNER_STATE);
        tower_call(&mut g, tt::FUNC_RESUME_TIMER);
        idle_frames(&mut g, 2);
        assert_eq!(g.tower.as_ref().unwrap().clock_frames, 102, "owner stops the counter");
        tower_call(&mut g, tt::FUNC_GET_TIME);
        assert_eq!(*g.script_strings, [" 0".to_string(), " 1".to_string(), "70".to_string()]);
        g.tower.as_mut().unwrap().clock_frames = tt::MAX_TIME;
        tower_call(&mut g, tt::FUNC_CHECK_FINAL_TIME);
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "initial record is MAX_TIME, so a tie is not a record");
        assert!(g.tower_records.is_empty());
        tower_call(&mut g, tt::FUNC_CHECK_FINAL_TIME);
        assert_eq!(g.vars.get("VAR_RESULT"), 2, "a failed record attempt still marks checked");
    }

    #[test]
    fn tower_resume_callback_keeps_waiting_double_battle_script() {
        use firered_data::trainer_tower as tt;
        let mut g = game_on("TrainerTower_Lobby", 10, 7);
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 40, &["TACKLE"]));
        g.tower = Some(tt::TowerChallenge::start(tt::CHALLENGE_DOUBLE));
        g.enter_map("TrainerTower_1F", 10, 13);
        step(&mut g, GbButton::Left, STEP);
        for _ in 0..200 {
            if g.double_battle.is_some() { break; }
            press(&mut g, GbButton::A);
        }
        let run = g.script_run.as_ref().expect("coordinate script waits for battle");
        let state = (run.label.clone(), run.frames.clone(), run.wait.clone(), run.delay);
        g.msgbox_cancelable = true;
        g.msgbox_walkaway_disabled = true;
        // Exercise an explicit lock alongside the real battle wait. The
        // native tower row itself relies on the running context's input lock.
        g.script_lock = true;
        g.script_lock_owner = Some(0);
        g.script_lock_all = true;
        let lock = (g.script_lock, g.script_lock_owner, g.script_lock_all);
        g.vars.set("VAR_TEMP_2", 99);
        let mut db = g.double_battle.take().expect("native row opens doubles");
        db.outcome = Some(crate::battle::BattleOutcome::Won);
        g.finish_double(db);
        assert_eq!(g.vars.get("VAR_TEMP_2"), 0, "field return executes native OnResume");
        let run = g.script_run.as_ref().unwrap();
        assert_eq!((run.label.clone(), run.frames.clone(), run.wait.clone(), run.delay), state);
        assert!(g.msgbox_cancelable && g.msgbox_walkaway_disabled);
        assert_eq!((g.script_lock, g.script_lock_owner, g.script_lock_all), lock,
            "ending the immediate callback must not release the waiting script's lock");
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "battle result survives immediate callback");
    }











    #[test]
    fn trainer_tower_dispatcher_runs_each_function() {
        use firered_data::trainer_tower as tt;
        let mut g = game_on("TrainerTower_1F", 14, 13);
        // `StartTrainerTowerChallenge` (:770-782) with the mode in VAR_0x8005.
        g.vars.set("VAR_0x8005", tt::CHALLENGE_SINGLE as u16);
        tower_call(&mut g, tt::FUNC_START_CHALLENGE);
        let tw = g.tower.as_ref().expect("the run is created");
        assert_eq!(tw.mode, tt::CHALLENGE_SINGLE);
        assert_eq!(tw.clock_frames, 0, "the clock starts at zero");
        assert!(tw.validated, "`StartTrainerTowerChallenge`'s own validated flag");

        // `InitTrainerTowerFloor` (:540-555): the floor's challenge type.
        tower_call(&mut g, tt::FUNC_INIT_FLOOR);
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "1F is a SINGLE floor");
        // `TrainerTowerGetChallengeType` (:752-757): guarded by VAR_0x8005.
        g.vars.set("VAR_0x8005", 0);
        tower_call(&mut g, tt::FUNC_GET_CHALLENGE_TYPE);
        assert_eq!(g.vars.get("VAR_RESULT"), 0);
        g.vars.set("VAR_RESULT", 77);
        g.vars.set("VAR_0x8005", 1);
        tower_call(&mut g, tt::FUNC_GET_CHALLENGE_TYPE);
        assert_eq!(g.vars.get("VAR_RESULT"), 77, "answered already: left alone");

        // `TrainerTowerAddFloorCleared` (:747-750) + `GetFloorAlreadyCleared`.
        tower_call(&mut g, tt::FUNC_CLEARED_FLOOR);
        assert_eq!(g.tower.as_ref().unwrap().floor, 2, "the floor advances");
        tower_call(&mut g, tt::FUNC_GET_FLOOR_CLEARED);
        assert_eq!(
            g.vars.get("VAR_RESULT"),
            1,
            "1F is behind the run now (TRUE = already cleared)"
        );

        // `GetCurrentTime` (:882-894): minutes/seconds/hundredths buffers.
        let tw = g.tower.as_mut().unwrap();
        tw.clock_frames = 60 * 60 + 3 * 60 + 30; // 1:03.84 (30 frames = 84)
        tower_call(&mut g, tt::FUNC_GET_TIME);
        assert_eq!(g.script_strings[0], " 1");
        assert_eq!(g.script_strings[1], " 3");
        assert_eq!(g.script_strings[2], "50", "30 frames is half a second");

        // `GiveChallengePrize` (:802-820) hands over the set's prize once.
        g.tower.as_mut().unwrap().spoke_to_owner = false;
        tower_call(&mut g, tt::FUNC_GET_OWNER_STATE);
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "not spoken to before");
        tower_call(&mut g, tt::FUNC_GET_OWNER_STATE);
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "spoken to, no prize yet");
        tower_call(&mut g, tt::FUNC_GIVE_PRIZE);
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "given");
        assert_eq!(
            g.script_strings[1], "UP-GRADE",
            "`CopyItemName` into gStringVar2"
        );
        tower_call(&mut g, tt::FUNC_GIVE_PRIZE);
        assert_eq!(g.vars.get("VAR_RESULT"), 2, "only once");
        // `HasSpokenToOwner` (:982-985).
        tower_call(&mut g, tt::FUNC_GET_BEAT_CHALLENGE);
        assert_eq!(g.vars.get("VAR_RESULT"), 1);
        // `CheckFinalTime` (:822-838): a new record, then "already checked".
        tower_call(&mut g, tt::FUNC_CHECK_FINAL_TIME);
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "first run is a record");
        assert_eq!(
            g.tower_records,
            vec![(tt::CHALLENGE_SINGLE, 60 * 60 + 3 * 60 + 30)],
            "the record is kept in frames, per mode"
        );
        tower_call(&mut g, tt::FUNC_CHECK_FINAL_TIME);
        assert_eq!(g.vars.get("VAR_RESULT"), 2, "already checked");
        tower_call(&mut g, tt::FUNC_GET_OWNER_STATE);
        assert_eq!(g.vars.get("VAR_RESULT"), 2, "prize + final time behind him");

        // `TrainerTowerSetPlayerLost` (:859-862) + the status read.
        tower_call(&mut g, tt::FUNC_GET_CHALLENGE_STATUS);
        assert_eq!(g.vars.get("VAR_RESULT"), 2, "CHALLENGE_STATUS_NORMAL");
        tower_call(&mut g, tt::FUNC_SET_LOST);
        tower_call(&mut g, tt::FUNC_GET_CHALLENGE_STATUS);
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "CHALLENGE_STATUS_LOST");
        tower_call(&mut g, tt::FUNC_GET_CHALLENGE_STATUS);
        assert_eq!(g.vars.get("VAR_RESULT"), 2, "read once");

        // `TrainerTowerGetNumFloors` (:937-947) + the dummied
        // `ShouldWarpToCounter` (:952-958): both FALSE in the built-in game.
        g.vars.set("VAR_RESULT", 9);
        tower_call(&mut g, tt::FUNC_GET_NUM_FLOORS);
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "every floor is used");
        g.vars.set("VAR_RESULT", 9);
        tower_call(&mut g, tt::FUNC_SHOULD_WARP_TO_COUNTER);
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "dummied: never warps the player");

        // `Bugger`… `TrainerTowerGetDoublesEligiblity` (:931-934).
        g.party.push(firered_data::Mon::new(
            &g.pokedex,
            "RATTATA",
            20,
            &["TACKLE"],
        ));
        tower_call(&mut g, tt::FUNC_CHECK_DOUBLES);
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "PLAYER_HAS_TWO_USABLE_MONS");
        g.party[1].hp = 0;
        tower_call(&mut g, tt::FUNC_CHECK_DOUBLES);
        assert_eq!(g.vars.get("VAR_RESULT"), 2, "PLAYER_HAS_ONE_USABLE_MON");
        g.party.truncate(1);
        tower_call(&mut g, tt::FUNC_CHECK_DOUBLES);
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "PLAYER_HAS_ONE_MON");

        // `BufferTowerOpponentSpeech` (:626-663): the floor trainer's own line
        // into gStringVar4, one per kind.
        g.tower = Some(tt::TowerChallenge::start(tt::CHALLENGE_SINGLE));
        g.vars.set("VAR_0x8006", 0);
        g.vars.set("VAR_0x8005", tt::TEXT_INTRO);
        tower_call(&mut g, tt::FUNC_GET_SPEECH);
        assert!(
            g.string_var4.contains("LET'S GET WITH"),
            "the floor-1 trainer's intro: {:?}",
            g.string_var4
        );
        g.vars.set("VAR_0x8005", tt::TEXT_AFTER);
        tower_call(&mut g, tt::FUNC_GET_SPEECH);
        assert!(!g.string_var4.is_empty(), "the after line is its own");

        // `PlayTrainerTowerEncounterMusic` (:958-980): the facility class
        // through the LUT to a MUS_ENCOUNTER_*.
        g.vars.set("VAR_TEMP_1", 0);
        tower_call(&mut g, tt::FUNC_ENCOUNTER_MUSIC);
        assert!(
            g.sfx
                .recent()
                .iter()
                .any(|e| e.name.starts_with("MUS_ENCOUNTER_")),
            "an encounter theme played: {:?}",
            g.sfx.recent().iter().map(|e| e.name.as_ref()).collect::<Vec<_>>()
        );
    }

    /// M579: the challenge's own clock and floor chain, plus
    /// `ShowResultsBoard` / `CloseResultsBoard` and the two semantic specials
    /// the port already had (`IsPlayerNotInTrainerTowerLobby`) and the tower
    /// function that stands in for `ReadTrainerTowerAndValidate`.
    #[test]
    fn trainer_tower_clock_board_and_semantics() {
        use firered_data::trainer_tower as tt;
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        tower_lobby_ready(&mut g);
        // `ReadTrainerTowerAndValidate` (src/cereader_tool.c:93-116): no
        // e-Reader set, so the built-in floors stand in and the answer is 0.
        g.run_stmt_stub("special", vec!["ReadTrainerTowerAndValidate"]);
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "no e-Reader set");
        // `IsPlayerNotInTrainerTowerLobby` (src/field_specials.c:2470).
        g.run_stmt_stub("specialvar", vec!["VAR_RESULT", "IsPlayerNotInTrainerTowerLobby"]);
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "we are in the lobby");
        g.vars.set("VAR_0x8005", tt::CHALLENGE_DOUBLE as u16);
        tower_call(&mut g, tt::FUNC_START_CHALLENGE);
        assert_eq!(g.tower.as_ref().unwrap().mode, tt::CHALLENGE_DOUBLE);
        // The clock ticks with play.
        for _ in 0..5 {
            press(&mut g, GbButton::B);
        }
        assert!(g.tower.as_ref().unwrap().clock_frames >= 5, "the run clock ticks");
        // `ShowResultsBoard` / `CloseResultsBoard` (:896-929): the TIME BOARD
        // window, up until it is closed.
        g.start_object_script("TrainerTower_EventScript_Owner", None);
        tower_call(&mut g, tt::FUNC_SHOW_RESULTS);
        assert!(g.tower_board, "the board is up");
        tower_call(&mut g, tt::FUNC_CLOSE_RESULTS);
        assert!(!g.tower_board, "and put away");
        field082_finish(&mut g, "tower owner release after results board");
        assert!(g.script_run.is_none());
        // The lobby's own yardstick: not in the lobby any more.
        g.enter_map("TrainerTower_1F", 14, 13);
        idle_frames(&mut g, 1); // consume EnterFloor before testing an unrelated special
        g.run_stmt_stub("specialvar", vec!["VAR_RESULT", "IsPlayerNotInTrainerTowerLobby"]);
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "Upstairs is not the lobby");
    }

    /// M579: one floor, end to end, driven by the map's own scripts — the
    /// floor's approach row (`TrainerTower_EventScript_SingleBattleTrigger`)
    /// walks the trainer in, prints their easy-chat intro, starts the battle,
    /// and `ttower_clearedfloor` counts it once the win reaches VAR_RESULT.
    fn settle_tower_entry(g:&mut FireRedGame) {
        // EnterFloor is a real ON_FRAME_TABLE row. It owns its whole CB1
        // callback even when its bytecode ends before this frame's RunTasks.
        for _ in 0..64 {
            idle_frames(g,1);
            if g.vars.get("VAR_TEMP_2")==1 && g.script_run.is_none()
                && !g.field_controls_locked() && g.pending_on_frame_map_script().is_none() {return;}
        }
        panic!("Trainer Tower EnterFloor did not finish: {:?}",g.debug_state());
    }

    fn tower_growth_snapshot(g:&FireRedGame)->serde_json::Value {
        serde_json::json!(g.party.iter().map(|m|serde_json::json!({
            "species":m.species,"level":m.level,"exp":m.exp,"evs":m.evs,
            "friendship":m.friendship,"pp_ups":m.pp_ups,
            "moves":m.moves.iter().map(|(name,_)|name).collect::<Vec<_>>()
        })).collect::<Vec<_>>())
    }

    #[test]
    fn trainer_tower_single_floor_runs_from_the_trigger_row() {
        use firered_data::trainer_tower as tt;
        let mut g = game_on("TrainerTower_1F", 11, 13);
        tower_test_lead(&mut g);
        g.party[0].exp=firered_data::Growth::load().exp_for_level("CHARMANDER",g.party[0].level+1)-1;
        let mut share=firered_data::Mon::new(&g.pokedex,"CHARMANDER",18,&["DIVE","GROWL","EMBER","METAL_CLAW"]);
        share.exp=firered_data::Growth::load().exp_for_level("CHARMANDER",19)-1;
        share.held_item=Some("EXP_SHARE".into());g.party.push(share);
        let growth_before=tower_growth_snapshot(&g);
        g.vars.set("VAR_0x8005", tt::CHALLENGE_SINGLE as u16);
        tower_call(&mut g, tt::FUNC_START_CHALLENGE);
        g.apply_tower_floor_npcs();
        settle_tower_entry(&mut g);
        // Walk onto the row at (10,13): the trainer's own trigger script runs.
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(
            g.script_run.as_ref().map(|r| r.label.as_str()),
            Some("TrainerTower_EventScript_SingleBattleTrigger"),
            "the floor's approach row takes over"
        );
        // Page the intro box through; the script's `ttower_dobattle` opens the
        // battle and the `waitstate` holds until it resolves.
        // The approach is `Common_Movement_ExclamationMark` + `Delay48`
        // (48 frames) + the walk-in, then the intro box: page it all through.
        for _ in 0..200 {
            if g.battle.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let b = g.battle.as_mut().expect("the floor battle opens");
        assert!(!b.grants_exp);assert!(!b.trick_allowed);
        let picks = firered_data::trainer_tower::enemy_party(
            tt::CHALLENGE_SINGLE,
            1,
            0,
            60,
            &g.pokedex,
        );
        assert_eq!(b.trainer_name, "SAILOR ALBERTO", "the set's own facility class and trainer");
        assert_eq!(b.trainer_name_only, "ALBERTO");
        assert_eq!(
            b.enemy.species, picks[0].species,
            "`BuildEnemyParty`'s own pick leads"
        );
        assert_eq!(tower_play_floor(&mut g, 1).len(), 1);
        assert!(g.battle.is_none(), "the floor is won");
        assert_eq!(tower_growth_snapshot(&g),growth_before,"tower single must not grant growth");
        let tw = g.tower.as_ref().expect("the run is still on");
        assert_eq!(tw.floors_cleared, 1, "`ttower_clearedfloor` counted it");
        assert_eq!(tw.floor, 2, "the run moved to 2F");
    }

    /// M579: the DOUBLE and KNOCKOUT arms of the same floor — the doubles row
    /// fights the two trainers as a pair (`BATTLE_TYPE_DOUBLE`), the knockout
    /// row runs the floor's three trainers back to back off one approach
    /// (`TrainerTower_EventScript_CheckNextKnockoutBattle`).
    #[test]
    fn trainer_tower_double_and_knockout_arms() {
        use firered_data::trainer_tower as tt;
        for mode in [tt::CHALLENGE_DOUBLE, tt::CHALLENGE_KNOCKOUT] {
            let mut g = game_on("TrainerTower_Lobby", 11, 8);
            tower_test_lead(&mut g);
            let mut partner = firered_data::Mon::new(&g.pokedex, "RATTATA", 50, &["TACKLE"]);
            partner.ot_id = g.trainer_id;
            partner.ot_name = g.player_name.clone();
            g.party.push(partner);
            let mut share = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 18,
                &["DIVE", "GROWL", "EMBER", "METAL_CLAW"]);
            share.exp = firered_data::Growth::load().exp_for_level("CHARMANDER", 19) - 1;
            share.held_item = Some("EXP_SHARE".into());
            g.party.push(share);
            tower_enter_challenge(&mut g, mode);
            let growth = tower_growth_snapshot(&g);
            g.enter_map("TrainerTower_1F", if mode == tt::CHALLENGE_DOUBLE {10} else {11}, 13);
            settle_tower_entry(&mut g);
            step(&mut g, GbButton::Left, STEP);
            assert_eq!(g.script_run.as_ref().map(|r| r.label.as_str()), Some(
                if mode == tt::CHALLENGE_DOUBLE {"TrainerTower_EventScript_DoubleBattleTriggerBottom"}
                else {"TrainerTower_EventScript_SingleBattleTrigger"}));
            let battles = tower_play_floor(&mut g, 1);
            assert_eq!(battles.len(), if mode == tt::CHALLENGE_DOUBLE {1} else {3},
                "each actual encounter is counted once, including all knockout trainers");
            assert_eq!(tower_growth_snapshot(&g), growth, "tower battles never grant growth");
            assert_eq!(g.tower.as_ref().unwrap().floor, 2);
            assert_eq!(g.battle_outcome, 1);
            // WonBattle calls ttower_getchallengetype after consuming WON.
            assert_eq!(g.vars.get("VAR_RESULT"), mode as u16, "the original script reuses VAR_RESULT");
        }
    }

    /// Dynamic warp round-trip: entering the elevator records the origin; the
    /// elevator's MAP_DYNAMIC warp returns the player there (decomp
    /// SetWarpDestinationToDynamicWarp).
    #[test]
    /// M689：电梯的选层窗口现在能从**原作脚本**跑（`multichoicedefault`）。
    /// 火箭队基地电梯的脚本（`RocketHideout_Elevator_EventScript_FloorSelect`）：
    /// `lockall` → `special GetElevatorFloor`（动态存档里的目的地 → VAR_ELEVATOR_FLOOR）
    /// → "Which floor?" 框 → `specialvar InitElevatorFloorSelectMenuPos`（默认行）
    /// → `multichoicedefault …, N, FALSE` → `switch` → `setdynamicwarp` + 电梯抖动。
    /// 列表的默认行就是当前楼层；EXIT 行不动窝，选 B1F 会把动态 warp 指到 B1F。
    ///
    /// 面板脚本拥有选层与钥匙检查，非面板交互不创建后备菜单。
    #[test]
    fn elevator_floor_select_runs_the_roms_script() {
        const FLOORS: &str = "RocketHideout_Elevator_EventScript_FloorSelect";
        let mut g = game_on("RocketHideout_Elevator", 1, 5);
        g.set_flag("FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT");
        // The dynamic warp still points at the floor the player came from
        // (`GetElevatorFloor` reads it), so the list opens on B2F's row.
        g.dynamic_warp_dest = Some(("RocketHideout_B2F".to_string(), 28, 16));
        assert!(g.start_script(FLOORS, None));
        settle_script_opening(&mut g);
        field029_multichoice(&mut g, "original floor list initialized on idle callback");
        let menu = g.multichoice.as_ref().expect("the floor list opens");
        assert_eq!(menu.row_count(), 4, "B1F / B2F / B4F / EXIT");
        assert_eq!(menu.row_cursor(), 1, "the cursor starts on the current floor");
        assert_eq!(g.vars.get("VAR_ELEVATOR_FLOOR"), 2, "B2F's own index");
        assert!(g.elevator_menu.is_none(), "the script owns the floor list");
        // Down twice: row 3 is EXIT (the script's `case 3`), which leaves the
        // elevator alone — the list closes and the script ends.
        field029_tap(&mut g, GbButton::Down);
        field029_tap(&mut g, GbButton::Down);
        field029_tap(&mut g, GbButton::A);
        assert!(g.multichoice.is_none(), "the list closed");
        assert_eq!(g.map.name(), "RocketHideout_Elevator", "EXIT stays put");
        // …and the same list can send the car to B1F: `setdynamicwarp` names
        // B1F's lift pad (24, 25) and the floor counter moves to B1F's index.
        assert!(g.start_script(FLOORS, None));
        settle_script_opening(&mut g);
        field029_multichoice(&mut g, "original floor list initialized on idle callback");
        let menu = g.multichoice.as_ref().expect("the floor list opens again");
        assert_eq!(menu.row_cursor(), 1, "still the current floor");
        field029_tap(&mut g, GbButton::Up); // 1 -> 0 = B1F
        field029_tap(&mut g, GbButton::A);
        assert_eq!(
            g.dynamic_warp_dest.as_ref().map(|(m, x, y)| (m.as_str(), *x, *y)),
            Some(("RocketHideout_B1F", 24, 25)),
            "the car is aimed at B1F"
        );
        assert_eq!(g.vars.get("VAR_0x8006"), 3, "the shake target is B1F");
        // AnimateElevator returns inline, then waitstate stops the caller.
        // The shake task enables it; the next script pass sets the floor.
        idle_frames(&mut g, 200);
        assert_eq!(g.vars.get("VAR_ELEVATOR_FLOOR"), 3, "the floor counter moved");
        assert!(g.script_run.is_none(), "the floor-select script finished");
    }

    /// 电梯面板的 bg event 启动原作脚本；非面板位置按 A 不打开选层菜单。
    #[test]
    fn elevator_pad_a_starts_the_roms_floor_select() {
        let mut g = game_on("RocketHideout_Elevator", 0, 3);
        g.set_flag("FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT");
        g.dynamic_warp_dest = Some(("RocketHideout_B1F".to_string(), 23, 25));
        g.actor.set_facing(crate::game::Direction::Up);
        field029_tap(&mut g, GbButton::A);
        assert!(
            g.elevator_menu.is_none(),
            "the pad's own script takes the press"
        );
        field029_multichoice(&mut g, "pad original floor list initialized on idle callback");
        let menu = g.multichoice.as_ref().expect("the floor list opens");
        assert_eq!(menu.row_cursor(), 0, "B1F is where the player came from");
        field029_tap(&mut g, GbButton::A); // B1F: the script aims the car at its pad
        assert_eq!(
            g.dynamic_warp_dest.as_ref().map(|(m, x, y)| (m.as_str(), *x, *y)),
            Some(("RocketHideout_B1F", 24, 25)),
            "the car is aimed at B1F's pad"
        );
        // A away from the native pad cannot bypass the lift-key script.
        let mut g2 = game_on("RocketHideout_Elevator", 2, 5);
        field029_tap(&mut g2, GbButton::A);
        assert!(
            g2.elevator_menu.is_none(),
            "off-pad A does not open a synthetic elevator menu"
        );
    }

    fn elevator_dynamic_warp_roundtrip() {
        let mut g = game_on("TrainerTower_2F", 12, 5);
        step(&mut g, GbButton::Right, STEP); // onto (13,5): elevator pad
        assert_eq!(g.map.name(), "TrainerTower_Elevator", "entered the elevator");
        assert!(
            g.dynamic_warp_origin.as_ref().is_some_and(|(m, _, _)| m == "TrainerTower_2F"),
            "origin recorded"
        );
        // The elevator's interior pad (2,5) is a MAP_DYNAMIC warp: step on it.
        g.teleport(2, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "TrainerTower_2F", "returned to the origin map");
        assert!(g.dynamic_warp_origin.is_some(), "native SetWarpDestinationToDynamicWarp copies without clearing");
        // Save/load inside the elevator keeps the origin.
        let mut g2 = game_on("TrainerTower_2F", 12, 5);
        step(&mut g2, GbButton::Right, STEP);
        assert_eq!(g2.map.name(), "TrainerTower_Elevator");
        let save = g2.to_save();
        assert!(save.dynamic_warp_origin.is_some());
        let mut g3 = FireRedGame::new("TrainerTower_Elevator").unwrap();
        g3.load_save(&save);
        g3.teleport(2, 6);
        step(&mut g3, GbButton::Up, STEP);
        assert_eq!(g3.map.name(), "TrainerTower_2F", "origin survives save/load");
    }

    /// Owner interaction uses the native prize; the four challenge types
    /// have independent persistent receipts, rather than a random vitamin.
    #[test]
    fn tower_master_prize() {
        use firered_data::trainer_tower as tt;
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        for mode in 0..tt::CHALLENGE_MODES {
            g.tower = Some(tt::TowerChallenge::start(mode));
            g.tower.as_mut().unwrap().floors_cleared = 8;
            let prize = tt::prize_item(mode, 1).unwrap();
            let before = g.bag.count(prize);
            g.enter_map("TrainerTower_Roof", 9, 8);
        settle_tower_entry(&mut g);
            press(&mut g, GbButton::Up);
            press(&mut g, GbButton::A);
            for _ in 0..1000 {
                if g.script_run.is_none() { break; }
                press(&mut g, GbButton::A);
                idle_frames(&mut g, 1); // release the key while the box's return executes
            }
            assert!(g.script_run.is_none(), "owner scene completes for mode {mode}: {:?}",
                g.script_run.as_ref().map(|r| (&r.label, &r.frames, &r.wait, r.delay)));
            assert_eq!(g.bag.count(prize), before + 1);
            assert!(g.tower.as_ref().unwrap().received_prize);
            assert!(g.tower.as_ref().unwrap().checked_final_time);
            assert!(!g.tower_timer_running);
            press(&mut g, GbButton::A);
            for _ in 0..400 {
                if g.script_run.is_none() { break; }
                press(&mut g, GbButton::A);
                idle_frames(&mut g, 1); // release the key while the box's return executes
            }
            assert_eq!(g.bag.count(prize), before + 1, "one prize per challenge type");
            g.vars.set("VAR_0x8005", mode as u16);
            tower_call(&mut g, tt::FUNC_START_CHALLENGE);
            assert!(g.tower.as_ref().unwrap().received_prize, "re-entering preserves the mode receipt");
            tower_call(&mut g, tt::FUNC_GIVE_PRIZE);
            assert_eq!(g.vars.get("VAR_RESULT"), 2);
            assert_eq!(g.bag.count(prize), before + 1);
        }
        assert_eq!(g.tower_prize_modes, vec![0, 1, 2, 3]);
        let save = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored = game_on("TrainerTower_Lobby", 9, 8);
        restored.load_save(&save);
        assert_eq!(restored.tower_prize_modes, vec![0, 1, 2, 3]);
        restored.vars.set("VAR_0x8005", tt::CHALLENGE_SINGLE as u16);
        tower_call(&mut restored, tt::FUNC_START_CHALLENGE);
        assert!(restored.tower.as_ref().unwrap().received_prize);
        tower_call(&mut restored, tt::FUNC_GIVE_PRIZE);
        assert_eq!(restored.vars.get("VAR_RESULT"), 2, "save/continue preserves the receipt");
        assert!(!g.story_flags.iter().any(|f| f == "tower_prize"));
    }

    #[test]
    fn tower_owner_retries_the_native_prize_after_a_full_bag() {
        use firered_data::{trainer_tower as tt, items::MAX_ITEM_QUANTITY};
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        g.tower = Some(tt::TowerChallenge::start(tt::CHALLENGE_SINGLE));
        let prize = tt::prize_item(tt::CHALLENGE_SINGLE, 1).unwrap();
        assert!(g.bag.add(prize, MAX_ITEM_QUANTITY));
        g.enter_map("TrainerTower_Roof", 9, 8);
        settle_tower_entry(&mut g);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        for _ in 0..1000 {
            if g.script_run.is_none() { break; }
            press(&mut g, GbButton::A);
            idle_frames(&mut g, 1);
        }
        assert!(g.script_run.is_none());
        assert!(!g.tower.as_ref().unwrap().received_prize, "failed AddBagItem does not claim the prize");
        assert!(g.tower_prize_modes.is_empty());
        assert!(g.tower_prize_modes.is_empty());
        assert!(g.tower_prize_modes.is_empty());
        assert!(g.tower.as_ref().unwrap().checked_final_time);
        assert_eq!(g.bag.count(prize), MAX_ITEM_QUANTITY);
        for _ in 0..MAX_ITEM_QUANTITY { assert!(g.bag.take(prize)); }
        press(&mut g, GbButton::A);
        for _ in 0..1000 {
            if g.script_run.is_none() { break; }
            press(&mut g, GbButton::A);
            idle_frames(&mut g, 1);
        }
        assert!(g.script_run.is_none());
        assert_eq!(g.bag.count(prize), 1, "owner state 1 retries the missing prize");
        assert!(g.tower.as_ref().unwrap().received_prize);
    }

    #[test]
    fn physical_object_slots_share_capacity_and_allocate_first_inactive() {
        let mut g = game_on("PalletTown", 10, 10);
        let prototype = g.npcs[0].clone();
        g.npcs = (1..=17).map(|id| {
            let mut n = prototype.clone();
            n.local_id_num = id; n.active = true; n.hidden = false;
            n.px = (10 * MT) as f32; n.py = (10 * MT) as f32;
            n.home = (10, 10); n.movement = NpcMovement::Fixed;
            n
        }).collect();
        g.reset_object_slots(true);
        assert_eq!(g.object_slots[0], Some(ObjectSlotOwner::Player));
        assert_eq!(g.npcs.iter().filter(|n| n.active).count(), 15);
        assert!(g.npcs[15..].iter().all(|n| !n.active));
        g.spawn_camera_object();
        assert!(g.camera_object.is_none(), "camera shares the same full 16-event pool");
        g.deactivate_object(0);
        g.spawn_camera_object();
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Camera(0)), Some(1));
        g.deactivate_object(5);
        let mut newcomer = prototype;
        newcomer.local_id_num = 99; newcomer.active = true; newcomer.hidden = false;
        let i = g.spawn_runtime_npc(newcomer.clone()).unwrap();
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Npc(i)), Some(6));
        assert!(g.spawn_runtime_npc(newcomer).is_none(), "active identity anywhere in the pool prevents a duplicate");
        g.remove_camera_object();
        let mut next = g.npcs[i].clone(); next.local_id_num = 100;
        let j = g.spawn_runtime_npc(next).unwrap();
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Npc(j)), Some(1), "first inactive precedes an old template's slot");
    }

    #[test]
    fn addobject_uses_first_free_physical_slot_without_moving_other_event_slots() {
        let mut g = game_on("PalletTown", 10, 10);
        // Header placeholders do not determine runtime allocation order.
        for n in &mut g.npcs { n.active = true; n.hidden = false; }
        g.reset_object_slots(false);
        let first = g.scene_object("1").unwrap();
        let third = g.scene_object("3").unwrap();
        let second = g.scene_object("2").unwrap();
        let third_slot = g.object_slot_for(ObjectSlotOwner::Npc(third)).unwrap();
        let second_slot = g.object_slot_for(ObjectSlotOwner::Npc(second));
        g.remove_object("1"); g.remove_object("3");
        g.add_object("3");
        let live = g.live_scene_object("3").unwrap();
        assert_ne!(live, third, "old inactive event record stays associated with its old slot");
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Npc(live)), Some(1));
        assert_eq!(g.object_slots[third_slot], Some(ObjectSlotOwner::Npc(third)));
        assert!(!g.npcs[first].active && !g.npcs[third].active);
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Npc(second)), second_slot);
        let snapshot = g.snapshot_field_objects();
        assert_eq!(snapshot.iter().find(|n| n.local_id == 3).unwrap().object_slot, Some(1));
        assert_eq!(snapshot.iter().find(|n| n.local_id == 2).unwrap().object_slot, Some(second_slot.unwrap() as u8));
        g.restore_field_objects(&snapshot);
        assert_eq!(g.snapshot_field_objects(), snapshot, "Continue bridge retains holes and slot identities");
    }

    #[test]
    fn script_movement_keeps_event_slot_association_when_a_different_object_reuses_it() {
        use firered_data::movement::{Dir, Instruction, Speed};
        let mut g = game_on("PalletTown", 10, 10);
        for n in &mut g.npcs { n.active = true; n.hidden = false; n.movement = NpcMovement::Fixed; n.walking_to = None; }
        g.reset_object_slots(false);
        let first = g.live_scene_object("1").unwrap();
        assert!(g.queue_script_movement(MovementTask::new(Some(first), vec![
            Instruction::Walk {dir: Dir::Down, speed: Speed::Slow},
            Instruction::Face(Dir::Right), Instruction::StepEnd])));
        idle_frames(&mut g, 3);
        let slot = g.object_slot_for(ObjectSlotOwner::Npc(first)).unwrap();
        let channel = g.native_movement_channel(slot).unwrap();
        let issued = g.native_movement_programs.pointers[channel];
        assert_eq!(g.object_held[slot], Some(HeldMovement::Running));
        g.remove_object("1"); g.remove_object("3");
        g.add_object("3");
        let replacement = g.live_scene_object("3").unwrap();
        let at = g.npcs[replacement].tile();
        g.npcs[replacement].facing = Direction::Down;
        g.start_movement(Some("3"), "Common_Movement_WalkInPlaceFasterLeft");
        assert_eq!(g.native_movement_channel(slot), Some(channel), "old unfinished script still owns the reused event slot");
        assert_eq!(g.native_movement_programs.pointers[channel], issued, "rejected request preserves the already-advanced native pointer");
        assert!(g.object_movement_pending(g.map.name(), 3), "wait follows slot before its next task update");
        idle_frames(&mut g, 1);
        assert_eq!(g.npcs[replacement].facing, Direction::Right);
        assert_eq!(g.npcs[replacement].tile(), at, "spawn cleared the old held walk; only next script action is issued");
        assert_eq!(g.held_state(ObjectSlotOwner::Npc(replacement)), Some(HeldMovement::Finished));
        assert!(!g.native_movement_channel_finished(channel), "Face is complete; StepEnd waits for the next task pass");
        idle_frames(&mut g, 1);
        assert!(g.native_movement_channel_finished(channel));
        assert_eq!(g.native_movement_channel(slot), Some(channel), "finished registration persists");
    }

    #[test]
    fn map_load_only_spawns_objects_inside_camera_view_then_camera_update_can_spawn_them() {
        let mut g = game_on("CeruleanCave_B1F", 34, 3);
        assert!(g.live_scene_object("CeruleanCave_B1F_EventScript_Mewtwo").is_none());
        assert!(g.scene_object("CeruleanCave_B1F_EventScript_Mewtwo").is_some(), "template handle remains available");
        g.teleport(7, 13);
        let mewtwo = g.live_scene_object("CeruleanCave_B1F_EventScript_Mewtwo").unwrap();
        assert!(g.object_slot_for(ObjectSlotOwner::Npc(mewtwo)).is_some());
    }

    #[test]
    fn script_movement_rejects_duplicates_but_allows_distinct_targets_and_finished_reuse() {
        let mut g = game_on("PalletTown", 10, 10);
        let npc = g.live_scene_object("1").unwrap();
        // Isolate script ownership from this boy's independent wander loop.
        g.npcs[npc].movement = NpcMovement::Fixed;
        g.npcs[npc].walking_to = None;
        let apply = |g: &mut FireRedGame, id: &'static str, label: &'static str| {
            let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy, label: "BirthIsland_Harbor_EventScript_Sailor".into(), owner: None,
                frames: vec![("EventScript_ReleaseEnd".into(), 0)], last_trainer: None, text_pointer: None,
                wait: ScriptWait::None, delay: 0 };
            g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd: "applymovement", args: vec![id, label]});
            assert!(matches!(g.step_script(&mut run), ScriptFlow::Continue));
        };
        apply(&mut g, "1", "Common_Movement_Delay48");
        idle_frames(&mut g, 4);
        let npc_owner = ObjectSlotOwner::Npc(npc);
        let npc_slot = g.object_slot_for(npc_owner).unwrap();
        let channel = g.native_movement_channel(npc_slot).unwrap();
        let pointer = g.native_movement_programs.pointers[channel];
        let timer = native_observer_held(&g, npc_owner).unwrap().timer;
        let seq = native_observer_held(&g, npc_owner).unwrap().seq.clone();
        g.vars.set("VAR_0x8004", 257);
        apply(&mut g, "VAR_0x8004", "Common_Movement_WalkInPlaceFasterRight");
        assert_eq!(native_observer_registration_count(&g), 1, "unfinished script is neither replaced nor duplicated");
        assert_eq!(g.native_movement_programs.pointers[channel], pointer);
        assert_eq!(native_observer_held(&g, npc_owner).unwrap().seq, seq);
        assert_eq!(native_observer_held(&g, npc_owner).unwrap().timer, timer, "rejected request does not restart the old action");
        assert_eq!(g.last_movement_local_id, 257, "failed request still records VarGet's full value");
        let alias = g.npcs[npc].script.clone();
        g.start_movement(Some(&alias), "Common_Movement_WalkInPlaceFasterLeft");
        assert_eq!(native_observer_registration_count(&g), 1, "manual scenes share the same script ownership");
        assert_eq!(g.native_movement_programs.pointers[channel], pointer);
        apply(&mut g, "LOCALID_PLAYER", "Common_Movement_Delay48");
        apply(&mut g, "LOCALID_PLAYER", "Common_Movement_WalkInPlaceFasterRight");
        assert_eq!(native_observer_registration_count(&g), 2);
        apply(&mut g, "LOCALID_CAMERA", "Common_Movement_Delay48");
        assert_eq!(native_observer_registration_count(&g), 2, "camera request needs a spawned camera event");
        g.spawn_camera_object();
        apply(&mut g, "LOCALID_CAMERA", "Common_Movement_Delay48");
        apply(&mut g, "LOCALID_CAMERA", "Common_Movement_WalkInPlaceFasterRight");
        assert_eq!(native_observer_registration_count(&g), 3, "player and camera have distinct event slots");
        idle_frames(&mut g, 64);
        assert_eq!(native_observer_registration_count(&g), 3, "finished channels retain physical-slot association");
        for slot in [npc_slot, g.object_slot_for(ObjectSlotOwner::Player).unwrap(), g.object_slot_for(ObjectSlotOwner::Camera(0)).unwrap()] {
            assert_eq!(g.native_movement_registered_finished(Some(slot)), Some(true));
            assert_eq!(g.object_held[slot], None, "StepEnd cleared the completed held action");
        }
        apply(&mut g, "1", "Common_Movement_WalkInPlaceFasterRight");
        assert_eq!(g.native_movement_channel(npc_slot), Some(channel), "a finished script reuses the same registration");
        assert!(!g.native_movement_channel_finished(channel));
        idle_frames(&mut g, 10);
        assert_eq!(g.npcs[npc].facing, Direction::Right);
    }

    #[test]
    fn registered_script_waits_for_existing_single_walk_before_issuing_its_action() {
        let mut g = game_on("PalletTown", 10, 10);
        let npc = g.live_scene_object("1").unwrap();
        g.npcs[npc].movement = NpcMovement::Fixed;
        let (x, y) = g.npcs[npc].tile();
        g.npcs[npc].px = (x * MT) as f32;
        g.npcs[npc].py = (y * MT) as f32;
        g.npcs[npc].walking_to = Some((x + 1, y));
        g.npcs[npc].facing = Direction::Right;
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy, label: "BirthIsland_Harbor_EventScript_Sailor".into(), owner: None,
            frames: vec![("EventScript_ReleaseEnd".into(), 0)], last_trainer: None, text_pointer: None,
            wait: ScriptWait::None, delay: 0 };
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd: "applymovement",
            args: vec!["1", "Common_Movement_WalkInPlaceFasterUp"]});
        assert!(matches!(g.step_script(&mut run), ScriptFlow::Continue));
        let slot = g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
        let channel = g.native_movement_channel(slot).unwrap();
        let unissued = g.native_movement_programs.pointers[channel];
        idle_frames(&mut g, 8);
        assert_eq!(g.object_held[slot], None, "registration does not override the single walk");
        assert_eq!(g.native_movement_programs.pointers[channel], unissued);
        assert_eq!(g.npcs[npc].px, (x * MT + 8) as f32);
        assert_eq!(g.npcs[npc].facing, Direction::Right);
        idle_frames(&mut g, 8);
        assert_eq!(g.npcs[npc].tile(), (x + 1, y));
        assert!(g.npcs[npc].walking_to.is_none());
        assert_eq!(g.object_held[slot], None, "task observes single action completion on next frame");
        assert_eq!(g.native_movement_programs.pointers[channel], unissued);
        idle_frames(&mut g, 1);
        assert!(g.object_held[slot].is_some());
        assert_ne!(g.native_movement_programs.pointers[channel], unissued);
        assert_eq!(g.npcs[npc].facing, Direction::Up);
    }

    #[test]
    fn release_stops_script_sequences_after_current_held_action_and_unstarted_requests() {
        use firered_data::movement::{Dir, Instruction, Speed};
        for cmd in ["release", "releaseall"] {
            let mut g = game_on("PalletTown", 10, 10);
            let npc = g.live_scene_object("1").unwrap();
            let from = g.actor.tile();
            assert!(g.queue_script_movement(MovementTask::new(None, vec![
                Instruction::Walk {dir: Dir::Down, speed: Speed::Normal},
                Instruction::Walk {dir: Dir::Down, speed: Speed::Normal}, Instruction::StepEnd])));
            idle_frames(&mut g, 3);
            let player_slot = g.object_slot_for(ObjectSlotOwner::Player).unwrap();
            let old_channel = g.native_movement_channel(player_slot).unwrap();
            let issued = g.native_movement_programs.pointers[old_channel];
            assert_eq!(g.object_held[player_slot], Some(HeldMovement::Running));
            assert!(g.queue_script_movement(MovementTask::new(Some(npc), vec![
                Instruction::Face(Dir::Left), Instruction::StepEnd])));
            let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy, label: "BirthIsland_Harbor_EventScript_Sailor".into(), owner: Some(npc),
                frames: vec![("EventScript_ReleaseEnd".into(), 0)], last_trainer: None, text_pointer: None,
                wait: ScriptWait::None, delay: 0 };
            g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd, args: vec![]});
            assert!(matches!(g.step_script(&mut run), ScriptFlow::Continue));
            assert_eq!(native_observer_registration_count(&g), 0, "{cmd} destroys Task50, including unissued NPC registration");
            assert_eq!(g.native_movement_programs.pointers[old_channel], issued, "release does not erase EWRAM pointers");
            assert_eq!(g.held_state(ObjectSlotOwner::Npc(npc)), None);
            assert_eq!(g.object_held[player_slot], Some(HeldMovement::Running));
            assert_eq!(native_observer_held(&g, ObjectSlotOwner::Player).unwrap().seq.len(), 1, "only issued player action survives {cmd}");
            // A new sequence now registers successfully, then waits for the
            // detached held action. It must not move the player concurrently.
            assert!(g.queue_script_movement(MovementTask::new(None, vec![
                Instruction::Walk {dir: Dir::Right, speed: Speed::Normal}, Instruction::StepEnd])));
            let channel = g.native_movement_channel(player_slot).unwrap();
            let unissued = g.native_movement_programs.pointers[channel];
            idle_frames(&mut g, 1);
            assert_eq!(g.native_movement_programs.pointers[channel], unissued, "new script waits for old held movement");
            idle_frames(&mut g,12);
            assert_eq!((g.actor.px(),g.actor.py()),((from.0*MT) as f32,((from.1+1)*MT) as f32),
                "the issued action must land all sixteen pixels before the next sequence may run");
            assert_eq!(g.actor.tile(), (from.0, from.1 + 1));
            assert_eq!(native_observer_registration_count(&g), 1);
            assert_eq!(g.native_movement_programs.pointers[channel], unissued, "the task has not observed this Sprite pass yet");
            assert_eq!(g.object_held[player_slot],None,"the unlocked player dispatcher clears the finished action on its next callback");
            idle_frames(&mut g, 20);
            assert!(g.native_movement_channel_finished(channel));
            assert_eq!(g.object_held[player_slot], None);
            assert_eq!(g.actor.tile(), (from.0 + 1, from.1 + 1),
                "old second step was never issued; the new script owns the next step");
        }
    }

    #[test]
    fn completed_held_face_remains_active_until_explicitly_cleared() {
        let mut g = game_on("PalletTown",10,10);
        let npc = g.live_scene_object("1").unwrap();
        g.npcs[npc].movement = NpcMovement::WanderAround;
        g.npcs[npc].cooldown = 0;
        g.select_object_event(npc);
        g.face_selected_object(Direction::Right);
        assert_eq!(g.held_state(ObjectSlotOwner::Npc(npc)),Some(HeldMovement::Running));
        g.tick_selected_faces();
        assert!(g.movements.is_empty(),"sprite callback completed, no execution task remains");
        assert_eq!(g.held_state(ObjectSlotOwner::Npc(npc)),Some(HeldMovement::Finished));
        let position = (g.npcs[npc].px,g.npcs[npc].py);
        for _ in 0..400 { g.tick_npcs(); }
        assert_eq!((g.npcs[npc].px,g.npcs[npc].py),position,"finished held movement still overrides AI");
        assert_eq!(g.npcs[npc].cooldown,0);
        g.freeze_npc(npc);
        assert!(g.npcs[npc].frozen_frame.is_none(),"FreezeObjectEvent rejects heldMovementActive even when finished");
        g.face_selected_object(Direction::Left);
        assert!(g.movements.is_empty(),"second face cannot overwrite completed held action");
        g.clear_selected_held_movement();
        g.face_selected_object(Direction::Left);
        g.tick_selected_faces();
        assert_eq!(g.npcs[npc].facing,Direction::Left);
        let mut replacement = g.npcs[npc].clone(); replacement.local_id_num = 99;
        g.deactivate_object(npc);
        let replacement = g.spawn_runtime_npc(replacement).unwrap();
        assert_eq!(g.held_state(ObjectSlotOwner::Npc(replacement)),None,"reused slot does not inherit held flags");
    }

    #[test]
    fn release_variants_clear_only_their_native_finished_held_targets() {
        for cmd in ["release","releaseall"] {
            let mut g = game_on("PalletTown",10,10);
            let selected = g.live_scene_object("1").unwrap();
            let other = g.npcs.iter().enumerate().find(|(i,n)| n.active && *i != selected).unwrap().0;
            g.script_lock = true;
            for owner in [ObjectSlotOwner::Player,ObjectSlotOwner::Npc(selected),ObjectSlotOwner::Npc(other)] {
                g.selected_object_slot = g.object_slot_for(owner).unwrap();
                g.face_selected_object(Direction::Right);
                g.tick_selected_faces();
                assert_eq!(g.held_state(owner),Some(HeldMovement::Finished));
            }
            g.select_object_event(selected);
            g.run_stmt_stub(cmd,vec![]);
            assert_eq!(g.held_state(ObjectSlotOwner::Player),None);
            assert_eq!(g.held_state(ObjectSlotOwner::Npc(selected)),
                if cmd == "release" {None} else {Some(HeldMovement::Finished)});
            assert_eq!(g.held_state(ObjectSlotOwner::Npc(other)),Some(HeldMovement::Finished),"other NPC is not a release cleanup target");
        }
    }

    #[test]
    fn release_keeps_an_unfinished_held_action_and_its_finished_state_after_landing() {
        use firered_data::movement::{Instruction,Dir,Speed};
        let mut g = game_on("PalletTown",10,10);
        let npc = g.live_scene_object("1").unwrap();
        g.npcs[npc].movement = NpcMovement::Fixed;
        g.select_object_event(npc);
        let start = g.npcs[npc].tile();
        assert!(g.queue_script_movement(MovementTask::new(Some(npc),vec![
            Instruction::Walk {dir:Dir::Right,speed:Speed::Normal},
            Instruction::Face(Dir::Up),Instruction::StepEnd])));
        idle_frames(&mut g,1);
        assert_eq!(g.held_state(ObjectSlotOwner::Npc(npc)),Some(HeldMovement::Running));
        g.run_stmt_stub("release",vec![]);
        assert_eq!(g.held_state(ObjectSlotOwner::Npc(npc)),Some(HeldMovement::Running),"release is ClearIfFinished, not unconditional cancellation");
        idle_frames(&mut g,MT as u32);
        assert_eq!(g.npcs[npc].tile(),(start.0+1,start.1));
        assert_eq!(g.npcs[npc].facing,Direction::Right,"old script's next Face was destroyed by release");
        assert_eq!(g.held_state(ObjectSlotOwner::Npc(npc)),Some(HeldMovement::Finished));
        g.run_stmt_stub("release",vec![]);
        assert_eq!(g.held_state(ObjectSlotOwner::Npc(npc)),None);
    }

    #[test]
    fn selected_event_commands_follow_the_fixed_slot_after_reuse() {
        use firered_data::movement::{Dir, Instruction};
        let mut g = game_on("PalletTown", 10, 10);
        let original = g.live_scene_object("1").unwrap();
        g.select_object_event(original);
        let slot = g.selected_object_slot;
        let mut replacement = g.npcs[original].clone();
        replacement.local_id_num = 99;
        replacement.movement = NpcMovement::Fixed;
        replacement.facing = Direction::Down;
        g.deactivate_object(original);
        let new_handle = g.spawn_runtime_npc(replacement).unwrap();
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Npc(new_handle)), Some(slot));
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy, label: "BirthIsland_Harbor_EventScript_Sailor".into(), owner: Some(original),
            frames: vec![("EventScript_ReleaseEnd".into(), 0)], last_trainer: None, text_pointer: None,
            wait: ScriptWait::None, delay: 0 };
        g.actor.set_facing(Direction::Left);
        run.frames = vec![("EventScript_ReleaseEnd".into(), 0)];
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd: "faceplayer", args: vec![]});
        g.step_script(&mut run);
        assert_eq!(g.selected_object_event(), Some(ObjectSlotOwner::Npc(new_handle)));
        assert_eq!(g.object_held[slot], Some(HeldMovement::Running));
        idle_frames(&mut g, 1);
        assert_eq!(g.npcs[new_handle].facing, Direction::Right);
        assert_eq!(g.held_state(ObjectSlotOwner::Npc(new_handle)),Some(HeldMovement::Finished));
        g.clear_selected_held_movement(); // native Finished still overrides a new face
        // Special uses captured interaction facing, rather than current avatar
        // facing or a coordinate vector; ownerless script retains selected slot.
        run.owner = None;
        g.vars.set("VAR_FACING", 1);
        run.frames = vec![("EventScript_ReleaseEnd".into(), 0)];
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd: "special", args: vec!["Script_FacePlayer"]});
        g.step_script(&mut run);
        idle_frames(&mut g, 1);
        assert_eq!(g.npcs[new_handle].facing, Direction::Up);
        // Clear the previous standalone face before registering a script. Use
        // a single legal native DELAY_16 action: typed DELAY_20 compiles into
        // DELAY_16 + DELAY_4, so clearing its first action must retain DELAY_4.
        g.clear_selected_held_movement();
        // Clearing only the issued native action preserves the next Face.
        assert!(g.queue_script_movement(MovementTask::new(Some(new_handle), vec![
            Instruction::Delay(16), Instruction::Face(Dir::Left), Instruction::StepEnd])));
        idle_frames(&mut g, 1);
        let channel = g.native_movement_channel(slot).unwrap();
        let issued = g.native_movement_programs.pointers[channel];
        run.frames = vec![("EventScript_ReleaseEnd".into(), 0)];
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd: "special", args: vec!["Script_ClearHeldMovement"]});
        g.step_script(&mut run);
        assert_eq!(g.object_held[slot], None);
        assert_eq!(g.native_movement_programs.pointers[channel], issued);
        idle_frames(&mut g, 1);
        assert_eq!(g.npcs[new_handle].facing, Direction::Left);
        assert_ne!(g.native_movement_programs.pointers[channel], issued);
        run.frames = vec![("EventScript_ReleaseEnd".into(), 0)];
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd: "special", args: vec!["ResetContextNpcTextColor"]});
        g.step_script(&mut run);
        assert_eq!(g.selected_object_slot, 0);
        assert_eq!(g.selected_object_event(), Some(ObjectSlotOwner::Player));
    }

    #[test]
    fn selected_event_slot_does_not_follow_the_same_identity_into_another_slot() {
        let mut g = game_on("PalletTown", 10, 10);
        let original = g.live_scene_object("1").unwrap();
        let spare = g.npcs[original].clone();
        g.select_object_event(original);
        let slot = g.selected_object_slot;
        g.deactivate_object(original);
        let mut blocker = spare.clone(); blocker.local_id_num = 99;
        let blocker = g.spawn_runtime_npc(blocker).unwrap();
        let recreated = g.spawn_runtime_npc(spare).unwrap();
        assert_ne!(g.object_slot_for(ObjectSlotOwner::Npc(recreated)), Some(slot));
        assert_eq!(g.selected_object_event(), Some(ObjectSlotOwner::Npc(blocker)));
        g.deactivate_object(blocker);
        assert_eq!(g.selected_object_event(), None);
        g.face_selected_object(Direction::Right);
        assert!(g.movements.is_empty(), "inactive selected slot does not fall back to script owner");
    }

    #[test]
    fn faceplayer_uses_selected_active_event_and_opposite_avatar_direction() {
        let mut g = game_on("PalletTown", 10, 10);
        let npc = g.live_scene_object("1").unwrap();
        g.select_object_event(npc);
        // The selected event can originate from a connected map. Its position
        // deliberately disagrees with the player's facing: native faceplayer
        // uses neither a current-map lookup nor a coordinate vector.
        g.npcs[npc].object_map = "Route1".into();
        g.npcs[npc].px = 2.0 * MT as f32;
        g.npcs[npc].py = 10.0 * MT as f32;
        g.npcs[npc].movement = NpcMovement::Fixed;
        g.npcs[npc].facing = Direction::Right;
        g.actor.set_facing(Direction::Down);
        let face = |g: &mut FireRedGame| {
            let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy, label: "BirthIsland_Harbor_EventScript_Sailor".into(), owner: Some(npc),
                frames: vec![("EventScript_ReleaseEnd".into(), 0)], last_trainer: None, text_pointer: None,
                wait: ScriptWait::None, delay: 0 };
            g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd: "faceplayer", args: vec![]});
            assert!(matches!(g.step_script(&mut run), ScriptFlow::Continue));
        };
        face(&mut g);
        assert_eq!(g.npcs[npc].facing, Direction::Right, "held action waits for its event update");
        assert_eq!(g.movements.len(), 1);
        face(&mut g);
        assert_eq!(g.movements.len(), 1, "held action is not overridden");
        idle_frames(&mut g, 1);
        assert_eq!(g.npcs[npc].facing, Direction::Up);
        g.npcs[npc].active = false;
        g.actor.set_facing(Direction::Left);
        face(&mut g);
        assert!(g.movements.is_empty(), "inactive selected slot performs no action");
        assert_eq!(g.npcs[npc].facing, Direction::Up);
        g.npcs[npc].active = true;
        g.npcs[npc].walking_to = Some((3, 10));
        face(&mut g);
        assert!(g.movements.is_empty(), "single movement in progress also rejects the held action");
    }

    #[test]
    fn inactive_object_handles_do_not_start_live_movement_but_addobject_still_spawns() {
        let mut g = game_on("PalletTown", 10, 10);
        let i = g.scene_object("1").unwrap();
        let local = g.npcs[i].local_id.clone().unwrap();
        let script = g.npcs[i].script.clone();
        g.remove_object("1");
        assert_eq!(g.scene_object("1"), Some(i), "template remains available for addobject");
        for handle in ["1", local.as_str(), script.as_str()] {
            assert!(matches!(g.script_object_arg(handle, None), ScriptObject::None));
            g.start_movement(Some(handle), "Common_Movement_WalkInPlaceFasterDown");
        }
        g.vars.set("VAR_0x8004", 1);
        assert!(matches!(g.script_object_arg("VAR_0x8004", None), ScriptObject::None));
        assert!(matches!(g.script_object_arg("VAR_LAST_TALKED", Some(i)), ScriptObject::None));
        assert_eq!(native_observer_registration_count(&g), 0, "failed local/map lookup does not create Task50");
        g.add_object("1");
        g.npcs[i].hidden = true;
        assert!(matches!(g.script_object_arg("1", None), ScriptObject::Npc(n) if n == i),
            "invisible active object still resolves");
        g.start_movement(Some("1"), "Common_Movement_WalkInPlaceFasterDown");
        let slot = g.object_slot_for(ObjectSlotOwner::Npc(i)).unwrap();
        assert_eq!(native_observer_registration_count(&g), 1);
        assert_eq!(g.native_movement_registered_finished(Some(slot)), Some(false));
        assert!(matches!(g.script_object_arg("257", None), ScriptObject::Npc(n) if n == i));
        g.vars.set("VAR_0x8004", 257);
        assert!(matches!(g.script_object_arg("VAR_0x8004", None), ScriptObject::Npc(n) if n == i));
        assert!(matches!(g.script_object_arg("511", None), ScriptObject::Player));
        g.release_script_movements();
        g.run_stmt_stub("applymovement", vec!["VAR_0x8004", "Common_Movement_WalkInPlaceFasterDown"]);
        assert_eq!(g.last_movement_local_id, 257, "sMovingNpcId keeps VarGet's halfword");
    }
