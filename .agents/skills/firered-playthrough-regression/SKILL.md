---
name: firered-playthrough-regression
description: Run end-to-end FireRed (BPRE v1.0) playthrough, side-quest, post-game (二周目), and BDD regression suites. Use when selecting regression coverage, extending milestones or side-quest scenarios, recapturing checkpoints, or diagnosing discrepancies against pret/pokefirered and retail FireRed.
---

# Playthrough & Side-Quest Regression (`open-pokefirered`)

`open-pokefirered` mirrors `open-pokered`'s 3-tier end-to-end regression architecture so that every change is verified with **real controller input** against `pret/pokefirered@037335f4c725d7c9aecdac87066f2002b4bd7e14` and US retail **Pokémon FireRed (BPRE v1.0)**.

Always run with `SDL_AUDIODRIVER=dummy` and place temporary output directories under `<repo>/tmp/` (never commit scratch outputs).

## Three-Tier Regression Stack

| Tier | Entrypoint | Scope | Typical Wall Time |
| --- | --- | --- | --- |
| **1. Linear & Parallel Milestone Playthrough** | `firered/scripts/playthrough_frlg.py` / `playthrough_parallel.py` | Full progression `m01_boot` → `m29_game_clear` (1st Hall of Fame) → `m30`–`m50` (Sevii Islands, National Dex, Ruby/Sapphire, Mewtwo, 3 Birds, Togepi, Selphy, Tanoby Unown, Trainer Tower 4 modes) → `m51_league_rematch` (Round-2 Elite Four & Champion Lv63–75 + 2nd Hall of Fame + cold `CONTINUE`) | ~5–15 min parallel (`--jobs 8`), single leg 10–120s |
| **2. Subsystem, Side-Quest & Post-Game Scenarios** | `firered/scripts/scenarios.py` (`sidequests.py`, `pokecenter_regression.py`, `pokemart_regression.py`, `item_use_regression.py`, `move_effects_regression.py`, `ability_effects_regression.py`, `pc_storage_regression.py`, `game_corner_regression.py`, `safari_zone_regression.py`, `field_moves_regression.py`, `save_builder.py`) + `content_regression.py` | `s01`–`s11` core subsystems, `s12`–`s15` Kanto/Sevii side-quests, `s16`–`s20` `二周目` post-game quests, `s21` (`pc01`–`pc10` Pokémon Center), `s22` (`pm01`–`pm10` Poké Mart), `s23` (`iu01`–`iu12` 375 Items), `s24` (`me01`–`me12` 354 Moves), `s25` (`ab01`–`ab12` 77 Abilities), `s26` (`ps01`–`ps10` PC Storage & Item PC), `s27` (`gc01`–`gc10` Celadon Game Corner), `s28` (`sz01`–`sz10` Fuchsia Safari Zone), `s29` (`fm01`–`fm12` 12 Overworld Field Moves) + 51 `content_regression.py` cases | `s01`–`s11`: ~15s; 9 specialized matrices (`s21`–`s29`): ~5–7 min; `s12`–`s20`: ~2 min; `content`: ~60s |
| **3. Gherkin BDD Specs** | `firered/scripts/bdd.py` (`bdd_steps.py`, `features/*.feature`) | Declarative Given/When/Then acceptance specs (English & `zh-CN`) over live and `SaveBuilder`-constructed worlds (`bag`, `battle`, `blackout.zh`, `construct`, `item_use.zh`, `move_effects.zh`, `ability_effects.zh`, `pc_storage.zh`, `game_corner.zh`, `safari_zone.zh`, `field_moves.zh`, `menus`, `pokecenter.zh`, `pokemart.zh`, `save`, `postgame`) | ~35–50s |

## Choosing the Right Tier

1. **Edited battle, menus, save/load, items, or field moves?**
   Run crate unit tests first, then fast Tier-2 & Tier-3 suites:
   ```bash
   cd firered
   SDL_AUDIODRIVER=dummy python3 -B scripts/scenarios.py --only s01,s02,s03,s04,s05,s06,s07,s08,s09,s10,s11
   SDL_AUDIODRIVER=dummy python3 -B scripts/bdd.py
   ```
2. **Edited map scripts, NPCs, tutors, gifts, fossils, or post-game (`二周目`) triggers?**
   Run the targeted side-quest/post-game scenarios (`s12`–`s20`), `content_regression.py`, and affected milestone segments:
   ```bash
   cd firered
   SDL_AUDIODRIVER=dummy python3 -B scripts/scenarios.py --only s12,s13,s14,s15,s16,s17,s18,s19,s20
   SDL_AUDIODRIVER=dummy python3 -B scripts/content_regression.py --output ../tmp/content-run
   SDL_AUDIODRIVER=dummy python3 -B scripts/playthrough_frlg.py \
       --checkpoints scripts/playthrough-checkpoints \
       --from m34_ruby --until m36_mewtwo --output ../tmp/seg-check
   ```
3. **Full Routine Gate (`battery.sh`)**:
   ```bash
   cd firered
   SDL_AUDIODRIVER=dummy OUT=../tmp/battery bash scripts/battery.sh --quick
   SDL_AUDIODRIVER=dummy OUT=../tmp/battery-full bash scripts/battery.sh --only architecture,app_tests,data_tests,web_check,scenarios,bdd,content,playthrough
   ```

## Constructed Saves (`save_builder.py`)

Use `SaveBuilder` when a test should start in a post-game or mid-story state without re-walking 30 milestones:
```bash
cd firered
python3 -B scripts/save_builder.py -o ../tmp/postgame.json --preset postgame --dex-national
```
- `SaveBuilder().champion()` — 8 badges, story flags cleared, Kanto fly points, 1st Hall of Fame entry.
- `SaveBuilder().postgame(sapphire_done=True)` — National Dex (`0xB9`), Rainbow Pass, Sevii 1–7 fly points, `FLAG_SYS_CAN_LINK_WITH_RS`, Cerulean Cave unguarded.

## Checkpoints & Non-Negotiable Rules

1. **Never weaken the driver to make a test pass.** After documented initial setup (`SaveBuilder` or `give_*`), drive every interaction with real button presses (`tap`, `walk`, `nav_to`, `pick_field_move`, `shop_buy`, `save_with_menu`). When behavior diverges from `pret/pokefirered` or BPRE v1.0, fix the Rust engine or map script data — never inject completion flags mid-scenario.
2. **Checkpoint integrity (`scripts/playthrough-checkpoints/`)**:
   - `--from <MID>` treats `--checkpoints` as read-only unless `--write-set` is passed.
   - Recapture downstream checkpoints (`--from <MID> --write-set`) whenever an earlier leg's resource ledger or saved world state legitimately changes.
3. **Persistence verification**: Full-clear (`m29_game_clear`) and Round-2 (`m51_league_rematch`, `s20`) verdicts require the real Hall of Fame forced save, credits roll, `soft_reset`, and cold-process reload (`continue_after_reset()`) landing at `PalletTown (6, 8)`.
