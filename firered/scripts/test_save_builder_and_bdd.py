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
        import pokecenter_regression
        import pokemart_regression

        self.assertEqual(len(pokecenter_regression.CASES), 10)
        self.assertEqual(len(pokemart_regression.CASES), 10)

        features_dir = Path(__file__).resolve().parent / "features"
        files = sorted(features_dir.glob("*.feature"))
        self.assertGreaterEqual(len(files), 9)
        total_scenarios = 0
        for f in files:
            _feat_title, scenarios = parse_feature(f)
            for sc in scenarios:
                total_scenarios += 1
                for step in sc.steps:
                    fn, _kwargs = bdd_steps.match(step)
                    self.assertTrue(callable(fn))
        self.assertGreaterEqual(total_scenarios, 26)

    def test_save_builder_pokeball_and_evs(self):
        sb = SaveBuilder()
        sb.party_add("PIKACHU", 30, evs=[95, 10, 0, 0, 0, 0], pokeball=11, met_place="PALLET TOWN")
        mon = sb.data["party"][0]
        self.assertEqual(mon["pokeball"], 11)
        self.assertEqual(mon["evs"], [95, 10, 0, 0, 0, 0])
        self.assertEqual(mon["met_place"], "PALLET TOWN")


if __name__ == "__main__":
    unittest.main()
