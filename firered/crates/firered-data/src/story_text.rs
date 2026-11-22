//! Second (branch) lines: the `msgbox` a `goto_if_set` / `goto_if_eq` branch
//! reaches when the map's state has moved on. The map assets only carry the
//! script's **first** `msgbox`, so these are transcribed from the reference's
//! `data/maps/<Map>/text.inc` and checked byte-for-byte by
//! `scripts/verify_story_text.py` (which re-extracts them from the decomp).
//!
//! Each row is `(map script label, condition, decomp text label, text)`. The
//! condition names the port's equivalent of the decomp's flag/var test — see
//! [`crate::vars`] for the variable side. Lookups take the first matching row,
//! in table order.

use crate::items::Bag;
use crate::vars::VarStore;

/// The state a branch condition tests, in this port's terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cond {
    /// `defeated_trainers` holds this trainer id (decomp `FLAG_DEFEATED_*`).
    TrainerDefeated(&'static str),
    /// The story flag is set.
    FlagSet(&'static str),
    /// The story flag is not set.
    FlagUnset(&'static str),
    /// `VarGet(var) == n` (decomp `goto_if_eq VAR_x, n`).
    VarEq(&'static str, u16),
    /// `VarGet(var) >= n` (decomp `goto_if_ge VAR_x, n`).
    VarGe(&'static str, u16),
    /// The bag holds this item id (decomp `checkitem`); the port keys a few
    /// repeat lines on the item itself (HM02/HM03 and other Legacy rows).
    HasItem(&'static str),
    /// The bag does **not** hold this item (the inverse of [`Cond::HasItem`],
    /// for the `goto_if_unset FLAG_SYS_GOT_BERRY_POUCH` family the port keys
    /// on the pouch item).
    LacksItem(&'static str),
    /// `checkplayergender` came back MALE (`!FireRedGame::player_female`).
    /// The port's new-game intro never asks, so it is always the male branch
    /// these scripts take; female-only lines are not transcribed.
    PlayerMale,
}

/// What a condition is evaluated against.
pub struct CondCtx<'a> {
    pub story_flags: &'a [String],
    pub defeated_trainers: &'a [String],
    pub vars: &'a VarStore,
    pub bag: &'a Bag,
    /// What `checkplayergender` would answer.
    pub player_male: bool,
}

impl Cond {
    pub fn matches(&self, ctx: &CondCtx) -> bool {
        match *self {
            Cond::TrainerDefeated(t) => ctx.defeated_trainers.iter().any(|d| d == t),
            Cond::FlagSet(f) => ctx.story_flags.iter().any(|s| s == f),
            Cond::FlagUnset(f) => !ctx.story_flags.iter().any(|s| s == f),
            Cond::VarEq(v, n) => ctx.vars.get(v) == n,
            Cond::VarGe(v, n) => ctx.vars.get(v) >= n,
            Cond::HasItem(item) => ctx.bag.count(item) > 0,
            Cond::LacksItem(item) => ctx.bag.count(item) == 0,
            Cond::PlayerMale => ctx.player_male,
        }
    }
}

/// One branch line.
pub struct Branch {
    /// The map script that owns the line (the NPC/sign being talked to).
    pub script: &'static str,
    pub cond: Cond,
    /// The decomp's text label (`<Map>_Text_<Name>`), kept for auditing.
    pub label: &'static str,
    pub text: &'static str,
}

impl Branch {
    /// The line as this port's printer wants it: the decomp's `$` terminator
    /// dropped (`GameText` carries none) — `{PLAYER}`/`{RIVAL}` still expand
    /// through `Dialogue::with_names`.
    pub fn line(&self) -> &'static str {
        self.text.strip_suffix('$').unwrap_or(self.text)
    }
}

/// Every branch line this port knows how to reach.
pub static BRANCHES: &[Branch] = &[
    Branch {
        script: "PewterCity_Gym_EventScript_GymGuy",
        cond: Cond::TrainerDefeated("LEADER_BROCK"),
        label: "PewterCity_Gym_Text_YoureChampMaterial",
        text: "Just as I thought!\\nYou're POKéMON champ material!$",
    },
    Branch {
        script: "CeruleanCity_Gym_EventScript_GymGuy",
        cond: Cond::TrainerDefeated("LEADER_MISTY"),
        label: "CeruleanCity_Gym_Text_WeMakePrettyGoodTeam",
        text: "You beat MISTY!\\nSee, what'd I tell ya?\\pYou and me, kid, we make a pretty\\ndarn-good team!$",
    },
    Branch {
        script: "VermilionCity_Gym_EventScript_GymGuy",
        cond: Cond::TrainerDefeated("LEADER_LT_SURGE"),
        label: "VermilionCity_Gym_Text_GymGuyPostVictory",
        text: "Whew!\\nThat match was electric!$",
    },
    Branch {
        script: "CeladonCity_GameCorner_EventScript_GymGuy",
        cond: Cond::TrainerDefeated("LEADER_ERIKA"),
        label: "CeladonCity_GameCorner_Text_RareMonsForCoins",
        text: "They offer rare POKéMON that can\\nbe exchanged for your COINS.\\pBut, I just can't seem to win!$",
    },
    Branch {
        // …and without a BERRY POUCH he refuses to believe the player has
        // any BERRIES at all (`goto_if_unset FLAG_SYS_GOT_BERRY_POUCH`,
        // scripts.inc:10 — the port's pouch is the BERRY_POUCH item).
        script: "CeruleanCity_House5_EventScript_NoBerries",
        cond: Cond::LacksItem("BERRY_POUCH"),
        label: "CeruleanCity_House1_Text_WhyMustYouLieNoBerries",
        text: "Why must you lie to me?\\pHow many BERRIES do you have?\\nNot a one!$",
    },
    Branch {
        // The "any interest in BERRIES?" answer (`goto_if_eq VAR_RESULT, NO`,
        // scripts.inc:9; the port answers NO with VAR_RESULT 2).
        script: "CeruleanCity_House5_EventScript_NoInterestInBerries",
        cond: Cond::VarEq("VAR_RESULT", 2),
        label: "CeruleanCity_House1_Text_TakeInterestInAllSortsOfThings",
        text: "You have no interest in BERRIES?\\pYoung one, it's important to take an\\ninterest in all sorts of things.$",
    },
    Branch {
        script: "Route12_NorthEntrance_2F_EventScript_NoRoomForTM27",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "Route12_NorthEntrance_2F_Text_DontHaveRoomForThis",
        text: "You don't have room for this.$",
    },
    Branch {
        script: "PewterCity_Museum_1F_EventScript_NoRoomForOldAmber",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "PewterCity_Museum_1F_Text_DontHaveSpaceForThis",
        text: "You don't have space for this.$",
    },
    // ── M559 长尾：城镇/道路/设施里按进度换词的点位 ──────────────────────
    //
    // 都是玩家最常撞见的那些：博物馆讲解员的自问自答、琥珀研究员的老台词、
    // 火箭队电梯要钥匙、12 号路闸门的 TM27、联盟门口的守卫、华蓝民宅的换怪
    // 台词、24 号路的火箭队员、红莲实验室的"你又来了"、以及大木博士家的
    // Daisy（通关后能按摩）。
    Branch {
        script: "PewterCity_EventScript_MuseumGuide",
        cond: Cond::VarEq("VAR_RESULT", 2),
        label: "PewterCity_Text_ReallyYouHaveToGo",
        text: "Really?\\nYou absolutely have to go!$",
    },
    Branch {
        script: "PewterCity_EventScript_CheckedOutMuseum",
        cond: Cond::VarEq("VAR_RESULT", 1),
        label: "PewterCity_Text_WerentThoseFossilsAmazing",
        text: "Weren't those fossils from MT. MOON\\namazing?$",
    },
    Branch {
        script: "PewterCity_Museum_1F_EventScript_AlreadyGotOldAmber",
        cond: Cond::FlagSet("got_old_amber"),
        label: "PewterCity_Museum_1F_Text_GetOldAmberChecked",
        text: "Ssh!\\nGet the OLD AMBER checked!$",
    },
    Branch {
        script: "RocketHideout_Elevator_EventScript_NeedKey",
        cond: Cond::FlagUnset("got_lift_key"),
        label: "RocketHideout_Elevator_Text_AppearsToNeedAKey",
        text: "It appears to need a key.$",
    },
    Branch {
        script: "Route12_NorthEntrance_2F_EventScript_ExplainTM27",
        cond: Cond::FlagSet("got_tm27"),
        label: "Route12_NorthEntrance_2F_Text_ExplainTM27",
        text: "TM27 is a move called RETURN…\\pIf you treat your POKéMON good,\\nit will return your love by working\\lits hardest in battle.$",
    },
    Branch {
        script: "IndigoPlateau_PokemonCenter_1F_EventScript_DoorGuard",
        cond: Cond::FlagSet("national_dex_ready"),
        label: "IndigoPlateau_PokemonCenter_1F_Text_LoreleiIsAbsentClosedForTimeBeing",
        text: "I am so sorry, but you've wasted\\nyour time coming here.\\pLORELEI of the ELITE FOUR is\\nabsent, you see.\\pAs a result, the POKéMON LEAGUE is\\nclosed for the time being.$",
    },
    Branch {
        script: "VermilionCity_House2_EventScript_AlreadyTraded",
        cond: Cond::FlagSet("elyssa_traded"),
        label: "VermilionCity_House2_Text_HowIsMyOldMon",
        text: "How is my old {STR_VAR_2}?\\pMy {STR_VAR_1} is doing great!$",
    },
    Branch {
        script: "Route24_EventScript_RocketPostBattle",
        cond: Cond::VarEq("VAR_MAP_SCENE_ROUTE24", 1),
        label: "Route24_Text_YoudBecomeTopRocketLeader",
        text: "With your ability, you'd become\\na top leader in TEAM ROCKET.\\pCome on, think of the opportunity!\\nDon't let this chance go to waste.$",
    },
    Branch {
        script: "CinnabarIsland_PokemonLab_ExperimentRoom_EventScript_RevivedAllFossils",
        cond: Cond::VarEq("VAR_TEMP_1", 1),
        label: "CinnabarIsland_PokemonLab_ExperimentRoom_Text_YouComeAgain",
        text: "Aiyah!\\nYou come again!$",
    },
    Branch {
        script: "PalletTown_RivalsHouse_EventScript_GroomMon",
        cond: Cond::FlagSet("national_dex_ready"),
        label: "PalletTown_RivalsHouse_Text_LikeMeToGroomMon",
        text: "DAISY: Hi, {PLAYER}!\\nGood timing.\\pI'm about to have some tea.\\nWould you like to join me?\\pOh, but look.\\nYour POKéMON are a little dirty.\\pWould you like me to groom one?$",
    },
    Branch {
        script: "PalletTown_RivalsHouse_EventScript_DeclineGrooming",
        cond: Cond::VarEq("VAR_RESULT", 2),
        label: "PalletTown_RivalsHouse_Text_DontNeedAnyGrooming",
        text: "You don't need any grooming done?\\nOkay, we'll just have tea.$",
    },
    Branch {
        script: "PalletTown_RivalsHouse_EventScript_CantGroomEgg",
        cond: Cond::VarEq("VAR_TEMP_1", 3),
        label: "PalletTown_RivalsHouse_Text_CantGroomAnEgg",
        text: "Oh, sorry. I honestly can't\\ngroom an EGG.$",
    },
    // ── "There is no room in the BAG" ─────────────────────────────────────
    //
    // The scripts that hand an item over run `checkitemspace` first and jump
    // to their own refusal label when it answers FALSE (src/item.c:167-199
    // against the pocket capacities in include/constants/global.h:36-40). The
    // port asks the bag the same way and keeps `checkitemspace`'s FALSE in
    // VAR_RESULT, which is what these rows test.
    Branch {
        script: "VermilionCity_PokemonFanClub_EventScript_NoRoomForBikeVoucher",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "VermilionCity_PokemonFanClub_Text_MakeRoomForThis",
        text: "Make room for this!$",
    },
    Branch {
        script: "CeladonCity_DepartmentStore_Roof_EventScript_NoRoomForDrink",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "CeladonCity_DepartmentStore_Roof_Text_NoMoreRoomForStuff",
        text: "There's no more room for stuff!$",
    },
    Branch {
        script: "CeladonCity_DepartmentStore_Roof_EventScript_NoRoomForReward",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "CeladonCity_DepartmentStore_Roof_Text_DontHaveSpaceForThis",
        text: "You don't have space for this!$",
    },
    Branch {
        script: "SaffronCity_MrPsychicsHouse_EventScript_NoRoomForTM29",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "SaffronCity_MrPsychicsHouse_Text_YouveNoRoom",
        text: "Where do you plan to put this?\\nYou've no room.$",
    },
    Branch {
        script: "PewterCity_Gym_EventScript_NoRoomForTM39",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "PewterCity_Gym_Text_DontHaveRoomForThis",
        text: "You don't have room for this.$",
    },
    Branch {
        script: "CeruleanCity_Gym_EventScript_NoRoomForTM03",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "CeruleanCity_Gym_Text_BetterMakeRoomForThis",
        text: "You better make room for this!$",
    },
    Branch {
        script: "VermilionCity_Gym_EventScript_NoRoomForTM34",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "VermilionCity_Gym_Text_MakeRoomInYourBag",
        text: "Yo, kid, make room in your BAG!$",
    },
    Branch {
        script: "CeladonCity_Gym_EventScript_NoRoomForTM19",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "CeladonCity_Gym_Text_ShouldMakeRoomForThis",
        text: "You should make room for this.$",
    },
    Branch {
        script: "FuchsiaCity_Gym_EventScript_NoRoomForTM06",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "FuchsiaCity_Gym_Text_MakeSpaceForThis",
        text: "Make space for this, child!$",
    },
    Branch {
        script: "SaffronCity_Gym_EventScript_NoRoomForTM04",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "SaffronCity_Gym_Text_BagFullOfOtherItems",
        text: "Your BAG is full of other items.$",
    },
    Branch {
        script: "CinnabarIsland_Gym_EventScript_NoRoomForTM38",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "CinnabarIsland_Gym_Text_MakeSpaceForThis",
        text: "Make space for this, child!$",
    },
    Branch {
        script: "ViridianCity_Gym_EventScript_NoRoomForTM26",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "ViridianCity_Gym_Text_YouDoNotHaveSpace",
        text: "You do not have space for this!$",
    },
    Branch {
        script: "SilphCo_11F_EventScript_NoRoomForMasterBall",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "SilphCo_11F_Text_YouHaveNoRoomForThis",
        text: "You have no room for this.$",
    },
    Branch {
        script: "Route12_FishingHouse_EventScript_NoRoomForSuperRod",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "Route12_FishingHouse_Text_NoRoomForGift",
        text: "Oh, no!\\pI had a gift for you, but you have\\nno room for it.$",
    },
    Branch {
        script: "Route12_FishingHouse_EventScript_NoRoomForNetBall",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "Route12_FishingHouse_Text_NoRoomForGift",
        text: "Oh, no!\\pI had a gift for you, but you have\\nno room for it.$",
    },
    Branch {
        script: "SixIsland_WaterPath_House1_EventScript_NoRoomForNestBall",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "SixIsland_WaterPath_House1_Text_YourBagIsFull",
        text: "Your BAG is full.\\nMy reward won't fit.$",
    },
    Branch {
        script: "LavenderTown_VolunteerPokemonHouse_EventScript_NoRoomForPokeFlute",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "LavenderTown_VolunteerPokemonHouse_Text_MustMakeRoomForThis",
        text: "You must make room for this!$",
    },
    Branch {
        script: "PalletTown_RivalsHouse_EventScript_NoRoomForTownMap",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "PalletTown_RivalsHouse_Text_DontHaveSpaceForThis",
        text: "You don't have space for this in\\nyour BAG.$",
    },
    Branch {
        script: "Aide_EventScript_NoRoomForItem",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "Aide_Text_DontHaveAnyRoomForItem",
        text: "Oh! I see you don't have any\\nroom for the {STR_VAR_2}.$",
    },
    Branch {
        script: "EventScript_BagIsFull",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "Text_TooBadBagFull",
        text: "Too bad!\\nThe BAG is full…$",
    },
    // ── The size-record keepers ──────────────────────────────────────────
    //
    // `Route12_FishingHouse/scripts.inc:30-100` (MAGIKARP) and
    // `SixIsland_WaterPath_House1/scripts.inc:3-76` (HERACROSS): the keeper
    // measures the monster the player shows (`special CompareMagikarpSize` /
    // `CompareHeracrossSize`, src/pokemon_size_record.c:104-144) and branches
    // on the verdict 1..4 — the port keeps that number in VAR_TEMP_1 (0 = the
    // party has no such monster at all) — and the wall chart prints the record
    // while FLAG_GOT_RECORD_SETTING_* is set.
    Branch {
        script: "Route12_FishingHouse_EventScript_NoMagikarpInParty",
        cond: Cond::VarEq("VAR_TEMP_1", 0),
        label: "Route12_FishingHouse_Text_TryFishingBringMeMagikarp",
        text: "Hello there, {PLAYER}!\\nHave you been fishing?\\pTry fishing with the SUPER ROD in\\nany body of water.\\pYou'll find different POKéMON in\\ndifferent places.\\pOh, and don't forget to bring me\\ngigantic MAGIKARP.$",
    },
    Branch {
        script: "Route12_FishingHouse_EventScript_NotMagikarp",
        cond: Cond::VarEq("VAR_TEMP_1", 1),
        label: "Route12_FishingHouse_Text_DoesntLookLikeMagikarp",
        text: "Uh… That doesn't look much like\\na MAGIKARP.$",
    },
    Branch {
        script: "Route12_FishingHouse_EventScript_NotRecordMagikarp",
        cond: Cond::VarEq("VAR_TEMP_1", 2),
        label: "Route12_FishingHouse_Text_HmmXInchesDoesntMeasureUp",
        text: "Hmm…\\nThis one is {STR_VAR_2} inches long.\\pIt doesn't measure up to the\\n{STR_VAR_3}-inch one you brought before.$",
    },
    Branch {
        script: "Route12_FishingHouse_EventScript_NewRecordMagikarp",
        cond: Cond::VarEq("VAR_TEMP_1", 3),
        label: "Route12_FishingHouse_Text_WhoaXInchesTakeThis",
        text: "… … …Whoa!\\n{STR_VAR_2} inches!\\pYou have a rare appreciation for\\nthe fine, poetic aspects of fishing!\\pYou must take this.\\nI insist!$",
    },
    Branch {
        script: "Route12_FishingHouse_EventScript_TieRecordMagikarp",
        cond: Cond::VarEq("VAR_TEMP_1", 4),
        label: "Route12_FishingHouse_Text_HuhXInchesSameSizeAsLast",
        text: "Huh?\\n{STR_VAR_2} inches?\\pThis is the same size as the one\\nI saw before.$",
    },
    Branch {
        script: "Route12_FishingHouse_EventScript_MagikarpRecordSign",
        cond: Cond::FlagUnset("got_record_setting_magikarp"),
        label: "Route12_FishingHouse_Text_BlankChartOfSomeSort",
        text: "It's a blank chart of some sort.\\pIt has spaces for writing in\\nrecords of some kind.$",
    },
    Branch {
        script: "Route12_FishingHouse_EventScript_MagikarpRecordSignRecordSet",
        cond: Cond::FlagSet("got_record_setting_magikarp"),
        label: "Route12_FishingHouse_Text_MostGiganticMagikarpXInches",
        text: "The most gigantic MAGIKARP\\nI have ever witnessed…\\p{STR_VAR_3} inches!$",
    },
    Branch {
        script: "SixIsland_WaterPath_House1_EventScript_NoHeracrossInParty",
        cond: Cond::VarEq("VAR_TEMP_1", 0),
        label: "SixIsland_WaterPath_House1_Text_LoveItNeedItHeracross",
        text: "Hera, hera, HERACROSS!\\nBig and shiny, it's the bug boss!\\lLove it, need it, HERACROSS!$",
    },
    Branch {
        script: "SixIsland_WaterPath_House1_EventScript_ShownNonHeracross",
        cond: Cond::VarEq("VAR_TEMP_1", 1),
        label: "SixIsland_WaterPath_House1_Text_ThisWontDo",
        text: "Oh, no! This won't do!\\pHERACROSS looks much more macho\\nand cool, and has a lovely horn!$",
    },
    Branch {
        script: "SixIsland_WaterPath_House1_EventScript_ShownSmallHeracross",
        cond: Cond::VarEq("VAR_TEMP_1", 2),
        label: "SixIsland_WaterPath_House1_Text_ItsXInchesYInchesWasBiggest",
        text: "Oh, it's just {STR_VAR_2} inches.\\nThe HERACROSS before was bigger.\\pIt was {STR_VAR_3} inches, the biggest\\nHERACROSS you've brought me.$",
    },
    Branch {
        script: "SixIsland_WaterPath_House1_EventScript_ShownBigHeracross",
        cond: Cond::VarEq("VAR_TEMP_1", 3),
        label: "SixIsland_WaterPath_House1_Text_ItsXInchesDeserveReward",
        text: "Eeeek, it's {STR_VAR_2} inches!\\nI've never seen anything like this!\\lYou deserve a reward!$",
    },
    Branch {
        script: "SixIsland_WaterPath_House1_EventScript_ShownTiedHeracross",
        cond: Cond::VarEq("VAR_TEMP_1", 4),
        label: "SixIsland_WaterPath_House1_Text_ItsXInchesSameAsBefore",
        text: "Huh? This {STR_VAR_2}-inch measurement…\\nOh, boo! It's the same as before.$",
    },
    Branch {
        script: "SixIsland_WaterPath_House1_EventScript_SizeRecord",
        cond: Cond::FlagUnset("got_nest_ball_from_water_path_house_1"),
        label: "SixIsland_WaterPath_House1_Text_BlankChartOfSomeSort",
        text: "It's a blank chart of some sort.\\pIt has spaces for writing in\\nrecords of some kind.$",
    },
    Branch {
        script: "SixIsland_WaterPath_House1_EventScript_SizeRecordNonEmpty",
        cond: Cond::FlagSet("got_nest_ball_from_water_path_house_1"),
        label: "SixIsland_WaterPath_House1_Text_BiggestHeracrossIsXInches",
        text: "The biggest HERACROSS that I have\\never seen measured so far is:\\p{STR_VAR_3} inches!$",
    },
    // ── The Saffron Pokémon Trainer Fan Club ─────────────────────────────
    //
    // `SaffronCity_PokemonTrainerFanClub/scripts.inc:96-330`: each of the
    // eight members walks the same script — `VAR_MAP_SCENE_SAFFRON_CITY_
    // POKEMON_TRAINER_FAN_CLUB == 0` (not a champion yet, the four members
    // that are on the map before the Hall of Fame only), then
    // `Script_IsFanClubMemberFanOfPlayer`, then
    // `Script_GetNumFansOfPlayerInTrainerFanClub == 7` (the lone hold-out),
    // and the member's own "I was your fan before" box otherwise. The port
    // re-runs those steps and lands the two `specialvar`s in VAR_TEMP_1
    // (fan: 0/1) and VAR_TEMP_2 (fan count), which is what these rows test.
    // Every line also carries the buffered name `{STR_VAR_1}`
    // (`Script_BufferFanClubTrainerName`: the rival, LT. SURGE for the Rocker,
    // KOGA for the Beauty).
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlPlayerNotChampion",
        cond: Cond::VarEq("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 0),
        label: "SaffronCity_PokemonTrainerFanClub_Text_TrainersCoolWhenBattling",
        text: "I think TRAINERS are so cool when\\nthey're battling.\\pDon't you think so, too?$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlPlayersFan",
        cond: Cond::VarGe("VAR_TEMP_2", 2),
        label: "SaffronCity_PokemonTrainerFanClub_Text_AlwaysCheerForYou",
        text: "I'll always be cheering for you!\\pGo, {PLAYER}, go!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlOnlyFan",
        cond: Cond::VarEq("VAR_TEMP_2", 1),
        label: "SaffronCity_PokemonTrainerFanClub_Text_IllAlwaysBelieveInYou",
        text: "I'll always believe in you,\\n{PLAYER}.\\pPlease show the others what you're\\nlike when you battle seriously.$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlOnlyNonFan",
        cond: Cond::VarEq("VAR_TEMP_2", 7),
        label: "SaffronCity_PokemonTrainerFanClub_Text_EveryonesYourFanButICantBe",
        text: "Oh!\\n{PLAYER}!\\pEveryone's been all excited about\\nyou recently.\\pI can understand why.\\nI know that you're strong.\\pBut, do you know what?\\pOnce I became {STR_VAR_1}'s fan,\\nI can't just stop being a fan.$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirl",
        cond: Cond::VarEq("VAR_TEMP_1", 0),
        label: "SaffronCity_PokemonTrainerFanClub_Text_WasYourFanNotAnymore",
        text: "I'm sorry.\\nI was your fan before.\\pBut now, you seem to have lost\\nthe drive you had before.\\pLately, I think {STR_VAR_1} has been\\na lot cooler.$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterPlayerNotChampion",
        cond: Cond::VarEq("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 0),
        label: "SaffronCity_PokemonTrainerFanClub_Text_BrocksLastWordOnCool",
        text: "BROCK's the last word on cool,\\nend of story!\\pNow there's a guy who I want to\\nbe like!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterPlayersFan",
        cond: Cond::VarGe("VAR_TEMP_2", 2),
        label: "SaffronCity_PokemonTrainerFanClub_Text_CanYouAutographShorts",
        text: "Oh! It's {PLAYER}!\\nToo cool!\\pOh!\\nOh, yeah!\\pCan you autograph something?\\nHow about my shorts?$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterOnlyFan",
        cond: Cond::VarEq("VAR_TEMP_2", 1),
        label: "SaffronCity_PokemonTrainerFanClub_Text_CountingOnYou",
        text: "However hot it's been…\\pAnd however cold it may get…\\pI've always believed in, and worn,\\nshorts!\\pI'm counting on you to keep\\nwinning!\\pI believe in you just as much as\\nI believe in shorts!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterOnlyNonFan",
        cond: Cond::VarEq("VAR_TEMP_2", 7),
        label: "SaffronCity_PokemonTrainerFanClub_Text_BrocksFanToBitterEnd",
        text: "…  …\\p…  …\\nI'm BROCK's fan!\\pEven if I were his only fan,\\nI swear it on my rock-hard will,\\land on my shorts!\\pI'll be his fan to the bitter end!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_Youngster",
        cond: Cond::VarEq("VAR_TEMP_1", 0),
        label: "SaffronCity_PokemonTrainerFanClub_Text_BrocksMyHero",
        text: "BROCK's my hero!\\nHe's a man among men!\\pHeheh, I got my mom to do\\nsomething for me.\\pI got her to embroider “BROCK”\\non my shorts!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanPlayerNotChampion",
        cond: Cond::VarEq("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 0),
        label: "SaffronCity_PokemonTrainerFanClub_Text_YoullBeTalkedAboutIfYouKeepWinning",
        text: "All of us gathered here are fans\\nof POKéMON TRAINERS.\\pThe way they look in battle…\\nThey are the picture of coolness.\\pPerhaps you will be talked about\\nhere, too, if you keep winning.$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanPlayersFan",
        cond: Cond::VarGe("VAR_TEMP_2", 2),
        label: "SaffronCity_PokemonTrainerFanClub_Text_HadPleasureOfWatchingYouBattle",
        text: "{PLAYER}, I've had the pleasure of\\nwatching you battle.\\pIt brings back sweet memories of\\nmy own long-lost youth.\\pMay you continue to find success.\\nYou have a fan in me!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanOnlyFan",
        cond: Cond::VarEq("VAR_TEMP_2", 1),
        label: "SaffronCity_PokemonTrainerFanClub_Text_NeverSeenTrainerOfYourMagnificence",
        text: "I have journeyed far and wide\\nacross the lands.\\pBut never have I seen a TRAINER\\nof your magnificence.\\pTake courage in your abilities\\nand keep battling on!\\pMake that a promise to me,\\nmy young idol!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanOnlyNonFan",
        cond: Cond::VarEq("VAR_TEMP_2", 7),
        label: "SaffronCity_PokemonTrainerFanClub_Text_YouveStillAWaysToGo",
        text: "Ah, so you are the much-\\ntalked-about {PLAYER}.\\pYou certainly do have the look of\\na winner.\\pBut for me to accept you as\\na true POKéMON great…\\p… …\\pYou've still a ways to go!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_Gentleman",
        cond: Cond::VarEq("VAR_TEMP_1", 0),
        label: "SaffronCity_PokemonTrainerFanClub_Text_HmmAndYouAre",
        text: "Hmm…\\nAnd you are?\\pWere you hoping to sign up for\\na membership in our FAN CLUB?$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlPlayerNotChampion",
        cond: Cond::VarEq("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 0),
        label: "SaffronCity_PokemonTrainerFanClub_Text_CanIBecomeCoolTrainerOneDay",
        text: "I wonder if I can become a cool\\nTRAINER one day?$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlPlayersFan",
        cond: Cond::VarGe("VAR_TEMP_2", 2),
        label: "SaffronCity_PokemonTrainerFanClub_Text_WantToBeLikeYouOneDay",
        text: "It's {PLAYER}!\\nIt's {PLAYER}!\\pI want to be like {PLAYER} one day!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlOnlyFan",
        cond: Cond::VarEq("VAR_TEMP_2", 1),
        label: "SaffronCity_PokemonTrainerFanClub_Text_EveryoneButMeStoppedBeingYourFan",
        text: "Everyone stopped being {PLAYER}'s\\nfan…\\pBut that means I can have {PLAYER}\\nall to myself!\\pYay! Go for it!\\nMy one and only {PLAYER}!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlOnlyNonFan",
        cond: Cond::VarEq("VAR_TEMP_2", 7),
        label: "SaffronCity_PokemonTrainerFanClub_Text_WontStopBeingSabrinasFan",
        text: "Even if I'm the only one, I won't\\nstop being SABRINA's fan.\\pMy dream is to be like SABRINA,\\ncute, but cool.\\pI want to be a psychic girl just\\nlike her!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirl",
        cond: Cond::VarEq("VAR_TEMP_1", 0),
        label: "SaffronCity_PokemonTrainerFanClub_Text_WantToBeLikeSabrina",
        text: "Do you know what?\\nI want to be like SABRINA!\\pI want to be a psychic girl just\\nlike her!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_RockerPlayersFan",
        cond: Cond::VarGe("VAR_TEMP_2", 2),
        label: "SaffronCity_PokemonTrainerFanClub_Text_TheWayYouBattleIsCool",
        text: "Oh, man, oh, man!\\nCool! Too cool!\\p…Huh?\\nNo, not you.\\pJust the way you battle.\\nThat's cool.$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_RockerOnlyFan",
        cond: Cond::VarEq("VAR_TEMP_2", 1),
        label: "SaffronCity_PokemonTrainerFanClub_Text_ImOnlyOneLeftOfYourFans",
        text: "Yo, {PLAYER}!\\pLooks like I'm the only one left\\nout of your fans.\\pBut, you know, I like being an only\\nfan… It's less stressful.\\pKeep up and at it!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_RockerOnlyNonFan",
        cond: Cond::VarEq("VAR_TEMP_2", 7),
        label: "SaffronCity_PokemonTrainerFanClub_Text_ImLoneTrainerFan",
        text: "Huh, can you believe it?\\nEveryone turned into your fans.\\pSo after all we've been through,\\nI'm the lone {STR_VAR_1} fan?\\pEh, being the one and only\\n{STR_VAR_1} fan's my style, anyway.$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_Rocker",
        cond: Cond::VarEq("VAR_TEMP_1", 0),
        label: "SaffronCity_PokemonTrainerFanClub_Text_LoveWayTrainerTalks",
        text: "{STR_VAR_1}'s cool, huh?\\nI love the way he talks.\\pI'd really relish a chance to meet\\nhim in person once.$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_WomanPlayersFan",
        cond: Cond::VarGe("VAR_TEMP_2", 2),
        label: "SaffronCity_PokemonTrainerFanClub_Text_AdoreWayYouBattle",
        text: "Oh, my goodness!\\nIs it really you, {PLAYER}?\\pI have to tell you, I adore the\\nway you battle.\\pI hope you'll keep at it.\\nI'll be your number one fan!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_WomanOnlyFan",
        cond: Cond::VarEq("VAR_TEMP_2", 1),
        label: "SaffronCity_PokemonTrainerFanClub_Text_ImYourNumberOneFan",
        text: "Oh, my goodness!\\nIf it isn't {PLAYER}!\\pIt's so disappointing… I realized\\nI'm your number-one-and-only fan!\\pWell, it can't be helped!\\nLet me cheer you on, at least!\\pHurray, hurray, {PLAYER}!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_WomanOnlyNonFan",
        cond: Cond::VarEq("VAR_TEMP_2", 7),
        label: "SaffronCity_PokemonTrainerFanClub_Text_EveryoneTalksAboutYou",
        text: "Oh, hello!\\nIf it isn't {PLAYER}!\\pLately, all everyone talks about\\nis you.\\pI'm feeling lonesome because I\\nprefer {STR_VAR_1}.$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_Woman",
        cond: Cond::VarEq("VAR_TEMP_1", 0),
        label: "SaffronCity_PokemonTrainerFanClub_Text_TrainerHasBeenOnFire",
        text: "Recently, {STR_VAR_1} has been on\\nfire.\\pThe way he battles… It's just \\nthe way that I like it!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_BeautyPlayersFan",
        cond: Cond::VarGe("VAR_TEMP_2", 2),
        label: "SaffronCity_PokemonTrainerFanClub_Text_YouReallyAreAmazing",
        text: "Amazing!\\n{PLAYER}, you really are amazing!\\pInstead of just watching, maybe\\nI should become a TRAINER, too.$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_BeautyOnlyFan",
        cond: Cond::VarEq("VAR_TEMP_2", 1),
        label: "SaffronCity_PokemonTrainerFanClub_Text_ImYourOnlyFan",
        text: "I'm your only fan…\\nSigh… This is lonely…\\pCan't you try harder and make the\\nothers take notice of you?$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_BeautyOnlyNonFan",
        cond: Cond::VarEq("VAR_TEMP_2", 7),
        label: "SaffronCity_PokemonTrainerFanClub_Text_BelieveInMasterWithAllMyHeart",
        text: "I believe in Master {STR_VAR_1}\\nwith all my heart.\\pEven if I am the only one to\\nbelieve in him.\\pI won't ever feel lonesome, though.\\pNot if I keep thinking about Master\\n{STR_VAR_1}.$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_Beauty",
        cond: Cond::VarEq("VAR_TEMP_1", 0),
        label: "SaffronCity_PokemonTrainerFanClub_Text_WhyCantOthersSeeMastersDignity",
        text: "Master {STR_VAR_1} is so dignified…\\nHe is so my type.\\pWhy can't the others see the\\ndignity he simply oozes?$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBeltPlayersFan",
        cond: Cond::VarGe("VAR_TEMP_2", 2),
        label: "SaffronCity_PokemonTrainerFanClub_Text_YourBattleStyleIsEducational",
        text: "Hiyah!\\pYour battling style is most\\neducational.\\pI hope that you will keep plugging\\naway at success, hiyah!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBeltOnlyFan",
        cond: Cond::VarEq("VAR_TEMP_2", 1),
        label: "SaffronCity_PokemonTrainerFanClub_Text_WontStopBeingYourFan",
        text: "Instead of just watching others\\nbattle, battle yourself!\\p…My DOJO's MASTER chewed me out\\nlike that…\\pBut I won't let that stop me from\\nbeing your fan!\\pI can't stop being your fan!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBeltOnlyNonFan",
        cond: Cond::VarEq("VAR_TEMP_2", 7),
        label: "SaffronCity_PokemonTrainerFanClub_Text_NeverBeFanOfAnyoneButMaster",
        text: "Hiyah! I respect my MASTER at the\\nFIGHTING DOJO.\\pI will never become a fan of\\nanyone other than my MASTER!\\pI will even sneak out of the DOJO\\nto spread word of his greatness.\\pHiyah!$",
    },
    Branch {
        script: "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBelt",
        cond: Cond::VarEq("VAR_TEMP_1", 0),
        label: "SaffronCity_PokemonTrainerFanClub_Text_OnlyMasterHasMyRespect",
        text: "Hiyah! There is but one TRAINER\\nwho has my respect.\\pAnd that is none other than my\\nMASTER at the FIGHTING DOJO.\\pYou should become a fan of my\\nMASTER like me! Hiyah!$",
    },
    Branch {
        // `checkplayergender` -> MALE (`PokemonTower_1F/scripts.inc:21-33`):
        // this port plays the male hero, so the "girl" line the asset carries
        // never shows.
        script: "PokemonTower_1F_EventScript_Woman2",
        cond: Cond::PlayerMale,
        label: "PokemonTower_1F_Text_ComeToPayRespectsSon",
        text: "Did you come to pay respects?\\pBless your POKéMON-loving heart,\\nson.$",
    },
    Branch {
        // The S.S. ANNE room 6 lady's refusal (`SSAnne_1F_Room6/scripts.inc:
        // 15-28`): her "no thanks" runs `…_DeclineHeal`, whose own
        // `checkplayergender` picks "brother" for the male hero.
        script: "SSAnne_1F_Room6_EventScript_DeclineHealMale",
        cond: Cond::PlayerMale,
        label: "SSAnne_1F_Room6_Text_SorryYouLookLikeMyBrother",
        text: "Oh, I'm sorry for fussing over you.\\nYou look like my little brother…$",
    },
    Branch {
        // The gamblers' `checkcoins` guard comes first: a coin case near
        // MAX_COINS (9,999) turns them away (`goto_if_ge VAR_TEMP_1,
        // (MAX_COINS + 1) - <amount>, …_*NoRoomForCoins`, scripts.inc:12-13,
        // 53-54, 77-78). These rows sit above the "already got" ones: the
        // table takes the first match and VAR_TEMP_1 only carries a count
        // while the coins have not been handed over yet.
        script: "CeladonCity_GameCorner_EventScript_FisherNoRoomForCoins",
        cond: Cond::VarGe("VAR_TEMP_1", 9990),
        label: "CeladonCity_GameCorner_Text_DontNeedMyCoins",
        text: "You don't need my COINS!$",
    },
    Branch {
        script: "CeladonCity_GameCorner_EventScript_ScientistNoRoomForCoins",
        cond: Cond::VarGe("VAR_TEMP_1", 9980),
        label: "CeladonCity_GameCorner_Text_YouHaveLotsOfCoins",
        text: "You have lots of COINS!$",
    },
    Branch {
        script: "CeladonCity_GameCorner_EventScript_GentlemanNoRoomForCoins",
        cond: Cond::VarGe("VAR_TEMP_1", 9980),
        label: "CeladonCity_GameCorner_Text_YouveGotPlentyCoins",
        text: "You've got plenty of your own\\nCOINS!$",
    },
    Branch {
        // The three Game Corner gamblers hand coins over once each
        // (`CeladonCity_GameCorner/scripts.inc`: Fisher 4-26, Scientist
        // 45-67, Gentleman 69-91).
        script: "CeladonCity_GameCorner_EventScript_Fisher",
        cond: Cond::FlagSet("got_10_coins_from_gambler"),
        label: "CeladonCity_GameCorner_Text_WinsComeAndGo",
        text: "Wins seem to come and go.\\nNothing's a sure thing.$",
    },
    Branch {
        script: "CeladonCity_GameCorner_EventScript_Scientist",
        cond: Cond::FlagSet("got_20_coins_from_gambler"),
        label: "CeladonCity_GameCorner_Text_NeedMoreCoinsForMonIWant",
        text: "Darn! I need more COINS for the\\nPOKéMON I want!$",
    },
    Branch {
        script: "CeladonCity_GameCorner_EventScript_Gentleman",
        cond: Cond::FlagSet("got_20_coins_from_gambler_2"),
        label: "CeladonCity_GameCorner_Text_WatchReelsClosely",
        text: "The trick is to watch the reels\\nclosely.$",
    },
    Branch {
        // The rooftop's thirsty girl (`CeladonCity_DepartmentStore_Roof/
        // scripts.inc:3-19`): `CheckPlayerHasDrinks` packs what the player
        // carries into VAR_TEMP_1, and 0 means she just complains.
        script: "CeladonCity_DepartmentStore_Roof_EventScript_ThirstyGirl",
        cond: Cond::VarEq("VAR_TEMP_1", 0),
        label: "CeladonCity_DepartmentStore_Roof_Text_ImThirstyIWantDrink",
        text: "I'm thirsty!\\nI want something to drink!$",
    },
    Branch {
        // Each drink is worth one TM, handed over once: the next time that
        // drink is offered she changes her mind
        // (`goto_if_set FLAG_GOT_TM16_FROM_THIRSTY_GIRL, …_NotThirstyAfterAll`,
        // scripts.inc:117-124 and its two siblings).
        script: "CeladonCity_DepartmentStore_Roof_EventScript_GiveFreshWater",
        cond: Cond::FlagSet("got_tm16_from_thirsty_girl"),
        label: "CeladonCity_DepartmentStore_Roof_Text_ImNotThirstyAfterAll",
        text: "No, thank you!\\nI'm not thirsty after all!$",
    },
    Branch {
        script: "CeladonCity_DepartmentStore_Roof_EventScript_GiveSodaPop",
        cond: Cond::FlagSet("got_tm20_from_thirsty_girl"),
        label: "CeladonCity_DepartmentStore_Roof_Text_ImNotThirstyAfterAll",
        text: "No, thank you!\\nI'm not thirsty after all!$",
    },
    Branch {
        script: "CeladonCity_DepartmentStore_Roof_EventScript_GiveLemonade",
        cond: Cond::FlagSet("got_tm33_from_thirsty_girl"),
        label: "CeladonCity_DepartmentStore_Roof_Text_ImNotThirstyAfterAll",
        text: "No, thank you!\\nI'm not thirsty after all!$",
    },
    Branch {
        // The rooftop vending machines (`CeladonCity_DepartmentStore_Roof/
        // scripts.inc:200-283`): `copyvar VAR_TEMP_1, VAR_RESULT` leaves the
        // menu pick (127 on EXIT/cancel) in VAR_TEMP_1, and EXIT prints
        // `…_Text_NotThirsty`.
        script: "CeladonCity_DepartmentStore_Roof_EventScript_VendingMachine",
        cond: Cond::VarEq("VAR_TEMP_1", 127),
        label: "CeladonCity_DepartmentStore_Roof_Text_NotThirsty",
        text: "Not thirsty!$",
    },
    Branch {
        // `checkmoney` writes VAR_RESULT (FALSE = short): the machine says so
        // and puts the money box away (`…_TryBuyDrink`, scripts.inc:246-257).
        script: "CeladonCity_DepartmentStore_Roof_EventScript_TryBuyDrink",
        cond: Cond::VarEq("VAR_RESULT", 0),
        label: "CeladonCity_DepartmentStore_Roof_Text_NotEnoughMoney",
        text: "Oops, not enough money!$",
    },
    Branch {
        // A bought can (`bufferitemname STR_VAR_1, VAR_TEMP_0` +
        // `msgbox …_Text_DrinkCanPoppedOut`; VAR_TEMP_1 holds the menu pick).
        script: "CeladonCity_DepartmentStore_Roof_EventScript_BuyFreshWater",
        cond: Cond::VarEq("VAR_TEMP_1", 0),
        label: "CeladonCity_DepartmentStore_Roof_Text_DrinkCanPoppedOut",
        text: "A can of {STR_VAR_1} popped out!$",
    },
    Branch {
        script: "CeladonCity_DepartmentStore_Roof_EventScript_BuySodaPop",
        cond: Cond::VarEq("VAR_TEMP_1", 1),
        label: "CeladonCity_DepartmentStore_Roof_Text_DrinkCanPoppedOut",
        text: "A can of {STR_VAR_1} popped out!$",
    },
    Branch {
        script: "CeladonCity_DepartmentStore_Roof_EventScript_BuyLemonade",
        cond: Cond::VarEq("VAR_TEMP_1", 2),
        label: "CeladonCity_DepartmentStore_Roof_Text_DrinkCanPoppedOut",
        text: "A can of {STR_VAR_1} popped out!$",
    },
    Branch {
        // The Silph employee who gives LAPRAS: once the player has it, he
        // only wonders about the PRESIDENT (`SilphCo_7F/scripts.inc:6-43`).
        script: "SilphCo_7F_EventScript_LaprasGuy",
        cond: Cond::FlagSet("lapras_given"),
        label: "SilphCo_7F_Text_RocketBossWentToBoardroom",
        text: "TEAM ROCKET's BOSS went to the\\nboardroom!\\pIs our PRESIDENT okay?\\nI'm worried.$",
    },
    Branch {
        // Viridian's TEACHY TV man, BOULDER BADGE in hand: the ask
        // (`…_AskIfTeachyTVHelpful`, reached by `goto_if_set
        // FLAG_BADGE01_GET`, ViridianCity/scripts.inc:262-267) and its two
        // replies. The replies come first: the table takes the first match,
        // and only a live `VAR_RESULT` picks one of them.
        script: "ViridianCity_EventScript_TutorialOldMan",
        cond: Cond::VarEq("VAR_RESULT", 1),
        label: "ViridianCity_Text_MyGrandsonOnTheShow",
        text: "Wahaha!\\nIt's my grandson on the show!\\pSince he's the one doing the\\nteaching, you're bound to learn.$",
    },
    Branch {
        script: "ViridianCity_EventScript_TutorialOldMan",
        cond: Cond::VarEq("VAR_RESULT", 2),
        label: "ViridianCity_Text_TooBusyForTeachyTV",
        text: "Hm… You're too busy to not even\\nhave the time for TEACHY TV…\\pTime is money, and neither should\\nbe ill spent…$",
    },
    Branch {
        script: "ViridianCity_EventScript_TutorialOldMan",
        cond: Cond::TrainerDefeated("LEADER_BROCK"),
        label: "ViridianCity_Text_HowsTeachyTVHelping",
        text: "Well, now, I've had my coffee, and\\nthat's what I need to get going!\\pBut I made it too strong.\\nIt gave me a headache…\\pIncidentally, is my old TEACHY TV\\nhelping you?$",
    },
    Branch {
        // BILL's PC once the S.S. TICKET has been handed over: the machine
        // opens his favorite-mon list (`Route25_SeaCottage/scripts.inc:97-105`).
        script: "Route25_SeaCottage_EventScript_Computer",
        cond: Cond::FlagSet("got_ss_ticket"),
        label: "Route25_SeaCottage_Text_BillsFavoriteMonList",
        text: "BILL's favorite POKéMON list!$",
    },
    Branch {
        script: "SaffronCity_MrPsychicsHouse_EventScript_MrPsychic",
        cond: Cond::FlagSet("got_tm29"),
        label: "SaffronCity_MrPsychicsHouse_Text_ExplainTM29",
        text: "You already know, don't you?\\nTM29 is PSYCHIC.\\pIt's an attack that may also lower\\nthe target's special stats.$",
    },
    Branch {
        script: "FuchsiaCity_Gym_EventScript_GymGuy",
        cond: Cond::TrainerDefeated("LEADER_KOGA"),
        label: "FuchsiaCity_Gym_Text_GymGuyPostVictory",
        text: "It's amazing how ninja can terrify,\\neven now!$",
    },
    Branch {
        script: "SaffronCity_Gym_EventScript_GymGuy",
        cond: Cond::TrainerDefeated("LEADER_SABRINA"),
        label: "SaffronCity_Gym_Text_GymGuyPostVictory",
        text: "Psychic power, huh?\\pIf I had that, I'd make a bundle\\nat the slots!$",
    },
    Branch {
        script: "CinnabarIsland_Gym_EventScript_GymGuy",
        cond: Cond::TrainerDefeated("LEADER_BLAINE"),
        label: "CinnabarIsland_Gym_Text_GymGuyPostVictory",
        text: "{PLAYER}!\\nYou beat that firebrand!$",
    },
    Branch {
        script: "ViridianCity_Gym_EventScript_GymGuy",
        cond: Cond::TrainerDefeated("LEADER_GIOVANNI"),
        label: "ViridianCity_Gym_Text_GymGuyPostVictory",
        text: "Blow me away! GIOVANNI was the\\nGYM LEADER of VIRIDIAN?$",
    },
    Branch {
        script: "CeruleanCity_EventScript_LittleBoy",
        cond: Cond::FlagSet("got_ss_ticket"),
        label: "CeruleanCity_Text_YouCanCutDownSmallTrees",
        text: "Did you know that you can CUT down\\nsmall trees?\\pEven that small tree in front of\\nthe shop can be CUT down.\\pI think there's a way around it,\\nthough.$",
    },
    Branch {
        script: "CeruleanCity_BikeShop_EventScript_Youngster",
        cond: Cond::FlagSet("got_bicycle"),
        label: "CeruleanCity_BikeShop_Text_WowYourBikeIsCool",
        text: "Wow.\\nYour BIKE is really cool!$",
    },
    Branch {
        script: "CeruleanCity_House2_EventScript_Hiker",
        cond: Cond::FlagSet("cerulean_tm28_returned"),
        label: "CeruleanCity_House2_Text_TeachDiglettDigWithoutTM",
        text: "I figure what's lost is lost.\\pI decided to teach DIGLETT how to\\nDIG without a TM.$",
    },
    Branch {
        script: "LavenderTown_House1_EventScript_CooltrainerF",
        // `goto_if_set FLAG_RESCUED_MR_FUJI` (House1/scripts.inc:7) — the ROM
        // flag Mr. FUJI's own Tower row raises (M1042). The port read its
        // `marowak_calmed` stand-in here until the row really set it.
        cond: Cond::FlagSet("FLAG_RESCUED_MR_FUJI"),
        label: "LavenderTown_House1_Text_GhostOfPokemonTowerIsGone",
        text: "The ghost of POKéMON TOWER is\\ngone!\\pSomeone must have soothed its\\nrestless spirit!$",
    },
    Branch {
        script: "LavenderTown_VolunteerPokemonHouse_EventScript_Youngster",
        // `goto_if_set FLAG_RESCUED_MR_FUJI` (VolunteerPokemonHouse/scripts.inc:
        // 42), same flag as the row above.
        cond: Cond::FlagSet("FLAG_RESCUED_MR_FUJI"),
        label: "LavenderTown_VolunteerPokemonHouse_Text_MrFujiWasPrayingForCubonesMother",
        text: "MR. FUJI had been praying alone\\nfor CUBONE's mother.$",
    },
    Branch {
        script: "ViridianCity_EventScript_Woman",
        cond: Cond::FlagUnset("old_man_tutorial_done"),
        label: "ViridianCity_Text_GrandpaHasntHadCoffeeYet",
        text: "Oh, Grandpa!\\nDon't be so mean!\\pI'm so sorry.\\nHe hasn't had his coffee yet.$",
    },
    Branch {
        script: "VermilionCity_EventScript_OldMan1",
        cond: Cond::VarEq("VAR_MAP_SCENE_VERMILION_CITY", 3),
        label: "VermilionCity_Text_SSAnneHasDepartedForYear",
        text: "So, the S.S. ANNE has departed?\\pShe'll be back in VERMILION about\\nthis time next year.$",
    },
    Branch {
        script: "VermilionCity_EventScript_FerrySailor",
        cond: Cond::VarEq("VAR_MAP_SCENE_VERMILION_CITY", 3),
        label: "VermilionCity_Text_TheShipSetSail",
        text: "The ship set sail.$",
    },
    Branch {
        script: "PalletTown_ProfessorOaksLab_EventScript_Aide1",
        cond: Cond::FlagSet("national_dex_ready"),
        label: "PalletTown_ProfessorOaksLab_Text_OakIsGoingToHaveRadioShow",
        text: "PROF. OAK is going to have his own\\nradio show soon.\\pThe program will be called PROF.\\nOAK's POKéMON SEMINAR.$",
    },
    Branch {
        script: "PalletTown_ProfessorOaksLab_EventScript_Aide2",
        cond: Cond::FlagSet("national_dex_ready"),
        label: "PalletTown_ProfessorOaksLab_Text_DaisyWillGroomMons",
        text: "Hi, {PLAYER}. I bet you've become\\ngood friends with your POKéMON.\\pBy the way, did you know about\\nDAISY?\\pIf you show DAISY your POKéMON,\\nshe can tell how much it likes you.\\pOccasionally, she will even groom\\na POKéMON for you.\\pThis is a secret, so please don't\\ntell anyone.$",
    },
    Branch {
        script: "VermilionCity_PokemonFanClub_EventScript_WorkerF",
        cond: Cond::FlagSet("national_dex_ready"),
        label: "VermilionCity_PokemonFanClub_Text_ChairmanReallyAdoresHisMons",
        text: "Our CHAIRMAN really does adore his\\nPOKéMON.\\pBut the person who is most liked by\\nPOKéMON is DAISY, I think.$",
    },
    Branch {
        // The club regulars' mutual-look lines: each one's "spoke last"
        // marker is a temp flag
        // (`VermilionCity_PokemonFanClub/scripts.inc:1-2`), so these two flip
        // only while both are in the room.
        script: "VermilionCity_PokemonFanClub_EventScript_Woman",
        cond: Cond::VarEq("FLAG_TEMP_3", 1),
        label: "VermilionCity_PokemonFanClub_Text_SeelFarMoreAttractive",
        text: "Oh, dear!\\pMy SEEL is far more attractive.\\nBy double, I would say.$",
    },
    Branch {
        script: "VermilionCity_PokemonFanClub_EventScript_FatMan",
        cond: Cond::VarEq("FLAG_TEMP_2", 1),
        label: "VermilionCity_PokemonFanClub_Text_PikachuTwiceAsCute",
        text: "Humph!\\pMy PIKACHU is twice as cute as\\nthat one!$",
    },
    Branch {
        script: "Route11_EastEntrance_2F_EventScript_LeftBinoculars",
        cond: Cond::FlagSet("FLAG_WOKE_UP_ROUTE_12_SNORLAX"),
        label: "Route11_EastEntrance_2F_Text_WhatABreathtakingView",
        text: "Let's see what the binoculars have\\nto show…\\pWhat a breathtaking view!$",
    },
    Branch {
        script: "SaffronCity_PokemonCenter_1F_EventScript_Youngster",
        cond: Cond::FlagSet("saffron_rockets_gone"),
        label: "SaffronCity_PokemonCenter_1F_Text_TeamRocketTookOff",
        text: "TEAM ROCKET took off!\\nWe can go out safely again!\\lThat's great!$",
    },
    Branch {
        script: "PewterCity_Museum_1F_EventScript_Scientist1",
        cond: Cond::VarEq("VAR_FACING", 3),
        label: "PewterCity_Museum_1F_Text_DoYouKnowWhatAmberIs",
        text: "You can't sneak in the back way!\\nNice try, kid, but no.\\pOh, whatever!\\nDo you know what AMBER is?$",
    },
    Branch {
        script: "PewterCity_Museum_1F_EventScript_Scientist1",
        cond: Cond::VarEq("VAR_FACING", 1),
        label: "PewterCity_Museum_1F_Text_DoYouKnowWhatAmberIs",
        text: "You can't sneak in the back way!\\nNice try, kid, but no.\\pOh, whatever!\\nDo you know what AMBER is?$",
    },
    Branch {
        script: "PewterCity_Museum_1F_EventScript_Scientist1",
        cond: Cond::VarEq("VAR_FACING", 2),
        label: "PewterCity_Museum_1F_Text_DoYouKnowWhatAmberIs",
        text: "You can't sneak in the back way!\\nNice try, kid, but no.\\pOh, whatever!\\nDo you know what AMBER is?$",
    },
    Branch {
        script: "PalletTown_ProfessorOaksLab_EventScript_RightSign",
        cond: Cond::VarGe("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 6),
        label: "PalletTown_ProfessorOaksLab_Text_AllMonTypesHaveStrongAndWeakPoints",
        text: "All POKéMON types have strong and\\nweak points against others.$",
    },
    Branch {
        script: "SilphCo_3F_EventScript_WorkerM",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_3F_Text_YouAndYourMonsSavedUs",
        text: "{PLAYER}!\\nYou and your POKéMON saved us!$",
    },
    Branch {
        script: "SilphCo_4F_EventScript_WorkerM",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_4F_Text_TeamRocketIsGone",
        text: "Huh?\\nTEAM ROCKET is gone?$",
    },
    Branch {
        script: "SilphCo_5F_EventScript_WorkerM",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_5F_Text_YoureOurHeroThankYou",
        text: "TEAM ROCKET took off!\\nYou're our hero! Thank you!$",
    },
    Branch {
        script: "SilphCo_6F_EventScript_WorkerM1",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_6F_Text_WeGotEngaged",
        text: "We got engaged.\\nHeheh!$",
    },
    Branch {
        script: "SilphCo_6F_EventScript_WorkerM2",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_6F_Text_ComeWorkForSilphWhenYoureOlder",
        text: "Come work for SILPH when you\\nget older.$",
    },
    Branch {
        script: "SilphCo_6F_EventScript_WorkerM3",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_6F_Text_BetterGetBackToWork",
        text: "Well, better get back to work.$",
    },
    Branch {
        script: "SilphCo_6F_EventScript_WorkerF1",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_6F_Text_NeedsMeToLookAfterHim",
        text: "He's so helpless, he needed\\nsomeone like me to look after him.$",
    },
    Branch {
        script: "SilphCo_6F_EventScript_WorkerF2",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_6F_Text_RocketsRanAwayBecauseOfYou",
        text: "TEAM ROCKET ran away, and it's all\\nbecause of you!$",
    },
    Branch {
        script: "SilphCo_7F_EventScript_WorkerM1",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_7F_Text_CanceledMasterBallProject",
        text: "We canceled the MASTER BALL\\nproject because of TEAM ROCKET.$",
    },
    Branch {
        script: "SilphCo_7F_EventScript_WorkerF",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_7F_Text_ThankYouSoMuch",
        text: "Thank you so much!$",
    },
    Branch {
        script: "SilphCo_10F_EventScript_WorkerF",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_10F_Text_KeepMeCryingASecret",
        text: "About me crying…\\nPlease keep it a secret.$",
    },
    Branch {
        script: "PewterCity_EventScript_BugCatcher",
        cond: Cond::VarEq("VAR_RESULT", 1),
        label: "PewterCity_Text_ThatsRightItsHardWork",
        text: "That's right!\\nIt's hard work!$",
    },
    Branch {
        script: "PewterCity_EventScript_BugCatcher",
        cond: Cond::VarEq("VAR_RESULT", 2),
        label: "PewterCity_Text_SprayingRepelToKeepWildMonsOut",
        text: "I'm spraying REPEL to keep wild\\nPOKéMON out of my garden!$",
    },
    Branch {
        script: "LavenderTown_EventScript_LittleGirl",
        cond: Cond::VarEq("VAR_RESULT", 1),
        label: "LavenderTown_Text_SoThereAreBelievers",
        text: "Really?\\nSo there are believers…$",
    },
    Branch {
        script: "LavenderTown_EventScript_LittleGirl",
        cond: Cond::VarEq("VAR_RESULT", 2),
        label: "LavenderTown_Text_JustImaginingWhiteHand",
        text: "Hahaha, I guess not.\\pThat white hand on your shoulder…\\nI'm just imagining it.$",
    },
    Branch {
        script: "ViridianCity_EventScript_Youngster",
        cond: Cond::VarEq("VAR_RESULT", 1),
        label: "ViridianCity_Text_ExplainCaterpieWeedle",
        text: "CATERPIE has no poison,\\nbut WEEDLE does.\\pWatch that your POKéMON aren't\\nstabbed by WEEDLE's POISON STING.$",
    },
    Branch {
        script: "ViridianCity_EventScript_Youngster",
        cond: Cond::VarEq("VAR_RESULT", 2),
        label: "ViridianCity_Text_WantToKnowAboutCaterpillarMons",
        text: "You want to know about the two\\nkinds of caterpillar POKéMON?$",
    },
    Branch {
        script: "FuchsiaCity_SafariZone_Entrance_EventScript_InfoAttendant",
        cond: Cond::VarEq("VAR_RESULT", 1),
        label: "FuchsiaCity_SafariZone_Entrance_Text_ExplainSafariZone",
        text: "The SAFARI ZONE actually has\\nfour zones in it.\\pEach zone has different kinds of\\nPOKéMON, even some rare ones.\\pUse the supplied SAFARI BALLS to\\ncatch them.\\pYou can also throw BAIT or ROCKS\\nbesides the SAFARI BALLS.\\pIf you throw BAIT, the POKéMON\\nbecomes less likely to flee, but\\lharder to catch.\\pIf you throw ROCKS, the POKéMON\\nbecomes more likely to flee, but\\leasier to catch.\\pWhen you run out of time or SAFARI\\nBALLS, it's game over for you!$",
    },
    Branch {
        script: "FuchsiaCity_SafariZone_Entrance_EventScript_InfoAttendant",
        cond: Cond::VarEq("VAR_RESULT", 2),
        label: "FuchsiaCity_SafariZone_Entrance_Text_SorryYoureARegularHere",
        text: "Sorry, you're a regular here!$",
    },
    Branch {
        script: "FuchsiaCity_WardensHouse_EventScript_Warden",
        cond: Cond::FlagSet("got_hm04"),
        label: "FuchsiaCity_WardensHouse_Text_ExplainStrength",
        text: "WARDEN: Inside HM04 you'll find\\nSTRENGTH.\\pIt lets POKéMON move boulders when\\nyou're outside of battle.\\pOh yes, did you find the SECRET\\nHOUSE in the SAFARI ZONE?$",
    },
    Branch {
        script: "PalletTown_PlayersHouse_1F_EventScript_Mom",
        cond: Cond::FlagSet("beat_rival_in_oaks_lab"),
        label: "PalletTown_PlayersHouse_1F_Text_YouShouldTakeQuickRest",
        text: "MOM: {PLAYER}!\\nYou should take a quick rest.$",
    },
    Branch {
        script: "PalletTown_EventScript_SignLady",
        cond: Cond::VarEq("VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY", 2),
        label: "PalletTown_Text_RaisingMonsToo",
        text: "I'm raising POKéMON, too.\\pWhen they get strong, they can\\nprotect me.$",
    },
    Branch {
        script: "SilphCo_7F_EventScript_WorkerM2",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_7F_Text_WowYouChasedOffTeamRocket",
        text: "Wow!\\pYou chased off TEAM ROCKET all by\\nyourself?$",
    },
    Branch {
        script: "SilphCo_8F_EventScript_WorkerM",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_8F_Text_ThanksForSavingUs",
        text: "Thanks for saving us!$",
    },
    Branch {
        script: "SilphCo_9F_EventScript_HealWoman",
        cond: Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1),
        label: "SilphCo_9F_Text_ThankYouSoMuch",
        text: "Thank you so much.$",
    },
    Branch {
        script: "CeladonCity_Gym_EventScript_Erika",
        cond: Cond::FlagSet("TM19"),
        label: "CeladonCity_Gym_Text_ExplainRainbowBadgeTakeThis",
        text: "The RAINBOWBADGE will make\\nPOKéMON up to Lv. 50 obey.\\pIt also allows POKéMON to use\\nSTRENGTH in and out of battle.\\pPlease also take this with you.$",
    },
    Branch {
        script: "CeruleanCity_Gym_EventScript_Misty",
        cond: Cond::FlagSet("TM03"),
        label: "CeruleanCity_Gym_Text_ExplainCascadeBadge",
        text: "The CASCADEBADGE makes all\\nPOKéMON up to Lv. 30 obey.\\pThat includes even outsiders you\\ngot in trades.\\pThere's more. You can now use CUT\\nanytime, even out of battle.\\pYou can CUT down small trees to\\nopen new pathways.\\pYou can also have my favorite TM.$",
    },
    Branch {
        script: "CinnabarIsland_Gym_EventScript_Blaine",
        cond: Cond::FlagSet("TM38"),
        label: "CinnabarIsland_Gym_Text_ExplainVolcanoBadge",
        text: "Hah!\\pThe VOLCANOBADGE heightens the\\nSPECIAL stats of your POKéMON.\\pHere, you can have this, too!$",
    },
    Branch {
        script: "FuchsiaCity_Gym_EventScript_Koga",
        cond: Cond::FlagSet("TM06"),
        label: "FuchsiaCity_Gym_Text_KogaExplainSoulBadge",
        text: "Now that you have the SOULBADGE,\\nthe DEFENSE of your POKéMON rises.\\pIt also lets you SURF outside of\\nbattle.\\pAh!\\nTake this, too!$",
    },
    Branch {
        script: "SaffronCity_Gym_EventScript_Sabrina",
        cond: Cond::FlagSet("TM04"),
        label: "SaffronCity_Gym_Text_ExplainMarshBadgeTakeThis",
        text: "The MARSHBADGE makes POKéMON up\\nto Lv. 70 obey you.\\pStronger POKéMON will become wild,\\nignoring your orders in battle.\\pJust don't raise your POKéMON too\\nmuch to avoid that problem.\\pWait, please take this TM with you.$",
    },
    Branch {
        script: "VermilionCity_Gym_EventScript_LtSurge",
        cond: Cond::FlagSet("TM34"),
        label: "VermilionCity_Gym_Text_ExplainThunderBadgeTakeThis",
        text: "The THUNDERBADGE cranks up your\\nPOKéMON's SPEED!\\pIt also lets your POKéMON FLY\\nlightning-quick anytime, kid!\\pYou're special, kid!\\nTake this!$",
    },
    Branch {
        script: "SSAnne_CaptainsOffice_EventScript_Captain",
        cond: Cond::FlagSet("FLAG_GOT_HM01"),
        label: "SSAnne_CaptainsOffice_Text_SSAnneWillSetSailSoon",
        text: "CAPTAIN: …Whew!\\pNow that I'm not sick anymore,\\nI guess it's time.\\pThe S.S. ANNE will set sail soon!\\pFarewell, until our return to\\nVERMILION CITY!$",
    },
    Branch {
        script: "SafariZone_SecretHouse_EventScript_Attendant",
        cond: Cond::HasItem("HM03"),
        label: "SafariZone_SecretHouse_Text_ExplainSurf",
        text: "HM03 is SURF.\\pPOKéMON will be able to ferry you\\nacross water using it.\\pAnd, this HM isn't disposable, so\\nyou can use it over and over.\\pYou're super lucky for winning this\\nfabulous prize!$",
    },
    Branch {
        script: "Route16_House_EventScript_Woman",
        cond: Cond::HasItem("HM02"),
        label: "Route16_House_Text_ExplainHM02",
        text: "HM02 is FLY.\\nIt's a wonderfully convenient move.\\pPlease, put it to good use.$",
    },
    Branch {
        script: "VermilionCity_House1_EventScript_FishingGuru",
        cond: Cond::FlagSet("rod_old"),
        label: "VermilionCity_House1_Text_HowAreTheFishBiting",
        text: "Hello there, {PLAYER}!\\pHow are the fish biting?$",
    },
    Branch {
        script: "FuchsiaCity_House2_EventScript_FishingGurusBrother",
        cond: Cond::FlagSet("rod_good"),
        label: "FuchsiaCity_House2_Text_HowAreTheFishBiting",
        text: "Hello there, {PLAYER}!\\pHow are the fish biting?$",
    },
    Branch {
        script: "Route12_FishingHouse_EventScript_FishingGuruBrother",
        cond: Cond::FlagSet("rod_super"),
        label: "Route12_FishingHouse_Text_OhMagikarpAllowMeToSee",
        text: "Oh? {PLAYER}?\\nWhy, if it isn't a MAGIKARP!\\pAllow me to see it, quick!$",
    },
    Branch {
        script: "CeruleanCity_BikeShop_EventScript_Clerk",
        cond: Cond::FlagSet("got_bicycle"),
        label: "CeruleanCity_BikeShop_Text_HowDoYouLikeNewBicycle",
        text: "How do you like your new BICYCLE?\\nDo you like how it rides?\\pYou can take it out on CYCLING\\nROAD and even into caves!$",
    },
    Branch {
        script: "ViridianCity_Mart_EventScript_Clerk",
        // The ROM branches on the map's own var: 1 = the parcel errand is out
        // (`goto_if_eq VAR_MAP_SCENE_VIRIDIAN_CITY_MART, 1, …SayHiToOak`,
        // ViridianCity_Mart/scripts.inc:46), 2 = past it (the lab's ReceiveDex
        // scene raises it). The port's old `parcel_delivered` flag is gone with
        // the hand-written scene (M717).
        cond: Cond::VarEq("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 1),
        label: "ViridianCity_Mart_Text_SayHiToOakForMe",
        text: "Okay, thanks! Please say hi to\\nPROF. OAK for me, too.$",
    },
    Branch {
        script: "CeladonCity_Condominiums_1F_EventScript_TeaWoman",
        cond: Cond::FlagSet("got_tea"),
        label: "CeladonCity_Condominiums_1F_Text_MyDearMonsKeepMeCompany",
        text: "My dear POKéMON keep me company.\\nMEOWTH even brings money home!$",
    },
    Branch {
        script: "MtMoon_B2F_EventScript_Miguel",
        cond: Cond::FlagSet("FLAG_GOT_FOSSIL_FROM_MT_MOON"),
        label: "MtMoon_B2F_Text_LabOnCinnabarRegeneratesFossils",
        text: "Far away, on CINNABAR ISLAND,\\nthere's a POKéMON LAB.\\pThey do research on regenerating\\nfossils.$",
    },
    Branch {
        script: "SaffronCity_Dojo_EventScript_MasterKoichi",
        cond: Cond::FlagSet("hitmon_dojo"),
        label: "SaffronCity_Dojo_Text_StayAndTrainWithUs",
        text: "Grunt!\\nStay and train at karate with us!$",
    },
    Branch {
        script: "SaffronCity_Dojo_EventScript_HitmonleeBall",
        cond: Cond::FlagSet("hitmon_dojo"),
        label: "SaffronCity_Dojo_Text_BetterNotGetGreedy",
        text: "Better not get greedy…$",
    },
    Branch {
        script: "SaffronCity_Dojo_EventScript_HitmonchanBall",
        cond: Cond::FlagSet("hitmon_dojo"),
        label: "SaffronCity_Dojo_Text_BetterNotGetGreedy",
        text: "Better not get greedy…$",
    },
    Branch {
        script: "SaffronCity_EventScript_DoorGuardGrunt",
        // `goto_if_set FLAG_RESCUED_MR_FUJI, …DoorGuardAsleep`
        // (SaffronCity/scripts.inc:42) — the same flag the map's own
        // `OnTransition` reads to decide where he stands (M1042). The port
        // read its `marowak_calmed` stand-in here, which is one flag early: the
        // ghost is calmed on the Tower's *6F*, Fuji is rescued on 7F.
        cond: Cond::FlagSet("FLAG_RESCUED_MR_FUJI"),
        label: "SaffronCity_Text_HesTakingASnooze",
        text: "…\\nSnore…\\pHah! He's taking a snooze!$",
    },
    Branch {
        script: "VermilionCity_PokemonFanClub_EventScript_Chairman",
        cond: Cond::FlagSet("got_bike_voucher"),
        label: "VermilionCity_PokemonFanClub_Text_DidntComeToSeeAboutMonsAgain",
        text: "Hello, {PLAYER}!\\pDid you come see me about my\\nPOKéMON again?\\pNo?\\nToo bad!$",
    },
    Branch {
        script: "CeladonCity_Restaurant_EventScript_CoinCaseMan",
        cond: Cond::HasItem("COIN_CASE"),
        label: "CeladonCity_Restaurant_Text_ThoughtIdWinItBack",
        text: "I always thought I was going to\\nwin it back…$",
    },
    Branch {
        script: "Route4_PokemonCenter_1F_EventScript_MagikarpSalesman",
        cond: Cond::HasItem("MAGIKARP"),
        label: "Route4_PokemonCenter_1F_Text_IDontGiveRefunds",
        text: "MAN: Well, I don't give refunds.\\nYou knew what you were getting!$",
    },
    Branch {
        script: "FuchsiaCity_EventScript_FossilMonSign",
        cond: Cond::FlagSet("FLAG_GOT_DOME_FOSSIL"),
        label: "FuchsiaCity_Text_OmanyteSign",
        text: "Name: OMANYTE\\nAn extremely rare POKéMON that was\\lregenerated from a fossil.$",
    },
    Branch {
        script: "PokemonLeague_LoreleisRoom_EventScript_Lorelei",
        cond: Cond::TrainerDefeated("ELITE_FOUR_LORELEI"),
        label: "PokemonLeague_LoreleisRoom_Text_PostBattle",
        text: "You're better than I thought.\\nGo on ahead.\\pYou only got a taste of the\\nPOKéMON LEAGUE's power.$",
    },
    Branch {
        script: "PokemonLeague_BrunosRoom_EventScript_Bruno",
        cond: Cond::TrainerDefeated("ELITE_FOUR_BRUNO"),
        label: "PokemonLeague_BrunosRoom_Text_PostBattle",
        text: "My job is done.\\nGo face your next challenge.$",
    },
    Branch {
        script: "PokemonLeague_AgathasRoom_EventScript_Agatha",
        cond: Cond::TrainerDefeated("ELITE_FOUR_AGATHA"),
        label: "PokemonLeague_AgathasRoom_Text_PostBattle",
        text: "You win!\\pI see what the old duff sees in\\nyou now.\\pI have nothing else to say.\\nRun along now, child!$",
    },
    Branch {
        script: "PokemonLeague_LancesRoom_EventScript_Lance",
        cond: Cond::TrainerDefeated("ELITE_FOUR_LANCE"),
        label: "PokemonLeague_LancesRoom_Text_PostBattle",
        text: "I still can't believe my dragons\\nlost to you, {PLAYER}.\\pYou are now the POKéMON LEAGUE\\nCHAMPION!\\p…Or, you would have been, but\\nyou have one more challenge left.\\pThere is one more TRAINER to face!\\nHis name is…\\p{RIVAL}!\\pHe beat the ELITE FOUR before\\nyou.\\pHe is the real POKéMON LEAGUE\\nCHAMPION.$",
    },
    Branch {
        script: "ViridianCity_EventScript_OldMan",
        cond: Cond::VarEq("VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR", 1),
        label: "ViridianCity_Text_ViridiansGymLeaderReturned",
        text: "VIRIDIAN GYM's LEADER returned!$",
    },
    Branch {
        script: "IndigoPlateau_PokemonCenter_1F_EventScript_CheckSeviiIslandComplete",
        cond: Cond::FlagSet("sapphire_given"),
        label: "IndigoPlateau_PokemonCenter_1F_Text_FaceEliteFourGoodLuck",
        text: "From here on, you face the\\nELITE FOUR one by one.\\pIf you win, a door opens to the\\nnext TRAINER. Good luck!$",
    },
];

/// Whether `script` is a `MSGBOX_YESNO` with two branch replies (its rows are
/// keyed on `VAR_RESULT`): the caller asks the question first and looks the
/// reply up after the answer, never on the way in.
pub fn is_question(script: &str) -> bool {
    BRANCHES
        .iter()
        .any(|b| b.script == script && matches!(b.cond, Cond::VarEq("VAR_RESULT", _)))
}

/// The branch line for `script` under the current state, if any row matches
/// (first match in table order, mirroring the script's own if-chain).
pub fn branch_text(script: &str, ctx: &CondCtx) -> Option<&'static Branch> {
    BRANCHES
        .iter()
        .find(|b| b.script == script && b.cond.matches(ctx))
}

/// All rows for one script (audit/tests).
pub fn rows_for(script: &str) -> Vec<&'static Branch> {
    BRANCHES.iter().filter(|b| b.script == script).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx<'a>(flags: &'a [String], defeated: &'a [String], vars: &'a VarStore) -> CondCtx<'a> {
        static BAG: std::sync::OnceLock<Bag> = std::sync::OnceLock::new();
        let bag = BAG.get_or_init(Bag::starter);
        CondCtx {
            story_flags: flags,
            defeated_trainers: defeated,
            vars,
            bag,
            player_male: true,
        }
    }

    /// Every gym guide flips to its post-victory line once that leader is down.
    #[test]
    fn gym_guides_switch_on_the_badge() {
        let vars = VarStore::new();
        for (script, leader) in [
            ("PewterCity_Gym_EventScript_GymGuy", "LEADER_BROCK"),
            ("CeruleanCity_Gym_EventScript_GymGuy", "LEADER_MISTY"),
            ("VermilionCity_Gym_EventScript_GymGuy", "LEADER_LT_SURGE"),
            ("CeladonCity_GameCorner_EventScript_GymGuy", "LEADER_ERIKA"),
            ("FuchsiaCity_Gym_EventScript_GymGuy", "LEADER_KOGA"),
            ("SaffronCity_Gym_EventScript_GymGuy", "LEADER_SABRINA"),
            ("CinnabarIsland_Gym_EventScript_GymGuy", "LEADER_BLAINE"),
            ("ViridianCity_Gym_EventScript_GymGuy", "LEADER_GIOVANNI"),
        ] {
            let none: Vec<String> = Vec::new();
            assert!(branch_text(script, &ctx(&none, &none, &vars)).is_none(), "{script}");
            let won = vec![leader.to_string()];
            assert!(branch_text(script, &ctx(&none, &won, &vars)).is_some(), "{script}");
        }
    }

    /// Flag-gated lines only fire with the flag set, and the var ones only on
    /// their exact value.
    #[test]
    fn flag_and_var_gates_are_exact() {
        let mut vars = VarStore::new();
        let flags = vec!["saffron_rockets_gone".to_string()];
        let none: Vec<String> = Vec::new();
        assert!(branch_text("SaffronCity_PokemonCenter_1F_EventScript_Youngster",
                             &ctx(&flags, &none, &vars)).is_some());
        assert!(branch_text("SaffronCity_PokemonCenter_1F_EventScript_Youngster",
                             &ctx(&none, &none, &vars)).is_none());
        // VAR_MAP_SCENE_VERMILION_CITY == 3 is "the ship has left".
        assert!(branch_text("VermilionCity_EventScript_OldMan1",
                             &ctx(&none, &none, &vars)).is_none());
        vars.set("VAR_MAP_SCENE_VERMILION_CITY", 3);
        assert!(branch_text("VermilionCity_EventScript_OldMan1",
                             &ctx(&none, &none, &vars)).is_some());
        vars.set("VAR_MAP_SCENE_VERMILION_CITY", 2);
        assert!(branch_text("VermilionCity_EventScript_OldMan1",
                             &ctx(&none, &none, &vars)).is_none());
    }

    /// `VAR_FACING` picks the museum scientist's "behind the counter" line:
    /// west/south/north all share it, east (the front desk) does not.
    #[test]
    fn facing_var_selects_the_counter_line() {
        let mut vars = VarStore::new();
        let none: Vec<String> = Vec::new();
        let script = "PewterCity_Museum_1F_EventScript_Scientist1";
        assert!(branch_text(script, &ctx(&none, &none, &vars)).is_none(), "east/front");
        for facing in [1u16, 2, 3] {
            vars.set("VAR_FACING", facing);
            assert!(branch_text(script, &ctx(&none, &none, &vars)).is_some(), "{facing}");
        }
        vars.set("VAR_FACING", 4); // DIR_EAST
        assert!(branch_text(script, &ctx(&none, &none, &vars)).is_none());
    }

    /// Generic Legacy `HasItem` rows read the bag.
    #[test]
    fn has_item_reads_the_bag() {
        let vars = VarStore::new();
        let none: Vec<String> = Vec::new();
        let mut bag = Bag::starter();
        let script = "SafariZone_SecretHouse_EventScript_Attendant";
        {
            let ctx = CondCtx {
                story_flags: &none,
                defeated_trainers: &none,
                vars: &vars,
                bag: &bag,
                player_male: true,
            };
            assert!(branch_text(script, &ctx).is_none(), "no HM03 yet");
        }
        bag.add("HM03", 1);
        let ctx = CondCtx {
            story_flags: &none,
            defeated_trainers: &none,
            vars: &vars,
            bag: &bag,
            player_male: true,
        };
        assert!(branch_text(script, &ctx).is_some(), "HM03 in the bag");
    }

    /// The original captain script tests FLAG_GOT_HM01, never checkitem.
    #[test]
    fn captain_farewell_requires_receipt_flag_independently_of_inventory() {
        let vars=VarStore::new();let none:Vec<String>=Vec::new();let mut bag=Bag::starter();
        let script="SSAnne_CaptainsOffice_EventScript_Captain";
        assert!(bag.add("HM01",1));
        let ctx=CondCtx {story_flags:&none,defeated_trainers:&none,vars:&vars,bag:&bag,player_male:true};
        assert!(branch_text(script,&ctx).is_none(),"an unrelated inventory copy is not a receipt");
        assert!(bag.take("HM01"));let flags=vec!["FLAG_GOT_HM01".to_string()];
        let ctx=CondCtx {story_flags:&flags,defeated_trainers:&none,vars:&vars,bag:&bag,player_male:false};
        assert_eq!(branch_text(script,&ctx).unwrap().label,"SSAnne_CaptainsOffice_Text_SSAnneWillSetSailSoon");
    }

    /// `FlagUnset` is the "hasn't happened yet" side (Viridian's woman before
    /// the old man lets the road open).
    #[test]
    fn flag_unset_rows_fire_while_the_flag_is_absent() {
        let vars = VarStore::new();
        let none: Vec<String> = Vec::new();
        let script = "ViridianCity_EventScript_Woman";
        assert!(branch_text(script, &ctx(&none, &none, &vars)).is_some());
        let done = vec!["old_man_tutorial_done".to_string()];
        assert!(branch_text(script, &ctx(&done, &none, &vars)).is_none());
    }
}
