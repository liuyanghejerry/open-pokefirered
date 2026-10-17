# NPC visibility linked to authored story state

The isolated runtime fixture creates a controller NPC and a friend with a custom visibility flag. Actual YES dialogue sets the flag; save/load hides the friend. Actual NO dialogue clears it; save/load restores the friend. The engine assertions inspect the NPC hidden state and script lock release. The original project assets remain unchanged.

Run `check_studio_dialogue_runtime.py --npc-visibility --output <new-directory>`. The editor supports flag creation and updates, while runtime loading now recognizes saved custom flag names alongside native numeric flags. This tests visibility upon entry/reload; it does not imply immediate removal when merely setting a flag in the current scene.
