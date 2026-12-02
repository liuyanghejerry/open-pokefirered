use super::*;

impl FireRedGame {
    /// Maps whose own script table still loses to the hand-written scene
    /// (M586). The rows are the ROM's, and the data is compiled and runnable —
    /// what is missing is the *port side*: these scenes are reconstructions
    /// the data cannot replace yet (each entry says why), so the hand-written
    /// path stays the authority for them until that round.
    pub(super) const MAP_SCRIPTS_HAND_WRITTEN: &'static [(&'static str, &'static str)] = &[
        // M1082: the Dunsparce Tunnel left this table.  Its `OnTransition`
        // (`specialvar VAR_RESULT, IsNationalPokedexEnabled` →
        // `setmaplayoutindex LAYOUT_…_DUG_OUT` / `setobjectxyperm
        // LOCALID_PROSPECTOR, 6, 3`) used to disagree with the two port-side
        // writers, which read the port's post-game marker (`national_dex_ready`,
        // raised by the Hall of Fame) while the compiled row reads the ROM's
        // National-Dex pair.  M1081 made Oak's scene write the pair together
        // (`EnableNationalPokedex`), and M1082 moved both writers onto the same
        // `IsNationalPokedexEnabled` rule, so the compiled row can run: a save
        // past the league but not past Oak keeps the room undug on both paths.
        // M1065: the four Elite Four rooms left this table.  They were listed
        // as "banners are hand-written", but no hand-written scene exists —
        // what the block did was drop their whole map script family, and the
        // entry platform (5..7, 11..12) is collision=1 in the layout data (the
        // ROM's own `data/layouts/.../map.bin`): the ONLY way off it is the
        // `..._OnFrame` `EnterRoom` scene's `applymovement LOCALID_PLAYER,
        // Common_Movement_WalkUp5`, which walks the player five tiles up onto
        // the floor and then closes the entry behind them (data/scripts/
        // pokemon_league.inc:10-22).  With the tags blocked the player stood
        // on (6,12) and could not move at all, so the league was unreachable
        // in real play (the content regression warps straight into the rooms
        // and never walked, which is why the gap survived).  Every statement
        // the five tags use is wired: `applymovement`/`waitmovement` on the
        // player, `setmetatile` + `DrawWholeMapView`, `turnobject`,
        // `setworldmapflag`, `call_if_*`, and the `DoPokemonLeagueLightingEffect`
        // special (`start_league_lighting`).
        ("TrainerTower", "elevator callbacks retain their existing wiring"),
        // M1074: `OneIsland_PokemonCenter_1F` left this table.  Its whole map
        // script family was already runnable (on_load/on_transition/on_frame,
        // M688's `call_if_lt`); the one thing that had kept the *data* out was
        // Celio's object script being stuck behind `special SetPostgameFlags`
        // and `special InitRoamer`.  With both wired, the meet scene, the
        // Bill's-fact rows and the RUBY/SAPPHIRE chain all run from
        // `data/maps/OneIsland_PokemonCenter_1F/scripts.inc` — and Celio's
        // hand-written reconstruction (which contradicted the compiled scene)
        // is gone with them.  Its OnResume is `CableClub_OnResume`, still not
        // runnable (the link club's own `special InitUnionRoom`) — the same
        // skip every other Pokémon Center takes.
    ];
    /// Story-placement trainers that the map data leaves scriptless
    /// (script `0x0`): S.S. Anne rival Blue guards the captain's door and
    /// leaves after his defeat (FRLG story). Keyed by map + tile.
    /// Story warp bridges for maps whose entrance was never converted (the
    /// league lobby map is missing from the reference data): the plateau
    /// square's north gate enters Lorelei's room directly.
    pub(super) const STORY_WARPS: &[(&str, i32, i32, &str, i32, i32)] = &[
        ("IndigoPlateau_Exterior", 11, 1, "PokemonLeague_LoreleisRoom", 6, 12),
    ];
    pub(super) const STORY_TRAINERS: &[(&str, i32, i32, &str, Direction, u8)] = &[
        // The ship rival (scriptless object) stands on the captain's door
        // facing a wall; in FRLG his challenge steps you as you climb the
        // cabin stairs — face him down the approach corridor.
        //
        // M1067: the League champion left this table.  Blue's own battle is
        // the **room's** scene, not an object's (`PokemonLeague_ChampionsRoom_
        // OnFrame` → `..._EventScript_EnterRoom`: the walk-in, the intro box
        // and `trainerbattle_no_intro` on the starter-matched team), and that
        // whole label was held out of the runnable set by one unimplemented
        // `special GetStarterSpecies` — the hand-written binding below stood in
        // for it.  With the special in place the data path runs the room the
        // cartridge's way: the walk-in off the warp tile, the intro, the fight,
        // `setflag FLAG_DEFEATED_CHAMP`, OAK's scene and the warp into the Hall
        // of Fame.  Keeping both would double-fire (the binding's own `sight`
        // cone reaches (6,9)/(6,10) while the scene's walk-in crosses them) and
        // would fight the wrong team besides: the binding hard-codes
        // `CHAMPION_FIRST_CHARMANDER`, while the scene picks the team by
        // `VAR_STARTER_MON` (`..._EventScript_BattleCharmander` is the *player's*
        // Charmander, i.e. Blue's SQUIRTLE).
        // B4F Giovanni is a talk-only, TRAINER_TYPE_NONE object. His
        // compiled script owns the battle and the Scope/retreat scene.
        // Silph Co 11F Giovanni (scriptless): his walk-on trigger tiles are
        // (5,15)/(6,15) — face him down that corridor to reproduce the scene.
        // Silph Co 7F rival (scriptless, trigger tiles (2,4)/(2,5) north of him).
        // Pokémon Tower 2F rival (scriptless, trigger tiles (16,6)/(17,5)
        // around his spot at (16,5); FRLG RivalTriggerDown/Right).
        // M1079: the Three Island bike gang left this table.  Its four rows
        // stood in for the town's own scene — the y=27 boss-intro row and the
        // y=26 four-fight row are the map's compiled coord events
        // (`ThreeIsland_EventScript_BikerBossIntroTrigger` /
        // `BattleBikersTrigger{Left,MidLeft,Mid,MidRight,Right}`), and with the
        // rows wired in `run_coord_script` the data runs the whole thing: the
        // walk-in, the intro boxes, the four `trainerbattle_no_intro`s, the
        // gang's `removeobject` sweep and `setvar VAR_MAP_SCENE_THREE_ISLAND,
        // 4`.  Keeping the bindings would double-fire it — the binding's own
        // talk row sits on the tile the scene's walk-in has to cross.
    ];
    /// Cinnabar Gym quiz doors (decomp EventScript_OpenDoor1-6): (quiz, tiles

    /// Cinnabar Gym quiz doors (decomp EventScript_OpenDoor1-6): (quiz, tiles
    /// (x, y, block)). Each door is a 2x3 wall block swapped for its floor
    /// variants plus one floor tile beside it; the script passes impassable
    /// 0 everywhere except door 4's retracted barrier, which stays solid.
    /// Metatiles from metatile_labels.h (WallLeftCorner 0x2C7, WallRightCorner
    /// 0x2C6, WallLeftEdge 0x2CF, WallRightEdge 0x2CE, ShadeFull 0x289,
    /// Floor 0x281, ShadeDiagonal 0x282, Wall_RetractedBarrier 0x2D1).
    pub(super) const CINNABAR_DOORS: &[(u8, &[(i32, i32, u16)])] = &[
        (1, &[(26, 8, 0x2C7), (27, 8, 0x2C6), (26, 9, 0x2CF), (27, 9, 0x2CE),
              (26, 10, 0x289), (27, 10, 0x281), (28, 10, 0x282)]),
        (2, &[(17, 8, 0x2C7), (18, 8, 0x2C6), (17, 9, 0x2CF), (18, 9, 0x2CE),
              (17, 10, 0x289), (18, 10, 0x281), (19, 10, 0x282)]),
        (3, &[(17, 15, 0x2C7), (18, 15, 0x2C6), (17, 16, 0x2CF), (18, 16, 0x2CE),
              (17, 17, 0x289), (18, 17, 0x281), (19, 17, 0x282)]),
        (4, &[(11, 21, 0x2D1 | (1 << 10)), (11, 22, 0x289), (11, 23, 0x281)]),
        (5, &[(5, 16, 0x2C7), (6, 16, 0x2C6), (5, 17, 0x2CF), (6, 17, 0x2CE),
              (5, 18, 0x289), (6, 18, 0x281), (7, 18, 0x282)]),
        (6, &[(5, 8, 0x2C7), (6, 8, 0x2C6), (5, 9, 0x2CF), (6, 9, 0x2CE),
              (5, 10, 0x289), (6, 10, 0x281), (7, 10, 0x282)]),
    ];
    /// The six gym trainers, in quiz order: a wrong answer hands the player
    /// to CINNABAR_TRAINERS[quiz - 1] (decomp QuizNIncorrect → Battle…), and
    /// beating them opens the same door (Defeated… → QuizNComplete).
    pub(super) const CINNABAR_TRAINERS: [&str; 6] = [
        "BURGLAR_QUINN",
        "SUPER_NERD_AVERY",
        "BURGLAR_RAMON",
        "SUPER_NERD_DEREK",
        "BURGLAR_DUSTY",
        "SUPER_NERD_ZAC",
    ];
    /// Victory Road floor switches (FRLG): a boulder landing on the
    /// MB_STRENGTH_BUTTON tile (HandleBoulderActivateVictoryRoadSwitch runs the
    /// coord-event script) swaps the RockBarrier metatiles for the open
    /// Floor_Ledge passage — a one-way drop-through shortcut (top lip is
    /// MB_IMPASSABLE_NORTH in the reference; our passage is two-way).
    /// (map, switch x/y, story flag, barrier tiles (x, y, closed, opened)).
    /// Route20 OnTransition (ResetSeafoamBouldersForB3F/B4F): crossing the sea
    /// route resets the boulder-drop chain while each current still runs —
    /// every lower-floor flagged boulder hides again, the top-floor pair (and
    /// B3F's four Strength boulders) return to their spawn tiles.
    pub(super) const SEAFOAM_RESET_SHOW: &[&str] = &[
        "FLAG_HIDE_SEAFOAM_1F_BOULDER_1",
        "FLAG_HIDE_SEAFOAM_1F_BOULDER_2",
    ];
    pub(super) const SEAFOAM_RESET_HIDE_B3F: &[&str] = &[
        "FLAG_HIDE_SEAFOAM_B1F_BOULDER_1",
        "FLAG_HIDE_SEAFOAM_B1F_BOULDER_2",
        "FLAG_HIDE_SEAFOAM_B2F_BOULDER_1",
        "FLAG_HIDE_SEAFOAM_B2F_BOULDER_2",
        "FLAG_HIDE_SEAFOAM_B3F_BOULDER_1",
        "FLAG_HIDE_SEAFOAM_B3F_BOULDER_2",
    ];
    pub(super) const SEAFOAM_RESET_HIDE_B4F: &[&str] = &[
        "FLAG_HIDE_SEAFOAM_B4F_BOULDER_1",
        "FLAG_HIDE_SEAFOAM_B4F_BOULDER_2",
    ];
    /// B3F's own four Strength boulders (BOULDER_3..6) come back on reset.
    pub(super) const SEAFOAM_RESET_SHOW_B3F_STRENGTH: &[&str] = &[
        "FLAG_HIDE_SEAFOAM_B3F_BOULDER_3",
        "FLAG_HIDE_SEAFOAM_B3F_BOULDER_4",
        "FLAG_HIDE_SEAFOAM_B3F_BOULDER_5",
        "FLAG_HIDE_SEAFOAM_B3F_BOULDER_6",
    ];
    /// Seafoam B3F/B4F current-stopped layout overrides (LAYOUT_*_
    /// CURRENT_STOPPED blockdata): the channel's animated current tiles
    /// become calm water once both drain boulders plug the floor above's
    /// holes. (x, y, stopped-layout block).
    pub(super) const SEAFOAM_B3F_CALM: &[(i32, i32, u16)] = &[
        (15, 5, 0x0720),
        (16, 5, 0x0721),
        (17, 5, 0x0721),
        (18, 5, 0x0726),
        (19, 5, 0x070D),
        (20, 5, 0x0725),
        (21, 5, 0x0717),
        (22, 5, 0x0717),
        (23, 5, 0x0717),
        (24, 5, 0x0722),
        (15, 6, 0x0723),
        (16, 6, 0x070D),
        (17, 6, 0x070D),
        (18, 6, 0x070D),
        (19, 6, 0x070D),
        (20, 6, 0x070F),
        (21, 6, 0x070F),
        (22, 6, 0x070F),
        (23, 6, 0x070D),
        (24, 6, 0x0724),
        (23, 7, 0x070D),
        (24, 7, 0x0724),
        (23, 8, 0x1328),
        (24, 8, 0x1329),
        (23, 9, 0x112A),
        (24, 9, 0x112C),
        (23, 10, 0x112A),
        (24, 10, 0x112C),
        (9, 11, 0x4357),
        (14, 11, 0x4358),
        (19, 11, 0x1120),
        (20, 11, 0x1123),
        (21, 11, 0x1123),
        (22, 11, 0x1123),
        (23, 11, 0x1131),
        (24, 11, 0x112C),
        (19, 12, 0x112A),
        (20, 12, 0x112B),
        (21, 12, 0x112B),
        (22, 12, 0x112B),
        (23, 12, 0x112B),
        (24, 12, 0x1130),
        (25, 12, 0x1123),
        (26, 12, 0x1123),
        (27, 12, 0x1123),
        (28, 12, 0x1121),
        (19, 13, 0x112A),
        (20, 13, 0x133A),
        (21, 13, 0x133A),
        (22, 13, 0x133A),
        (23, 13, 0x133A),
        (24, 13, 0x133A),
        (25, 13, 0x133A),
        (26, 13, 0x133A),
        (27, 13, 0x133A),
        (28, 13, 0x112C),
        (24, 14, 0x06FF),
        (25, 14, 0x133A),
        (26, 14, 0x133A),
        (27, 14, 0x06FE),
        (24, 15, 0x0733),
        (25, 15, 0x332C),
        (26, 15, 0x332C),
        (27, 15, 0x0732),
        (24, 16, 0x0733),
        (25, 16, 0x332D),
        (26, 16, 0x332D),
        (27, 16, 0x0732),
        (24, 17, 0x0735),
        (25, 17, 0x332D),
        (26, 17, 0x0727),
        (27, 17, 0x0734),
        (24, 18, 0x0737),
        (25, 18, 0x0727),
        (26, 18, 0x072D),
        (27, 18, 0x0736),
        (24, 19, 0x0733),
        (25, 19, 0x072E),
        (26, 19, 0x072F),
        (27, 19, 0x071F),
        (24, 20, 0x0733),
        (25, 20, 0x0730),
        (26, 20, 0x0731),
        (27, 20, 0x0732),
        (24, 21, 0x0733),
        (25, 21, 0x072E),
        (26, 21, 0x072F),
        (27, 21, 0x071F),
        (24, 22, 0x0733),
        (25, 22, 0x0730),
        (26, 22, 0x0731),
        (27, 22, 0x0732),
    ];
    pub(super) const SEAFOAM_B4F_CALM: &[(i32, i32, u16)] = &[
        (3, 1, 0x1120),
        (4, 1, 0x1123),
        (5, 1, 0x1121),
        (16, 1, 0x1120),
        (17, 1, 0x1123),
        (18, 1, 0x1123),
        (19, 1, 0x1121),
        (3, 2, 0x112A),
        (4, 2, 0x112B),
        (5, 2, 0x112C),
        (16, 2, 0x112A),
        (17, 2, 0x112B),
        (18, 2, 0x112B),
        (19, 2, 0x112C),
        (3, 3, 0x112A),
        (4, 3, 0x112B),
        (5, 3, 0x112C),
        (16, 3, 0x112A),
        (17, 3, 0x112B),
        (18, 3, 0x112B),
        (19, 3, 0x112C),
        (2, 4, 0x069A),
        (3, 4, 0x112A),
        (4, 4, 0x112B),
        (5, 4, 0x112C),
        (16, 4, 0x112A),
        (17, 4, 0x112B),
        (18, 4, 0x112B),
        (19, 4, 0x112C),
        (3, 5, 0x112A),
        (4, 5, 0x112B),
        (5, 5, 0x1130),
        (6, 5, 0x1123),
        (7, 5, 0x1123),
        (8, 5, 0x1123),
        (9, 5, 0x1123),
        (10, 5, 0x1123),
        (11, 5, 0x1123),
        (12, 5, 0x1123),
        (13, 5, 0x1123),
        (14, 5, 0x1123),
        (15, 5, 0x1123),
        (16, 5, 0x1131),
        (17, 5, 0x112B),
        (18, 5, 0x112B),
        (19, 5, 0x112C),
        (3, 6, 0x112A),
        (4, 6, 0x112B),
        (5, 6, 0x112B),
        (6, 6, 0x112B),
        (7, 6, 0x112B),
        (8, 6, 0x112B),
        (9, 6, 0x112B),
        (10, 6, 0x112B),
        (11, 6, 0x112B),
        (12, 6, 0x112B),
        (13, 6, 0x112B),
        (14, 6, 0x112B),
        (15, 6, 0x112B),
        (16, 6, 0x112B),
        (17, 6, 0x112B),
        (18, 6, 0x112B),
        (19, 6, 0x112C),
        (3, 7, 0x112A),
        (4, 7, 0x112B),
        (5, 7, 0x112B),
        (6, 7, 0x112B),
        (7, 7, 0x112B),
        (8, 7, 0x112B),
        (9, 7, 0x112B),
        (10, 7, 0x06FE),
        (1, 8, 0x069A),
        (3, 8, 0x112A),
        (4, 8, 0x112B),
        (5, 8, 0x112B),
        (6, 8, 0x112B),
        (7, 8, 0x112B),
        (8, 8, 0x112B),
        (9, 8, 0x112C),
        (3, 9, 0x112A),
        (4, 9, 0x112B),
        (5, 9, 0x112B),
        (6, 9, 0x112B),
        (7, 9, 0x112B),
        (8, 9, 0x112B),
        (9, 9, 0x112C),
        (3, 10, 0x112A),
        (4, 10, 0x112B),
        (5, 10, 0x112B),
        (6, 10, 0x112B),
        (7, 10, 0x112B),
        (8, 10, 0x112B),
        (9, 10, 0x112C),
        (3, 11, 0x112A),
        (4, 11, 0x112B),
        (5, 11, 0x112B),
        (6, 11, 0x112B),
        (7, 11, 0x112B),
        (8, 11, 0x112B),
        (9, 11, 0x112C),
        (3, 12, 0x112A),
        (4, 12, 0x112B),
        (5, 12, 0x112B),
        (6, 12, 0x112B),
        (7, 12, 0x112B),
        (8, 12, 0x112B),
        (9, 12, 0x112C),
        (3, 13, 0x112A),
        (4, 13, 0x112B),
        (5, 13, 0x112B),
        (6, 13, 0x112B),
        (7, 13, 0x112B),
        (8, 13, 0x112B),
        (9, 13, 0x1130),
        (10, 13, 0x1123),
        (11, 13, 0x1123),
        (12, 13, 0x1123),
        (13, 13, 0x1123),
        (14, 13, 0x1123),
        (15, 13, 0x1123),
        (16, 13, 0x1121),
        (3, 14, 0x112A),
        (4, 14, 0x112B),
        (5, 14, 0x112B),
        (6, 14, 0x112B),
        (7, 14, 0x112B),
        (8, 14, 0x112B),
        (9, 14, 0x112B),
        (10, 14, 0x112B),
        (11, 14, 0x112B),
        (12, 14, 0x112B),
        (13, 14, 0x112B),
        (14, 14, 0x112B),
        (15, 14, 0x112B),
        (16, 14, 0x112C),
        (3, 15, 0x112A),
        (4, 15, 0x112B),
        (5, 15, 0x112B),
        (6, 15, 0x112B),
        (7, 15, 0x112B),
        (8, 15, 0x112B),
        (9, 15, 0x112B),
        (10, 15, 0x112B),
        (11, 15, 0x112B),
        (12, 15, 0x112B),
        (13, 15, 0x112B),
        (14, 15, 0x112B),
        (15, 15, 0x112B),
        (16, 15, 0x112C),
        (3, 16, 0x112A),
        (4, 16, 0x112B),
        (5, 16, 0x112B),
        (6, 16, 0x112B),
        (7, 16, 0x112B),
        (8, 16, 0x112B),
        (9, 16, 0x112B),
        (10, 16, 0x112B),
        (11, 16, 0x112B),
        (12, 16, 0x112B),
        (13, 16, 0x112B),
        (14, 16, 0x112B),
        (15, 16, 0x112B),
        (16, 16, 0x112C),
        (7, 17, 0x06FF),
        (8, 17, 0x112B),
        (9, 17, 0x112B),
        (10, 17, 0x06FE),
        (8, 18, 0x132A),
        (9, 18, 0x132B),
        (8, 19, 0x0713),
        (9, 19, 0x0714),
        (35, 19, 0x0356),
        (8, 20, 0x0713),
        (9, 20, 0x0714),
        (8, 21, 0x0713),
        (9, 21, 0x0714),
    ];
    /// One-time story flag names written after key events (persisted).
    /// Saffron rockets leave / civilians return after the Silph Co 11F
    /// Giovanni defeat (decomp setflag FLAG_HIDE_SAFFRON_ROCKETS /
    /// clearflag FLAG_HIDE_SAFFRON_CIVILIANS).
    pub(super) const SAFFRON_ROCKETS_GONE: &str = "saffron_rockets_gone";
    /// `setvar VAR_MAP_SCENE_PEWTER_CITY_MUSEUM_1F, 1` (0x4061) — the ticket
    /// the entrance triggers are armed against
    /// (PewterCity_Museum_1F/scripts.inc:82); it lives in the var layer, not
    /// in a story flag.
    pub(super) const MUSEUM_TICKET_VAR: &str = "VAR_MAP_SCENE_PEWTER_CITY_MUSEUM_1F";
    /// The four fan-club members the Hall of Fame puts on the map
    /// (`FlagClear(FLAG_HIDE_SAFFRON_FAN_CLUB_*)`,
    /// trainer_fan_club.c:66-69). They start hidden, so `spawn_npcs` keeps
    /// them off until the club's game-clear latch is set.
    pub(super) const FAN_CLUB_HIDE_FLAGS: [&'static str; 4] = [
        "FLAG_HIDE_SAFFRON_FAN_CLUB_BLACK_BELT",
        "FLAG_HIDE_SAFFRON_FAN_CLUB_ROCKER",
        "FLAG_HIDE_SAFFRON_FAN_CLUB_WOMAN",
        "FLAG_HIDE_SAFFRON_FAN_CLUB_BEAUTY",
    ];
    /// The "not yet" flags a fresh save starts with: the subset of the
    /// reference's `EventScript_ResetAllMapFlags` list
    /// (`assets/flags.json`'s `new_game_set`) whose objects the port's own
    /// scenes do not place — they count on the map spawning them only once
    /// their story did. Every other flag of the 49 belongs to an object the
    /// port brings in by hand, so setting it here would hide that object from
    /// a scene that expects it (Oak in his lab, the museum guide, …).
    pub(super) const NEW_GAME_HIDDEN: &'static [&'static str] = &[
        // OAK waits in his lab until the PalletTown interception clears this
        // one (the port's own scene clears it: `start_intro`'s sibling paths).
        "FLAG_HIDE_OAK_IN_PALLET_TOWN",
        // The POKéMON-shaped BILL greets you first; the human one appears once
        // the Cell Separation System has run (`BillGiveSSTicket`).
        "FLAG_HIDE_BILL_HUMAN_SEA_COTTAGE",
        // Lostelle: in Berry Forest before the rescue, home afterwards.
        "FLAG_HIDE_TWO_ISLAND_GAME_CORNER_LOSTELLE",
        // Saffron: the civilians come back only after 11F's Giovanni falls.
        "FLAG_HIDE_SAFFRON_CIVILIANS",
        // Vermilion's Oak AIDE shows up once LT. SURGE has fallen
        // (VermilionCity_Gym/scripts.inc:225 `clearflag`).
        "FLAG_HIDE_VERMILION_CITY_OAKS_AIDE",
        // The four fan-club members the Hall of Fame puts on the map.
        "FLAG_HIDE_SAFFRON_FAN_CLUB_BLACK_BELT",
        "FLAG_HIDE_SAFFRON_FAN_CLUB_ROCKER",
        "FLAG_HIDE_SAFFRON_FAN_CLUB_WOMAN",
        "FLAG_HIDE_SAFFRON_FAN_CLUB_BEAUTY",
        // Lorelei's doll collection: `UpdateLoreleiDollCollection` clears one
        // per Hall-of-Fame milestone (`update_lorelei_dolls`).
        "FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL",
        "FLAG_HIDE_LORELEI_HOUSE_CHANSEY_DOLL",
        "FLAG_HIDE_LORELEIS_HOUSE_NIDORAN_F_DOLL",
        "FLAG_HIDE_LORELEI_HOUSE_JIGGLYPUFF_DOLL",
        "FLAG_HIDE_LORELEIS_HOUSE_NIDORAN_M_DOLL",
        "FLAG_HIDE_LORELEI_HOUSE_FEAROW_DOLL",
        "FLAG_HIDE_LORELEIS_HOUSE_PIDGEOT_DOLL",
        "FLAG_HIDE_LORELEIS_HOUSE_LAPRAS_DOLL",
    ];
    /// The three Game Corner gamblers: (script, coins handed over, the
    /// decomp's `FLAG_GOT_*_COINS_FROM_GAMBLER`). Each one pays once
    /// (`CeladonCity_GameCorner/scripts.inc`: Fisher 4-26, Scientist 45-67,
    /// Gentleman 69-91).
    pub(super) const GAMBLERS: &[(&str, u32, &str)] = &[
        ("CeladonCity_GameCorner_EventScript_Fisher", 10, "got_10_coins_from_gambler"),
        ("CeladonCity_GameCorner_EventScript_Scientist", 20, "got_20_coins_from_gambler"),
        ("CeladonCity_GameCorner_EventScript_Gentleman", 20, "got_20_coins_from_gambler_2"),
    ];
    /// Oak's AIDES hand a reward over once the POKéDEX holds enough species:
    /// (script, required owned, item, the decomp's FLAG_GOT_* marker, the
    /// EXPLAIN text printed on repeat visits). `REQUIRED_SEEN_MONS` is 10 at
    /// Route 2's east building (HM05), `REQUIRED_OWNED_MONS` 20 at Route 10
    /// (EVERSTONE) and `REQUIRED_CAUGHT_MONS` 30/40/50 at Routes 11/16/15
    /// (each map's scripts.inc:1).
    pub(super) const OAKS_AIDES: &[(&str, usize, &str, &str, &str)] = &[
        ("Route2_EastBuilding_EventScript_Aide", 10, "HM05", "FLAG_GOT_HM05",
         "HM05 contains the hidden move\nFLASH.\\pFLASH lights up even the darkest\nof caves and dungeons."),
        ("Route10_PokemonCenter_1F_EventScript_Aide", 20, "EVERSTONE",
         "FLAG_GOT_EVERSTONE_FROM_OAKS_AIDE",
         "Making POKéMON evolve certainly\ncan add to the POKéDEX.\\pHowever, at times, you may not\nwant a certain POKéMON to evolve.\\pIn that case, give the EVERSTONE\nto that POKéMON.\\pIt will prevent evolution according\nto the PROFESSOR."),
        ("Route11_EastEntrance_2F_EventScript_Aide", 30, "ITEMFINDER",
         "FLAG_GOT_ITEMFINDER",
         "There are items on the ground that\nmay be hidden from view.\\pUse the ITEMFINDER to detect any\nhidden items close to you.\\pThe machine is a bit limited.\nIt can't pinpoint item locations.\\pWhat it does is show the direction\nwhere the item is.\\pUse it to get your bearings, then\nsearch the suspect area by hand."),
        ("Route16_NorthEntrance_2F_EventScript_Aide", 40, "AMULET_COIN",
         "FLAG_GOT_AMULET_COIN_FROM_OAKS_AIDE",
         "An AMULET COIN is an item to be\nheld by a POKéMON.\\pIf the POKéMON appears in a winning\nbattle, you will earn more money."),
        ("Route15_WestEntrance_2F_EventScript_Aide", 50, "EXP_SHARE",
         "FLAG_GOT_EXP_SHARE_FROM_OAKS_AIDE",
         "EXP. SHARE is an item to be held\nby a POKéMON.\\pThe POKéMON will receive a share\nof the EXP. Points without having\\lto battle."),
    ];
    /// Gym leader defeat -> awarded TM (decomp FLAG_GOT_TM* per gym script;
    /// Giovanni grants no TM). The TM ids are the ones each gym's
    /// `…_EventScript_GiveTM<N>` hands over — Brock's is TM39, not TM01
    /// (PewterCity_Gym/scripts.inc:25-28) — with the leader's display name and
    /// the box printed just before the hand-over ("Wait! Take this with you."
    /// is Brock's alone, PewterCity_Gym/text.inc:34), then the received line
    /// `{PLAYER} received TM<N>\nfrom <LEADER>.` (PewterCity_Gym/text.inc:40,
    /// one per gym).
    /// Each gym's own `checkitemspace ITEM_TM<N>` failure label
    /// (`…_EventScript_NoRoomForTM<N>`) rides along as the fifth column.
    /// `(leader, TM, leader name, line, no-room label, the ROM's own flag)`.
    /// The flag is the `goto_if_unset` the leader's script gates its handout
    /// with (`FLAG_GOT_TM39_FROM_BROCK`, PewterCity_Gym/scripts.inc:7) — the
    /// hand-written copy below stands down once the executor has run that
    /// script itself (M588).
    pub(super) const LEADER_TMS: &[(&str, &str, &str, &str, &str, &str)] = &[
        ("LEADER_BROCK", "TM39", "BROCK", "Wait!\nTake this with you.\\p",
         "PewterCity_Gym_EventScript_NoRoomForTM39", "FLAG_GOT_TM39_FROM_BROCK"),
        ("LEADER_MISTY", "TM03", "MISTY", "",
         "CeruleanCity_Gym_EventScript_NoRoomForTM03", "FLAG_GOT_TM03_FROM_MISTY"),
        ("LEADER_LT_SURGE", "TM34", "LT. SURGE", "",
         "VermilionCity_Gym_EventScript_NoRoomForTM34", "FLAG_GOT_TM34_FROM_SURGE"),
        ("LEADER_ERIKA", "TM19", "ERIKA", "",
         "CeladonCity_Gym_EventScript_NoRoomForTM19", "FLAG_GOT_TM19_FROM_ERIKA"),
        ("LEADER_KOGA", "TM06", "KOGA", "",
         "FuchsiaCity_Gym_EventScript_NoRoomForTM06", "FLAG_GOT_TM06_FROM_KOGA"),
        ("LEADER_SABRINA", "TM04", "SABRINA", "",
         "SaffronCity_Gym_EventScript_NoRoomForTM04", "FLAG_GOT_TM04_FROM_SABRINA"),
        ("LEADER_BLAINE", "TM38", "BLAINE", "",
         "CinnabarIsland_Gym_EventScript_NoRoomForTM38", "FLAG_GOT_TM38_FROM_BLAINE"),
        ("LEADER_GIOVANNI", "TM26", "GIOVANNI", "",
         "ViridianCity_Gym_EventScript_NoRoomForTM26", "FLAG_GOT_TM26_FROM_GIOVANNI"),
    ];
    /// Lorelei's four-island doll collection: flag -> required Hall-of-Fame
    /// clears (FRLG UpdateLoreleiDollCollection thresholds).
    pub(super) const LORELEI_DOLLS: &[(&str, usize)] = &[
        ("FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL", 25),
        ("FLAG_HIDE_LORELEI_HOUSE_CHANSEY_DOLL", 50),
        ("FLAG_HIDE_LORELEIS_HOUSE_NIDORAN_F_DOLL", 75),
        ("FLAG_HIDE_LORELEI_HOUSE_JIGGLYPUFF_DOLL", 100),
        ("FLAG_HIDE_LORELEIS_HOUSE_NIDORAN_M_DOLL", 125),
        ("FLAG_HIDE_LORELEIS_HOUSE_FEAROW_DOLL", 150),
        ("FLAG_HIDE_LORELEIS_HOUSE_PIDGEOT_DOLL", 175),
        ("FLAG_HIDE_LORELEIS_HOUSE_LAPRAS_DOLL", 200),
    ];
    /// Move tutors (FRLG move_tutors.inc): script fragment -> taught move.
    /// Bounded to the free tutors; the Two Island mushroom tutor is skipped.
    pub(super) const TUTORS: &[(&str, &str)] = &[
        ("CounterTutor", "COUNTER"),
        ("SoftboiledTutor", "SOFT_BOILED"),
        ("MetronomeTutor", "METRONOME"),
        ("ThunderWaveTutor", "THUNDER_WAVE"),
        ("DreamEaterTutor", "DREAM_EATER"),
        ("SeismicTossTutor", "SEISMIC_TOSS"),
        ("MimicTutor", "MIMIC"),
    ];
    /// In-game trades (FRLG `sInGameTrades`): (npc script, wanted species,
    /// received species, held item). The received mon comes at the level of
    /// the mon you offer (decomp `CB2_InitInGameTrade`).
    pub(super) const TRADES: &[(&str, &str, &str, &str)] = &[
        ("CeruleanCity_House3_EventScript_Dontae", "POLIWHIRL", "JYNX", "NONE"),
        ("CinnabarIsland_PokemonLab_Lounge_EventScript_Clifton", "RAICHU", "ELECTRODE", "NONE"),
        ("CinnabarIsland_PokemonLab_Lounge_EventScript_Norma", "VENONAT", "TANGELA", "STARDUST"),
        ("Route18_EastEntrance_2F_EventScript_Haden", "GOLDUCK", "LICKITUNG", "NONE"),
        ("Route2_House_EventScript_Reyley", "ABRA", "MR_MIME", "NONE"),
        ("UndergroundPath_NorthEntrance_EventScript_Saige", "NIDORAN_M", "NIDORAN_F", "TINY_MUSHROOM"),
        ("Route11_EastEntrance_2F_EventScript_Turner", "NIDORINO", "NIDORINA", "NONE"),
        ("VermilionCity_House2_EventScript_Elyssa", "SPEAROW", "FARFETCHD", "STICK"),
    ];
    /// `gMovementDelaysMedium` (src/event_object_movement.c:679): the dock
    /// LOOK_AROUND, the two axis pairs of `MOVEMENT_TYPE_FACE_*_AND_*` and the
    /// wander trio wait between two turns — 32/64/96/128 frames.
    pub(super) const DELAYS_MEDIUM: [u32; 4] = [32, 64, 96, 128];
    /// `gMovementDelaysShort` (:681): the diagonals' and trios' own dock —
    /// 32/48/64/80 frames.
    pub(super) const DELAYS_SHORT: [u32; 4] = [32, 48, 64, 80];
}

