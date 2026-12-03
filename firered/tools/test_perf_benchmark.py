#!/usr/bin/env python3
"""Unit tests for `firered/tools/perf_benchmark.py` validation, rendering, and regression gating."""

from __future__ import annotations

import copy
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import perf_benchmark as pb  # noqa: E402


def _phase_stub(p50: float = 100.0, alloc_bytes: int = 1024) -> dict:
    return {
        "samples": 60,
        "mean_us": p50,
        "p50_us": p50,
        "p95_us": p50 * 1.2,
        "p99_us": p50 * 1.3,
        "max_us": p50 * 1.5,
        "allocs_per_iter": 4.0,
        "bytes_allocated_per_iter": alloc_bytes,
        "est_arm7_cycles_mean": 500_000,
        "est_arm7_cycles_p95": 600_000,
        "est_gba_frame_budget_pct": 178.0,
    }


def _sample_report() -> dict:
    workloads = {}
    for name in pb.REQUIRED_WORKLOADS:
        workloads[name] = {
            "frames": 180,
            "update": _phase_stub(15.0, 64),
            "draw": _phase_stub(185.0, 652_800),
            "combined_frame": _phase_stub(200.0, 652_864),
            "peak_window_delta_bytes": 700_000,
            "ewram_160k_violations": 180,
        }
    return {
        "schema_version": 1,
        "gba_hardware_reference": {
            "cycles_per_frame_59_73hz": 280_896,
        },
        "process_memory": {
            "global_peak_heap_bytes": 60_000_000,
            "final_live_heap_bytes": 48_000_000,
            "vm_rss_kib": 120_000,
            "vm_hwm_kib": 140_000,
        },
        "struct_layout": [
            {
                "type": "FireRedGame",
                "size_bytes": 560_568,
                "align_bytes": 8,
                "pct_of_gba_ewram_256k": 213.8,
                "fits_gba_iwram_32k_stack": False,
            }
        ],
        "cold_boot": {
            "phases": {
                "map_registry_load_all": {
                    "wall_us": 25_000.0,
                    "alloc": {
                        "alloc_count": 1200,
                        "bytes_allocated_total": 42_000_000,
                        "peak_delta_bytes": 42_000_000,
                        "net_retained_bytes": 41_500_000,
                    },
                }
            }
        },
        "workloads": workloads,
        "audio_mixer": {
            "desktop_web_48000hz": {"device_rate_hz": 48_000, "samples_per_60hz_frame": 800, "mix_frame": _phase_stub(20.0, 0)},
            "gba_native_13379hz": {"device_rate_hz": 13_379, "samples_per_60hz_frame": 223, "mix_frame": _phase_stub(6.0, 0)},
        },
        "save_serialization": {
            "early_game_1mon": {
                "json": {"payload_bytes": 38_000, "peak_heap_delta_bytes": 90_000, "serialize": _phase_stub(80.0, 90_000), "deserialize": _phase_stub(120.0, 110_000)},
                "gba_sav_128k": {"payload_bytes": 131_072, "peak_heap_delta_bytes": 16_384, "serialize": _phase_stub(45.0, 8_192), "deserialize": _phase_stub(55.0, 12_288)},
            },
            "late_game_300_boxed_mons": {
                "json": {"payload_bytes": 210_000, "peak_heap_delta_bytes": 480_000, "serialize": _phase_stub(620.0, 480_000), "deserialize": _phase_stub(890.0, 520_000)},
                "gba_sav_128k": {"payload_bytes": 131_072, "peak_heap_delta_bytes": 48_000, "serialize": _phase_stub(210.0, 24_000), "deserialize": _phase_stub(260.0, 36_000)},
            },
        },
    }


class PerfBenchmarkTests(unittest.TestCase):
    def test_validate_and_render_markdown(self) -> None:
        report = _sample_report()
        pb.validate_report(report)
        md = pb.render_markdown(report)
        self.assertIn("FireRedGame", md)
        self.assertIn("overworld_idle_pallet", md)
        self.assertIn("原生 GBA `.sav`", md)

    def test_compare_passes_identical_and_catches_regressions(self) -> None:
        base = _sample_report()
        cand = copy.deepcopy(base)
        ok, issues = pb.compare_reports(base, cand, 25.0, 25.0, 5.0, 2.0)
        self.assertTrue(ok, issues)

        # Regress per-frame allocation, EWRAM violations, cold-boot retained heap, and struct size
        cand["struct_layout"][0]["size_bytes"] = 620_000
        cand["workloads"]["overworld_idle_pallet"]["combined_frame"]["bytes_allocated_per_iter"] = 900_000
        cand["workloads"]["overworld_idle_pallet"]["combined_frame"]["p50_us"] = 400.0
        cand["workloads"]["overworld_idle_pallet"]["ewram_160k_violations"] = 181
        cand["cold_boot"]["phases"]["map_registry_load_all"]["alloc"]["net_retained_bytes"] = 50_000_000
        ok2, issues2 = pb.compare_reports(base, cand, 25.0, 25.0, 5.0, 2.0)
        self.assertFalse(ok2)
        self.assertEqual(len(issues2), 5)


if __name__ == "__main__":
    unittest.main()
