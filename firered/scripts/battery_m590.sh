#!/bin/bash
# M590 batteries — content, visual, playthrough, then the corpus checks.
# Run from firered/:  bash scripts/battery_m590.sh 2>&1 | tee docs/regression-m590/battery.log
set -x
cd "$(dirname "$0")/.." || exit 1
OUT=${OUT:-/tmp/m590}
mkdir -p "$OUT"
echo "== M590 batteries =="

echo "-- content_regression.py"
rm -rf "$OUT/content"
python3 scripts/content_regression.py --output "$OUT/content"

echo "-- visual_oracle.py"
rm -rf "$OUT/vo"
python3 scripts/visual_oracle.py --output "$OUT/vo"
echo "Report: $OUT/vo/report.json"

echo "-- playthrough_frlg.py"
rm -rf "$OUT/pt"
python3 scripts/playthrough_frlg.py --output "$OUT/pt"

echo "-- verify_script_coverage.py"
python3 scripts/verify_script_coverage.py

echo "-- verify_script_coverage.py --calibrate"
python3 scripts/verify_script_coverage.py --calibrate

echo "-- verify_story_text.py"
python3 scripts/verify_story_text.py

echo "-- extract --check"
python3 scripts/extract_object_scripts.py --check
python3 scripts/extract_heal_locations.py --check

echo "-- verify_pokemon_data.py"
python3 scripts/verify_pokemon_data.py 2>&1 | tail -2

echo "-- verify_trainers_data.py"
python3 scripts/verify_trainers_data.py 2>&1 | tail -2

echo "== done =="
