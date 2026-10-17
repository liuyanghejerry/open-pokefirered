# Conditional lifecycle runtime evidence

Run `PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py --map-conditions --output <new-directory>`.

The isolated tool-authored fixture verifies first-match ordering for frame and warp-entry hooks, a state change preventing repeated frame execution over 160 frames, actual reciprocal warp travel, and no frame replay after save/load. Source assets remain unchanged. An initial run exposed numeric left operands being read as variable names; the attached successful run follows the fix. This is not a live model-generation test.
