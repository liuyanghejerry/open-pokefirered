#!/usr/bin/env python3
"""Unit tests for SaveBuilder and BDD Gherkin parser/step matching."""

import json
import tempfile
import unittest
from pathlib import Path

from bdd import parse_feature
import bdd_steps
from save_builder import SaveBuilder, kanto_150_species, national_380_species


class SaveBuilderTests(unittest.TestCase):
    def test_kanto_and_national_species_counts_match_diploma_rules(self):
        k150 = kanto_150_species()
        n380 = national_380_species()
        self.assertEqual(len(k150), 150)
        self.assertEqual(k150[0], "BULBASAUR")
        self.assertEqual(k150[-1], "MEWTWO")
        self.assertNotIn("MEW", n380)
        self.assertNotIn("LUGIA", n380)
        self.assertNotIn("HO_OH", n380)
        self.assertNotIn("CELEBI", n380)
        self.assertNotIn("JIRACHI", n380)
        self.assertNotIn("DEOXYS", n380)
        self.assertEqual(len(n380), 380)

    def test_postgame_enables_all_three_original_national_dex_keys(self):
        sb = SaveBuilder().postgame(sapphire_done=False, starter="SQUIRTLE")
        self.assertEqual(sb.data.get("national_dex_magic"), 0xB9)
        vars_dict = dict(sb.data["vars"])
        self.assertEqual(vars_dict.get("VAR_NATIONAL_DEX"), 0x6258)
        self.assertEqual(vars_dict.get("VAR_STARTER_MON"), 1)
        self.assertIn("FLAG_SYS_NATIONAL_DEX", sb.data["flags"])
        self.assertNotIn("FLAG_SYS_CAN_LINK_WITH_RS", sb.data["flags"])

        sb_done = SaveBuilder().postgame(sapphire_done=True)
        self.assertIn("FLAG_SYS_CAN_LINK_WITH_RS", sb_done.data["flags"])
        self.assertIn("FLAG_HIDE_CERULEAN_CAVE_GUARD", sb_done.data["flags"])

    def test_roamer_and_write_roundtrip_json(self):
        sb = SaveBuilder().postgame()
        sb.set_roamer("SUICUNE", 50, "Route1", hp=77)
        with tempfile.TemporaryDirectory() as td:
            p = Path(td) / "save.json"
            sb.write(p)
            d = json.loads(p.read_text())
            self.assertEqual(d["roamer"]["species"], "SUICUNE")
            self.assertEqual(d["roamer"]["location"], "Route1")
            self.assertEqual(d["roamer"]["hp"], 77)
            self.assertTrue(d["roamer"]["active"])

    def test_party_hp_status_pp_ups_and_egg_builder_fields(self):
        sb = SaveBuilder()
        sb.party_add(
            "MEWTWO", 70,
            moves=["PSYCHIC", "THUNDER", "RECOVER", "SWIFT"],
            pp=[0, 0, 1, 0],
            pp_ups=[3, 2, 1, 0],
            hp=1,
            status="Poison",
        )
        sb.party_add("TOGEPI", 5, is_egg=True, egg_steps=11)
        m0, m1 = sb.data["party"]
        self.assertEqual(m0["hp"], 1)
        self.assertEqual(m0["status"], "Poison")
        self.assertEqual(m0["pp_ups"], [3, 2, 1, 0])
        self.assertEqual(m0["moves"], [["PSYCHIC", 0], ["THUNDER", 0], ["RECOVER", 1], ["SWIFT", 0]])
        self.assertTrue(m1["is_egg"])
        self.assertEqual(m1["egg_steps"], 11)
        self.assertNotIn("TOGEPI", sb.data["dex_caught"])


