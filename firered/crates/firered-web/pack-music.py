#!/usr/bin/env python3
"""Package only the music continuations used by this exact Cargo build."""
import gzip
import json
from pathlib import Path
import sys


def pack(stage: Path) -> None:
    # Cargo reports the right OUT_DIR for the active feature set even on a
    # cache hit. Scanning target/ could pick up a previous build instead.
    messages = stage / "cargo.jsonl"
    outputs = [Path(row["out_dir"]) for row in map(json.loads, messages.read_text().splitlines())
               if row["reason"] == "build-script-executed" and "firered-data" in row["package_id"]]
    messages.unlink()
    out, = outputs
    tracks = json.loads((out / "music_tails.json").read_text())
    target = stage / "snippets/bgm"
    target.mkdir(parents=True, exist_ok=True)
    # Different openings can share a byte-identical continuation.
    names = sorted(set(tracks))
    for name in names:
        compressed = gzip.compress((out / name).read_bytes(), compresslevel=9, mtime=0)
        (target / (name + ".gz")).write_bytes(compressed)
    size = sum(p.stat().st_size for p in target.iterdir())
    print(f"Music continuations: {len(tracks)} tracks, {len(names)} files, {size / 2**20:.2f} MiB")


if __name__ == "__main__":
    pack(Path(sys.argv[1]))
