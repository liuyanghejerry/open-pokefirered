# Authored yes/no dialogue runtime proof

Run `PYTHONPATH=firered/tools python3 firered/tools/check_studio_dialogue_runtime.py --choice-npc --output <new-directory>`.

The fixture saves three texts, a `script.choice` and an NPC binding into a disposable project. Actual player inputs select YES, NO and B/cancel; assertions check each response, release of script locks and subsequent walking. Project source assets remain unchanged. Screenshots show the actual responses. This verifies two textual branches, not arbitrary branching quest actions.
