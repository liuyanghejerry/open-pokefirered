import tempfile
import unittest
from pathlib import Path

from PIL import Image

from map_name_popup_compare import ROOT, compare, raster_evidence, window_pixels


class MapNamePopupCompareTests(unittest.TestCase):
    def test_raster_distinguishes_request_from_display_and_checks_frame_identity(self):
        path = self.work / "raster.tsv"
        path.write_text("event\tvblank\tscanline\tbg0vofs\trequested\tcaller\tdispcnt\n"
                        "display\t10\t0\t-4\t-4\t080982E7\t7F00\n"
                        "request\t11\t226\t-4\t-6\t080982E7\t7F00\n"
                        "display\t11\t0\t-4\t-6\t080982E7\t7F00\n")
        port = [{"popup": {"published_scroll": n}} for n in [-4, -6]]
        result = raster_evidence(path, [{"vblank": 10}, {"vblank": 11}], port, [1])
        self.assertEqual(result["different_windows"], [{
            "frame": 1, "vblank": 11, "displayed_scroll": -4, "port_scroll": -6,
            "requests": [{"scroll": -6, "scanline": 226, "forced_blank": False}],
        }])
        with self.assertRaises(AssertionError):
            raster_evidence(path, [{"vblank": 11}, {"vblank": 12}], port, [])

    def setUp(self):
        scratch = ROOT.parent / "tmp"
        scratch.mkdir(exist_ok=True)
        self.directory = tempfile.TemporaryDirectory(dir=scratch)
        self.addCleanup(self.directory.cleanup)
        self.work = Path(self.directory.name)
        self.tsv = self.work / "rom/natural/task.tsv"
        self.rows = [{"popup": {"phase": 0, "hold": 0, "position": 0, "reshow": False}},
                     {"popup": None}]
        for side in ("rom", "port"):
            frames = self.work / side / "natural"
            frames.mkdir(parents=True)
            for i in range(2):
                Image.new("RGB", (240, 160)).save(frames / f"{i:03}.png")
        self.tsv.write_text("frame\tphase\thold\tposition\treshow\tvblank\n"
                            "0\t0\t0\t0\t0\t41\n1\t-1\t0\t0\t0\t42\n")

    def test_task_and_window_are_independent(self):
        self.assertTrue(compare(self.work, "natural", self.rows)["passed"])
        self.rows[0]["popup"]["position"] = -2
        image = Image.new("RGB", (240, 160))
        image.putpixel((8, 0), (255, 255, 255))
        image.save(self.work / "port/natural/001.png")
        result = compare(self.work, "natural", self.rows)
        self.assertFalse(result["passed"])
        self.assertEqual(result["different_task_frames"], [0])
        self.assertEqual(result["different_window_frames"], [1])

    def test_rejects_dropped_vblank_and_wrong_resolution(self):
        self.tsv.write_text(self.tsv.read_text().replace("\t42\n", "\t43\n"))
        with self.assertRaisesRegex(AssertionError, "missed a ROM VBlank"):
            compare(self.work, "natural", self.rows)
        path = self.work / "port/natural/001.png"
        Image.new("RGB", (120, 80)).save(path)
        with self.assertRaisesRegex(AssertionError, "240x160"):
            window_pixels(path)

    def test_faded_window_body_uses_every_rgb555_color(self):
        self.tsv.write_text(self.tsv.read_text().replace("0\t0\t0\t0\t0\t41", "0\t0\t0\t-24\t0\t41"))
        self.rows[0]["popup"]["position"] = -24
        Image.new("RGB", (240, 160), (24, 24, 24)).save(self.work / "port/natural/000.png")
        result = compare(self.work, "natural", self.rows)
        self.assertEqual(result["different_window_frames"], [])
        self.assertEqual(result["different_body_frames"], [0])
        self.assertFalse(result["passed"])

    def test_continue_includes_the_wait_from_the_title_button(self):
        for side in ("rom", "port"):
            base = self.work / side
            (base / "natural").rename(base / "continue")
        entry = self.work / "rom/continue/entry.tsv"
        entry.write_text("vblank\n39\n40\n41\n")
        self.rows[0]["vblanks_after_input"] = 1
        result = compare(self.work, "continue", self.rows)
        self.assertEqual(result["input_to_task_vblanks"], {"rom": 2, "port": 1})
        self.assertFalse(result["passed"])
        self.rows[0]["vblanks_after_input"] = 2
        self.assertTrue(compare(self.work, "continue", self.rows)["passed"])
        entry.write_text("vblank\n39\n41\n")
        with self.assertRaisesRegex(AssertionError, "incomplete original Continue"):
            compare(self.work, "continue", self.rows)


if __name__ == "__main__":
    unittest.main()