/// The `FRIENDSHIP_EVENT_*` rows `AdjustFriendship` reads
/// (`include/constants/pokemon.h:215-224`, the delta table at
/// src/pokemon.c:1618-1630). Only the ones the port's field code raises.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum FriendshipEvent {
    /// `FRIENDSHIP_EVENT_MASSAGE` (Daisy's grooming).
    Massage,
    /// `FRIENDSHIP_EVENT_LEAGUE_BATTLE` (+3 / +2 / +1 on Gym Leader / Elite Four / Champion entry).
    LeagueBattle,
    FaintOutsideBattle,
    Walking,
    LearnTmHm,
    /// Successful PP UP / PP MAX: ITEM5_FRIENDSHIP_ALL (5, 3, 2).
    Vitamin,
}

impl FriendshipEvent {
    /// The delta for one friendship tier (0-99 / 100-199 / 200-255).
    pub(super) fn delta(self, level: usize) -> i32 {
        match self {
            FriendshipEvent::Massage => [3, 3, 3][level.min(2)],
            FriendshipEvent::LeagueBattle => [3, 2, 1][level.min(2)],
            FriendshipEvent::Walking => [1, 1, 1][level.min(2)],
            FriendshipEvent::LearnTmHm => [1, 1, 0][level.min(2)],
            FriendshipEvent::Vitamin => [5, 3, 2][level.min(2)],
            FriendshipEvent::FaintOutsideBattle => [-5, -5, -10][level.min(2)],
        }
    }
}