class BddParserTests(unittest.TestCase):
    def test_all_shipped_features_parse_and_match_registered_steps(self):
        import ability_effects_regression
        import bag_containers_regression
        import battle_economy_sight_regression
        import battle_tutorials_ai_flows_regression
        import boot_intro_regression
        import cable_club_link_gates_regression
        import daycare_regression
        import double_battle_regression
        import dungeon_puzzles_poison_regression
        import evolution_learn_regression
        import female_player_regression
        import field_cutscenes_weather_bgm_regression
        import field_moves_regression
        import fishing_capture_whiteout_regression
        import frlg_systems_regression
        import game_corner_regression
        import gifts_statics_shiny_regression
        import help_system_regression
        import hof_credits_diploma_save_regression
        import item_use_regression
        import link_wireless_multiplayer_regression
        import mail_easychat_markings_regression
        import move_effects_regression
        import mystery_ereader_berry_regression
        import npc_records_stickers_regression
        import pc_storage_regression
        import pokecenter_regression
        import pokedex_deep_regression
        import pokemart_regression
        import quest_log_previews_regression
        import safari_zone_regression
        import sevii_islands_regression
        import trades_obedience_regression
        import trainer_tower_regression
        import ui_cards_options_regression
        import genetics_natures_friendship_memo_regression
        import hidden_items_badges_rivals_regression
        import cross_version_link_union_regression
        import battle_extreme_timing_ko_regression
        import gba_sav_interop_regression

        self.assertEqual(len(pokecenter_regression.CASES), 10)
        self.assertEqual(len(pokemart_regression.CASES), 10)
        self.assertEqual(len(item_use_regression.CASES), 12)
        self.assertEqual(len(move_effects_regression.CASES), 12)
        self.assertEqual(len(ability_effects_regression.CASES), 12)
        self.assertEqual(len(pc_storage_regression.CASES), 10)
        self.assertEqual(len(game_corner_regression.CASES), 10)
        self.assertEqual(len(safari_zone_regression.CASES), 10)
        self.assertEqual(len(field_moves_regression.CASES), 12)
        self.assertEqual(len(daycare_regression.CASES), 10)
        self.assertEqual(len(evolution_learn_regression.CASES), 10)
        self.assertEqual(len(trades_obedience_regression.CASES), 10)
        self.assertEqual(len(double_battle_regression.CASES), 10)
        self.assertEqual(len(trainer_tower_regression.CASES), 10)
        self.assertEqual(len(fishing_capture_whiteout_regression.CASES), 10)
        self.assertEqual(len(frlg_systems_regression.CASES), 10)
        self.assertEqual(len(ui_cards_options_regression.CASES), 10)
        self.assertEqual(len(boot_intro_regression.CASES), 10)
        self.assertEqual(len(female_player_regression.CASES), 10)
        self.assertEqual(len(mystery_ereader_berry_regression.CASES), 10)
        self.assertEqual(len(dungeon_puzzles_poison_regression.CASES), 10)
        self.assertEqual(len(sevii_islands_regression.CASES), 10)
        self.assertEqual(len(battle_economy_sight_regression.CASES), 10)
        self.assertEqual(len(help_system_regression.CASES), 10)
        self.assertEqual(len(npc_records_stickers_regression.CASES), 10)
        self.assertEqual(len(quest_log_previews_regression.CASES), 10)
        self.assertEqual(len(mail_easychat_markings_regression.CASES), 10)
        self.assertEqual(len(gifts_statics_shiny_regression.CASES), 10)
        self.assertEqual(len(battle_tutorials_ai_flows_regression.CASES), 10)
        self.assertEqual(len(pokedex_deep_regression.CASES), 10)
        self.assertEqual(len(bag_containers_regression.CASES), 10)
        self.assertEqual(len(hof_credits_diploma_save_regression.CASES), 10)
        self.assertEqual(len(field_cutscenes_weather_bgm_regression.CASES), 10)
        self.assertEqual(len(cable_club_link_gates_regression.CASES), 10)
        self.assertEqual(len(link_wireless_multiplayer_regression.CASES), 10)
        self.assertEqual(len(genetics_natures_friendship_memo_regression.CASES), 10)
        self.assertEqual(len(hidden_items_badges_rivals_regression.CASES), 10)
        self.assertEqual(len(cross_version_link_union_regression.CASES), 10)
        self.assertEqual(len(battle_extreme_timing_ko_regression.CASES), 10)
        self.assertEqual(len(gba_sav_interop_regression.CASES), 10)

        features_dir = Path(__file__).resolve().parent / "features"
        files = sorted(features_dir.glob("*.feature"))
        self.assertGreaterEqual(len(files), 46)
        total_scenarios = 0
        for f in files:
            _feat_title, scenarios = parse_feature(f)
            for sc in scenarios:
                total_scenarios += 1
                for step in sc.steps:
                    fn, _kwargs = bdd_steps.match(step)
                    self.assertTrue(callable(fn))
        self.assertGreaterEqual(total_scenarios, 139)

    def test_save_builder_female_player_and_ot_gender(self):
        sb = SaveBuilder()
        sb.party_add("CHARMANDER", 5)
        self.assertFalse(sb.data["player_female"])
        self.assertFalse(sb.data["party"][0]["ot_female"])
        sb.female(True, player_name="LEAF")
        sb.party_add("PIKACHU", 10)
        sb.party_add("MR_MIME", 15, ot_name="REYLEY", ot_id=1985, ot_female=False, traded=True)
        self.assertTrue(sb.data["player_female"])
        self.assertEqual(sb.data["player_name"], "LEAF")
        self.assertTrue(sb.data["party"][0]["ot_female"])
        self.assertEqual(sb.data["party"][0]["ot_name"], "LEAF")
        self.assertTrue(sb.data["party"][1]["ot_female"])
        self.assertFalse(sb.data["party"][2]["ot_female"])

    def test_save_builder_pokeball_and_evs(self):
        sb = SaveBuilder()
        sb.party_add("PIKACHU", 30, evs=[95, 10, 0, 0, 0, 0], pokeball=11, met_place="PALLET TOWN")
        mon = sb.data["party"][0]
        self.assertEqual(mon["pokeball"], 11)
        self.assertEqual(mon["evs"], [95, 10, 0, 0, 0, 0])
        self.assertEqual(mon["met_place"], "PALLET TOWN")

    def test_save_builder_ability_slot_gender_nature_and_pc_helpers(self):
        sb = SaveBuilder()
        # ARCANINE abilities: ["INTIMIDATE", "FLASH_FIRE"], gender_ratio=63
        sb.party_add("ARCANINE", 45, ability_slot=0, female=False, nature=3)
        sb.party_add("ARCANINE", 45, ability_slot=1, female=True, nature=15)
        m0, m1 = sb.data["party"]
        self.assertEqual(m0["ability"], "INTIMIDATE")
        self.assertEqual(m0["personality"] & 1, 0)
        self.assertGreaterEqual(m0["personality"] & 0xFF, 63)
        self.assertEqual(m0["personality"] % 25, 3)
        self.assertEqual(m1["ability"], "FLASH_FIRE")
        self.assertEqual(m1["personality"] & 1, 1)
        self.assertLess(m1["personality"] & 0xFF, 63)
        self.assertEqual(m1["personality"] % 25, 15)

        sb.pc_box_add(2, "DRATINI", 18)
        sb.pc_item_add("POTION", 5)
        self.assertEqual(sb.data["pc_boxes"][2]["mons"][0]["species"], "DRATINI")
        self.assertEqual(sb.data["pc_items"]["slots"], [["POTION", 5]])

    def test_save_builder_enigma_berry_ereader_trainer_and_pokerus(self):
        sb = SaveBuilder()
        sb.enigma_berry("NUTPEA", hold_effect=1, hold_effect_param=45, valid=True)
        sb.ereader_trainer(valid=True)
        sb.party_add("PIKACHU", 30, pokerus=0x12)
        self.assertEqual(sb.data["enigma_berry"]["name"], "NUTPEA")
        self.assertEqual(sb.data["enigma_berry"]["hold_effect_param"], 45)
        self.assertGreater(sb.data["enigma_berry"]["checksum"], 0)
        self.assertEqual(len(sb.data["ereader_trainer"]), 188)
        self.assertEqual(sb.data["party"][0]["pokerus"], 0x12)

    def test_save_builder_shiny_markings_and_game_stat(self):
        sb = SaveBuilder()
        sb.data["trainer_id"] = 0x12345678
        sb.party_add("CHARIZARD", 50, shiny=True, markings=0b1010)
        sb.party_add("CHARIZARD", 50, shiny=False, markings=0b1111)
        sb.game_stat("GAME_STAT_ENTERED_HOF", 200)
        m_shiny, m_norm = sb.data["party"]
        tid_xor = (0x12345678 & 0xFFFF) ^ (0x12345678 >> 16)
        pid_s = m_shiny["personality"]
        pid_n = m_norm["personality"]
        self.assertLess(tid_xor ^ (pid_s & 0xFFFF) ^ (pid_s >> 16), 8)
        self.assertGreaterEqual(tid_xor ^ (pid_n & 0xFFFF) ^ (pid_n >> 16), 8)
        self.assertEqual(m_shiny["markings"], 10)
        self.assertEqual(m_norm["markings"], 15)
        self.assertIn(["GAME_STAT_ENTERED_HOF", 200], sb.data["game_stats"])


if __name__ == "__main__":
    unittest.main()
