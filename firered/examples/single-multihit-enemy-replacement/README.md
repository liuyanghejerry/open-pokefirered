# Enemy replacement presentation after an authored multi-hit move

`test_studio_enemy_replacement_browser.cjs` creates an unsaved custom DOUBLE_KICK-based move and a trainer with SNORLAX then PIDGEY. The actual WASM battle verifies:

- One strike knocks out SNORLAX and consumes one PP; the remaining strike does not hit PIDGEY.
- Attack and faint observations retain SNORLAX. The faint HP is zero.
- The send-out message switches both identity and shown HP to PIDGEY.
- Seeking to zero and replaying to frame 1417 reproduces the state and canvas PNG exactly.
- No content saves, localStorage changes or page errors occur.

The native regression first failed because the faint message read “Foe PIDGEY”. A display-only snapshot now carries the outgoing identity separately from planned battle data. The sprite, healthbox, and faint/animation cries read that presentation identity. The runtime observation exposes `hp_display.enemy_species` for AI diagnosis; it is not writable game state.

Screenshots were visually inspected for species and healthbar identity. Text is still typing in these captures. This does not verify the complete faint animation, all replacement paths, all hazard chains, or original message timing. Battle regression: 406 passed, 2 existing ignored.
