# Single-battle multi-hit contact HP timeline

The browser test creates an unsaved custom DOUBLE_KICK-based move, a SHARPEDO target with ROUGH_SKIN, and a HITMONTOP holding SHELL_BELL. It runs the actual WASM battle, without saving content or changing player storage.

- Attacker HP is held through each attack animation.
- First strike: damage 13; attacker HP 50 → 47 (ROUGH_SKIN) → 48 (SHELL_BELL).
- Second strike: damage 14; attacker HP 48 → 45 → 46.
- Exactly one PP is consumed. Seeking to frame zero and replaying to frame 2214 reproduces state and canvas PNG exactly.
- The prior target-HP test also passes: 220 → 209 → 198, with distinct rendered health bars.

Screenshots capture landed HP during message typing, not completed text. They verify health-box values, not full message layout. Native frame tests cover player/enemy attacks with and without SHELL_BELL; battle regression: 404 passed, 2 existing ignored. Assistant/guide regression: 12 passed.

Reproduce:

```sh
PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_contact_hp_browser.cjs
```

This does not establish complete faint/replacement presentation, other recoil families, original hit-count messages, or complete game-editor acceptance. No new model call was made.

Additional native boundary regression: `single_multihit_backup_does_not_inherit_fainted_hp_display` reproduced replacement SNORLAX at 178 actual HP but 0 shown HP. The visible auto-switch now clears the fallen lead's HP snapshots. The test verifies the old identity and zero HP during faint, correct replacement HP on send-out, and only one enemy strike. Battle regression after this fix: 405 passed, 2 existing ignored. No additional browser visual acceptance for this boundary.
