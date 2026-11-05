#!/usr/bin/env python3
"""Extract the two original text resources used by evolution-stone menus."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess

COMMIT = "037335f4c725d7c9aecdac87066f2002b4bd7e14"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--decomp", type=Path, default=Path("/tmp/open-pokefirered-audit-reference"))
    parser.add_argument("--out", type=Path,
                        default=Path(__file__).resolve().parents[2] / "assets/evolution_stone_native")
    args = parser.parse_args()
    sources = {}
    for name in ("src/strings.c", "charmap.txt"):
        data = (args.decomp / name).read_bytes()
        original = subprocess.check_output(["git", "show", f"{COMMIT}:{name}"], cwd=args.decomp)
        if data != original:
            raise ValueError(f"{name} differs from the pinned original source")
        sources[name] = data
    chars = {
        match[1]: bytes.fromhex(match[2])
        for match in re.finditer(r"^'(.*)'\s*=\s*([A-F0-9]{2}(?: [A-F0-9]{2})*)\b",
                                 sources["charmap.txt"].decode(), re.M)
    }
    strings = sources["src/strings.c"].decode()
    output = {}
    for name in ("NoUse", "Huh"):
        match = re.search(r'const u8 gText_' + name + r'\[\] = _\("([^"\\]*)"\);', strings)
        if match is None:
            raise ValueError(f"Missing plain original string: gText_{name}")
        output[name + ".bin"] = b"".join(chars[c] for c in match[1]) + b"\xff"
    args.out.mkdir(parents=True, exist_ok=True)
    for name, data in output.items():
        (args.out / name).write_bytes(data)
    manifest = {
        "upstream_commit": COMMIT,
        "source_sha256": {name: hashlib.sha256(data).hexdigest() for name, data in sources.items()},
        "files": {name: hashlib.sha256(data).hexdigest() for name, data in output.items()},
        "scope": "Original NoUse and Huh text bytes only; no evolution behavior or rendering validation.",
        "generator": "firered/tools/compare/extract_evolution_stone_text.py",
    }
    (args.out / "text-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"Extracted {len(output)} original text resources to {args.out}")


if __name__ == "__main__":
    main()
