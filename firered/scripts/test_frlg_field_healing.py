"""Field drivers must spend actual bag items below their fractional HP floor."""
import unittest
from types import SimpleNamespace
from unittest.mock import patch

import playthrough_frlg as driver


class FieldCourse:
    def __init__(self, hp, items=None):
        self.lead = {"hp": hp, "max": 250}
        self.items = dict(items if items is not None else {"HYPER_POTION": 2})
        self.uses = []

    def st(self):
        return {"mode": "overworld", "party": [dict(self.lead)]}

    def bag_count(self, name):
        return self.items.get(name, 0)

    def field_use_item(self, name, slot):
        assert slot == 0 and self.bag_count(name) > 0
        self.uses.append((name, slot))
        self.items[name] -= 1
        if name == "REVIVE":
            assert self.lead["hp"] == 0
            self.lead["hp"] = self.lead["max"] // 2
        elif name == "MAX_REVIVE":
            assert self.lead["hp"] == 0
            self.lead["hp"] = self.lead["max"]
        else:
            assert name == "HYPER_POTION" and self.lead["hp"] > 0
            self.lead["hp"] = min(self.lead["max"], self.lead["hp"] + 200)


class FieldHealing(unittest.TestCase):
    def test_capacity_run_selects_a_larger_stack_without_hiding_the_last_bottle(self):
        g = FieldCourse(125, {'FULL_RESTORE': 1, 'MAX_POTION': 1, 'HYPER_POTION': 12})
        self.assertEqual(driver.road_item(g), 'FULL_RESTORE')
        self.assertEqual(driver.road_item(g, reserve=1), 'HYPER_POTION')
        self.assertEqual(g.items, {'FULL_RESTORE': 1, 'MAX_POTION': 1, 'HYPER_POTION': 12})

    def test_center_recovery_includes_status_and_fainted_backups(self):
        for status, backup_hp, expected in [('None', 30, False),
                                            ('Paralysis', 30, True),
                                            ('None', 0, True)]:
            with self.subTest(status=status, backup_hp=backup_hp):
                party = [{'sp': 'CHARIZARD', 'hp': 162, 'max': 210, 'status': status},
                         {'hp': backup_hp, 'max': 30, 'status': 'None'}]
                game = SimpleNamespace(st=lambda: {'party': party},
                                       pp_frac=lambda: 1.0, pp_left=lambda: 100)
                with patch.object(driver, 'heal_at_center') as heal, \
                        patch.object(driver, 'leave_center') as leave:
                    self.assertEqual(driver.center_restock(game, (6, 5), 'Center'), expected)
                    self.assertEqual(heal.call_count, int(expected))
                    self.assertEqual(leave.call_count, int(expected))

    def test_restoration_observation_does_not_write_a_checkpoint(self):
        g = FieldCourse(125)
        g.lead.update(status='Poison', moves=['STRENGTH', 'METAL_CLAW'], pp=[0, 12])
        g.save = lambda: self.fail('reading status or PP must not save the game')
        self.assertEqual(driver.league_status(g), 'Poison')
        self.assertEqual(driver.league_pp(g), [('STRENGTH', 0), ('METAL_CLAW', 12)])

    def healers(self):
        return (driver.league_heal_lead,
                lambda g, **kw: driver.seeker_heal_lead(g, item="HYPER_POTION", **kw))

    def test_below_fractional_floor_uses_medicine_and_observes_recovery(self):
        with patch.object(driver, "league_cure"):
            for heal in self.healers():
                for hp, floor in ((125, 0.8), (199, 0.8), (224, 0.9)):
                    with self.subTest(heal=heal, hp=hp, floor=floor):
                        g = FieldCourse(hp)
                        state = heal(g, floor=floor)
                        self.assertEqual(g.uses, [("HYPER_POTION", 0)])
                        self.assertEqual(state["party"][0]["hp"], 250)

    def test_at_or_above_floor_does_not_spend_an_item(self):
        with patch.object(driver, "league_cure"):
            for heal in self.healers():
                for hp in (200, 250):
                    with self.subTest(heal=heal, hp=hp):
                        g = FieldCourse(hp)
                        heal(g)
                        self.assertEqual(g.uses, [])

    def test_revive_must_be_followed_by_healing_when_half_hp_is_too_low(self):
        with patch.object(driver, "league_cure"):
            for heal in self.healers():
                with self.subTest(heal=heal):
                    g = FieldCourse(0, {"REVIVE": 1, "HYPER_POTION": 1})
                    heal(g)
                    self.assertEqual(g.uses, [("REVIVE", 0), ("HYPER_POTION", 0)])
                    self.assertEqual(g.lead["hp"], 250)

    def test_no_medicine_returns_the_actual_injured_state(self):
        with patch.object(driver, "league_cure"):
            for heal in self.healers():
                for hp in (0, 125):
                    with self.subTest(heal=heal, hp=hp):
                        g = FieldCourse(hp, {})
                        state = heal(g)
                        self.assertEqual(g.uses, [])
                        self.assertEqual(state["party"][0]["hp"], hp)


if __name__ == "__main__":
    unittest.main()
