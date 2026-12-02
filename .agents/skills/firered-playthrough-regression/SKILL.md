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
| **2. Subsystem, Side-Quest & Post-Game Scenarios** | `firered/scripts/scenarios.py` (45 specialized `*_regression.py` suites + `sidequests.py` + `save_builder.py`) + `content_regression.py` + `web_runtime_regression.py` + `ui_screens_differential.py` | `s01`–`s11` core subsystems, `s12`–`s15` Kanto/Sevii side-quests, `s16`–`s20` `二周目` post-game quests, and **45 specialized matrices (`s21`–`s65`, 458 E2E cases)**: `s21` Pokémon Center (`pc01`–`pc10`), `s22` Poké Mart (`pm01`–`pm10`), `s23` 375 Items (`iu01`–`iu12`), `s24` 354 Moves (`me01`–`me12`), `s25` 77 Abilities (`ab01`–`ab12`), `s26` PC Storage & Item PC (`ps01`–`ps10`), `s27` Celadon Game Corner (`gc01`–`gc10`), `s28` Fuchsia Safari Zone (`sz01`–`sz10`), `s29` 12 OW Field Moves (`fm01`–`fm12`), `s30` Daycare & Egg Hatching (`dc01`–`dc10`), `s31` Evolution, Level-Up Learn & Tutors (`el01`–`el10`), `s32` In-Game Trades, Obedience & Name Rater (`to01`–`to10`), `s33` Double Battles (`db01`–`db10`), `s34` Seven Island Trainer Tower (`tt01`–`tt10`), `s35` Fishing Rods, Capture Overflow & Whiteout (`fc01`–`fc10`), `s36` FRLG Systems (`fs01`–`fs10`), `s37` Pokédex, Summary, Trainer Card, Options & Questionnaire (`uc01`–`uc10`), `s38` Cold-Boot Opening -> Red's House 2F (`bi01`–`bi10`), `s39` Female Protagonist (`GIRL` / Leaf) (`fp01`–`fp10`), `s40` Mystery Gift, E-Reader, Altering Cave & Special Berries (`mg01`–`mg10`), `s41` Kanto Dungeon Puzzles, Special Terrain & Overworld Poison (`dp01`–`dp10`), `s42` Sevii Islands Exclusive Ferries, Ciphers, Collectibles & Loops (`sv01`–`sv10`), `s43` Battle Economy, Pokérus, Roamer, Trainer Sight & Struggle (`be01`–`be10`), `s44` FRLG `L/R` Help System (`hs01`–`hs10`), `s45` Daisy Grooming, Size Records, Stickers, Photo Printer & Fan Club (`nr01`–`nr10`), `s46` Quest Log, Map Previews & MapNamePopup (`ql01`–`ql10`), `s47` Mail Stationeries, Easy Chat, Mailbox & PC Markings (`mm01`–`mm10`), `s48` Gift Pokémon, Fossils, Statics/Legendaries, Wild Held Items & Shiny (`gs01`–`gs10`), `s49` Battle Tutorials, Early Loss Divergence, Trainer AI & Catch/Learn Flows (`bt01`–`bt10`), `s50` Deep Pokédex Habitats/Search/Area/PID (`pd01`–`pd10`), `s51` Bag Pockets, Berry Pouch, TM Case & Item PC (`bc01`–`bc10`), `s52` Hall of Fame, Credits, Diplomas & Clear Save (`hd01`–`hd10`), `s53` Field Cutscenes, Elevators, Escalators, Weather & BGM (`cw01`–`cw10`), `s54` Cable Club, Union Room & Joyful Game Corner Gates (`cc01`–`cc10`), `s55` Multi-Instance Link & Wireless Multiplayer (`lw01`–`lw10`), `s56` Gen 3 Genetics, Natures, Hidden Power, Friendship & Memos (`gn01`–`gn10`), `s57` Renewable Hidden Items, Badge Boosts & 27 Rival/Gym/E4 R2 Teams (`hb01`–`hb10`), `s58` Cross-Version Link Gates, Mythical Fateful Lock, LG Diploma & Union Room (`cv01`–`cv10`), `s59` Battle Extreme End-of-Turn Timing, Simultaneous KO, Struggle & Baton Pass (`xt01`–`xt10`), `s60` Native 128 KiB GBA `.sav` Flash SRAM Bidirectional Interop & mGBA Co-Run (`gsav01`–`gsav10`), `s61` Link Battle Records Board & Saffron Fan Club (`br01`–`br10`), `s62` Union Room Real-Time Chat & Wireless Status Screen (`uw01`–`uw10`), `s63` Wireless Mystery Gift Sharing, Stamps & E-Reader Trainer Tower (`mt01`–`mt10`), `s64` Oak 16-Tier Rating, League BG Bank-7 Lighting & 4P Multi Battle (`om01`–`om10`), `s65` Live `m4a` Audio/Cry/Fanfare/MONO Parity (`ab01`–`ab10`) + 51 `content_regression.py` cases + `web_runtime_regression.py` (`w01`–`w08`) + `firered-mobile` C ABI tests | `s01`–`s11`: ~15s; 45 specialized matrices (`s21`–`s65`): ~38–48 min; `s12`–`s20`: ~2 min; `content`: ~60s |
| **3. Gherkin BDD Specs** | `firered/scripts/bdd.py` (`bdd_steps.py`, `features/*.feature`) | 51 declarative Given/When/Then acceptance specs (154 scenarios in English & `zh-CN`) over cold-boot, live, multi-instance, mGBA `.sav`, and `SaveBuilder`-constructed worlds covering core flows plus all 45 specialized `.zh.feature` suites | ~220–360s |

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
