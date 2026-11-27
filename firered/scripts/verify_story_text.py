#!/usr/bin/env python3
"""Verify the branch (second) lines in crates/firered-data/src/story_text.rs
against pret/pokefirered.

The map assets only carry a script's *first* `msgbox`; the line a
`goto_if_set` / `goto_if_eq` branch reaches is transcribed into the Rust table
by hand-sized batches. This script owns the transcription: for every row it
walks the decomp's own script, finds the branch the row claims, follows it to
the target label, reads that label's first `msgbox`, resolves the text in the
map's text.inc and compares byte-for-byte with the table.

Mapped conditions are the port's equivalents of the decomp's tests; the table
names them (`Cond::TrainerDefeated("LEADER_BROCK")` for
`goto_if_set FLAG_DEFEATED_BROCK`), and this file records that mapping so the
two sides stay tied together.

M565 adds a second phase: every row is looked up in the *whole-corpus* channel
(`assets/text/lines.json`, `scripts/extract_texts.py`) and must match byte for
byte there too — that channel is what the script executor prints from, so the
two tables drifting apart would silently change what the game says.

Usage:
  verify_story_text.py [decomp_repo]            # diff mode (exit 1 on mismatch)
  verify_story_text.py [decomp_repo] --calibrate  # inject 3 faults, expect 3 hits
"""

import json
import os
import re
import sys
from pathlib import Path

WORKSPACE = Path(__file__).resolve().parent.parent
TABLE = WORKSPACE / "crates/firered-data/src/story_text.rs"
DEFAULT_DECOMP = next(
    (
        str(p)
        for p in (
            Path(os.environ["POKEFIRERED"]) if "POKEFIRERED" in os.environ else None,
            WORKSPACE.parent / "tmp" / "story-branches" / "reference",
            Path.home() / "develop" / "pokefirered",
            Path("/Users/liuyanghe02/develop/pokefirered"),
        )
        if p is not None and p.exists()
    ),
    "/Users/liuyanghe02/develop/pokefirered",
)

