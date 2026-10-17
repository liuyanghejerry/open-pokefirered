"""Extract original region section display names for Pokemon origin data."""
import argparse
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("decomp", type=Path)
    parser.add_argument("--output", type=Path,
                        default=Path(__file__).resolve().parents[1] / "assets/region_map_names.json")
    args = parser.parse_args()
    source = args.decomp / "src/data/region_map/region_map_sections.json"
    sections = json.loads(source.read_text())["map_sections"]
    names = {row["id"]: row["name"] for row in sections if "name" in row}
    maps = json.loads((Path(__file__).resolve().parents[1] / "assets/maps/sections.json").read_text())
    missing = sorted(set(maps.values()) - names.keys())
    if missing:
        raise ValueError(f"Original map sections lack display names: {missing}")
    args.output.write_text(json.dumps(names, ensure_ascii=False, sort_keys=True, indent=2) + "\n")
    print(f"{len(names)} original names cover {len(maps)} maps: {args.output}")


if __name__ == "__main__":
    main()
