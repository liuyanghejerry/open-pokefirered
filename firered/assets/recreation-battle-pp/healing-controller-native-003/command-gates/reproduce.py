#!/usr/bin/env python3
"""Recompile literal C command gates and compare exact, scoped native evidence.
This does not execute movie/bar/SetMonData/text controller callbacks.
"""
from collections import defaultdict
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent
sha256 = lambda data: hashlib.sha256(data).hexdigest()

def main():
    provenance = json.loads((ROOT / "provenance.json").read_text())
    source = ROOT / "healing-controller-gates.original.c"
    expected = (ROOT / "command-gates.trace.jsonl").read_bytes()
    assert sha256(source.read_bytes()) == provenance["source_sha256"]
    assert sha256(expected) == provenance["trace_sha256"]
    with tempfile.TemporaryDirectory(prefix="firered-native-heal-gates-") as tmp:
        binary = Path(tmp) / "native-gates"
        subprocess.run(["cc", "-std=c99", "-O0", "-Wall", "-Wextra", "-Werror", str(source), "-o", str(binary)], check=True)
        actual = subprocess.run([str(binary)], check=True, stdout=subprocess.PIPE).stdout
    assert actual == expected, "C output differs from frozen trace"
    cases = defaultdict(list)
    for line in actual.splitlines():
        row = json.loads(line)
        cases[row["case"]].append(row)
    assert len(cases) == provenance["cases"] == 37
    assert sum(map(len, cases.values())) == provenance["rows"] == 768
    ignored_keys = {"kind", "event", "pc_before", "exec"}
    packet_keys = ("movie_packets", "bar_packets", "hp_packets", "text_packets")
    for case, rows in cases.items():
        previous = None
        for row in rows:
            if previous is not None:
                if row["kind"] == "admitted-controller-completion":
                    assert row["exec"] == 0
                    assert all(row[key] == previous[key] for key in row if key not in ignored_keys), (case, "admission executed native state")
                if row["event"] in ("attackanimation-busy", "waitanimation-movie-pending", "datahpupdate-bar-pending", "printstring-hp-packet-pending"):
                    assert row["pc"] == previous["pc"]
                    assert row["hp"] == previous["hp"]
                    assert all(row[key] == previous[key] for key in packet_keys)
                if row["hp"] != previous["hp"]:
                    assert row["kind"] == "original-command-attempt" and row["event"] == "datahpupdate-admitted", (case, "early battle HP mutation")
            previous = row
        event = lambda name: next(row for row in rows if row["event"] == name)
        movie = event("attackanimation-admitted")
        bar = event("healthbarupdate-admitted")
        data = event("datahpupdate-admitted")
        text = event("printstring-admitted")
        assert movie["pc"] == 1 and movie["movie_packets"] == 1 and movie["movie_owner"] == movie["actor"]
        assert bar["pc"] == 13 and bar["bar_packets"] == 1 and bar["bar_owner"] == bar["target"]
        assert data["pc"] == 15 and data["hp_packets"] == 1 and data["hp_owner"] == data["target"]
        assert (data["hp_request"], data["hp_bytes"]) == (42, 2)
        assert data["hp_payload"] == data["hp"][data["target"]]
        assert text["pc"] == 18 and text["text_packets"] == 1
        assert text["string_id"] == 75 and text["text_owner"] == text["actor"]
        if "profile2" in case:
            assert bar["bar_delta"] == -98 and bar["hp"][bar["target"]] == 147
            assert data["hp_payload"] == 148, "native data clamps but raw bar delta is not pre-clamped"
        if case == "prepared-present-target1-actor0":
            assert movie["actor"] == text["text_owner"] == 0
            assert bar["bar_owner"] == data["hp_owner"] == 1
    print(json.dumps({"status": "verified", "rows": 768, "cases": 37, "trace_sha256": provenance["trace_sha256"], "scope": provenance["scope"]}))

if __name__ == "__main__":
    main()