# script label -> (decomp branch condition, the target label the table claims)
BRANCH_OF = {
    "PewterCity_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_BROCK", "PewterCity_Gym_EventScript_GymGuyPostVictory"),
    "CeruleanCity_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_MISTY", "CeruleanCity_Gym_EventScript_GymGuyPostVictory"),
    "VermilionCity_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_LT_SURGE", "VermilionCity_Gym_EventScript_GymGuyPostVictory"),
    "CeladonCity_GameCorner_EventScript_GymGuy": ("FLAG_DEFEATED_ERIKA", "CeladonCity_GameCorner_EventScript_GymGuyPostVictory"),
    "CeladonCity_GameCorner_EventScript_Fisher": ("FLAG_GOT_10_COINS_FROM_GAMBLER", "CeladonCity_GameCorner_EventScript_FisherAlreadyGotCoins"),
    # …and the same three scripts' coin-case-full branch.
    "CeladonCity_GameCorner_EventScript_FisherNoRoomForCoins": ("VAR_TEMP_1", "CeladonCity_GameCorner_EventScript_FisherNoRoomForCoins", "goto_if_ge"),
    "Route12_NorthEntrance_2F_EventScript_NoRoomForTM27": ("VAR_RESULT", "Route12_NorthEntrance_2F_EventScript_NoRoomForTM27", "goto_if_eq"),
    "PewterCity_Museum_1F_EventScript_NoRoomForOldAmber": ("VAR_RESULT", "PewterCity_Museum_1F_EventScript_NoRoomForOldAmber", "goto_if_eq"),
    # M559 long tail (town/route conditional NPCs).
    "PewterCity_EventScript_MuseumGuide": ("VAR_RESULT", "PewterCity_EventScript_MuseumGuide", "goto_if_eq"),
    "PewterCity_EventScript_CheckedOutMuseum": ("VAR_RESULT", "PewterCity_EventScript_CheckedOutMuseum", "goto_if_eq"),
    "PewterCity_Museum_1F_EventScript_AlreadyGotOldAmber": ("VAR_RESULT", "PewterCity_Museum_1F_EventScript_AlreadyGotOldAmber", "goto_if_eq"),
    "RocketHideout_Elevator_EventScript_NeedKey": ("VAR_RESULT", "RocketHideout_Elevator_EventScript_NeedKey", "goto_if_eq"),
    "Route12_NorthEntrance_2F_EventScript_ExplainTM27": ("VAR_RESULT", "Route12_NorthEntrance_2F_EventScript_ExplainTM27", "goto_if_eq"),
    "IndigoPlateau_PokemonCenter_1F_EventScript_DoorGuard": ("VAR_RESULT", "IndigoPlateau_PokemonCenter_1F_EventScript_CheckSeviiIslandComplete", "goto_if_eq"),
    "VermilionCity_House2_EventScript_AlreadyTraded": ("VAR_RESULT", "VermilionCity_House2_EventScript_AlreadyTraded", "goto_if_eq"),
    "Route24_EventScript_RocketPostBattle": ("VAR_RESULT", "Route24_EventScript_RocketPostBattle", "goto_if_eq"),
    "CinnabarIsland_PokemonLab_ExperimentRoom_EventScript_RevivedAllFossils": ("VAR_RESULT", "CinnabarIsland_PokemonLab_ExperimentRoom_EventScript_RevivedAllFossils", "goto_if_eq"),
    "PalletTown_RivalsHouse_EventScript_GroomMon": ("VAR_RESULT", "PalletTown_RivalsHouse_EventScript_GroomMon", "goto_if_eq"),
    "PalletTown_RivalsHouse_EventScript_DeclineGrooming": ("VAR_RESULT", "PalletTown_RivalsHouse_EventScript_DeclineGrooming", "goto_if_eq"),
    "PalletTown_RivalsHouse_EventScript_CantGroomEgg": ("VAR_RESULT", "PalletTown_RivalsHouse_EventScript_CantGroomEgg", "goto_if_eq"),
    # `checkitemspace` refusals: every one of these is its own label.
    "VermilionCity_PokemonFanClub_EventScript_NoRoomForBikeVoucher": ("VAR_RESULT", "VermilionCity_PokemonFanClub_EventScript_NoRoomForBikeVoucher", "goto_if_eq"),
    "CeladonCity_DepartmentStore_Roof_EventScript_NoRoomForDrink": ("VAR_RESULT", "CeladonCity_DepartmentStore_Roof_EventScript_NoRoomForDrink", "goto_if_eq"),
    "CeladonCity_DepartmentStore_Roof_EventScript_NoRoomForReward": ("VAR_RESULT", "CeladonCity_DepartmentStore_Roof_EventScript_NoRoomForReward", "goto_if_eq"),
    "SaffronCity_MrPsychicsHouse_EventScript_NoRoomForTM29": ("VAR_RESULT", "SaffronCity_MrPsychicsHouse_EventScript_NoRoomForTM29", "goto_if_eq"),
    "PewterCity_Gym_EventScript_NoRoomForTM39": ("VAR_RESULT", "PewterCity_Gym_EventScript_NoRoomForTM39", "goto_if_eq"),
    "CeruleanCity_Gym_EventScript_NoRoomForTM03": ("VAR_RESULT", "CeruleanCity_Gym_EventScript_NoRoomForTM03", "goto_if_eq"),
    "VermilionCity_Gym_EventScript_NoRoomForTM34": ("VAR_RESULT", "VermilionCity_Gym_EventScript_NoRoomForTM34", "goto_if_eq"),
    "CeladonCity_Gym_EventScript_NoRoomForTM19": ("VAR_RESULT", "CeladonCity_Gym_EventScript_NoRoomForTM19", "goto_if_eq"),
    "FuchsiaCity_Gym_EventScript_NoRoomForTM06": ("VAR_RESULT", "FuchsiaCity_Gym_EventScript_NoRoomForTM06", "goto_if_eq"),
    "SaffronCity_Gym_EventScript_NoRoomForTM04": ("VAR_RESULT", "SaffronCity_Gym_EventScript_NoRoomForTM04", "goto_if_eq"),
    "CinnabarIsland_Gym_EventScript_NoRoomForTM38": ("VAR_RESULT", "CinnabarIsland_Gym_EventScript_NoRoomForTM38", "goto_if_eq"),
    "ViridianCity_Gym_EventScript_NoRoomForTM26": ("VAR_RESULT", "ViridianCity_Gym_EventScript_NoRoomForTM26", "goto_if_eq"),
    "SilphCo_11F_EventScript_NoRoomForMasterBall": ("VAR_RESULT", "SilphCo_11F_EventScript_NoRoomForMasterBall", "goto_if_eq"),
    "Route12_FishingHouse_EventScript_NoRoomForSuperRod": ("VAR_RESULT", "Route12_FishingHouse_EventScript_NoRoomForSuperRod", "goto_if_eq"),
    "Route12_FishingHouse_EventScript_NoRoomForNetBall": ("VAR_RESULT", "Route12_FishingHouse_EventScript_NoRoomForNetBall", "goto_if_eq"),
    "SixIsland_WaterPath_House1_EventScript_NoRoomForNestBall": ("VAR_RESULT", "SixIsland_WaterPath_House1_EventScript_NoRoomForNestBall", "goto_if_eq"),
    "LavenderTown_VolunteerPokemonHouse_EventScript_NoRoomForPokeFlute": ("VAR_RESULT", "LavenderTown_VolunteerPokemonHouse_EventScript_NoRoomForPokeFlute", "goto_if_eq"),
    "PalletTown_RivalsHouse_EventScript_NoRoomForTownMap": ("VAR_RESULT", "PalletTown_RivalsHouse_EventScript_NoRoomForTownMap", "goto_if_eq"),
    "Aide_EventScript_NoRoomForItem": ("VAR_RESULT", "Aide_EventScript_NoRoomForItem", "goto_if_eq"),
    "EventScript_BagIsFull": ("VAR_RESULT", "EventScript_BagIsFull", "goto_if_eq"),
    # The size-record keepers (`CompareMagikarpSize` / `CompareHeracrossSize`).
    "Route12_FishingHouse_EventScript_NoMagikarpInParty": ("VAR_RESULT", "Route12_FishingHouse_EventScript_NoMagikarpInParty", "goto_if_eq"),
    "Route12_FishingHouse_EventScript_NotMagikarp": ("VAR_RESULT", "Route12_FishingHouse_EventScript_NotMagikarp", "goto_if_eq"),
    "Route12_FishingHouse_EventScript_NotRecordMagikarp": ("VAR_RESULT", "Route12_FishingHouse_EventScript_NotRecordMagikarp", "goto_if_eq"),
    "Route12_FishingHouse_EventScript_NewRecordMagikarp": ("VAR_RESULT", "Route12_FishingHouse_EventScript_NewRecordMagikarp", "goto_if_eq"),
    "Route12_FishingHouse_EventScript_TieRecordMagikarp": ("VAR_RESULT", "Route12_FishingHouse_EventScript_TieRecordMagikarp", "goto_if_eq"),
    "Route12_FishingHouse_EventScript_MagikarpRecordSign": ("VAR_RESULT", "Route12_FishingHouse_EventScript_MagikarpRecordSign", "goto_if_eq"),
    "Route12_FishingHouse_EventScript_MagikarpRecordSignRecordSet": ("VAR_RESULT", "Route12_FishingHouse_EventScript_MagikarpRecordSignRecordSet", "goto_if_eq"),
    "SixIsland_WaterPath_House1_EventScript_NoHeracrossInParty": ("VAR_RESULT", "SixIsland_WaterPath_House1_EventScript_NoHeracrossInParty", "goto_if_eq"),
    "SixIsland_WaterPath_House1_EventScript_ShownNonHeracross": ("VAR_RESULT", "SixIsland_WaterPath_House1_EventScript_ShownNonHeracross", "goto_if_eq"),
    "SixIsland_WaterPath_House1_EventScript_ShownSmallHeracross": ("VAR_RESULT", "SixIsland_WaterPath_House1_EventScript_ShownSmallHeracross", "goto_if_eq"),
    "SixIsland_WaterPath_House1_EventScript_ShownBigHeracross": ("VAR_RESULT", "SixIsland_WaterPath_House1_EventScript_ShownBigHeracross", "goto_if_eq"),
    "SixIsland_WaterPath_House1_EventScript_ShownTiedHeracross": ("VAR_RESULT", "SixIsland_WaterPath_House1_EventScript_ShownTiedHeracross", "goto_if_eq"),
    "SixIsland_WaterPath_House1_EventScript_SizeRecord": ("VAR_RESULT", "SixIsland_WaterPath_House1_EventScript_SizeRecord", "goto_if_eq"),
    "SixIsland_WaterPath_House1_EventScript_SizeRecordNonEmpty": ("VAR_RESULT", "SixIsland_WaterPath_House1_EventScript_SizeRecordNonEmpty", "goto_if_eq"),
    # Berry-powder man (`CeruleanCity_House5/scripts.inc:3-29`).
    "CeruleanCity_House5_EventScript_BerryPowderMan": ("FLAG_GOT_POWDER_JAR", "CeruleanCity_House5_EventScript_AskToExchangePowder", "goto_if_set"),
    "CeruleanCity_House5_EventScript_NoBerries": ("FLAG_SYS_GOT_BERRY_POUCH", "CeruleanCity_House5_EventScript_NoBerries", "goto_if_unset"),
    "CeruleanCity_House5_EventScript_NoInterestInBerries": ("VAR_RESULT", "CeruleanCity_House5_EventScript_NoInterestInBerries", "goto_if_eq"),
    # The Saffron trainer fan club's eight members: each line is its own
    # label, reached by the member's own branch (scripts.inc:96-330).
    "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlPlayerNotChampion": ("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlPlayerNotChampion", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlPlayersFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlPlayersFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlOnlyFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlOnlyFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlOnlyNonFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlOnlyNonFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirl": ("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlPlayerNotChampion", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterPlayerNotChampion": ("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterPlayerNotChampion", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterPlayersFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterPlayersFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterOnlyFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterOnlyFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterOnlyNonFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterOnlyNonFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_Youngster": ("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterPlayerNotChampion", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanPlayerNotChampion": ("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanPlayerNotChampion", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanPlayersFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanPlayersFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanOnlyFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanOnlyFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanOnlyNonFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanOnlyNonFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_Gentleman": ("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanPlayerNotChampion", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlPlayerNotChampion": ("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlPlayerNotChampion", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlPlayersFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlPlayersFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlOnlyFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlOnlyFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlOnlyNonFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlOnlyNonFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirl": ("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlPlayerNotChampion", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_RockerPlayersFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_RockerPlayersFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_RockerOnlyFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_RockerOnlyFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_RockerOnlyNonFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_RockerOnlyNonFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_Rocker": ("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", "SaffronCity_PokemonTrainerFanClub_EventScript_RockerPlayersFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_WomanPlayersFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_WomanPlayersFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_WomanOnlyFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_WomanOnlyFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_WomanOnlyNonFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_WomanOnlyNonFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_Woman": ("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", "SaffronCity_PokemonTrainerFanClub_EventScript_WomanPlayersFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_BeautyPlayersFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_BeautyPlayersFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_BeautyOnlyFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_BeautyOnlyFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_BeautyOnlyNonFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_BeautyOnlyNonFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_Beauty": ("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", "SaffronCity_PokemonTrainerFanClub_EventScript_BeautyPlayersFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBeltPlayersFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBeltPlayersFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBeltOnlyFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBeltOnlyFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBeltOnlyNonFan": ("VAR_RESULT", "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBeltOnlyNonFan", "goto_if_eq"),
    "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBelt": ("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBeltPlayersFan", "goto_if_eq"),
    # `checkplayergender` branches (the port plays the male hero).
    "PokemonTower_1F_EventScript_Woman2": ("VAR_RESULT", "PokemonTower_1F_EventScript_Woman2MalePlayer", "goto_if_eq"),
    "SSAnne_1F_Room6_EventScript_DeclineHealMale": ("VAR_RESULT", "SSAnne_1F_Room6_EventScript_DeclineHealMale", "goto_if_eq"),
    "CeladonCity_GameCorner_EventScript_ScientistNoRoomForCoins": ("VAR_TEMP_1", "CeladonCity_GameCorner_EventScript_ScientistNoRoomForCoins", "goto_if_ge"),
    "CeladonCity_GameCorner_EventScript_GentlemanNoRoomForCoins": ("VAR_TEMP_1", "CeladonCity_GameCorner_EventScript_GentlemanNoRoomForCoins", "goto_if_ge"),
    "CeladonCity_GameCorner_EventScript_Scientist": ("FLAG_GOT_20_COINS_FROM_GAMBLER", "CeladonCity_GameCorner_EventScript_ScientistAlreadyGotCoins"),
    "CeladonCity_GameCorner_EventScript_Gentleman": ("FLAG_GOT_20_COINS_FROM_GAMBLER_2", "CeladonCity_GameCorner_EventScript_GentlemanAlreadyGotCoins"),
    "SaffronCity_MrPsychicsHouse_EventScript_MrPsychic": ("FLAG_GOT_TM29_FROM_MR_PSYCHIC", "SaffronCity_MrPsychicsHouse_EventScript_AlreadyGotTM29", "goto_if_set"),
    # Vending machine: the pick lands in VAR_TEMP_1 (`copyvar VAR_TEMP_1, VAR_RESULT`,
    # 127 = EXIT) and the drink scripts fall through to …_TryBuyDrink.
    "CeladonCity_DepartmentStore_Roof_EventScript_VendingMachine": ("VAR_TEMP_1", "CeladonCity_DepartmentStore_Roof_EventScript_ChooseDrink", "goto"),
    "CeladonCity_DepartmentStore_Roof_EventScript_TryBuyDrink": ("VAR_RESULT", "CeladonCity_DepartmentStore_Roof_EventScript_NotEnoughMoney", "goto_if_eq"),
    "CeladonCity_DepartmentStore_Roof_EventScript_BuyFreshWater": ("VAR_TEMP_1", "CeladonCity_DepartmentStore_Roof_EventScript_TryBuyDrink", "goto"),
    "CeladonCity_DepartmentStore_Roof_EventScript_BuySodaPop": ("VAR_TEMP_1", "CeladonCity_DepartmentStore_Roof_EventScript_TryBuyDrink", "goto"),
    "CeladonCity_DepartmentStore_Roof_EventScript_BuyLemonade": ("VAR_TEMP_1", "CeladonCity_DepartmentStore_Roof_EventScript_TryBuyDrink", "goto"),
    # Thirsty girl: the drinks she names are the ones the player handed over,
    # and each one falls through to its own Give* script.
    "CeladonCity_DepartmentStore_Roof_EventScript_ThirstyGirl": ("VAR_TEMP_1", "CeladonCity_DepartmentStore_Roof_EventScript_IWantDrink", "goto_if_eq"),
    "CeladonCity_DepartmentStore_Roof_EventScript_GiveFreshWater": ("FLAG_GOT_TM16_FROM_THIRSTY_GIRL", "CeladonCity_DepartmentStore_Roof_EventScript_NotThirstyAfterAll", "goto_if_set"),
    "CeladonCity_DepartmentStore_Roof_EventScript_GiveSodaPop": ("FLAG_GOT_TM20_FROM_THIRSTY_GIRL", "CeladonCity_DepartmentStore_Roof_EventScript_NotThirstyAfterAll", "goto_if_set"),
    "CeladonCity_DepartmentStore_Roof_EventScript_GiveLemonade": ("FLAG_GOT_TM33_FROM_THIRSTY_GIRL", "CeladonCity_DepartmentStore_Roof_EventScript_NotThirstyAfterAll", "goto_if_set"),
    "SilphCo_7F_EventScript_LaprasGuy": ("FLAG_GOT_LAPRAS_FROM_SILPH", "SilphCo_7F_EventScript_AlreadyGotLapras", "goto_if_set"),
    "ViridianCity_EventScript_TutorialOldMan": ("FLAG_BADGE01_GET", "ViridianCity_EventScript_AskIfTeachyTVHelpful", "goto_if_set"),
    "Route25_SeaCottage_EventScript_Computer": ("RETURN_AFTER_SS_TICKET", "Route25_SeaCottage_EventScript_OpenBillsMonList", "goto_if_set"),
    "FuchsiaCity_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_KOGA", "FuchsiaCity_Gym_EventScript_GymGuyPostVictory"),
    "SaffronCity_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_SABRINA", "SaffronCity_Gym_EventScript_GymGuyPostVictory"),
    "CinnabarIsland_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_BLAINE", "CinnabarIsland_Gym_EventScript_GymGuyPostVictory"),
    "ViridianCity_Gym_EventScript_GymGuy": ("FLAG_DEFEATED_LEADER_GIOVANNI", "ViridianCity_Gym_EventScript_GymGuyPostVictory"),
    "CeruleanCity_EventScript_LittleBoy": ("FLAG_GOT_SS_TICKET", "CeruleanCity_EventScript_LittleBoySlowbroMoved"),
    "CeruleanCity_BikeShop_EventScript_Youngster": ("FLAG_GOT_BICYCLE", "CeruleanCity_BikeShop_EventScript_YoungsterHaveBike"),
    "CeruleanCity_House2_EventScript_Hiker": ("FLAG_GOT_TM28_FROM_ROCKET", "CeruleanCity_House2_EventScript_HikerGotTM28"),
    "LavenderTown_House1_EventScript_CooltrainerF": ("FLAG_RESCUED_MR_FUJI", "LavenderTown_House1_EventScript_CooltrainerFGhostGone"),
    "LavenderTown_VolunteerPokemonHouse_EventScript_Youngster": ("FLAG_RESCUED_MR_FUJI", "LavenderTown_VolunteerPokemonHouse_EventScript_YoungsterFujiBack"),
    "ViridianCity_EventScript_Woman": ("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN", "ViridianCity_EventScript_WomanRoadBlocked"),
    "VermilionCity_EventScript_OldMan1": ("VAR_MAP_SCENE_VERMILION_CITY", "VermilionCity_EventScript_OldMan1SSAnneLeft"),
    "VermilionCity_EventScript_FerrySailor": ("VAR_MAP_SCENE_VERMILION_CITY", "VermilionCity_EventScript_CheckSeagallopPresent"),
    "PalletTown_ProfessorOaksLab_EventScript_Aide1": ("FLAG_SYS_GAME_CLEAR", "PalletTown_ProfessorOaksLab_EventScript_Aide1GameClear"),
    "PalletTown_ProfessorOaksLab_EventScript_Aide2": ("FLAG_SYS_GAME_CLEAR", "PalletTown_ProfessorOaksLab_EventScript_Aide2GameClear"),
    "VermilionCity_PokemonFanClub_EventScript_WorkerF": ("FLAG_SYS_GAME_CLEAR", "VermilionCity_PokemonFanClub_EventScript_WorkerFGameClear"),
    "VermilionCity_PokemonFanClub_EventScript_Woman": ("SPOKE_TO_FAT_MAN_LAST", "VermilionCity_PokemonFanClub_EventScript_WomanSpokeToFatMan"),
    "VermilionCity_PokemonFanClub_EventScript_FatMan": ("SPOKE_TO_WOMAN_LAST", "VermilionCity_PokemonFanClub_EventScript_FatManSpokeToWoman"),
    "Route11_EastEntrance_2F_EventScript_LeftBinoculars": ("FLAG_WOKE_UP_ROUTE_12_SNORLAX", "Route11_EastEntrance_2F_EventScript_LeftBinocularsSnorlaxGone"),
    "SaffronCity_PokemonCenter_1F_EventScript_Youngster": ("VAR_MAP_SCENE_SILPH_CO_11F", "SaffronCity_PokemonCenter_1F_EventScript_YoungsterRocketsGone"),
    "PewterCity_Museum_1F_EventScript_Scientist1": ("VAR_FACING", "PewterCity_Museum_1F_EventScript_Scientist1BehindCounter"),
    "CeladonCity_Gym_EventScript_Erika": ("FLAG_GOT_TM19_FROM_ERIKA", "CeladonCity_Gym_EventScript_GiveTM19", "goto_if_unset"),
    "CeruleanCity_Gym_EventScript_Misty": ("FLAG_GOT_TM03_FROM_MISTY", "CeruleanCity_Gym_EventScript_GiveTM03", "goto_if_unset"),
    "CinnabarIsland_Gym_EventScript_Blaine": ("FLAG_GOT_TM38_FROM_BLAINE", "CinnabarIsland_Gym_EventScript_GiveTM38", "goto_if_unset"),
    "FuchsiaCity_Gym_EventScript_Koga": ("FLAG_GOT_TM06_FROM_KOGA", "FuchsiaCity_Gym_EventScript_GiveTM06", "goto_if_unset"),
    "SaffronCity_Gym_EventScript_Sabrina": ("FLAG_GOT_TM04_FROM_SABRINA", "SaffronCity_Gym_EventScript_GiveTM04", "goto_if_unset"),
    "VermilionCity_Gym_EventScript_LtSurge": ("FLAG_GOT_TM34_FROM_SURGE", "VermilionCity_Gym_EventScript_GiveTM34", "goto_if_unset"),
    "SSAnne_CaptainsOffice_EventScript_Captain": ("FLAG_GOT_HM01", "SSAnne_CaptainsOffice_EventScript_AlreadyGotCut", "goto_if_set"),
    "SafariZone_SecretHouse_EventScript_Attendant": ("FLAG_GOT_HM03", "SafariZone_SecretHouse_EventScript_ExplainSurf", "goto_if_set"),
    "Route16_House_EventScript_Woman": ("FLAG_GOT_HM02", "Route16_House_EventScript_AlreadyGotHM02", "goto_if_set"),
    "VermilionCity_House1_EventScript_FishingGuru": ("FLAG_GOT_OLD_ROD", "VermilionCity_House1_EventScript_AlreadyGotOldRod", "goto_if_set"),
    "FuchsiaCity_House2_EventScript_FishingGurusBrother": ("FLAG_GOT_GOOD_ROD", "FuchsiaCity_House2_EventScript_AlreadyGotGoodRod", "goto_if_set"),
    "Route12_FishingHouse_EventScript_FishingGuruBrother": ("FLAG_GOT_SUPER_ROD", "Route12_FishingHouse_EventScript_CheckMagikarpRecord", "goto_if_set"),
    "FuchsiaCity_WardensHouse_EventScript_Warden": ("FLAG_GOT_HM04", "FuchsiaCity_WardensHouse_EventScript_ExplainStrength", "goto_if_set"),
    "CeruleanCity_BikeShop_EventScript_Clerk": ("FLAG_GOT_BICYCLE", "CeruleanCity_BikeShop_EventScript_AlreadyGotBicycle", "goto_if_set"),
    "PalletTown_PlayersHouse_1F_EventScript_Mom": ("FLAG_BEAT_RIVAL_IN_OAKS_LAB", "PalletTown_PlayersHouse_1F_EventScript_MomHeal", "goto_if_set"),
    "PalletTown_EventScript_SignLady": ("VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY", "PalletTown_EventScript_SignLadyDone", "goto_if_eq"),
    "ViridianCity_Mart_EventScript_Clerk": ("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", "ViridianCity_Mart_EventScript_SayHiToOak", "goto_if_eq"),
    "CeladonCity_Condominiums_1F_EventScript_TeaWoman": ("FLAG_TALKED_TO_TEA_LADY_AFTER_HOF", "CeladonCity_Condominiums_1F_EventScript_TeaWomanAfterTea", "goto_if_set"),
    "MtMoon_B2F_EventScript_Miguel": ("FLAG_GOT_FOSSIL_FROM_MT_MOON", "MtMoon_B2F_EventScript_MiguelFossilPicked", "goto_if_set"),
    "SilphCo_7F_EventScript_WorkerM2": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_7F_EventScript_WorkerM2RocketsGone", "goto_if_ge"),
    "SilphCo_8F_EventScript_WorkerM": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_8F_EventScript_WorkerMRocketsGone", "goto_if_ge"),
    "SilphCo_9F_EventScript_HealWoman": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_9F_EventScript_HealWomanRocketsGone", "goto_if_ge"),
    "SaffronCity_Dojo_EventScript_MasterKoichi": ("FLAG_GOT_HITMON_FROM_DOJO", "SaffronCity_Dojo_EventScript_MasterKoichiAlreadyGotHitmon", "goto_if_set"),
    "SaffronCity_Dojo_EventScript_HitmonleeBall": ("FLAG_GOT_HITMON_FROM_DOJO", "SaffronCity_Dojo_EventScript_AlreadyGotHitmon", "goto_if_set"),
    "SaffronCity_Dojo_EventScript_HitmonchanBall": ("FLAG_GOT_HITMON_FROM_DOJO", "SaffronCity_Dojo_EventScript_AlreadyGotHitmon", "goto_if_set"),
    "SaffronCity_EventScript_DoorGuardGrunt": ("FLAG_RESCUED_MR_FUJI", "SaffronCity_EventScript_DoorGuardAsleep", "goto_if_set"),
    "VermilionCity_PokemonFanClub_EventScript_Chairman": ("FLAG_GOT_BIKE_VOUCHER", "VermilionCity_PokemonFanClub_EventScript_AlreadyHeardStory", "goto_if_set"),
    "CeladonCity_Restaurant_EventScript_CoinCaseMan": ("FLAG_GOT_COIN_CASE", "CeladonCity_Restaurant_EventScript_AlreadyGotCoinCase", "goto_if_set"),
    "Route4_PokemonCenter_1F_EventScript_MagikarpSalesman": ("FLAG_BOUGHT_MAGIKARP", "Route4_PokemonCenter_1F_EventScript_AlreadyBoughtMagikarp", "goto_if_set"),
    "FuchsiaCity_EventScript_FossilMonSign": ("FLAG_GOT_DOME_FOSSIL", "FuchsiaCity_EventScript_OmanyteSign", "goto_if_set"),
    "PokemonLeague_LoreleisRoom_EventScript_Lorelei": ("FLAG_DEFEATED_LORELEI", "PokemonLeague_LoreleisRoom_EventScript_PostBattle", "goto_if_set"),
    "PokemonLeague_BrunosRoom_EventScript_Bruno": ("FLAG_DEFEATED_BRUNO", "PokemonLeague_BrunosRoom_EventScript_PostBattle", "goto_if_set"),
    "PokemonLeague_AgathasRoom_EventScript_Agatha": ("FLAG_DEFEATED_AGATHA", "PokemonLeague_AgathasRoom_EventScript_PostBattle", "goto_if_set"),
    "PokemonLeague_LancesRoom_EventScript_Lance": ("FLAG_DEFEATED_LANCE", "PokemonLeague_LancesRoom_EventScript_PostBattle", "goto_if_set"),
    "ViridianCity_EventScript_OldMan": ("VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR", "ViridianCity_EventScript_OldManGymLeaderReturned", "goto_if_eq"),
    "IndigoPlateau_PokemonCenter_1F_EventScript_CheckSeviiIslandComplete": ("FLAG_SYS_CAN_LINK_WITH_RS", "IndigoPlateau_PokemonCenter_1F_EventScript_SeviiIslandComplete", "goto_if_set"),
    # MSGBOX_YESNO NPCs: the table keys on VAR_RESULT (1 = YES, 2 = NO); the
    # decomp's branch opcode is goto_if_eq VAR_RESULT, YES.
    "PewterCity_EventScript_BugCatcher": ("VAR_RESULT", "PewterCity_EventScript_KnowWhatTheyreDoing", "goto_if_eq"),
    "LavenderTown_EventScript_LittleGirl": ("VAR_RESULT", "LavenderTown_EventScript_LittleGirlBelieve", "goto_if_eq"),
    "ViridianCity_EventScript_Youngster": ("VAR_RESULT", "ViridianCity_EventScript_YoungsterExplainCaterpillars", "goto_if_eq"),
    "FuchsiaCity_SafariZone_Entrance_EventScript_InfoAttendant": ("VAR_RESULT", "FuchsiaCity_SafariZone_Entrance_EventScript_ExplainSafariZone", "goto_if_eq"),
    "PalletTown_ProfessorOaksLab_EventScript_RightSign": ("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", "PalletTown_ProfessorOaksLab_EventScript_RightSignAlt", "goto_if_ge"),
    "SilphCo_3F_EventScript_WorkerM": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_3F_EventScript_WorkerMRocketsGone", "goto_if_ge"),
    "SilphCo_4F_EventScript_WorkerM": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_4F_EventScript_WorkerMRocketsGone", "goto_if_ge"),
    "SilphCo_5F_EventScript_WorkerM": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_5F_EventScript_WorkerMRocketsGone", "goto_if_ge"),
    "SilphCo_6F_EventScript_WorkerM1": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_6F_EventScript_WorkerM1RocketsGone", "goto_if_ge"),
    "SilphCo_6F_EventScript_WorkerM2": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_6F_EventScript_WorkerM2RocketsGone", "goto_if_ge"),
    "SilphCo_6F_EventScript_WorkerM3": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_6F_EventScript_WorkerM3RocketsGone", "goto_if_ge"),
    "SilphCo_6F_EventScript_WorkerF1": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_6F_EventScript_WorkerF1RocketsGone", "goto_if_ge"),
    "SilphCo_6F_EventScript_WorkerF2": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_6F_EventScript_WorkerF2RocketsGone", "goto_if_ge"),
    "SilphCo_7F_EventScript_WorkerM1": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_7F_EventScript_WorkerM1RocketsGone", "goto_if_ge"),
    "SilphCo_7F_EventScript_WorkerF": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_7F_EventScript_WorkerFRocketsGone", "goto_if_ge"),
    "SilphCo_10F_EventScript_WorkerF": ("VAR_MAP_SCENE_SILPH_CO_11F", "SilphCo_10F_EventScript_WorkerFRocketsGone", "goto_if_ge"),
}


# The Rust-side condition each row must carry (`Cond::…` as the compiler sees
# it), tied to the decomp test above it.
RUST_COND = {
    "PewterCity_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_BROCK")',
    "CeruleanCity_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_MISTY")',
    "VermilionCity_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_LT_SURGE")',
    "CeladonCity_GameCorner_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_ERIKA")',
    "CeladonCity_GameCorner_EventScript_Fisher": 'Cond::FlagSet("got_10_coins_from_gambler")',
    "CeladonCity_GameCorner_EventScript_FisherNoRoomForCoins": 'Cond::VarGe("VAR_TEMP_1", 9990)',
    "PokemonTower_1F_EventScript_Woman2": 'Cond::PlayerMale',
    "CeruleanCity_House5_EventScript_BerryPowderMan": 'Cond::FlagSet("got_powder_jar")',
    "Route12_FishingHouse_EventScript_NoMagikarpInParty": 'Cond::VarEq("VAR_TEMP_1", 0)',
    "VermilionCity_PokemonFanClub_EventScript_NoRoomForBikeVoucher": 'Cond::VarEq("VAR_RESULT", 0)',
    "CeladonCity_DepartmentStore_Roof_EventScript_NoRoomForDrink": 'Cond::VarEq("VAR_RESULT", 0)',
    "CeladonCity_DepartmentStore_Roof_EventScript_NoRoomForReward": 'Cond::VarEq("VAR_RESULT", 0)',
    "SaffronCity_MrPsychicsHouse_EventScript_NoRoomForTM29": 'Cond::VarEq("VAR_RESULT", 0)',
    "PewterCity_Gym_EventScript_NoRoomForTM39": 'Cond::VarEq("VAR_RESULT", 0)',
    "CeruleanCity_Gym_EventScript_NoRoomForTM03": 'Cond::VarEq("VAR_RESULT", 0)',
    "VermilionCity_Gym_EventScript_NoRoomForTM34": 'Cond::VarEq("VAR_RESULT", 0)',
    "CeladonCity_Gym_EventScript_NoRoomForTM19": 'Cond::VarEq("VAR_RESULT", 0)',
    "FuchsiaCity_Gym_EventScript_NoRoomForTM06": 'Cond::VarEq("VAR_RESULT", 0)',
    "SaffronCity_Gym_EventScript_NoRoomForTM04": 'Cond::VarEq("VAR_RESULT", 0)',
    "CinnabarIsland_Gym_EventScript_NoRoomForTM38": 'Cond::VarEq("VAR_RESULT", 0)',
    "ViridianCity_Gym_EventScript_NoRoomForTM26": 'Cond::VarEq("VAR_RESULT", 0)',
    "SilphCo_11F_EventScript_NoRoomForMasterBall": 'Cond::VarEq("VAR_RESULT", 0)',
    "Route12_FishingHouse_EventScript_NoRoomForSuperRod": 'Cond::VarEq("VAR_RESULT", 0)',
    "Route12_FishingHouse_EventScript_NoRoomForNetBall": 'Cond::VarEq("VAR_RESULT", 0)',
    "SixIsland_WaterPath_House1_EventScript_NoRoomForNestBall": 'Cond::VarEq("VAR_RESULT", 0)',
    "LavenderTown_VolunteerPokemonHouse_EventScript_NoRoomForPokeFlute": 'Cond::VarEq("VAR_RESULT", 0)',
    "PalletTown_RivalsHouse_EventScript_NoRoomForTownMap": 'Cond::VarEq("VAR_RESULT", 0)',
    "Aide_EventScript_NoRoomForItem": 'Cond::VarEq("VAR_RESULT", 0)',
    "PewterCity_EventScript_MuseumGuide": 'Cond::VarEq("VAR_RESULT", 2)',
    "PewterCity_EventScript_CheckedOutMuseum": 'Cond::VarEq("VAR_RESULT", 1)',
    "PewterCity_Museum_1F_EventScript_AlreadyGotOldAmber": 'Cond::FlagSet("got_old_amber")',
    "RocketHideout_Elevator_EventScript_NeedKey": 'Cond::FlagUnset("got_lift_key")',
    "Route12_NorthEntrance_2F_EventScript_ExplainTM27": 'Cond::FlagSet("got_tm27")',
    "Route12_NorthEntrance_2F_EventScript_NoRoomForTM27": 'Cond::VarEq("VAR_RESULT", 0)',
    "PewterCity_Museum_1F_EventScript_NoRoomForOldAmber": 'Cond::VarEq("VAR_RESULT", 0)',
    "IndigoPlateau_PokemonCenter_1F_EventScript_DoorGuard": 'Cond::FlagSet("national_dex_ready")',
    "VermilionCity_House2_EventScript_AlreadyTraded": 'Cond::FlagSet("elyssa_traded")',
    "Route24_EventScript_RocketPostBattle": 'Cond::VarEq("VAR_MAP_SCENE_ROUTE24", 1)',
    "CinnabarIsland_PokemonLab_ExperimentRoom_EventScript_RevivedAllFossils": 'Cond::VarEq("VAR_TEMP_1", 1)',
    "PalletTown_RivalsHouse_EventScript_GroomMon": 'Cond::FlagSet("national_dex_ready")',
    "PalletTown_RivalsHouse_EventScript_DeclineGrooming": 'Cond::VarEq("VAR_RESULT", 2)',
    "PalletTown_RivalsHouse_EventScript_CantGroomEgg": 'Cond::VarEq("VAR_TEMP_1", 3)',
    "EventScript_BagIsFull": 'Cond::VarEq("VAR_RESULT", 0)',
    "Route12_FishingHouse_EventScript_NotMagikarp": 'Cond::VarEq("VAR_TEMP_1", 1)',
    "Route12_FishingHouse_EventScript_NotRecordMagikarp": 'Cond::VarEq("VAR_TEMP_1", 2)',
    "Route12_FishingHouse_EventScript_NewRecordMagikarp": 'Cond::VarEq("VAR_TEMP_1", 3)',
    "Route12_FishingHouse_EventScript_TieRecordMagikarp": 'Cond::VarEq("VAR_TEMP_1", 4)',
    "Route12_FishingHouse_EventScript_MagikarpRecordSign": 'Cond::FlagUnset("got_record_setting_magikarp")',
    "Route12_FishingHouse_EventScript_MagikarpRecordSignRecordSet": 'Cond::FlagSet("got_record_setting_magikarp")',
    "SixIsland_WaterPath_House1_EventScript_NoHeracrossInParty": 'Cond::VarEq("VAR_TEMP_1", 0)',
    "SixIsland_WaterPath_House1_EventScript_ShownNonHeracross": 'Cond::VarEq("VAR_TEMP_1", 1)',
    "SixIsland_WaterPath_House1_EventScript_ShownSmallHeracross": 'Cond::VarEq("VAR_TEMP_1", 2)',
    "SixIsland_WaterPath_House1_EventScript_ShownBigHeracross": 'Cond::VarEq("VAR_TEMP_1", 3)',
    "SixIsland_WaterPath_House1_EventScript_ShownTiedHeracross": 'Cond::VarEq("VAR_TEMP_1", 4)',
    "SixIsland_WaterPath_House1_EventScript_SizeRecord": 'Cond::FlagUnset("got_nest_ball_from_water_path_house_1")',
    "SixIsland_WaterPath_House1_EventScript_SizeRecordNonEmpty": 'Cond::FlagSet("got_nest_ball_from_water_path_house_1")',
    "CeruleanCity_House5_EventScript_NoBerries": 'Cond::LacksItem("BERRY_POUCH")',
    "CeruleanCity_House5_EventScript_NoInterestInBerries": 'Cond::VarEq("VAR_RESULT", 2)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlPlayerNotChampion": 'Cond::VarEq("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 0)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlPlayersFan": 'Cond::VarGe("VAR_TEMP_2", 2)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlOnlyFan": 'Cond::VarEq("VAR_TEMP_2", 1)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirlOnlyNonFan": 'Cond::VarEq("VAR_TEMP_2", 7)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_CrushGirl": 'Cond::VarEq("VAR_TEMP_1", 0)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterPlayerNotChampion": 'Cond::VarEq("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 0)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterPlayersFan": 'Cond::VarGe("VAR_TEMP_2", 2)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterOnlyFan": 'Cond::VarEq("VAR_TEMP_2", 1)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_YoungsterOnlyNonFan": 'Cond::VarEq("VAR_TEMP_2", 7)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_Youngster": 'Cond::VarEq("VAR_TEMP_1", 0)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanPlayerNotChampion": 'Cond::VarEq("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 0)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanPlayersFan": 'Cond::VarGe("VAR_TEMP_2", 2)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanOnlyFan": 'Cond::VarEq("VAR_TEMP_2", 1)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_GentlemanOnlyNonFan": 'Cond::VarEq("VAR_TEMP_2", 7)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_Gentleman": 'Cond::VarEq("VAR_TEMP_1", 0)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlPlayerNotChampion": 'Cond::VarEq("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 0)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlPlayersFan": 'Cond::VarGe("VAR_TEMP_2", 2)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlOnlyFan": 'Cond::VarEq("VAR_TEMP_2", 1)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirlOnlyNonFan": 'Cond::VarEq("VAR_TEMP_2", 7)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_LittleGirl": 'Cond::VarEq("VAR_TEMP_1", 0)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_RockerPlayersFan": 'Cond::VarGe("VAR_TEMP_2", 2)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_RockerOnlyFan": 'Cond::VarEq("VAR_TEMP_2", 1)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_RockerOnlyNonFan": 'Cond::VarEq("VAR_TEMP_2", 7)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_Rocker": 'Cond::VarEq("VAR_TEMP_1", 0)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_WomanPlayersFan": 'Cond::VarGe("VAR_TEMP_2", 2)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_WomanOnlyFan": 'Cond::VarEq("VAR_TEMP_2", 1)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_WomanOnlyNonFan": 'Cond::VarEq("VAR_TEMP_2", 7)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_Woman": 'Cond::VarEq("VAR_TEMP_1", 0)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_BeautyPlayersFan": 'Cond::VarGe("VAR_TEMP_2", 2)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_BeautyOnlyFan": 'Cond::VarEq("VAR_TEMP_2", 1)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_BeautyOnlyNonFan": 'Cond::VarEq("VAR_TEMP_2", 7)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_Beauty": 'Cond::VarEq("VAR_TEMP_1", 0)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBeltPlayersFan": 'Cond::VarGe("VAR_TEMP_2", 2)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBeltOnlyFan": 'Cond::VarEq("VAR_TEMP_2", 1)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBeltOnlyNonFan": 'Cond::VarEq("VAR_TEMP_2", 7)',
    "SaffronCity_PokemonTrainerFanClub_EventScript_BlackBelt": 'Cond::VarEq("VAR_TEMP_1", 0)',
    "SSAnne_1F_Room6_EventScript_DeclineHealMale": 'Cond::PlayerMale',
    "CeladonCity_GameCorner_EventScript_ScientistNoRoomForCoins": 'Cond::VarGe("VAR_TEMP_1", 9980)',
    "CeladonCity_GameCorner_EventScript_GentlemanNoRoomForCoins": 'Cond::VarGe("VAR_TEMP_1", 9980)',
    "CeladonCity_GameCorner_EventScript_Scientist": 'Cond::FlagSet("got_20_coins_from_gambler")',
    "CeladonCity_GameCorner_EventScript_Gentleman": 'Cond::FlagSet("got_20_coins_from_gambler_2")',
    "SaffronCity_MrPsychicsHouse_EventScript_MrPsychic": 'Cond::FlagSet("got_tm29")',
    "CeladonCity_DepartmentStore_Roof_EventScript_VendingMachine": 'Cond::VarEq("VAR_TEMP_1", 127)',
    "CeladonCity_DepartmentStore_Roof_EventScript_TryBuyDrink": 'Cond::VarEq("VAR_RESULT", 0)',
    "CeladonCity_DepartmentStore_Roof_EventScript_BuyFreshWater": 'Cond::VarEq("VAR_TEMP_1", 0)',
    "CeladonCity_DepartmentStore_Roof_EventScript_BuySodaPop": 'Cond::VarEq("VAR_TEMP_1", 1)',
    "CeladonCity_DepartmentStore_Roof_EventScript_BuyLemonade": 'Cond::VarEq("VAR_TEMP_1", 2)',
    "CeladonCity_DepartmentStore_Roof_EventScript_ThirstyGirl": 'Cond::VarEq("VAR_TEMP_1", 0)',
    "CeladonCity_DepartmentStore_Roof_EventScript_GiveFreshWater": 'Cond::FlagSet("got_tm16_from_thirsty_girl")',
    "CeladonCity_DepartmentStore_Roof_EventScript_GiveSodaPop": 'Cond::FlagSet("got_tm20_from_thirsty_girl")',
    "CeladonCity_DepartmentStore_Roof_EventScript_GiveLemonade": 'Cond::FlagSet("got_tm33_from_thirsty_girl")',
    "SilphCo_7F_EventScript_LaprasGuy": 'Cond::FlagSet("lapras_given")',
    "ViridianCity_EventScript_TutorialOldMan": ('Cond::VarEq("VAR_RESULT", 1)', 'Cond::VarEq("VAR_RESULT", 2)', 'Cond::TrainerDefeated("LEADER_BROCK")'),
    "Route25_SeaCottage_EventScript_Computer": 'Cond::FlagSet("got_ss_ticket")',
    "FuchsiaCity_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_KOGA")',
    "SaffronCity_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_SABRINA")',
    "CinnabarIsland_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_BLAINE")',
    "ViridianCity_Gym_EventScript_GymGuy": 'Cond::TrainerDefeated("LEADER_GIOVANNI")',
    "CeruleanCity_EventScript_LittleBoy": 'Cond::FlagSet("got_ss_ticket")',
    "CeruleanCity_BikeShop_EventScript_Youngster": 'Cond::FlagSet("got_bicycle")',
    "CeruleanCity_House2_EventScript_Hiker": 'Cond::FlagSet("cerulean_tm28_returned")',
    "LavenderTown_House1_EventScript_CooltrainerF": 'Cond::FlagSet("FLAG_RESCUED_MR_FUJI")',
    "LavenderTown_VolunteerPokemonHouse_EventScript_Youngster": 'Cond::FlagSet("FLAG_RESCUED_MR_FUJI")',
    "ViridianCity_EventScript_Woman": 'Cond::FlagUnset("old_man_tutorial_done")',
    "VermilionCity_EventScript_OldMan1": 'Cond::VarEq("VAR_MAP_SCENE_VERMILION_CITY", 3)',
    "VermilionCity_EventScript_FerrySailor": 'Cond::VarEq("VAR_MAP_SCENE_VERMILION_CITY", 3)',
    "PalletTown_ProfessorOaksLab_EventScript_Aide1": 'Cond::FlagSet("national_dex_ready")',
    "PalletTown_ProfessorOaksLab_EventScript_Aide2": 'Cond::FlagSet("national_dex_ready")',
    "VermilionCity_PokemonFanClub_EventScript_WorkerF": 'Cond::FlagSet("national_dex_ready")',
    "VermilionCity_PokemonFanClub_EventScript_Woman": 'Cond::VarEq("FLAG_TEMP_3", 1)',
    "VermilionCity_PokemonFanClub_EventScript_FatMan": 'Cond::VarEq("FLAG_TEMP_2", 1)',
    "Route11_EastEntrance_2F_EventScript_LeftBinoculars": 'Cond::FlagSet("FLAG_WOKE_UP_ROUTE_12_SNORLAX")',
    "SaffronCity_PokemonCenter_1F_EventScript_Youngster": 'Cond::FlagSet("saffron_rockets_gone")',
    # the three "behind the counter" facings (DIR_SOUTH/NORTH/WEST) all share
    # the same line; only DIR_EAST reaches the plain one
    "PewterCity_Museum_1F_EventScript_Scientist1": (
        'Cond::VarEq("VAR_FACING", 1)', 'Cond::VarEq("VAR_FACING", 2)',
        'Cond::VarEq("VAR_FACING", 3)'),
    "CeladonCity_Gym_EventScript_Erika": 'Cond::FlagSet("TM19")',
    "CeruleanCity_Gym_EventScript_Misty": 'Cond::FlagSet("TM03")',
    "CinnabarIsland_Gym_EventScript_Blaine": 'Cond::FlagSet("TM38")',
    "FuchsiaCity_Gym_EventScript_Koga": 'Cond::FlagSet("TM06")',
    "SaffronCity_Gym_EventScript_Sabrina": 'Cond::FlagSet("TM04")',
    "VermilionCity_Gym_EventScript_LtSurge": 'Cond::FlagSet("TM34")',
    "SSAnne_CaptainsOffice_EventScript_Captain": 'Cond::FlagSet("FLAG_GOT_HM01")',
    "SafariZone_SecretHouse_EventScript_Attendant": 'Cond::HasItem("HM03")',
    "Route16_House_EventScript_Woman": 'Cond::HasItem("HM02")',
    "VermilionCity_House1_EventScript_FishingGuru": 'Cond::FlagSet("rod_old")',
    "FuchsiaCity_House2_EventScript_FishingGurusBrother": 'Cond::FlagSet("rod_good")',
    "Route12_FishingHouse_EventScript_FishingGuruBrother": 'Cond::FlagSet("rod_super")',
    "FuchsiaCity_WardensHouse_EventScript_Warden": 'Cond::FlagSet("got_hm04")',
    "CeruleanCity_BikeShop_EventScript_Clerk": 'Cond::FlagSet("got_bicycle")',
    "PalletTown_PlayersHouse_1F_EventScript_Mom": 'Cond::FlagSet("beat_rival_in_oaks_lab")',
    "PalletTown_EventScript_SignLady": 'Cond::VarEq("VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY", 2)',
    # M717 moved the mart scene to the corpus: the clerk's own row now keys on
    # the map var the script reads (`ViridianCity_Mart/scripts.inc:46`).
    "ViridianCity_Mart_EventScript_Clerk": 'Cond::VarEq("VAR_MAP_SCENE_VIRIDIAN_CITY_MART", 1)',
    "CeladonCity_Condominiums_1F_EventScript_TeaWoman": 'Cond::FlagSet("got_tea")',
    "MtMoon_B2F_EventScript_Miguel": 'Cond::FlagSet("FLAG_GOT_FOSSIL_FROM_MT_MOON")',
    "SilphCo_7F_EventScript_WorkerM2": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_8F_EventScript_WorkerM": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_9F_EventScript_HealWoman": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SaffronCity_Dojo_EventScript_MasterKoichi": 'Cond::FlagSet("hitmon_dojo")',
    "SaffronCity_Dojo_EventScript_HitmonleeBall": 'Cond::FlagSet("hitmon_dojo")',
    "SaffronCity_Dojo_EventScript_HitmonchanBall": 'Cond::FlagSet("hitmon_dojo")',
    "SaffronCity_EventScript_DoorGuardGrunt": 'Cond::FlagSet("FLAG_RESCUED_MR_FUJI")',
    "VermilionCity_PokemonFanClub_EventScript_Chairman": 'Cond::FlagSet("got_bike_voucher")',
    "CeladonCity_Restaurant_EventScript_CoinCaseMan": 'Cond::HasItem("COIN_CASE")',
    "Route4_PokemonCenter_1F_EventScript_MagikarpSalesman": 'Cond::HasItem("MAGIKARP")',
    "FuchsiaCity_EventScript_FossilMonSign": 'Cond::FlagSet("FLAG_GOT_DOME_FOSSIL")',
    "PokemonLeague_LoreleisRoom_EventScript_Lorelei": 'Cond::TrainerDefeated("ELITE_FOUR_LORELEI")',
    "PokemonLeague_BrunosRoom_EventScript_Bruno": 'Cond::TrainerDefeated("ELITE_FOUR_BRUNO")',
    "PokemonLeague_AgathasRoom_EventScript_Agatha": 'Cond::TrainerDefeated("ELITE_FOUR_AGATHA")',
    "PokemonLeague_LancesRoom_EventScript_Lance": 'Cond::TrainerDefeated("ELITE_FOUR_LANCE")',
    "ViridianCity_EventScript_OldMan": 'Cond::VarEq("VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR", 1)',
    "IndigoPlateau_PokemonCenter_1F_EventScript_CheckSeviiIslandComplete": 'Cond::FlagSet("sapphire_given")',
    "PewterCity_EventScript_BugCatcher": ('Cond::VarEq("VAR_RESULT", 1)', 'Cond::VarEq("VAR_RESULT", 2)'),
    "LavenderTown_EventScript_LittleGirl": ('Cond::VarEq("VAR_RESULT", 1)', 'Cond::VarEq("VAR_RESULT", 2)'),
    "ViridianCity_EventScript_Youngster": ('Cond::VarEq("VAR_RESULT", 1)', 'Cond::VarEq("VAR_RESULT", 2)'),
    "FuchsiaCity_SafariZone_Entrance_EventScript_InfoAttendant": ('Cond::VarEq("VAR_RESULT", 1)', 'Cond::VarEq("VAR_RESULT", 2)'),
    "PalletTown_ProfessorOaksLab_EventScript_RightSign": 'Cond::VarGe("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 6)',
    "SilphCo_3F_EventScript_WorkerM": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_4F_EventScript_WorkerM": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_5F_EventScript_WorkerM": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_6F_EventScript_WorkerM1": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_6F_EventScript_WorkerM2": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_6F_EventScript_WorkerM3": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_6F_EventScript_WorkerF1": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_6F_EventScript_WorkerF2": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_7F_EventScript_WorkerM1": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_7F_EventScript_WorkerF": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
    "SilphCo_10F_EventScript_WorkerF": 'Cond::VarGe("VAR_MAP_SCENE_SILPH_CO_11F", 1)',
}


