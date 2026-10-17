#!/usr/bin/env python3
"""CPU evidence for shadow-before-owner versus shadow-after-owner sampling."""
import argparse
import csv
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--rom", type=Path, required=True)
    p.add_argument("--state", type=Path, required=True)
    p.add_argument("--output", type=Path, required=True)
    p.add_argument("--mgba", type=Path, default=Path("/tmp/mgba-headless"))
    p.add_argument("--record-fixtures", action="store_true")
    a = p.parse_args(); repo = Path(__file__).resolve().parents[2]
    assert hashlib.sha1(a.rom.read_bytes()).hexdigest() == "41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
    assert hashlib.sha256(a.state.read_bytes()).hexdigest() == "c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b"
    out = a.output.resolve(); out.mkdir(parents=True, exist_ok=True)
    timelines = {}
    for mode in ["late", "early", "reuse"]:
        with tempfile.TemporaryDirectory(prefix="shadow-order-", dir=out) as tmp:
            rom = Path(tmp) / "rom.gba"; shutil.copyfile(a.rom, rom)
            with (out / f"{mode}.log").open("w") as log:
                result = subprocess.run([str(a.mgba), str(rom), str(repo / "tools/mgba/field_shadow_order_probe.lua")],
                    env=dict(os.environ, SHADOW_OUT=str(out), SHADOW_ORDER=mode, SHADOW_STATE=str(a.state.resolve())),
                    stdout=log, stderr=subprocess.STDOUT, timeout=30)
            assert result.returncode == 0
        raw = (out / f"{mode}.csv").read_bytes()
        rows = [{k: int(v) for k, v in r.items()} for r in csv.DictReader(raw.decode().splitlines())]
        assert len(rows) == 21 and [r["frame"] for r in rows] == list(range(21))
        assert f"SHADOW_ORDER mode={mode} shadow=60" in (out / f"{mode}.log").read_text()
        for f in range(1, 16):
            r = rows[f]; sampled = rows[f - 1] if mode != "late" and f >= 4 else r
            assert r["alive"] == 1
            assert r["shadow_x"] == sampled["owner_x"]
            assert r["shadow_y"] == sampled["owner_y"] + r["offset_y"]
        assert rows[16]["has_shadow"] == 0
        assert rows[16]["alive"] == (mode != "late")
        if mode == "reuse":
            assert rows[17]["alive"] == rows[17]["has_shadow"] == 1
            assert (rows[17]["shadow_x"], rows[17]["shadow_y"]) == (0, 0)
            assert rows[17]["owner_x"] == rows[16]["owner_x"] + 1
            for f in range(18, 21):
                assert rows[f]["shadow_x"] == rows[f - 1]["owner_x"]
                assert rows[f]["shadow_y"] == rows[f - 1]["owner_y"] + rows[f]["offset_y"]
        else:
            assert rows[17]["alive"] == 0
        timelines[mode] = (raw, rows)
    late, early = timelines["late"][1], timelines["early"][1]
    for f in range(21):
        for key in ["owner_x", "owner_y", "owner_y2", "has_shadow"]:
            assert late[f][key] == early[f][key], "relocation changed the native movement"
    assert late[4]["shadow_x"] - early[4]["shadow_x"] == 1
    assert early[16]["shadow_x"] == early[15]["owner_x"]
    for f in range(17):
        assert timelines["reuse"][1][f] == early[f], "second action request changed earlier trace"
    for mode, (raw, _) in timelines.items():
        fixture = repo / f"docs/regression-field-shadow-rom/{mode}-order.csv"
        if a.record_fixtures and not fixture.exists():
            fixture.write_bytes(raw)
        else:
            assert fixture.read_bytes() == raw, "refuse to alter an existing oracle"
        print(mode, hashlib.sha256(raw).hexdigest())
    print("verified: native movement unchanged, early shadow reads previous pixels and survives landing through frame 16")

if __name__ == "__main__": main()
