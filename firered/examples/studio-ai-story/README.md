# Real Codex story authoring acceptance

`assistant-result.json` is the actual in-editor Codex result: eight operations create a 12x10 map, three texts, a choice script, a conditional script and two NPCs. It was not rewritten after generation. `assistant-report.json` confirms backend preview and monitored source hashes.

`check_studio_dialogue_runtime.py --ai-story-plan <assistant-result.json> --output <new-directory>` saves that exact plan in a disposable project. Actual player input verifies the default second-NPC response, YES/NO/B-cancel answers, variable/flag changes, save/load persistence, the second NPC's state-dependent response and restored movement. See report.json/test.log and screenshots. Runtime checks confirm original project assets unchanged.

To regenerate through the live local Codex integration: `PYTHONPATH=firered/tools python3 firered/tools/check_studio_assistant_story.py --output <new-directory>` (requires local Codex login). This scenario verifies linked authored story interactions; arbitrary game mechanics and ImageGen are outside its scope.