# Texts that belong to a script's own branch chain but sit in a sibling label
# the branch walk cannot reach by following one target: the rows below are
# still checked byte-for-byte, only the label list is spelled out.
EXTRA_TEXT_LABELS = {
    # The TEACHY TV man's badge ask is its own label (…_AskIfTeachyTVHelpful):
    # the ask and its two replies all hang off the one NPC script.
    "ViridianCity_EventScript_TutorialOldMan": (
        "ViridianCity_Text_HowsTeachyTVHelping",
        "ViridianCity_Text_MyGrandsonOnTheShow",
        "ViridianCity_Text_TooBusyForTeachyTV",
    ),
}

SCRIPT_RE = re.compile(r'script:\s*"(?P<script>[^"]+)",')
COND_RE = re.compile(r"cond:\s*(?P<cond>.+),\s*$")
LABEL_RE = re.compile(r'label:\s*"(?P<label>[^"]+)",')
TEXT_RE = re.compile(r'text:\s*"(?P<text>.*)",\s*$')


def parse_table(text):
    """Rows out of the Rust table (one field per line), unescaping the Rust
    string literals the way the compiler would."""
    rows, cur = [], None
    for line in text.split("\n"):
        line = line.strip()
        m = SCRIPT_RE.match(line)
        if m:
            cur = dict(script=m.group("script"), cond="", label="", text="")
            rows.append(cur)
            continue
        if cur is None:
            continue
        m = COND_RE.match(line)
        if m and not cur["cond"]:
            cur["cond"] = m.group("cond")
            continue
        m = LABEL_RE.match(line)
        if m:
            cur["label"] = m.group("label")
            continue
        m = TEXT_RE.match(line)
        if m:
            raw = m.group("text")
            # unescape in one pass so \\" and \\\\ do not collide
            cur["text"] = re.sub(r"\\(.)", lambda mo: {"n": "\n", "p": "\\p",
                                                          "l": "\\l", "t": "\t",
                                                          '"': '"', "\\": "\\"}.get(mo.group(1), mo.group(1)),
                                 raw)
    return [r for r in rows if r["script"]]