/// `GetStarterSpeciesById` (`src/field_specials.c:414-426`): what
/// `VAR_STARTER_MON`'s three values name (`include/constants/vars.h:98`).
pub(super) fn starter_species_by_id(id: u16) -> Option<&'static str> {
    match id {
        0 => Some("BULBASAUR"),
        1 => Some("SQUIRTLE"),
        2 => Some("CHARMANDER"),
        _ => None,
    }
}

/// The rival's starter (`PalletTown_ProfessorOaksLab_EventScript_RivalPicksStarter`
/// → the three-way pick at scripts.inc:1141-1180): he takes the type that beats
/// the player's.
pub(super) fn rival_counter_pick(species: &str) -> &'static str {
    match species {
        "BULBASAUR" => "CHARMANDER",
        "SQUIRTLE" => "BULBASAUR",
        _ => "SQUIRTLE",
    }
}

/// The place a field move's question names: the map's region-map section
/// (`GetMapNameGeneric(gStringVar1, mapHeader->regionMapSectionId)`,
/// src/party_menu.c:3943-3947), falling back to the map's own name for a map
/// the section table does not cover.
pub(super) fn place_of(map: &str) -> String {
    firered_data::region_map::native_section_name(map)
        .map(str::to_string)
        .unwrap_or_else(|| map.to_string())
}

/// FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES: both electric locks are open, so
/// the beams stay off and the can pair is never re-rolled again.
pub(super) const VERMILION_SOLVED_FLAG: &str = "found_both_vermilion_gym_switches";

/// The ROM's own spelling of the same state
/// (`FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES`): the trash-can scripts set it
/// (M580's compiled path), the port's hand-written puzzle sets the marker
/// above — either one means the beams are down for good.
pub(super) const VERMILION_ROM_SOLVED_FLAG: &str = "FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES";

/// Cinnabar Gym's shared quiz preamble
/// (CinnabarIsland_Gym_Text_PokemonQuizRules, verbatim).

/// SetVermilionTrashCans (field_specials.c:552): both lock ids start at the
/// same random can, then SWITCH2 becomes one of its grid neighbours. The
/// fifteen cans sit on a 5x3 grid (can n -> x = 1 + 2*((n-1) % 5),
/// y = 10 + 2*((n-1)/5)), so ±1 steps sideways and ±5 up/down — the RNG
/// bounds per case are the decomp's `Random() % n`.
pub(super) fn roll_vermilion_switches(rng: &mut EncounterRng) -> (u8, u8) {
    let first = rng.next(15) as i32 + 1;
    let step = match first {
        1 => [1, 5][rng.next(2) as usize],
        2..=4 => [1, 5, -1][rng.next(3) as usize],
        5 => [5, -1][rng.next(2) as usize],
        6 => [-5, 1, 5][rng.next(3) as usize],
        7..=9 => [-5, 1, 5, -1][rng.next(4) as usize],
        10 => [-5, 5, -1][rng.next(3) as usize],
        11 => [-5, 1][rng.next(2) as usize],
        12..=14 => [-5, 1, -1][rng.next(3) as usize],
        _ => [-5, -1][rng.next(2) as usize],
    };
    (first as u8, (first + step) as u8)
}

