import json
import tempfile
import unittest
from pathlib import Path

from move_anim_sweep import (LabParty, ROOT, compare_gate_counts, compare_setup_turn, frame_exact, lab_animation,
                             entry_rng_state, read_rom_capture, rom_drive_tail, screen_index)
from move_anim_tasks import task_streams
from move_anim_suite import batches, fixture_args, fixtures, suite_index


class MoveAnimSweepTests(unittest.TestCase):
    def test_suite_covers_every_move_once_with_its_actual_trigger(self):
        parties = fixtures()
        self.assertEqual(len(parties), 354)
        self.assertEqual(sum(p == LabParty() for p in parties.values()), 319)
        groups = list(batches(list(parties), None))
        self.assertCountEqual([m for _, _, names in groups for m in names], parties.keys())
        self.assertEqual(fixture_args(parties["MIRROR_COAT"]), ["--enemy-move", "WATER_GUN"])
        self.assertEqual(fixture_args(parties["COUNTER"]),
                         ["--setup-move", "TACKLE", "--setup-wait", "11", "--menu-wait", "3", "--enemy-move", "TACKLE"])
        self.assertEqual(fixture_args(parties["RECYCLE"]),
                         ["--starting-hp", "9", "--setup-move", "STOCKPILE", "--setup-wait", "3", "--held-item", "ORAN_BERRY"])
        self.assertEqual(fixture_args(parties["SPITE"]), ["--setup-move", "GROWL", "--setup-wait", "3"])
        self.assertEqual(fixture_args(parties["DREAM_EATER"]),
                         ["--setup-move", "SEISMIC_TOSS", "--setup-enemy-move", "REST"])
        self.assertEqual(parties["NIGHTMARE"], parties["DREAM_EATER"])
        self.assertEqual(fixture_args(parties["HELPING_HAND"]), ["--double-battle"])

    def test_magnitude_menu_delay_is_an_explicit_fixture_on_both_sides(self):
        self.assertEqual(fixture_args(fixtures()["MAGNITUDE"]), [])
        self.assertEqual(fixture_args(fixtures(19)["MAGNITUDE"]), ["--menu-wait", "19"])
        self.assertEqual(fixtures(36)["COUNTER"], fixtures()["COUNTER"])
        with self.assertRaisesRegex(AssertionError, "negative Magnitude"):
            fixtures(-1)

    def test_ghost_type_is_assigned_only_to_the_live_battler_at_selection(self):
        normal = rom_drive_tail(Path("."), "test", LabParty())
        ghost = LabParty(ghost_user=True)
        self.assertEqual(fixture_args(ghost), ["--ghost-user"])
        self.assertEqual(rom_drive_tail(Path("."), "test", ghost), normal + ["set_ghost_user"])

    def test_suite_rejects_an_exact_movie_with_a_different_live_counter(self):
        capture = dict(status="complete", frames=2, move_id=1)
        result = dict(frame_exact=True, aligned=False, port_capture=capture,
                      same_index=dict(compared=2, total_px=0, different=[]))
        gate = dict(passed=False, differences=[dict(frame=1, rom=[1, 0], port=[0, 0])],
                    rom_frames=2, port_frames=2)
        report = dict(rom_sha1="rom", port_binary_sha256="port", frames_cap=100, moves=["POUND"],
                      rom_move_menu_checked=True, rom_captures={"POUND": capture},
                      results={"POUND": result}, gate_comparisons={"POUND": gate})
        with tempfile.TemporaryDirectory(dir=ROOT.parent / "tmp") as work:
            path = Path(work) / "report.json"
            path.write_text(json.dumps(report))
            self.assertEqual(suite_index([path], ["POUND"])["aligned"], 0)
            result["aligned"] = True
            path.write_text(json.dumps(report))
            with self.assertRaisesRegex(AssertionError, "inconsistent verdict"):
                suite_index([path], ["POUND"])
            path.write_text(json.dumps(dict(report, sync_entry_rng=True)))
            with self.assertRaisesRegex(AssertionError, "diagnostic RNG"):
                suite_index([path], ["POUND"])

    def test_shared_entry_suite_requires_both_handoff_and_continuous_rng_checks(self):
        rom = dict(status="complete", frames=2, move_id=1)
        port = dict(rom, rng_before_sync=0)
        result = dict(frame_exact=True, aligned=True, port_capture=port,
                      same_index=dict(compared=2, different=[], total_px=0))
        gate = dict(passed=True, differences=[], rom_frames=2, port_frames=2)
        report = dict(rom_sha1="rom", port_binary_sha256="port", frames_cap=100, moves=["POUND"],
                      rom_move_menu_checked=True, rom_captures={"POUND": rom}, sync_entry_rng=True,
                      results={"POUND": result}, gate_comparisons={"POUND": gate})
        with tempfile.TemporaryDirectory(dir=ROOT.parent / "tmp") as work:
            path = Path(work) / "report.json"

            def index():
                path.write_text(json.dumps(report))
                return suite_index([path], ["POUND"], sync_entry_rng=True)

            with self.assertRaisesRegex(AssertionError, "missing per-frame"):
                index()
            gate["rng_differences"] = [1]
            with self.assertRaisesRegex(AssertionError, "reported as equal"):
                index()
            gate["passed"] = result["aligned"] = False
            self.assertEqual(index()["aligned"], 0)
            gate["rng_differences"] = []
            gate["passed"] = result["aligned"] = True
            shared = index()
            self.assertTrue(shared["sync_entry_rng"])
            self.assertEqual(shared["aligned"], 1)
            self.assertEqual(shared["columns"][-1], "rng_differences")
            self.assertEqual(shared["rows"][0][-1], 0)
            port.pop("rng_before_sync")
            with self.assertRaisesRegex(AssertionError, "missing port RNG"):
                index()

    def test_sleep_setup_uses_rest_before_the_opponent_selects_its_first_move(self):
        drive = rom_drive_tail(Path("."), "test", fixtures()["NIGHTMARE"])
        slot = drive.index("set_enemy_move 156 10")
        self.assertEqual(drive[slot + 1:slot + 4], ["wait 84", "hold A 4", "wait 90"])
        self.assertTrue(drive[-1].startswith("prepareturn 69 "))
        with self.assertRaisesRegex(AssertionError, "setup turn"):
            rom_drive_tail(Path("."), "test", LabParty(setup_enemy_move="REST"))

    def test_mirror_coat_sets_water_gun_before_the_rival_selects_a_slot(self):
        party = LabParty(enemy_move="WATER_GUN")
        drive = rom_drive_tail(Path("."), "test", party)
        self.assertEqual(drive[-5:-1], ["set_enemy_move 55 25", "wait 84", "hold A 4", "wait 90"])
        hit = dict(player_hp_before=20, player_hp=8, enemy_hp=19, enemy_move=55)
        sample = dict(move_id=243, status="complete", frames=1, retaliation=hit)
        self.assertTrue(frame_exact(sample, sample, 1, 0, party))
        wrong = dict(sample, retaliation=dict(hit, enemy_move=33))
        self.assertFalse(frame_exact(wrong, wrong, 1, 0, party))

    def test_party_conditions_and_input_delay_survive_reference_replay(self):
        party = LabParty(reserve_move="TACKLE", female_starter=True, menu_wait=9)
        drive = rom_drive_tail(Path("."), "test", party)
        self.assertLess(drive.index("set_lab_reserve 33 35"), drive.index("hold DOWN 16"))
        self.assertLess(drive.index("set_lab_starter_female"), drive.index("hold DOWN 16"))
        self.assertEqual(drive[-3:], ["check_lab_reserve 33 35", "check_lab_genders", "wait 9"])
        original = {"lab_party": {"reserve_move": "TACKLE", "female_starter": True, "menu_wait": 9}}
        with self.assertRaisesRegex(AssertionError, "move menu"):
            LabParty.from_report(original)
        self.assertEqual(LabParty.from_report(dict(original, rom_move_menu_checked=True)), party)

    def test_mirror_move_replays_the_opponents_actual_move(self):
        self.assertEqual(lab_animation("MIRROR_MOVE"), "MIRROR_MOVE")
        self.assertEqual(lab_animation("MIRROR_MOVE", {"enemy_animation": 39}), "TAIL_WHIP")

    def test_preparatory_turn_must_match_before_accepting_a_movie(self):
        turn = dict(setup_move=147, setup_pp_before=15, setup_pp_after=14, player_hp=20,
                    enemy_hp=19, stockpile=0, player_status=0, enemy_status=2, enemy_animation=0)
        retail = {"frames": 1, "status": "complete", "setup_turn": turn}
        other = dict(retail, setup_turn=dict(turn, enemy_status=1))
        self.assertEqual(compare_setup_turn(retail, other)["differences"], {"enemy_status": [2, 1]})
        self.assertFalse(frame_exact(retail, other, 1, 0))
        self.assertTrue(frame_exact(retail, retail, 1, 0))
        incomplete = {"frames": 1, "status": "complete"}
        self.assertFalse(frame_exact(incomplete, incomplete, 1, 0, LabParty(use_second_move_first=True)))

    def test_counter_requires_observed_same_turn_damage_on_both_sides(self):
        sample = {"frames": 1, "status": "complete", "move_id": 68}
        reply = dict(player_hp_before=20, player_hp=17, enemy_hp=15, enemy_move=33)
        original = dict(sample, retaliation=reply)
        self.assertTrue(frame_exact(original, original, 1, 0))
        for changed in [sample, dict(original, retaliation=dict(reply, player_hp=18))]:
            self.assertFalse(frame_exact(original, changed, 1, 0))
        untouched = dict(sample, retaliation=dict(reply, player_hp=20))
        self.assertFalse(frame_exact(untouched, untouched, 1, 0))

    def test_held_item_must_be_observed_on_both_battlers_at_animation_start(self):
        party = LabParty(held_item="POTION")
        empty = {"frames": 1, "status": "complete"}
        retail = dict(empty, animation_items={"player_item": 0, "enemy_item": 13})
        incomplete = dict(empty, animation_items={"player_item": 0})
        unswapped = dict(empty, animation_items={"player_item": 13, "enemy_item": 0})
        for original, candidate in [(empty, empty), (retail, empty), (incomplete, incomplete), (retail, unswapped)]:
            self.assertFalse(frame_exact(original, candidate, 1, 0, party))
        self.assertTrue(frame_exact(retail, retail, 1, 0, party))

    def test_branch_targets_fallthrough_and_shared_sites(self):
        db = {"moves": {"M": {"entry": "A"}}, "label_order": list("ABCDEF"), "labels": {
            "A": [["jumpargeq", 7, 3, "D"], ["call", "F"]],
            "B": [["choosetwoturnanim", "C", "D"], ["createvisualtask", "unreachable"]],
            "C": [["createvisualtask", "charge"], ["goto", "F"]],
            "D": [["createvisualtask", "hit"], ["jumpifmoveturn", 0, "A"], ["call", "F"]],
            "E": [["end"], ["createvisualtask", "past_end"]],
            "F": [["createvisualtask", "shared"], ["return"]],
        }}
        self.assertCountEqual(task_streams(db=db)["M"], ["charge", "hit", "shared"])
        self.assertEqual(task_streams({"RETURN"})["RETURN"].count("AnimTask_TraceMonBlended"), 4)

    def test_friendship_is_checked_at_the_move_menu(self):
        party = LabParty(friendship=60)
        self.assertEqual(party.rom_commands(), ["set_friendship 0 60"])
        self.assertEqual(rom_drive_tail(Path("."), "test", party)[-1], "check_party 0 20 0 60")

    def test_berry_is_checked_after_entering_the_menu_and_before_the_preparatory_turn(self):
        party = LabParty(starting_hp=9, second_move="SPORE", use_second_move_first=True,
                         setup_wait=3, held_item="ORAN_BERRY")
        drive = rom_drive_tail(Path("."), "test", party)
        self.assertLess(drive.index("set_held_item 0 139"), drive.index("hold DOWN 16"))
        self.assertEqual(drive[-4:], ["check_party 0 9 0", "check_held_item 0 139 ./rom/",
                                      "wait 3", "prepareturn 147 ./rom/ items"])

    def test_conditional_party_changes_prebattle_hp_and_the_second_slot(self):
        self.assertEqual(LabParty().rom_commands(), [])
        self.assertEqual(LabParty(5, "TAIL_WHIP").rom_commands(), ["set_hp 0 5", "set_move 0 39 30 1"])
        self.assertEqual(LabParty(starting_status="sleep").rom_commands(), ["set_status 0 4"])
        self.assertEqual(LabParty(starting_status="poison").rom_commands(), ["set_status 0 8"])

    def test_status_is_set_before_the_trigger_step_and_checked_at_the_menu(self):
        drive = rom_drive_tail(Path("."), "test", LabParty(5, starting_status="poison"))
        trigger = drive.index("hold DOWN 16")
        self.assertEqual(drive[trigger - 4:trigger], ["hold LEFT 64", "wait 30", "set_hp 0 5", "set_status 0 8"])
        self.assertEqual(drive[-3:], ["hold A 4", "wait 90", "check_party 0 5 8"])
        original = {"lab_party": {"starting_status": "poison"}}
        with self.assertRaisesRegex(AssertionError, "move menu"):
            LabParty.from_report(original)
        self.assertEqual(LabParty.from_report(dict(original, rom_move_menu_checked=True)),
                         LabParty(starting_status="poison"))

    def test_index_keeps_unobserved_moves_and_rejects_mixed_fixtures(self):
        scratch = ROOT.parent / "tmp"
        scratch.mkdir(exist_ok=True)
        missing = {"status": "missing", "frames": 0}
        source = {"moves": ["RECOVER"], "frames_cap": 1200, "rom_sha1": "retail", "port_binary_sha256": "port",
                  "rom_captures": {"RECOVER": missing}, "results": {"RECOVER": {"port_capture": missing,
                  "same_index": {"compared": 0, "different": [], "total_px": 0}, "frame_exact": False}}}
        with tempfile.TemporaryDirectory(dir=scratch) as work:
            normal, injured = Path(work) / "normal.json", Path(work) / "injured.json"
            normal.write_text(json.dumps(source))
            injured.write_text(json.dumps(dict(source, lab_party={"starting_hp": 5})))
            self.assertEqual(screen_index([normal])["counts"], {"unobserved": 1})
            with self.assertRaisesRegex(AssertionError, "lab party"):
                screen_index([normal, injured])

    def test_gate_comparison_detects_transient_counts_and_missing_frames(self):
        scratch = ROOT.parent / "tmp"
        scratch.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=scratch) as work:
            path = Path(work) / "gates.tsv"
            path.write_text("# frame active vtc stc\n0 1 0 0\n1 1 2 1\n2 1 0 0\n")
            states = {i: {"visual_count": v, "sound_count": s} for i, (v, s) in enumerate([(0, 0), (2, 1), (0, 0)])}
            self.assertTrue(compare_gate_counts(path, states)["passed"])
            states[1]["sound_count"] = 0
            self.assertEqual(compare_gate_counts(path, states)["differences"], [{"frame": 1, "rom": [2, 1], "port": [2, 0]}])
            states[1]["sound_count"] = 1
            del states[2]
            self.assertFalse(compare_gate_counts(path, states)["passed"])

    def test_entry_seed_is_read_once_and_every_subsequent_draw_matters(self):
        scratch = ROOT.parent / "tmp"
        scratch.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=scratch) as work:
            path = Path(work) / "gates.tsv"
            path.write_text("# frame active vtc stc rng_state\n0 1 1 0 0\n1 1 1 0 4294967295\n")
            states = {i: {"visual_count": 1, "sound_count": 0, "rng_state": 0} for i in range(2)}
            self.assertEqual(entry_rng_state(path), 0)
            self.assertTrue(compare_gate_counts(path, states)["passed"])
            rng = compare_gate_counts(path, states, check_rng=True)
            self.assertFalse(rng["passed"])
            self.assertEqual(rng["rng_differences"], [1])
            states[1]["rng_state"] = 4294967295
            self.assertTrue(compare_gate_counts(path, states, check_rng=True)["passed"])
            path.write_text("# frame active vtc stc\n0 1 1 0\n")
            with self.assertRaisesRegex(AssertionError, "missing original entry RNG"):
                entry_rng_state(path)

    def test_display_clock_detects_a_held_game_frame_and_a_missing_vblank(self):
        scratch = ROOT.parent / "tmp"
        scratch.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=scratch) as work:
            path = Path(work) / "clock.tsv"
            header = "# frame active vtc stc vblank play_ticks\n"
            timeline = "0 1 0 0 4294967295 86\n1 1 0 0 0 86\n2 1 0 0 1 87\n"
            path.write_text(header + timeline)
            states = {i: {"visual_count": 0, "sound_count": 0} for i in range(3)}
            self.assertEqual(compare_gate_counts(path, states)["unchanged_play_clock_frames"], [1])
            path.write_text(header + timeline.replace("1 87", "2 87"))
            with self.assertRaisesRegex(AssertionError, "missed a hardware VBlank"):
                compare_gate_counts(path, states)

    def test_acceptance_requires_both_edges_and_every_pixel(self):
        complete = {"frames": 29, "status": "complete"}
        self.assertTrue(frame_exact(complete, complete, 29, 0))
        for count, status, compared, differences in [
            (29, "capped", 29, 0), (29, "missing", 0, 0), (28, "complete", 28, 0),
            (29, "complete", 28, 0), (29, "complete", 29, 1), (0, "missing", 0, 0),
        ]:
            with self.subTest(count=count, status=status, compared=compared):
                self.assertFalse(frame_exact(complete, {"frames": count, "status": status}, compared, differences))

    def test_retail_identity_and_files_are_checked(self):
        work = ROOT.parent / "tmp"
        work.mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=work) as name:
            directory = Path(name)
            status = directory / "capture.tsv"
            header = "move_id\tattacker\tframes\tstatus\n"
            (directory / "000.png").touch()
            for move, attacker, expected in [(129, 0, "complete"), (129, 1, "missing"), (267, 0, "missing")]:
                status.write_text(header + f"{move}\t{attacker}\t1\tcomplete\n")
                self.assertEqual(read_rom_capture(directory, "NATURE_POWER")["status"], expected)
            status.write_text(header + "129\t0\t2\tcapped\n")
            with self.assertRaisesRegex(AssertionError, "missing or stale"):
                read_rom_capture(directory, "NATURE_POWER")
            status.write_text(header + "129\t0\t0\tcomplete\n")
            with self.assertRaisesRegex(AssertionError, "empty ROM capture"):
                read_rom_capture(directory, "NATURE_POWER")


if __name__ == "__main__":
    unittest.main()