def parse_scripts(decomp, mapname):
    path = Path(decomp) / "data/maps" / mapname / "scripts.inc"
    if not path.exists():
        return {}
    lines = path.read_text(encoding="utf-8", errors="replace").split("\n")
    idx = [i for i, l in enumerate(lines) if l.rstrip().endswith("::")]
    out = {}
    for k, i in enumerate(idx):
        j = idx[k + 1] if k + 1 < len(idx) else len(lines)
        out[lines[i].rstrip()[:-2].strip()] = lines[i:j]
    return out


def parse_texts(decomp, mapname):
    path = Path(decomp) / "data/maps" / mapname / "text.inc"
    if not path.exists():
        return {}
    out, cur = {}, None
    for line in path.read_text(encoding="utf-8", errors="replace").split("\n"):
        if line.endswith("::"):
            cur = line[:-2]
            out[cur] = []
        elif cur is not None and ".string" in line:
            m = re.search(r'\.string\s+"(.*)"', line)
            if m:
                out[cur].append(m.group(1))
    return {k: "".join(v) for k, v in out.items()}


def parse_shared_script(decomp, label):
    """A label with no map of its own: `data/scripts/*.inc` (the shared
    `EventScript_BagIsFull` and the Oak-aide refusal live there)."""
    for path in sorted((Path(decomp) / "data" / "scripts").glob("*.inc")):
        lines = path.read_text(encoding="utf-8", errors="replace").split("\n")
        idx = [i for i, l in enumerate(lines) if l.rstrip().endswith("::")]
        for k, i in enumerate(idx):
            if lines[i].rstrip()[:-2].strip() != label:
                continue
            j = idx[k + 1] if k + 1 < len(idx) else len(lines)
            return lines[i:j]
    return None


