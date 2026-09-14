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
}

/// What a condition is evaluated against.
pub struct CondCtx<'a> {
    pub story_flags: &'a [String],
    pub defeated_trainers: &'a [String],
    pub vars: &'a VarStore,
}

impl Cond {
    pub fn matches(&self, ctx: &CondCtx) -> bool {
        match *self {
            Cond::TrainerDefeated(t) => ctx.defeated_trainers.iter().any(|d| d == t),
            Cond::FlagSet(f) => ctx.story_flags.iter().any(|s| s == f),
            Cond::FlagUnset(f) => !ctx.story_flags.iter().any(|s| s == f),
            Cond::VarEq(v, n) => ctx.vars.get(v) == n,
            Cond::VarGe(v, n) => ctx.vars.get(v) >= n,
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
        cond: Cond::FlagSet("marowak_calmed"),
        label: "LavenderTown_House1_Text_GhostOfPokemonTowerIsGone",
        text: "The ghost of POKéMON TOWER is\\ngone!\\pSomeone must have soothed its\\nrestless spirit!$",
    },
    Branch {
        script: "LavenderTown_VolunteerPokemonHouse_EventScript_Youngster",
        cond: Cond::FlagSet("marowak_calmed"),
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
        script: "Route11_EastEntrance_2F_EventScript_LeftBinoculars",
        cond: Cond::FlagSet("woke_up_route12_snorlax"),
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
        CondCtx { story_flags: flags, defeated_trainers: defeated, vars }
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