/// Apply Silph Co door tile edits for `map`: locked tiles write the barrier
/// blocks on entry unless the door's own flag is set (decomp OnLoad
/// `call_if_unset EventScript_Close*`, gated by FLAG_HIDE_SILPH_CO_5F_CARD_KEY).
// The Silph Co doors used to be painted here from `silph_doors.json`; since
// M586 the maps' own `OnLoad` scripts do it (`call_if_unset
// FLAG_SILPH_*_DOOR_*, EventScript_Close*Door*` → `setmetatile`,
// SilphCo_2F/scripts.inc:5-8) with the same flags and the same metatiles.

/// event_data.c:106-113 reads three independent save components.
pub(super) fn national_dex_enabled(magic: u8, story_flags: &[String], flags: &firered_data::flags::FlagSet,
    vars: &firered_data::vars::VarStore) -> bool {
    let flag = flags.get("FLAG_SYS_NATIONAL_DEX") == Some(true)
        || story_flags.iter().any(|f| matches!(f.as_str(),
            "FLAG_SYS_NATIONAL_DEX" | "hidden:FLAG_SYS_NATIONAL_DEX" | "sys_national_dex"));
    firered_data::pokedex_screen::NationalDexState {
        magic, var: vars.get("VAR_NATIONAL_DEX"), flag,
    }.enabled()
}