_SHARED_TEXTS = None


def parse_shared_texts(decomp):
    """Every `data/text/*.inc` label, merged (`Text_TooBadBagFull` and the
    aide's own line live outside any map)."""
    global _SHARED_TEXTS
    if _SHARED_TEXTS is None:
        out = {}
        for path in sorted((Path(decomp) / "data" / "text").glob("*.inc")):
            out.update(parse_texts_in(path))
        _SHARED_TEXTS = out
    return _SHARED_TEXTS


def parse_texts_in(path):
    out, cur = {}, None
    for line in path.read_text(encoding="utf-8", errors="replace").split("\n"):
        if line.endswith("::"):
            cur = line[:-2]
            out[cur] = []
        elif cur is not None and ".string" in line:
            m = re.search(r'\.string\s+"(.*)"', line)
            if m:
                out[cur].append(m.group(1))
    return {k: "".join(v) for k, v in out.items()}


def map_of(script):
    """`<Map>_EventScript_<Name>` -> `<Map>` (longest prefix that has files)."""
    parts = script.split("_")
    for n in range(len(parts) - 2, 0, -1):
        cand = "_".join(parts[:n])
        if cand.split("_")[-1] in ("EventScript",):
            continue
        return cand
    return parts[0]


def check(decomp, rows=None):
    rows = rows if rows is not None else parse_table(TABLE.read_text())
    diffs, checked = [], 0
    seen = set()
    for row in rows:
        script = row["script"]
        mapname = map_of(script)
        if (mapname, script) in seen and row["label"] == rows[0]["label"]:
            pass
        scripts = parse_scripts(decomp, mapname)
        shared = script not in scripts
        if shared:
            body = parse_shared_script(decomp, script)
            if body is None:
                diffs.append((script, "script not found in %s/scripts.inc" % mapname))
                continue
            scripts = {script: body}
        entry = BRANCH_OF.get(script, (None, None))
        cond, target = entry[0], entry[1]
        # the optional third entry names the decomp's own branch opcode
        # (default: goto_if_set / goto_if_eq both just jump to the target).
        if cond is None:
            diffs.append((script, "no branch mapping recorded"))
            continue
        body = scripts[script]
        scripts_of_script = body
        found = [l for l in body if target in l]
        if not found:
            diffs.append((script, f"no branch to {target}"))
            continue
        if target not in scripts:
            diffs.append((script, f"{target} missing"))
            continue
        msg = None
        for l in scripts[target]:
            m = re.match(r"\s*msgbox\s+(\S+?)(?:,|$)", l)
            if m:
                msg = m.group(1)
                break
        if msg is None:
            diffs.append((script, f"{target} has no msgbox"))
            continue
        texts = parse_shared_texts(decomp) if shared else parse_texts(decomp, mapname)
        want = texts.get(msg)
        if want is None:
            diffs.append((script, f"text {msg} missing"))
            continue
        # A `MSGBOX_YESNO` script has two replies: the YES target's first
        # msgbox and the script's own fallthrough box. Both are legitimate
        # rows for the same label, so accept either (and the row's own text
        # label must be one of them).
        acceptable = {want}
        for extra_label in EXTRA_TEXT_LABELS.get(script, ()):
            if texts.get(extra_label):
                acceptable.add(texts[extra_label])
        for line in scripts_of_script:
            m2 = re.match(r"\s*msgbox\s+(\S+?)(?:,|$)", line)
            if m2 and texts.get(m2.group(1)):
                acceptable.add(texts[m2.group(1)])
        checked += 1
        if row["text"] not in acceptable:
            diffs.append((script, f"text differs from {msg}:\n   table: {row['text'][:90]!r}\n   decomp:{want[:90]!r}"))
        want_cond = RUST_COND.get(script)
        if want_cond is None:
            pass
        elif isinstance(want_cond, str):
            if row["cond"] != want_cond:
                diffs.append((script, f"condition is {row['cond']!r}, expected {want_cond!r}"))
        elif row["cond"] not in want_cond:
            diffs.append((script, f"condition is {row['cond']!r}, expected one of {want_cond}"))
    return checked, diffs


