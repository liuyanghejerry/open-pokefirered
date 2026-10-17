# Structural script runtime evidence

Command: `PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py --script-flow --output <new-directory>`

The isolated project saves a new map, texts, `script.program` and NPC through Studio tools. The actual engine executes call/return, variable arithmetic, the correct conditional branch, dialogue, flag assignment, release and save/load. Source asset hashes remain unchanged. This is an authored tool-plan fixture, not an actual model-generation test; it does not cover every supported command.
