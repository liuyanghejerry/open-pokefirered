# Original Double Present damage arithmetic

Run `python3 reproduce.py` with a C compiler. No ROM, source checkout, Cargo or network is needed. The script verifies literal original function/table hashes, compiles the C harness and requires all 18,120 output rows to match byte for byte.

The frozen source is from pret/pokefirered commit `037335f4c725d7c9aecdac87066f2002b4bd7e14`. It executes complete `CalculateBaseDamage`, `CountAliveMonsInBattle` and `Cmd_damagecalc` bodies. Existing native item getters, hold metadata and stat ratios remain literal. See `functions.json` for source paths, line numbers and body hashes.

The matrix covers all 13×13 Attack/Defense stages, Present powers 40/80/120, critical and Reflect branches, all four attacker IDs, opposing and ally targets, target-partner absence, zero HP without absence, native modifiers and Helping Hand. Reflect with two non-absent defenders computes `2 * (damage / 3)` before the final `+2`. Helping Hand runs after critical multiplication in `Cmd_damagecalc`. Present selects one target and never enters the spread-move damage branch.

Rows are admitted arithmetic inputs, not naturally played turns. Projected structs preserve accessed field types but do not prove native struct layout or a full GBA machine. There is no chooser, accuracy, PP, type/random adjustment, controller, animation or whole-action proof here. NORMAL Present does not execute the retained special/weather/charged-Electric/Enigma branches. Every row guards unused field-ability leaves. See `provenance.json` for exact scope.