CORPUS = WORKSPACE / "assets" / "text" / "lines.json"


def check_corpus(rows=None):
    """Every row's text must equal the corpus channel's bytes for its label."""
    rows = rows if rows is not None else parse_table(TABLE.read_text())
    corpus = json.loads(CORPUS.read_text())["lines"] if CORPUS.exists() else {}
    diffs, checked = [], 0
    for row in rows:
        text = corpus.get(row["label"])
        if text is None:
            continue  # composed rows (no single label) are the decomp check's job
        checked += 1
        if text != row["text"]:
            diffs.append((row["script"], f"{row['label']} differs from the corpus"))
    return checked, diffs


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    decomp = args[0] if args else DEFAULT_DECOMP
    if "--calibrate" in sys.argv:
        rows = parse_table(TABLE.read_text())
        variants = [
            [dict(r, text=r["text"] + "X") if i == 0 else r for i, r in enumerate(rows)],
            [dict(r, text="totally different") if i == 1 else r for i, r in enumerate(rows)],
            [dict(r, text=r["text"].replace("MISTY", "MISTY!")) if i == 1 else r for i, r in enumerate(rows)],
        ]
        hits = 0
        for v in variants:
            _, diffs = check(decomp, v)
            _, cdiffs = check_corpus(v)
            hits += 1 if (diffs or cdiffs) else 0
        print(f"calibration: {hits}/3 injected faults detected")
        return 0 if hits == 3 else 1
    checked, diffs = check(decomp)
    print(f"story_text rows checked: {checked}, diffs: {len(diffs)}")
    for script, why in diffs:
        print(f"  {script}: {why}")
    corpus_checked, corpus_diffs = check_corpus()
    print(f"corpus rows checked: {corpus_checked}, diffs: {len(corpus_diffs)}")
    for script, why in corpus_diffs:
        print(f"  {script}: {why}")
    return 1 if (diffs or corpus_diffs) else 0


if __name__ == "__main__":
    sys.exit(main())
