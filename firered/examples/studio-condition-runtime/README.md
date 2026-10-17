# Choices driving conditional dialogue

`check_studio_dialogue_runtime.py --choice-npc --output <new-directory>` saves authored choice, variable-condition and flag-condition scripts into an isolated project. For YES, NO and B/cancel, actual inputs set state, save and reload, then interact with two background events. Both events assert the correct response from persisted variable/flag state. Screenshots include both condition results per choice; test.log records runtime completion. Source assets remain unchanged.
