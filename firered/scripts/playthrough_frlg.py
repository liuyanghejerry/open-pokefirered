#!/usr/bin/env python3
"""Fresh main-line playthrough (M356) — the FireRed opening chain driven
end-to-end through the debug server with real inputs, as a reachability
regression baseline (open-pokered's fresh m01–m10 analog).

  python3 scripts/playthrough_frlg.py --output /tmp/frlg-first-clear
  # capture the milestone archives into a checkpoint set (M1024)
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
      --output /tmp/frlg-capture
  # run one segment from a checkpoint: the milestones *after* m05_dex, through m07
  python3 scripts/playthrough_frlg.py --checkpoints scripts/playthrough-checkpoints \
      --from m05_dex --until m07_boulder --output /tmp/frlg-segment

`--checkpoints DIR` with `--from` unset is the **capture**: after each milestone's
own `ev(mid, st)` the run saves the game and copies `play.json` to
`DIR/<milestone>.json`, self-checking the archive (present, non-empty, actually
rewritten by that save, a different size from the previous checkpoint, and taken
with the field in the overworld — see `capture_checkpoint`).  `--from MID`
(with `--until`, inclusive) is a **segment**: the run boots from
`DIR/MID.json`, plays the milestones *after* MID, and writes nothing back into
the checkpoint directory — the set is shared, the segments are read-only
consumers of it (`scripts/playthrough_parallel.py` runs them side by side).
A segment's report is the same shape as a full run's, only its
`milestones_total` is the segment's own length.

**Sub-boundaries** (M1025) are the second, finer set of edges: a long leg
declares the points inside it a segment may start or stop at (`SUB_BOUNDARIES`
below, the order the leg crosses them).  A capture saves one archive per
sub-boundary too (`DIR/m11a_grind.json`), `<sub>` is legal for both `--from`
and `--until`, and the milestones' own judgments and the report's shape do
not move: a segment that *stops* at `<sub>` claims no milestone — the leg it
stops inside is the next segment's `--from` and finishes there.  The point is
the parallel wall clock: M1024 could only cut at milestones, so it cost
whatever the longest milestone cost (m10: 799 s of an 800 s run); with the
cuts inside the long legs the plan fits each segment into a budget
(`scripts/playthrough_parallel.py --plan auto`).

Milestones:
  m01_boot        intro cut-scene (controls/Pikachu/Oak/naming) -> bedroom
  m02_starter     Oak intercept -> lab -> CHARMANDER -> lab rival beaten
  m03_to_viridian Mom heal -> Route 1 crossing -> Viridian City arrival
  m04_parcel      Viridian Mart parcel scene -> OAK'S PARCEL
  m05_dex         deliver to Oak -> POKéDEX + five POKé BALLs
  m06_forest      north gate -> Route 2 -> Viridian Forest -> Pewter City
  m07_boulder     Pewter Gym -> BROCK -> the Boulder Badge (+ his TM39)
  m08_route3      Route 3 -> Mt Moon's west door (potions + a second mon)
  m09_cerulean    across Mt Moon: DOME FOSSIL -> Route 4 -> Cerulean City
  m11_rival       Route 4 pocket grind + the Cerulean rival ambush
  m10_cascade     Route 24 catch + grind, Cerulean Gym: MISTY, the Cascade Badge
  m12_bill_ticket Nugget Bridge + BILL's Sea Cottage: the S.S. TICKET
  m13_captain_hm01  Route 5's Underground Path, Vermilion, the S.S. ANNE: HM01
  m14_thunder_badge Vermilion's own gym: the trash-can locks, LT. SURGE, TM34
  m15_rock_tunnel Route 9's ledges + Rock Tunnel crossed: Lavender Town
  m16_rainbow_badge Route 8's Underground Path: Celadon Gym, ERIKA's Rainbow Badge
  m17_saffron_city the TEA in Celadon's Condominiums; Route 7's gate house: Saffron
  m18_silph_scope the Game Corner's poster, the Rocket Hideout's arrows + the
                  Lift Key, the lift to B4F and GIOVANNI: the SILPH SCOPE
  m19_poke_flute  the hideout's own way out, Celadon -> Route 7 -> the
                  Underground Path -> Route 8 -> Lavender: the Tower's seven
                  floors, the 6F ghost calmed under the SILPH SCOPE, Mr. FUJI
                  rescued and the POKé FLUTE
  m20_silph_co   Route 8 west and its gate house: Saffron City, its Center and
                  Mart, and Silph Co.'s eleven floors — the CARD KEY on 5F, the
                  7F rival, GIOVANNI on 11F and the PRESIDENT's MASTER BALL;
                  the street's eight Rockets scatter
  m21_marsh_badge Saffron Gym: the warp-pad maze, the seven psychics down and
                  SABRINA beaten — the MARSH BADGE (and her TM04)
  m22_surf_hm     Route 12's SNORLAX, the land road to Fuchsia, the Safari
                  Zone's ¥500 ticket and the Secret House's HM03
  m23_soul_badge  the zone walked back out, Fuchsia healed and restocked;
                  Fuchsia Gym's invisible-wall maze: KOGA — the SOUL BADGE + TM06
  m24_secret_key  Fuchsia's GOOD ROD and Route 19's beach catch (HM03 taught);
                  Route 19's sea south, Route 20's west and the Seafoam
                  Islands' four floors crossed; Cinnabar Island; the Pokémon
                  Mansion's statue switches and the SECRET KEY
  m25_volcano_badge the mansion walked back out, Cinnabar's Center/Mart taken;
                  the gym unlocked with the SECRET KEY and its six quiz doors
                  answered (door 1's wrong answer fought off against QUINN);
                  BLAINE beaten — the Volcano Badge + TM38
  m26_earth_badge BILL's island scene answered no, Cinnabar's Center/Mart
    taken; the land road home — Route 21's two halves surfed north, Pallet Town
    and Route 1 walked: Viridian City, healed and restocked; the gym's door
    (badges 2..7) and its ArrowPad room solved — the middle lane, BLACK BELT
    TAKASHI's column and the way round his vacated row-2 seat; GIOVANNI beaten —
    the Earth Badge (the eighth) + TM26
  m27_strength  the land road home walked back south (Viridian's forest crossing,
    Pewter, Route 3, Mt Moon's east crossing, Cerulean, Route 5's gate house,
    Saffron, Routes 8 and 12..15) into Fuchsia; the Safari Zone's ¥500 ticket and
    its four-area road to the WEST area's own lane, the GOLD TEETH's ball taken
    and the visit closed; the WARDEN's house: the teeth handed over for HM04 —
    STRENGTH taught, armed from the party page and the house's own boulder pushed
    one tile (the RARE CANDY nook it opens is the proof)
  m28_indigo  the sea road home (Route 19's beach and water, the Seafoam
    crossing, Route 20's west sea into Cinnabar, Route 21 North and Route 1)
    into Viridian; Route 22's west lane and its late rival beaten (the pond
    surfed, the fence row's own fight); the North Entrance's Boulder Badge
    check and Route 23's seven policemen — the lake surfed between them —
    up to Victory Road: the boulder pushed onto 2F's floor switch, the
    barrier it opens, 3F's own switch and the hole (the floor boulder dropped
    into it and the player after it), 2F's hall boulder walked onto the second
    switch, the east chamber, and Route 23's north road through its maze to
    the INDIGO PLATEAU and the league's own Pokémon Center

Exit 0 only when every milestone is reached. Wild battles are fought with
real A taps; a whiteout consumes a retry and the run replans from the map
the game dropped the player on (experience is kept, so each attempt
continues stronger).
"""
import argparse
import datetime
import hashlib
import os
import shutil
import traceback
import json
import subprocess
import tempfile
import time
from pathlib import Path

from frlg import (FIELD_MOVES, Game, Replan, Whiteout, component_size,
                  item_price, m01_boot, pocket_of, require)

ROOT = Path(__file__).resolve().parent.parent

MILESTONES = [
    ("m01_boot", "intro cut-scene through to bedroom control"),
    ("m02_starter", "Oak intercept, CHARMANDER, lab rival beaten"),
    ("m03_to_viridian", "Mom heal, Route 1 crossing, Viridian arrival"),
    ("m04_parcel", "Viridian Mart parcel scene"),
    ("m05_dex", "parcel delivered: POKéDEX + five POKé BALLs"),
    ("m06_forest", "Viridian's north gate, Route 2, Viridian Forest, Pewter"),
    ("m07_boulder", "Pewter Gym: BROCK beaten, the Boulder Badge + TM39"),
    ("m08_route3", "Route 3 into Mt Moon's first room (potions + a partner)"),
    ("m09_cerulean", "Mt Moon crossed: DOME FOSSIL, Route 4, Cerulean City"),
    ("m11_rival", "Cerulean rival ambush: the FAME CHECKER, Route 24 opened"),
    ("m10_cascade", "Cerulean Gym: MISTY beaten, the Cascade Badge + TM03"),
    ("m12_bill_ticket", "Nugget Bridge + BILL's Sea Cottage: the S.S. TICKET"),
    ("m13_captain_hm01", "Route 5's Underground Path, Vermilion, the S.S. ANNE: HM01"),
    ("m14_thunder_badge", "Vermilion Gym: LT. SURGE beaten, the Thunder Badge + TM34"),
    ("m15_rock_tunnel", "Route 9's ledges + Rock Tunnel crossed: Lavender Town"),
    ("m16_rainbow_badge", "Route 8's Underground Path: Celadon Gym, ERIKA, the Rainbow Badge + TM19"),
    ("m17_saffron_city", "Celadon's Condominiums: the TEA; Route 7's gate house: Saffron City"),
    ("m18_silph_scope", "the Rocket Hideout: the poster's switch, the arrows, the Lift Key, GIOVANNI's SILPH SCOPE"),
    ("m19_poke_flute", "the Pokémon Tower: the 6F ghost calmed, Mr. FUJI rescued, the POKé FLUTE"),
    ("m20_silph_co", "Silph Co.'s eleven floors: the CARD KEY, the 7F rival, GIOVANNI — "
                     "Saffron's rockets scatter"),
    ("m21_marsh_badge", "Saffron Gym: the warp-pad maze, the seven psychics, SABRINA — "
                        "the Marsh Badge + TM04"),
    ("m22_surf_hm", "Route 12's sleeping SNORLAX woken with the POKé FLUTE and beaten; "
                    "the land road (Route 13/14/15) to Fuchsia City; the Safari Zone's "
                    "¥500 ticket and the Secret House's HM03"),
    ("m23_soul_badge", "the Safari Zone walked back out, Fuchsia City healed and "
                       "restocked; Fuchsia Gym's invisible-wall maze walked: "
                       "KOGA beaten — the Soul Badge + TM06"),
    ("m24_secret_key", "the GOOD ROD fished off Route 19's beach and HM03 taught "
                       "to the catch; Route 19's sea south and Route 20's west "
                       "(the Seafoam Islands' four floors crossed — the ROM's own "
                       "rocks leave no other way); Cinnabar Island healed and "
                       "restocked; the Pokémon Mansion's statue switches and the "
                       "SECRET KEY"),
    ("m25_volcano_badge", "the mansion walked back out (the B1F switch's other "
                          "state) and Cinnabar's own Center/Mart taken; the gym's "
                          "door opened with the SECRET KEY and its six quiz doors "
                          "answered — door 1's wrong answer fought off against "
                          "QUINN; BLAINE beaten: the Volcano Badge (the seventh) "
                          "+ TM38"),
    ("m26_earth_badge", "BILL's island scene answered no and Cinnabar's Center/"
                        "Mart taken; Route 21's two halves surfed north and "
                        "Route 1 walked: Viridian City, healed and restocked; the "
                        "gym's door (badges 2..7) walked through and its ArrowPad "
                        "room solved — the right-hand lane, the middle room, "
                        "BLACK BELT TAKASHI's own column and the way round his "
                        "vacated row-2 seat; GIOVANNI beaten: the Earth Badge "
                        "(the eighth) + TM26"),
    ("m27_strength", "the land road home walked — Viridian's forest crossing to "
                     "Pewter, Route 3 and Mt Moon's east crossing, Cerulean and "
                     "Route 5's gate house: Saffron, Route 8's road and Routes "
                     "12..15 down into Fuchsia; the Safari Zone's ¥500 ticket and "
                     "its four-area road to the WEST area's own lane, the GOLD "
                     "TEETH's ball taken and the visit's own way out; the WARDEN's "
                     "house: the teeth handed over for HM04 — STRENGTH taught to "
                     "the lead, armed from the party page, and the house's own "
                     "boulder pushed one tile west (the RARE CANDY nook it opens "
                     "is the proof); and the VS SEEKER's own errand — the harbour "
                     "road to Vermilion's Center for the item, Route 13's BEAUTY "
                     "SHEILA re-fought 58 times off the seeker's charge "
                     "(¥3,528 a round; the farm is cut into eight pieces at its "
                     "own round edges), and the purse it raises turned into the "
                     "league's kit: HYPER POTIONs and REVIVEs at Saffron's counter "
                     "and the X items at Celadon's 5F — the money and the levels "
                     "the gauntlet's four rooms + champion are m29's costs"),
    ("m28_indigo", "the sea road home — Route 19's beach and water, the Seafoam "
                   "crossing's four floors and Route 20's west sea into Cinnabar, "
                   "then Route 21's two halves and Route 1 into Viridian City, "
                   "healed and restocked; Route 22's west lane: the pond surfed "
                   "and its late rival beaten (the fence row's own boss fight), "
                   "the North Entrance's Boulder Badge check and Route 23's seven "
                   "policemen — the lake surfed between them — up to Victory "
                   "Road: the 2F boulder pushed onto the floor switch, the barrier "
                   "it opens, 3F's own switch and the hole (the floor boulder "
                   "dropped into it and the player after it), 2F's hall boulder "
                   "walked onto the second switch, the east chamber; Route 23's "
                   "north road through its maze to the INDIGO PLATEAU and the "
                   "league's own Pokémon Center"),
    ("m29_game_clear", "the Elite Four's ladder walked room by room (LORELEI, "
                       "BRUNO, AGATHA, LANCE — each room's own entry scene, "
                       "the X items' prelude and the fight, its door north "
                       "opened by the leader's own flag), the champion's room "
                       "(its OnFrame scene's walk-in and the starter-matched "
                       "six-mon fight, won on the PP restore the Tower's "
                       "ELIXIR bought), the Hall of Fame (`EnterHallOfFame`, "
                       "the record and the League's own reset) and the staff "
                       "roll run out: `FLAG_SYS_GAME_CLEAR`, `hof`, "
                       "`lastheal` back at Pallet Town — the cartridge's own "
                       "ending, and the save the game continues from"),
    ("m30_sevii_first_trip", "the post-game trip to ONE ISLAND: the sea road "
                             "south (Pallet's shore, Route 21's two halves) to "
                             "CINNABAR's Pokémon Center, BILL asked YES (the "
                             "`VAR_MAP_SCENE_CINNABAR_ISLAND_2` scene, the "
                             "street's own `ExitPokeCenterForOneIsland` and the "
                             "seagallop crossing), ONE ISLAND's harbor and "
                             "street (the walk to the Center's door) and the "
                             "`MeetCelioScene` itself — the METEORITE, the TRI "
                             "PASS, `FLAG_SYS_SEVII_MAP_123`, "
                             "`FLAG_SYS_PC_STORAGE_DISABLED` and the scene var "
                             "at 1"),
    ("m31_lostelle", "Two Island's JOYFUL GAME CORNER (the father's plea for "
                     "the missing LOSTELLE), the Tri Pass menu across to "
                     "THREE ISLAND (the gang's argument row and the four "
                     "fights at the town's own y=27/y=26 tiles), BOND BRIDGE "
                     "and BERRY FOREST (the wild HYPNO, the rescue and the "
                     "warp home) and the METEORITE handed to her father for "
                     "the MOON STONE — the post-game's second leg, ending with "
                     "`FLAG_RESCUED_LOSTELLE`, "
                     "`FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER`, "
                     "`VAR_MAP_SCENE_THREE_ISLAND` 4, "
                     "`VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER` 3, "
                     "`VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F` 2 (the var "
                     "that arms Bill's own Center scene) and the METEORITE "
                     "gone from the bag"),
    ("m32_return_to_kanto", "the Center's own send-off: ONE ISLAND's harbour "
                            "and street walked to the Center, the four exit "
                            "tiles of its 1F stepped on (armed at "
                            "`VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F` 2), "
                            "BILL's \"we should head back to KANTO\" scene run "
                            "out (`FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL`, the "
                            "var to 3, `FLAG_HIDE_CINNABAR_BILL` cleared, "
                            "`VAR_MAP_SCENE_CINNABAR_ISLAND` to 3) and the "
                            "crossing it hands to `EventScript_SetSail` — "
                            "`sSeag`'s own `SEAGALLOP_CINNABAR_ISLAND` dock on "
                            "CINNABAR's street, where the map's OnFrame row is "
                            "`…_ReturnFromSeviiIslands`: BILL's good-bye, his "
                            "`removeobject`, the island var to **4** and the "
                            "two LOSTELLE flags — the two states the island "
                            "harbours' Tri Pass menus read (`VERMILION`'s own "
                            "row is behind the var at 4; the leg reads the "
                            "list's *before* side, three rows, at the harbour "
                            "it passes through)"),
    ("m33_national_dex", "OAK's own sixty: the catch tour out of Cinnabar's "
                         "checkpoint — the north channel's HORSEA/MAGIKARP/"
                         "TENTACOOL, the MANSION's four, Route 21's TANGELA, "
                         "Viridian's pond and Route 22, Route 2's and Viridian "
                         "Forest's five, Route 3 and Mt Moon, Route 4 and "
                         "Route 24, Route 5's MEOWTH and Saffron's road to "
                         "Vermilion, Route 9/10's VOLTORB and Rock Tunnel, "
                         "Lavender's road west and Route 12..15 down to "
                         "Fuchsia, and the sea home over the Seafoam Islands "
                         "(SEEL, GOLBAT, GOLDUCK, DEWGONG) — then Pallet "
                         "Town's lab, OAK's own `TryStartNationalDexScene` "
                         "(the 60-caught gate), the two dex units and "
                         "`EnableNationalPokedex`: `FLAG_SYS_NATIONAL_DEX` and "
                         "`VAR_NATIONAL_DEX = 0x6258` up, with the port's own "
                         "`national_dex_ready` left as the Hall of Fame's"),
]


# `--from`'s "no checkpoint at all" marker: the segment opens a new game (the
# first segment of the parallel plan is the table's head).
START_MARKER = "start"

# ── M1025: the sub-boundaries (a long leg's own cut points) ─────────────
#
# M1024 could only cut the walk where a *milestone* ends, so its parallel wall
# clock was whatever the longest milestone cost (m10's Route 24 catch + grind +
# Misty was 799 s of an 800 s run).  A sub-boundary is an edge *inside* a leg,
# at a point the leg crosses anyway:
#
#   * a capture (`--checkpoints`, no `--from`) saves an archive there too
#     (`DIR/<sub>.json`, beside the milestone archives) and self-checks it the
#     same way;
#   * `--from <sub>` boots a segment at that edge with the rest of its leg still
#     ahead of it (`--from m10c_grind --until m10_cascade` = the gym alone);
#   * `--until <sub>` stops a segment at that edge: the leg it stops inside is
#     *not* finished, so that segment claims no milestone and the next segment
#     (`--from <sub>`) finishes it.  Every milestone still fires its own `ev`
#     exactly once, and the 17/17 gate reads exactly as it did.
#
# The rows are in the order their own leg crosses them.
SUB_BOUNDARIES = {
    "m07_boulder": [
        ("m07a_grind", "Route 2's grass: the lead ground to the gym's level"),
    ],
    "m11_rival": [
        ("m11a_grind", "Route 4's pocket: the fire lead ground to L26"),
        ("m11b_trainee", "the second mon caught and ground to L22"),
    ],
    "m10_cascade": [
        ("m10a_kit", "Cerulean's Center + mart: the catch errand's kit"),
        ("m10b_caught", "Route 24's grass: the ODDISH caught"),
        ("m10c_grind", "the answer one level further along on Route 24"),
        ("m10d_ready", "the answer at L16 with ABSORB, back in Cerulean"),
    ],
    "m15_rock_tunnel": [
        ("m15a_cerulean", "the road's kit: healed and restocked, in Cerulean"),
    ],
    "m18_silph_scope": [
        ("m18a_gamecorner", "the Game Corner's back room: the poster's guard beaten, "
                            "the switch pushed"),
        ("m18b_lift_key", "the hideout's B4F west half: the LIFT KEY in the bag"),
        ("m18c_lift", "the car's B4F landing: B4F's east half, the door grunts ahead"),
    ],
    "m19_poke_flute": [
        ("m19a_out", "out of the Rocket Hideout: Celadon's own street, the Game "
                     "Corner door behind the player"),
        ("m19b_lavender", "Route 7, the Underground Path and Route 8 walked: "
                          "Lavender Town, healed and ready for the Tower"),
        ("m19c_tower", "the Tower's own 6F: the ghost Marowak still holds the "
                       "7F stair (the SILPH SCOPE in the bag)"),
    ],
    "m20_silph_co": [
        ("m20a_saffron", "Route 8 and its gate house walked: Saffron City, the "
                         "Center's heal and the Mart's own shelf taken"),
        ("m20b_cardkey", "Silph Co.'s 5F: the CARD KEY in the bag, in the "
                         "bottom corridor's own corner"),
        ("m20c_rival", "Silph Co.'s 7F: the rival beaten in the west pocket"),
        ("m20d_giovanni", "Silph Co.'s 11F: GIOVANNI down, the MASTER BALL in "
                          "the bag — the rockets scattered"),
    ],
    "m21_marsh_badge": [
        ("m21a_kit", "Saffron's own Center and Mart: the gym's kit in the bag, "
                     "on the city's street"),
        ("m21b_trainers", "the gym's rooms walked: the seven psychics down, "
                          "back out on Saffron's street"),
        ("m21c_ring", "the pads crossed a second time: in SABRINA's room, at "
                      "her own doorway (the fight still ahead)"),
    ],
    "m22_surf_hm": [
        ("m22a_route12", "Saffron's gate house and Route 8 walked: Lavender "
                         "Town (healed, the road's own kit), then Route 12's "
                         "north gate — at the sleeping SNORLAX's row"),
        ("m22b_snorlax", "the POKé FLUTE played and the L30 beast beaten: the "
                         "road south of it is open"),
        ("m22c_fuchsia", "Route 12's second half, Route 13's west lane, Route "
                         "14's descent and Route 15's west end walked: Fuchsia "
                         "City, healed at its own Center"),
        ("m22d_safari", "the ¥500 paid at the Safari Zone's counter, the "
                        "Center and West areas crossed: the Secret House's own "
                        "floor, the attendant's HM03 still ahead"),
    ],
    "m23_soul_badge": [
        ("m23a_out", "the zone's four areas walked backwards (West -> North -> "
                     "East -> Center) and the ticket closed at the house: back "
                     "on Fuchsia's own street, the Center and Mart still ahead"),
        ("m23b_kit", "Fuchsia's Center and Mart taken: healed and restocked, "
                     "back on the city's street"),
        ("m23c_maze", "the gym's invisible-wall maze walked: KOGA's own "
                      "doorway (7,14), the leader's fight still ahead"),
    ],
    "m24_secret_key": [
        ("m24a_kit", "Fuchsia's House2 and Mart taken (the GOOD ROD and the "
                     "catch's balls), Route 19's beach walked: a HORSEA/KRABBY "
                     "off the rod's own slots, HM03 taught to it"),
        ("m24b_sea", "the beach's own water entered with HM03 and Route 19 "
                     "surfed south, its seam crossed west: Route 20's east sea"),
        ("m24c_cave", "Route 20's east sea and the Seafoam island's land "
                      "walked west to the west cave mouth: Seafoam Islands "
                      "1F -> B1F -> B2F -> B3F, the calm channel surfed, and "
                      "back up to the *east* mouth — Route 20's west sea, the "
                      "peninsula's own water"),
        ("m24d_cinnabar", "Route 20's west sea surfed to Cinnabar Island's "
                          "channel and landed on its shore; its Center and "
                          "Mart taken: healed and restocked"),
        ("m24e_mansion", "the mansion walked: 1F -> 2F -> 3F, the 3F statue "
                         "up, down to 1F and the B1F stair, the two B1F "
                         "statues — at the SECRET KEY's own doorway (5,6); "
                         "the ball itself is the leg's tail"),
    ],
    "m25_volcano_badge": [
        ("m25a_out", "the mansion walked back out — the B1F switch flipped "
                     "down again (the way out's own state) and the (33,29) "
                     "stair, then 1F and Cinnabar's street; its Center and "
                     "Mart taken: healed and restocked, on the island's own "
                     "road"),
        ("m25b_quiz", "the gym's door opened with the SECRET KEY and the six "
                      "quiz doors answered in the order the rooms force — "
                      "door 1's wrong answer fought off against QUINN, the "
                      "other five right — at BLAINE's own mat (5,5); his "
                      "fight is the leg's tail"),
    ],
    "m26_earth_badge": [
        ("m26a_viridian", "BILL's Cinnabar scene played out and answered no, "
                          "the island's Center and Mart taken (the last shelf "
                          "with HYPER POTIONs on it); Route 21 South and "
                          "North surfed north and Pallet Town's shore and "
                          "grass crossed, Route 1's lane walked: Viridian "
                          "City, healed and restocked at its own Center and "
                          "Mart, on the city's street"),
        ("m26b_gym", "the gym's door walked through (badges 2..7 unlocked it "
                     "at the map's own OnTransition) and the ArrowPad room's "
                     "lane solved — the right-hand wall, the middle room, the "
                     "x=10 column's own watch walked into BLACK BELT TAKASHI's "
                     "sight and fought, the way round his vacated row-2 seat "
                     "by the (19,14)/(19,2) pads, and row 2's corridor west "
                     "through the seat itself: GIOVANNI's own doorway (2,3); "
                     "the leader's fight is the leg's tail"),
    ],
    "m27_strength": [
        ("m27a_road", "the road home's land half walked south: Viridian's own "
                      "Center and Mart, Route 2 and Viridian Forest crossed "
                      "into Pewter (its Center healed), Route 3's zigzag and "
                      "Mt Moon's east crossing (1F -> B1F -> B2F -> B1F's east "
                      "half), Route 4's one-way ledge hop into Cerulean (its "
                      "Center healed and its Mart's shelf taken), the burgled "
                      "house's hole into the south strip, Route 5's lane south "
                      "through its own gate house into Saffron (its Center), "
                      "Route 8's road east into Lavender (its Center and Mart) "
                      "and Routes 12/13/14/15 down into Fuchsia, healed at its "
                      "own Center"),
        ("m27b_safari", "the Safari Zone's own ticket paid (¥500 and the 600 "
                        "steps), the visit's four-area road walked — CENTER "
                        "east into EAST, north into NORTH and through its "
                        "western mouth into the WEST area — at the GOLD "
                        "TEETH's own lane on the plateau's west wall (the ball "
                        "itself is the next part's)"),
        ("m27c_teeth", "the GOLD TEETH's ball taken and the hatched visit "
                       "closed: the zone's four areas walked back out of the "
                       "house and Fuchsia's own Center's heal, on the city's "
                       "street with the teeth in the bag"),
        ("m27d_warden", "the WARDEN's own house: his counter row faced, the "
                        "gibberish asked and answered, the teeth handed over — "
                        "HM04 in the bag and the exchange's own flag up; "
                        "STRENGTH taught to the lead, armed from the party "
                        "page, and the house's own boulder pushed one tile "
                        "west (the RARE CANDY nook it opens is the proof)"),
        ("m27ea_item", "the VS SEEKER's own errand walked: the land road "
                       "north to Saffron (BEAUTY SHEILA's base row fought on "
                       "Route 13's corridor on the way), Route 6 down to "
                       "Vermilion's Pokémon Center 1F for the item (the "
                       "woman's own script, `FLAG_GOT_VS_SEEKER`), and the "
                       "road back through Saffron and Routes 8/12 to Route "
                       "13's own farm lane"),
        ("m27e_seeker", "the farm's own first cut (M1068): rounds 1-7 of the "
                        "58 `BEAUTY_SHEILA_2` rematches off the seeker's "
                        "100-step charge (¥3,528 a round; the mark is an "
                        "eight-tile one, the lane's own corridor the charge) "
                        "— the purse the league's kit is paid from"),
        ("m27e_seeker2", "the farm's second cut: rounds 8-14, same lane, same "
                         "round"),
        ("m27e_seeker3", "the farm's third cut: rounds 15-21"),
        ("m27e_seeker4", "the farm's fourth cut: rounds 22-28"),
        ("m27e_seeker5", "the farm's fifth cut: rounds 29-35"),
        ("m27e_seeker6", "the farm's sixth cut: rounds 36-42"),
        ("m27e_seeker7", "the farm's seventh cut: rounds 43-50"),
        ("m27e_seeker8", "the farm's eighth cut — rounds 51-58, and then the "
                         "purse turned into the league's kit (HYPER POTIONs "
                         "and REVIVEs at Saffron's counter, the X items at "
                         "Celadon's 5F) and the road home to Fuchsia"),
    ],
    "m28_indigo": [
        ("m28a_road", "the sea road home walked: the WARDEN's house left, "
                      "Fuchsia's own Center healed, Route 19's beach and water "
                      "south and west (the Seafoam Islands' four floors "
                      "crossed — 1F, B1F, B2F, B3F, the calm channel surfed) "
                      "and Route 20's west sea to Cinnabar's shore; Route 21 "
                      "South and North surfed north and Pallet Town's shore "
                      "and grass crossed, Route 1's lane walked: Viridian "
                      "City, healed and restocked at its own Center and Mart"),
        ("m28a_route23", "Route 22's own west lane: the east half walked to "
                         "the fence row, the late rival's challenge taken and "
                         "his team beaten, the pond surfed to the west half, "
                         "the North Entrance's door entered and the Boulder "
                         "Badge check passed; Route 23's seven policemen "
                         "recognized (the lake between the Rainbow and Soul "
                         "gates surfed), the Earth Badge's own gate walked — "
                         "at the Victory Road mouth's approach (5,29)"),
        ("m28b_victory", "Victory Road crossed: 1F's grass walked to the (3,2) "
                         "stair, 2F's boulder pushed onto the (2,19) floor "
                         "switch, the rock barrier it opens taken into the hall, "
                         "the (34,9) stair up to 3F and 3F's ridge boulder "
                         "walked onto its own (7,7) switch (the barrier below "
                         "the ridge is what opens the way south), the (33,18) "
                         "boulder shoved east into the floor hole and the "
                         "player's own fall after it onto 2F's (34,19), the "
                         "revealed boulder walked west along row 19 onto the "
                         "(14,19) switch, and the (36,17)/(37,10) hop through "
                         "3F's east pocket into 2F's east chamber: the (48,12) "
                         "door onto Route 23's north road (18,28)"),
    ],
    "m29_game_clear": [
        ("m29a_lorelei", "the League's own front door taken (the Center's "
                         "(4,1) door, the LORELEI room's entry scene) and "
                         "LORELEI beaten: the intro box, the X items' prelude "
                         "and the fight's own loop — `FLAG_DEFEATED_LORELEI` "
                         "up and the north door (6,2) open"),
        ("m29b_bruno", "BRUNO beaten on the same road: his room's entry "
                       "scene, the prelude, the fight — "
                       "`FLAG_DEFEATED_BRUNO` up and the door north open"),
        ("m29c_agatha", "AGATHA beaten: her room's entry scene, the prelude, "
                        "the fight (her GENGAR's own DISABLE is walked "
                        "around) — `FLAG_DEFEATED_AGATHA` up and the door "
                        "north open"),
        ("m29d_lance", "LANCE's room walked in (its own corridor entry — the "
                       "one-way point of no return) and LANCE beaten: the "
                       "prelude, the fight, `FLAG_DEFEATED_LANCE` up and the "
                       "door north (6,4)/(6,5) open — the champion's room is "
                       "the next cut's own"),
    ],
    "m33_national_dex": [
        ("m33a_kit", "Cinnabar's own counter: the tour's balls bought "
                     "(GREAT BALLs and a few ULTRA BALLs), on the island's "
                     "street"),
        ("m33b_shore", "Cinnabar's north channel fished and surfed: HORSEA, "
                       "MAGIKARP and TENTACOOL in the dex, back on the shore"),
        ("m33c_mansion", "the Pokémon Mansion's first floor walked for its "
                         "own table — GRIMER, KOFFING, GROWLITHE and WEEZING "
                         "— and the front door walked back out to Cinnabar's "
                         "street"),
        ("m33d_route21", "Route 21's two halves surfed north and TANGELA's "
                         "own island grass walked: Pallet Town's shore"),
        ("m33e_viridian", "Route 1 walked, Viridian's pond fished and surfed "
                          "(POLIWAG, GOLDEEN, PSYDUCK), the Mart's ball shelf "
                          "taken and Route 22's grass walked (MANKEY, "
                          "SPEAROW): back on Viridian's street"),
        ("m33f_forest", "Route 2's south grass (CATERPIE, WEEDLE) and "
                        "Viridian Forest crossed (METAPOD, KAKUNA, PIKACHU): "
                        "Pewter City"),
        ("m33g_route3", "Pewter's east road: Route 3's grass (JIGGLYPUFF, "
                        "NIDORAN_M, NIDORAN_F) and Mt Moon's first room "
                        "(ZUBAT, GEODUDE, PARAS, CLEFAIRY), inside the cave"),
        ("m33h_cerulean", "Mt Moon's east crossing, Route 4's grass (EKANS), "
                          "Cerulean's Center and Route 24's grass (ABRA): back "
                          "on Cerulean's street"),
        ("m33i_vermilion", "Cerulean's south strip, Route 5's grass (MEOWTH), "
                           "Saffron's own Center and Route 6's road down: "
                           "Vermilion City"),
        ("m33j_tunnel", "the road east again — Route 9's ledges, Route 10's "
                        "grass (VOLTORB) and Rock Tunnel's own crossing "
                        "(MACHOP, ONIX): Lavender Town"),
        ("m33k_sea", "the road south — the Pokémon Tower's own seven floors "
                     "(GASTLY, CUBONE, HAUNTER), Route 12/13/14/15 down to "
                     "Fuchsia, Route 19's beach and sea, the Seafoam crossing's "
                     "own four floors (SEEL, GOLBAT, GOLDUCK, DEWGONG) and Route "
                     "20's west sea onto Cinnabar"),
    ],
}


def milestone_ids():
    """The milestone ids in play order (`MILESTONES`' own order — the table is
    the single source of truth: m11 comes before m10, the legs' dependency)."""
    return [mid for mid, _ in MILESTONES]


def sub_boundaries(mid):
    """A leg's own sub-boundaries, in the order the leg crosses them."""
    return list(SUB_BOUNDARIES.get(mid, []))


def boundary_ids():
    """Every cut point of the walk, in play order: each milestone followed by
    its own sub-boundaries (`START_MARKER` is the head, not in here)."""
    out = []
    for mid in milestone_ids():
        out += [sid for sid, _ in sub_boundaries(mid)]
        out.append(mid)
    return out


def boundary_parent(bid):
    """The milestone a boundary belongs to: the milestone itself, or the leg a
    sub-boundary sits inside."""
    if bid in milestone_ids():
        return bid
    for mid in milestone_ids():
        if any(sid == bid for sid, _ in sub_boundaries(mid)):
            return mid
    return None


def boundary_desc(bid):
    """What a boundary is, for `--list`'s plan print."""
    for mid, desc in MILESTONES:
        if mid == bid:
            return desc
    for mid in milestone_ids():
        for sid, desc in sub_boundaries(mid):
            if sid == bid:
                return f"{mid}: {desc}"
    return "?"


def segment_ids(frm=None, until=None):
    """The milestones a `--from`/`--until` segment runs, for boundaries (`frm`
    and `until` are either a milestone or one of its sub-boundaries).

    Both edges are exclusive of the work already done: a segment starting at a
    *sub-boundary* still has its own milestone to finish (the leg resumes from
    that point), while a segment stopping at one does not claim it.  So
    `--from m10c_grind --until m10_cascade` runs m10 to the badge, and
    `--from m11_rival --until m10b_caught` claims nothing — it plays m10's leg
    up to the catch and hands the rest to the next segment.
    `frm=None`/`START_MARKER` is the new-game head of the table; `until=None`
    is the table's last milestone."""
    ids = milestone_ids()
    if frm in (None, START_MARKER):
        start = 0
    else:
        parent = boundary_parent(frm)
        require(parent is not None, f"unknown --from boundary {frm!r}")
        start = ids.index(parent) + (0 if frm != parent else 1)
    if until is None:
        stop = len(ids)
    else:
        parent = boundary_parent(until)
        require(parent is not None, f"unknown --until boundary {until!r}")
        stop = ids.index(parent) + (1 if until == parent else 0)
    require(stop >= start,
            f"nothing to run: --from {frm} --until {until} runs backwards")
    return ids[start:stop]


def partial_leg(frm=None, until=None):
    """The leg a segment runs *without* claiming its milestone: `until` when it
    is a sub-boundary (`None` otherwise).  `frm`'s own leg is that leg too when
    the segment both starts and stops inside it."""
    if until is None or until == boundary_parent(until):
        return None
    return boundary_parent(until)


def resume_boundary(frm):
    """`{milestone: sub-boundary}` — the leg `frm` boots inside, when `frm` is a
    sub-boundary (`{}` for a milestone or the new game)."""
    parent = boundary_parent(frm) if frm not in (None, START_MARKER) else None
    if parent is None or frm == parent:
        return {}
    return {parent: frm}


def full_milestone_id(short):
    """`ev`'s arg ("m03") -> the table's id ("m03_to_viridian"). The milestone
    functions call `ev` with the short id (their own name in the sources), while
    the checkpoint files and the report's milestones are the table's."""
    for mid in milestone_ids():
        if mid == short or mid.startswith(short + "_"):
            return mid
    raise AssertionError(f"no milestone matches {short!r}")


def enter_warp(g, tile, direction, expect_map=None, steps=20, item=None):
    """nav_to the tile in front of `tile`, step onto it, wait for control.
    `item` rides through to `nav_to` for the walk's own battles."""
    x, y = tile
    dx, dy = {"up": (0, -1), "down": (0, 1), "left": (-1, 0), "right": (1, 0)}[direction]
    g.nav_to(x - dx, y - dy, item=item)
    g.face(direction)
    g.d.press(direction)
    g.step(steps)
    # the arrival may immediately open a scene dialogue (parcel scene):
    # reaching the map is enough, dialogue handling is the caller's job
    g.wait("control_ready", 600, must=False)
    if expect_map is not None and g.st()["map"] != expect_map:
        # An arrow mat answers only the pad held its own way (`TryArrowWarp`,
        # src/field_control_avatar.c:826-853) while the step onto it is
        # ordinary floor — and an approach from another side leaves the player
        # standing on the mat facing the wrong way.  Offer each pad in turn
        # before giving up (M1064: SaffronCity's west gate, Silph Co 1F's
        # east pad and Cinnabar Mansion's front door are all mats).
        for d in (direction, "up", "down", "left", "right"):
            if g.st()["map"] == expect_map:
                break
            g.face(d)
            g.d.press(d)
            g.step(steps)
            g.wait("control_ready", 600, must=False)
    if expect_map is not None and g.st()["map"] != expect_map:
        # Not `require`: a leg whose plan was written for another map (a heal
        # or a whiteout put the player down elsewhere, or the warp never fired)
        # wants to re-plan and retry, not to die here (M978, `Replan`).
        raise Replan(f"warp {tile} expected {expect_map}, at {g.pos()}")


def m01_boot_milestone(g, ev):
    st = m01_boot(g)
    require(st["map"] == "PalletTown_PlayersHouse_2F", f"not in bedroom: {st['map']}")
    # m01_boot types the same name the ROM frame-oracle's setup does (A on the
    # naming keyboard fills the field with A's), so the screens that print
    # `{PLAYER}` line up with the ROM's.
    require(st["pname"] == "AAAAAAA" and st["rname"] == "AAAAAAA",
            f"naming failed: {st['pname']}/{st['rname']}")
    ev("m01", st)


def m02_starter(g, ev):
    enter_warp(g, (10, 2), "up", expect_map="PalletTown_PlayersHouse_1F")
    enter_warp(g, (4, 8), "down", expect_map="PalletTown")
    # off the door tile, then north to Oak's trigger
    # The press walks: a direction the player does not face is spent on the
    # turn beat (M994) — face it first, then the press is the step.
    g.face("down")
    g.d.press("down")
    g.step(18)
    g.nav_to(12, 9)
    g.nav_to(12, 2)
    # The press walks: a direction the player does not face is spent on the
    # turn beat (M994) — face it first, then the press is the step.
    g.face("up")
    g.d.press("up")
    # Oak's grass intercept is the map's own script now (M720,
    # `PalletTown_EventScript_OakTriggerLeft`): `delay 30`, "OAK: Hey! Wait!",
    # `delay 85`, the exclamation and his walk-in, "It's unsafe!", then both of
    # them through the lab door and the warp. Page the whole thing out.
    texts = []
    for _ in range(600):
        st = g.st()
        if st["map"] == "PalletTown_ProfessorOaksLab" and not st.get("script"):
            break
        if st["mode"] == "dialog":
            for t in st.get("dtext") or []:
                if t not in texts:
                    texts.append(t)
            g.interact()
        else:
            g.step(4)
    joined = " ".join(" ".join(texts).split())
    require("Hey! Wait!" in joined, f"Oak intercept text: {joined[:120]!r}")
    require("tall grass" in joined, f"Oak's warning: {joined[:120]!r}")
    # The loop pages whatever comes after the warp too — the lab's own entry
    # scene (M718): Oak walks in, the player follows to the ball row and the
    # rival's three boxes run before control comes back.
    require("fed up with waiting" in joined, f"lab entry scene: {joined[-200:]!r}")
    g.settle_scene()
    require(g.pos() == ("PalletTown_ProfessorOaksLab", 6, 4),
            f"not on the lab's ball row: {g.pos()}")
    # CHARMANDER ball on the lab table
    g.nav_to(10, 5)
    # The leave-the-lab trigger can still be running if the walk clipped row 8
    # (`EventScript_LeaveStarterSceneTrigger`): Oak's box holds the buttons, so
    # page it out the way a player would before the ball.
    if g.st().get("mode") == "dialog":
        g.interact()
        g.wait("control_ready", 300)
    g.face("up")
    g.d.press("a")
    g.step(6)
    # The ball's `showmonpic` + MSGBOX_YESNO (scripts.inc:1085-1093): the
    # question pages out, then YES is the cursor's default answer.
    texts = []
    for _ in range(60):
        s = g.st()
        if s.get("dchoice_live"):
            texts = list(s.get("dtext") or [])
            break
        if s.get("dtext"):
            texts = list(s["dtext"])
        g.tap("a")
    require(g.st().get("dchoice_live"), "starter confirm never asked")
    g.tap("a")                       # YES to "you're claiming CHARMANDER?"
    require("CHARMANDER is your choice" in " ".join(texts),
            f"starter confirm: {texts!r}")
    # `Text_GiveNicknameToThisMon` follows the gift: a real player says NO
    # (the naming keyboard would take the run somewhere else).
    for _ in range(60):
        s = g.st()
        if s.get("dchoice_live"):
            break
        g.tap("a")
    require(g.st().get("dchoice_live"), "the nickname question never asked")
    g.tap("b")                       # NO -> the rival picks his own
    # `…_RivalPicksStarter`: the rival walks to the ball that beats ours, takes
    # it and leaves the map var at 3; the scene ends on its own.
    page_scene(g)
    party = g.st()["party"]
    require(len(party) == 1 and party[0]["sp"] == "CHARMANDER" and party[0]["lv"] == 5,
            f"starter party: {party}")
    # The rival challenges from the map's own south row: stepping onto (6,8)
    # with the var at 3 runs `…_RivalBattleTriggerMid` → `RivalBattle` →
    # `trainerbattle_earlyrival` (data/maps/PalletTown_ProfessorOaksLab/map.json).
    # Row 7 is safe on the way in — the trigger row is 8, and only x=5..7.
    g.nav_to(6, 7)
    # The press walks: a direction the player does not face is spent on the
    # turn beat (M994) — face it first, then the press is the step.
    g.face("down")
    g.d.press("down")
    g.step(20)
    for _ in range(80):
        if g.in_battle_chain():
            break
        if g.st()["mode"] == "dialog":
            g.interact()
        else:
            g.step(4)
    g.battle_loop()
    page_scene(g)   # `…_EndRivalBattle` heals, speaks and walks the rival out
    st = g.st()
    require("beat_rival_in_oaks_lab" in st["flags"], f"rival flag missing: {st['flags']}")
    ev("m02", st)


def mom_heal(g):
    """Back home, Mom heals the party (the post-rival line)."""
    enter_warp(g, (6, 7), "up", expect_map="PalletTown_PlayersHouse_1F")
    g.nav_to(6, 8)
    mom = next((n for n in g.d.npcs() if "Mom" in n["script"]), None)
    require(mom is not None, "Mom not found in the house")
    dx, dy = (mom["x"] - g.st()["x"], mom["y"] - g.st()["y"])
    direction = {(0, -1): "up", (0, 1): "down", (-1, 0): "left", (1, 0): "right"}.get(
        (dx and (1 if dx > 0 else -1) or 0, dy and (1 if dy > 0 else -1) or 0))
    if (abs(dx), abs(dy)) != (1, 0) and (abs(dx), abs(dy)) != (0, 1):
        g.nav_to(mom["x"], mom["y"] + 1)
        direction = "up"
    g.face(direction)
    g.d.press("a")
    # Let the press land *and* the scene start: a state poll taken before the
    # next frame shows neither (`script`/`mode` still read the field), and
    # `page_scene` would return at once — leaving the queued A press to open
    # the box under the next walk (that is how m03 first stalled at (8,5)).
    wait_for(g, lambda st: st["mode"] == "dialog" or st.get("script"), frames=120,
             what="Mom's scene to start")
    # Her scene is the script's own now (M754): the `goto_if_set
    # FLAG_BEAT_RIVAL_IN_OAKS_LAB` row, `…_MomHeal`'s two boxes with
    # `EventScript_OutOfCenterPartyHeal` between them, and a
    # `applymovement …FaceOriginalDirection` before `release`. The `lock` holds
    # the field until that release, so page the whole run out instead of
    # walking away once the heal has landed.
    page_scene(g)
    require(g.st()["party"][0]["hp"] == g.st()["party"][0]["max"], "Mom heal failed")


def press_through(g, direction, presses=6):
    """Tap `direction` until the map changes, fighting any wild encounter that
    interrupts the crossing (Route 1's grass sits right on the edge)."""
    for _ in range(presses):
        g.d.press(direction)
        g.step(18)
        if g.in_battle_chain():
            g.battle_loop(max_iters=5000)
        if g.st()["map"] != "Route1":
            return
    g.battle_loop(max_iters=5000)


def cross_route1(g, direction="north", max_attempts=4):
    """Pallet <-> ViridianCity over Route 1. Grass canyons force wild
    battles; a whiteout costs an attempt (it re-heals the party and
    respawns at home, so each retry replans from there)."""
    leaving, target = ("PalletTown", "ViridianCity") if direction == "north" \
        else ("ViridianCity", "PalletTown")
    for attempt in range(1, max_attempts + 1):
        try:
            # whiteout retries respawn in the house: walk out first
            for _ in range(20):
                m = g.st()["map"]
                if m == target:
                    return  # a whiteout respawn already delivered us home
                if m == leaving:
                    break
                if m == "PalletTown_PlayersHouse_1F":
                    g.nav_to(4, 7)
                    # The press walks: a direction the player does not face is spent on the
                    # turn beat (M994) — face it first, then the press is the step.
                    g.face("down")
                    g.d.press("down")
                    g.step(20)
                    g.wait("control_ready", 600)
                else:
                    raise AssertionError(f"cross started from {g.pos()}")
            if direction == "north":
                # The press walks: a direction the player does not face is spent on the
                # turn beat (M994) — face it first, then the press is the step.
                g.face("down")
                g.d.press("down")
                g.step(18)
                g.nav_to(12, 9)
                # Once the starter is picked, `FLAG_PALLET_LADY_NOT_BLOCKING_SIGN`
                # puts the sign lady on the route entrance's left column
                # (`MoveSignLadyToRouteEntrance` → `setobjectxyperm …, 12, 2`,
                # PalletTown/scripts.inc:31-35) and her own tutorial tile (13,2)
                # is the way past her — the connection north is two tiles wide.
                try:
                    g.nav_to(12, 2)
                except AssertionError:
                    g.nav_to(13, 2)
                for _ in range(8):
                    # The sign lady's own tile (13,2) is on the way: her scene
                    # holds the field while it runs, so the boxes are paged
                    # before the next press.
                    if clear_prompts(g):
                        continue
                    g.d.press("up")
                    g.step(18)
                    if g.in_battle_chain():
                        g.battle_loop(max_iters=5000)
                    if g.st()["map"] != "PalletTown":
                        break
                require(g.st()["map"] == "Route1", f"entry: {g.pos()}")
                g.nav_to(12, 0)
                press_through(g, "up", presses=4)
            else:
                g.nav_to(24, 36)
                for _ in range(6):
                    # The press walks: a direction the player does not face is spent on the
                    # turn beat (M994) — face it first, then the press is the step.
                    g.face("down")
                    g.d.press("down")
                    g.step(18)
                    if g.in_battle_chain():
                        g.battle_loop(max_iters=5000)
                    if g.st()["map"] != "ViridianCity":
                        break
                require(g.st()["map"] == "Route1", f"entry: {g.pos()}")
                g.nav_to(12, 38)
                press_through(g, "down")
            if g.st()["map"] == target:
                return
            raise AssertionError(f"cross ended at {g.pos()}")
        except AssertionError:
            cur = g.st()
            if cur["map"] not in ("PalletTown_PlayersHouse_1F",) or attempt == max_attempts:
                raise
            print(f"  [cross] whiteout {attempt}/{max_attempts} — retrying",
                  flush=True)
    raise AssertionError("Route 1 crossing failed after retries")


def m03_to_viridian(g, ev):
    # out of the lab first, then Mom's heal (the authentic post-rival beat)
    g.nav_to(6, 11)
    enter_warp(g, (6, 12), "down", expect_map="PalletTown")
    # The press walks: a direction the player does not face is spent on the
    # turn beat (M994) — face it first, then the press is the step.
    g.face("down")
    g.d.press("down")
    g.step(18)
    g.nav_to(6, 8)
    mom_heal(g)
    enter_warp(g, (4, 8), "down", expect_map="PalletTown")
    cross_route1(g)
    st = g.st()
    require(st["map"] == "ViridianCity", f"arrival failed: {g.pos()}")
    ev("m03", st)


def m04_parcel(g, ev):
    """Viridian Mart: the map's own `ON_FRAME` table runs the parcel scene
    (`ViridianCity_Mart_OnFrame` → `…_EventScript_ParcelScene`, M717) — the
    clerk calls the player over, walks them to the counter and hands over
    OAK'S PARCEL, so the boxes are paged with idle frames in between (the
    scene's two `applymovement` beats)."""
    enter_warp(g, (36, 19), "up", expect_map="ViridianCity_Mart")
    for _ in range(400):
        st = g.st()
        if any(b.startswith("OAKS_PARCEL") for b in st["bag"]):
            break
        if st["mode"] == "dialog":
            g.interact()
        else:
            g.step(4)
    st = g.st()
    bag = st["bag"]
    require(any(b.startswith("OAKS_PARCEL") for b in bag), f"no parcel: {bag}")
    ev("m04", st)


def page_scene(g, budget=400):
    """Tap A through a scripted scene to its own `release`, collecting every
    box's text — the ROM's cutscenes are chains of `msgbox` + movement, so a
    milestone that only pages one box leaves the next one standing in a box
    it did not expect (`ReceiveDexScene` alone is a dozen).

    A scene held with **no box up** (`lock`/`lockall` and nothing shown) gets
    its A taps too (M1064): a `waitbuttonpress` there is the ROM's own "press
    to go on", and the port spends the press that closed the box on the box
    (`tick_script_run`), so a scene that ends on one — Route 23's badge-guard
    recognitions are exactly that shape — would otherwise hold the field
    forever.  The press cannot start anything else: the field controls are
    locked while a script holds them."""
    texts = []
    for _ in range(budget):
        st = g.st()
        if st["mode"] == "dialog":
            for t in st.get("dtext") or []:
                if t not in texts:
                    texts.append(t)
            g.tap("a")
        elif st["mode"] == "menu":
            # A level-up "learn this move?" prompt (or the field menu) stands
            # between the boxes: a player backs out with B and reads on.
            g.d.press("b")
            g.step(6)
        elif st.get("script") or st.get("locked"):
            if st["mode"] == "overworld" and st.get("locked") \
                    and not st.get("moving"):
                g.tap("a")      # the scene's own waitbuttonpress
            else:
                g.step(4)       # movement / delay beats between the boxes
        else:
            break
    else:
        raise AssertionError("the scene never gave the field back")
    return " ".join(" ".join(texts).split())


def m05_dex(g, ev):
    """Back to the lab: hand the parcel to Oak and page through the ROM's
    `PalletTown_ProfessorOaksLab_EventScript_ReceiveDexScene` end to end —
    "something for me", the parcel fanfare, the ball he ordered, the rival
    bursting in, the dex handed over with five balls, and the rival's exit
    (data/maps/PalletTown_ProfessorOaksLab/scripts.inc:150-230)."""
    enter_warp(g, (4, 7), "down", expect_map="ViridianCity")
    # Viridian -> Route 1 -> Pallet, with the same whiteout retries
    cross_route1(g, direction="south")
    # The press walks: a direction the player does not face is spent on the
    # turn beat (M994) — face it first, then the press is the step.
    g.face("down")
    g.d.press("down")   # step off the house door tile
    g.step(18)
    enter_warp(g, (16, 13), "up", expect_map="PalletTown_ProfessorOaksLab")
    g.nav_to(6, 4)
    g.face("up")
    g.d.press("a")
    g.step(6)
    text = page_scene(g)
    require("POKéDEX" in text, f"dex handout text: {text[:120]!r}")
    require("OAK'S PARCEL" in text, f"parcel not handed over in the scene: {text[:160]!r}")
    st = g.st()
    require("got_pokedex" in st["flags"], "got_pokedex flag missing")
    require(any(b.startswith("POKE_BALLx5") for b in st["bag"]),
            f"five balls missing: {st['bag']}")
    require(not any(b.startswith("OAKS_PARCEL") for b in st["bag"]),
            "parcel not handed over")
    ev("m05", st)


# ── M588: the road to Pewter (m06-m08) ──────────────────────────────
#
# The opening chain used to stop at the Pokédex. These three milestones walk
# it on: Route 2 and the forest, BROCK's gym, and (as a bonus) Route 3 with
# Mt Moon through to the Cerulean side. The route is the map data's own —
# every step is the same closed-loop BFS walk `nav_to` does, so a maze
# (Viridian Forest) needs no hand-written path, and a whiteout replans from
# wherever the game dropped the player.

def walk_to_map(g, direction, target, presses=12, item=None):
    """Tap `direction` until the map is `target`: the map *connection* edge
    (Viridian's north gate, Route 2's north edge, Pewter's east road) is
    walked over, not warped through. Battles on the way are fought (`item` is
    the potion `battle_loop` spends) and a scene's own boxes (Pewter's
    running-shoes aide) are paged out.

    A faint mid-hop is raised as `Whiteout`, the same rule `nav_to` applies:
    the game warps the player to the last heal point, which is a different map
    and cannot be walked out of, so the caller's ladder has to re-plan from
    there (M1010 — this walk used to press on inside the Poké Center and die
    on the `require` below; the `item=item` here was also a free variable, so
    the first battle on such a walk died with a NameError)."""
    mark = g.whiteouts
    for _ in range(presses):
        st = g.st()
        if st["map"] == target:
            return st
        if g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if g.in_battle_chain():
            g.battle_loop(max_iters=6000, item=item)
            continue
        if clear_prompts(g):
            continue
        g.d.press(direction)
        g.step(18)
    require(g.st()["map"] == target,
            f"walking {direction} never reached {target}: {g.pos()}")


def map_id(map_name):
    """The ROM's `MAP_*` id for a map asset name (`PewterCity_PokemonCenter_1F`
    -> `MAP_PEWTER_CITY_POKEMON_CENTER_1F`) — what the debug state's `lastheal`
    carries."""
    import re
    words = []
    for part in map_name.split("_"):
        words.append(re.sub(r"(?<=[a-z])(?=[A-Z])", "_", part))
    return "MAP_" + "_".join(words).upper()


def nurse_heal(g, center_map, stand=(7, 4), nurse_dir="up"):
    """The nurse's own heal chain (M575: greeting -> YES/NO `multichoice` ->
    `HealPlayerParty`) with the player already inside the Center. The heal also
    re-arms the whiteout point (`setrespawn`, M587), which is what makes the
    retry ladders land back here instead of Pallet Town."""
    require(g.st()["map"] == center_map,
            f"not inside {center_map}: {g.pos()}")
    try:
        g.nav_to(*stand)
    except Whiteout as e:
        # The walk to the counter can be cut short by a faint (the field-poison
        # chain finishing on the way): the wake-up stands the player on the
        # counter tile already, which is where this walk was headed.
        print(f"  [heal] {e}", flush=True)
    g.face(nurse_dir)
    g.d.press("a")
    g.step(8)
    # The chain is greeting (a YES/NO multichoice) -> "I'll take your
    # POKéMON" -> the heal -> the greeting again. `interact` stops at the
    # first control return and would leave the YES/NO unanswered, so tap
    # until the HP bars are full.
    healed = all(m["hp"] == m["max"] for m in g.st()["party"])
    for _ in range(60):
        st = g.st()
        if all(m["hp"] == m["max"] for m in st["party"]):
            healed = True
            break
        if st["mode"] == "dialog" or st.get("mchoice"):
            # the greeting box, then the YES/NO `multichoice` under it
            g.tap("a")
        else:
            g.step(6)
    require(healed, f"the nurse did not heal: {g.st()['party']}")
    # The heal lands *mid-scene* (`special HealPlayerParty` inside
    # `EventScript_PkmnCenterNurse_TakeAndHealPkmn`), so the HP check above
    # breaks while the nurse's own run still has the bow, the goodbye box and
    # its `release` to go. Walking off here is what froze `m07` at (7,4): the
    # run holds `lock` with no box up, every press is dropped, and the next
    # `nav_to` burns its replans. Page the boxes (the re-offered greeting takes
    # a NO) and wait the run out.
    for _ in range(400):
        st = g.st()
        if st["mode"] == "dialog" or st.get("mchoice"):
            g.d.press("down")
            g.step(4)
            g.tap("a")
            g.step(6)
            continue
        if st.get("script") or st.get("locked"):
            g.step(4)
            continue
        break
    require(g.st()["mode"] == "overworld", "the nurse's goodbye did not close")
    st = g.st()
    require(st.get("lastheal") == map_id(center_map),
            f"heal point is {st.get('lastheal')}, expected {map_id(center_map)}")


def heal_at_center(g, warp_tile, direction, center_map, stand=(7, 4), nurse_dir="up"):
    """Walk into a Poké Center and take the nurse's heal (see `nurse_heal`).

    A faint on the way in (a poisoned mon falling on the road) is the errand's
    own destination, not a failure: the wake-up leaves the player *in* a Centre
    with the party already healed. `nurse_heal`'s own `require` still has to
    find the right one, so a wake-up at some other Centre fails loudly."""
    try:
        enter_warp(g, warp_tile, direction, expect_map=center_map)
    except Whiteout as e:
        print(f"  [heal] {e}", flush=True)
    nurse_heal(g, center_map, stand, nurse_dir)


def fight(g, move=None, max_iters=900, item=None, floor=0.45, moves=None):
    """Play a battle out by mashing A, but when `move` is named walk the move
    cursor onto it every turn — a player picks their answer to the foe's type
    (`battle_loop`'s first-move default would keep SCRATCHing a Rock type).
    `moves` is a *script* of picks (one per turn, the last one repeating).
    With `item` the turn goes to the bag instead whenever the active mon is
    under `floor` of its bar and the item is still in the bag.
    Post-battle text boxes are paged out the same way."""
    turn = 0
    # The faint mark `nav_to` keeps: a party that faints *inside* the battle
    # (not on the walk) still has to hand the caller a Whiteout — the wake-up
    # warp lands the player at a Center, and a caller that read that as "the
    # battle is over" walked on from a Centre's floor (m16's gym met ERIKA at
    # 8/108 HP and then lost the ladder's own signal).
    mark = g.whiteouts
    retry = 0
    for _ in range(max_iters):
        st = g.st()
        if g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        mode = st["mode"]
        if mode in ("battle", "dbattle"):
            b = st.get("battle") or {}
            if b.get("phase") == "nickname_ask":
                # `trygivecaughtmonnick` (M817): the runner keeps the species
                # name — row 0 is YES, so step down to NO and take it.
                g.d.press("down")
                g.step(4)
                g.d.press("a")
                g.step(4)
                continue
            msg = b.get("msg", "")
            if b.get("phase") != "moves":
                retry = 0
            if (item is not None and b.get("phase") == "menu"
                    and b.get("hp", 0) > 0
                    and b["hp"] * 100 < b.get("max", 1) * 100 * floor
                    and g.bag_count(item) > 0):
                g.use_item_in_battle(item)
                continue
            pick = move
            if moves is not None:
                pick = moves[min(turn, len(moves) - 1)]
                if b.get("phase") == "menu":
                    turn += 1
            idx = None
            if pick is not None and b.get("phase") == "moves":
                idx = next((i for i, m in enumerate(st["party"][0]["moves"])
                            if m == pick), None)
            # The pick is searched in the *party row's* move names, but the
            # battle's active mon can be a different one after a switch-in
            # (M702): the count is read **fresh**, and a slot the battle does
            # not have falls back to mashing A (the port answers with its own
            # first slot).
            fresh = g.battle_state()
            moves_n = max(1, int(fresh.get("move_count") or len(st["party"][0]["moves"])))
            if idx is None or idx >= moves_n:
                g.tap("a")
            else:
                # The move cursor is the ROM's two-bit grid (bit 0 the column,
                # bit 1 the row, `PlayerHandleChooseMove`) with no wrapping and
                # a count check on DOWN/RIGHT, so the walk is the shared bit
                # walker — it reads the cursor out of the battle state instead
                # of assuming where it is.
                g.battle_move_to((idx + retry) % moves_n, moves_n)
                g.d.press("a")
                g.step(10)
            if "PP left" in msg:
                # the picked move is dry: the refusal stays up until another
                # slot is taken, so the next pass walks to the slot after it
                retry += 1
        elif mode in ("encounter", "sight", "trainer_intro"):
            g.wait("battle", 600)
        elif mode == "evolution":
            # The level-up evolution the win owes (M822): A takes the confirm
            # and the field comes back after the scene.
            g.tap("a")
        elif mode == "dialog":
            g.tap("a")
        else:
            g.wait("control_ready", 600, must=False)
            st = g.st()
            require(st["mode"] != "battle", "battle mode held after control")
            return st
    raise AssertionError(
        f"battle did not finish: {json.dumps(g.st().get('battle'))}")


def clear_prompts(g):
    """Back out of a field menu (the level-up "learn this move?" prompt), a
    naming screen (the caught mon's own, M817), a dialogue and the evolution
    cutscene a level-up win owes (M822) — the screens that stop a walk without
    being a battle. Returns True when it did something."""
    st = g.st()
    if st["mode"] == "menu":
        g.d.press("b")
        g.step(6)
        return True
    if st["mode"] == "name":
        g.d.press("b")
        g.step(8)
        return True
    if st["mode"] == "dialog":
        g.interact()
        return True
    if st["mode"] == "evolution":
        # A takes the closing page (M864: the scene plays the ROM's own chain
        # now, ~1600 frames all told); B would stop a level-up one, leaving
        # the old form.
        g.clear_evolution()
        return True
    if st["mode"] == "warp":
        g.step(10)              # a door/stairs animation owns the frames
        return True
    return False


def leave_center(g):
    """The Poké Center door: the tiles in front of the warp sit at y=7, the
    warp itself at y=8 (every Center shares the layout). A whiteout can drop
    us here with the nurse's heal line still up, and those presses go to the
    box — so clear it and retry until the map actually changes.

    Already out (the whiteout's own warp finished between the caller's map
    read and this call, M901): the coordinates below only mean anything inside
    a Centre, so say so and let the caller carry on."""
    if not g.st()["map"].endswith("_PokemonCenter_1F"):
        return
    for _ in range(4):
        clear_prompts(g)
        # A scene can hold the field with no box up (the nurse's bow, a heal
        # line's tail): wait it out — `nav_to` would idle too, but it spends
        # its own budget doing that and then marks the neighbours as refusals.
        for _ in range(200):
            st = g.st()
            if not (st.get("script") or st.get("locked")):
                break
            clear_prompts(g)
            g.step(4)
        g.nav_to(7, 7)
        # The press walks: a direction the player does not face is spent on the
        # turn beat (M994) — face it first, then the press is the step.
        g.face("down")
        g.d.press("down")
        g.step(20)
        g.wait("control_ready", 600, must=False)
        if not g.st()["map"].endswith("_PokemonCenter_1F"):
            return
    raise AssertionError(f"still inside the Center: {g.pos()}")


def wait_for(g, predicate, frames=4000, chunk=20, what="condition"):
    """Run the game until `predicate(state)` holds. A hand-written cutscene
    moves the player and its actors while the debug `mode` still reads
    "overworld" (the Pewter gym guide's walk), so `wait_until control_ready`
    cannot be used to wait one out — poll the *effect* instead."""
    elapsed = 0
    while elapsed < frames:
        st = g.st()
        if predicate(st):
            return st
        if clear_prompts(g):
            pass
        else:
            g.step(chunk)
        elapsed += chunk
    raise AssertionError(f"{what} not met in {frames} frames at {g.pos()}")


def to_route2_south(g, tries=10):
    """Put the player on Route 2's south half from wherever a whiteout, a
    heal or a door left them: the house, Pallet, Route 1, Viridian or its
    Poké Center. This one replan is what makes every retry ladder below
    self-correcting."""
    for _ in range(tries):
        m = g.st()["map"]
        if m == "Route2" and g.st()["y"] > 50:
            return g.st()
        if m == "ViridianCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "ViridianCity":
            g.nav_to(21, 3)
            walk_to_map(g, "up", "Route2")
        elif m == "PalletTown_PlayersHouse_1F":
            g.nav_to(4, 7)
            # The press walks: a direction the player does not face is spent on the
            # turn beat (M994) — face it first, then the press is the step.
            g.face("down")
            g.d.press("down")
            g.step(20)
            g.wait("control_ready", 600)
        elif m in ("PalletTown", "Route1"):
            cross_route1(g)                    # Pallet -> Viridian
        else:
            raise AssertionError(f"cannot replan from {g.pos()}")
    raise AssertionError(f"replan to Route 2 failed at {g.pos()}")


def cross_forest(g, max_attempts=5):
    """Route 2 and Viridian Forest: Viridian City's north gate -> Pewter City.
    A whiteout costs an attempt and drops the player at the last heal point
    (Viridian's Poké Center), so every attempt starts with `to_route2_south`
    — the `cross_route1` ladder, one map longer."""
    for attempt in range(1, max_attempts + 1):
        try:
            to_route2_south(g)
            # the south entrance building, then the maze itself
            enter_warp(g, (5, 51), "up",
                       expect_map="Route2_ViridianForest_SouthEntrance")
            enter_warp(g, (7, 1), "up", expect_map="ViridianForest")
            # the maze: the north door on the live walkability grid. The path
            # is ~150 tiles of zigzag, and every segment replan plus every
            # wild battle spends one `tries` — the budget has to cover the
            # maze, not a street.
            g.nav_to(5, 10, tries=200)
            enter_warp(g, (5, 9), "up",
                       expect_map="Route2_ViridianForest_NorthEntrance")
            enter_warp(g, (7, 1), "up", expect_map="Route2")
            # Route 2's north half, then Pewter over the north edge
            g.nav_to(9, 3)
            walk_to_map(g, "up", "PewterCity")
            return
        except AssertionError as e:
            if attempt == max_attempts:
                raise
            st = g.st()
            if st["mode"] == "battle":
                continue
            print(f"  [forest] attempt {attempt}/{max_attempts} ended at "
                  f"{g.pos()} ({e}) — replanning", flush=True)
    raise AssertionError("forest crossing failed after retries")


def to_route2_north(g, tries=10):
    """The other half of the replan: Route 2 above the forest, where the
    Pewter-side grass is (a whiteout at Pewter's Poké Center lands here on
    the way back out of town)."""
    for _ in range(tries):
        m = g.st()["map"]
        if m == "Route2" and g.st()["y"] < 50:
            return g.st()
        if m == "PewterCity_PokemonCenter_1F":
            leave_center(g)
        if g.st()["map"] == "PewterCity":
            g.nav_to(21, 33)
            walk_to_map(g, "down", "Route2")
        elif m == "Route2":
            g.nav_to(9, 3)                 # the north half's own corridor
        else:
            raise AssertionError(f"cannot replan to Route 2 north from {g.pos()}")
    raise AssertionError(f"replan to Route 2 north failed at {g.pos()}")


def to_pewter(g, tries=8):
    """Get back into Pewter City from Route 2's north half or the Center."""
    for _ in range(tries):
        m = g.st()["map"]
        if m == "PewterCity":
            return g.st()
        if m == "PewterCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "Route2":
            g.nav_to(9, 3)
            walk_to_map(g, "up", "PewterCity")
        else:
            raise AssertionError(f"cannot reach Pewter from {g.pos()}")
    raise AssertionError(f"replan to Pewter failed at {g.pos()}")


def grind_lead(g, target, patch, map_name, recover, heal=None, max_battles=90,
               item=None, avoid_grass=True):
    """Walk `patch`'s grass until the lead reaches `target` (or the battle
    budget runs out). `recover` puts the player back on `map_name` after a
    whiteout, `heal` (optional) refills the lead when it drops under half.
    `item` is the potion the battles themselves spend (`battle_loop`'s own
    habit); `avoid_grass=False` walks *through* the patch (needed when the
    target tile is grass).

    Both callbacks are *walkers* and can faint on the way (M1010: with the
    trainers fighting back, the walk to Pewter's Center is a battle of its
    own). A faint inside one raises `Whiteout` — the same signal the hops
    below raise — and the loop simply re-reads the map: the callbacks plan
    from wherever the player is, so the retry picks up at the Center the
    whiteout landed on. The old shape let that exception out of the ladder and
    failed the whole leg."""
    battles = 0
    lap = 0

    def replan(step):
        try:
            step()
        except Whiteout as e:
            print(f"  [grind] {e} — re-planning the walk", flush=True)

    while g.st()["party"][0]["lv"] < target and battles < max_battles:
        if g.st()["map"] != map_name:
            replan(lambda: recover(g))
            continue
        st = g.st()
        lead = st["party"][0]
        hurt = any(m["hp"] * 2 <= m["max"] for m in st["party"])
        if heal is not None and (lead["hp"] * 3 <= lead["max"] * 2 or hurt):
            # top up at two thirds: a wild battle can take half a bar, and the
            # walk back to a Center is longer than the heal is expensive
            replan(heal)
            continue
        # alternate on every *walk* — keying the target on the battle count
        # stalls when a lap ends without one (the walk would be a no-op).
        if clear_prompts(g):
            continue
        target_tile = patch[lap % 2]
        lap += 1
        before = g.battles
        try:
            g.nav_to(*target_tile, tries=30, avoid_grass=avoid_grass)
        except AssertionError:
            # a whiteout mid-walk: the party fainted in the grass and the
            # game dropped us at the heal point, so run `recover` and carry on
            replan(lambda: recover(g))
            continue
        if g.in_battle_chain():
            # A wild battle against the very mon being trained (ODDISH vs
            # ODDISH: POISON POWDER cannot poison a Poison type and ABSORB
            # heals as fast as it damages) can run a long time; a turn is now
            # both strikes' own chains (M867), so the budget is frames, not
            # message beats.
            g.battle_loop(max_iters=6000)
        if g.battles > before:
            battles += 1
    return battles


def m06_forest(g, ev):
    """The road to Pewter. Viridian's Poké Center first — its `OnTransition`
    `setrespawn` (M587) is what a whiteout lands on, so the retry ladder
    starts at the route, not at home. Then Route 2's own grass for a few
    levels (the forest's five Bug Catchers and its wilds are what a player
    meets at L8, and the ladder is much shorter with a level or two), then
    the maze."""
    g.nav_to(6, 11)
    enter_warp(g, (6, 12), "down", expect_map="PalletTown")
    # The press walks: a direction the player does not face is spent on the
    # turn beat (M994) — face it first, then the press is the step.
    g.face("down")
    g.d.press("down")
    g.step(18)
    cross_route1(g)                      # Pallet -> Viridian (m03's crossing)
    heal_at_center(g, (26, 26), "up", "ViridianCity_PokemonCenter_1F",
                   stand=(7, 4))
    leave_center(g)
    to_route2_south(g)
    battles = grind_lead(g, target=10, patch=((6, 58), (11, 58)),
                         map_name="Route2", recover=to_route2_south)
    lead = g.st()["party"][0]
    require(lead["lv"] >= 10,
            f"Route 2 grass ended at {lead['sp']} L{lead['lv']} "
            f"after {battles} battles")
    cross_forest(g)
    st = g.st()
    require(st["map"] == "PewterCity", f"Pewter arrival failed: {g.pos()}")
    require("FLAG_WORLD_MAP_PEWTER_CITY" in st["flags"],
            "Pewter's OnTransition did not mark the region map")
    # The gym guide's own trigger row (PewterCity/scripts.inc:256-282): his
    # scene walks the player to the gym door and then he leaves. The tile is
    # often the walk's last step, so his box is still up when `nav_to`
    # returns — page it out (the wait below only idles).
    g.nav_to(42, 22, tries=30)
    page_scene(g)

    def guide_gone(_st):
        return not any(n["script"] == "PewterCity_EventScript_GymGuide"
                       for n in g.d.npcs())
    wait_for(g, guide_gone, frames=6000, what="the gym guide's scene")
    st = g.st()
    require(st["map"] == "PewterCity", f"the guide's walk left town: {g.pos()}")
    # His row marks no flag of its own (M784): it ends with
    # `clearflag FLAG_HIDE_PEWTER_CITY_GYM_GUIDE` — so he is back at his spot on
    # the next map load — and the lane's `VAR_MAP_SCENE_PEWTER_CITY` is moved by
    # BROCK's defeat script (`PewterCity_Gym/scripts.inc:12-21`), not by him.
    require("FLAG_HIDE_PEWTER_CITY_GYM_GUIDE" not in st["flags"],
            "the guide's row should clear his object flag")

    ev("m06", st)


def m07_boulder(g, ev, resume=None):
    """Pewter Gym. Route: the Center's heal, the Route 2 grass north of the
    forest until CHARMELEON (METAL CLAW at 13, evolution at 16 — the game's
    own answer to BROCK's Rock types), then the gym's middle aisle straight
    up to BROCK. The gym's own trainer (CAMPER LIAM) is walked *around*: his
    sight line watches the west aisle only, and skipping him is the safe
    route into the leader with a full HP bar (notes say the same).

    `resume="m07a_grind"` (M1025) is a segment booting at that sub-boundary's
    own archive: the Route 2 walk and its heal are already in the save, so the
    first pass goes straight into the gym (`_boulder_attempt`'s `grind`)."""
    def poke_center():
        """Pewter's Center from the grass patch, and back to it: the heal the
        grind takes whenever the lead drops under half."""
        to_pewter(g)
        heal_at_center(g, (17, 25), "up", "PewterCity_PokemonCenter_1F",
                       stand=(7, 4))
        leave_center(g)
        to_route2_north(g)

    heal_at_center(g, (17, 25), "up", "PewterCity_PokemonCenter_1F",
                   stand=(7, 4))
    leave_center(g)
    # a lost leader fight is a whiteout (experience kept, party healed at the
    # Pewter Center), so the ladder is "grind two more levels and try again".
    target = 16
    grind_first = resume is None
    for attempt in range(1, 4):
        try:
            # a retry after a whiteout always grinds its two extra levels, even
            # in a segment that booted at the archive: the ladder is the leg's
            _boulder_attempt(g, target, poke_center,
                             grind=grind_first or attempt > 1)
        except Whiteout as e:
            # The ladder the comment above claims: `grind_lead` catches its own
            # faints, but `fight` itself (BROCK landing the last hit), the walk
            # back to the Center and the `heal_at_center` on the way each raise
            # `Whiteout` at the leg's own level — M1024's segment dice put one
            # straight out of the gym fight and the leg died on it, because the
            # body had no case for it.
            if attempt == 3:
                raise
            print(f"  [gym] attempt {attempt}/3: {e} — two more levels and "
                  f"back in", flush=True)
            target += 2
            continue
        if "LEADER_BROCK" in g.cmd(cmd="get_flags")["defeated_trainers"]:
            break
        print(f"  [gym] BROCK stood firm on attempt {attempt} — two more "
              f"levels and back in", flush=True)
        target += 2
    st = g.st()
    flags = g.cmd(cmd="get_flags")["defeated_trainers"]
    require("LEADER_BROCK" in flags, f"BROCK not defeated: {flags[-3:]}")
    require("FLAG_BADGE01_GET" in st["flags"], "the Boulder Badge flag is missing")
    require("FLAG_DEFEATED_BROCK" in st["flags"], "FLAG_DEFEATED_BROCK missing")
    require(any(b.startswith("TM39") for b in st["bag"]),
            f"BROCK's TM39 did not arrive: {st['bag']}")
    lead = st["party"][0]
    require(lead["hp"] > 0, "the lead fainted on the way to the badge")
    require(lead["lv"] >= 16, f"the lead lost levels: {lead}")
    ev("m07", st)


def _boulder_attempt(g, target, heal, grind=True):
    """One pass of m07's ladder: grind the Route 2 grass to `target`, top up at
    Pewter's Center and put the lead in front of BROCK.  Raises `Whiteout` when
    the party faints anywhere in it — the caller's ladder owns that, not this
    body.

    `grind=False` is the segment that booted at `m07a_grind`'s own archive: the
    grass walk and its Center heal are that save's state, so the pass is the
    gym alone (the level the archive carries is the pass's target)."""
    if not grind:
        st = g.st()
        lead = st["party"][0]
        require(lead["lv"] >= target and "METAL_CLAW" in lead["moves"],
                f"the m07a_grind archive does not carry the ground lead "
                f"(wanted L{target} + METAL_CLAW): {lead}")
        print(f"  [gym] m07a_grind: {lead['sp']} L{lead['lv']} at {st['map']} "
              f"— straight to BROCK", flush=True)
    else:
        to_route2_north(g)
        battles = grind_lead(
            g, target=target, patch=((3, 3), (7, 7)), map_name="Route2",
            recover=to_route2_north, heal=heal)
        lead = g.st()["party"][0]
        require(lead["lv"] >= target,
                f"grind ended at {lead['sp']} L{lead['lv']} after {battles} "
                f"battles (wanted L{target})")
        require("METAL_CLAW" in lead["moves"],
                f"no METAL CLAW: {lead['moves']}")
        # top up, then the gym: middle aisle (x 5..7) all the way up to BROCK
        to_pewter(g)
        heal_at_center(g, (17, 25), "up", "PewterCity_PokemonCenter_1F",
                       stand=(7, 4))
        leave_center(g)
        at_boundary(g, "m07a_grind")
    enter_warp(g, (15, 16), "up", expect_map="PewterCity_Gym")
    g.nav_to(6, 6)
    g.face("up")
    g.d.press("a")
    g.step(10)
    st = g.st()
    require(st["mode"] in ("dialog", "battle", "sight", "encounter", "trainer_intro"),
            f"BROCK did not answer: {st['mode']}")
    if st["mode"] == "dialog":
        g.interact()
    st = fight(g, move="METAL_CLAW")
    require(st["mode"] == "overworld", f"gym scene left mode {st['mode']}")
    if "LEADER_BROCK" in g.cmd(cmd="get_flags")["defeated_trainers"]:
        # the win hands the frame back to `trainerbattle_single`'s own
        # continuation (`PewterCity_Gym_EventScript_DefeatedBrock`): badge,
        # map-scene variable and TM39 land there, after the battle screen.
        wait_for(g, lambda s: "FLAG_BADGE01_GET" in s["flags"], frames=3000,
                 what="the badge flag after BROCK's win")


def recover_pewter(g):
    """Back to Pewter City from wherever a whiteout dropped the player (its
    Poké Center, or Route 2's north half on the way home)."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "PewterCity":
            return g.st()
        if m == "PewterCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "Route2" and g.st()["y"] < 50:
            g.nav_to(9, 3)
            walk_to_map(g, "up", "PewterCity")
        else:
            raise AssertionError(f"cannot get back to Pewter from {g.pos()}")
    raise AssertionError(f"Pewter recovery failed at {g.pos()}")


def pewter_to_route3(g):
    """Pewter's east road onto Route 3 (the running-shoes aide's own trigger
    row hands the shoes over on the way) — the shared first hop of both the
    cave approach and the Route 3 catch."""
    for _ in range(6):
        if g.st()["map"] == "Route3":
            return g.st()
        if g.st()["map"] in ("PewterCity", "PewterCity_PokemonCenter_1F",
                             "Route2"):
            recover_pewter(g)
            if g.st()["party"][0]["hp"] * 2 <= g.st()["party"][0]["max"]:
                heal_at_center(g, (17, 25), "up",
                               "PewterCity_PokemonCenter_1F", stand=(7, 4))
                leave_center(g)
            g.nav_to(45, 21, tries=30)
            if any("RunningShoesAide" in n["script"] for n in g.d.npcs()):
                # his own trigger row hands the shoes over and he leaves
                for _ in range(4):
                    if g.st()["x"] >= 46:
                        break
                    g.d.press("right")
                    g.step(18)
                wait_for(g, lambda _st: not any("RunningShoesAide" in n["script"]
                                                for n in g.d.npcs()),
                         frames=6000, what="the running-shoes aide's scene")
            walk_to_map(g, "right", "Route3")
        else:
            raise AssertionError(f"cannot reach Route 3 from {g.pos()}")
    raise AssertionError(f"Pewter -> Route 3 failed at {g.pos()}")


def route3_to_pewter(g):
    """The other way over the same edge: Route 3's west corridor (rows 9-11)
    walks back onto Pewter's east road. The catch errand's heal stop needs it
    — `to_pewter` alone only knows Pewter's own side of the leg."""
    for _ in range(6):
        m = g.st()["map"]
        if m in ("PewterCity", "PewterCity_PokemonCenter_1F", "Route2"):
            return recover_pewter(g)
        if m == "Route3":
            g.nav_to(1, 10, tries=200)
            walk_to_map(g, "left", "PewterCity")
        else:
            raise AssertionError(f"cannot reach Pewter from {g.pos()}")
    raise AssertionError(f"Route 3 -> Pewter failed at {g.pos()}")


def to_mt_moon(g, item=None):
    """Into Mt Moon's first room from anywhere on the east leg: Pewter (or its
    Center after a whiteout), or already on Route 3 / Route 4. `item` is the
    potion `nav_to` spends when the lead drops low on the march."""
    for _ in range(6):
        m = g.st()["map"]
        if m == "MtMoon_1F":
            return g.st()
        if m in ("PewterCity", "PewterCity_PokemonCenter_1F", "Route2"):
            pewter_to_route3(g)
        if g.st()["map"] == "Route3":
            # Route 3's zigzag: out its north edge (the Route 4 connection,
            # offset 60 from Route 4's x 8) at the x 68..75 corridor
            g.nav_to(70, 2, tries=160, item=item)
            walk_to_map(g, "up", "Route4")
        if g.st()["map"] == "Route4_PokemonCenter_1F":
            leave_center(g)
        if g.st()["map"] == "Route4":
            enter_warp(g, (19, 5), "up", expect_map="MtMoon_1F")
    raise AssertionError(f"Mt Moon approach failed at {g.pos()}")


def buy_potions(g, qty=3, repels=0, balls=0, attempts=4):
    """The Pewter mart on (28,18): in through the door, up to the clerk's
    counter, `qty` potions, `repels` repels and `balls` Poké Balls over the
    counter (the leg's own trainer prizes pay for them), and back out through
    the mat. The walk rides a whiteout ladder: a loss on the way just means the
    game dropped the player at a Center and the whole errand starts over.

    The balls are what the partner catch spends (M1010): a player who walks out
    to catch a mon buys the balls for it — the errand used to leave Pewter with
    only the five OAK handed over, and the level-up fix's harder fights ate
    them."""
    for attempt in range(1, attempts + 1):
        try:
            _buy_potions(g, qty, repels, balls)
            return
        except Whiteout as e:
            if attempt == attempts:
                raise
            print(f"  [mart] attempt {attempt}/{attempts}: {e} — "
                  f"back on the road from {g.pos()}", flush=True)


def _buy_potions(g, qty, repels=0, balls=0):
    to_pewter(g)
    g.nav_to(28, 19, tries=80)   # the sidewalk under the mart's door
    g.face("up")
    g.d.press("up")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "PewterCity_Mart", f"the mart door: {g.pos()}")
    # the clerk is behind the counter at (2,4): the aisle tile below it
    g.nav_to(2, 5, tries=40)
    g.face("up")
    g.d.press("a")
    g.step(8)
    g.wait("shop_open", 600)
    if qty:
        g.shop_buy("POTION", qty)
    if repels:
        g.shop_buy("REPEL", repels)
    # The purse decides the balls (`mart_quantity_dialogue_rules`: the amount
    # dialogue's ceiling is what the money affords), so the errand buys what it
    # can rather than asking for a number the clerk would refuse.
    money = g.st()["money"]
    n = min(balls, money // item_price("POKE_BALL"))
    if n:
        g.shop_buy("POKE_BALL", n)
    for _ in range(6):
        if g.st()["mode"] == "overworld":
            break
        if g.st()["mode"] == "dialog":
            g.interact()
        else:
            g.d.press("b")
            g.step(6)
    require(g.st()["mode"] == "overworld", f"still in the shop: {g.st()['mode']}")
    require(g.bag_count("POTION") >= qty,
            f"the potions did not reach the bag: {g.st()['bag']}")
    require(g.bag_count("REPEL") >= repels,
            f"the repels did not reach the bag: {g.st()['bag']}")
    require(g.bag_count("POKE_BALL") >= min(balls, money // item_price("POKE_BALL")),
            f"the balls did not reach the bag: {g.st()['bag']}")
    g.nav_to(4, 6, tries=40)
    g.face("down")
    g.d.press("down")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "PewterCity", f"the mart exit: {g.pos()}")


def catch_partner(g, patch=((34, 12), (44, 12)), tries=40, balls=4, heal=None,
                  species=None, map_name="Route3", route_back=None,
                  run_from_others=False, restock=None):
    """Walk `patch`'s grass until something jumps out — then a ball instead of
    a fight (the spare body the cave leg wants, or the named `species`). With
    `species` set and `run_from_others`, anything else is Run from (the party
    has one seat for the mon being looked for). Trainer sights on the way are
    fought out as usual. `heal` (a callback that walks the player to a Center
    and back) is spent when the lead drops under two thirds and after a
    whiteout, the same budget `grind_lead` runs on. `restock` (a callback that
    walks to the mart and back) is spent when the Poké Balls run out — a player
    out of balls goes and buys more instead of staring at an empty pocket.
    Returns the party row."""
    caught0 = g.st()["dex"][1]
    lap = 0
    for _ in range(tries):
        try:
            st = g.st()
            have = next((m for m in st["party"]
                         if (m["sp"] == species if species
                             else m is not st["party"][0])), None)
            if have is not None:
                return have
            if st["mode"] == "dialog":
                g.interact()
                continue
            if clear_prompts(g):
                continue
            if g.in_battle_chain(st):
                b = g.battle_state()
                if not b:
                    # the sight/encounter intro is still rolling: only once
                    # the battle itself exists can it be told apart
                    g.wait("battle", 600, must=False)
                    b = g.battle_state()
                if not b or b.get("trainer"):
                    g.battle_loop(max_iters=5000)     # a sight on the way
                elif species is not None and b.get("foe") != species:
                    if not run_from_others:
                        g.battle_loop(max_iters=5000)
                    else:
                        # the wrong mon: Run (a failed escape just costs the
                        # turn — the loop comes back for another try)
                        g.battle_action("RUN")
                        g.wait("control_ready", 600, must=False)
                else:
                    if restock is not None and g.bag_count("POKE_BALL") == 0:
                        # the bag is dry: page the battle out (the ball would
                        # be refused) and go buy more
                        g.battle_action("RUN")
                        g.wait("control_ready", 600, must=False)
                        continue
                    g.catch_mon(balls=balls)
                continue
            if heal is not None and st["party"][0]["hp"] * 3 <= st["party"][0]["max"] * 2:
                heal()
                continue
            if st["map"] != map_name:
                if route_back is None:
                    raise AssertionError(
                        f"cannot get back to {map_name} from {g.pos()}")
                route_back(g)
                continue
            if restock is not None and g.bag_count("POKE_BALL") == 0:
                print(f"  [catch] out of POKE BALLs on {map_name} — restocking",
                      flush=True)
                restock()
                require(g.bag_count("POKE_BALL") > 0,
                        f"the restock trip came back with no balls: "
                        f"{g.st()['bag']} (money {g.st()['money']})")
                continue
            target = patch[lap % 2]
            lap += 1
            # walk into the grass but stop at the encounter: this errand
            # throws a ball at it, it does not fight it away
            g.nav_to(*target, tries=30, avoid_grass=False, fight=False)
        except Whiteout as e:
            # the grass ate the party: the game dropped the player at a
            # Center with a live team, so the errand just starts over
            if heal is None:
                raise
            print(f"  [catch] {e} — topping up", flush=True)
            heal()
    raise AssertionError(
        f"{map_name}'s grass showed no {species or 'catchable mon'} in "
        f"{tries} laps (dex caught {caught0} -> {g.st()['dex'][1]})")


# ── M1081: the catch tour — "catch what is still new here" ──────────────
#
# Oak's own scene wants **60 caught** (`PalletTown_ProfessorOaksLab_
# EventScript_TryStartNationalDexScene`'s `goto_if_lt VAR_0x8009, 60,
# …_DontStartNationalDexScene`, PalletTown_ProfessorOaksLab/scripts.inc:
# 904-908) and the save the post-game tour starts from has eight.  Everything
# this leg does to close that gap is the two helpers below: which ball the
# purse bought (`catch_ball`) and the reusable leg part that walks a map's own
# encounter tiles until the species its table offers are in the dex (`hunt`).
#
# The stop's own bookkeeping is the *count* (`st["dex"][1]`, the number of
# entries in `dex_caught`) — the debug state carries no names — so the tour
# keeps the species it has caught in a set of its own and every stop is handed
# only the ones still missing.  A mon the party cannot hold (six slots) goes to
# the PC box on its own (`BattleScript_SuccessBallThrow`'s `SendMonToPC`), so
# the tour never has to manage the boxes.

# The poké balls a stop throws.  Which one is a *purse* decision, not a
# preference: a GREAT BALL is three times a POKé BALL's price for about
# 1.4x its throw (`a = (3N-2H)*rate*ball/(3N)`, `src/battle_script_commands.c`),
# so the cheap ball is the better buy for everything with a decent catch rate
# and only the low-rate species are worth the better ball.  The table they are
# read off is the ROM's own (`assets/pokedex.json`'s `catch_rate`).
BALL_ORDER = ("ULTRA_BALL", "GREAT_BALL", "POKE_BALL")
CATCH_RATE_CACHE = {}


def catch_rate_of(species):
    """`assets/pokedex.json`'s `catch_rate` for `species` (0 when unknown)."""
    if not CATCH_RATE_CACHE:
        for entry in json.loads((ROOT / "assets" / "pokedex.json").read_text()
                                )["species"]:
            CATCH_RATE_CACHE[entry["name"]] = entry.get("catch_rate", 0)
    return CATCH_RATE_CACHE.get(species, 0)


def catch_ball(g, species=None):
    """The ball this catch throws: the cheap one for a species with a decent
    catch rate, the best the bag holds for a hard one (`catch_rate_of`), and
    `BALL_ORDER` as the fallback when the species is unknown.  An empty pocket
    is this tour's own "the kit is spent" answer: a caller that means to walk
    to a counter catches the Replan, a throw into an empty page would be a
    refused `bag_use` assertion instead."""
    rate = catch_rate_of(species) if species else 0
    if rate >= 100:
        order = ("POKE_BALL", "GREAT_BALL", "ULTRA_BALL")
    elif rate and rate < 60:
        order = ("ULTRA_BALL", "GREAT_BALL", "POKE_BALL")
    else:
        order = BALL_ORDER
    for ball in order:
        if g.bag_count(ball):
            return ball
    raise Replan("the ball pocket is empty — the tour's kit is spent")


def foe_species(b):
    """The wild foe's species out of a battle snapshot (`foe` is the name;
    the older shapes nested a dict, so both are read)."""
    foe = b.get("foe")
    if isinstance(foe, dict):
        return foe.get("sp")
    return foe


def grass_patch(g, want=2, tries=4):
    """Two tiles of the map's own encounter table, as far apart as its largest
    *reachable* run of `g` tiles allows — the default patch a `hunt` lap
    crosses (M1081).  The grid's `g` is `encounter_type == 1`
    (`debug_map_snapshot`), so this is the ROM's own land table's ground; the
    flood fill keeps the pair inside one region, and the `bfs` check keeps it
    inside the one the player is actually standing in (Route 22's two grass
    halves are fenced apart, Cave 1F is several pockets: the largest run is not
    always the one the stop arrives in)."""
    grid = g.grid()
    h, w = len(grid["grid"]), len(grid["grid"][0])
    seen, comps = set(), []
    for y in range(h):
        for x in range(w):
            if (x, y) in seen or grid["grid"][y][x] != "g":
                continue
            stack, seen2 = [(x, y)], [(x, y)]
            seen.add((x, y))
            while stack:
                cx, cy = stack.pop()
                for nx, ny in ((cx + 1, cy), (cx - 1, cy),
                               (cx, cy + 1), (cx, cy - 1)):
                    if (0 <= nx < w and 0 <= ny < h and (nx, ny) not in seen
                            and grid["grid"][ny][nx] == "g"):
                        seen.add((nx, ny))
                        seen2.append((nx, ny))
                        stack.append((nx, ny))
            comps.append(seen2)
    require(comps, f"no encounter tiles on {g.pos()}")

    def far_pair(comp):
        """The component's own extremes: the four bounding-box corners as
        tiles (the Manhattan-farthest pair is one of those)."""
        cand = [min(comp, key=lambda p: p[0]), max(comp, key=lambda p: p[0]),
                min(comp, key=lambda p: p[1]), max(comp, key=lambda p: p[1])]
        return max(((abs(a[0] - b[0]) + abs(a[1] - b[1]), a, b)
                    for a in cand for b in cand), key=lambda t: t[0])

    # The nearest-tile distance to the player first (a map can be several
    # pockets — Route 12's north strip and its south half are fenced apart by
    # the inlet, Cave 1F is four rooms), then the flood-fill size; the `bfs`
    # check is the elevation-aware one `nav_to` learns against, because the
    # engine refuses a cliff step whether the plan models it or not.
    st = g.st()
    start = (st["x"], st["y"])

    def near(comp):
        return min(abs(a[0] - start[0]) + abs(a[1] - start[1]) for a in comp)

    comps.sort(key=lambda c: (near(c), -len(c)))
    for comp in comps[:tries]:
        far = far_pair(comp)
        a, b = far[1], far[2]
        if a != start and b != start:
            try:
                if g.bfs(grid, start, a, True, elev_aware=True) is None:
                    continue
            except AssertionError:
                continue
        return [a, b][:want]
    far = far_pair(comps[0])
    return [far[1], far[2]][:want]


def page_caught_mon(g, tries=600):
    """Page out the screens a landed ball leaves behind (M1081): the nickname
    ask is answered **NO** (row 0 is YES — the naming keyboard would take the
    tour off the road), the name screen is backed out of, the dex registration
    page is A'd, and the field is waited back.  Returns the state."""
    for _ in range(tries):
        st = g.st()
        b = st.get("battle") or {}
        if st["mode"] == "name":
            # The caught mon's own naming screen (`DoNamingScreen`,
            # `NAMING_SCREEN_NICKNAME`): its keyboard has **no B** — the only
            # way out is the OK column, and a fresh screen opens on the upper
            # page's (0,0), so the walk is eight RIGHTs onto the button column
            # and two DOWNs onto OK (`KEY_ROW_TO_BUTTON_ROW`'s own map, and the
            # button column is where `button_at_cursor` answers).  An empty
            # confirm keeps the species name, which is what the tour wants —
            # the ask itself is answered NO, so this is the backstop for a
            # screen that got up anyway.
            for _ in range(8):
                g.d.press("right")
                g.step(2)
            for _ in range(2):
                g.d.press("down")
                g.step(2)
            g.tap("a")
            g.step(8)
            continue
        if b.get("phase") == "nickname_ask":
            g.d.press("down")
            g.step(4)
            g.d.press("a")
            g.step(4)
            continue
        if g.in_battle_chain(st):
            g.tap("a")
            continue
        if st["mode"] == "dialog":
            g.interact()
            continue
        if st["mode"] == "menu":
            g.d.press("b")
            g.step(6)
            continue
        return st
    return g.st()


def hunt(g, targets, patch=None, map_name=None, laps=60, item=None, water=False,
         mark=None, heal=None, tries=300, drink="HYPER_POTION", floor=0.5):
    """Walk `patch`'s encounter tiles until every species in `targets` is in
    the dex — the reusable "catch what is new here" leg part (M1081).

    `targets` is the list of species still missing at this stop.  Each
    encounter is read off the battle itself: a foe whose species is on the list
    takes the best ball in the bag **as it stands** (the tour's lead is twenty
    to seventy levels above the wild mons of the roads it walks, so the
    softening round the early legs use would knock the catch out instead), and
    anything else is Run from (`road_flee`) — the walks between two patch tiles
    are what make the next encounter roll.

    `patch` is one `(x, y)` or a list of them, walked round robin, so a grass
    patch wider than one screen gets its whole table rolled; `water` plans the
    walk over the sea the way a surfer walks it (a shore stop).  `heal` is the
    stop's own "walk to a Center and back" callback, spent when the lead drops
    under `floor` of its bar (a REVIVE would hand the tour back a body at half
    HP; a real heal is what keeps the catches coming); `drink` is the bottle
    taken *inside* a battle with a target on the hook when the same floor is
    under it.

    Returns the ledger rows `{"sp", "ball", "balls", "lv"}`, one per species
    actually caught, which is also what the caller records."""
    if isinstance(patch, tuple) and patch and isinstance(patch[0], int):
        patch = [patch]
    if patch is None:
        patch = grass_patch(g)
    require(patch, "hunt needs at least one patch tile")
    want = list(dict.fromkeys(targets))
    caught = []
    sipped = None
    for lap in range(laps):
        if not want:
            break
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["mode"] == "dialog":
            g.interact()
            continue
        if clear_prompts(g):
            continue
        if g.in_battle_chain(st):
            b = g.battle_state()
            if not b:
                # the sight/encounter intro is still rolling
                g.wait("battle", 900, must=False)
                b = g.battle_state()
            if not b:
                continue
            here = (foe_species(b), b.get("foe_lv"))
            if here != sipped:
                sipped = None
            if b.get("trainer"):
                road_battle(g, item=item)     # a sight on the way
                continue
            sp = foe_species(b)
            if sp not in want:
                road_flee(g, item=item)
                continue
            # The bottle lands on the *active* mon, not the party's first row
            # (a faint auto-switches), so the battle's own hp is the read —
            # and one sip per battle: a refusal ("It won't have any effect.")
            # is that battle's answer, and asking again is a loop.
            hp, mx = b.get("hp"), b.get("max")
            if (drink and not sipped and hp is not None and mx
                    and hp * 2 < mx and g.bag_count(drink)):
                sipped = here
                try:
                    g.use_item_in_battle(drink)
                except AssertionError as e:
                    print(f"  [catch] the bottle did not land ({e}) — "
                          f"playing on", flush=True)
                continue
            ball = catch_ball(g, sp)
            before = sum(g.bag_count(b) for b in BALL_ORDER)
            result = g.catch_mon(ball=ball, balls=6, weaken=False)
            spent = before - sum(g.bag_count(b) for b in BALL_ORDER)
            if result == "caught":
                # The ball's own tail can still be up: `trysetcaughtmondexflags`
                # writes the dex *before* `displaydexinfo`, and
                # `trygivecaughtmonnick`'s YES/NO comes after that — the
                # `catch_mon` docstring's own order — so a catch that took the
                # dex count up can leave the nickname ask (row 0 is YES: the
                # naming keyboard is the wrong answer) or the naming screen on
                # the field.  Answer NO / back out and let the field return.
                page_caught_mon(g)
                caught.append({"sp": sp, "ball": ball, "balls": spent,
                               "lv": b.get("foe_lv")})
                want = [t for t in want if t != sp]
                print(f"  [catch] {sp} Lv{b.get('foe_lv')} with {ball} "
                      f"({spent} ball(s)) — {len(want)} left on this stop: "
                      f"{want}", flush=True)
            elif g.in_battle_chain():
                road_flee(g, item=item)
            continue
        if heal is not None:
            lead = st["party"][0]
            if lead["max"] and lead["hp"] * 2 < lead["max"]:
                heal()
                continue
        x, y = patch[lap % len(patch)]
        if map_name and st["map"] != map_name:
            # The patch walked through a door (Route 10's grass runs into the
            # Rock Tunnel mouth): the stop is over, and the caller's next hop
            # walks on from wherever the map left the player.
            print(f"  [catch] the hunt left {map_name} for {st['map']} at "
                  f"{g.pos()} — the stop ends here", flush=True)
            break
        try:
            g.nav_to(x, y, tries=tries, avoid_grass=False, fight=False,
                     water=water)
        except AssertionError as e:
            # The patch is not walkable from where the stop stands (a fenced
            # half, a cliff): the budget is not worth burning on it — say so
            # and hand the walk back.
            print(f"  [catch] the patch at {(x, y)} is not reachable "
                  f"({e}) — the stop ends here", flush=True)
            break
    if want:
        print(f"  [catch] {map_name or patch}: the lap budget ran out with "
              f"{want} still missing (dex caught {g.st()['dex'][1]})", flush=True)
    return caught


def fish_new(g, targets, laps=60, item=None, mark=None, rod="GOOD_ROD",
             drink="HYPER_POTION"):
    """Cast `rod` from where the player stands until every species in
    `targets` is in the dex (M1081's shore stop).  A hooked mon that is not on
    the list is Run from, the same as `hunt`'s — the rod's own slots are the
    table here, and the cast is the "walk"."""
    want = list(dict.fromkeys(targets))
    caught = []
    for cast in range(laps):
        if not want:
            break
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["mode"] == "dialog":
            g.interact()
            continue
        if clear_prompts(g):
            continue
        if g.in_battle_chain(st):
            b = g.battle_state()
            if not b:
                g.wait("battle", 900, must=False)
                b = g.battle_state()
            if not b:
                continue
            if b.get("trainer"):
                road_battle(g, item=item)
                continue
            sp = foe_species(b)
            if sp not in want:
                road_flee(g, item=item)
                continue
            lead = st["party"][0]
            if (drink and lead["max"] and lead["hp"] * 2 < lead["max"]
                    and g.bag_count(drink)):
                g.use_item_in_battle(drink)
                continue
            ball = catch_ball(g, sp)
            before = sum(g.bag_count(x) for x in BALL_ORDER)
            result = g.catch_mon(ball=ball, balls=6, weaken=False)
            spent = before - sum(g.bag_count(x) for x in BALL_ORDER)
            if result == "caught":
                page_caught_mon(g)
                caught.append({"sp": sp, "ball": ball, "balls": spent,
                               "lv": b.get("foe_lv")})
                want = [t for t in want if t != sp]
                print(f"  [fish] {sp} Lv{b.get('foe_lv')} with {ball} "
                      f"({spent} ball(s)) — {len(want)} left: {want}",
                      flush=True)
            elif g.in_battle_chain():
                road_flee(g, item=item)
            continue
        cast_rod(g, rod)
        if not reel_in(g, mark):
            continue
    if want:
        print(f"  [fish] the cast budget ran out with {want} still missing "
              f"(dex caught {g.st()['dex'][1]})", flush=True)
    return caught


def m08_route3(g, ev):
    """The bonus leg: back out of the gym and east — the Route 2 grind, then
    the two things a player does before a cave (the Pewter mart's potions and
    a second mon caught in Route 3's grass), Route 3's zigzag, up to Route 4
    and in through Mt Moon's west door.

    (Crossing the cave is m09's job: one mon alone wore out in there —
    docs/regression-m589/notes.md has the 199-battle, 18-whiteout ledger.)"""
    g.nav_to(6, 13)
    enter_warp(g, (6, 14), "down", expect_map="PewterCity")
    # a couple of levels first: Route 3's five trainers are L9-14 sights
    def poke_center():
        to_pewter(g)
        heal_at_center(g, (17, 25), "up", "PewterCity_PokemonCenter_1F",
                       stand=(7, 4))
        leave_center(g)
        to_route2_north(g)

    def top_up(attempts=3):
        """The Pewter Center, from wherever the walk (or a whiteout) left the
        player — the catch errand's own heal stop."""
        for attempt in range(1, attempts + 1):
            try:
                if g.st()["map"] == "PewterCity_PokemonCenter_1F":
                    nurse_heal(g, "PewterCity_PokemonCenter_1F", (7, 4))
                else:
                    route3_to_pewter(g)
                    heal_at_center(g, (17, 25), "up",
                                   "PewterCity_PokemonCenter_1F", stand=(7, 4))
                leave_center(g)
                return
            except Whiteout as e:
                if attempt == attempts:
                    raise
                print(f"  [heal] attempt {attempt}/{attempts}: {e}", flush=True)

    to_route2_north(g)
    battles = grind_lead(g, target=18, patch=((3, 3), (7, 7)),
                         map_name="Route2", recover=to_route2_north,
                         heal=poke_center)
    lead = g.st()["party"][0]
    require(lead["lv"] >= 18,
            f"the east leg's grind ended at L{lead['lv']} after {battles} battles")
    # the cave kit: potions over the Pewter counter and a second mon from
    # Route 3's grass. Wild battles pay no prize money, so the trainers
    # already fought are what the purse holds.
    buy_potions(g, 8, repels=4, balls=6)

    def restock():
        """The market run the catch errand makes when its balls are gone: out
        of Route 3's grass to Pewter's counter and back (a player with an empty
        pocket walks to the shop). `_buy_potions` reads the purse itself, so
        this buys what the prize money can pay for."""
        route3_to_pewter(g)
        _buy_potions(g, 0, balls=6)
        pewter_to_route3(g)

    partner = catch_partner(g, heal=top_up, route_back=pewter_to_route3,
                            restock=restock)
    print(f"  [route3] partner {partner['sp']} L{partner['lv']}, "
          f"potions {g.bag_count('POTION')} in the bag", flush=True)
    for attempt in range(1, 5):
        try:
            to_mt_moon(g)
            break
        except AssertionError as e:
            if attempt == 4:
                raise
            print(f"  [route3] attempt {attempt}/4 ended at {g.pos()} ({e}) "
                  f"— picking the route back up", flush=True)
    st = g.st()
    require(st["map"] == "MtMoon_1F", f"Mt Moon arrival failed: {g.pos()}")
    require("FLAG_BADGE01_GET" in st["flags"], "the Boulder Badge still stands")
    # the party is intact, not rewritten: the same mon, at least the level the
    # leg's grind took it to (it may be *fainted* — the cave is a grind)
    require(st["party"][0]["sp"] == "CHARMELEON", f"the lead is {st['party'][0]}")
    require(st["party"][0]["lv"] >= 18, f"the lead lost levels: {st['party'][0]}")
    require(len(st["party"]) >= 2, f"no partner was caught: {st['party']}")
    require(g.bag_count("POTION") >= 1, f"the potions are gone: {st['bag']}")
    ev("m08", st)


def mt_moon_exit_west(g, item="POTION"):
    """Out of the cave by the door the leg came in through: 1F's (18,37) is
    a two-way warp *tile* on the map's south edge, so it is stepped on from
    the side (`notes.md` §1)."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "Route4":
            return g.st()
        if m in ("MtMoon_1F", "MtMoon_B1F"):
            # (18,37) is an `MB_SOUTH_ARROW_WARP`: the way out is walking
            # *south* onto it (M1064 — the old press-left leaned on the
            # port's direction-blind arrival).
            g.nav_to(18, 36, tries=240, item=item)
            g.face("down")
            g.d.press("down")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        elif m == "MtMoon_B2F":
            enter_warp(g, (5, 10), "up", expect_map="MtMoon_B1F", item=item)
        else:
            raise AssertionError(f"cannot walk out of the cave from {g.pos()}")
    raise AssertionError(f"the west door did not open: {g.pos()}")


def m09_cerulean(g, ev):
    """Across Mt Moon: down to B2F's fossil room for the DOME FOSSIL, then
    out the east mouth onto Route 4 and east into Cerulean City.

    The doors are the ones measured for M589 (docs/regression-m589/notes.md
    §1): 1F (5,6) -> B1F (3,3); B1F (22,18) -> B2F (25,21); B2F (5,10) back
    up to B1F; B1F (45,4) out onto Route 4. Every hop is skipped when it is
    already behind the walk and the whole leg rides a whiteout ladder, so a
    loss restarts it from whichever Center the game dropped the player on
    (`to_mt_moon` covers Pewter's, Route 2 and Route 4). The kit m08 bought
    rides along: `nav_to(item=…)` spends a potion whenever the lead drops
    under half, a REPEL covers the two long stretches (the cave's wilds are
    all under the lead's level, so the 100 steps are quiet), and the caught
    partner is the body the port sends in when the lead faints."""
    cave = ("MtMoon_1F", "MtMoon_B1F", "MtMoon_B2F")

    def has_fossil(st=None):
        st = st or g.st()
        return any(b.startswith("DOME_FOSSIL") for b in st["bag"])

    def east_half():
        """Whether B1F's east mouth is reachable from where the player stands.

        The cave's two B1F halves are joined **through B2F** (the stairs at
        (22,18) go down, (5,10) comes back up on the east side), so a BFS that
        fails here means the stairs are the way across — not that the fossil
        is missing. A run that takes the fossil and then whites out can come
        back in through 1F with the fossil already in the bag (M698)."""
        s = g.st()
        if s["map"] != "MtMoon_B1F":
            return True
        try:
            g.bfs(g.grid(), (s["x"], s["y"]), (45, 5), True, blocked=set())
        except AssertionError:
            return False
        return True

    def repel():
        """Spray when the bag has one *and* none is running.

        The port (like the ROM: `FieldUseFunc_Repel`) refuses a second REPEL
        while the counter is up — "The effects of a REPEL lingered!" — and does
        not consume it, so spraying on a live one is a no-op the driver used to
        read as a failure (`field_use_item` asserts the count fell). M1010:
        after a whiteout inside the cave the player is teleported back (no
        steps) and re-enters with the first spray still ticking, which is
        exactly when that assertion fired (5 attempts in a row at MtMoon_1F
        (18,37)). A player checks whether it is still on before spraying; the
        debug state carries the counter (`repel`)."""
        st = g.st()
        if g.bag_count("REPEL") > 0 and not g.in_battle_chain() and not st.get("repel"):
            print(f"  [moon] repel up at {g.pos()}", flush=True)
            g.field_use_item("REPEL")

    # Arm the respawn beside the cave first (M587): Route 4's own Center is
    # then the heal point a loss inside hands the player, a handful of tiles
    # from the door. m08 leaves the player just inside the west door, so the
    # leg starts by walking back out for it.
    if g.st()["map"] in cave:
        mt_moon_exit_west(g)
    if g.st()["map"] in ("Route4", "Route4_PokemonCenter_1F"):
        heal_at_center(g, (12, 5), "up", "Route4_PokemonCenter_1F", stand=(7, 4))

    attempts = 6
    for attempt in range(1, attempts + 1):
        try:
            if g.st()["map"] not in cave:
                to_mt_moon(g, item="POTION")
            if g.st()["map"] == "MtMoon_1F":
                repel()
                enter_warp(g, (5, 6), "up", expect_map="MtMoon_B1F", item="POTION")
            if g.st()["map"] == "MtMoon_B1F" and not east_half():
                enter_warp(g, (22, 18), "right", expect_map="MtMoon_B2F",
                           item="POTION")
            if g.st()["map"] == "MtMoon_B2F" and not has_fossil():
                repel()
                g.nav_to(13, 8, tries=240, item="POTION")
                g.face("up")
                g.d.press("a")
                g.step(8)
                for _ in range(40):
                    if has_fossil():
                        break
                    if g.st()["mode"] == "dialog":
                        g.tap("a")       # YES is the default row
                    else:
                        g.step(6)
                require(has_fossil(), "the DOME FOSSIL was not handed over")
            if g.st()["map"] == "MtMoon_B2F":
                enter_warp(g, (5, 10), "up", expect_map="MtMoon_B1F",
                           item="POTION")
            if g.st()["map"] == "MtMoon_B1F":
                enter_warp(g, (45, 4), "up", expect_map="Route4", item="POTION")
            if g.st()["map"] == "Route4":
                # Route 4 is drawn in hop-connected pieces (`debug_map_snapshot`
                # marks the ledges 'l' since M590): the cave door's road is one
                # component, and the Cerulean edge is reached from it by
                # hopping the ledge at (76,10) — stand at (76,9) and press
                # down, the jump carries two tiles.
                g.nav_to(76, 9, tries=200, item="POTION")
                g.face("down")
                g.d.press("down")
                g.step(36)
                g.wait("control_ready", 600, must=False)
                require(g.pos()[2] >= 11, f"the ledge hop did not land: {g.pos()}")
                g.nav_to(106, 10, tries=200, item="POTION")
                walk_to_map(g, "right", "CeruleanCity")
            break
        except Whiteout as e:
            if attempt == attempts:
                raise
            print(f"  [moon] attempt {attempt}/{attempts}: whiteout at {e} — "
                  f"back in from {g.pos()}", flush=True)
        except AssertionError as e:
            if attempt == attempts:
                raise
            print(f"  [moon] attempt {attempt}/{attempts} ended at {g.pos()} "
                  f"({e}) — replanning", flush=True)
    st = g.st()
    require(st["map"] == "CeruleanCity", f"Cerulean arrival failed: {g.pos()}")
    require(has_fossil(st), f"no fossil in the bag: {st['bag']}")
    require("FLAG_GOT_DOME_FOSSIL" in st["flags"], "FLAG_GOT_DOME_FOSSIL")
    require("FLAG_GOT_FOSSIL_FROM_MT_MOON" in st["flags"],
            "FLAG_GOT_FOSSIL_FROM_MT_MOON")
    ev("m09", st)


def cerulean_center(g):
    """Cerulean's own Poké Center door ((22,19), stand (22,20)): the nurse
    heals and re-arms the whiteout point, which is what keeps a loss on the
    pocket runs beside the city instead of across the cave (m09 left Route
    4's Center armed)."""
    if g.st()["map"] == "CeruleanCity_PokemonCenter_1F":
        nurse_heal(g, "CeruleanCity_PokemonCenter_1F", (7, 4))
    else:
        if g.st()["map"] == "Route3":
            g.nav_to(1, 10, tries=240)
            walk_to_map(g, "left", "PewterCity")
        to_cerulean(g)
        heal_at_center(g, (22, 19), "up", "CeruleanCity_PokemonCenter_1F",
                       stand=(7, 4))
    leave_center(g)


def cerulean_mart(g, potions=4, balls=2, repels=0, antidotes=0):
    """The Cerulean mart (door (29,28)): potions and a couple of balls over
    the counter. Its clerk stands behind the counter at (2,3) like Pewter's,
    so the aisle tile is (2,5) and M590's MB_COUNTER rule answers. `repels`
    are the shelf's own REPELs (the harbour's mart does not sell them, the
    cave country does): m15 buys them for Rock Tunnel, the way the m09 leg
    bought Pewter's before Mt Moon."""
    to_cerulean(g)
    g.nav_to(29, 29, tries=160)
    g.face("up")
    g.d.press("up")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "CeruleanCity_Mart", f"the mart door: {g.pos()}")
    g.nav_to(2, 5, tries=40)
    g.face("up")
    g.d.press("a")
    g.step(8)
    g.wait("shop_open", 600)
    money = g.st()["money"]
    # The cave's kit first: its two items are the ones a short purse must not
    # skip (the m15 run reached this counter with ~2.5k and bought ten plain
    # POTIONs, leaving nothing for the REPEL the tunnel wants).
    n = min(repels, money // item_price("REPEL"))
    if n:
        g.shop_buy("REPEL", n)
        money -= n * item_price("REPEL")
    n = min(antidotes, money // item_price("ANTIDOTE"))
    if n:
        g.shop_buy("ANTIDOTE", n)
        money -= n * item_price("ANTIDOTE")
    n = min(potions, money // item_price("POTION"))
    if n:
        g.shop_buy("POTION", n)
        money -= n * item_price("POTION")
    n = min(balls, money // item_price("POKE_BALL"))
    if n:
        g.shop_buy("POKE_BALL", n)
    for _ in range(6):
        if g.st()["mode"] == "overworld":
            break
        if g.st()["mode"] == "dialog":
            g.interact()
        else:
            g.d.press("b")
            g.step(6)
    require(g.st()["mode"] == "overworld", f"still in the shop: {g.st()['mode']}")
    g.nav_to(4, 6, tries=40)
    g.face("down")
    g.d.press("down")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "CeruleanCity", f"the mart exit: {g.pos()}")


def to_cerulean(g, tries=8):
    """Back to Cerulean City from the Center, the gym or the pocket's edge."""
    for _ in range(tries):
        m = g.st()["map"]
        if m == "CeruleanCity":
            return g.st()
        if m == "CeruleanCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "Route4":
            g.nav_to(106, 10, tries=300)
            for _ in range(3):
                if g.st()["map"] != "Route4":
                    break
                g.face("right")
                g.d.press("right")
                g.step(24)
                g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"cannot reach Cerulean from {g.pos()}")
    require(g.st()["map"] == "CeruleanCity", f"Cerulean never came: {g.pos()}")
    return g.st()


def cerulean_to_pocket(g, tries=8):
    """From Cerulean City to Route 4's east pocket — the only grass the city
    can still reach: the west edge is `left: offset 10` ((0, y) <-> Route 4
    (107, y - 10)), and (0,20) lands on (107,10), whose component runs to the
    grass at x 74..84 / rows 11..16.

    (The city's other grass routes are walls: Route 5 is behind the cut tree
    at (26,32), Route 24 behind the rival ambush at (22..24,6), and Mt Moon
    behind Route 4's one-way ledges. No REPEL on the way: the pocket's wilds
    are L6-12 and the item would block every one of them.)"""
    for _ in range(tries):
        try:
            m = g.st()["map"]
            if m == "Route4":
                g.nav_to(76, 12, tries=300)
                return g.st()
            if m == "CeruleanCity_PokemonCenter_1F":
                leave_center(g)
            elif m == "CeruleanCity":
                g.nav_to(1, 20, tries=240)
                for _ in range(3):
                    if g.st()["map"] != "CeruleanCity":
                        break
                    g.face("left")
                    g.d.press("left")
                    g.step(24)
                    g.wait("control_ready", 600, must=False)
            else:
                raise AssertionError(f"cannot reach Route 4's pocket from {g.pos()}")
        except Whiteout as e:
            # a loss on the road hands the player to the Center: the loop
            # starts the errand over from there
            print(f"  [pocket] {e}", flush=True)
    require(g.st()["map"] == "Route4", f"the pocket never came: {g.pos()}")
    return g.st()


def pocket_to_cerulean(g, tries=8):
    """Back over the same edge (the pocket only connects to the city)."""
    for _ in range(tries):
        try:
            m = g.st()["map"]
            if m == "CeruleanCity":
                return g.st()
            if m == "Route4":
                g.nav_to(106, 10, tries=300)
                for _ in range(3):
                    if g.st()["map"] != "Route4":
                        break
                    g.face("right")
                    g.d.press("right")
                    g.step(24)
                    g.wait("control_ready", 600, must=False)
            elif m == "CeruleanCity_PokemonCenter_1F":
                leave_center(g)
            else:
                raise AssertionError(f"cannot reach Cerulean from {g.pos()}")
        except Whiteout as e:
            print(f"  [pocket] {e}", flush=True)
    require(g.st()["map"] == "CeruleanCity", f"Cerulean never came: {g.pos()}")
    return g.st()


def train_by_switch(g, slot, target, patch, map_name, recover=None, heal=None,
                    max_battles=90, item="POTION"):
    """Level party[`slot`] by switch-training: on every wild encounter the
    lead fights first and the trainee is handed the fight (`switch_in`) — the
    exp goes to everyone who took part, and a trainee that faints just leaves
    the lead to finish. (The field party menu's SWITCH row shifts with a mon's
    field moves, so this is also the reliable way to make a caught mon the
    one that fights.)"""
    battles, lap = 0, 0
    while g.st()["party"][slot]["lv"] < target and battles < max_battles:
        try:
            st = g.st()
            if st["mode"] == "dialog":
                g.interact()
                continue
            if clear_prompts(g):
                continue
            if g.in_battle_chain(st):
                b = g.battle_state()
                if not b:
                    g.wait("battle", 600, must=False)
                    continue
                if not b.get("trainer"):
                    if (g.st()["party"][slot]["hp"] > 0
                            and b.get("phase") == "menu"):
                        try:
                            g.switch_in(slot)
                        except AssertionError as e:
                            print(f"  [train] {e}", flush=True)
                    battles += 1
                g.battle_loop(max_iters=6000, item=item)
                continue
            if heal is not None and any(m["hp"] * 2 <= m["max"] for m in st["party"]):
                heal()
                continue
            if st["map"] != map_name:
                if recover is None:
                    raise AssertionError(f"cannot get back to {map_name} from {g.pos()}")
                recover(g)
                continue
            g.nav_to(*patch[lap % 2], tries=30, avoid_grass=False, fight=False)
            lap += 1
        except Whiteout as e:
            if recover is None and heal is None:
                raise
            print(f"  [train] {e}", flush=True)
            (heal or recover)(g)
    return battles


def m11_rival(g, ev, resume=None):
    """The Cerulean rival ambush (`CeruleanCity/events.json`: the coord
    triggers at (22..24, 6) while `VAR_MAP_SCENE_CERULEAN_CITY_RIVAL == 0`).

    It is the gate to the second badge: Route 24's grass — and the ODDISH m10
    wants for Misty — sits behind it, and the city has no other reachable
    grass. The rival's team is PIDGEOTTO L17 (KEEN_EYE: SMOKESCREEN does
    nothing, and it SAND_ATTACKs), ABRA L16 (TELEPORT only — a free win),
    RATTATA L15 and SQUIRTLE L18, whose WATER GUN is ×2 on our fire lead.

    So the leg first does what a player does: it goes back to Route 4's east
    pocket and raises a second mon on its grass — an EKANS (BITE, 60 power,
    neutral on water) — then hands the SQUIRTLE to it and switches the
    CHARMELEON back in for the rest.

    M1025 splits it at the two grinds' own edges (`SUB_BOUNDARIES`): the
    fire lead's level, the trainee's, then the ambush the segment's own tail."""
    patch = ((76, 12), (80, 14))

    def back_to_pocket(_g=None):
        cerulean_to_pocket(g)

    def top_up(_g=None):
        pocket_to_cerulean(g)
        heal_at_center(g, (22, 19), "up", "CeruleanCity_PokemonCenter_1F",
                       stand=(7, 4))
        leave_center(g)
        cerulean_to_pocket(g)

    def restock():
        """The market run the catch errand makes when its balls are gone: over
        the west edge into Cerulean, the mart's counter and back to the pocket
        (a player with an empty pocket walks to the shop). `cerulean_mart`
        reads the purse itself."""
        pocket_to_cerulean(g)
        cerulean_mart(g, potions=0, balls=6)
        cerulean_to_pocket(g)

    def grind_fire_lead():
        # Arm Cerulean's Center before the errand: m09 left Route 4's armed, and
        # Route 4's Center sits on the other side of the cave (the pocket only
        # connects to the city), so a loss there would strand the leg.
        cerulean_center(g)
        # The balls are the catching kit: six over the counter on top of the five
        # OAK hands over (M1010 — the level-up fix's fights eat them faster than
        # the old "one throw, one catch" legs did).
        cerulean_mart(g, potions=4, balls=6)

        # 1. the fire lead first: it is the safe grinder on this grass (L22 vs
        # L6-12), the net under the trainee, and the ambush's PIDGEOTTO answer.
        if g.st()["party"][0]["sp"] != "CHARMELEON":
            slot = [m["sp"] for m in g.st()["party"]].index("CHARMELEON")
            g.party_lead(slot)
        battles = grind_lead(g, target=26, patch=patch, map_name="Route4",
                             recover=back_to_pocket, heal=top_up, max_battles=120,
                             item="POTION", avoid_grass=False)
        print(f"  [rival] CHARMELEON L{g.st()['party'][0]['lv']} after "
              f"{battles} battles (party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in g.st()['party']]})", flush=True)
        at_boundary(g, "m11a_grind")

    def grind_trainee():
        # 2. the second mon: caught here (a catch needs the errand's own walk),
        # then raised with the Charmeleon as the net — a wipe is what the ladder
        # catches, but a fainted trainee just means the lead finishes the fight.
        trainee = catch_partner(g, patch=patch, map_name="Route4", species="RATTATA",
                                run_from_others=True, balls=4, heal=top_up,
                                route_back=back_to_pocket, tries=90,
                                restock=restock)
        print(f"  [rival] caught {trainee['sp']} L{trainee['lv']} "
              f"({trainee['moves']})", flush=True)
        # the catch is the last party row, and it may *evolve* on the way up
        # (RATTATA -> RATICATE at L20), so the slot is what is tracked, not the
        # species name.
        slot = len(g.st()["party"]) - 1
        g.party_lead(slot)
        require(g.st()["party"][0]["lv"] == trainee["lv"] or
                g.st()["party"][0]["sp"] in ("RATTATA", "RATICATE"),
                f"the trainee did not take the lead: {g.st()['party'][0]}")
        battles = grind_lead(g, target=22, patch=patch, map_name="Route4",
                             recover=back_to_pocket, heal=top_up, max_battles=120,
                             item="POTION", avoid_grass=False)
        lead = g.st()["party"][0]
        require(lead["sp"] in ("RATTATA", "RATICATE") and lead["lv"] >= 22,
                f"the second mon ended at {lead['sp']} L{lead['lv']} after "
                f"{battles} battles")
        print(f"  [rival] {lead['sp']} L{lead['lv']} ready ({battles} battles, "
              f"party {[(m['sp'], m['lv'], m['hp']) for m in g.st()['party']]}, "
              f"bag {g.st()['bag']})", flush=True)
        at_boundary(g, "m11b_trainee")

    for part in leg_parts(resume, [("m11a_grind", grind_fire_lead),
                                   ("m11b_trainee", grind_trainee)], "m11_rival"):
        part()

    # 3. the ambush itself (the segment that booted at m11b_trainee's archive
    # starts here, with the trainee in the lead it was saved with).
    attempts = 4
    for attempt in range(1, attempts + 1):
        try:
            pocket_to_cerulean(g)
            heal_at_center(g, (22, 19), "up", "CeruleanCity_PokemonCenter_1F",
                           stand=(7, 4))
            leave_center(g)
            if g.st()["party"][0]["sp"] != "CHARMELEON":
                s2 = [m["sp"] for m in g.st()["party"]].index("CHARMELEON")
                g.party_lead(s2)
            money0 = g.st()["money"]
            swapped = False
            g.nav_to(23, 7, tries=120)
            g.face("up")
            g.d.press("up")
            g.step(24)
            # The tile's own row plays first (M781): `lockall`, the rival's
            # walk-in from the north edge and the intro box, and only then the
            # battle — so drive that instead of waiting for a clean field (the
            # field is *not* clean: the row holds it until its `releaseall`).
            for _ in range(900):
                st = g.st()
                if g.in_battle_chain(st) or "cerulean_rival_done" in st["flags"]:
                    break
                if st["mode"] == "dialog":
                    g.interact()
                    continue
                g.step(2)
            for _ in range(6):
                st = g.st()
                if "cerulean_rival_done" in st["flags"]:
                    break
                if g.in_battle_chain(st):
                    b = g.battle_state()
                    if not b:
                        g.wait("battle", 600, must=False)
                        continue
                    print(f"  [rival] {b.get('foe')} L{b.get('foe_lv')} "
                          f"(our {b.get('hp')}/{b.get('max')})", flush=True)
                    # SQUIRTLE is the fire lead's counter: hand it to the
                    # trainee (QUICK_ATTACK, neutral on water) and keep the
                    # lead's EMBER for the birds and the rat.
                    if b.get("foe") == "SQUIRTLE" and not swapped:
                        # the trainee's own row (it may be a RATICATE by now)
                        tslot = len(g.st()["party"]) - 1
                        if g.st()["party"][tslot]["hp"] == 0:
                            tslot = None
                        if tslot is not None and b.get("phase") == "menu":
                            try:
                                g.switch_in(tslot)
                                swapped = True
                            except AssertionError as e:
                                print(f"  [rival] switch: {e}", flush=True)
                    fight(g, moves=["QUICK_ATTACK" if swapped else "EMBER"],
                          item="POTION", floor=0.6, max_iters=6000)
                    continue
                if st["mode"] == "dialog":
                    g.interact()
                    continue
                break
            st = g.st()
            if "cerulean_rival_done" in st["flags"]:
                print(f"  [rival] won on attempt {attempt}: money "
                      f"{money0} -> {st['money']}", flush=True)
                break
            if attempt == attempts:
                raise AssertionError(f"the ambush never fell: {g.pos()} "
                                     f"bag {st['bag']}")
            print(f"  [rival] attempt {attempt}/{attempts} ended at {g.pos()} "
                  f"— back to the Center", flush=True)
        except Whiteout as e:
            if attempt == attempts:
                raise
            print(f"  [rival] attempt {attempt}/{attempts}: {e}", flush=True)
    st = g.st()
    require("cerulean_rival_done" in st["flags"], "the rival was not beaten")
    # His own row's tail still owns the field (the trigger `lockall`s it and
    # only the script's `releaseall` hands it back, M781): the "little present
    # as a favor" pair — which is where the FAME CHECKER itself lands — and his
    # exit walk. Page it out before the bag check and the next leg's walk.
    for _ in range(600):
        st = g.st()
        if not (st.get("script") or st.get("locked") or st["mode"] == "dialog"):
            break
        clear_prompts(g)
        g.step(4)
    st = g.st()
    require(g.bag_count("FAME_CHECKER") == 1, f"the FAME CHECKER: {st['bag']}")
    require(st["money"] > money0, f"the prize did not land: {st['money']}")
    require(st["map"] == "CeruleanCity", f"off the ambush tile: {g.pos()}")
    ev("m11", st)


def cerulean_to_route24(g, tries=8):
    """Cerulean's north edge onto Route 24 (the Nugget Bridge road). The
    connection is `up: offset 12` (CeruleanCity/events.json), so (x, 0) lands
    on Route 24's (x + 12, 39) — the walkable north tiles are 22..24, i.e. the
    road at (10..12, 39). The ambush at (22..24, 6) is behind us by m11."""
    for _ in range(tries):
        try:
            m = g.st()["map"]
            if m == "Route24":
                return g.st()
            if m == "CeruleanCity_PokemonCenter_1F":
                leave_center(g)
            elif m == "CeruleanCity":
                g.nav_to(23, 1, tries=240)
                for _ in range(3):
                    if g.st()["map"] != "CeruleanCity":
                        break
                    g.face("up")
                    g.d.press("up")
                    g.step(24)
                    g.wait("control_ready", 600, must=False)
            else:
                raise AssertionError(f"cannot reach Route 24 from {g.pos()}")
        except Whiteout as e:
            print(f"  [route24] {e}", flush=True)
    require(g.st()["map"] == "Route24", f"Route 24 never came: {g.pos()}")
    return g.st()


def route24_to_cerulean(g, tries=8):
    """Back down the same edge: Route 24's south corridor onto Cerulean."""
    for _ in range(tries):
        try:
            m = g.st()["map"]
            if m == "CeruleanCity":
                return g.st()
            if m == "Route24":
                g.nav_to(11, 38, tries=300)
                for _ in range(4):
                    if g.st()["map"] != "Route24":
                        break
                    g.face("down")
                    g.d.press("down")
                    g.step(24)
                    g.wait("control_ready", 600, must=False)
            else:
                raise AssertionError(f"cannot reach Cerulean from {g.pos()}")
        except Whiteout as e:
            print(f"  [route24] {e}", flush=True)
    require(g.st()["map"] == "CeruleanCity", f"Cerulean never came: {g.pos()}")
    return g.st()


def cross(g, at_tile, direction, target, tries=900):
    """`nav_to` the tile, then tap the connection edge until the map changes —
    the seam is walked over, not warped through (Cerulean's neighbours and
    Route 6 -> Vermilion are the two seams m13 walks)."""
    g.nav_to(at_tile[0], at_tile[1], tries=tries)
    for _ in range(6):
        if g.st()["map"] == target:
            return g.st()
        g.face(direction)
        g.d.press(direction)
        g.step(24)
        g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == target,
            f"crossing {direction} at {at_tile} never reached {target}: {g.pos()}")


def gym_enter(g, tries=8):
    """Cerulean Gym's door ((31,21): stand on (31,22) and go up). The gym is
    a straight room — the pool is scenery, the only furniture is the two
    statues and Picnicker Diana's aisle at (4,7) facing right (sight 4);
    there is no switch or moving-bridge puzzle in the decomp's map."""
    for _ in range(tries):
        m = g.st()["map"]
        if m == "CeruleanCity_Gym":
            return g.st()
        if m == "CeruleanCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "CeruleanCity":
            g.nav_to(31, 22, tries=240)
            g.face("up")
            g.d.press("up")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"cannot reach the gym from {g.pos()}")
    raise AssertionError(f"gym approach failed at {g.pos()}")


def m12_bill_ticket(g, ev):
    """Route 24's Nugget Bridge and Route 25's Sea Cottage.

    The bridge's five trainers are sight battles the walk takes head-on, and the
    Rocket's own trigger row (Route24/scripts.inc:25-46, M779) stops the player
    for the NUGGET and his fight — both fire on the way north. Route 25 runs
    east to the Sea Cottage, where BILL — fused with a POKéMON — asks for help,
    walks into the teleporter and waits for his PC's Cell Separation System to
    run; the S.S. TICKET is his thanks (and the ticket Vermilion's gangway
    asks for)."""
    # 0. out of the Cerulean Gym (m10 leaves the player on its floor) and a
    #    heal before the bridge: the five Nugget Bridge trainers are L14-17
    #    sights and the Rocket fights straight after them.
    if g.st()["map"] == "CeruleanCity_Gym":
        g.nav_to(8, 17)
        enter_warp(g, (8, 18), "down", expect_map="CeruleanCity")
    lead = [m["sp"] for m in g.st()["party"]]
    if "CHARMELEON" in lead:
        g.party_lead(lead.index("CHARMELEON"))
    attempts = 3
    replans = 3
    attempt = 0
    while attempt < attempts:
        try:
            attempt += 1
            cerulean_center(g)  # heals and hands the player back outside
            # 1. Route 24: the bridge is a straight walk north; its trainers are
            #    sight battles, the Rocket's row is a coord event.
            cerulean_to_route24(g)
            g.nav_to(11, 34, tries=400)
            g.nav_to(11, 5, tries=600)
            require(g.bag_count("NUGGET") >= 1,
                    f"the bridge Rocket never paid: {g.st()['bag']}")
            # …east onto Route 25 (the seam's walkable rows are 3..11). The
            # ledge row at y=6 fences the north-east pocket off from the
            # bridge, so the crossing is the open corridor at y=7..9, not y=5.
            g.nav_to(22, 7, tries=400)
            for _ in range(3):
                if g.st()["map"] != "Route24":
                    break
                g.face("right")
                g.d.press("right")
                g.step(20)
            g.wait("control_ready", 600, must=False)
            require(g.st()["map"] == "Route25",
                    f"Route 25 never came: {g.pos()}")
            # 2. Route 25 east to the cottage door (51,4).
            g.nav_to(51, 5, tries=900)
            enter_warp(g, (51, 4), "up", expect_map="Route25_SeaCottage")
            break
        except Whiteout as e:
            if attempt >= attempts:
                raise
            print(f"  [bill] attempt {attempt}/{attempts}: {e}", flush=True)
        except Replan as e:
            # A plan-stale state (the bridge dropped the player at the heal
            # point, the door hop never fired): re-running the leg costs a walk
            # and no whiteout attempt, so it draws on its own small budget.
            # `cerulean_center` at the top re-plans from wherever they are
            # (M978).
            replans -= 1
            if replans < 0:
                raise
            print(f"  [bill] plan stale ({e}) — re-planning", flush=True)
    else:
        raise AssertionError(
            f"bill: the cottage leg never landed in {attempts} attempts at {g.pos()}")
    # 3. BILL's scene: the POKéMON-shaped BILL asks for help and walks into the
    #    teleporter on YES (his own script, M754).
    g.nav_to(10, 7, tries=200)
    g.face("up")
    g.d.press("a")
    g.step(10)
    g.wait("dialogue_open", 600, must=False)
    for _ in range(6):
        st = g.st()
        if st["mode"] == "menu" or "YES" in (st.get("dtext") or [""])[-1]:
            break
        if st["mode"] == "dialog":
            g.tap("a")
        else:
            g.step(4)
    page_scene(g, 600)
    st = g.st()
    require("FLAG_TEMP_2" in st["flags"], f"BILL never entered the teleporter: {st['flags'][:6]}")
    # 4. Run the Cell Separation System at his PC (4,5): the separator box, the
    #    camera pan and his walk-out are all that script's own.
    g.nav_to(4, 6, tries=200)
    g.face("up")
    g.d.press("a")
    g.step(10)
    page_scene(g, 1200)
    st = g.st()
    require("FLAG_HELPED_BILL_IN_SEA_COTTAGE" in st["flags"],
            "the separator never ran")
    # 5. The sprite swap lands on the next map load (the separator's own scene
    #    leaves the fused shape standing), so step out and back in — a player
    #    walks out of the cottage and returns.
    g.nav_to(7, 8, tries=200)
    enter_warp(g, (7, 9), "down", expect_map="Route25")
    g.nav_to(51, 5, tries=300)
    enter_warp(g, (51, 4), "up", expect_map="Route25_SeaCottage")
    # …then his thanks: the human BILL stands at (7,5), so the talk is from
    #    (7,6) — not from the spot the POKéMON-shape held.
    for _ in range(6):
        if g.bag_count("SS_TICKET") >= 1:
            break
        g.nav_to(7, 6, tries=200)
        g.face("up")
        g.d.press("a")
        g.step(10)
        page_scene(g, 900)
    st = g.st()
    require(g.bag_count("SS_TICKET") >= 1,
            f"BILL's ticket never came: {st['bag']}")
    require("got_ss_ticket" in st["flags"] or "FLAG_GOT_SS_TICKET" in st["flags"],
            "the ticket's own flag")
    ev("m12", st)


def m13_cerulean_south_lane(g):
    """Cerulean City -> Route 5 the way the game has it before CUT: through the
    burgled house's hole.

    `CeruleanCity_House2` — the north-east house the Rocket robbed — opens its
    door once BILL has been met (the officer who stands at (30,12) blocking it
    steps aside; that is m12's errand), and the hole its thief left in the back
    wall (the interior warp (4,1)) drops the player into the fenced yard behind
    the houses. From there the path runs south through the corridor at
    x = 35..40, into the pocket at rows 18-19 and down the fenced lane
    (x = 39, 40) onto the city's south strip, which is Route 5's own approach.

    That is why the cut tree at (26,32) is only the *shortcut* — the one the
    ticket's own Slowbro/Lass pair (moved to (26,31)/(27,31) while the ticket
    is unset) keeps the player off. M788 read that tree tile as the city's only
    passage south and held this leg as blocked; the house's hole was the way
    the retail route takes."""
    g.nav_to(30, 12, tries=900)
    enter_warp(g, (30, 11), "up", expect_map="CeruleanCity_House2")
    g.nav_to(4, 2, tries=400)
    enter_warp(g, (4, 1), "up", expect_map="CeruleanCity")
    g.nav_to(29, 38, tries=1500)
    for _ in range(6):
        if g.st()["map"] != "CeruleanCity":
            break
        g.face("down")
        g.d.press("down")
        g.step(24)
        g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "Route5",
            f"Cerulean's south exit never reached Route 5: {g.pos()}")
    return g.st()


def m13_underground_to_route6(g):
    """Route 5's Underground Path under Saffron onto Route 6: the north
    entrance's door (31,31), the tunnel, the south entrance, out onto Route 6
    (whose own north entrance is the Saffron gate, not this one)."""
    g.nav_to(31, 32, tries=400)
    enter_warp(g, (31, 31), "up", expect_map="UndergroundPath_NorthEntrance")
    g.nav_to(7, 5, tries=200)
    enter_warp(g, (7, 4), "up", expect_map="UndergroundPath_NorthSouthTunnel")
    g.nav_to(3, 59, tries=1200)
    enter_warp(g, (3, 60), "down", expect_map="UndergroundPath_SouthEntrance")
    g.nav_to(6, 7, tries=200)
    enter_warp(g, (6, 8), "down", expect_map="Route6")
    return g.st()


def m13_vermilion_to_captain(g):
    """Route 6's south edge into Vermilion, the harbour's gangway ticket row
    (M785), the ship's own rival row on 2F (M782) and the captain's HM01."""
    if g.st()["map"] != "VermilionCity":
        cross(g, (12, 38), "down", "VermilionCity")
    # The harbor's own Center first (15,6): the rival's battle is the leg's only
    # real fight, and a healed party is what the walk is for.
    heal_at_center(g, (15, 6), "up", "VermilionCity_PokemonCenter_1F", stand=(7, 4))
    leave_center(g)
    g.nav_to(22, 32, tries=600)
    # The harbour's own row: stepping onto (22,33) runs the ferry sailor's
    # scene (`VermilionCity_EventScript_CheckTicketLeft`: lockall, the ask, the
    # flashed S.S. TICKET, `setvar VAR_VERMILION_CITY_TICKET_CHECK_TRIGGER, 1`,
    # releaseall) — M785 put it on the compiled trigger table.
    g.face("down")
    g.d.press("down")
    g.step(24)
    page_scene(g, 900)
    st = g.st()
    require(st["mode"] == "overworld", f"the ticket row held us: {st['mode']}")
    require(st.get("locked") is False, "the ticket scene never released the field")
    # …and one more step south lands on the pier's warp tiles (22..24, 34).
    for _ in range(3):
        if g.st()["map"] == "SSAnne_Exterior":
            break
        g.face("down")
        g.d.press("down")
        g.step(24)
        g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "SSAnne_Exterior",
            f"the gangway never came: {g.pos()}")
    # aboard: the exterior deck (32,14) down into 1F, then the 2F corridor.
    g.nav_to(32, 12, tries=300)
    enter_warp(g, (32, 14), "down", expect_map="SSAnne_1F_Corridor")
    # The corridor's own staircase ((3,8), a warp tile the planner will not
    # walk onto by itself) up to 2F.
    enter_warp(g, (3, 8), "up", expect_map="SSAnne_2F_Corridor")
    # The ship's own rival row: stepping onto (30,6) while
    # `VAR_MAP_SCENE_S_S_ANNE_2F_CORRIDOR` is 0 locks the field, walks BLUE in
    # and challenges (`trainerbattle_no_intro` on the starter's own team). He
    # stands in front of the captain's door, so the row has to be played out —
    # his own script leaves again (`removeobject`, the scene var to 1).
    # The row may already fire while the walk plans through (30,6), so the
    # trainer count is read *before* the walk and the post-condition below can
    # still prove that his battle landed.
    trainers0 = g.st()["trainers"]
    g.nav_to(30, 5, tries=400)
    if not (g.st().get("locked") or g.st().get("script")):
        g.face("down")
        g.d.press("down")
    for _ in range(90):     # the row's own lead-in: playse, two delays, the walk-in
        if g.st().get("script") or g.st()["mode"] != "overworld":
            break
        g.step(2)
    for _ in range(1200):
        st = g.st()
        if st["mode"] == "dialog":
            g.interact()
            continue
        if g.in_battle_chain(st):
            b = g.battle_state()
            if not b:
                g.wait("battle", 600, must=False)
                continue
            print(f"  [ship] {b.get('foe')} L{b.get('foe_lv')} "
                  f"(our {b.get('hp')}/{b.get('max')})", flush=True)
            fight(g, moves=["EMBER", "QUICK_ATTACK"], item="POTION", floor=0.6,
                  max_iters=6000)
            continue
        if st["mode"] == "overworld" and not st.get("locked") and not st.get("script"):
            break
        g.step(2)
    for _ in range(600):
        st = g.st()
        if not (st.get("script") or st.get("locked") or st["mode"] == "dialog"):
            break
        clear_prompts(g)
        g.step(4)
    st = g.st()
    require(st["trainers"] > trainers0,
            f"the ship rival's battle never landed: {g.pos()} trainers={st['trainers']}")
    require(st["map"] == "SSAnne_2F_Corridor", f"off the ship's 2F: {g.pos()}")
    g.nav_to(30, 3, tries=300)
    enter_warp(g, (30, 2), "up", expect_map="SSAnne_CaptainsOffice")
    g.nav_to(5, 5, tries=200)
    g.face("up")
    g.d.press("a")
    g.step(10)
    page_scene(g, 900)
    st = g.st()
    require(g.bag_count("HM01") >= 1, f"the captain's HM01 never came: {st['bag']}")
    return st


def m13_captain_hm01(g, ev):
    """The S.S. ANNE and HM01 CUT: Cerulean's own way south (the burgled
    house's hole — see `m13_cerulean_south_lane`), Route 5's Underground Path
    under Saffron, Route 6 into Vermilion, then the ship: the gangway's ticket
    row, the 2F rival's battle and the captain's HM01."""

    def back_to_cerulean():
        """Walk back to the city from the cottage (or from wherever a whiteout
        dropped the party) — each hop is idempotent."""
        for _ in range(5):
            m = g.st()["map"]
            if m == "CeruleanCity":
                return
            if m == "CeruleanCity_PokemonCenter_1F":
                leave_center(g)
            elif m == "Route25_SeaCottage":
                g.nav_to(7, 8, tries=300)
                enter_warp(g, (7, 9), "down", expect_map="Route25")
            elif m == "Route25":
                cross(g, (2, 7), "left", "Route24")
            elif m == "Route24":
                route24_to_cerulean(g)
            else:
                raise AssertionError(f"m13 cannot reach Cerulean from {g.pos()}")
        raise AssertionError(f"m13 never reached Cerulean: {g.pos()}")

    # The ship's leg is the only fight on the way; a loss anywhere drops the
    # party at the last armed Center, and the walk replans from there.
    attempts = 3
    st = None
    for attempt in range(1, attempts + 1):
        try:
            m = g.st()["map"]
            if m in ("VermilionCity", "VermilionCity_PokemonCenter_1F",
                     "SSAnne_Exterior", "SSAnne_1F_Corridor",
                     "SSAnne_2F_Corridor", "SSAnne_CaptainsOffice"):
                st = m13_vermilion_to_captain(g)
            else:
                back_to_cerulean()
                cerulean_center(g)      # heals and hands the player back outside
                m13_cerulean_south_lane(g)
                m13_underground_to_route6(g)
                st = m13_vermilion_to_captain(g)
            break
        except Whiteout as e:
            if attempt == attempts:
                raise
            print(f"  [ship] attempt {attempt}/{attempts}: {e}", flush=True)
    require(st is not None and g.bag_count("HM01") >= 1,
            f"the captain's HM01 never came: {g.st()['bag']}")
    ev("m13", st)


def m10_cascade(g, ev, resume=None):
    """The Cascade Badge: Misty's Cerulean Gym.

    The party's fire lead cannot fight water, and m11 has just opened the one
    reachable grass north of the city, so the leg plays the way a player does:
    catch an ODDISH on Route 24's grass, make it the lead and level it to
    L16 (ABSORB is grass — 2× on water and it drains; a caught mon keeps it as
    the first move because the level-up teaches are declined), then take the
    room: Diana's GOLDEEN (sight across the aisle), Luis's HORSEA + SHELLDER,
    then Misty's STARYU L18 + STARMIE L21 (with her SUPER_POTION).

    M1025 cuts it at the errand's own edges (`SUB_BOUNDARIES`): the kit, the
    catch, the walk's one-level step and the finish at L16, with the gym as
    the tail.  The
    walk is the leg's expensive half (the grass is walked through, not around:
    M1024 measured this leg at 799 s), so the level the answer is asked for at
    each edge (`grind_lead`'s target) is the cut, not the number of battles."""
    patch = ((3, 20), (4, 30))

    def back_to_route24(_g=None):
        cerulean_to_route24(g)

    def top_up(_g=None):
        route24_to_cerulean(g)
        cerulean_center(g)
        cerulean_to_route24(g)

    def restock():
        """The market run the catch errand makes when its balls are gone (the
        same shape as m11's: Cerulean's counter and back to Route 24)."""
        route24_to_cerulean(g)
        cerulean_mart(g, potions=0, balls=6)
        cerulean_to_route24(g)

    def find_answer():
        """The answer's own party row, by species: the leg's own walk leaves it
        in the last row, and a segment booting at one of the sub-boundaries
        reads it off the archive instead.  A party without it means the archive
        under this boundary is not the one this edge's own state carries (an
        earlier leg's save, say) — the leg says so instead of walking a gym
        fight it cannot win."""
        row = next((i for i, m in enumerate(g.st()["party"])
                    if m["sp"] == "ODDISH"), None)
        require(row is not None,
                f"no ODDISH in the party at {g.pos()} ({[m['sp'] for m in g.st()['party']]}) "
                f"— this boundary's checkpoint should carry the Route 24 catch")
        return row

    def lead_the_answer():
        # The answer leads for its own full exp share: `party_lead` computes the
        # party menu's SWITCH row from the mon's field moves (SWEET_SCENT counts),
        # so a caught ODDISH can be moved up after all.
        if g.st()["party"][0]["sp"] != "ODDISH":
            g.party_lead(find_answer())
        require(g.st()["party"][0]["sp"] == "ODDISH",
                f"the Oddish did not take the lead: {g.st()['party'][0]}")

    def kit_run():
        cerulean_center(g)
        cerulean_mart(g, potions=4, balls=6)
        cerulean_to_route24(g)
        at_boundary(g, "m10a_kit")

    def catch_answer():
        oddish = catch_partner(g, patch=patch, map_name="Route24",
                               species="ODDISH", run_from_others=True, balls=4,
                               heal=top_up, route_back=back_to_route24, tries=90,
                               restock=restock)
        print(f"  [gym] caught {oddish['sp']} L{oddish['lv']} ({oddish['moves']})",
              flush=True)
        at_boundary(g, "m10b_caught")

    def grind_one_more():
        """The cut between the catch and the gym: one level further than the
        answer's own.  The target is read off the answer, not a constant — the
        catch's level is the dice's (L12..L15 on this grass), and the edge has to
        be a state the catch's own archive is *not*, or the boundary is a copy of
        the one before it (M1025's first capture died on exactly that: the ODDISH
        came out of the grass at L14, the walk was a no-op, and the two saves
        were the same size)."""
        lead_the_answer()
        target = g.st()["party"][0]["lv"] + 1
        battles = grind_lead(g, target=target, patch=patch, map_name="Route24",
                             recover=back_to_route24, heal=top_up, max_battles=45,
                             item="POTION", avoid_grass=False)
        print(f"  [gym] ODDISH L{g.st()['party'][0]['lv']} after {battles} "
              f"battles (party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in g.st()['party']]})",
              flush=True)
        at_boundary(g, "m10c_grind")

    def grind_to_16():
        lead_the_answer()
        battles = grind_lead(g, target=16, patch=patch, map_name="Route24",
                             recover=back_to_route24, heal=top_up, max_battles=45,
                             item="POTION", avoid_grass=False)
        lead = g.st()["party"][0]
        require(lead["sp"] == "ODDISH" and lead["lv"] >= 16,
                f"the gym answer ended at {lead['sp']} L{lead['lv']} after "
                f"{battles} battles")
        require("ABSORB" in lead["moves"], f"ABSORB is gone: {lead['moves']}")
        print(f"  [gym] {lead['sp']} L{lead['lv']} ready ({battles} battles, "
              f"party {[(m['sp'], m['lv'], m['hp']) for m in g.st()['party']]}, "
              f"bag {g.st()['bag']})", flush=True)
        route24_to_cerulean(g)
        at_boundary(g, "m10d_ready")

    for part in leg_parts(resume, [("m10a_kit", kit_run),
                                   ("m10b_caught", catch_answer),
                                   ("m10c_grind", grind_one_more),
                                   ("m10d_ready", grind_to_16)], "m10_cascade"):
        part()

    attempts = 4
    for attempt in range(1, attempts + 1):
        try:
            cerulean_center(g)
            oslot = next(i for i, m in enumerate(g.st()["party"])
                         if m["sp"] == "ODDISH")
            gym_enter(g)
            swapped = False
            for _ in range(8):
                st = g.st()
                if "FLAG_BADGE02_GET" in st["flags"]:
                    break
                if g.in_battle_chain(st):
                    b = g.battle_state()
                    if not b:
                        g.wait("battle", 600, must=False)
                        continue
                    print(f"  [gym] {b.get('trainer')}: {b.get('foe')} "
                          f"L{b.get('foe_lv')} (our {b.get('hp')}/{b.get('max')})",
                          flush=True)
                    # the water answer takes the fight: switch it in on the
                    # first turn (it resists the water, so the free hit is
                    # cheap) and then Absorb
                    if (not swapped and b.get("phase") == "menu"
                            and g.st()["party"][oslot]["hp"] > 0):
                        try:
                            g.switch_in(oslot)
                            swapped = True
                        except AssertionError as e:
                            print(f"  [gym] switch: {e}", flush=True)
                    fight(g, moves=["ABSORB"], item="POTION", floor=0.6,
                          max_iters=6000)
                    continue
                if st["mode"] == "dialog":
                    g.interact()
                    continue
                if clear_prompts(g):
                    continue
                # The room is a pool with a walkway: the aisle runs up the
                # west lane to Diana's row and then to Misty at (8,6). BFS
                # finds it; her sight fires on the way in and a sight battle
                # locks the facing, so the walk and the talk are separate
                # turns (turning while the lock is on fails).
                if (g.st()["x"], g.st()["y"]) != (8, 7):
                    g.nav_to(8, 7, tries=200)
                    continue
                try:
                    g.face("up")
                except AssertionError:
                    # the sight battle is still resolving: the next turn
                    # picks it up at the top of the loop
                    continue
                g.d.press("a")
                g.step(10)
            st = g.st()
            if "FLAG_BADGE02_GET" in st["flags"]:
                print(f"  [gym] the badge on attempt {attempt}", flush=True)
                break
            if attempt == attempts:
                raise AssertionError(f"the badge never came: {g.pos()} flags "
                                     f"{[f for f in st['flags'] if 'BADGE' in f]}")
            print(f"  [gym] attempt {attempt}/{attempts} ended at {g.pos()} — "
                  f"back to the Center", flush=True)
        except Whiteout as e:
            if attempt == attempts:
                raise
            print(f"  [gym] attempt {attempt}/{attempts}: {e}", flush=True)
    # The badge lands inside `…_MistyDefeated`, which runs straight on into
    # `…_GiveTM03` (the badge explanation, then the TM itself): the boxes are
    # paged out before the flags are read, or the TM never arrives.
    page_scene(g)
    st = g.st()
    require("FLAG_BADGE02_GET" in st["flags"], "FLAG_BADGE02_GET (Cascade Badge)")
    require("FLAG_DEFEATED_MISTY" in st["flags"], "FLAG_DEFEATED_MISTY")
    require("FLAG_GOT_TM03_FROM_MISTY" in st["flags"], "the TM03 hand-over")
    require(g.bag_count("TM03") == 1, f"TM03 in the bag: {st['bag']}")
    require("FLAG_BADGE01_GET" in st["flags"], "the Boulder Badge still stands")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 2,
            f"two badges: {[f for f in st['flags'] if 'BADGE' in f]}")
    ev("m10", st)


# ── M1016: the Thunder Badge (m14) ──────────────────────────────────
#
# m13 leaves the player on the S.S. ANNE's captain deck with HM01 and two
# badges; Vermilion City is right there, and its gym is the next milestone the
# game itself puts in reach. It is **not** a walk-up, though: the gym's whole
# south-west pocket of the city (rows 25-28, x 8..19 — the gym door, its east
# lawn and nothing else) is walled off by the city's lay wall and pond except
# for the one-tile gap at (19,24) — where `VermilionCity`'s own object event
# stands: `OBJ_EVENT_GFX_CUT_TREE`, `FLAG_TEMP_12`. So the leg is:
#
#   off the ship (the departure scene the captain's HM01 arms)
#   -> the harbour's Center for the heal -> the mart for the gym run's bottle
#   -> **teach HM01 and cut that tree** (the playthrough's first real field
#      move: m13's HM01 and m10's Cascade Badge, cashed in a leg later)
#   -> the gym's trash-can locks and LT. SURGE.
#
# The tree's own `FLAG_TEMP_12` is a *temp* flag, so every map load of
# VermilionCity grows it back (M567's `ClearTempFieldEventData`): the cut is
# part of entering the gym pocket, not a one-off.

# The city's cut tree: `data/maps/VermilionCity/map.json`'s own object event.
VERMILION_TREE = (19, 24)

# `SetVermilionTrashCans` (src/field_specials.c:552-605) reads the room's
# fifteen cans off a 5x3 grid — can `n` at (1 + 2*((n-1) % 5), 10 + 2*((n-1)/5))
# — which is exactly where the map's own `sign` bg_events sit
# (VermilionCity_Gym/events.json). The aisle under each row (y + 1) is open
# floor, so a player reads a can by standing there and pressing A.
GYM_CANS = {n: (1 + 2 * ((n - 1) % 5), 10 + 2 * ((n - 1) // 5))
            for n in range(1, 16)}
# The same function's neighbour table: SWITCH2 is always one *grid* step from
# SWITCH1 (±1 within a row, ±5 between rows) and the wrap-around steps (5 -> 6,
# 1 -> above the grid) are never drawn. A player learns the same rule from the
# two cans the switch first tells them about.
CAN_STEPS = {1: (1, 5), 2: (1, 5, -1), 3: (1, 5, -1), 4: (1, 5, -1),
             5: (5, -1), 6: (-5, 1, 5), 7: (-5, 1, 5, -1), 8: (-5, 1, 5, -1),
             9: (-5, 1, 5, -1), 10: (-5, 5, -1), 11: (-5, 1),
             12: (-5, 1, -1), 13: (-5, 1, -1), 14: (-5, 1, -1), 15: (-5, -1)}

# The two lock messages and the reset (`VermilionCity_Gym_Text_*`).
CAN_FIRST = "The first electric lock opened!"
CAN_SECOND = "The second electric lock opened!"
CAN_RESET = "The electric locks were reset!"

# The harbour's mart sells SUPER_POTION, not POTION (its own shelf, see
# `vermilion_mart`): the gym leg marches on the stronger bottle.
GYM_POTION = "SUPER_POTION"


def can_stand_tiles(g, x, y):
    """The tiles a can at (x, y) can be read from: its four neighbours, minus
    the ones a trainer stands on. The can's script rides its own metatile, so a
    player may face it from **any** side (verified in the gym, M1024) — which
    matters, because Vermilion's `Dwayne` stands on can 10's south tile: the old
    "always stand below" walk burned nav_to's 240 replans there the first time
    the dice put the first lock under can 5, whose only neighbour is can 10."""
    npc = {(n["x"], n["y"]) for n in g.d.npcs()}
    return [((x + dx, y + dy), direction)
            for dx, dy, direction in ((0, 1, "up"), (0, -1, "down"),
                                      (1, 0, "left"), (-1, 0, "right"))
            if (x + dx, y + dy) not in npc]


def read_gym_can(g, n, item=GYM_POTION):
    """Read trash can `n` the way the room has it: stand on a free neighbour,
    face it and press A. Returns the box's text; an empty answer (the press
    landed while the field still held it) is retried once, because the caller's
    own scan cannot tell it from a can that said nothing."""
    x, y = GYM_CANS[n]
    for attempt in range(2):
        for (tx, ty), direction in can_stand_tiles(g, x, y):
            try:
                g.nav_to(tx, ty, tries=60, item=item)
            except AssertionError as e:
                # A side can be walled off or taken by a body the NPC list does
                # not carry yet: the next one is the same read.
                print(f"  [gym] can {n}: {e}", flush=True)
                continue
            g.face(direction)
            g.d.press("a")
            g.step(8)
            text = page_scene(g, 300)
            if text:
                return text
            print(f"  [gym] can {n} said nothing from {(tx, ty)} "
                  f"(attempt {attempt + 1})", flush=True)
    return ""


def solve_gym_puzzle(g, item=GYM_POTION, rounds=10):
    """Open the room's two electric locks the way a player does: read the cans
    until one holds the first switch, then try that can's grid neighbours. A
    wrong neighbour resets the locks *and re-rolls the pair*
    (`…_EventScript_TrySwitchTwo` -> `special SetVermilionTrashCans`), so the
    scan starts over. Returns (first, second, rounds_used)."""
    for attempt in range(1, rounds + 1):
        first = None
        for n in range(1, 16):
            text = read_gym_can(g, n, item)
            if CAN_FIRST in text:
                first = n
                break
            # A "…were reset" line here is a half-open board left by an
            # earlier pass (a whiteout's own temp flags): the scan just keeps
            # reading. A "second lock" line cannot appear before the first one
            # did (the script gates on `FOUND_FIRST_SWITCH`).
            require(CAN_SECOND not in text,
                    f"can {n} opened the second lock before the first: {text!r}")
        require(first is not None, "no can in the room held the first lock")
        print(f"  [gym] the first lock is under can {first} "
              f"(round {attempt}/{rounds})", flush=True)
        for step in CAN_STEPS[first]:
            text = read_gym_can(g, first + step, item)
            if CAN_SECOND in text:
                return first, first + step, attempt
            require(CAN_RESET in text,
                    f"can {first + step} answered neither way: {text!r}")
            print(f"  [gym] can {first + step} was a dud — the locks reset",
                  flush=True)
            break
    raise AssertionError(f"the trash-can locks never opened in {rounds} rounds")


def leave_ss_anne(g, item=GYM_POTION):
    """The way out of the S.S. ANNE: the captain's stairs (3,7), the 2F
    corridor's staircase down (2,2), the 1F corridor's deck door (19,1) — and
    then the deck's own frame table: `SSAnne_Exterior_OnFrame` holds the field
    while the hull slides out (`special DoSSAnneDepartureCutscene`,
    `VAR_MAP_SCENE_VERMILION_CITY` 1), removes the ship and warps the player
    down to the pier at (23,34). The ship never comes back."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "VermilionCity":
            return g.st()
        if m == "SSAnne_CaptainsOffice":
            enter_warp(g, (3, 7), "up", expect_map="SSAnne_2F_Corridor")
        elif m == "SSAnne_2F_Corridor":
            g.nav_to(2, 3, tries=300, item=item)
            enter_warp(g, (2, 2), "up", expect_map="SSAnne_1F_Corridor")
        elif m == "SSAnne_1F_Corridor":
            g.nav_to(19, 2, tries=400, item=item)
            enter_warp(g, (19, 1), "up", expect_map="SSAnne_Exterior")
        elif m == "SSAnne_Exterior":
            # The departure is the map's own scene: it walks the player down,
            # slides the hull, and warps them to the pier. Nothing to press —
            # only the wait (the scene's boxes, if any, page out on A).
            for _ in range(600):
                if g.st()["map"] == "VermilionCity":
                    return g.st()
                clear_prompts(g)
                g.step(8)
            raise AssertionError(f"the S.S. ANNE never left: {g.pos()}")
        else:
            raise AssertionError(f"m14 cannot leave the ship from {g.pos()}")
    raise AssertionError(f"still aboard the S.S. ANNE: {g.pos()}")


def vermilion_mart(g, potions=4, balls=0, repels=0, antidotes=0):
    """Vermilion's own counter ((29,17) on the city map): in the door, up to
    the clerk, `potions` (and whatever balls the purse affords), back out. The
    same errand `buy_potions` runs in Pewter, on the same generic mart layout
    (clerk (2,3), the aisle under the counter at (2,5)) — but this is the
    harbour's *later* stock: its shelf is POKE_BALL / SUPER_POTION / ANTIDOTE /
    PARALYZE_HEAL / AWAKENING / ICE_HEAL / REPEL, so the gym run's potions are
    SUPER_POTIONs (a plain POTION is not sold here at all). `repels` are the
    shelf's own REPELs: m15 stocks the road and the cave kit here, the last
    town with a shelf before Route 9."""
    g.nav_to(29, 18, tries=300)
    g.face("up")
    g.d.press("up")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "VermilionCity_Mart", f"the mart door: {g.pos()}")
    g.nav_to(2, 5, tries=60)
    g.face("up")
    g.d.press("a")
    g.step(8)
    g.wait("shop_open", 600)
    money = g.st()["money"]
    # the cave kit first, the bottles with what is left (a short purse must not
    # leave the tunnel without a REPEL)
    n = min(repels, money // item_price("REPEL"))
    if n:
        g.shop_buy("REPEL", n)
        money -= n * item_price("REPEL")
    n = min(antidotes, money // item_price("ANTIDOTE"))
    if n:
        g.shop_buy("ANTIDOTE", n)
        money -= n * item_price("ANTIDOTE")
    n = min(potions, money // item_price("SUPER_POTION"))
    if n:
        g.shop_buy("SUPER_POTION", n)
        money -= n * item_price("SUPER_POTION")
    n = min(balls, money // item_price("POKE_BALL"))
    if n:
        g.shop_buy("POKE_BALL", n)
    for _ in range(6):
        if g.st()["mode"] == "overworld":
            break
        if g.st()["mode"] == "dialog":
            g.interact()
        else:
            g.d.press("b")
            g.step(6)
    require(g.st()["mode"] == "overworld", f"still in the shop: {g.st()['mode']}")
    require(g.bag_count("SUPER_POTION") >= potions,
            f"the potions did not reach the bag: {g.st()['bag']}")
    g.nav_to(4, 6, tries=60)
    g.face("down")
    g.d.press("down")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "VermilionCity", f"the mart exit: {g.pos()}")


def pick_field_move(g, move, slot=0, tries=60):
    """START -> POKéMON -> the party page -> member `slot` -> its action window
    -> the `move` row -> A: the ROM's own field-move list
    (`SetPartyMonFieldSelectionActions`: SUMMARY first, then the member's field
    moves in slot order). The same walk the content regression's party-page
    cases use; m14 needs it because using CUT on the city's tree is a party
    page pick, not a bag one."""
    for _ in range(tries):
        st = g.st()
        menu = st.get("menu") or {}
        state = menu.get("state")
        if state is None:
            if st["mode"] == "overworld":
                g.tap("start")
                g.step(8)
                continue
            if st["mode"] == "dialog":
                g.interact()
                continue
            raise AssertionError(f"the party page never opened: {st['mode']}")
        if state == "root":
            for _ in range(8):          # pin the cursor, then POKéMON (row 1)
                g.d.press("up")
                g.step(2)
            g.d.press("down")
            g.step(2)
            g.tap("a")
            g.step(6)
            continue
        if state == "party":
            for _ in range(8):          # pin to the lead, then walk to `slot`
                g.d.press("up")
                g.step(2)
            for _ in range(slot):
                g.d.press("down")
                g.step(2)
            g.tap("a")                  # the member's action window
            g.step(6)
            continue
        if state == "other":
            mon = st["party"][slot]
            rows = ["SUMMARY"] + [m for m in mon["moves"] if m in FIELD_MOVES]
            require(move in rows, f"{mon['sp']} has no {move} row: {rows}")
            want = rows.index(move)
            for _ in range(8):          # pin, then walk to the row
                g.d.press("up")
                g.step(2)
            for _ in range(want):
                g.d.press("down")
                g.step(2)
            g.tap("a")
            g.step(6)
            return
        raise AssertionError(f"unexpected menu state {state}")
    raise AssertionError(f"the field-move row for {move} never came up")


def cut_tree(g, tile, item=GYM_POTION):
    """Fell the city's cut tree at `tile` and walk through the gap: stand on
    the side the player is on, face the tree, pick CUT in the party page
    (`EventScript_FldEffCut`: the badge gate, the "used CUT" line, the fall,
    the `removeobject`), wait the cutscene out and prove the tile opens.

    "The side the player is on" is read off the map, not off one axis: a walk
    that stopped a lane away has the tree itself between its two vertical
    sides — Celadon's (40,35) is the *only* floor between the gym's pocket and
    the mansion's (the row-33 ledges are one-way), and the y-coordinate read
    alone sent M1033's walk to the far side, where `nav_to` could never arrive
    (the tree was the way there).  The candidates go in the player's own
    direction first, then the opposite one, then the two sideways stands."""
    x, y = tile
    near = ((x, y - 1), "down") if g.st()["y"] < y else ((x, y + 1), "up")
    far = ((x, y + 1), "up") if near == ((x, y - 1), "down") else ((x, y - 1), "down")
    sides = [near, far, ((x - 1, y), "right"), ((x + 1, y), "left")]
    stand, direction = next((s for s in sides if reachable(g, s[0], npcs=True)),
                            near)
    g.nav_to(*stand, tries=400, item=item)
    g.face(direction)
    pick_field_move(g, "CUT")
    for _ in range(300):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            break
        if st["mode"] == "dialog":
            g.interact()
            continue
        g.step(4)
    require(g.npc_at(x, y) is None, f"the tree still stands at {tile}")
    g.d.press(direction)
    g.step(24)
    require((g.st()["x"], g.st()["y"]) == (x, y),
            f"the felled tree still blocks: {g.pos()}")


def vermilion_gym_enter(g, tries=8):
    """Vermilion Gym's door ((14,25) on the city map) — the same shape as
    Cerulean's `gym_enter`, with the harbour's own tiles."""
    for _ in range(tries):
        m = g.st()["map"]
        if m == "VermilionCity_Gym":
            return g.st()
        if m == "VermilionCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "VermilionCity":
            g.nav_to(14, 26, tries=400, item=GYM_POTION)
            g.face("up")
            g.d.press("up")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"cannot reach Vermilion Gym from {g.pos()}")
    raise AssertionError(f"the gym approach failed at {g.pos()}")


def m14_thunder_badge(g, ev):
    """The Thunder Badge: LT. SURGE in Vermilion's own gym.

    The leg picks up exactly where m13 left the player — on the ship with
    HM01 — so its first moves are the ones a player makes there: off the ship
    (which also plays the departure scene, armed by the captain's HM01), down
    the pier, the harbour's own Center for the heal, the mart for the gym
    run's bottle, **HM01 taught and the city's cut tree felled** (the gym's
    pocket of the city is sealed by that one tree — see the block comment
    above), and then the room itself: the fifteen cans hide two electric
    locks, three trainers stand among them, and SURGE waits behind the beams
    with a VOLTORB L21, a PIKACHU L18 and a RAICHU L24 (with a SUPER_POTION
    and a FULL HEAL)."""
    leave_ss_anne(g)
    print(f"  [gym] ashore at {g.pos()} — money {g.st()['money']}, "
          f"party {[(m['sp'], m['lv'], m['hp']) for m in g.st()['party']]}",
          flush=True)
    restocked = False
    attempts = 4
    st = None
    for attempt in range(1, attempts + 1):
        try:
            heal_at_center(g, (15, 6), "up", "VermilionCity_PokemonCenter_1F",
                           stand=(7, 4))
            leave_center(g)
            if not restocked:
                vermilion_mart(g, potions=4)
                restocked = True
                print(f"  [gym] restocked: bag {g.st()['bag']}, "
                      f"money {g.st()['money']}", flush=True)
                # HM01 is m13's prize and the tree is its first errand. The
                # lead's GROWL (slot 1) is what goes: a gym of special
                # attackers has no use for it, and EMBER/SCRATCH/METAL_CLAW
                # stay.
                mon = g.st()["party"][0]
                moves = g.teach_machine("HM01", slot=0, forget=1)
                print(f"  [gym] HM01 taught {mon['sp']}: "
                      f"{mon['moves']} -> {moves}", flush=True)
            # `FLAG_TEMP_12` makes the tree grow back on every map load, so the
            # cut belongs to each attempt's walk, not to the restock.
            cut_tree(g, VERMILION_TREE)
            vermilion_gym_enter(g)
            if "FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES" not in g.st()["flags"]:
                first, second, rounds = solve_gym_puzzle(g)
                print(f"  [gym] the locks opened: cans {first} -> {second} "
                      f"({rounds} round(s))", flush=True)
            # SURGE's room, past the beams' one open tile at x = 5. The walk up
            # crosses the three trainers' sight lines (TUCKER looks down the
            # row at (7,8)), so the loop plays whatever it meets.
            for _ in range(14):
                st = g.st()
                if "FLAG_BADGE03_GET" in st["flags"]:
                    break
                if g.in_battle_chain(st):
                    b = g.battle_state()
                    if not b:
                        g.wait("battle", 600, must=False)
                        continue
                    print(f"  [gym] {b.get('trainer') or 'wild'}: {b.get('foe')} "
                          f"L{b.get('foe_lv')} (our {b.get('hp')}/{b.get('max')})",
                          flush=True)
                    fight(g, moves=["EMBER"], item=GYM_POTION, floor=0.6,
                          max_iters=6000)
                    continue
                if clear_prompts(g):
                    continue
                if (g.st()["x"], g.st()["y"]) != (5, 3):
                    g.nav_to(5, 3, tries=400, item=GYM_POTION)
                    continue
                try:
                    g.face("up")
                except AssertionError:
                    continue
                g.d.press("a")
                g.step(10)
            st = g.st()
            if "FLAG_BADGE03_GET" in st["flags"]:
                print(f"  [gym] the badge on attempt {attempt}", flush=True)
                break
            if attempt == attempts:
                raise AssertionError(f"the Thunder Badge never came: {g.pos()} "
                                     f"flags {[f for f in st['flags'] if 'BADGE' in f]}")
            print(f"  [gym] attempt {attempt}/{attempts} ended at {g.pos()} — "
                  f"back to the Center", flush=True)
        except Whiteout as e:
            if attempt == attempts:
                raise
            print(f"  [gym] attempt {attempt}/{attempts}: {e}", flush=True)
    # The badge lands inside `…_EventScript_DefeatedLtSurge`, which runs
    # straight on into `…_GiveTM34` (the explanation, the TM, its own
    # explanation): page the boxes out before reading the flags, or the TM
    # hand-over is still standing.
    page_scene(g)
    st = g.st()
    require(st["map"] == "VermilionCity_Gym", f"off the gym floor: {g.pos()}")
    require("FLAG_DEFEATED_LT_SURGE" in st["flags"], "FLAG_DEFEATED_LT_SURGE")
    require("FLAG_BADGE03_GET" in st["flags"], "FLAG_BADGE03_GET (Thunder Badge)")
    require("FLAG_GOT_TM34_FROM_SURGE" in st["flags"], "the TM34 hand-over")
    require(g.bag_count("TM34") == 1, f"TM34 in the bag: {st['bag']}")
    require("FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES" in st["flags"],
            "the gym's own lock flag (both electric locks opened)")
    require("FLAG_BADGE01_GET" in st["flags"]
            and "FLAG_BADGE02_GET" in st["flags"],
            "the Boulder and Cascade Badges still stand")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 3,
            f"three badges: {[f for f in st['flags'] if 'BADGE' in f]}")
    print(f"  [gym] the Thunder Badge: {st['money']} money, bag {st['bag']}, "
          f"trainers {st['trainers']}, "
          f"party {[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    ev("m14", st)


# ── m15 / m16: the road to Celadon ──────────────────────────────────────
#
# Three badges open the east. Cerulean's east edge walks onto Route 9, Route
# 9's ledge country drops onto Route 10, Route 10's two cave doors bracket
# Rock Tunnel (1F <-> B1F <-> 1F through four ladder pairs), and its south
# mouth lands on Lavender Town. That is the only road to Celadon: Saffron's
# four gates are shut until the tea, so the west way in is Route 7's own
# Underground Path (Lavender -> Route 8 -> tunnel -> Route 7 -> Celadon).
#
# Route 9 is drawn in ledge-connected pieces: `debug_map_snapshot` marks the
# ledges 'l' (M590) and the ROM's ledge rule is one-way — stand on the tile
# *above* the MB_JUMP_SOUTH, press down, land two tiles lower. The driver's
# BFS cannot see that edge, so the two hops below are walked by hand; both
# endpoints come off the decomp layout (`assets/maps/Route9/map.bin`: the
# ledge rows are 11 and 4): (11,10)->(11,12) leaves the city's own pocket,
# (64,3)->(64,5) drops into the east block that holds the Route 10 seam.
ROUTE9_HOPS = (((11, 10), (11, 12)), ((64, 3), (64, 5)))

# The road's own bottle. Both shelves this leg passes — the harbour's and
# Lavender's — sell SUPER_POTION and REPEL (Cerulean's adds the cheap POTION);
# the tunnel's L15-17 wilds and the road's grass are what the repels answer.
ROAD_POTION = "SUPER_POTION"


def reachable(g, goal, npcs=False):
    """Whether the driver's own BFS can walk to `goal` from where the player
    stands. The cave's halves are ladder-connected, so a "no path" here means
    the ladder is the next move — not that the goal tile is wrong. `npcs` adds
    the bodies the walkability grid cannot see (the cut trees are objects, not
    metatiles), which is how a "can I get there without felling this" question
    is asked."""
    try:
        blocked = {(n["x"], n["y"]) for n in g.d.npcs()} if npcs else set()
        g.bfs(g.grid(), g.pos()[1:], goal, True, blocked=blocked)
        return True
    except AssertionError:
        return False


def cut_if_blocking(g, tree, goal, item=ROAD_POTION):
    """Fell the map's own tree when it is the only floor between the player and
    `goal` — a player in that pocket does exactly this, and the tree's temporary
    flag means it is back on every map load, so the check rides each walk."""
    if g.npc_at(*tree) is None or reachable(g, goal, npcs=True):
        return False
    print(f"  [road] the {tree} tree is the only way to {goal} — cutting it",
          flush=True)
    cut_tree(g, tree, item=item)
    return True


def hop_ledge(g, launch, land, item=ROAD_POTION):
    """Jump a south-facing ledge the way a player does: stand on the launch
    tile (the tile above the `MB_JUMP_SOUTH`), face down, hold down, and prove
    the landing. The jump carries two tiles and the ledge tile itself is never
    walked; a wild encounter can fire on the landing tile, so the loop plays
    it and re-reads where the player stands."""
    for _ in range(6):
        if g.in_battle_chain():
            g.battle_loop(item=item, max_iters=6000)
            continue
        st = g.st()
        if (st["x"], st["y"]) == tuple(land):
            return st
        if st["mode"] == "dialog":
            g.interact()
            continue
        walk(g, *launch, tries=400, item=item)
        g.face("down")
        g.d.press("down")
        g.step(36)
        g.wait("control_ready", 600, must=False)
    raise AssertionError(
        f"the ledge from {launch} never landed at {land}: {g.pos()}")


def take_door(g, approach, direction, expect_map, item=ROAD_POTION, tries=4,
              elev_aware=False):
    """Step onto a door/standing-warp tile the way the map has it: walk to the
    approach tile, face the mouth, press, wait the fade out, and let the map
    change be the proof. Idempotent, so a whiteout ladder can call it again.

    The walk's last battle can leave a level-up "learn this move?" prompt up
    (the port's `PSS_MODE_SELECT_MOVE`): `face`'s presses go to the page and
    the turn never happens (M1033's re-capture: Rock Tunnel's own exit mouth,
    after 22 battles in the segment — byte-identical on the second run).  The
    prompt is *nested* pages (Select-Move inside the summary inside the party
    page — `game.rs`'s `dismiss_learn_prompt` backs it out with repeated B),
    so the walk backs out until the field answers, which is what a player
    does; the move is not learned, exactly as B means."""
    for _ in range(tries):
        if g.st()["map"] == expect_map:
            return step_off_warp(g)
        if g.in_battle_chain():
            g.battle_loop(item=item, max_iters=6000)
            continue
        st = g.st()
        if st["mode"] == "dialog":
            g.interact()
            continue
        # the approach is a real walk through the room: its trainers are the
        # cave's own, and they are fought with the leg's move pick (`walk`)
        walk(g, *approach, tries=500, item=item, elev_aware=elev_aware)
        for _ in range(12):
            if not clear_prompts(g):
                break
        # An arrow mat answers only the pad held its own way (`TryArrowWarp`,
        # src/field_control_avatar.c:826-853) while the *step* onto it is
        # ordinary floor (M1064: the Seafoam mouths are `MB_*_ARROW_WARP`).
        # So: step onto the mat the way the map has it, then offer each pad in
        # turn from the mat — and when a wrong pad walks the player off, the
        # next candidate re-walks the approach first.
        order = (direction,) + tuple(d for d in ("up", "down", "left", "right")
                                     if d != direction)
        for d in order:
            if g.st()["map"] == expect_map:
                break
            st = g.st()
            if (st["x"], st["y"]) != approach:
                walk(g, *approach, tries=300, item=item, elev_aware=elev_aware)
            g.face(direction)
            g.d.press(direction)
            g.step(24)
            g.wait("control_ready", 600, must=False)
            if g.st()["map"] == expect_map:
                break
            g.face(d)
            g.d.press(d)
            g.step(24)
            g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == expect_map,
            f"the {approach} mouth never reached {expect_map}: {g.pos()}")
    return g.st()


def take_item_ball(g, x, y, approach="up", item=ROAD_POTION):
    """Pick up the ball at (x, y): stand on the `approach` side, face it, press
    A, and page the ROM's own `finditem` scene out (`Std_FindItem` ->
    `EventScript_PickUpItem`, M745). The fanfare between the presses is a
    *delay*, not a box, so the loop idles; the caller checks the bag/flag.
    The four sides are the stand tile's own offsets (M1068: 4F's ELIXIR ball
    is only reachable from its east side — (12,12) is a wall)."""
    dx, dy = {"up": (0, 1), "down": (0, -1),
              "left": (1, 0), "right": (-1, 0)}[approach]
    walk(g, x + dx, y + dy, tries=500, item=item)
    g.face(approach)
    g.d.press("a")
    g.step(8)
    for _ in range(240):
        st = g.st()
        if st["mode"] == "dialog":
            g.interact()
            continue
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            return st
        g.step(4)
    raise AssertionError(f"the ball at ({x},{y}) never finished: {g.pos()}")


def spray_repel(g):
    """Spray when the bag has one and none is running. The port (like the ROM,
    `FieldUseFunc_Repel`) refuses a second one while the counter is up and does
    not consume it — M1010's m09 lesson; the state's `repel` is the counter.

    The cheapest bottle in the bag goes on first (M1055: the sea and the
    Seafoam crossing are long enough that a plain REPEL's 100 steps run out
    mid-crossing, and the cave's own encounter table is L20..35 — the legs
    before this one only ever carried REPEL, so their order does not move).

    The bag-page walk is retried: it reads the page while a scene is still
    settling now and then (the M1009 §5.3 transient — here the page listed only
    the first two item rows), and a repel is never worth failing a leg over. A
    spray that cannot land is reported and the walk goes on."""
    st = g.st()
    item = next((n for n in ("REPEL", "SUPER_REPEL", "MAX_REPEL")
                 if g.bag_count(n) > 0), None)
    if item is None or g.in_battle_chain() or st.get("repel"):
        return
    print(f"  [road] {item} up at {g.pos()} (bag {st['bag'][-4:]})", flush=True)
    for attempt in range(3):
        try:
            g.field_use_item(item)
            return
        except Whiteout:
            raise
        except AssertionError as e:
            g.step(12)
            st = g.st()
            if attempt == 2:
                print(f"  [road] the repel did not go on ({e}) — "
                      f"bag {st['bag']} repel {st.get('repel')} — walking on",
                      flush=True)


def step_off_warp(g, budget=60):
    """Doors put the player down on the door tile itself (the harbour gym's
    landing is Vermilion's (14,25)) and the door's own walk-out briefly reads
    as a tile *inside* the building's wall (14,23). The walkability grid calls
    both walls, so a `nav_to` planned from there reports "no path" with a '#'ed
    start. This waits the animation out and, if the player is still standing on
    the door, presses off it in the first direction the map accepts — what the
    ROM's door animation does for the eye."""
    for _ in range(budget):
        st = g.st()
        if st["mode"] == "dialog":
            g.interact()
            continue
        if st["mode"] == "menu":
            g.d.press("b")
            g.step(6)
            continue
        grid = g.grid()
        here = (0 <= st["x"] < grid["w"] and 0 <= st["y"] < grid["h"]
                and grid["grid"][st["y"]][st["x"]] not in "#lwa~")
        if here and not st.get("warp"):
            return st
        if st.get("warp"):
            g.step(6)
            continue
        # Press off in the direction that is actually *connected*: an arrival
        # tile can have a pocket for a neighbour, and the old fixed order
        # ("down" first) walked straight into one — the Tower's 2F staircase at
        # (4,10) has the west pocket below it and the open floor above it, so a
        # descent that pressed "down" was walled in with no walk back out
        # (M1083; the pocket's only exits are the staircase itself).  The
        # largest reachable component wins, which is the map's main floor for
        # every staircase and door pad the legs use.
        best = None
        for direction in ("up", "down", "left", "right"):
            dx, dy = {"up": (0, -1), "down": (0, 1), "left": (-1, 0),
                      "right": (1, 0)}[direction]
            nx, ny = st["x"] + dx, st["y"] + dy
            if not (0 <= nx < grid["w"] and 0 <= ny < grid["h"]):
                continue
            if grid["grid"][ny][nx] in "#lwa~":
                continue
            size = component_size(grid["grid"], (nx, ny))
            if best is None or size > best[0]:
                best = (size, direction)
        if best is not None:
            g.face(best[1])
            g.d.press(best[1])
            g.step(24)
            g.wait("control_ready", 600, must=False)
        else:
            g.step(8)
    return g.st()


def leave_vermilion_gym(g, item=GYM_POTION):
    """m14 leaves the player on the gym floor. The room's own exit row
    ((5,19), a standing warp) hands them back to the harbour city — on the
    door tile, inside the gym's own pocket of Vermilion. That pocket is sealed
    by the very (19,24) tree m14 felled before every attempt: its flag is
    `FLAG_TEMP_12`, and the map load this exit just did has grown it back
    (`ClearTempFieldEventData`). The walk out therefore ends with the tree's
    own second felling — the same step m14's ladder repeated, one leg later."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "VermilionCity":
            step_off_warp(g)
            if g.npc_at(*VERMILION_TREE) is not None:
                cut_tree(g, VERMILION_TREE, item=item)
            return g.st()
        if m == "VermilionCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "VermilionCity_Gym":
            g.nav_to(5, 18, tries=300, item=item)
            g.face("down")
            g.d.press("down")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"m15 cannot leave the gym from {g.pos()}")
    raise AssertionError(f"still on the gym floor: {g.pos()}")


def vermilion_to_route6(g, item=ROAD_POTION):
    """The harbour city's north lane ((22,0..6)) onto Route 6's south edge.
    m13 walked the seam the other way (`cross(..., (12,38), "down",
    "VermilionCity")`), so the landing here is Route 6 (12,39)."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "Route6":
            return g.st()
        if m == "VermilionCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "VermilionCity":
            walk(g, 22, 2, tries=500, item=item)
            for _ in range(3):
                if g.st()["map"] != "VermilionCity":
                    break
                g.face("up")
                g.d.press("up")
                g.step(24)
                g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"m15 cannot reach Route 6 from {g.pos()}")
    require(g.st()["map"] == "Route6", f"Route 6 never came: {g.pos()}")
    return g.st()


def road_underground_north(g, item=ROAD_POTION):
    """Route 6 -> the Underground Path -> Route 5: the south entrance's door
    (19,13), its stairwalk down to the tunnel's own (3,60), the corridor north
    to the (4,3) mouth, and out of the north entrance's (6,8) door onto
    Route 5 (31,32). Every branch is idempotent."""
    for _ in range(10):
        m = g.st()["map"]
        if m == "Route5":
            return g.st()
        if m == "Route6":
            take_door(g, (19, 14), "up", "UndergroundPath_SouthEntrance",
                      item=item)
        elif m == "UndergroundPath_SouthEntrance":
            take_door(g, (7, 5), "up", "UndergroundPath_NorthSouthTunnel",
                      item=item)
        elif m == "UndergroundPath_NorthSouthTunnel":
            take_door(g, (4, 4), "up", "UndergroundPath_NorthEntrance",
                      item=item)
        elif m == "UndergroundPath_NorthEntrance":
            take_door(g, (6, 7), "down", "Route5", item=item)
        else:
            raise AssertionError(f"m15 cannot cross the Path from {g.pos()}")
    raise AssertionError(f"the Underground Path never opened: {g.pos()}")


def cerulean_clear_tree(g, item=ROAD_POTION):
    """Cerulean's own (26,32) tree is the only ground link between the city's
    north half (the Center, the mart, Route 4) and its south strip (Route 5's
    yard, the x39,40 fence lane and Route 9): the BFS between them is exactly
    that one tile (m13's `m13_cerulean_south_lane` walked around it through the
    burgled house's hole, which is why its legs never felled it). The flag is
    `FLAG_TEMP_13`, so a map reload — the whiteout's trip to a Center and back
    — grows it again: the cut belongs to the walk, not to the leg's setup."""
    if g.npc_at(26, 32) is not None:
        cut_tree(g, (26, 32), item=item)


def route5_to_cerulean(g, item=ROAD_POTION):
    """Route 5 north into Cerulean: the door (31,31) puts the player down at
    (31,32), the east lane (x29..32) climbs to the seam, and the city side is
    the *yard's* own row 39 (the fence lanes the burgled house's hole drops
    into). The walk into the city's north half then crosses the (26,32) tree —
    see `cerulean_clear_tree`."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "CeruleanCity":
            cerulean_clear_tree(g, item)
            return g.st()
        if m == "CeruleanCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "Route5":
            walk(g, 31, 1, tries=800, item=item)
            for _ in range(3):
                if g.st()["map"] != "Route5":
                    break
                g.face("up")
                g.d.press("up")
                g.step(24)
                g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"m15 cannot reach Cerulean from {g.pos()}")
    require(g.st()["map"] == "CeruleanCity", f"Cerulean never came: {g.pos()}")
    return g.st()


def cerulean_to_route9(g, item=ROAD_POTION):
    """Cerulean's east edge onto Route 9: the yard's south strip (rows 33/34)
    east to the x39,40 fence lane, up to rows 18/19, east to (47,19) and one
    step right onto Route 9's (0,9) (M18's seam: Cerulean (47,16) <-> Route 9
    (0,6), offset 10 — row 19 is the one the city's own component reaches).
    The (26,32) tree is cut first: it is the city's only north-south ground
    link and the road to the fence lane crosses it."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "Route9":
            return g.st()
        if m == "CeruleanCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "CeruleanCity":
            cerulean_clear_tree(g, item)
            walk(g, 47, 19, tries=900, item=item)
            for _ in range(3):
                if g.st()["map"] != "CeruleanCity":
                    break
                g.face("right")
                g.d.press("right")
                g.step(24)
                g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"m15 cannot reach Route 9 from {g.pos()}")
    require(g.st()["map"] == "Route9", f"Route 9 never came: {g.pos()}")
    return g.st()


def route9_cross(g, item=ROAD_POTION, tries=40):
    """Route 9 west to east, the way a player walks it: the city's pocket, the
    (11,11) ledge down onto the road, the long road east under the ledge bank,
    up the x50..52 stair, over the crown (rows 1..3), the (64,4) ledge down
    into the east block, and that block's own edge onto Route 10 (0,9)."""
    for _ in range(tries):
        st = g.st()
        if st["map"] == "Route10":
            return st
        require(st["map"] == "Route9", f"m15 is not on Route 9: {g.pos()}")
        x, y = st["x"], st["y"]
        if (x, y) == (71, 9):
            for _ in range(3):          # the seam is walked, not warped
                if g.st()["map"] != "Route9":
                    break
                g.face("right")
                g.d.press("right")
                g.step(24)
                g.wait("control_ready", 600, must=False)
            continue
        if reachable(g, ROUTE9_HOPS[1][0]):
            # the crown (or the road under it) is ours: climb, then drop
            # through the second ledge into the east block
            walk(g, *ROUTE9_HOPS[1][0], tries=1600, item=item)
            hop_ledge(g, *ROUTE9_HOPS[1], item=item)
        elif x >= 58:
            # already past the second ledge: the east edge is the only walk
            walk(g, 71, 9, tries=600, item=item)
        else:
            # the city's pocket: the first ledge is what the road needs
            hop_ledge(g, *ROUTE9_HOPS[0], item=item)
    raise AssertionError(f"Route 9 never crossed: {g.pos()}")


def route10_north_to_tunnel(g, item=ROAD_POTION):
    """Route 10's north half to the cave door: the road (rows 8..11) south to
    the tile under the mouth (8,20), then one step up onto (8,19)."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "RockTunnel_1F":
            return g.st()
        if m == "Route10_PokemonCenter_1F":
            leave_center(g)
        elif m == "Route10":
            take_door(g, (8, 20), "up", "RockTunnel_1F", item=item)
        else:
            raise AssertionError(f"m15 cannot reach the tunnel from {g.pos()}")
    raise AssertionError(f"the cave door never opened: {g.pos()}")


def route10_south_to_lavender(g, item=ROAD_POTION):
    """Route 10's south half down to the town: rows 57..79 to the bottom edge
    (10,79), then the seam's own step down onto Lavender (10,0) (M18's
    `route9_10_lavender_chain` measured the landing)."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "LavenderTown":
            return g.st()
        if m == "Route10_PokemonCenter_1F":
            leave_center(g)
        elif m == "Route10":
            walk(g, 10, 79, tries=1600, item=item)
            for _ in range(3):
                if g.st()["map"] != "Route10":
                    break
                g.face("down")
                g.d.press("down")
                g.step(24)
                g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"m15 cannot reach Lavender from {g.pos()}")
    require(g.st()["map"] == "LavenderTown",
            f"Lavender Town never came: {g.pos()}")
    return g.st()


def rock_tunnel_cross(g, item=ROAD_POTION, tries=60):
    """Rock Tunnel, the retail way through: 1F's north ladder (17,2) -> the
    cave's own REPEL ball at (37,5) (one of the three item balls the map
    carries) -> the (45,2) ladder down -> B1F (38,28) -> the (33,3) ladder up
    -> 1F (4,2) -> the (20,13) ladder down -> B1F (27,12) -> the (2,3) ladder
    up -> 1F (45,21) -> the (18,37) mouth out onto Route 10 (8,57).

    The cave is `requires_flash` in its own header; a player who skipped the
    Route 2 aide's HM05 walks it dark, and the port draws exactly that (no
    gameplay gate rides on FLASH). The ladders are `MB_LADDER` (0x61) standing
    warps, so stepping onto them from any side fires; the three 1F halves are
    separate components, which is what `reachable` reads to pick the next
    ladder."""
    for _ in range(tries):
        st = g.st()
        m = st["map"]
        if m == "Route10":
            return st
        require(m in ("RockTunnel_1F", "RockTunnel_B1F"),
                f"m15 is not in the cave: {g.pos()}")
        if m == "RockTunnel_1F":
            if "FLAG_HIDE_ROCK_TUNNEL_1F_REPEL" not in st["flags"]:
                # the ball rides the first corridor (row 5): a player picks it
                # up on the way through and sprays it for the crossing
                take_item_ball(g, 37, 5, item=item)
                require(g.bag_count("REPEL") >= 1,
                        f"the cave's REPEL never reached the bag: {g.st()['bag']}")
                continue
            spray_repel(g)
            if reachable(g, (45, 3)):
                take_door(g, (45, 3), "up", "RockTunnel_B1F", item=item)
            elif reachable(g, (20, 14)):
                take_door(g, (20, 14), "up", "RockTunnel_B1F", item=item)
            else:
                take_door(g, (18, 36), "down", "Route10", item=item)
        else:                            # RockTunnel_B1F
            spray_repel(g)
            if reachable(g, (33, 4)):
                take_door(g, (33, 4), "up", "RockTunnel_1F", item=item)
            else:
                take_door(g, (2, 4), "up", "RockTunnel_1F", item=item)
    raise AssertionError(f"Rock Tunnel never crossed: {g.pos()}")


def sight_tiles(g):
    """The tiles the trainers' own sight lines cover. The debug `npcs` rows
    carry each one's `facing` and `sight` range (`TRAINER_TYPE_NONE` bodies
    report 0), so the driver can step around the cone the way a player does on
    a route they are only passing through. Obstruction is not modelled (the ROM
    checks line of sight against the map): the cone here is the full corridor,
    so the walk may take the long way — never the wrong way."""
    out = set()
    for n in g.d.npcs():
        sight = n.get("sight") or 0
        if not sight:
            continue
        facing = n.get("facing")
        if facing not in ("up", "down", "left", "right"):
            continue
        dx, dy = {"up": (0, -1), "down": (0, 1), "left": (-1, 0),
                  "right": (1, 0)}[facing]
        for i in range(1, int(sight) + 1):
            out.add((n["x"] + dx * i, n["y"] + dy * i))
    return out


_DEX_TABLES = None


def dex_tables():
    """`assets/pokedex.json`'s species/moves tables and `typechart.json` — the
    cartridge's own numbers, read once per process."""
    global _DEX_TABLES
    if _DEX_TABLES is None:
        db = json.loads((ROOT / "assets" / "pokedex.json").read_text())
        chart = json.loads((ROOT / "assets" / "typechart.json").read_text())
        _DEX_TABLES = {
            "species": {s["name"]: s for s in db["species"]},
            "moves": {m["name"]: m for m in db["moves"]},
            "chart": {(a, d): v for a, d, v in chart},
        }
    return _DEX_TABLES


# Gen 3's physical/special split is by **type** (Gen 4 moved it onto the
# move): these are the types that read the Attack/Defense pair, everything
# else reads Sp.Atk/Sp.Def.
PHYSICAL_TYPES = frozenset((
    "TYPE_NORMAL", "TYPE_FIGHTING", "TYPE_FLYING", "TYPE_POISON", "TYPE_GROUND",
    "TYPE_ROCK", "TYPE_BUG", "TYPE_GHOST", "TYPE_STEEL",
))


def best_move(g, foe, style=None, skip=()):
    """The strongest of the lead's moves against `foe`, off the cartridge's own
    tables: power × the type chart (with STAB when the move shares the lead's
    type) × accuracy. A player picks their answer to the mon in front; the
    driver's mash-A default is slot 0 — SCRATCH — which is what turned Route 9's
    four-mon parties into ~60 HP apiece. Returns None when the foe is unknown
    (the caller falls back to the default pick).

    `style` narrows the pick to one half of Gen 3's split ("physical" /
    "special", the *type* table above): the boss prelude's X ATTACK moves the
    **Attack** stage, so a special move leaves it unspent — m21 measured the
    cost on SABRINA's ALAKAZAM (nine bottles spent on EMBER where the boosted
    CUT hits for twice as much, §4-1c). `style=None` is the old pick, and a
    style that leaves no move at all falls back to it.

    `skip` names moves the battle has locked (M1064: ALAKAZAM's DISABLE).  A
    driver that keeps picking the locked move spends the fight printing "It
    was disabled!" — the Route 22 rival measured four dead turns in a row
    while ALAKAZAM's PSYCHIC took half the lead's bar each time.  The caller
    owns the list (`road_battle`'s `avoid_disable` fills it); a skip that
    leaves nothing falls back to the unfiltered pick.
"""
    t = dex_tables()
    lead = g.st()["party"][0]
    f = t["species"].get(foe or "") if foe else None
    if not f:
        return None

    def pick(only=None):
        best, score = None, -1
        for name in lead["moves"]:
            if name in skip:
                continue
            m = t["moves"].get(name)
            if not m or not m.get("power"):
                continue
            if only == "physical" and m["move_type"] not in PHYSICAL_TYPES:
                continue
            if only == "special" and m["move_type"] in PHYSICAL_TYPES:
                continue
            mult = 10
            for defend in f["types"]:
                mult = mult * t["chart"].get((m["move_type"], defend), 10) // 10
            if m["move_type"] in t["species"].get(lead["sp"], {}).get("types", []):
                mult = mult * 15 // 10            # STAB
            value = m["power"] * mult * m.get("accuracy", 100)
            if value > score:
                best, score = name, value
        return best

    return (pick(style) or pick()) if style else pick()


class BattleRoster:
    """The battle's own party order, as far as the driver can follow it
    (M1061).

    A trainer battle runs on a **clone** of the party (`game.rs`'s
    `Battle::new_trainer(&self.pokedex, self.party.clone(), …)`), so the
    `party` rows the debug state carries are frozen for the battle's whole
    length — and both a faint's `AutoSwitchBackup` and any switch
    (`try_switch_with`) move mons **inside the clone** with
    `self.party.swap(0, i)` (`battle.rs`).  `order[0]` is the active mon's
    game slot; `hp[slot]` is its bar.

    That swap is what makes the port's in-battle REVIVE reach the fallen
    lead at all (M1061): `use_item`'s REVIVE arm revives
    `party.iter().skip(1).position(|m| m.hp == 0)` — the first fainted
    **backup** — and the lead that just fainted was swapped into the incoming
    mon's slot, i.e. into that range.  The ROM opens a party chooser there;
    the port auto-targets, so the driver's job is to know where the lead went.

    The bar's own `max` names who is up (`hp`/`max` are the active's), so a
    reading whose `max` does not match the modelled active is a swap the
    driver has to follow — a self-correcting model rather than a prediction
    of the port's pick.
    """

    def __init__(self, party):
        self.sp = [m.get("sp") for m in party]
        self.max = [m.get("max") for m in party]
        self.hp = [m.get("hp") or 0 for m in party]
        self.order = list(range(len(party)))
        self.pending = None

    def __len__(self):
        return len(self.order)

    def active(self):
        """The active mon's game slot."""
        return self.order[0]

    def slot_of(self, game_index):
        """The party-screen row the battle shows for a game slot."""
        return self.order.index(game_index)

    def first_fainted(self):
        """What the port's own REVIVE would target: `party.iter().skip(1)`
        (the battles own order), first fainted — or None."""
        for pos in range(1, len(self.order)):
            if self.hp[self.order[pos]] == 0:
                return self.order[pos]
        return None

    def expect_switch(self, slot):
        """Tell the model a switch is coming, so the next reading's swap is
        read as the driver's own (`try_switch_with`) rather than a faint."""
        self.pending = slot

    def observe(self, b):
        """Follow one battle reading; returns the active mon's game slot."""
        cur = self.order[0]
        bar = b.get("hp")
        m = b.get("max")
        if self.max[cur] != m:
            # someone else is up.  A switch the driver asked for is its own
            # swap; anything else is a faint — the only other way the port
            # moves the mon in slot 0, and the only proof of a faint the
            # driver needs (the bar itself can read 0 for a *live* mon,
            # M1044's VENOMOTH stretch).
            if self.pending is not None:
                j = self.pending
                self.pending = None
            else:
                self.hp[cur] = 0
                j = next((i for i in range(1, len(self.order))
                          if self.max[self.order[i]] == m
                          and self.hp[self.order[i]] > 0), None)
            if j is not None and j > 0:
                self.order[0], self.order[j] = self.order[j], self.order[0]
        if isinstance(bar, int) and bar > 0:
            self.hp[self.order[0]] = bar
        return self.order[0]


def road_battle(g, item=None, floor=0.6, max_iters=8000, lead_only=False,
                style=None, revive=False, follow_lead=False,
                avoid_disable=False):
    """Play a road battle the way a player does: every turn take the lead's
    best answer to the mon in front (`best_move`), and drink when the bar drops
    under `floor`. `fight()` takes a *script* of picks and cannot follow a
    four-mon trainer party; this re-asks the tables each turn.

    `style` rides through to `best_move` (M1044): a caller that has just
    stacked a *physical* stage (the X ATTACK prelude) wants the fight swung
    with the half of the split that stage pays for.

    `lead_only` spends the bottle on the **lead** alone (the active mon is the
    lead when the HP bar the debug state carries is the lead's `max`): a boss
    room's bottle belongs to the mon that can win it, and m20 measured the
    other habit — the alternates drank four of them in the 7F rival fight while
    dealing nothing (M1043 §4.2).

    `revive` is the boss rooms' own second life (M1061): the bag's REVIVEs are
    spent on the lead when it falls, and the lead is switched back in once it
    is on its feet (`BattleRoster` follows the battle's own copy of the party,
    which is where the faint's swap puts it).  A lesson of the alternates — the
    L13..23 bodies the road carries cannot finish a L35+ boss room.

    `follow_lead` is M1062's own, and it is opt-in on purpose: with it the
    "is the bar the lead's?" answer comes from the roster, so a **mid-battle
    level-up** (which moves the battle's `max` while the frozen party row keeps
    the pre-battle one) no longer reads the lead as an alternate and stops the
    bottles — the m25 segment's attempt 1 drank none of its four bottles that
    way.  The m20 rooms keep the old comparison: measured against the same
    fixed dice stream, the follow-lead rule drank **5 extra HYPER POTIONs** in
    the 7F rival fight and turned the next room (Giovanni, one attempt in the
    M1061 capture) into five straight losses (`/tmp/m1061/m1062/capture3.log`)
    — their archives are the state the earlier captures were made from, and the
    m25 fight is the one that needs the rule.

    `avoid_disable` (M1064) walks around the battle's own DISABLE: the move a
    foe locks keeps failing with "It was disabled!" until "…is disabled no
    more!", and a driver that re-picks it each turn deals nothing — the
    Route 22 rival's ALAKAZAM locked the prelude's STRENGTH and sat at 117/117
    through four dead turns.  Opt-in like `follow_lead`: the m20/m21/m25
    rooms' archives come from runs without it, and a pick list that changes
    changes their dice."""
    # The faint mark `nav_to` keeps: a party that faints *inside* the battle
    # (not on the walk) still has to hand the caller a Whiteout — the wake-up
    # warp lands the player at a Center, and a walk that read that as "the hop
    # is over" went on to plan (33,4) from a Centre's floor and die on
    # `take_door`'s require.
    mark = g.whiteouts
    retry = 0
    fought = False
    # DISABLE's own bookkeeping (see `avoid_disable` above): the moves a foe
    # has locked, and the move the last pick was about to use.
    locked = set()
    locked_owner = None
    # The boss rooms' own second life (M1061): `revive` follows the battle's
    # copy of the party (`BattleRoster`) so that a fallen lead can be brought
    # back — the port's REVIVE reaches the first fainted *backup*, which is
    # where the faint's own swap left the lead — and then switched back in.
    roster = None
    lead_slot = None
    revive_refused = False
    for _ in range(max_iters):
        st = g.st()
        if g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        mode = st["mode"]
        if mode in ("battle", "dbattle"):
            fought = True
            b = st.get("battle") or {}
            phase = b.get("phase")
            if revive and roster is None and mode == "battle" and st.get("party"):
                roster = BattleRoster(st["party"])
                lead_slot = 0
            if roster is not None:
                roster.observe(b)
            if phase == "nickname_ask":
                # `trygivecaughtmonnick` (M817): row 0 is YES, step to NO
                g.d.press("down")
                g.step(4)
                g.d.press("a")
                g.step(4)
                continue
            if phase == "menu" and (st.get("safari") or [0])[0]:
                # The Safari Zone's own battle has no FIGHT: its menu is BALL /
                # BAIT / ROCK / RUN (`gText_SafariZoneMenu`, the port's
                # `battle_controller_safari`), and the road wants none of the
                # first three — the 30 balls are the visit's own budget and
                # running out ends the visit (`B_OUTCOME_NO_SAFARI_BALLS`), so
                # the answer is the menu's bottom-right RUN (cursor 3).
                g.battle_menu_to(3)
                g.d.press("a")
                g.step(12)
                continue
            if phase != "moves":
                retry = 0
            # The battle's **own** party order (M1079): the top-level `party`
            # is frozen at the battle's start, so "is the lead up / benched?"
            # is answered here — `rows[0]` is the active mon, and a row's name
            # is the same one the party screen and its refusals print.
            rows = b.get("party") or []
            lead_name = (st.get("party") or [{}])[0].get("sp")

            def lead_row():
                """(row, hp) of the lead in the battle clone, or None."""
                if not rows or lead_name is None:
                    return None
                for i, r in enumerate(rows):
                    if i > 0 and r.get("sp") == lead_name:
                        return i, r.get("hp", 0)
                return None

            if (roster is not None and phase == "menu" and not revive_refused
                    and roster.hp[lead_slot] == 0
                    and roster.first_fainted() == lead_slot
                    and g.bag_count("REVIVE") > 0):
                # the fight's own mon is down *and* it is what the port's
                # REVIVE would pick up: spend one on it.  The half-HP bar the
                # port writes is its own rule (`battle.rs`'s REVIVE arm:
                # `max_hp / 2`, floor 1) — the battle's copy of the bench is
                # not readable from here, and the model needs it to know the
                # mon is on its feet for the switch back in.
                try:
                    line = g.revive_in_battle("REVIVE")
                except AssertionError as e:
                    # a walk that did not land (a bag the port kept open, a
                    # line the box did not clear): the arm is off for this
                    # fight, the fight is not
                    print(f"  [road] the revive did not land ({e}) — the fight "
                          f"goes on without it", flush=True)
                    revive_refused = True
                    continue
                if line:
                    roster.hp[lead_slot] = max(1, roster.max[lead_slot] // 2)
                    print(f"  [road] the lead is down — {line} (REVIVE "
                          f"x{g.bag_count('REVIVE')} left)", flush=True)
                else:
                    print(f"  [road] the bag's REVIVE has nothing the port "
                          f"would pick up ({roster.order}, "
                          f"{roster.hp}) — the fight goes on without it",
                          flush=True)
                    revive_refused = True
                continue
            active_name = rows[0].get("sp") if rows else None
            if (roster is not None and phase == "menu" and not revive_refused
                    and (lead_row()[1] > 0 if lead_row() is not None
                         else roster.hp[lead_slot] > 0)
                    and (active_name != lead_name if active_name is not None
                         else roster.active() != lead_slot)):
                # it is back on its feet and on the bench: send it back in.
                # `switch_in` answers with the row that *went in* — the row the
                # model asked for can be refused by the screen (M1079's m29
                # hang) and a player then picks another, so the model is told
                # where the swap really landed.  The **row** comes from the
                # battle's own party order when it is there: the model's own
                # bookkeeping can drift (the ladder's run had it aiming at the
                # fainted ODDISH's row for the lead, one refusal per turn).
                bench = lead_row()
                target = (bench[0] if bench is not None and bench[1] > 0
                          else roster.slot_of(lead_slot))
                try:
                    went_in = g.switch_in(target)
                    roster.expect_switch(went_in)
                    print(f"  [road] the lead is back in (party row {went_in})",
                          flush=True)
                except AssertionError as e:
                    print(f"  [road] the lead never came back ({e})", flush=True)
                    revive_refused = True
                continue
            lead = (st.get("party") or [{}])[0]
            # The battle's own `hp` reading can fall to 0 while the mon is
            # alive: M1044's Sabrina fight read `hp 0 / max 143` for the whole
            # stretch after her second mon switched in — VENOMOTH's own entry
            # — with the lead's party row still at 143.  A driver that only
            # read the battle field then never drank again (two bottles spent,
            # the fight lost at the third mon, eight in the bag).  When the
            # box is the lead's (`max` matches) the party row is the same mon,
            # and the larger of the two readings is the live one.
            hp = b.get("hp", 0)
            if hp == 0 and b.get("max") == lead.get("max"):
                hp = lead.get("hp", 0)
            # `lead_only` asks "is the bar the lead's?".  `follow_lead` (M1062)
            # answers it through the roster, so a mid-battle level-up does not
            # stop the lead's bottles; every other caller keeps the frozen
            # max comparison (`follow_lead`'s doc for the m20 measurement that
            # keeps it opt-in).
            lead_bar = ((roster.active() == lead_slot)
                        if (roster is not None and follow_lead)
                        else (b.get("max") == lead.get("max")))
            if (item is not None and phase == "menu" and hp > 0
                    and hp * 100 < b.get("max", 1) * 100 * floor
                    and g.bag_count(item) > 0
                    and (not lead_only or lead_bar)):
                g.use_item_in_battle(item)
                continue
            if phase == "moves":
                pick = best_move(g, b.get("foe"), style=style,
                                 skip=locked if avoid_disable else ())
                known = st["party"][0]["moves"]
                idx = next((i for i, m in enumerate(known) if m == pick), None)
                fresh = g.battle_state()
                moves_n = max(1, int(fresh.get("move_count") or len(known)))
                if idx is None or idx >= moves_n:
                    g.tap("a")
                else:
                    g.battle_move_to((idx + retry) % moves_n, moves_n)
                    g.d.press("a")
                    locked_owner = pick
                    g.step(10)
                if "PP left" in (b.get("msg") or ""):
                    retry += 1
            else:
                if avoid_disable:
                    # the port prints the lock on the *attempt* ("It was
                    # disabled!") and its expiry as "{move} is disabled no
                    # more!": both ride the battle box, so the reading that
                    # clears the field is where they are read
                    flat = " ".join((b.get("msg") or "").split())
                    if "It was disabled!" in flat and locked_owner:
                        locked.add(locked_owner)
                    if "is disabled no more!" in flat:
                        # the port's line names the *mon* ("CHARIZARD is
                        # disabled no more!"), not the move it frees: the
                        # whole list goes, and a move still locked falls back
                        # to the attempt's own line
                        locked.clear()
                if phase == "switch":
                    # A party screen the driver did not open (a switch walk
                    # that bailed out and left it up): mashing A on a refused
                    # row does nothing at all — M1079's m29 died on exactly
                    # that (`switch_cursor` parked, `phase: switch`, 8000 A
                    # presses).  B backs out to the action menu, which is what
                    # a driver that is *not* switching wants; the switch paths
                    # above are the ones that mean to use the screen.
                    print(f"  [road] a party screen is up (cursor "
                          f"{b.get('switch_cursor')}, "
                          f"{(b.get('switch_msg') or '').splitlines()[:1]}) — "
                          f"backing out", flush=True)
                    g.d.press("b")
                    g.step(6)
                    continue
                g.tap("a")
        elif mode in ("encounter", "sight", "trainer_intro"):
            g.wait("battle", 600)
        elif mode in ("evolution", "dialog"):
            g.tap("a")
        else:
            g.wait("control_ready", 600, must=False)
            s = g.st()
            if s["mode"] not in ("battle", "dbattle", "encounter"):
                if g.whiteouts > mark:
                    raise Whiteout(g.last_whiteout)
                if fought:
                    # the report's own count (`battle_loop` counts its battles
                    # the same way): these are the road's battles, and a leg
                    # that played them must say so
                    g.battles += 1
                return s
    raise AssertionError(
        f"the road battle did not finish: {json.dumps(g.st().get('battle'))}")


def cure_poison(g):
    """The road's own poison handling. The debug state carries no condition
    field, so the driver does what a player does with four members and one
    bottle: try the cure on each in turn — the port answers "It won't have any
    effect!" on a healthy one and does not consume the item, so the count
    falling is the cure (`field_use_item`'s own proof).  ANTIDOTE first, then
    the FULL HEAL the later marts sell (M1055: the sea's Tentacool poison the
    party long before Cinnabar's own counter, and Fuchsia's shelf has no
    ANTIDOTE at all).  Returns True when a bottle was spent."""
    for item in ("ANTIDOTE", "FULL_HEAL"):
        for slot in range(len(g.st()["party"])):
            if g.bag_count(item) <= 0:
                return False
            try:
                g.field_use_item(item, slot=slot)
                print(f"  [road] {item} on member {slot} at {g.pos()}",
                      flush=True)
                return True
            except Whiteout:
                raise
            except AssertionError:
                continue
    return False


def road_flee(g, max_iters=4000, item=None, trainer_opts=None):
    """Run from a wild battle the road does not want: the action menu's own
    fourth row (`battle_action("RUN")`, the ROM's `HandleInputChooseAction`),
    taken again on every turn the escape is refused.

    This leg needs it on the mansion's floors (M1057): they are an encounter
    table (rate 5, KOFFING/RATICATE/DITTO/GROWLITHE L28..38) and the walk out
    is ~150 tiles, while the party the capture phase left behind is four-fifths
    fainted — a REVIVE puts the lead back at *half* its HP, so ~20 HP per
    encounter eats the 78 long before Cinnabar's Center, and the whiteout that
    follows charges the whole purse the gym's own bottles are bought with
    (`whiteout_money_loss`: 55 x 4 x 20 = 4400, capped to the ¥4072 wallet).  A
    player with a fainting party flees the wild mons; a *trainer* battle still
    has to be played (there is no running from one), so that branch hands over
    to `road_battle`.

    `trainer_opts` (M1064) is what that hand-over carries when the caller has a
    boss-room habit to lend it: Victory Road's floors are a trainer gauntlet
    laid over an encounter table, and a walk that flees the wilds still has to
    *win* the sight-cone fights it cannot walk around.  Passing a dict (e.g.
    `{"revive": True, "follow_lead": True}`) makes the hand-over play them with
    the caller's `item` and those options; `None` keeps the old itemless
    `road_battle(g)` every earlier leg measured."""
    mark = g.whiteouts
    for _ in range(max_iters):
        st = g.st()
        if g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        mode = st["mode"]
        if mode in ("battle", "dbattle"):
            b = st.get("battle") or {}
            if b.get("phase") == "nickname_ask":
                g.d.press("down")
                g.step(4)
                g.d.press("a")
                g.step(4)
                continue
            if b.get("trainer"):
                if trainer_opts is None:
                    road_battle(g)
                else:
                    road_battle(g, item=item, **trainer_opts)
                continue
            if b.get("phase") == "menu":
                g.battle_menu_to(3)
                g.d.press("a")
                g.step(12)
            else:
                g.tap("a")
        elif mode in ("encounter", "sight", "trainer_intro"):
            g.wait("battle", 600)
        else:
            g.wait("control_ready", 600, must=False)
            s = g.st()
            if s["mode"] not in ("battle", "dbattle", "encounter"):
                return s
    raise AssertionError("the wild battle never let the road go")


def walk(g, x, y, tries=400, item=None, avoid=True, elev_aware=False,
         water=False, flee=False, flee_trainer=None):
    """`nav_to` with the leg's own battle handling: the walk stops at every
    battle (`fight=False`) and `road_battle` plays it with the lead's best move.
    The sight cones (`sight_tiles`) are stepped around — the stretch legs are
    transits over routes already walked — and when the cone covers the only
    corridor the walk goes through anyway, because the battle is the road then.

    A member that loses HP with no battle in between is poisoned (the port's
    field-poison chain, M710): the walk cures it on the spot, because the
    alternative — letting a poisoned lead carry the party through Rock Tunnel's
    ~265 tiles — is what emptied the bag on every crossing the dev ladder
    tried.

    `elev_aware` goes to `nav_to`/`bfs`: on maps whose halves are separated by
    elevation cliffs (the Safari Zone's four areas) the plan must see them, or
    the walk learns a refused cliff tile per replan and burns the visit's own
    step budget (M1050).  `water` plans over the sea (M1055): the surfer's own
    steps, the shore-to-water elevation step allowed on either side.  `flee`
    hands the walk's battles to `road_flee` instead of `road_battle` (M1057):
    the mansion's floors are an encounter table walked by a half-fainted party,
    where the fight costs more than it is worth.  `flee_trainer` (M1064) is
    what `road_flee` hands a *trainer* battle it cannot run from — a dict of
    `road_battle` options, played with this walk's `item`; `None` keeps the
    itemless fight the earlier legs measured (Victory Road's own walks pass
    the boss-room habit).

    The retry budget is 120 passes (M1064): Victory Road's floors are all
    encounter tiles at rate 7, and a cave walk that keeps drawing wild mons
    spends a pass per battle — 40 ran out mid-floor on the way to 1F's own
    stair, with the walk making progress the whole time.
    """
    for _ in range(120):
        # the walk keeps its own repel up: the road's grass and the cave's
        # floor are encounter tiles, and one of these walks can be a hundred
        # tiles long (the tunnel's B1F corridors are)
        spray_repel(g)
        before = [m["hp"] for m in g.st()["party"]]
        fought = False
        try:
            s = g.nav_to(x, y, tries=tries, item=None, fight=False,
                         extra_blocked=(sight_tiles(g) if avoid else frozenset()),
                         elev_aware=elev_aware, water=water)
        except Whiteout:
            # a faint is the ladder's business, not a plan-stale walk's
            raise
        except AssertionError as e:
            if not avoid:
                raise
            print(f"  [road] the sight lines close ({x},{y}): {e} — "
                  f"walking through", flush=True)
            avoid = False
            continue
        if g.in_battle_chain(s):
            if flee:
                road_flee(g, item=item, trainer_opts=flee_trainer)
            else:
                road_battle(g, item=item)
            fought = True
        after = [m["hp"] for m in g.st()["party"]]
        if not fought and any(a < b for a, b in zip(after, before)):
            cure_poison(g)
        if not fought:
            return s
    raise AssertionError(f"the walk to ({x},{y}) never got past its battles: "
                         f"{g.pos()}")


def road_item(g):
    """The bottle the bag's best potion is: a player drinks the strong one
    first and falls back to the plain one, and the driver's `battle_loop`
    takes one item name — so the road re-picks it every hop. (The road's own
    attrition is ~30 HP a trainer battle; a leg that only ever names one
    bottle walks on with a full bag the moment that one runs out.)"""
    for cand in ("HYPER_POTION", "SUPER_POTION", "POTION"):
        if g.bag_count(cand):
            return cand
    return "POTION"


def road_restock(g, want=6, repels=2):
    """Buy more of the road's bottle when the bag has run dry and the player is
    standing in a town with a counter — the m1010 `restock` errand, one stretch
    later. Both towns the road passes (the harbour and Cerulean) have shelves,
    and the trainers' own prize money is what pays for them."""
    if g.bag_count("SUPER_POTION") + g.bag_count("POTION") >= want:
        return False
    m = g.st()["map"]
    if m in ("VermilionCity", "VermilionCity_PokemonCenter_1F"):
        if m.endswith("PokemonCenter_1F"):
            leave_center(g)
        vermilion_mart(g, potions=want, repels=repels)
        return True
    if m in ("CeruleanCity", "CeruleanCity_PokemonCenter_1F"):
        if m.endswith("PokemonCenter_1F"):
            leave_center(g)
        cerulean_mart(g, potions=want, balls=0, repels=repels, antidotes=2)
        return True
    return False


def road_to_cerulean(g, item=None, hops=60):
    """Vermilion's gym floor to Cerulean, one hop at a time: off the gym, the
    city's north lane, Route 6, the Underground Path, Route 5, the yard walk.
    Idempotent, so the leg's whiteout ladder can call it again from wherever
    the game woke the player."""
    for _ in range(hops):
        item = item or road_item(g)
        m = g.st()["map"]
        if m == "CeruleanCity":
            return g.st()
        if m in ("VermilionCity_PokemonCenter_1F", "CeruleanCity_PokemonCenter_1F"):
            leave_center(g)
        elif m == "VermilionCity_Gym":
            leave_vermilion_gym(g)
        elif m == "VermilionCity":
            # the road's grass bands (Route 6 and Route 5 carry three of them
            # between the cities): a REPEL bought at the harbour's shelf turns
            # the walk into a road instead of a grind — and the same repels
            # are what Route 9's grass and the cave want
            spray_repel(g)
            vermilion_to_route6(g, item)
        elif m in ("Route6", "UndergroundPath_SouthEntrance",
                   "UndergroundPath_NorthSouthTunnel",
                   "UndergroundPath_NorthEntrance"):
            road_underground_north(g, item)
        elif m == "Route5":
            spray_repel(g)
            route5_to_cerulean(g, item)
        else:
            raise AssertionError(f"m15 cannot reach Cerulean from {g.pos()}")
    raise AssertionError(f"Cerulean never came: {g.pos()}")


def road_to_lavender(g, item=None, hops=160):
    """One hop at a time from wherever the road has the player, until the
    town's own map is under them. Every hop is idempotent, so the leg's
    whiteout ladder can call this again from the Center it woke them in."""
    for _ in range(hops):
        item = item or road_item(g)
        m = g.st()["map"]
        if m == "LavenderTown":
            return g.st()
        if m in ("VermilionCity_PokemonCenter_1F", "CeruleanCity_PokemonCenter_1F",
                 "Route10_PokemonCenter_1F"):
            leave_center(g)
        elif m == "VermilionCity_Gym":
            leave_vermilion_gym(g)
        elif m == "VermilionCity":
            vermilion_to_route6(g, item)
        elif m in ("Route6", "UndergroundPath_SouthEntrance",
                   "UndergroundPath_NorthSouthTunnel",
                   "UndergroundPath_NorthEntrance"):
            road_underground_north(g, item)
        elif m == "Route5":
            spray_repel(g)
            route5_to_cerulean(g, item)
        elif m == "CeruleanCity":
            spray_repel(g)
            cerulean_to_route9(g, item)
        elif m == "Route9":
            spray_repel(g)
            route9_cross(g, item)
        elif m == "Route10":
            # the map's two halves: the north road ends at the cave door, the
            # south one at the town (the tunnel's own mouth is row 56+)
            if g.st()["y"] < 50:
                if g.st().get("lastheal") != map_id("Route10_PokemonCenter_1F"):
                    # the last Center before the dark: a player heals here, and
                    # a whiteout inside the cave then wakes two tiles from it
                    heal_at_center(g, (13, 20), "up",
                                   "Route10_PokemonCenter_1F", stand=(7, 4))
                    leave_center(g)
                    continue
                route10_north_to_tunnel(g, item)
            else:
                route10_south_to_lavender(g, item)
        elif m in ("RockTunnel_1F", "RockTunnel_B1F"):
            rock_tunnel_cross(g, item)
        else:
            raise AssertionError(f"m15 has no road from {g.pos()}")
    raise AssertionError(f"the road never reached Lavender: {g.pos()}")


def m15_rock_tunnel(g, ev, resume=None):
    """The tunnel town: Vermilion's gym floor -> Route 6 -> the Underground
    Path under Saffron -> Route 5 -> Cerulean (heal + the cave kit off its
    shelf) -> Route 9's two ledges -> Route 10's north road -> Rock Tunnel
    (1F / B1F / 1F, the map's own REPEL ball on the way) -> Route 10's south
    road -> Lavender Town.

    The kit is a player's own: the harbour's Center heals the party SURGE left
    hurt, Cerulean's Center is the wake-up point the two road legs want, and
    the mart's POTIONs and REPELs are what the shelf has (the harbour sells no
    repels at all).

    M1025 splits the leg where the kit ends (`m15a_cerulean`): the harbour run
    is one segment, the road itself — Route 9's ledges and the cave — the next.
    `resume="m15a_cerulean"` is a segment booting from that archive, so `kitted`
    starts true: its saves carry the healed party and the stocked bag."""
    trainers0 = g.st()["trainers"]
    dex0 = g.st()["dex"][0]
    kitted = resume is not None
    # The road's own attrition is the budget here: it is ~30-90 HP a trainer
    # battle (Route 9's parties are four L18-21 mons), and the leg's answer is
    # the ladder's own repetition — every beaten trainer stays beaten, the exp
    # stays with the party, and the Center it wakes in is a heal.
    attempts = 12
    st = None
    for attempt in range(1, attempts + 1):
        try:
            if not kitted:
                # the harbour's kit first: heal (SURGE's gym left the party
                # hurt) and stock the road off the last shelf before Route 9 —
                # three SUPER_POTIONs and two REPELs (the grass eats a bottle
                # per band without them: the first dev run whited out on
                # Route 6's grass before Cerulean's Center was even armed)
                if g.st()["map"] == "VermilionCity_Gym":
                    leave_vermilion_gym(g)
                if g.st()["map"] in ("VermilionCity",
                                     "VermilionCity_PokemonCenter_1F"):
                    heal_at_center(g, (15, 6), "up",
                                   "VermilionCity_PokemonCenter_1F", stand=(7, 4))
                    leave_center(g)
                    vermilion_mart(g, potions=8, repels=3, antidotes=2)
                    require(g.bag_count("REPEL") >= 3,
                            f"the harbour's shelf sold no repels: {g.st()['bag']}")
                    require(g.bag_count(ROAD_POTION) >= 8,
                            f"the harbour's shelf sold no {ROAD_POTION}: "
                            f"{g.st()['bag']}")
                road_to_cerulean(g)
                # Cerulean's own heal (the wake-up point Route 9 and the cave's
                # north door want) and a couple more repels off its shelf
                heal_at_center(g, (22, 19), "up",
                               "CeruleanCity_PokemonCenter_1F", stand=(7, 4))
                leave_center(g)
                cerulean_mart(g, potions=6, balls=0, repels=3, antidotes=3)
                require(g.bag_count("REPEL") >= 3,
                        f"Cerulean's shelf did not top the repels up: {g.st()['bag']}")
                kitted = True
                print(f"  [road] kitted: money {g.st()['money']}, "
                      f"bag {g.st()['bag']}", flush=True)
                at_boundary(g, "m15a_cerulean")
            road_to_lavender(g)
            # the town's own Center: a player heals on arrival (and it is the
            # wake-up point m16's Route 8 leg wants)
            heal_at_center(g, (6, 5), "up", "LavenderTown_PokemonCenter_1F",
                           stand=(7, 4))
            leave_center(g)
            st = g.st()
            if st["map"] == "LavenderTown":
                print(f"  [road] the tunnel town on attempt {attempt}", flush=True)
                break
            if attempt == attempts:
                raise AssertionError(f"Lavender Town never came: {g.pos()}")
            print(f"  [road] attempt {attempt}/{attempts} ended at {g.pos()}",
                  flush=True)
        except Whiteout as e:
            if attempt == attempts:
                raise
            print(f"  [road] attempt {attempt}/{attempts}: {e}", flush=True)
            # the road's attrition is what empties the bag: a player who wakes
            # in a town with an empty one goes and buys more (the trainers'
            # prizes are what the counter takes)
            try:
                if road_restock(g, want=6, repels=2):
                    print(f"  [road] restocked: money {g.st()['money']}, "
                          f"bag {g.st()['bag']}", flush=True)
            except Whiteout as e2:
                print(f"  [road] the restock itself fainted: {e2}", flush=True)
    st = g.st()
    require(st["map"] == "LavenderTown", f"the tunnel town: {g.pos()}")
    require("FLAG_WORLD_MAP_LAVENDER_TOWN" in st["flags"],
            "Lavender Town's own world-map flag")
    require("FLAG_WORLD_MAP_ROCK_TUNNEL_1F" in st["flags"],
            "Rock Tunnel's own world-map flag (the cave was really walked)")
    require("FLAG_HIDE_ROCK_TUNNEL_1F_REPEL" in st["flags"],
            "the cave's own REPEL ball")
    require(st["dex"][0] > dex0,
            f"no new species seen on the road ({dex0} -> {st['dex'][0]})")
    require(st["trainers"] > trainers0,
            f"no trainer was met on the road ({trainers0} -> {st['trainers']})")
    require("FLAG_BADGE01_GET" in st["flags"]
            and "FLAG_BADGE02_GET" in st["flags"]
            and "FLAG_BADGE03_GET" in st["flags"],
            "the three badges still stand")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 3,
            f"three badges: {[f for f in st['flags'] if 'BADGE' in f]}")
    print(f"  [road] Lavender Town: money {st['money']}, bag {st['bag']}, "
          f"trainers {st['trainers']}, dex {st['dex']}, "
          f"party {[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
          flush=True)
    ev("m15", st)


# ── m16: Route 8's Underground Path and the Rainbow Badge ───────────────


def lavender_to_route8(g, item=ROAD_POTION):
    """Lavender's west edge onto Route 8: the town's own rows 9..11 walk left
    off the (0, y) column onto Route 8's (71, y) (the map's right seam)."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "Route8":
            return g.st()
        if m in ("LavenderTown_PokemonCenter_1F", "Route8_WestEntrance",
                 "Route7_EastEntrance"):
            leave_center(g) if m.endswith("PokemonCenter_1F") else None
            if m != "LavenderTown_PokemonCenter_1F":
                raise AssertionError(f"m16 cannot reach Route 8 from {g.pos()}")
        elif m == "LavenderTown":
            walk(g, 1, 10, tries=400, item=item)
            for _ in range(3):
                if g.st()["map"] != "LavenderTown":
                    break
                g.face("left")
                g.d.press("left")
                g.step(24)
                g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"m16 cannot reach Route 8 from {g.pos()}")
    require(g.st()["map"] == "Route8", f"Route 8 never came: {g.pos()}")
    return g.st()


def route8_to_east_tunnel(g, item=ROAD_POTION):
    """Route 8's own road west to the Underground Path's east entrance: the
    (13,4) door (its stairwalk lands in UndergroundPath_EastEntrance)."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "UndergroundPath_EastEntrance":
            return g.st()
        if m == "Route8":
            take_door(g, (13, 5), "up", "UndergroundPath_EastEntrance",
                      item=item)
        else:
            raise AssertionError(f"m16 cannot reach the east tunnel from {g.pos()}")
    raise AssertionError(f"the east tunnel never opened: {g.pos()}")


def east_west_tunnel(g, item=ROAD_POTION):
    """The Underground Path under Saffron, east to west: the east entrance's
    (7,4) mouth, the tunnel's own corridor ((76,3) -> (3,4)), and out of the
    west entrance's (6,8) door onto Route 7 (7,14) — the door the town's own
    map carries."""
    for _ in range(10):
        m = g.st()["map"]
        if m == "Route7":
            return g.st()
        if m in ("Route7_EastEntrance", "Route8_WestEntrance"):
            # the gate rooms are the Saffron connection, not the tunnel: a
            # player who wandered in walks back out the Route 7/8 side
            back = "Route8" if m == "Route8_WestEntrance" else "Route7"
            take_door(g, (6, 7), "down", back, item=item)
        elif m == "UndergroundPath_EastEntrance":
            take_door(g, (7, 5), "up", "UndergroundPath_EastWestTunnel",
                      item=item)
        elif m == "UndergroundPath_EastWestTunnel":
            take_door(g, (4, 4), "left", "UndergroundPath_WestEntrance",
                      item=item)
        elif m == "UndergroundPath_WestEntrance":
            take_door(g, (6, 7), "down", "Route7", item=item)
        else:
            raise AssertionError(f"m16 cannot cross the Path from {g.pos()}")
    raise AssertionError(f"the east-west tunnel never opened: {g.pos()}")


def route7_to_celadon(g, item=ROAD_POTION):
    """Route 7 north-west onto Celadon: the grass strip's west lane (x4..9)
    up to rows 2..5, west to the (0,3) column, then one step left onto
    Celadon's (59,13) (Route 7's own left seam, offset -10)."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "CeladonCity":
            return g.st()
        if m == "Route7":
            walk(g, 0, 3, tries=900, item=item)
            for _ in range(3):
                if g.st()["map"] != "Route7":
                    break
                g.face("left")
                g.d.press("left")
                g.step(24)
                g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"m16 cannot reach Celadon from {g.pos()}")
    require(g.st()["map"] == "CeladonCity", f"Celadon never came: {g.pos()}")
    return g.st()


def celadon_to_gym(g, item=ROAD_POTION):
    """Celadon's own streets to the gym door (11,30): the east seam's row 13
    west to the fence lane (x4..8), south past the ponds to row 21, and east
    along row 31 (the gym's door is entered from below)."""
    for _ in range(10):
        m = g.st()["map"]
        if m == "CeladonCity_Gym":
            return g.st()
        if m == "CeladonCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "CeladonCity":
            # the city carries two of its own cut trees: (40,35) is the only
            # floor out of the pocket the sight-line detour can put the player
            # in, (52,22) fences the north-east corner off
            if cut_if_blocking(g, (40, 35), (11, 31), item):
                continue
            if cut_if_blocking(g, (52, 22), (11, 31), item):
                continue
            take_door(g, (11, 31), "up", "CeladonCity_Gym", item=item)
        else:
            raise AssertionError(f"m16 cannot reach the gym from {g.pos()}")
    raise AssertionError(f"the gym door never opened: {g.pos()}")


def road_to_celadon_gym(g, item=None, hops=80):
    """Lavender Town to the Celadon gym door, one hop at a time: the town's
    west seam, Route 8's road, the east-west Underground Path, Route 7, then
    Celadon's streets with the city's own Center healed on the way in. Every
    hop is idempotent, so the gym's whiteout ladder calls it again from the
    Center it woke the player in."""
    for _ in range(hops):
        item = item or road_item(g)
        m = g.st()["map"]
        if m == "CeladonCity_Gym":
            return g.st()
        if m == "LavenderTown_PokemonCenter_1F":
            leave_center(g)
        elif m == "CeladonCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "LavenderTown":
            lavender_to_route8(g, item)
        elif m == "Route8":
            spray_repel(g)
            route8_to_east_tunnel(g, item)
        elif m in ("UndergroundPath_EastEntrance",
                   "UndergroundPath_EastWestTunnel",
                   "UndergroundPath_WestEntrance"):
            east_west_tunnel(g, item)
        elif m == "Route7":
            route7_to_celadon(g, item)
        elif m == "CeladonCity":
            # a player heals before a gym, and the Center is the wake-up point
            # the gym's own ladder wants (two streets off the door)
            heal_at_center(g, (48, 11), "up",
                           "CeladonCity_PokemonCenter_1F", stand=(7, 4))
            leave_center(g)
            celadon_to_gym(g, item)
        else:
            raise AssertionError(f"m16 cannot reach the gym from {g.pos()}")
    raise AssertionError(f"the gym never came: {g.pos()}")


def m16_rainbow_badge(g, ev):
    """The Rainbow Badge: Route 8's own road west, the Underground Path under
    Saffron, Route 7, Celadon City — and ERIKA, who waits behind the gym's own
    hedge.

    The gym's three cut trees are the room's furniture: (6,8) sits on the only
    aisle up to her, the other two fence the side trainers off. Their flags are
    `FLAG_TEMP_12/13/14` (the same temporary block the harbour's tree and Mt
    Moon's rocks live in), so they grow back on every map load — the cut
    belongs to each attempt's walk, exactly like m14's city tree.

    ERIKA's own team is VICTREEBEL L29 / TANGELA L24 / VILEPLUME L29 with GIGA
    DRAIN and both powders, and she carries a HYPER POTION and a FULL HEAL —
    the leg's answer is the fire lead's EMBER, the Lavender mart's SUPER
    POTIONs and the Celadon Center's heal right before the door."""
    attempts = 5
    kitted = False
    st = None
    for attempt in range(1, attempts + 1):
        try:
            if not kitted:
                # the kit: Lavender's shelf (SUPER_POTION — the road's plain
                # POTIONs are the tunnel's) and the town's own Center
                lavender_mart(g, super_potions=3)
                heal_at_center(g, (6, 5), "up", "LavenderTown_PokemonCenter_1F",
                               stand=(7, 4))
                leave_center(g)
                kitted = True
                print(f"  [rainbow] kitted: money {g.st()['money']}, "
                      f"bag {g.st()['bag']}", flush=True)
            road_to_celadon_gym(g)
            if "FLAG_BADGE04_GET" not in g.st()["flags"]:
                # the room's aisle: (6,8) is the tree the road crosses
                cut_tree(g, (6, 8), item="SUPER_POTION")
                g.nav_to(6, 5, tries=600, item="SUPER_POTION")
                g.face("up")
                g.d.press("a")
                g.step(10)
            for _ in range(14):
                st = g.st()
                if "FLAG_BADGE04_GET" in st["flags"]:
                    break
                if g.in_battle_chain(st):
                    b = g.battle_state()
                    if not b:
                        g.wait("battle", 600, must=False)
                        continue
                    print(f"  [gym] {b.get('trainer') or 'wild'}: {b.get('foe')} "
                          f"L{b.get('foe_lv')} (our {b.get('hp')}/{b.get('max')})",
                          flush=True)
                    fight(g, moves=["EMBER"], item="SUPER_POTION", floor=0.6,
                          max_iters=6000)
                    continue
                if clear_prompts(g):
                    continue
                if "FLAG_BADGE04_GET" not in g.st()["flags"]:
                    g.nav_to(6, 5, tries=600, item="SUPER_POTION")
                    g.face("up")
                    g.d.press("a")
                    g.step(10)
            st = g.st()
            if "FLAG_BADGE04_GET" in st["flags"]:
                print(f"  [gym] the Rainbow Badge on attempt {attempt}", flush=True)
                break
            if attempt == attempts:
                raise AssertionError(
                    f"the Rainbow Badge never came: {g.pos()} "
                    f"flags {[f for f in st['flags'] if 'BADGE' in f]}")
            print(f"  [gym] attempt {attempt}/{attempts} ended at {g.pos()} — "
                  f"back to the Center", flush=True)
        except Whiteout as e:
            if attempt == attempts:
                raise
            print(f"  [gym] attempt {attempt}/{attempts}: {e}", flush=True)
            if (g.st()["map"] in ("LavenderTown", "LavenderTown_PokemonCenter_1F")
                    and g.bag_count("SUPER_POTION") + g.bag_count("POTION") < 4):
                if g.st()["map"] == "LavenderTown_PokemonCenter_1F":
                    leave_center(g)
                lavender_mart(g, super_potions=3)
                print(f"  [gym] restocked: money {g.st()['money']}, "
                      f"bag {g.st()['bag']}", flush=True)
    page_scene(g)
    st = g.st()
    require(st["map"] == "CeladonCity_Gym", f"off the gym floor: {g.pos()}")
    require("FLAG_DEFEATED_ERIKA" in st["flags"], "FLAG_DEFEATED_ERIKA")
    require("FLAG_BADGE04_GET" in st["flags"], "FLAG_BADGE04_GET (Rainbow Badge)")
    require("FLAG_GOT_TM19_FROM_ERIKA" in st["flags"], "the TM19 hand-over")
    require(g.bag_count("TM19") == 1, f"TM19 in the bag: {st['bag']}")
    require("FLAG_HIDE_FAME_CHECKER_ERIKA_JOURNALS" not in st["flags"],
            "ERIKA's victory script clears the Fame Checker journal's hide flag")
    require("FLAG_BADGE01_GET" in st["flags"]
            and "FLAG_BADGE02_GET" in st["flags"]
            and "FLAG_BADGE03_GET" in st["flags"],
            "the first three badges still stand")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 4,
            f"four badges: {[f for f in st['flags'] if 'BADGE' in f]}")
    print(f"  [gym] the Rainbow Badge: {st['money']} money, bag {st['bag']}, "
          f"trainers {st['trainers']}, "
          f"party {[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    ev("m16", st)


def lavender_mart(g, super_potions=2):
    """Lavender's mart (door (20,15)): the town's own shelf — GREAT_BALL,
    SUPER_POTION, REVIVE, the status cures and SUPER_REPEL. The clerk is
    behind the counter at (2,3) like Pewter's, so the aisle is (2,5)."""
    for _ in range(6):
        m = g.st()["map"]
        if m == "LavenderTown_Mart":
            break
        if m == "LavenderTown_PokemonCenter_1F":
            leave_center(g)
        elif m == "LavenderTown":
            g.nav_to(20, 16, tries=400)
            g.face("up")
            g.d.press("up")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"m16 cannot reach Lavender's mart from {g.pos()}")
    require(g.st()["map"] == "LavenderTown_Mart", f"the mart door: {g.pos()}")
    g.nav_to(2, 5, tries=60)
    g.face("up")
    g.d.press("a")
    g.step(8)
    g.wait("shop_open", 600)
    money = g.st()["money"]
    n = min(super_potions, money // item_price("SUPER_POTION"))
    if n:
        g.shop_buy("SUPER_POTION", n)
    for _ in range(6):
        if g.st()["mode"] == "overworld":
            break
        if g.st()["mode"] == "dialog":
            g.interact()
        else:
            g.d.press("b")
            g.step(6)
    require(g.st()["mode"] == "overworld", f"still in the shop: {g.st()['mode']}")
    g.nav_to(4, 6, tries=60)
    g.face("down")
    g.d.press("down")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "LavenderTown", f"the mart exit: {g.pos()}")


# ── m17: the tea and Saffron's own gate (Celadon -> Route 7) ────────────
#
# Celadon's east seam walks onto Route 7, and Route 7's east door is one of
# Saffron City's four gate houses.  The gates open only for the tea the
# Condominiums' old lady hands over (`FLAG_GOT_TEA`, `CeladonCity_
# Condominiums_1F_EventScript_TeaWoman`); the tea is an *item*, and the guard
# the walk meets takes it out of the bag (`removeitem ITEM_TEA`).  All four
# houses share one var (`VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES`), so
# crossing one gate opens the other three with it — the gates are one
# mechanism, not four errands.
#
# The gym behind that gate is **not** this leg's to take, and that is the
# cartridge's own story: Saffron is under Team Rocket (the eight
# `FLAG_HIDE_SAFFRON_ROCKETS` bodies, which only Silph Co.'s Giovanni clears),
# and `SaffronCity_EventScript_RocketGrunt3` stands on (46,13) — the gym door's
# only approach tile (the layout's own walls fence the door's other three
# sides).  So *this* leg's walk ends at the door; the Marsh Badge is the slice
# that first rescues Mr. Fuji (`FLAG_RESCUED_MR_FUJI`, Silph Co. unblocked) and
# clears Silph Co.
#
# The door's own walk is one helper (`saffron_gym_door`) and its two states
# are read off `FLAG_HIDE_SAFFRON_ROCKETS` (M1044): while the rockets hold the
# city the walk proves the block, and once GIOVANNI's defeat has scattered them
# the same helper walks the door — in through the entry mat, the pad maze to
# SABRINA's doorway and back out, the way `m21`'s own lane walks it.  Asserting
# the guard's presence *unconditionally* was m17's own moment only, and m20 is
# what makes that assertion a stale story fact.
CELADON_MANSION_DOOR = (30, 11)       # CeladonCity w3 -> Condominiums 1F w1
CELADON_EAST_LANE = (59, 13)          # the city's own row to Route 7
ROUTE7_GATE_DOOR = (15, 10)           # Route7 w1 -> the gate house w0
SAFFRON_GYM_DOOR = (46, 12)           # SaffronCity w3 -> SaffronCity_Gym w1
SAFFRON_GYM_APPROACH = (46, 13)       # the door's only floor: the Rocket's tile


def leave_celadon_gym(g, item=ROAD_POTION):
    """m16 leaves the player on ERIKA's floor.  The room's own aisle south is
    the (6,8) tree — `FLAG_TEMP_12`, so the map load a segment's own boot does
    grows it back (the m15 `leave_vermilion_gym` rule, one gym later) — and the
    standing-warp row (5..7,18) hands the player back to Celadon (11,30)."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "CeladonCity":
            step_off_warp(g)
            return g.st()
        if m == "CeladonCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "CeladonCity_Gym":
            cut_if_blocking(g, (6, 8), (6, 17), item)
            walk(g, 6, 17, tries=900, item=item)
            g.face("down")
            g.d.press("down")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"m17 cannot leave the gym from {g.pos()}")
    raise AssertionError(f"still on the gym floor: {g.pos()}")


def celadon_clear_path(g, goal, item=ROAD_POTION):
    """Celadon's own cut trees, the way m16's gym walk felled them: (40,35) is
    the **only** floor between the gym's own pocket (rows 30..35) and the
    city's east lanes — row 33 is the ledge row (one-way, south only) and the
    x20..23 walls fence rows 30..32 — so the walk to the mansion or to the east
    seam crosses it either way; (52,22) fences the north-east corner.  Both
    flags are `FLAG_TEMP_*`: a map load (the segment's own boot) grows them
    back, so the cut belongs to the walk, not to the leg's setup."""
    return (cut_if_blocking(g, (40, 35), goal, item)
            or cut_if_blocking(g, (52, 22), goal, item))


def celadon_tea(g, item=ROAD_POTION):
    """The tea errand: the Condominiums' own door (30,11) off Celadon's street
    row, the aisle at (3,9) beside the old lady at (2,9), her `msgbox` chain
    — and back out of the (12,18) mat with the TEA in the bag.

    The lady's tile is read off the room: (2,9) faces down and (2,10) is the
    room's counter ('#'), so the aisle is the tile beside her, not below her."""
    st = g.st()
    if g.bag_count("TEA") or "FLAG_GOT_TEA" in st["flags"]:
        return st
    for _ in range(8):
        m = g.st()["map"]
        if m == "CeladonCity_Condominiums_1F":
            break
        if m == "CeladonCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "CeladonCity":
            if celadon_clear_path(g, (30, 12), item):
                continue
            take_door(g, (CELADON_MANSION_DOOR[0], CELADON_MANSION_DOOR[1] + 1),
                      "up", "CeladonCity_Condominiums_1F", item=item)
        else:
            raise AssertionError(f"m17 cannot reach the mansion from {g.pos()}")
    require(g.st()["map"] == "CeladonCity_Condominiums_1F",
            f"the mansion's door: {g.pos()}")
    for _ in range(4):
        if g.bag_count("TEA") or "FLAG_GOT_TEA" in g.st()["flags"]:
            break
        walk(g, 3, 9, tries=600, item=item)
        g.face("left")
        g.d.press("a")
        g.step(8)
        print(f"  [tea] {page_scene(g)[:220]}", flush=True)
        g.step(10)
    require(g.bag_count("TEA") >= 1,
            f"the TEA never reached the bag: {g.st()['bag']}")
    require("FLAG_GOT_TEA" in g.st()["flags"], "the tea lady's own flag")
    print(f"  [tea] the TEA in the bag at {g.pos()}, money {g.st()['money']}",
          flush=True)
    for _ in range(8):
        m = g.st()["map"]
        if m == "CeladonCity":
            step_off_warp(g)
            return g.st()
        if m == "CeladonCity_Condominiums_1F":
            walk(g, 12, 17, tries=600, item=item)
            g.face("down")
            g.d.press("down")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"m17 cannot leave the mansion from {g.pos()}")
    raise AssertionError(f"still in the mansion: {g.pos()}")


def celadon_to_route7(g, item=ROAD_POTION):
    """Celadon's own east lane: row 13 to (59,13), then one step right onto
    Route 7's (0,3) (the connection's offset -10; m16 walked it the other
    way)."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "Route7":
            return g.st()
        if m == "CeladonCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "CeladonCity":
            if celadon_clear_path(g, CELADON_EAST_LANE, item):
                continue
            walk(g, *CELADON_EAST_LANE, tries=2000, item=item)
            for _ in range(3):
                if g.st()["map"] != "CeladonCity":
                    break
                g.face("right")
                g.d.press("right")
                g.step(24)
                g.wait("control_ready", 600, must=False)
        else:
            raise AssertionError(f"m17 cannot reach Route 7 from {g.pos()}")
    require(g.st()["map"] == "Route7", f"Route 7 never came: {g.pos()}")
    return g.st()


def route7_to_gate(g, item=ROAD_POTION):
    """Route 7's east door: the road's own rows 9..11 east (the ledge column at
    x10 fences the grass strip off, so the walk goes *under* it), then the
    (15,10) mouth — `Route7` w1, which lands in the gate house's (1,5)."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "Route7_EastEntrance":
            return st
        if m == "Route7":
            take_door(g, (ROUTE7_GATE_DOOR[0] - 1, ROUTE7_GATE_DOOR[1]), "right",
                      "Route7_EastEntrance", item=item)
        else:
            raise AssertionError(f"m17 cannot reach the gate from {g.pos()}")
    raise AssertionError(f"the gate house never came: {g.pos()}")


def gate_to_saffron(g, item=ROAD_POTION):
    """The gate house: the corridor east from the Route 7 mouth (1,5) crosses
    the guard's own trigger row ((6,4..6), `…_EventScript_GuardTrigger`), and
    the tea is what the scene answers — `removeitem ITEM_TEA` and the shared
    `VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES` written to 1.  The east
    mouth ((11,5)/(11,6), the house's w2/w3) then lands in Saffron's (8,27)."""
    for _ in range(10):
        st = g.st()
        m = st["map"]
        if m == "SaffronCity":
            return st
        if m != "Route7_EastEntrance":
            raise AssertionError(f"m17 is not in the gate house: {g.pos()}")
        clear_prompts(g)
        walk(g, 9, 5, tries=700, item=item)      # the trigger row is crossed here
        page_scene(g)                            # the guard's own boxes
        if g.st()["map"] == "SaffronCity":
            return g.st()
        take_door(g, (10, 5), "right", "SaffronCity", item=item)
    raise AssertionError(f"Saffron never came through the gate: {g.pos()}")


def saffron_gym_door(g, item=ROAD_POTION):
    """Walk Saffron's streets to the gym's own door and read the door's own
    story off the map.  The door (46,12) is `SaffronCity` w3; the layout walls
    its left/right/north neighbours, so (46,13) is the only tile a player can
    enter it from.

    The story has two states and the walk reads the one that is on the field
    (M1044):

      * **the city is Rocket-held** (m17's own moment): a Rocket body stands
        on (46,13) — `SaffronCity_EventScript_RocketGrunt3`, one of the eight
        `FLAG_HIDE_SAFFRON_ROCKETS` grunts — and the door is what the story
        guards, so the walk proves the block: the guard is the body on the
        door's only approach and the tile is not reachable with him there;
      * **Silph Co. is cleared** (GIOVANNI's defeat, m20 — the flag the
        cartridge's own `SilphCo_11F` script sets): the eight street Rockets
        are gone and the door is a door.  The walk then *crosses* it — in
        through the entry mat (14,23), the pad maze to SABRINA's own doorway
        and back out to the street — no battle, because the badge belongs to
        the leg that walks the gym (`m21`, whose lane these helpers are).

    The block assertions are therefore read against the flag, not against the
    guard's presence: what is stale after m20 is the *assertion* "the Rocket
    is there", and the walk says what the field says."""
    walk(g, SAFFRON_GYM_APPROACH[0], SAFFRON_GYM_APPROACH[1] + 1, tries=1600,
         item=item)
    st = g.st()
    require(st["map"] == "SaffronCity", f"off Saffron's streets: {g.pos()}")
    warps = [(w["x"], w["y"]) for w in g.grid()["warps"]
             if w["dest"] == "SaffronCity_Gym"]
    require(SAFFRON_GYM_DOOR in warps,
            f"the gym door {SAFFRON_GYM_DOOR} is not a warp any more: {warps}")
    guard = g.npc_at(*SAFFRON_GYM_APPROACH)
    if "FLAG_HIDE_SAFFRON_ROCKETS" in st["flags"]:
        # the story let the door go: it is a door now, and the walk is the way
        # in (m21's own half of the gym)
        require(guard is None,
                f"the rockets' own flag is up and a body still holds the gym "
                f"door's approach: {guard.get('script')!r} at "
                f"{SAFFRON_GYM_APPROACH}")
        print(f"  [saffron] the gym door at {SAFFRON_GYM_DOOR}: the rockets "
              f"scattered (FLAG_HIDE_SAFFRON_ROCKETS) — the door opens",
              flush=True)
        gym_walkthrough(g, item)
        st = g.st()
        require(st["map"] == "SaffronCity"
                and (st["x"], st["y"]) == (SAFFRON_GYM_APPROACH[0],
                                           SAFFRON_GYM_APPROACH[1] + 1),
                f"the gym's own walkthrough did not come back to the street: "
                f"{g.pos()}")
        return st
    require(guard is not None,
            f"the gym's approach {SAFFRON_GYM_APPROACH} is empty while the "
            f"rockets' own flag is down — the story gate moved without the "
            f"flag that owns it (Silph Co. cleared?)")
    require(guard.get("script") == "SaffronCity_EventScript_RocketGrunt3",
            f"the gym's approach is held by {guard.get('script')!r}, not the "
            f"Rocket guard the cartridge puts there")
    require(not reachable(g, SAFFRON_GYM_APPROACH, npcs=True),
            "the gym door's only approach is walkable — the Rocket no longer "
            "seals it")
    print(f"  [saffron] the gym door at {SAFFRON_GYM_DOOR}: warps {warps}, "
          f"the approach {SAFFRON_GYM_APPROACH} held by "
          f"{guard.get('script')} — the Marsh Badge waits for Silph Co.",
          flush=True)
    return st


def road_to_saffron(g, item=None, hops=60):
    """From wherever m17's walk is to Saffron City, one hop at a time: off the
    Celadon gym floor, the tea errand in the Condominiums, Celadon's east lane,
    Route 7, the gate house's guard.  Every hop is idempotent, so the leg's own
    ladder can call it again from wherever the game woke the player."""
    for _ in range(hops):
        item = item or road_item(g)
        st = g.st()
        m = st["map"]
        if m == "SaffronCity":
            return st
        if m in ("CeladonCity_PokemonCenter_1F", "SaffronCity_PokemonCenter_1F"):
            leave_center(g)
        elif m == "CeladonCity_Gym":
            leave_celadon_gym(g, item)
        elif m == "CeladonCity_Condominiums_1F":
            celadon_tea(g, item)
        elif m == "CeladonCity":
            if "FLAG_GOT_TEA" in st["flags"]:
                celadon_to_route7(g, item)
            else:
                celadon_tea(g, item)
        elif m == "Route7":
            spray_repel(g)
            route7_to_gate(g, item)
        elif m == "Route7_EastEntrance":
            gate_to_saffron(g, item)
        else:
            raise AssertionError(f"m17 has no road from {g.pos()}")
    raise AssertionError(f"Saffron City never came: {g.pos()}")


def m17_saffron_city(g, ev):
    """The tea and the gate: Celadon's own Condominiums (the old lady's TEA),
    the city's east lane onto Route 7, and Route 7's gate house — the guard
    drinks the tea and Saffron City opens.

    The leg's second half is the walk to the gym's own door and the block the
    cartridge put there: the Rocket on its only approach tile.  A player who
    walks these streets does exactly that — sees the guard, and turns
    around; the Marsh Badge belongs to the slice that clears Silph Co. first
    (see the block's own header).  The leg asserts the block rather than
    walking around it, so the slice that *does* clear Silph Co. fails here
    loudly and re-points this walk at the gym floor."""
    attempts = 4
    st = None
    for attempt in range(1, attempts + 1):
        try:
            road_to_saffron(g)
            st = g.st()
            if st["map"] == "SaffronCity":
                print(f"  [saffron] through the gate on attempt {attempt}: "
                      f"{st['map']} ({st['x']},{st['y']}) money {st['money']} "
                      f"bag {st['bag']}", flush=True)
                break
            if attempt == attempts:
                raise AssertionError(f"Saffron City never came: {g.pos()}")
            print(f"  [saffron] attempt {attempt}/{attempts} ended at {g.pos()}",
                  flush=True)
        except Whiteout as e:
            if attempt == attempts:
                raise
            print(f"  [saffron] attempt {attempt}/{attempts}: {e}", flush=True)
    st = g.st()
    require(st["map"] == "SaffronCity", f"Saffron City: {g.pos()}")
    require("FLAG_WORLD_MAP_SAFFRON_CITY" in st["flags"],
            "Saffron City's own world-map flag (the city was really walked)")
    require("FLAG_GOT_TEA" in st["flags"], "the tea lady's own flag")
    require(g.bag_count("TEA") == 0,
            f"the guard drank the tea — the bag still carries it: {st['bag']}")
    print(f"  [saffron] the tea paid: bag {st['bag']}", flush=True)
    saffron_gym_door(g, road_item(g))
    st = g.st()
    require(st["x"] == SAFFRON_GYM_APPROACH[0]
            and st["y"] == SAFFRON_GYM_APPROACH[1] + 1,
            f"not in front of the gym door: {g.pos()}")
    require("FLAG_BADGE04_GET" in st["flags"], "the Rainbow Badge still stands")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 4,
            f"four badges (the fifth is the story's to give): "
            f"{[f for f in st['flags'] if 'BADGE' in f]}")
    print(f"  [saffron] Saffron City: money {st['money']}, bag {st['bag']}, "
          f"trainers {st['trainers']}, dex {st['dex']}, "
          f"party {[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
          flush=True)
    ev("m17", st)


# ── m18: the Game Corner's poster and the Rocket Hideout ────────────────
#
# Celadon's Game Corner: the Rocket at (11,2) guards the poster at (11,1), and
# the switch behind it opens the stairwell at (15,2) into
# `RocketHideout_B1F` — the cartridge's own four floors:
#
#   * B1F: the entry pad (12,2), the (17,2) stair to B2F's (28,2), the
#     (15,30) stair to B2F's (23,12), and the (20..21, 19..21) barrier
#     Grunt5's own defeat clears;
#   * B2F: the big arrow hall — the spin tiles (`MB_SPIN_*`, each run ending
#     on a `MB_STOP_SPINNING`) — and the lift's own pads (28,16)/(29,16),
#     `MB_WARP_DOOR`s behind the (28,17) landing;
#   * B3F: the second arrow hall, with the (18,2) stair up and the (15,18)
#     stair down to B4F;
#   * B4F: two halves **only the lift joins**.  The west half holds the stair
#     landing (11,15), Grunt1's post at (4,2) and the LIFT KEY he drops (the
#     ball at (3,2)); the east half — reached only by the car — holds the door
#     grunts at (16,14)/(19,14) (their `SetBarrier` at (17..18, 12..13) is what
#     gates Giovanni's room), Giovanni at (19,4), and the SILPH SCOPE ball at
#     (20,5) that his defeat spawns.
#
# The arrows are why the leg walks hop by hop (`hideout_lane`): a tile that
# carries the player on cannot be planned by a BFS, so every hop is a press
# from a known tile with a verified landing.  The two halves of B4F are why
# the Lift Key is not optional — the east half's only door is the car, and the
# car will not move without the key (`goto_if_unset
# FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT`).
GAMECORNER_DOOR = (34, 21)             # CeladonCity w0 -> the Game Corner (9,13)
GAMECORNER_MAT = (9, 13)               # the Game Corner's own exit mat (south arrow)
GAMECORNER_POSTER = (11, 1)            # the switch's own sign (a bg_event)
GAMECORNER_GRUNT = (11, 2)             # the Rocket who guards it (GRUNT_7)
GAMECORNER_STAIRS = (15, 2)            # RocketHideout_B1F w0, hidden until the switch
SAFFRON_WEST_GATE = (8, 27)            # SaffronCity w8 -> Route7_EastEntrance w2
CELADON_CENTER_DOOR = (48, 11)         # CeladonCity w4 -> the Pokémon Center
HIDEOUT_ENTRY = (12, 2)                # RocketHideout_B1F w0's own landing
HIDEOUT_LIFT_APPROACH = (24, 26)       # below B1F's own lift pad (24,25)
B4F_LIFT_LANDING = (20, 23)            # what the car's own B4F pad hands the player
B4F_DOOR_GRUNTS = ((16, 14), (19, 14)) # the two who hold the (17..18, 12..13) barrier
B4F_BARRIER_CHECK = (17, 12)           # '.' once both are beaten
B4F_LIFT_KEY_GRUNT = (4, 2)            # B4F's own guard: his defeat drops the Lift Key
HIDEOUT_LIFT_MAT = (2, 5)              # the car's south-arrow mat (the way out)
HIDEOUT_LIFT_ROWS = ("B1F", "B2F", "B4F", "EXIT")
HIDEOUT_SCOPE = (20, 5)                # the SILPH SCOPE ball
HIDEOUT_SCOPE_STAND = (20, 4)          # the tile above it (the ball is faced down)
B2F_LIFT_APPROACH = (28, 17)           # below B2F's own lift pad (28,16)
B2F_LIFT_PAD = (28, 16)
HIDEOUT_MAZE_SIGN = (2, 4)             # above B2F's Moon Stone ball (2,5)
B1F_BARRIER_TILES = ((20, 19), (21, 19), (20, 20), (21, 20))
B1F_BARRIER_SIGHT = (21, 26)           # Grunt5's (21,27) own sight line, 3 up x21
B1F_BARRIER_NORTH = (20, 18)           # the passage's north mouth
B1F_BARRIER_SOUTH = (20, 21)           # its south side (the walkable shade tile)
B1F_BARRIER_FLAG = "FLAG_DEFEATED_TEAM_ROCKET_GRUNT_12"


def hideout_lane_table(start, rows):
    """Expand a lane's compact rows into the hop list `hideout_lane` walks.

    A row is `(press, count)` / `(press, count, landing)` — a run of `count`
    one-tile steps whose *last* one ends on `landing`, which is where an arrow
    under it carries the player on (`MB_SPIN_*` chains while the landings keep
    being arrows, `MB_STOP_SPINNING` ends the run) — or
    `("warp", press, dest, landing)` for the stair the row above walks onto
    (the press is the one that entered it, kept for the resync)."""
    dxdy = {"up": (0, -1), "down": (0, 1), "left": (-1, 0), "right": (1, 0)}
    hops = []
    cur = start
    for row in rows:
        if row[0] == "warp":
            _, press, dest, landing = row
            hops.append(("warp", cur, press, dest, landing))
            cur = landing
            continue
        press, count = row[0], row[1]
        landing = row[2] if len(row) > 2 else None
        dx, dy = dxdy[press]
        for i in range(count):
            last = i == count - 1
            nxt = landing if last and landing is not None else (cur[0] + dx, cur[1] + dy)
            hops.append(("hop", cur, press, nxt))
            cur = nxt
    return hops


HIDEOUT_DESCENT = hideout_lane_table(HIDEOUT_ENTRY, [
    ("right", 4),                                # B1F: the entry pad to the stair
    ("warp", "right", "RocketHideout_B2F", (28, 2)),
    ("left", 1), ("down", 5), ("left", 6), ("up", 4),      # B2F: the east hall around
    ("warp", "up", "RocketHideout_B3F", (18, 2)),
    ("left", 7), ("down", 5), ("left", 6), ("down", 2),   # B3F: the top-left road
    ("left", 1, (3, 9)),                         # (4,9)'s arrow carries it west
    ("left", 1), ("down", 1),
    ("down", 1, (3, 11)),                        # (2,11)'s arrow carries it east
    ("right", 1), ("down", 3),
    ("down", 1, (5, 15)),                        # (4,15)'s arrow carries it east
    ("down", 1), ("right", 1),
    ("right", 1, (7, 17)),                       # (7,16)'s arrow carries it south
    ("down", 2), ("left", 1), ("down", 1), ("left", 1),   # the south-west corner
    ("down", 5), ("right", 10), ("up", 6),       # the long hall and the climb
    ("warp", "up", "RocketHideout_B4F", (11, 15)),
    ("left", 2), ("up", 8), ("left", 4), ("up", 4), ("left", 2),   # B4F west: the Lift Key
])

HIDEOUT_BACK = hideout_lane_table((3, 3), [
    ("right", 3), ("down", 2), ("right", 5), ("down", 9),  # B4F west: back to the stair
    ("warp", "down", "RocketHideout_B3F", (15, 18)),
    ("down", 2), ("left", 5), ("up", 5),                   # B3F: the room's south road
    ("up", 1, (10, 13)),                         # (10,15)'s arrow carries it north
    ("left", 2), ("up", 1),
    ("up", 1, (8, 10)),                          # (8,12)'s arrow carries it north
    ("up", 1), ("right", 4), ("up", 5), ("right", 6), ("up", 1),
    ("warp", "up", "RocketHideout_B2F", (21, 2)),
    ("down", 2), ("right", 2), ("down", 1), ("right", 2),  # B2F: back to the east hall
    ("down", 1), ("right", 3), ("up", 3),        # ... and to the (28,2) stair's foot
])

# M1038: the lane above used to climb the (28,2) stair to B1F and walk *south
# from B1F north through the barrier passage* to the lift. That passage is
# where the cartridge's own barrier stands while Grunt5 lives
# (`RocketHideout_B1F_OnLoad`'s `call_if_not_defeated …SetBarrier`), and the
# barrier really is a wall now — the corridor south of it (Grunt5, the lift
# pads) is a sealed pocket reachable only by the car (or, with the Moon Stone
# picked up, by walking B2F's panel maze from the east hall to the lift pad,
# which is what a player does: "With the Lift Key in hand, backtrack to floor
# B2F where the first maze is … The elevator is here").
HIDEOUT_MAZE_IN = hideout_lane_table((28, 3), [
    ("left", 1),
    ("down", 3),
    ("left", 6),
    ("up", 1),
    ("left", 4),
    ("left", 1, (15, 5)),   # (17, 5) -> (15, 5)
    ("left", 2),
    ("left", 1, (12, 6)),   # (13, 5) -> (12, 6)
    ("left", 1, (11, 5)),   # (12, 6) -> (11, 5)
    ("up", 1, (10, 4)),     # (11, 5) -> (10, 4)
    ("left", 1, (8, 4)),    # (10, 4) -> (8, 4)
    ("left", 1, (6, 4)),    # (8, 4) -> (6, 4)
    ("left", 2),
    ("left", 1, (2, 4)),    # (4, 4) -> (2, 4)
])  # -> (2, 4), the tile above the Moon Stone ball

HIDEOUT_MAZE_OUT = hideout_lane_table((2, 5), [
    ("down", 3),
    ("right", 1),
    ("down", 1),
    ("right", 1, (5, 9)),   # (3, 9) -> (5, 9)
    ("right", 2),
    ("right", 1, (8, 10)),  # (7, 9) -> (8, 10)
    ("down", 1),
    ("right", 1),
    ("down", 1, (10, 12)),  # (9, 11) -> (10, 12)
    ("down", 1, (10, 14)),  # (10, 12) -> (10, 14)
    ("right", 1),
    ("down", 1),
    ("right", 2),
    ("down", 2),
    ("left", 1, (11, 17)),  # (13, 17) -> (11, 17)
    ("left", 2),
    ("down", 2),
    ("down", 1, (10, 20)),  # (9, 19) -> (10, 20)
    ("right", 5),
    ("up", 2),
    ("right", 1),
    ("up", 1),
    ("right", 12),
])  # -> (28, 17), the tile below the B2F lift pad

HIDEOUT_EAST = hideout_lane_table(B4F_LIFT_LANDING, [
    ("down", 1), ("left", 3), ("up", 9),         # the east half's own corridor
])

HIDEOUT_ROOM = hideout_lane_table((17, 14), [
    ("up", 9), ("right", 2),                     # through the barrier to Giovanni's line
])


def hideout_maze(g, item=ROAD_POTION, mark=None):
    """B2F's panel maze, the way the guide walks it: the east hall's (28,3) to
    the lift pad's (28,17) by the arrows' own one-way lanes. The Moon Stone
    ball at (2,5) sits *on* that route — a player picks it up and the tile
    opens (`finditem`) — so the two halves walk the ball's `take_ball` in
    between."""
    hideout_lane(g, HIDEOUT_MAZE_IN, item, mark)
    take_ball(g, HIDEOUT_MAZE_SIGN, "down", "MOON_STONE", item=item, mark=mark)
    hideout_lane(g, HIDEOUT_MAZE_OUT, item, mark)
    return g.st()


def take_ball(g, stand, face, item_name, item=ROAD_POTION, mark=None):
    """Take the item ball the ball's own tile holds: walk to `stand`, face it,
    press A, and wait for its `finditem` script to land the item in the bag
    (the ball's object then leaves the field — the bag is the hard proof; the
    port's objects also keep reporting at their tile for a frame or two)."""
    for attempt in range(4):
        hideout_field(g, item, mark)
        if (g.st()["x"], g.st()["y"]) != stand:
            walk(g, stand[0], stand[1], tries=900, item=item)
            hideout_field(g, item, mark)
        before = g.bag_count(item_name)
        if before:
            return g.st()
        require((g.st()["x"], g.st()["y"]) == stand,
                f"the ball's own stand {stand} never came: at {g.pos()}")
        g.face(face)
        for _ in range(40):
            g.d.press("a")
            # the press has to be *run*: `hideout_field` returns on its first
            # overworld read when nothing is happening, so the frame budget is
            # this loop's own (the `press` only queues the button).
            g.step(8)
            st = hideout_field(g, item, mark)
            if g.bag_count(item_name) > before:
                print(f"  [hideout] {item_name} taken at {g.pos()}", flush=True)
                return st
            if (st["x"], st["y"]) != stand:
                break
    raise AssertionError(f"the {item_name} ball at {stand} never opened: "
                         f"bag {g.st()['bag']}")


def b1f_barrier_read(g, closed):
    """The four tiles the B1F barrier's own `setmetatile`s paint, read off the
    port's grid: `'#'` while Grunt5 stands, floor once his defeat script has
    run `RemoveBarrier`."""
    grid = g.grid()["grid"]
    chars = {t: grid[t[1]][t[0]] for t in B1F_BARRIER_TILES}
    walls = [t for t, c in chars.items() if c == "#"]
    if closed:
        require(len(walls) == len(B1F_BARRIER_TILES),
                f"the B1F barrier stands while Grunt5 is up: {chars}")
    else:
        require(not walls, f"Grunt5's defeat cleared the B1F barrier: {chars}")
    return chars


def barrier_open(g):
    """Whether B1F's passage is already open (Grunt5 beaten by an earlier run
    of a resumed segment: the map load's `OnLoad` then leaves it unpainted)."""
    grid = g.grid()["grid"]
    return all(grid[y][x] != "#" for (x, y) in B1F_BARRIER_TILES)



def hideout_field(g, item=ROAD_POTION, mark=None, lead_only=False,
                  avoid_disable=False):
    """The hideout's own field loop: fights what a hop's step starts (a sight
    battle, a wild encounter), pages out whatever window rides on top of the
    field, and waits the stair fades out — `nav_to`'s loop, minus the BFS.
    Raises `Whiteout` when the party fainted under it (the leg's ladder owns
    that).  `lead_only` rides through to `road_battle` (M1043's boss rooms)."""
    for _ in range(400):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if g.in_battle_chain(st):
            # the hideout's own fights are a player's: every turn the lead's
            # best answer to the mon in front (`best_move` — `battle_loop`'s
            # first-move default keeps EMBERing a Rock type) and a POTION
            # under 60 % of the bar
            road_battle(g, item=item, floor=0.6, max_iters=8000,
                        lead_only=lead_only, avoid_disable=avoid_disable)
            continue
        if st["mode"] == "dialog":
            g.interact()
            continue
        if st["mode"] == "menu":
            g.d.press("b")
            g.step(6)
            continue
        if st["mode"] == "evolution":
            g.clear_evolution()
            continue
        if st["mode"] == "name":
            g.d.press("b")
            g.step(8)
            continue
        if st["mode"] == "warp" or st.get("script") or st.get("locked"):
            g.step(8)
            continue
        if st["mode"] == "overworld":
            return st
        g.step(8)
    raise AssertionError(f"the hideout's field never came back: {g.pos()}")


def hideout_hop(g, frm, press, landing, item=ROAD_POTION, mark=None):
    """One press from `frm` toward `landing`, then the landing is checked.  The
    press is a plain step, a directional stair step or an arrow (`MB_SPIN_*`:
    the forced movement carries the player on at `MOVE_SPEED_FAST_1`), so the
    wait is "until the player is standing still again" rather than a fixed
    number of frames.  A player whose lane is off its own hop (a whiteout's
    wake-up, a segment booting at a boundary) walks back to `frm` first."""
    st = hideout_field(g, item, mark)
    if (st["x"], st["y"]) != frm:
        walk(g, frm[0], frm[1], tries=900, item=item)
        st = hideout_field(g, item, mark)
    require((st["x"], st["y"]) == frm,
            f"the hideout lane is off its own hop: at {g.pos()}, the lane "
            f"wants {frm} (press {press} -> {landing})")
    g.face(press)
    g.d.press(press)
    for _ in range(50):
        g.step(4)
        st = hideout_field(g, item, mark)
        if (st["x"], st["y"]) == landing and not st.get("moving"):
            return st
    raise AssertionError(f"the {press} press at {frm} never landed on "
                         f"{landing}: at {g.pos()}; the tile ahead reads "
                         f"{g.grid()['grid'][landing[1]][landing[0]]!r}, npcs "
                         f"{[(n.get('x'), n.get('y'), n.get('script')) for n in g.d.npcs()]}")


def hideout_stair(g, frm, press, dest, landing, item=ROAD_POTION, mark=None):
    """The stair the lane presses onto: `frm` is the tile in front of it and the
    press walks the player onto the stair tile, whose own behavior fires on
    arrival (`TryStartWarpEventScript`; `MB_*_STAIR_WARP`s are standing warps).
    The map change is the proof, and `landing` is the tile the destination's own
    warp hands the player to.  Booting a segment at a boundary can leave the
    lane short of `frm`, so the walk to it is a plain `walk`."""
    st = hideout_field(g, item, mark)
    if st["map"] != dest:
        if (st["x"], st["y"]) != frm:
            walk(g, frm[0], frm[1], tries=900, item=item)
            st = hideout_field(g, item, mark)
        require((st["x"], st["y"]) == frm,
                f"the hideout lane is off its own stair: at {g.pos()}, the lane "
                f"wants {frm} (press {press} -> {dest} {landing})")
        g.face(press)
        g.d.press(press)
    for _ in range(120):
        st = hideout_field(g, item, mark)
        if st["map"] == dest:
            break
        g.step(8)
    require(st["map"] == dest,
            f"the {frm} {press} press never reached {dest}: at {g.pos()}")
    require((st["x"], st["y"]) == landing,
            f"the {frm} stair landed at {g.pos()}, not {dest} {landing}")
    return st


def hideout_lane(g, lane, item=ROAD_POTION, mark=None):
    """Walk one of the hideout's lanes: hops and stairs in the order a player
    walks them, every landing verified.

    A hop's own landing can be *occupied*: B2F's `Grunt` is a
    `MOVEMENT_TYPE_LOOK_AROUND` whose home tile is (20,6), and a sight line
    walks him toward the player — he then stays where he stopped (his row is
    `trainerbattle_single` + a box + `end`, no `removeobject`, and a beaten
    trainer keeps his tile in the port too, M568).  A raw press cannot walk
    through an object and `nav_to` will not path *onto* one (M1042: the first
    version of this fix aimed the walk at the occupied tile and the lane died
    with `nav_to(21,6) failed after 40 replans`), so that hop **and the one
    after it** are replaced by a `walk` to the next landing — the corridor's
    rows are wide enough for the one tile around, which is what a player does:
    (22,6) -> (22,5) -> (21,5) instead of (22,6) -> (21,6) -> (21,5)."""
    idx = 0
    while idx < len(lane):
        entry = lane[idx]
        if entry[0] == "warp":
            _, tile, press, dest, landing = entry
            hideout_stair(g, tile, press, dest, landing, item, mark)
        else:
            _, frm, press, landing = entry
            nxt = lane[idx + 1] if idx + 1 < len(lane) else None
            if (nxt is not None and nxt[0] == "hop" and nxt[1] == landing
                    and g.npc_at(*landing) is not None):
                after = nxt[3]
                walk(g, after[0], after[1], tries=40, item=item)
                st = hideout_field(g, item, mark)
                npcs = [(n.get("x"), n.get("y"), n.get("script")) for n in g.d.npcs()]
                require((st["x"], st["y"]) == after and not st.get("moving"),
                        f"the lane's hop {frm} -> {landing} is held by an NPC "
                        f"and the way around to {after} never came: {g.pos()}; "
                        f"npcs {npcs}")
                idx += 2
                continue
            hideout_hop(g, frm, press, landing, item, mark)
        idx += 1
    return hideout_field(g, item, mark)


def celadon_center(g, item=ROAD_POTION):
    """Celadon's own Center: the heal the hideout wants (m16 left the gym with
    a half-empty party) and the door back out.  The door is the `MB_WARP_DOOR`
    at (48,11) and its mat is (48,12), the way m16's road walked it."""
    st = g.st()
    if st["map"] in ("CeladonCity", "CeladonCity_PokemonCenter_1F"):
        heal_at_center(g, CELADON_CENTER_DOOR, "up",
                       "CeladonCity_PokemonCenter_1F", stand=(7, 4))
        leave_center(g)
    return g.st()


def saffron_to_west_gate(g, item=ROAD_POTION):
    """Saffron's own west gate: (8,27) is a `MB_WEST_ARROW_WARP` mat (the
    town's warp to `Route7_EastEntrance`), and the step onto it is the hop —
    m17 walked the other way."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "Route7_EastEntrance":
            return step_off_warp(g)
        if m == "SaffronCity":
            # (8,27) is an `MB_WEST_ARROW_WARP` mat: the approach is from the
            # east (9,27) and the press is *left* (M1064; the old "up" leaned
            # on the port's direction-blind arrival).
            enter_warp(g, SAFFRON_WEST_GATE, "left", "Route7_EastEntrance",
                       item=item)
        else:
            raise Replan(f"m18 cannot reach Saffron's west gate from {g.pos()}")
    raise AssertionError(f"the west gate house never came: {g.pos()}")


def gate_to_route7(g, item=ROAD_POTION):
    """The gate house back to Route 7: its west mat (1,5) is the arrow pad the
    Route 7 door hands the player to (`Route7_EastEntrance` w0/w1), so the step
    onto it lands on Route 7's (15,10) — the tea leg's own hop, reversed."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "Route7":
            return step_off_warp(g)
        if m != "Route7_EastEntrance":
            raise Replan(f"m18 is not in the gate house: {g.pos()}")
        clear_prompts(g)
        enter_warp(g, (1, 5), "left", "Route7", item=item)
    raise AssertionError(f"Route 7 never came through the gate: {g.pos()}")


def route7_to_celadon(g, item=ROAD_POTION):
    """Route 7's west seam: the road's own rows walk west to (1,3) and the map
    connection hands the player to Celadon's (59,13) (the offset -10; m16
    walked it the other way)."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "CeladonCity":
            return st
        if m != "Route7":
            raise Replan(f"m18 cannot reach Route 7 from {g.pos()}")
        spray_repel(g)
        walk(g, 1, 3, tries=900, item=item)
        for _ in range(4):
            if g.st()["map"] != "Route7":
                break
            g.face("left")
            g.d.press("left")
            g.step(24)
            g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "CeladonCity", f"Celadon never came: {g.pos()}")
    return g.st()


def celadon_to_gamecorner(g, item=ROAD_POTION):
    """Celadon's own door (34,21), east of the mart: the street row, then the
    step up into the Game Corner's own mat ((9,13), the house's w0)."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "CeladonCity_GameCorner":
            return step_off_warp(g)
        if m == "CeladonCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "CeladonCity":
            celadon_clear_path(g, (GAMECORNER_DOOR[0], GAMECORNER_DOOR[1] + 1), item)
            take_door(g, (GAMECORNER_DOOR[0], GAMECORNER_DOOR[1] + 1), "up",
                      "CeladonCity_GameCorner", item=item)
        else:
            raise Replan(f"m18 cannot reach the Game Corner from {g.pos()}")
    raise AssertionError(f"the Game Corner never came: {g.pos()}")


def gamecorner_poster(g, item=ROAD_POTION):
    """The poster's own guard and the switch behind it: the Rocket on (11,2)
    is (11,1)'s only approach tile, and his defeat script walks him off the
    screen (`removeobject LOCALID_GAME_CORNER_GRUNT`) — so a player fights him
    by talking (his `sight` is 0), then stands on the tile he held and pushes
    the switch.  The proof is the map itself: the (15,2) block becomes
    `Floor_StairsTop` (`MB_DOWN_RIGHT_STAIR_WARP`), the only 'w' in the grid's
    row 2."""
    for _ in range(12):
        st = hideout_field(g, item)
        guard = g.npc_at(*GAMECORNER_GRUNT)
        if (guard is None
                and g.grid()["grid"][GAMECORNER_STAIRS[1]][GAMECORNER_STAIRS[0]] == "w"):
            print(f"  [hideout] the poster's switch is thrown at {g.pos()}; "
                  f"money {st['money']}", flush=True)
            return st
        # the guard is talked to from below him; the poster's own sign is read
        # from the tile he held (his defeat script walks him off the screen)
        stand = ((GAMECORNER_GRUNT[0], GAMECORNER_GRUNT[1] + 1) if guard is not None
                 else GAMECORNER_GRUNT)
        if (st["x"], st["y"]) != stand:
            walk(g, stand[0], stand[1], tries=700, item=item)
            continue
        g.face("up")
        g.d.press("a")
        g.step(12)
        g.wait("control_ready", 600, must=False)
    raise AssertionError(
        f"the poster's switch never opened the stairwell: {g.pos()}, "
        f"guard {g.npc_at(*GAMECORNER_GRUNT)}, grid row 2 "
        f"{g.grid()['grid'][2]!r}")


def gamecorner_stairs(g, item=ROAD_POTION):
    """The Game Corner's own stairwell: (15,2) after the switch (the tiles
    beside it are the wall the poster's `setmetatile`s drew), stepping onto it
    is the hop into B1F's (12,2).  The player is left standing on that landing —
    the descent's own first hop is the press off it."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "RocketHideout_B1F":
            return st
        if m != "CeladonCity_GameCorner":
            raise Replan(f"m18 cannot reach the stairwell from {g.pos()}")
        enter_warp(g, GAMECORNER_STAIRS, "right", "RocketHideout_B1F", item=item)
    raise AssertionError(f"the hideout's B1F never came: {g.pos()}")


def b4f_lift_key(g, item=ROAD_POTION):
    """B4F's west half: Grunt1 at (4,2) faces down the (4,3) tile the lane walks
    over, so his sight starts the fight (and a player who walks past him into
    his line *talks* to him when the sight does not fire); his defeat script is
    what spawns the LIFT KEY ball at (3,2) (`addobject LOCALID_LIFT_KEY` +
    `clearflag FLAG_HIDE_LIFT_KEY`), and the ball's own scene sets
    `FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT`."""
    for _ in range(8):
        st = hideout_field(g, item)
        if g.bag_count("LIFT_KEY") >= 1:
            print(f"  [hideout] the LIFT KEY in the bag at {g.pos()}", flush=True)
            return st
        if g.npc_at(3, 2) is None:
            # the ball is not up yet: the guard's own battle is what drops it
            if (st["x"], st["y"]) != (B4F_LIFT_KEY_GRUNT[0], B4F_LIFT_KEY_GRUNT[1] + 1):
                walk(g, B4F_LIFT_KEY_GRUNT[0], B4F_LIFT_KEY_GRUNT[1] + 1, tries=900,
                     item=item)
                continue
            g.face("up")
            g.d.press("a")
            g.step(12)
            hideout_field(g, item)
            continue
        walk(g, 3, 3, tries=700, item=item)
        g.face("up")
        g.d.press("a")
        g.step(8)
        for _ in range(240):
            st = g.st()
            if g.bag_count("LIFT_KEY") >= 1:
                break
            if st["mode"] == "dialog":
                g.interact()
                continue
            if st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
                break
            g.step(4)
    require(g.bag_count("LIFT_KEY") >= 1,
            f"the LIFT KEY never reached the bag: {g.st()['bag']}")
    return g.st()


def hideout_lift(g, floor="B4F", item=ROAD_POTION, pad=None):
    """The car, either way.  The pad on the floor the player is leaving is a
    `MB_WARP_DOOR` (B1F's (24,25) faced from (24,26), B4F's (20,23) faced from
    (20,24), B2F's (28,16) faced from (28,17)), the floor list is the ROM's own
    `multichoice` (`…_EventScript_FloorSelect`: B1F / B2F / B4F / EXIT, opened
    on the floor the player came from — `InitElevatorFloorSelectMenuPos` reads
    the dynamic warp), and the ride out is the car's own south-arrow mat (2,5),
    whose `dest_map_name` is None: the warp there is the dynamic one the floor
    list just aimed at `floor`'s pad (B4F (20,23), B1F (24,25)).

    `pad` names the floor whose pad the player boards from (default: the old
    inference — B1F when riding *to* B4F, B4F when riding to B1F); M1038's
    route rides B2F's own pad up to B1F (`pad="B2F"`), the way a player who
    has just come back up the maze reaches the corridor."""
    row = HIDEOUT_LIFT_ROWS.index(floor)
    dest = f"RocketHideout_{floor}"
    if pad == "B2F":
        board, boarding = B2F_LIFT_APPROACH, "RocketHideout_B2F"
    elif pad == "B1F" or (pad is None and floor == "B4F"):
        board, boarding = HIDEOUT_LIFT_APPROACH, "RocketHideout_B1F"
    elif pad in (None, "B4F"):
        board = (B4F_LIFT_LANDING[0], B4F_LIFT_LANDING[1] + 1)
        boarding = "RocketHideout_B4F"
    else:
        raise AssertionError(f"the car has no pad on {pad}")
    chosen = False
    for _ in range(30):
        st = g.st()
        m = st["map"]
        if m == dest:
            return st
        if m == boarding:
            take_door(g, board, "up", "RocketHideout_Elevator", item=item)
            continue
        if m != "RocketHideout_Elevator":
            raise Replan(f"m18 cannot reach the lift from {g.pos()}")
        if st.get("mchoice"):
            cur = st["mchoice"]["cursor"]
            for _ in range(8):
                if cur == row:
                    break
                g.d.press("down" if cur < row else "up")
                g.step(6)
                cur = (g.st().get("mchoice") or {}).get("cursor", cur)
            require(cur == row,
                    f"the floor list's cursor sits on {cur}, not {row} ({floor})")
            g.d.press("a")
            g.step(10)
            chosen = True
            continue
        if st["mode"] == "dialog":
            # the floor list's own "Which floor?" box: one press opens the
            # `multichoice` under it (a player's single A — `interact` would
            # keep pressing and pick a row off the list)
            g.d.press("a")
            g.step(12)
            continue
        if st.get("script") or st.get("locked") or st.get("moving"):
            # the ride's own shake (`AnimateElevator`) owns these frames
            g.step(8)
            continue
        if not chosen:
            if (st["x"], st["y"]) != (0, 3):
                walk(g, 0, 3, tries=300, item=item)
                continue
            g.face("up")
            g.d.press("a")
            g.step(10)
            continue
        # the car is aimed at `floor`: out through its own mat
        enter_warp(g, HIDEOUT_LIFT_MAT, "down", dest, item=item)
    require(g.st()["map"] == dest, f"the car never reached {dest}: {g.pos()}")
    return g.st()


def gamecorner_to_celadon(g, item=ROAD_POTION):
    """Out of the Game Corner: its own front mats are (9..11,13) and the (9,13)
    one is a `MB_SOUTH_ARROW_WARP`, so the step onto it lands in Celadon at the
    (34,21) door (the house's w0) — the walk out of the tea leg's own door."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "CeladonCity":
            return step_off_warp(g)
        if m != "CeladonCity_GameCorner":
            raise Replan(f"m18 is not in the Game Corner: {g.pos()}")
        enter_warp(g, GAMECORNER_MAT, "down", "CeladonCity", item=item)
    raise AssertionError(f"Celadon never came out of the Game Corner: {g.pos()}")


def b1f_to_gamecorner(g, item=ROAD_POTION):
    """B1F's own stairwell back up: (12,2) is the standing warp the Game
    Corner's (15,2) hands the player to (m18's own entry pad), and the step
    onto it climbs out — the walk the lift errand's return trip takes."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "CeladonCity_GameCorner":
            return st
        if m != "RocketHideout_B1F":
            raise Replan(f"m18 is not on the hideout's B1F: {g.pos()}")
        enter_warp(g, HIDEOUT_ENTRY, "left", "CeladonCity_GameCorner", item=item)
    raise AssertionError(f"the Game Corner never came back: {g.pos()}")


def b4f_kit(g, item=ROAD_POTION, mark=None):
    """The room's own kit — B4F east's two door grunts and Giovanni are the
    hideout's hardest fights (three L23 mons twice, then ONIX L25 / RHYRHORN
    L24 / KANGASKHAN L29 at max IVs).

    A **segment booting at `m18c_lift`** inherits whatever the descent's dice
    left: the first archive under that boundary came down with its lead at
    0/116 HP and no REVIVE in the bag (POTION x4 only), and the tail's own
    fights then lost to the segment's own dice twice in a row.  A player in
    that state walks out and back — the car down to B1F, the stairwell, the
    Game Corner's mat, Celadon's Center — and comes straight back down (the
    room's barrier is still standing when they return, which is fine: it is
    the grunts' own).  A fit party skips all of it, so a leg whose own dice
    were kind keeps its fast path."""
    st = g.st()
    if st["map"] != "RocketHideout_B4F":
        raise Replan(f"m18 left B4F's floor: {g.pos()}")
    if party_fit(st):
        return st
    print(f"  [hideout] the party is in no state for the room "
          f"({[(m['sp'], m['lv'], m['hp']) for m in st['party']]}) — the "
          f"Celadon Center and back", flush=True)
    for _ in range(60):
        st = g.st()
        m = st["map"]
        if m == "CeladonCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "RocketHideout_B4F":
            hideout_lift(g, "B1F", item)
        elif m == "RocketHideout_B1F":
            b1f_to_gamecorner(g, item)
        elif m == "CeladonCity_GameCorner":
            gamecorner_to_celadon(g, item)
        elif m == "CeladonCity":
            celadon_center(g, item)
            # the way back down: the Game Corner, the stairwell, the car
            celadon_to_gamecorner(g, item)
            gamecorner_stairs(g, item)
            hideout_lift(g, "B4F", item)
            hideout_lane(g, HIDEOUT_EAST, item)
            st = g.st()
            require(party_fit(st),
                    f"the party is still in no state for the room: "
                    f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}")
            print(f"  [hideout] back at the room's door, party "
                  f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
                  flush=True)
            return st
        elif m == "RocketHideout_Elevator":
            hideout_lift(g, "B1F", item)
        else:
            raise Replan(f"m18 cannot reach Celadon's Center from {g.pos()}")
    raise AssertionError(f"the Center run never came back: {g.pos()}")


def party_fit(st, floor=0.6):
    """Whether the party can take a boss room: nobody fainted, and the lead is
    over `floor` of its bar.  The hideout's own tail asks this before it walks
    into B4F east — a segment booting at a boundary inherits the descent's
    dice, and a fainted lead is not a state the room's own fights can fix."""
    party = st.get("party") or []
    if not party:
        return False
    if any(m["hp"] <= 0 for m in party):
        return False
    lead = party[0]
    return lead["hp"] >= floor * lead["max"]


def b1f_barrier_grunt(g, item=ROAD_POTION, mark=None):
    """B1F's own gate, the way the cartridge plays it — and the two behaviour
    assertions M1038 owes the extractor fix.

    `RocketHideout_B1F_OnLoad` paints the (20..21, 19..20) barrier while
    Grunt5 (21,27, `sight` 3 up the x21 aisle) is unbeaten, and his defeat
    script's `RemoveBarrier` is what takes it down.  The corridor south of the
    passage is a sealed pocket — the only ways in are the car and the maze —
    so a player who wants the way north rides the car down to B1F from B4F's
    own landing first.  Before the fight: the four tiles read `'#'` and the
    walk north is refused.  After: they read floor, and the walk north and
    back crosses them for real.  With the flag already set (a resumed segment
    whose earlier run beat him) the whole step is a no-op."""
    st = g.st()
    if st["map"] != "RocketHideout_B4F":
        raise Replan(f"m18 is not on B4F's floor: {g.pos()}")
    hideout_lift(g, "B1F", item)
    if barrier_open(g):
        # a resumed segment whose earlier run already beat him: the map load's
        # own `OnLoad` left the passage unpainted
        print("  [hideout] B1F's barrier is already down (Grunt5 beaten)",
              flush=True)
        hideout_lift(g, "B4F", item)
        hideout_lane(g, HIDEOUT_EAST, item)
        return g.st()
    closed = b1f_barrier_read(g, closed=True)
    refused = False
    try:
        walk(g, B1F_BARRIER_NORTH[0], B1F_BARRIER_NORTH[1], tries=30, item=item)
    except AssertionError:
        refused = True
    require(refused,
            f"the port walked north across B1F's closed barrier: {g.pos()}")
    print(f"  [hideout] the B1F barrier stands while Grunt5 does "
          f"({closed}); the walk north is refused", flush=True)
    # Grunt5 is talked to (the Game Corner guard's own pattern): his `sight`
    # never fired for a walk up the aisle here, and a trainerbattle starts
    # either way.  `hideout_field` is what fights it.
    trainers0 = g.st()["trainers"]
    for _ in range(40):
        st = hideout_field(g, item, mark)
        if g.st()["trainers"] > trainers0 or barrier_open(g):
            break
        if (st["x"], st["y"]) != B1F_BARRIER_SIGHT:
            walk(g, B1F_BARRIER_SIGHT[0], B1F_BARRIER_SIGHT[1], tries=900,
                 item=item)
            continue
        g.face("down")
        g.d.press("a")
        g.step(12)
    require(g.st()["trainers"] > trainers0,
            f"Grunt5 was never beaten: {g.pos()}")
    open_chars = b1f_barrier_read(g, closed=False)
    walk(g, B1F_BARRIER_NORTH[0], B1F_BARRIER_NORTH[1], tries=900, item=item)
    print(f"  [hideout] Grunt5's defeat cleared the barrier "
          f"({open_chars}); the walk north crossed it", flush=True)
    walk(g, B1F_BARRIER_SOUTH[0], B1F_BARRIER_SOUTH[1], tries=900, item=item)
    hideout_lift(g, "B4F", item)
    hideout_lane(g, HIDEOUT_EAST, item)
    return g.st()


def b4f_door_grunts(g, item=ROAD_POTION, mark=None):
    """B4F's own gate: (16,14) and (19,14) hold the (17..18, 12..13) barrier
    (`RocketHideout_B4F_OnLoad`'s `SetBarrier` runs until *both* are beaten),
    so a player fights them to open Giovanni's room.  Both are talked to from
    below (their `sight` is 0), and the barrier's own tile going walkable is
    the proof that both are down."""
    for _ in range(12):
        st = hideout_field(g, item, mark)
        if mark is not None and g.whiteouts > mark:
            # the party fainted under the fights (the wake-up already healed
            # it): the ladder re-plans; the map read below is the Centre's
            raise Whiteout(g.last_whiteout)
        if st["map"] != "RocketHideout_B4F":
            # a lost battle walked the player out of the hideout: the ladder's
            # own re-plan is the caller's, not this function's
            raise Replan(f"m18 left B4F's floor: {g.pos()}")
        if g.grid()["grid"][B4F_BARRIER_CHECK[1]][B4F_BARRIER_CHECK[0]] == ".":
            print(f"  [hideout] the door barrier is down at {g.pos()}",
                  flush=True)
            return st
        for tile in B4F_DOOR_GRUNTS:
            if g.grid()["grid"][B4F_BARRIER_CHECK[1]][B4F_BARRIER_CHECK[0]] == ".":
                break
            walk(g, tile[0], tile[1] + 1, tries=900, item=item)
            g.face("up")
            g.d.press("a")
            g.step(12)
            hideout_field(g, item, mark)
            if mark is not None and g.whiteouts > mark:
                raise Whiteout(g.last_whiteout)
    require(g.grid()["grid"][B4F_BARRIER_CHECK[1]][B4F_BARRIER_CHECK[0]] == ".",
            f"the door grunts' barrier never came down: {g.pos()}")
    return g.st()


def b4f_giovanni(g, item=ROAD_POTION, mark=None):
    """Giovanni's own room: the barrier's doorway up to (17,14), the room's
    own column, and his sight line at (19,5) — the port's `sight` table puts
    him facing DOWN with range 2 on B4F (`game.rs`'s override; the ROM's
    object event carries no sight), so the walk onto (19,5) starts the fight.
    His team is ONIX L25 / RHYHORN L24 / KANGASKHAN L29 at max IVs."""
    for _ in range(6):
        st = hideout_field(g, item, mark)
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["map"] != "RocketHideout_B4F":
            raise Replan(f"m18 left B4F's floor: {g.pos()}")
        if "FLAG_HIDE_SILPH_SCOPE" not in st["flags"]:
            print(f"  [hideout] GIOVANNI is down at {g.pos()}, "
                  f"money {st['money']}, bag {st['bag'][-3:]}", flush=True)
            return st
        hideout_lane(g, HIDEOUT_ROOM, item, mark)
        for _ in range(20):
            st = hideout_field(g, item, mark)
            if "FLAG_HIDE_SILPH_SCOPE" not in st["flags"]:
                break
            if (st["x"], st["y"]) == (19, 5):
                g.step(20)          # the sight check's own beat
                continue
            break
    require("FLAG_HIDE_SILPH_SCOPE" not in g.st()["flags"],
            f"GIOVANNI's battle never came: {g.pos()}")
    return g.st()


def b4f_take_scope(g, item=ROAD_POTION, mark=None):
    """The SILPH SCOPE's own ball: Giovanni's defeat spawns it at (20,5)
    (`addobject LOCALID_SILPH_SCOPE` + `clearflag FLAG_HIDE_SILPH_SCOPE`), and
    (20,6) below it is the room's own wall, so a player faces it from (20,4)
    — Giovanni's own tile is the way round."""
    st = hideout_field(g, item)
    if st["map"] != "RocketHideout_B4F":
        raise Replan(f"m18 left B4F's floor: {g.pos()}")
    require(g.npc_at(*HIDEOUT_SCOPE) is not None,
            f"the SILPH SCOPE ball is not on the floor: {g.pos()}")
    walk(g, *HIDEOUT_SCOPE_STAND, tries=900, item=item)
    g.face("down")
    g.d.press("a")
    g.step(8)
    for _ in range(240):
        st = g.st()
        if g.bag_count("SILPH_SCOPE") >= 1:
            break
        if st["mode"] == "dialog":
            g.interact()
            continue
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            break
        g.step(4)
    require(g.bag_count("SILPH_SCOPE") >= 1,
            f"the SILPH SCOPE never reached the bag: {g.st()['bag']}")
    return g.st()


def road_to_hideout(g, item=None, hops=60):
    """From wherever m18's walk is to the Game Corner's back room, one hop at a
    time: Saffron's west gate, Route 7, Celadon's Center (the heal a player
    takes before the hideout) and the city's own door into the Game Corner.
    Every hop is idempotent, so the leg's own ladder can call it again."""
    for _ in range(hops):
        item = item or road_item(g)
        st = g.st()
        m = st["map"]
        if m in ("RocketHideout_B1F", "RocketHideout_B2F", "RocketHideout_B3F",
                 "RocketHideout_B4F", "RocketHideout_Elevator"):
            return st
        if m == "CeladonCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "SaffronCity":
            saffron_to_west_gate(g, item)
        elif m == "Route7_EastEntrance":
            gate_to_route7(g, item)
        elif m == "Route7":
            route7_to_celadon(g, item)
        elif m == "CeladonCity":
            celadon_center(g, item)
            celadon_to_gamecorner(g, item)
        elif m == "CeladonCity_GameCorner":
            if g.npc_at(*GAMECORNER_GRUNT) is None:
                return st
            gamecorner_poster(g, item)
        else:
            raise Replan(f"m18 has no road from {g.pos()}")
    raise AssertionError(f"the Game Corner's back room never came: {g.pos()}")


def m18_silph_scope(g, ev, resume=None):
    """The SILPH SCOPE: Celadon's Game Corner, the Rocket Hideout's four
    floors and GIOVANNI.

    The leg is the cartridge's own mid-game gate — the Scope is what makes the
    Pokémon Tower's ghosts fightable and Mr. Fuji reachable, and that in turn
    is what opens Silph Co. and the Marsh Badge's own story (m17's locked gym
    door).  Everything it does is a player's: the Game Corner's guard is fought
    by talking, the poster's switch is pushed from the tile he held, the arrow
    halls are walked hop by hop, the Lift Key is dropped by its guard, B2F's
    panel maze is walked from the east hall to the lift pad (the Moon Stone
    ball on the way taken), the car is asked for B4F, and the room's two door
    grunts are beaten because their barrier is what stands between the player
    and Giovanni.

    M1038: the way back no longer climbs the (28,2) stair and walks *south
    through B1F's barrier passage* — with the extractor's argument split fixed,
    that passage really is walled while Grunt5 lives, and the corridor south of
    it is the pocket only the car (and the maze) reach.  The maze's own lift
    pad carries the player straight to B4F east, and the tail's first step
    rides back down to B1F to fight Grunt5 and *then* walk the passage north
    and back — the two behaviour assertions the fix owes, on the leg's own
    path.

    M1037 splits the leg at three of its own edges (`SUB_BOUNDARIES`): the
    Game Corner's back room (`m18a_gamecorner`, the road's own end), the Lift
    Key (`m18b_lift_key`, the descent's end) and the car's B4F landing
    (`m18c_lift`, the way back's end), so no segment carries more than one of
    the walk's four long stretches."""
    def road_to_poster():
        road_to_hideout(g)
        print(f"  [hideout] the Game Corner's back room: guard "
              f"{g.npc_at(*GAMECORNER_GRUNT)}, money {g.st()['money']}",
              flush=True)
        at_boundary(g, "m18a_gamecorner")

    def down_to_the_lift_key():
        gamecorner_stairs(g)
        hideout_lane(g, HIDEOUT_DESCENT)
        b4f_lift_key(g)
        at_boundary(g, "m18b_lift_key")

    def back_to_the_lift():
        hideout_lane(g, HIDEOUT_BACK)          # B4F west -> B2F's east hall
        hideout_maze(g)                        # the panel maze -> B2F's lift pad
        hideout_lift(g, "B4F", pad="B2F")      # the car, B2F -> B4F east
        hideout_lane(g, HIDEOUT_EAST)
        at_boundary(g, "m18c_lift")

    trainers0 = g.st()["trainers"]
    attempts = 3
    st = None
    parts = [("m18a_gamecorner", road_to_poster),
             ("m18b_lift_key", down_to_the_lift_key),
             ("m18c_lift", back_to_the_lift)]
    for attempt in range(1, attempts + 1):
        try:
            mark = g.whiteouts
            for part in leg_parts(resume, parts, "m18_silph_scope"):
                part()
                if g.whiteouts > mark:
                    # a lost battle walked the player to the last Centre: the
                    # ladder re-plans from there (the game has already healed)
                    raise Whiteout(g.last_whiteout)
            for step in (b1f_barrier_grunt, b4f_kit, b4f_door_grunts,
                         b4f_giovanni, b4f_take_scope):
                step(g, mark=mark)
                if g.whiteouts > mark:
                    raise Whiteout(g.last_whiteout)
            st = g.st()
            break
        except Whiteout as e:
            if attempt == attempts:
                raise
            print(f"  [hideout] attempt {attempt}/{attempts}: {e} — "
                  f"back to the road", flush=True)
        except Replan as e:
            if attempt == attempts:
                raise
            print(f"  [hideout] attempt {attempt}/{attempts}: {e} — "
                  f"back to the road", flush=True)
        # The wake-up is a Poké Center, and a segment resuming at one of the
        # leg's own sub-boundaries skipped the parts that own the road back
        # *in* (`leg_parts`): the lane still owed would then be walked in
        # whatever map the wake-up left the player in — M1041's seg10 walked
        # `HIDEOUT_BACK`'s own first hop inside Celadon's Center ("the right
        # press at (3,3) never landed on (4,3)", '#' ahead).  So the ladder
        # walks the parts *up to its own resume edge* (all idempotent, and the
        # capture never re-saves a boundary it has already taken), which puts
        # the player exactly where that edge expects them — B4F's west half
        # for `m18b_lift_key`, its east half for `m18c_lift`.  Walking *past*
        # the edge would leave them on the wrong side of B4F's two halves
        # (only the car connects them) and the part still owed would then have
        # no path to its own lane (`(17,15) -> (3,3)` has none).
        if resume is not None and not g.st()["map"].startswith("RocketHideout_"):
            edge = boundary_index(resume)
            for sid, fn in parts:
                if boundary_index(sid) > edge:
                    break
                fn()
    st = g.st()
    require(st["map"] == "RocketHideout_B4F", f"off the hideout's floor: {g.pos()}")
    require("FLAG_WORLD_MAP_ROCKET_HIDEOUT_B1F" in st["flags"],
            "the hideout's own world-map flag (B1F's `OnTransition`)")
    require(g.bag_count("SILPH_SCOPE") == 1, f"the SILPH SCOPE in the bag: {st['bag']}")
    require(g.bag_count("LIFT_KEY") == 1, f"the LIFT KEY still rides: {st['bag']}")
    require("FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT" in st["flags"],
            "the Lift Key's own flag")
    # The Scope's ball is the proof of Giovanni's own script: it only exists
    # after his defeat (`addobject LOCALID_SILPH_SCOPE`) and the bag's copy is
    # what the Tower slice needs; his own body is what his defeat removes.
    require(g.npc_at(19, 4) is None,
            "Giovanni's own body is off the floor (his defeat script removes it)")
    require("FLAG_BADGE04_GET" in st["flags"], "the Rainbow Badge still stands")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 4,
            f"four badges (the fifth is the story's to give): "
            f"{[f for f in st['flags'] if 'BADGE' in f]}")
    require(st["trainers"] > trainers0,
            f"the hideout's Rockets were really fought "
            f"({trainers0} -> {st['trainers']})")
    print(f"  [hideout] the SILPH SCOPE: money {st['money']}, bag {st['bag']}, "
          f"trainers {st['trainers']}, dex {st['dex']}, "
          f"party {[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
          flush=True)
    ev("m18", st)


# ── m19: the Pokémon Tower, Mr. FUJI and the POKé FLUTE ─────────────────
#
# m18's archive leaves the player on RocketHideout_B4F (20,4) with the SILPH
# SCOPE, which is the cartridge's own key to Lavender's Tower: 6F's ghost
# Marowak only opens its battle with the Scope in the bag
# (`PokemonTower_6F_EventScript_MarowakGhost`; `game.rs`'s `marowak_calmed`).
# Without it the block's own box says "The SILPH SCOPE would reveal it..." and
# walks the player back up the stair — the negative the app's own
# `tower_ghost_scope_and_flute` test pins.  The POKé FLUTE Mr. FUJI gives in
# the town's Volunteer House is what wakes the two sleeping Snorlax on later
# legs (Route 12/16), so this is the last errand before Saffron's Silph Co.
#
# The walk: out of the hideout (the car down to B1F, then B1F's (20..21,
# 19..21) passage north — Grunt5's fall in m18's tail is what opened it), the
# Game Corner, Celadon, Route 7's own west door into the Underground Path, the
# tunnel east under Saffron, Route 8, and Lavender Town.  Then the town's
# Center and the Tower: 1F's (18,9) stair and every floor's own after it (2F's
# sits behind the rival's walk-on row, which 2F's own shape makes
# unavoidable), 6F's ghost, and 7F — the three Rockets who hold Mr. FUJI, then
# his own box, which warps the player into the Volunteer House where the flute
# is given.
LAVENDER_CENTER_DOOR = (6, 5)           # LavenderTown w1 -> the Pokémon Center
TOWER_DOOR = (18, 6)                    # LavenderTown w0 -> PokemonTower_1F (11,18)
TOWER_RIVAL_BODY = (16, 5)              # 2F: the rival himself
TOWER_RIVAL_CORNER = (18, 6)            # 2F: the row-6 corner clear of both his rows
TOWER_GHOST_STAND = (12, 15)            # 6F: above the ghost's own (12,16) row
TOWER_GHOST_ROWS = ((11, 15), (12, 16))  # 6F: the two tiles the ghost's row fires on
TOWER_FUJI = (11, 4)                    # 7F: Mr. FUJI's own tile
TOWER_FUJI_STAND = (11, 5)              # the corridor tile that faces him
HOUSE_FUJI = (3, 3)                     # the Volunteer House's Mr. FUJI
HOUSE_FUJI_STAND = (3, 4)
# The tower's stairwell, floor by floor: the floor the stair starts on, the
# tile a player stands on to take it, the press that takes it, and where it
# lands.  Every stair is a standing warp (0x6C..0x6F) — the step onto it is
# the ride, like the hideout's own stairwell.  The approach is *not* always
# the tile below: the driver's own BFS plans over the port's grid, which marks
# warp tiles unwalkable (`NAV_BLOCKED`'s 'w'), and 2F's (4,11) pocket is only
# reachable *through* its own stair — so that one is taken from above.
TOWER_STAIRS = [
    ("PokemonTower_1F", (18, 10), "up", "PokemonTower_2F", (18, 10)),
    ("PokemonTower_2F", (4, 9), "down", "PokemonTower_3F", (4, 10)),
    ("PokemonTower_3F", (18, 11), "up", "PokemonTower_4F", (18, 10)),
    ("PokemonTower_4F", (4, 11), "up", "PokemonTower_5F", (4, 10)),
    ("PokemonTower_5F", (18, 11), "up", "PokemonTower_6F", (18, 10)),
]
# 6F's own stair up to 7F ((11,16)): its approach is the (11,15) tile above
# it, which is also one of the ghost's two rows (the other, (12,16), is beside
# it) — so the ghost has to be dealt with first either way.
TOWER_TOP_APPROACH = (11, 15)
# M1068: the floor's own ELIXIR ball — the League run's PP restore (see
# `tower_elixir`).  Its tile is on 4F's row-11 corridor, the row the floor's
# landing-to-west-stair walk already uses.
TOWER_ELIXIR_TILE = (12, 11)
# 7F's three Rockets: their own tile, the tile a player talks to them from and
# the facing that takes.  Their sight lines cross the x11 corridor, so the
# walk up usually starts the fights on its own.
TOWER_GRUNTS = (((9, 6), (10, 6), "left"),
                ((9, 10), (10, 10), "left"),
                ((13, 8), (12, 8), "right"))


def tower_floor(map_name):
    """`PokemonTower_4F` -> 4 (the tower's floors are 1F..7F)."""
    return int(map_name[len("PokemonTower_"):-1])


def tower_kit(g, item=None):
    """The bottle the tower's fights drink: the caller's own if the bag still
    holds it, else whatever `road_item` picks.  The checkpoint this leg starts
    from carries POTIONs and no SUPER_POTIONs (`ROAD_POTION` is the latter) —
    and a name the bag does not hold is a road fight that goes unhealed."""
    if item and g.bag_count(item):
        return item
    return road_item(g)


def tower_field(g, item=None, mark=None):
    """The tower's own field loop — the hideout's own (`hideout_field`), which
    is generic: it fights whatever a step starts with `road_battle` (this leg's
    measure for the tower's Channelers, the 2F rival and 7F's Rockets, M1037
    §5.6), pages the windows out and raises `Whiteout` when the party fainted
    under it.  The name is this leg's: what a reader of m19 wants is the
    tower's field."""
    return hideout_field(g, tower_kit(g, item), mark)


def tower_step(g, x, y, item=None, mark=None, tries=8):
    """One walk of the tower's corridors, with the leg's own hand on the
    fights: the driver's `walk` (nav_to with `fight=False`) stops at every
    sight line and wild mon it starts and takes it with `road_battle`, and
    `avoid=False` skips the sight-cone detour — the tower's corridors are what
    the cones cover, so the battle *is* the road.  Idempotent, so a segment
    booting at a boundary walks the same road again."""
    for _ in range(tries):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["mode"] == "overworld" and (st["x"], st["y"]) == (x, y):
            return st
        walk(g, x, y, tries=40, item=tower_kit(g, item), avoid=False)
    raise AssertionError(f"the tower walk to ({x}, {y}) never came: "
                         f"{g.pos()} ({g.st()['mode']})")


def tower_gate(g, item=ROAD_POTION):
    """Lavender Town's own Tower door: (18,6) is the town's w0, entered from
    the (18,7) tile below it, and it hands the player to 1F's (11,18) mat."""
    for _ in range(8):
        st = g.st()
        if st["map"].startswith("PokemonTower_"):
            return st
        if st["map"] == "LavenderTown_PokemonCenter_1F":
            leave_center(g)
        elif st["map"] == "LavenderTown":
            enter_warp(g, TOWER_DOOR, "up", "PokemonTower_1F", item=item)
        else:
            raise Replan(f"m19 cannot reach the Tower from {g.pos()}")
    require(g.st()["map"] == "PokemonTower_1F",
            f"the Tower's own 1F never came: {g.pos()}")
    return g.st()


def tower_stair(g, approach, press, dest, landing, item=ROAD_POTION, mark=None):
    """One of the tower's staircases: walk to `approach`, `press` onto the
    stair (a standing warp — the step *is* the ride), and check both the map
    and the landing."""
    stair = (approach[0], approach[1] + {"up": 1, "down": -1}[press])
    for _ in range(30):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["map"] == dest:
            break
        tower_step(g, *approach, item=item, mark=mark)
        g.face(press)
        g.d.press(press)
        g.step(16)
        tower_field(g, item, mark)
    st = g.st()
    require(st["map"] == dest,
            f"the {stair} stair never reached {dest}: {g.pos()}")
    require((st["x"], st["y"]) == landing,
            f"the {stair} stair landed at {g.pos()}, not {dest} {landing}")
    return st


def tower_rival(g, item=ROAD_POTION, mark=None):
    """2F's own gate: the rival waits beside his row and his two walk-on tiles
    ((17,5) and (16,6)) are the *only* way between 2F's east hall and its west
    stairwell — the room's shape makes the fight part of the walk.  His row's
    box plays first (the exclamation, his walk-in, the intro), then
    `tower_field`'s `road_battle` takes the four-mon team.  His defeat's own
    `removeobject` is the idempotence: a resumed run finds his tile empty."""
    st = g.st()
    require(st["map"] == "PokemonTower_2F",
            f"m19 is not on the tower's 2F: {g.pos()}")
    if g.npc_at(*TOWER_RIVAL_BODY) is None:
        print("  [tower] 2F's rival is already off the floor", flush=True)
        return st
    for _ in range(30):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if g.npc_at(*TOWER_RIVAL_BODY) is None:
            break
        if (st["x"], st["y"]) != TOWER_RIVAL_CORNER:
            tower_step(g, *TOWER_RIVAL_CORNER, item=item, mark=mark)
            continue
        # two tiles west is the (16,6) row: a press is one tile, so press
        # twice (the scene locks the field the moment the row fires, and the
        # rest of the presses are dropped)
        g.face("left")
        for _ in range(2):
            g.d.press("left")
            g.step(20)
        tower_field(g, item, mark)
    st = g.st()
    require(g.npc_at(*TOWER_RIVAL_BODY) is None,
            f"the tower's rival is still on 2F: {g.pos()} "
            f"trainers {st['trainers']}")
    print(f"  [tower] the 2F rival is down: trainers {st['trainers']}, "
          f"money {st['money']}", flush=True)
    return st


def tower_climb(g, item=ROAD_POTION, mark=None):
    """Every stair from the floor the player stands on up to 6F, in order: the
    town's own gate first when the town is still under them, then the five
    staircases (2F's behind the rival).  Idempotent — a floor already behind
    the player is skipped — which is what both the leg's ladder and a segment
    booting at the tower's own boundary need."""
    if g.st()["map"] == "LavenderTown":
        tower_gate(g, item)
    st = g.st()
    require(st["map"].startswith("PokemonTower_"),
            f"m19 is not in the Tower: {g.pos()}")
    here = tower_floor(st["map"])
    for frm, approach, press, dest, landing in TOWER_STAIRS:
        if tower_floor(frm) < here:
            continue
        require(g.st()["map"] == frm,
                f"the Tower's stairwell is off its own floor: {g.pos()} "
                f"(the walk wants {frm})")
        if frm == "PokemonTower_2F":
            tower_rival(g, item, mark)
        if frm == "PokemonTower_4F":
            tower_elixir(g, item, mark)
        tower_stair(g, approach, press, dest, landing, item, mark)
        here = tower_floor(dest)
    require(g.st()["map"] == "PokemonTower_6F",
            f"the Tower's 6F never came: {g.pos()}")
    return g.st()


def tower_elixir(g, item=None, mark=None):
    """4F's own ELIXIR ball — the one PP restore in Kanto the bag can carry to
    the League (M1068).  Why here and not the ETHER/MAX_ETHER balls: the ETHER
    family restores a *single* move and opens a move-choice menu on the field
    (`bag_use.rs`'s `OpenMoveChoice`), which the harness has no cursor for;
    an ELIXIR restores every move and needs no menu, so one page walk through
    `field_use_item` is the whole use.  The ball sits at (12,11) on the row
    the floor's own corridor runs along, and `take_item_ball` walks to its
    south side — the pickup costs the Tower climb one step aside.

    Idempotent: the ball's own `FLAG_HIDE_POKEMON_TOWER_4F_ELIXIR` says the
    pickup already happened (a segment booting above 4F never comes back down
    for it, and the leg's ladder may re-cross the floor after a whiteout)."""
    st = g.st()
    require(st["map"] == "PokemonTower_4F",
            f"the ELIXIR ball is on the Tower's 4F: {g.pos()}")
    if "FLAG_HIDE_POKEMON_TOWER_4F_ELIXIR" in st["flags"]:
        return st
    if g.bag_count("ELIXIR"):
        return st
    mark = g.whiteouts if mark is None else mark
    take_item_ball(g, TOWER_ELIXIR_TILE[0], TOWER_ELIXIR_TILE[1],
                   approach="left", item=item or ROAD_POTION)
    if g.whiteouts > mark:
        raise Whiteout(g.last_whiteout)
    st = g.st()
    require("FLAG_HIDE_POKEMON_TOWER_4F_ELIXIR" in st["flags"],
            f"the ELIXIR ball's own flag: {st['bag'][-5:]}")
    print(f"  [tower] the ELIXIR ball: bag {st['bag'][-5:]}", flush=True)
    return st


def tower_purify(g, item=None, mark=None):
    """5F's own purified zone — the Tower's only heal, and where a whiteout
    inside the seven floors wakes the player (its 3x3 of rows 8..10 runs
    `HealPlayerParty`, and the (9,8) row re-arms it).  The leg takes the trip
    down only when the lead cannot carry what is ahead (`party_fit`, M1037's
    own measure): a fit party walks nothing at all, so the good dice keep the
    short road.

    Returns whether the walk down happened — the caller owes the climb back
    up."""
    if party_fit(g.st(), 0.6):
        return False
    if tower_floor(g.st()["map"]) > 5:
        # 6F's own down-stair: its (18,10) tile, entered from (18,9) above
        tower_stair(g, (18, 9), "down", "PokemonTower_5F", (18, 10), item, mark)
    before = [(m["sp"], m["hp"]) for m in g.st()["party"]]
    # (9,8) first: the zone's own re-arm row (its second trigger sets
    # VAR_TEMP_1 back to 0), then a free tile inside the 3x3 — (11,9) is the
    # Cleanse Tag ball's own tile and the driver's BFS will not walk onto it
    tower_step(g, 9, 8, item=item, mark=mark)
    tower_step(g, 11, 8, item=item, mark=mark)
    st = tower_field(g, item, mark)
    print(f"  [tower] 5F's purified zone: {before} -> "
          f"{[(m['sp'], m['hp']) for m in st['party']]}", flush=True)
    return True


def tower_ghost(g, item=ROAD_POTION, mark=None):
    """6F's own gate, and the SILPH SCOPE's proof.

    The ghost's two rows sit on (11,15) and (12,16) — the only tiles that
    reach the 7F stair at (11,16) (its one other neighbour, (11,17), is a
    dead-end pocket only the stair itself opens) — so the block is on the
    leg's own path.  With the Scope in the bag the row is
    `setwildbattle SPECIES_MAROWAK, 30` + `StartMarowakBattle`, and the port's
    executor answers it with `story_battle = "marowak_calmed"`; without it the
    box refuses and walks the player back.  The fight is read here (the
    MAROWAK L30 it must be), then taken with `road_battle`."""
    st = g.st()
    require(st["map"] == "PokemonTower_6F",
            f"m19 is not on the tower's 6F: {g.pos()}")
    if "marowak_calmed" in st["flags"]:
        print("  [tower] 6F's ghost is already calmed", flush=True)
        return st
    require(g.bag_count("SILPH_SCOPE") == 1,
            f"the ghost's own key is not in the bag: {st['bag']}")
    # The two rows are the ghost's own; the *walk* to the stand tile routes
    # around them (`extra_blocked`), or the trigger fires inside the walk and
    # `road_battle` takes the fight with nothing left to read the foe from —
    # (12,15) is still reachable that way (12,14 -> 12,15).
    for _ in range(30):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if "marowak_calmed" in st["flags"]:
            break
        if g.in_battle_chain(st):
            road_battle(g, item=tower_kit(g, item), floor=0.6)
            continue
        if (st["x"], st["y"]) == TOWER_GHOST_STAND:
            break
        g.nav_to(*TOWER_GHOST_STAND, tries=40, item=tower_kit(g, item),
                 fight=False, extra_blocked=TOWER_GHOST_ROWS)
    foe = None
    for _ in range(60):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if "marowak_calmed" in st["flags"]:
            break
        if g.in_battle_chain(st):
            # The battle screen is not up yet on the first read (the mode is
            # the encounter's own opening, where the debug state carries no
            # `battle` object at all): wait for the *battle* screen before
            # reading, or the foe's name is gone by the time `road_battle` has
            # the fight (the assertion below is what pins MAROWAK L30).
            for _ in range(200):
                if g.st()["mode"] in ("battle", "dbattle"):
                    break
                g.step(2)
            b = g.battle_state()
            if b.get("foe"):
                foe = (b.get("foe"), b.get("foe_lv"))
            else:
                print(f"  [tower] the ghost's own row reads "
                      f"{g.st()['mode']} with no foe named: "
                      f"{json.dumps(g.battle_state())[:200]}", flush=True)
            road_battle(g, item=tower_kit(g, item), floor=0.6)
            continue
        if st["mode"] == "dialog":
            g.interact()
            continue
        if st["mode"] == "menu":
            g.d.press("b")
            g.step(6)
            continue
        if st.get("script") or st.get("locked") or st["mode"] == "warp":
            g.step(8)
            continue
        if (st["x"], st["y"]) != TOWER_GHOST_STAND:
            tower_step(g, *TOWER_GHOST_STAND, item=item, mark=mark)
            continue
        g.face("down")
        g.d.press("down")
        g.step(16)
    st = g.st()
    require("marowak_calmed" in st["flags"],
            f"the 6F ghost was never calmed: {g.pos()} "
            f"{[f for f in st['flags'] if 'marowak' in f]}")
    require(foe == ("MAROWAK", 30),
            f"the ghost's own fight was {foe}, not MAROWAK L30")
    print(f"  [tower] 6F's ghost is calmed ({foe[0]} L{foe[1]}, the SILPH "
          f"SCOPE in the bag): dex {st['dex']}, bag {st['bag']}", flush=True)
    return st


def tower_seven(g, item=ROAD_POTION, mark=None):
    """7F: the three Rockets who hold Mr. FUJI, then his own box.  The grunts
    stand off the x11 corridor with their sight lines across it, so the walk
    up usually starts the fights; one the walk did not catch is *talked* to
    (the Game Corner guard's own pattern — a couple of the port's movement
    types do not fire a sight line, M1038 §8.1).  Mr. FUJI's script then warps
    the player into the Volunteer House, and the map change is the proof."""
    st = g.st()
    require(st["map"] == "PokemonTower_7F",
            f"m19 is not on the tower's 7F: {g.pos()}")
    fought = 0
    for body, stand, face in TOWER_GRUNTS:
        before = g.st()["trainers"]
        for _ in range(12):
            st = tower_field(g, item, mark)
            if st["trainers"] > before:
                # his defeat is counted: the tile check below is only a hint
                # (a sight line walks him off his own tile before the battle)
                fought += 1
                break
            if g.npc_at(*body) is None:
                break
            tower_step(g, *stand, item=item, mark=mark)
            g.face(face)
            g.d.press("a")
            g.step(12)
    st = tower_field(g, item, mark)
    require(all(g.npc_at(*b) is None for b, _, _ in TOWER_GRUNTS),
            f"7F's Rockets still stand: "
            f"{[(b, g.npc_at(*b)) for b, _, _ in TOWER_GRUNTS]}")
    print(f"  [tower] 7F's Rockets are down ({fought} of them fought here): "
          f"trainers {st['trainers']}, money {st['money']}", flush=True)
    for _ in range(20):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["map"] == "LavenderTown_VolunteerPokemonHouse":
            break
        require(g.npc_at(*TOWER_FUJI) is not None,
                f"Mr. FUJI is not on 7F: {g.pos()}")
        tower_step(g, *TOWER_FUJI_STAND, item=item, mark=mark)
        g.face("up")
        g.d.press("a")
        g.step(12)
        tower_field(g, item, mark)
    require(g.st()["map"] == "LavenderTown_VolunteerPokemonHouse",
            f"Mr. FUJI's own escort never came: {g.pos()}")
    print("  [tower] Mr. FUJI is out of the Tower (the house at (4,7))",
          flush=True)
    return g.st()


def house_flute(g, item=ROAD_POTION, mark=None):
    """The Volunteer House: Mr. FUJI (3,3) gives the one-time POKé FLUTE
    (`FLAG_GOT_POKE_FLUTE`), and the walk out of the house's own mat (4,7)
    lands the player back in the town — where the leg (and its archive)
    ends."""
    st = g.st()
    require(st["map"] == "LavenderTown_VolunteerPokemonHouse",
            f"m19 is not in the Volunteer House: {g.pos()}")
    for _ in range(20):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if g.bag_count("POKE_FLUTE"):
            break
        require(g.npc_at(*HOUSE_FUJI) is not None,
                f"Mr. FUJI is not in his own house: {g.pos()}")
        tower_step(g, *HOUSE_FUJI_STAND, item=item, mark=mark)
        g.face("up")
        g.d.press("a")
        g.step(12)
        tower_field(g, item, mark)
    require(g.bag_count("POKE_FLUTE") == 1,
            f"the POKé FLUTE never came: bag {g.st()['bag']}")
    st = g.st()
    print(f"  [tower] the POKé FLUTE: money {st['money']}, bag {st['bag']}, "
          f"party {[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
          flush=True)
    take_door(g, (4, 6), "down", "LavenderTown", item=item)
    require(g.st()["map"] == "LavenderTown",
            f"the house's own door never came: {g.pos()}")
    return g.st()


def route8_to_lavender(g, item=ROAD_POTION):
    """Route 8's own east seam: the road's rows 9..11 at x71 are the town's
    connection (Lavender's (0, y) column), so the hop is the road east to
    (70,10) and one press east off it — m16's `lavender_to_route8` is the same
    seam walked the other way."""
    for _ in range(10):
        m = g.st()["map"]
        if m == "LavenderTown":
            return step_off_warp(g)
        if m == "Route8":
            # `avoid=False`: the road's own trainers fence the lane (the
            # sight-cone detour spent 900 replans and crossed anyway), so the
            # walk fights its way east
            walk(g, 70, 10, tries=900, item=item, avoid=False)
            for _ in range(3):
                if g.st()["map"] != "Route8":
                    break
                g.face("right")
                g.d.press("right")
                g.step(24)
                g.wait("control_ready", 600, must=False)
        elif m == "Route8_WestEntrance":
            # the gate house beside the door, not the tunnel: a player who
            # wandered in walks back out onto the road
            take_door(g, (6, 7), "down", "Route8", item=item)
        else:
            raise Replan(f"m19 cannot reach Lavender from {g.pos()}")
    require(g.st()["map"] == "LavenderTown",
            f"Lavender never came: {g.pos()}")
    return g.st()


def celadon_to_lavender(g, item=None, hops=90):
    """Celadon to Lavender the short way — the one this leg's own map writes:
    Route 7's east lane, the road's own west door (7,14) into the Underground
    Path's west entrance, the tunnel east (the 80-wide corridor under
    Saffron), the east entrance out onto Route 8, and the road's own east seam
    into town.  m15's `road_to_lavender` is the long way round (Cerulean, Rock
    Tunnel); every hop here is idempotent, so the leg's whiteout ladder can
    call it again from wherever the game woke the player."""
    for _ in range(hops):
        item = item or road_item(g)
        m = g.st()["map"]
        if m == "LavenderTown":
            return g.st()
        if m == "LavenderTown_PokemonCenter_1F":
            leave_center(g)
        elif m in ("CeladonCity", "CeladonCity_PokemonCenter_1F"):
            celadon_to_route7(g, item)
        elif m == "Route7":
            take_door(g, (7, 15), "up", "UndergroundPath_WestEntrance",
                      item=item)
        elif m == "UndergroundPath_WestEntrance":
            take_door(g, (7, 5), "up", "UndergroundPath_EastWestTunnel",
                      item=item)
        elif m == "UndergroundPath_EastWestTunnel":
            take_door(g, (75, 3), "right", "UndergroundPath_EastEntrance",
                      item=item)
        elif m == "UndergroundPath_EastEntrance":
            take_door(g, (6, 7), "down", "Route8", item=item)
        elif m == "Route8":
            route8_to_lavender(g, item)
        else:
            raise Replan(f"m19 has no road from {g.pos()}")
    raise AssertionError(f"Lavender never came: {g.pos()}")


def m19_poke_flute(g, ev, resume=None):
    """The Pokémon Tower: the 6F ghost calmed under the SILPH SCOPE, Mr. FUJI
    rescued and the POKé FLUTE in the bag.

    The leg is the Scope's own errand — m18's prize is what makes the Tower's
    ghost fightable and Mr. FUJI reachable, and the flute is what opens
    Routes 12/16's Snorlax and, behind them, the rest of the save file.  It
    starts on B4F (m18's own archive): the car down to B1F, the (20..21,
    19..21) passage north that Grunt5's fall opened, the Game Corner, Celadon
    (its Center first — the road's own attrition), Route 7, the Underground
    Path under Saffron, Route 8, Lavender Town, its Center, and then the Tower
    floor by floor.  2F's rival row is on the only road between the floor's
    landing and its west stair; 6F's ghost holds the 7F stair; 7F is the three
    Rockets and Mr. FUJI, whose own box walks the player into the Volunteer
    House for the flute.

    M1041 splits the leg at three of its own edges (`SUB_BOUNDARIES`): the
    hideout's own exit door (`m19a_out`, back in Celadon), the town's own map
    (`m19b_lavender`, healed and ready for the Tower) and the Tower's own 6F
    (`m19c_tower`, the ghost still ahead) — so no segment carries more than
    one of the walk's four long stretches."""
    def out_of_the_hideout():
        if g.st()["map"].startswith("RocketHideout_"):
            hideout_lift(g, "B1F")
            b1f_to_gamecorner(g)
            gamecorner_to_celadon(g)
        at_boundary(g, "m19a_out")

    def to_lavender():
        # Idempotent, and *aware of where the ladder can wake the player*: the
        # Tower's own 5F carries a heal (its purified zone, the map's
        # `…_EventScript_PurifiedZone`), so a whiteout inside the Tower wakes
        # them five floors up rather than in the town — the road is already
        # behind them then, and only the boundary is still owed (the capture's
        # hook keeps the first crossing's archive, so re-crossing is safe).
        st = g.st()
        if not (st["map"].startswith("PokemonTower_")
                or st["map"] == "LavenderTown_VolunteerPokemonHouse"):
            celadon_center(g)
            celadon_to_lavender(g)
        at_boundary(g, "m19b_lavender")

    def up_the_tower():
        if g.st()["map"] in ("LavenderTown", "LavenderTown_PokemonCenter_1F"):
            heal_at_center(g, LAVENDER_CENTER_DOOR, "up",
                           "LavenderTown_PokemonCenter_1F", stand=(7, 4))
            leave_center(g)
            # the town's own shelf before the Tower: seven floors of trainers
            # on one lead want a bottle the bag actually holds (m16 stocked
            # here for the same reason; the checkpoint's bag carries POTIONs
            # and nothing stronger)
            lavender_mart(g, super_potions=5)
            st = g.st()
            print(f"  [tower] the Tower's own kit: bag {st['bag']}, party "
                  f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
                  flush=True)
        tower_climb(g, mark=mark)
        at_boundary(g, "m19c_tower")

    def the_ghost_and_the_flute():
        # `tower_climb` is the ladder's own road back (a whiteout wakes the
        # player at 5F's purified zone, or a segment boots at the 6F edge the
        # boundary saved): it is idempotent, so whatever floor they are on is
        # where the climb resumes.
        tower_climb(g, mark=mark)
        # the Tower's own heal twice: once before the ghost and once before
        # 7F's three Rockets (each is a zero-cost no-op while the lead is fit)
        if tower_purify(g, mark=mark):
            tower_climb(g, mark=mark)
        tower_ghost(g, mark=mark)
        if tower_purify(g, mark=mark):
            tower_climb(g, mark=mark)
        tower_stair(g, TOWER_TOP_APPROACH, "down", "PokemonTower_7F",
                    (11, 16), None, mark)
        tower_seven(g, mark=mark)
        house_flute(g, mark=mark)

    st = g.st()
    trainers0, dex0 = st["trainers"], st["dex"][0]
    attempts = 3
    for attempt in range(1, attempts + 1):
        try:
            mark = g.whiteouts
            for part in leg_parts(
                    resume, [("m19a_out", out_of_the_hideout),
                             ("m19b_lavender", to_lavender),
                             ("m19c_tower", up_the_tower)],
                    "m19_poke_flute"):
                part()
                if g.whiteouts > mark:
                    raise Whiteout(g.last_whiteout)
            the_ghost_and_the_flute()
            # the errand is done: a player heals before leaving the town, and
            # so does the checkpoint — the next leg (Silph Co.) starts from
            # *this* archive's party, and three fainted members are a state
            # no segment can fix on its own
            heal_at_center(g, LAVENDER_CENTER_DOOR, "up",
                           "LavenderTown_PokemonCenter_1F", stand=(7, 4))
            leave_center(g)
            break
        except (Whiteout, Replan) as e:
            if attempt == attempts:
                raise
            print(f"  [tower] attempt {attempt}/{attempts}: {e} — "
                  f"back onto the road", flush=True)
    st = g.st()
    require(st["map"] == "LavenderTown",
            f"the town's own map never came back: {g.pos()}")
    require("FLAG_WORLD_MAP_LAVENDER_TOWN" in st["flags"],
            "the town's own world-map flag (its `OnTransition`)")
    require("marowak_calmed" in st["flags"],
            "the 6F ghost's own flag (the SILPH SCOPE's branch was taken)")
    # M1042: the Tower's Fuji runs his own row now (`PokemonTower_7F_EventScript_
    # MrFuji`, `crates/firered-app/src/game.rs`): the three flags it writes are
    # the state the whole town reads.  `FLAG_HIDE_TOWER_FUJI` takes him off the
    # Tower's 7F (the M1041 §5 gap: walking back up found him there again),
    # `FLAG_HIDE_POKEHOUSE_FUJI` puts him in the house, and
    # `FLAG_RESCUED_MR_FUJI` is what Saffron's door guard
    # (`SaffronCity_OnTransition` + `…DoorGuardGrunt`), Lavender's CooltrainerF
    # and the house's Youngster branch on — the flag the port used to answer
    # with its own `marowak_calmed` spelling.
    require("FLAG_RESCUED_MR_FUJI" in st["flags"],
            f"Mr. FUJI's rescue flag (the Tower row's own `setflag`): "
            f"{[f for f in st['flags'] if 'FUJI' in f]}")
    require("FLAG_HIDE_TOWER_FUJI" in st["flags"],
            f"the Tower's own Fuji is off its floor: "
            f"{[f for f in st['flags'] if 'FUJI' in f]}")
    require("FLAG_HIDE_POKEHOUSE_FUJI" not in st["flags"],
            f"the house's Fuji is there (the row's `clearflag`): "
            f"{[f for f in st['flags'] if 'FUJI' in f]}")
    require("FLAG_GOT_POKE_FLUTE" in st["flags"]
            and "poke_flute" in st["flags"],
            f"the door guard's own key (Mr. FUJI's rescue): "
            f"{[f for f in st['flags'] if 'FLUTE' in f or 'FUJI' in f]}")
    require(g.bag_count("POKE_FLUTE") == 1, f"the POKé FLUTE: {st['bag']}")
    require(g.bag_count("SILPH_SCOPE") == 1,
            f"the SILPH SCOPE still rides: {st['bag']}")
    require("FLAG_BADGE04_GET" in st["flags"], "the Rainbow Badge still stands")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 4,
            f"four badges (the fifth is the story's to give): "
            f"{[f for f in st['flags'] if 'BADGE' in f]}")
    require(st["trainers"] > trainers0,
            f"the Tower's trainers were really fought "
            f"({trainers0} -> {st['trainers']})")
    require(st["dex"][0] > dex0,
            f"the ghost's own dex entry (MAROWAK was unveiled): "
            f"{dex0} -> {st['dex'][0]}")
    print(f"  [tower] the POKé FLUTE: money {st['money']}, bag {st['bag']}, "
          f"trainers {st['trainers']}, dex {st['dex']}, "
          f"party {[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
          flush=True)
    ev("m19", st)


# ── m20: SILPH CO. — the CARD KEY, the 7F rival and GIOVANNI ────────────
#
# m19's archive leaves the player at Lavender's Center door with the POKé FLUTE,
# and Mr. FUJI's rescue is what stands Saffron's Silph Co. door guard down
# (M1042's `FLAG_RESCUED_MR_FUJI`, `game.rs`'s own `SaffronCity_OnTransition`
# branch) — so the building is the Marsh Badge's last errand, and its own shape
# is what this leg's walk is built from:
#
#   * 1F..5F is the (31,2)/(28,2)/(30,2)/(28,2) stair chain, every one a
#     standing warp (the step onto the tile *is* the ride, M1037 §1.1);
#   * the CARD KEY's ball sits in 5F's bottom corridor at (22,21) and the ball's
#     own tile blocks its (22,20) side, so the only stand tile is (21,21) east
#     of it.  That corridor is joined to the rest of the floor by three mouths:
#     the x9 column's (9,21) — Grunt1's own body — the x35 column's (35,7) —
#     Grunt2's — and the (10,20) pad, which rides to 9F's (22,18) and back.  The
#     pad is the only one that is not a body, so the leg rides it twice (in for
#     the ball, out for the north walk) — `SILPH_BOUNCE` is that round trip;
#   * 3F's west door (`FLAG_SILPH_3F_DOOR_2`, the (20..21, 11..13) block) is the
#     only way from the (22,y) column to (13,14)'s warp, which is 7F's west
#     pocket — the rival's own two walk-on rows ((2,4)/(2,5), armed while
#     `VAR_MAP_SCENE_SILPH_CO_7F` is 0) sit in front of him there, M783;
#   * 11F's ring (GIOVANNI's room) has one mouth: the door at (5..6, 16..17)
#     (`FLAG_SILPH_11F_DOOR`), faced from the bottom corridor, and his two rows
#     ((5,15)/(6,15)) are the first tiles north of it;
#   * GIOVANNI's defeat is the story's own: `FLAG_HIDE_SAFFRON_ROCKETS` set and
#     `FLAG_HIDE_SAFFRON_CIVILIANS` cleared — the eight street Rockets gone and
#     the civilians back — and the PRESIDENT's MASTER BALL is his item reward.
#     m17's "the gym door is story-locked" assertion is what that flag is *for*
#     (M1033 §1.4/§5): it goes red the moment this leg passes, and the Marsh
#     Badge slice is the one that walks in.
#
# A Silph Co. door opens by being *faced*: the tiles are bg events
# (`silph_doors.rs`), so the leg stands on the tile beside one and presses A,
# and the grid's own read (`#` -> floor) is the proof.
LAVENDER_EAST_LANE = (0, 10)          # LavenderTown's east seam -> Route8 (71,10)
ROUTE8_WEST_APPROACH = (8, 10)        # Route 8's own west mouth
ROUTE8_WEST_MAT = (7, 10)             # Route8 w1 -> Route8_WestEntrance (11,5)
GATE_HOUSE_CITY_APPROACH = (2, 5)     # the gate house's own city door (1,5)
GATE_HOUSE_CITY_DOOR = (1, 5)         # Route8_WestEntrance w1 -> SaffronCity (58,27)
SAFFRON_CENTER_DOOR = (24, 38)        # SaffronCity w6 -> its Pokémon Center
SAFFRON_MART_DOOR = (40, 21)          # SaffronCity w5 -> its Mart
SAFFRON_SILPH_STEP = (33, 31)         # the Silph Co. doorstep (the guard's old post)
SAFFRON_SILPH_DOOR = (33, 30)         # SaffronCity w0 -> SilphCo_1F (8,20)
SAFFRON_ROCKETS = ((22, 15), (46, 13), (25, 33))   # three of the eight street Rockets
SAFFRON_CIVILIAN = (37, 32)           # the Youngster the Rocket takeover hides
SILPH_CARD_KEY = (22, 21)             # 5F: the CARD KEY's own ball
SILPH_CARD_KEY_STAND = (21, 21)       # the corridor tile it is faced from
SILPH_PAD_APPROACH = (10, 19)         # 5F's own pad down to 9F (22,18)
SILPH_PAD = (10, 20)                  # Route8-style pad: a standing warp (0x67)
SILPH_9F_PAD_APPROACH = (21, 18)      # 9F's own tile beside the pad back
SILPH_3F_DOOR_STAND = (22, 13)        # 3F: the tile beside Door2 (21,13)
SILPH_3F_DOOR_TILE = (21, 13)
SILPH_9F_HEAL_STAND = (2, 17)         # 9F: under the woman who puts the party up
SILPH_9F_HEAL = (2, 16)               # her own tile (`…_EventScript_HealWoman`)
SILPH_9F_DOOR2_STAND = (14, 16)       # 9F: the tile beside her room's own door
SILPH_9F_DOOR2_TILE = (13, 16)        # `FLAG_SILPH_9F_DOOR_2`'s bg event
SILPH_11F_DOOR_STAND = (5, 18)        # 11F: the tile below the ring's door
SILPH_11F_DOOR_TILE = (5, 17)
SILPH_RIVAL_BODY = (2, 6)             # 7F: the rival himself
SILPH_RIVAL_STAND = (3, 4)            # beside his top row (2,4)
SILPH_RIVAL_ROW = (2, 4)
SILPH_GIOVANNI = (6, 11)              # 11F: GIOVANNI's own tile
SILPH_GIOVANNI_STAND = (5, 18)        # the ring's mouth again (his rows are above it)
SILPH_GIOVANNI_ROWS = ((5, 15), (6, 15))   # his own two trigger tiles
SILPH_PRESIDENT = (9, 9)              # 11F: the PRESIDENT (the MASTER BALL)
SILPH_PRESIDENT_STAND = (9, 10)
# The building's own stair chain, as the leg walks it: the floor the hop starts
# on, the tiles the walk crosses *on that floor* (they are how the previous
# landing is left), the tile the pad/stair is stepped onto from, the press, the
# floor it lands on and the landing itself.  Verified against the offline model
# (`/tmp/m1043/probe/silph_route.py`, every hop's warp id and landing).
SILPH_CLIMB = (
    ("SilphCo_1F", ((7, 20), (30, 2)), (30, 2), "right", "SilphCo_2F", (30, 2)),
    ("SilphCo_2F", ((29, 2),), (29, 2), "left", "SilphCo_3F", (28, 2)),
    ("SilphCo_3F", ((29, 2),), (29, 2), "right", "SilphCo_4F", (30, 2)),
    ("SilphCo_4F", ((29, 2),), (29, 2), "left", "SilphCo_5F", (28, 2)),
    ("SilphCo_5F", ((28, 6), (17, 6), (17, 8), (10, 8), SILPH_PAD_APPROACH),
     SILPH_PAD_APPROACH, "down", "SilphCo_9F", (22, 18)),
    ("SilphCo_9F", (SILPH_9F_PAD_APPROACH,), SILPH_9F_PAD_APPROACH, "right",
     "SilphCo_5F", SILPH_PAD),
)
# The pad's own round trip from the bottom corridor's west end (the ball side):
# (11,20) is the corridor's second mouth beside the pad, and the ride itself is
# the same pair of hops as `SILPH_CLIMB`'s last two.
SILPH_BOUNCE_IN = (
    ("SilphCo_5F", ((11, 20),), (11, 20), "left", "SilphCo_9F", (22, 18)),
)
SILPH_BOUNCE_OUT = (
    ("SilphCo_9F", (SILPH_9F_PAD_APPROACH,), SILPH_9F_PAD_APPROACH, "right",
     "SilphCo_5F", SILPH_PAD),
)
# 5F -> 3F (up the x10 column, the west stair (15,7)), and 3F's west door ->
# (13,14)'s warp into 7F's west pocket.  The door is opened *between* the two
# (the leg's own step), so the second chain's waypoints walk the tiles the door
# owns — with it still locked the walk is refused, which is the loud half.
SILPH_TO_3F = (
    ("SilphCo_5F", ((10, 19), (10, 7), (14, 7)), (14, 7), "right",
     "SilphCo_3F", (4, 6)),
)
SILPH_3F_TO_7F = (
    ("SilphCo_3F", ((22, 13), (19, 13), (19, 14), (14, 14)), (14, 14), "left",
     "SilphCo_7F", (5, 4)),
)
# 11F's own mouth, and the walk out (the mirror of everything above).
SILPH_TO_11F = (
    ("SilphCo_7F", ((5, 7), (4, 8)), (4, 8), "right", "SilphCo_11F", (2, 5)),
)
# The way *back* to 9F's own heal and in again — the pause a player takes
# between the rival and the ring (`silph_nap`; the party leaves the rival fight
# with its lead down, which is exactly the state the ring punishes).  Every hop
# is one the leg already walks, in reverse.
SILPH_BACK_TO_9F = (
    ("SilphCo_11F", ((2, 6),), (2, 6), "up", "SilphCo_7F", (5, 8)),
    ("SilphCo_7F", ((5, 7), (1, 7), (1, 4), (4, 4)), (4, 4), "right",
     "SilphCo_3F", (13, 14)),
    ("SilphCo_3F", ((14, 14), (19, 14), (4, 7)), (4, 7), "up",
     "SilphCo_5F", (15, 7)),
    ("SilphCo_5F", ((14, 7), (10, 7), (10, 8), SILPH_PAD_APPROACH),
     SILPH_PAD_APPROACH, "down", "SilphCo_9F", (22, 18)),
)
SILPH_FROM_9F = (
    ("SilphCo_9F", (SILPH_9F_PAD_APPROACH,), SILPH_9F_PAD_APPROACH, "right",
     "SilphCo_5F", SILPH_PAD),
    ("SilphCo_5F", ((10, 19), (10, 8), (10, 7), (14, 7)), (14, 7), "right",
     "SilphCo_3F", (4, 6)),
    ("SilphCo_3F", ((19, 14), (14, 14)), (14, 14), "left", "SilphCo_7F",
     (5, 4)),
    ("SilphCo_7F", ((5, 7), (4, 7), (4, 8)), (4, 8), "right", "SilphCo_11F",
     (2, 5)),
)
SILPH_EXIT = (
    ("SilphCo_11F", ((5, 18), (2, 18), (2, 6)), (2, 6), "up",
     "SilphCo_7F", (5, 8)),
    ("SilphCo_7F", ((5, 7), (1, 7), (1, 4), (4, 4)), (4, 4), "right",
     "SilphCo_3F", (13, 14)),
    ("SilphCo_3F", ((14, 14), (18, 14), (18, 12), (22, 12), (22, 4), (28, 4),
                    (28, 3)), (28, 3), "up", "SilphCo_2F", (28, 2)),
    ("SilphCo_2F", ((29, 2),), (29, 2), "right", "SilphCo_1F", (31, 2)),
    # Out through 1F's own entry mat: it is the (8,20) arrow pad (0x65) and its
    # neighbours (7,20)/(9,20) are the same elevation, so the leg walks to
    # (7,20) and presses *right* onto it — the tile the entry left the player
    # on is the tile that takes them back.  (9,20) is a warp event with plain
    # floor under it: the port's lintel rule needs a *blocked* tile, so walking
    # east onto it from (10,20) does nothing at all — M1043's leg14 ended its
    # whole walk standing there.
    ("SilphCo_1F", ((29, 7), (29, 19), (7, 20)), (7, 20), "right",
     "SaffronCity", (33, 30)),
)
# M1068: the way out **from 9F**, which is where a whiteout inside the
# building wakes the party (9F's heal woman).  `SILPH_EXIT` above starts at
# 11F and `silph_climb` only takes the hops whose floor the party is on, so
# the 9F chain has to lead with the pad back up to 5F and the 5F -> 3F stair;
# the same tuple still serves the walk-out from 11F (its leading hops are
# skipped there) — that is why it is one chain and not two.
SILPH_EXIT_ANY = (SILPH_BOUNCE_OUT + SILPH_TO_3F + SILPH_EXIT)


def silph_kit(g, item=None):
    """The bottle the building's fights drink: the caller's own while the bag
    still holds it, else `road_item`'s pick.  A name the bag does not hold is a
    fight that goes unhealed (M1041 §5.7): the leg reads its `item` once, at the
    start, when m19's tail has just left the bag with none at all."""
    return tower_kit(g, item)


DEPT_STORE_DOOR = (11, 14)            # CeladonCity w1 -> the store's 1F (2,14)
DEPT_STORE_STEP = (11, 15)            # the street tile below it
DEPT_STORE_1F_STEP = (2, 13)          # off the 1F mat (which fires on a step)
DEPT_STORE_X_STAND = (3, 7)           # 5F: the aisle tile facing the X-items counter
DEPT_STORE_X_CLERK = (1, 7)           # the clerk behind (2,7)'s `MB_COUNTER`
# The store's own stairwell, floor by floor (the same (frm, way, approach,
# press, dest, landing) shape as Silph Co's): 1F (4,2) -> 2F (3,2), then each
# floor's (9,2) is the next flight — every one a standing warp, and the walk
# between them is the floor's own aisle.  Verified against the offline model
# (`/tmp/m1043/probe/dept_store.py`).
DEPT_STORE_UP = (
    ("CeladonCity_DepartmentStore_1F", ((2, 13), (4, 3)), (4, 3), "up",
     "CeladonCity_DepartmentStore_2F", (3, 2)),
    ("CeladonCity_DepartmentStore_2F", ((8, 2),), (8, 2), "right",
     "CeladonCity_DepartmentStore_3F", (9, 2)),
    ("CeladonCity_DepartmentStore_3F", ((4, 2),), (4, 2), "left",
     "CeladonCity_DepartmentStore_4F", (3, 2)),
    ("CeladonCity_DepartmentStore_4F", ((8, 2),), (8, 2), "right",
     "CeladonCity_DepartmentStore_5F", (9, 2)),
)
DEPT_STORE_DOWN = (
    ("CeladonCity_DepartmentStore_5F", ((9, 3),), (9, 3), "up",
     "CeladonCity_DepartmentStore_4F", (9, 2)),
    ("CeladonCity_DepartmentStore_4F", ((3, 3),), (3, 3), "up",
     "CeladonCity_DepartmentStore_3F", (3, 2)),
    ("CeladonCity_DepartmentStore_3F", ((8, 2), (9, 3)), (9, 3), "up",
     "CeladonCity_DepartmentStore_2F", (9, 2)),
    ("CeladonCity_DepartmentStore_2F", ((3, 3),), (3, 3), "up",
     "CeladonCity_DepartmentStore_1F", (4, 2)),
    ("CeladonCity_DepartmentStore_1F", ((4, 3), (2, 13)), (2, 13), "down",
     "CeladonCity", (11, 14)),
)


def boss_boost(g, item="X_ATTACK", times=2, mark=None):
    """The X-item prelude a boss room wants — m20's own answer to the 7F rival
    (M1043 §4.3): the rival's PIDGEOT opens with FEATHERDANCE, which halves the
    lead's Attack for the rest of the fight, and the mon in front (BLASTOISE
    L40, 120 HP) then takes 11-13 a hit while its WATER GUN does 67 — a damage
    race the party loses with any number of bottles.

    M1043's first measurements: **the port runs X items in battle for real**
    (`battle.rs`'s `use_item` -> `bag_use::x_stat_kind`: the stage moves one,
    the item is spent, the message is `"{NAME} used / X ATTACK!"` + `"ATTACK
    rose!"`, and the turn goes to the foe — `game.rs`'s own
    `battle_x_item_boosts_attack`).  Each use is +1 stage (x1.5), so two uses
    take CUT from ~12 to ~48 a hit and BLASTOISE's 120 HP from ten turns to
    three.  The prelude spends one turn per use (the foe hits free)."""
    for _ in range(times):
        for _ in range(60):
            if mark is not None and g.whiteouts > mark:
                # the party fainted under the prelude's own free hits: the
                # wake-up owns the rest (M1043 leg8's lead entered the rival
                # fight at 33/131 and the two free hits finished it)
                raise Whiteout(g.last_whiteout)
            b = g.battle_state()
            if b.get("phase") == "menu":
                break
            if not g.in_battle_chain():
                raise Whiteout(g.last_whiteout)
            g.tap("a")
        else:
            raise AssertionError(f"the battle menu never came for {item}: "
                                 f"{g.st()['mode']}")
        n0 = g.bag_count(item)
        g.battle_action("BAG")
        g.bag_use(item)
        rose = False
        for _ in range(240):
            b = g.battle_state()
            if not b:
                break
            flat = " ".join((b.get("msg") or "").split())
            if "won't have any" in flat:
                raise AssertionError(f"{item} refused: {flat}")
            if "rose!" in flat or "hustle" in flat or "MIST" in flat:
                rose = True
            if b.get("phase") == "menu" and g.bag_count(item) < n0:
                break
            g.tap("a")
        require(g.bag_count(item) < n0,
                f"{item} was not consumed: {g.st()['bag']}")
        require(rose, f"{item}'s own line never came "
                      f"({(g.battle_state() or {}).get('msg')!r})")
        # the action menu keeps its cursor where the bag left it (BAG) — walk
        # it back to FIGHT, the way `use_item_in_battle` does
        for _ in range(12):
            b = g.battle_state()
            if not b or (b.get("phase") == "menu" and not b.get("cursor")):
                break
            if b.get("phase") != "menu":
                g.tap("a")
                continue
            cur = b.get("cursor", 0)
            g.d.press("up" if (cur & 2) else "left")
            g.step(4)
    st = g.st()
    print(f"  [silph] the X-item prelude ({times}x {item}): bag "
          f"{g.bag_count(item)} left, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    return st


def celadon_x_items(g, count=6, guards=4, item=ROAD_POTION, defends=0):
    """Celadon Department Store 5F's X-items counter: the only shelf in Kanto
    that sells X ATTACK (¥500; the city marts stop at balls and bottles), and
    m20's way in is a detour — Saffron's west gate, Route 7, Celadon, the store
    (door (11,14)), the stairwell to 5F, and the clerk at (1,7) behind a
    counter (talked to from (3,7), `MB_COUNTER`'s own two-tile reach), then the
    same road back.  Idempotent, and the buy is a top-up: a ladder re-run buys
    only what the purse can still afford."""
    for _ in range(60):
        m = g.st()["map"]
        if m.startswith("CeladonCity_DepartmentStore_"):
            break
        if m == "SaffronCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "SaffronCity":
            saffron_to_west_gate(g, item)
        elif m == "Route7_EastEntrance":
            gate_to_route7(g, item)
        elif m == "Route7":
            route7_to_celadon(g, item)
        elif m == "CeladonCity":
            walk(g, *DEPT_STORE_STEP, tries=900, item=item)
            g.face("up")
            g.d.press("up")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m20 cannot reach Celadon's store from {g.pos()}")
    require(g.st()["map"].startswith("CeladonCity_DepartmentStore_"),
            f"the store's own door never came: {g.pos()}")
    step_off_warp(g)
    if g.st()["map"] == "CeladonCity_DepartmentStore_5F":
        st = g.st()
    else:
        silph_climb(g, DEPT_STORE_UP, item)
        st = g.st()
    require(st["map"] == "CeladonCity_DepartmentStore_5F",
            f"the store's own 5F never came: {g.pos()}")
    step_off_warp(g)
    if g.bag_count("X_ATTACK") < count and g.st()["money"] >= item_price("X_ATTACK"):
        silph_step(g, *DEPT_STORE_X_STAND, item=item)
        g.face("left")
        g.d.press("a")
        g.step(8)
        g.wait("shop_open", 600)
        # M1074: the counter's how-many row tops out at **99** (`ShopMenu`;
        # `saffron_mart`'s own M1068 note — `bought 0xHYPER_POTION, wanted
        # 130`), and the league's kit asks for 100 X ATTACKs, so every row
        # here is bought in chunks the same way.  take-15 died at this till
        # with `bought 0xX_ATTACK, wanted 100` and the money untouched.
        n = min(count - g.bag_count("X_ATTACK"),
                g.st()["money"] // item_price("X_ATTACK"))
        while n > 0:
            chunk = min(n, MART_MAX_PER_BUY)
            g.shop_buy("X_ATTACK", chunk)
            n -= chunk
        n = min(max(0, guards - g.bag_count("GUARD_SPEC")),
                g.st()["money"] // item_price("GUARD_SPEC"))
        while n > 0:
            chunk = min(n, MART_MAX_PER_BUY)
            g.shop_buy("GUARD_SPEC", chunk)
            n -= chunk
        # M1067: the same counter's X DEFEND (the league kit's own second
        # stack) — off by default, so the m20 ladder's buy is unchanged.
        n = min(max(0, defends - g.bag_count("X_DEFEND")),
                g.st()["money"] // item_price("X_DEFEND"))
        while n > 0:
            chunk = min(n, MART_MAX_PER_BUY)
            g.shop_buy("X_DEFEND", chunk)
            n -= chunk
        for _ in range(8):
            if g.st()["mode"] == "overworld":
                break
            if g.st()["mode"] == "dialog":
                g.interact()
            else:
                g.d.press("b")
                g.step(6)
        require(g.st()["mode"] == "overworld",
                f"still in the store's shop: {g.st()['mode']}")
    st = g.st()
    print(f"  [silph] Celadon's own X items: money {st['money']}, "
          f"X_ATTACK x{g.bag_count('X_ATTACK')}, "
          f"GUARD_SPEC x{g.bag_count('GUARD_SPEC')}", flush=True)
    require(g.bag_count("X_ATTACK") > 0,
            f"no X ATTACK in the bag: money {st['money']}, bag {st['bag']}")
    silph_climb(g, DEPT_STORE_DOWN, item)
    require(g.st()["map"] == "CeladonCity", f"the store's own exit: {g.pos()}")
    # back to Saffron (the road the way it came)
    for _ in range(60):
        m = g.st()["map"]
        if m == "SaffronCity":
            return g.st()
        if m == "CeladonCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "CeladonCity":
            celadon_to_route7(g, item)
        elif m == "Route7":
            route7_to_gate(g, item)
        elif m == "Route7_EastEntrance":
            gate_to_saffron(g, item)
        else:
            raise Replan(f"m20 cannot get back to Saffron from {g.pos()}")
    raise AssertionError(f"Saffron never came back: {g.pos()}")

def silph_field(g, item=None, mark=None, lead_only=True):
    """Silph Co's own field loop — the hideout's (`hideout_field`, M1037 §5.6),
    which fights whatever a step starts with `road_battle` (the building's
    trainers are L25..38, so `battle_loop`'s first-move default is not enough)
    and raises `Whiteout` when the party fainted under it.

    `lead_only` on purpose (the building owns its bottles): the alternates are
    L13..23 and a bottle spent on one is a bottle the lead does not get —
    m20's own trace had RATICATE drink four of them in the 7F rival fight
    (M1043 §4.2)."""
    return hideout_field(g, silph_kit(g, item), mark, lead_only=lead_only)


def silph_boss(g, item=None, mark=None, boost=4, boosted_style=None):
    """A boss room's fight (7F's rival, 11F's GIOVANNI): the X-item prelude
    first — three X ATTACKs on the fight's own first menu (`boss_boost`; the
    rival's PIDGEOT opens with FEATHERDANCE, -2 stages, so +3 is what keeps the
    lead above neutral once it lands) —
    and then the road loop, with the bottles kept for the lead.  The scene
    boxes riding in front of the battle are paged out here too, so the leg's
    own walk only has to press onto the trigger row.

    `boosted_style` is what the prelude's own stages buy (M1044): when the X
    ATTACK actually went in, the fight's move picks narrow to that half of the
    split (`best_move`'s `style`) — m20's rooms keep the default (`None`, the
    pick they were measured with), so its archives stay the state they were
    captured from."""
    boosted = False
    x_stacked = False
    style = None
    for _ in range(600):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if g.in_battle_chain(st):
            b = st.get("battle") or {}
            if boost and not boosted:
                # The prelude owns the fight until it is done: `boss_boost`
                # waits for the action menu itself, and handing the fight to
                # `road_battle` first would let *it* open the move list — the
                # prelude never runs then (M1043's leg4 measured exactly that:
                # the bag still held all six X ATTACKs when the party fell).
                # The lead is topped up first: the prelude's uses are free hits
                # for the foe, and a lead that walked in hurt does not survive
                # them (leg8: 33/131 into PIDGEOT's WING ATTACK).
                for _ in range(2):
                    b = g.battle_state()
                    lead = (st.get("party") or [{}])[0]
                    if b.get("phase") != "menu" or b.get("max") != lead.get("max"):
                        break
                    if b.get("hp", 0) * 100 >= b.get("max", 1) * 60:
                        break
                    if g.bag_count(silph_kit(g, item)) == 0:
                        break
                    g.use_item_in_battle(silph_kit(g, item))
                # GUARD_SPEC first where the shelf's own is in the bag: the
                # rival's PIDGEOT opens with FEATHERDANCE (-2 Attack stages)
                # and the ring's NIDOQUEEN with SCREECH — the MIST blocks the
                # drop (`battle.rs`'s `mist_blocked`), so the prelude's stages
                # hold for the whole fight instead of being halved away.
                if g.bag_count("GUARD_SPEC") > 0:
                    try:
                        boss_boost(g, item="GUARD_SPEC", times=1, mark=mark)
                    except (Whiteout, AssertionError):
                        pass
                n_x = g.bag_count("X_ATTACK")
                x_stacked = False
                if n_x > 0:
                    # three while the hoard is deep, two once it is not: the
                    # ring is still ahead (M1043's leg10 reached Giovanni with
                    # an empty bag)
                    try:
                        boss_boost(g, times=min(boost, 3 if n_x >= 6 else 2),
                                   mark=mark)
                        x_stacked = True
                    except Whiteout:
                        raise
                    except AssertionError as e:
                        # The battle bag's own pocket view can miss an item the
                        # game's bag still carries: leg11's ring fight read
                        # `X_ATTACK is not in ITEMS: [...]` with `X_ATTACKx1`
                        # in the state's bag — the item is spent, the slot is
                        # not, and the battle's rows come from its own copy.
                        # The fight goes in without the prelude (and the bag is
                        # closed again, `battle_menu_to`'s own rule).
                        print(f"  [silph] the prelude's bag view refused: "
                              f"{e} — the fight goes in without it", flush=True)
                        try:
                            g.battle_menu_to(0, tries=60)   # back to FIGHT
                        except AssertionError:
                            pass
                        boosted = True
                        continue
                else:
                    print("  [silph] no X ATTACK left in the bag — the fight "
                          "goes in bare", flush=True)
                boosted = True
                continue
            if boosted_style and x_stacked:
                style = boosted_style
            # ... and the bag's own REVIVEs are the fight's second life
            # (M1061): a boss room the lead falls in is one the alternates
            # cannot win, and the port's in-battle REVIVE does reach it (see
            # `BattleRoster`).
            road_battle(g, item=silph_kit(g, item), floor=0.6, max_iters=8000,
                        lead_only=True, style=style, revive=True)
            continue
        if st["mode"] == "dialog":
            g.interact()
            continue
        if st["mode"] == "menu":
            g.d.press("b")
            g.step(6)
            continue
        if st["mode"] == "evolution":
            g.clear_evolution()
            continue
        if st["mode"] == "name":
            g.d.press("b")
            g.step(8)
            continue
        if st["mode"] == "warp" or st.get("script") or st.get("locked"):
            g.step(8)
            continue
        if st["mode"] == "overworld":
            return st
        g.step(8)
    raise AssertionError(f"the boss room's fight never came back: {g.pos()} "
                         f"({g.st()['mode']})")


def silph_step(g, x, y, item=None, mark=None, tries=8):
    """One walk of the building's rooms — the Tower's own (`tower_step`): the
    corridors are the sight cones, so the walk goes straight through them
    (`avoid=False`) and the leg's fights are the road."""
    for _ in range(tries):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["mode"] == "overworld" and (st["x"], st["y"]) == (x, y):
            return st
        walk(g, x, y, tries=40, item=silph_kit(g, item), avoid=False)
    raise AssertionError(f"the Silph walk to ({x}, {y}) never came: "
                         f"{g.pos()} ({g.st()['mode']})")


def silph_stair(g, frm, approach, press, dest, landing, item=ROAD_POTION,
                mark=None):
    """One of the building's stairwells or pads: walk to the approach, press
    onto the tile (a standing warp — the step *is* the ride), and check both the
    floor and the landing."""
    for _ in range(30):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["map"] == dest:
            break
        require(st["map"] == frm,
                f"the Silph walk is not on {frm}: {g.pos()}")
        silph_step(g, *approach, item=item, mark=mark)
        # The step onto the tile is the ride — but an `MB_*_ARROW_WARP` pad
        # answers only the pad held its own way (`TryArrowWarp`,
        # src/field_control_avatar.c:826-853): the step lands the player on it
        # and the *arrow* direction is what fires (M1064: 1F's entry mat
        # (8,20) is a south arrow, entered from the west).
        for d in (press, "up", "down", "left", "right"):
            if g.st()["map"] == dest:
                break
            g.face(d)
            g.d.press(d)
            g.step(16)
            silph_field(g, item, mark)
    st = g.st()
    require(st["map"] == dest and (st["x"], st["y"]) == landing,
            f"the {frm}{approach} press {press} never landed {dest}{landing}: "
            f"{g.pos()}")
    return st


def silph_climb(g, hops, item=ROAD_POTION, mark=None):
    """A chain of the building's stairs/pads, from wherever the player stands: a
    hop whose floor is behind them is skipped and the chain picks up at the hop
    that owns their floor (the wake-up Centre and a resumed segment both leave
    them somewhere this chain knows).  The caller reads the floor it wants at
    the end."""
    for frm, way, approach, press, dest, landing in hops:
        st = g.st()
        if st["map"] == dest:
            continue
        if st["map"] != frm:
            continue
        for x, y in way:
            silph_step(g, x, y, item=item, mark=mark)
        silph_stair(g, frm, approach, press, dest, landing, item, mark)
    return g.st()


def silph_nap(g, item=ROAD_POTION, mark=None):
    """9F's own free heal: the woman at (2,16) runs
    `EventScript_OutOfCenterPartyHeal` (`HealPlayerParty`) — the building's only
    heal, and the pause a player takes before its two boss rooms.  Her room is
    9F's west half and the pad's own landing (22,18) is seventy tiles from her.

    The walk crosses **9F's Door2** ((12..13, 15..17) — the block her map's own
    `OnLoad` closes): m20's first measurement walked the room with the doors
    held *open* in the offline model and the live grid then refused it (`no path
    (22,18) -> (2,17)`), so the leg opens the door on the way — (13,16) is the
    block's own bg event, faced from (14,16) — and that one door is the only one
    the route needs.

    The walk always takes the heal (m20's own measurements: 5F's Grunt1 leaves
    a paralyzed lead behind — ARBOK's GLARE — and a paralyzed, otherwise-full
    party is a state neither the HP read nor the bag can see, because the debug
    state carries no condition field and `road_battle` only drinks)."""
    st = g.st()
    require(st["map"] == "SilphCo_9F", f"m20 is not on 9F: {g.pos()}")
    if g.grid()["grid"][SILPH_9F_DOOR2_TILE[1]][SILPH_9F_DOOR2_TILE[0]] == "#":
        silph_step(g, *SILPH_9F_DOOR2_STAND, item=item, mark=mark)
        silph_door(g, SILPH_9F_DOOR2_STAND, "left", SILPH_9F_DOOR2_TILE,
                   item, mark)
    for _ in range(40):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if all(m["hp"] == m["max"] for m in st["party"]):
            break
        require(g.npc_at(*SILPH_9F_HEAL) is not None,
                f"9F's own heal is not there: {g.pos()}")
        silph_step(g, *SILPH_9F_HEAL_STAND, item=item, mark=mark)
        g.face("up")
        g.d.press("a")
        g.step(12)
        silph_field(g, item, mark)
    st = g.st()
    require(all(m["hp"] == m["max"] for m in st["party"]),
            f"9F's own heal never came: "
            f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}")
    print(f"  [silph] 9F's own nap: party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    return st


def silph_door(g, stand, face, tile, item=ROAD_POTION, mark=None):
    """One of Silph Co's locked doors.  The CARD KEY is the bag's own key and
    the door is a bg event: the player stands on the tile beside it, faces it
    and presses A — the grid's own read is the proof (`silph_doors.rs` writes
    the bare metatile id over the collision-masked one, so the tile reads floor
    afterwards and the walk crosses it for real).  Idempotent: an open door
    walks nothing."""
    for _ in range(12):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if g.grid()["grid"][tile[1]][tile[0]] != "#":
            print(f"  [silph] the door at {tile} is open, at {g.pos()}",
                  flush=True)
            return st
        silph_step(g, *stand, item=item, mark=mark)
        g.face(face)
        g.d.press("a")
        g.step(12)
        silph_field(g, item, mark)
    require(g.grid()["grid"][tile[1]][tile[0]] != "#",
            f"the CARD KEY never opened the door at {tile}: {g.pos()}")
    return g.st()


def silph_take_card_key(g, item=ROAD_POTION, mark=None):
    """5F's own ball: the CARD KEY sits at (22,21) and the corridor's only free
    neighbour is (21,21), faced right — `finditem` puts the key in the bag and
    takes the ball off the floor."""
    st = g.st()
    require(st["map"] == "SilphCo_5F", f"m20 is not on 5F: {g.pos()}")
    require(g.npc_at(*SILPH_CARD_KEY) is not None,
            f"the CARD KEY's ball is not on the floor: {g.pos()}")
    silph_step(g, *SILPH_CARD_KEY_STAND, item=item, mark=mark)
    g.face("right")
    g.d.press("a")
    g.step(8)
    for _ in range(240):
        st = g.st()
        if g.bag_count("CARD_KEY"):
            break
        if st["mode"] == "dialog":
            g.interact()
            continue
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            break
        g.step(4)
    require(g.bag_count("CARD_KEY") == 1,
            f"the CARD KEY never reached the bag: {g.st()['bag']}")
    st = g.st()
    print(f"  [silph] the CARD KEY: bag {st['bag']}, money {st['money']}, "
          f"trainers {st['trainers']}", flush=True)
    return st


def silph_rival(g, item=ROAD_POTION, mark=None):
    """7F's west pocket: the rival's two rows run in front of him and the
    pocket's only door is the (5,4) pad, so the walk west along row 4 steps onto
    the top row on its own — the scene locks the field there (the exclamation,
    his walk-in, the intro box, then the `RIVAL_SILPH_*` team of the starter
    the player picked, M783's own rows).  His defeat's `removeobject` is the
    idempotence."""
    st = g.st()
    require(st["map"] == "SilphCo_7F", f"m20 is not on 7F: {g.pos()}")
    if g.npc_at(*SILPH_RIVAL_BODY) is None:
        print("  [silph] 7F's rival is already off the floor", flush=True)
        return st
    for _ in range(30):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if g.npc_at(*SILPH_RIVAL_BODY) is None:
            break
        silph_step(g, *SILPH_RIVAL_STAND, item=item, mark=mark)
        g.face("left")
        g.d.press("left")
        g.step(20)
        silph_boss(g, item, mark, boosted_style=SILPH_BOOSTED_STYLE)
    require(g.npc_at(*SILPH_RIVAL_BODY) is None,
            f"the 7F rival is still on the floor: {g.pos()} "
            f"trainers {g.st()['trainers']}")
    st = g.st()
    print(f"  [silph] the 7F rival is down: trainers {st['trainers']}, "
          f"money {st['money']}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    return st


def silph_giovanni(g, item=ROAD_POTION, mark=None):
    """11F's ring: GIOVANNI waits at (6,11), his two rows run along the ring's
    bottom arm, and the door at (5..6, 16..17) is the ring's only mouth — the
    walk up through it steps onto a row and his own scene plays (the walk-in,
    the intro, `BOSS_GIOVANNI_2`'s four-mon team).  His defeat is the story's
    own pair of flags; `VAR_MAP_SCENE_SILPH_CO_11F` then disarms the rows."""
    st = g.st()
    require(st["map"] == "SilphCo_11F", f"m20 is not on 11F: {g.pos()}")
    if "FLAG_HIDE_SAFFRON_ROCKETS" in st["flags"]:
        print("  [silph] GIOVANNI is already down (the rockets scattered)",
              flush=True)
        return st
    for _ in range(24):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if "FLAG_HIDE_SAFFRON_ROCKETS" in st["flags"]:
            break
        require(st["map"] == "SilphCo_11F",
                f"m20 left 11F's ring: {g.pos()}")
        silph_step(g, *SILPH_GIOVANNI_STAND, item=item, mark=mark)
        # (5,18) -> (5,17) -> (5,16) -> (5,15): one press is one tile, and the
        # row fires on the *arrival* (the door's tiles are floor by now)
        for _ in range(4):
            st = g.st()
            if g.in_battle_chain(st) or (st["x"], st["y"]) == SILPH_GIOVANNI_ROWS[0]:
                break
            if st["mode"] != "overworld" or st.get("script") or st.get("locked"):
                g.step(8)
                continue
            g.face("up")
            g.d.press("up")
            g.step(20)
        silph_boss(g, item, mark, boosted_style=SILPH_BOOSTED_STYLE)
    require("FLAG_HIDE_SAFFRON_ROCKETS" in g.st()["flags"],
            f"GIOVANNI's battle never came: {g.pos()} "
            f"trainers {g.st()['trainers']}")
    st = g.st()
    print(f"  [silph] GIOVANNI is down: trainers {st['trainers']}, "
          f"money {st['money']}, bag {st['bag'][-4:]}, flags "
          f"{[f for f in st['flags'] if 'SAFFRON' in f]}", flush=True)
    return st


def silph_president(g, item=ROAD_POTION, mark=None):
    """11F's PRESIDENT (9,9): the MASTER BALL is the item reward for the rescue
    (`SilphCo_11F_EventScript_President` -> `FLAG_GOT_MASTER_BALL_FROM_SILPH`),
    and the ring's top arm is the walk to him — a resumed segment that already
    took it walks nothing."""
    st = g.st()
    if "FLAG_GOT_MASTER_BALL_FROM_SILPH" in st["flags"]:
        return st
    require(st["map"] == "SilphCo_11F", f"m20 is not on 11F: {g.pos()}")
    for _ in range(20):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if g.bag_count("MASTER_BALL"):
            break
        require(g.npc_at(*SILPH_PRESIDENT) is not None,
                f"the PRESIDENT is not in the ring: {g.pos()}")
        silph_step(g, *SILPH_PRESIDENT_STAND, item=item, mark=mark)
        g.face("up")
        g.d.press("a")
        g.step(12)
        silph_field(g, item, mark)
    require(g.bag_count("MASTER_BALL") == 1,
            f"the PRESIDENT's MASTER BALL never came: {g.st()['bag']}")
    st = g.st()
    print(f"  [silph] the PRESIDENT's MASTER BALL: bag {st['bag'][-3:]}",
          flush=True)
    return st


def saffron_center(g, item=ROAD_POTION):
    """Saffron's own Center: the heal the building wants (Route 8's trainers and
    its own eleven floors both spend HP, and a wake-up lands here)."""
    st = g.st()
    if st["map"] in ("SaffronCity", "SaffronCity_PokemonCenter_1F"):
        heal_at_center(g, SAFFRON_CENTER_DOOR, "up",
                       "SaffronCity_PokemonCenter_1F", stand=(7, 4))
        leave_center(g)
    return g.st()


# m20's own purse (M1061).  The building's road arrives with whatever the
# eleven floors before it left: M1060's linear capture reached Saffron with
# **¥164 and nine X ATTACKs**, spent them over three tries and then fought
# "in bare" (the ladder's six attempts all died at the 7F rival).  The counter
# pays half for the same vendor trash m21's kit parts with, one city earlier
# (`GYM_SELL_ORDER`'s rule: the Nugget m12 handed over and the TMs this party
# never teaches — TM19/TM03/TM28/TM34/TM39 are never taught anywhere in the
# table), so the sale is what a player does before the building rather than
# after the losses.
SILPH_SELL_ORDER = ("NUGGET", "TM19", "TM03", "TM28", "TM34", "TM39")
# X ATTACK the building's kit wants.  The boss rooms' prelude spends three a
# fight (`boss_boost`) and both the 7F rival and GIOVANNI are fought on the
# same ladder: nine (the shelf m20 asked for before M1061) is one pass with a
# bare second, and the ladder's own retries are what the hoard is for.  M1068
# tried 27 and then settled on 20: the two captures that died here spent the
# whole hoard (18 and 27) on the rival's room while their *bottles* ran out
# first, and the purse at the counter (~¥40k) is the real cap — 22 bottles +
# 20 X ATTACK + the REVIVEs is what it pays for (`notes.md` §4.1).
SILPH_X_ITEMS = 18
# M1068: the kit errand's own question — does the building's ladder want a
# counter run?  `the_card_key`'s restock trigger and `to_saffron`'s own
# walk-out branch read the same answer (the vendor trash still in the bag, or
# a hoard under the boss rooms' budget with a purse that can pay for more).
def silph_kit_wanted(g):
    """Whether `to_saffron` still has something to buy (`docs/regression-m1068/
    notes.md` §4.1: the ladder's retries never restocked, because the wake-up
    branch returned before the errand)."""
    return (any(g.bag_count(n) for n in SILPH_SELL_ORDER)
            or (g.bag_count("X_ATTACK") < 6
                and g.st()["money"] >= 3 * item_price("X_ATTACK")))
# The bottles the two boss rooms and the eleven floors want (the old target
# was 12 and the building drank all of them on a bad ladder).  M1068: 22 —
# the capture trace shows the ladder's *bottles* dying before its X items do:
# by the 7F rival the bag's HYPER POTION row is gone (`docs/regression-m1068/
# notes.md` §4.1: the lead fights the rival's five mons with nothing to drink
# and loses with BLASTOISE at 95/120 left), so the split moves toward the
# bottle and away from the hoard.
SILPH_HYPER_POTIONS = 18
# The half of Gen 3's split the boss prelude's X ATTACKs pay for (M1061).  The
# lead's Sp.Atk (107) is *higher* than its Attack (85), so `best_move`'s plain
# pick walks into EMBER — and EMBER is a **special** move that the X ATTACK
# stages do not touch.  M1060's capture trace is the measurement: three X
# ATTACKs spent, then EMBER for 22-41 a turn under them (the ring's own
# METAL CLAW, physical and 2x on RHYHORN, lands 80+).  m21's SABRINA asks for
# the same (`boosted_style="physical"`) and M1044 measured it there.
SILPH_BOOSTED_STYLE = "physical"


# A mart's how-many dialog stops at 99 (`ShopMenu`'s quantity row, the same
# cap `game.rs`'s `(money / price).min(99)` proposes): a bigger target is
# bought in chunks of this size (M1068's own kit is 130 bottles).
MART_MAX_PER_BUY = 99


def saffron_mart(g, hyper_potions=12, revives=2, item=ROAD_POTION, sell=(),
                 full_heals=0):
    """Saffron's own shelf (door (40,21), the clerk behind the (2,3) counter):
    the city's late stock is HYPER_POTION and REVIVE — m19's tail spent the
    bag's last bottle, and `ROAD_POTION`'s own pick walks HYPER first.  Only
    tops up what is missing, so a ladder re-run does not buy a second shelf.

    `sell` is the counter's other tab (M1044): the named bag rows are sold
    before anything is bought, which is where the gym trip's own purse comes
    from (the same clerk, the same visit)."""
    for _ in range(10):
        st = g.st()
        m = st["map"]
        if m == "SaffronCity_Mart":
            break
        if m == "SaffronCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "SaffronCity":
            g.nav_to(40, 22, tries=900, item=item)
            g.face("up")
            g.d.press("up")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m20 cannot reach Saffron's mart from {g.pos()}")
    require(g.st()["map"] == "SaffronCity_Mart", f"the mart door: {g.pos()}")
    pending = [n for n in sell if g.bag_count(n)]
    if (g.bag_count("HYPER_POTION") >= hyper_potions
            and g.bag_count("REVIVE") >= revives and not pending):
        # A visit with nothing to do still *leaves* the counter: M1044's ring
        # asked for a top-up the bag already had and the old early return left
        # the player standing at the clerk (the next hop read `inside the
        # Mart` and the leg's `Replan` came out of it).
        return leave_mart(g)
    # Only what the purse affords: a whiteout halves it (`paid ¥N as the prize
    # money`), so a ladder's second errand buys the remainder instead of dying
    # on a count the money cannot pay for.
    g.nav_to(2, 5, tries=60)
    g.face("up")
    g.d.press("a")
    g.step(8)
    g.wait("shop_open", 600)
    for name in sell:
        if g.bag_count(name) == 0:
            continue
        paid = g.shop_sell(name)
        print(f"  [saffron] the counter paid ¥{paid} for {name}: money "
              f"{g.st()['money']}, bag {g.st()['bag']}", flush=True)
    money = g.st()["money"]
    # M1068: a mart's how-many dialog tops out at **99** (`ShopMenu`'s own
    # quantity row — `game.rs`'s `(money / price).min(99)` is the same cap the
    # clerk proposes), so a target past it has to be bought in chunks: the
    # first capture that reached the league's own kit asked for 130 HYPER
    # POTIONs in one go, the driver's quantity walk wrapped at 99 and never
    # locked, and the run died at the counter having bought nothing
    # (`bought 0xHYPER_POTION, wanted 130`, §4.5).
    n = min(max(0, hyper_potions - g.bag_count("HYPER_POTION")),
            money // item_price("HYPER_POTION"))
    while n > 0:
        chunk = min(n, MART_MAX_PER_BUY)
        g.shop_buy("HYPER_POTION", chunk)
        n -= chunk
    n = min(max(0, revives - g.bag_count("REVIVE")), g.st()["money"] // item_price("REVIVE"))
    while n > 0:
        chunk = min(n, MART_MAX_PER_BUY)
        g.shop_buy("REVIVE", chunk)
        n -= chunk
    # M1068: FULL HEAL — the shelf's own status cure (the gauntlet's rooms
    # paralyze/poison/sleep the lead and `league_cure` spends one per room).
    n = min(max(0, full_heals - g.bag_count("FULL_HEAL")),
            g.st()["money"] // item_price("FULL_HEAL"))
    while n > 0:
        chunk = min(n, MART_MAX_PER_BUY)
        g.shop_buy("FULL_HEAL", chunk)
        n -= chunk
    for _ in range(8):
        if g.st()["mode"] == "overworld":
            break
        if g.st()["mode"] == "dialog":
            g.interact()
        else:
            g.d.press("b")
            g.step(6)
    require(g.st()["mode"] == "overworld", f"still in the shop: {g.st()['mode']}")
    bottles = (g.bag_count("HYPER_POTION") + g.bag_count("SUPER_POTION")
               + g.bag_count("POTION"))
    # A visit that only *sold* (M1044's `sell=` errand: the gym's kit raises its
    # purse first and buys on the next pass) asks for no bottles, so the
    # building's own rule only holds when this call wanted some.
    require(hyper_potions <= 0 or bottles >= 6
            or g.st()["money"] < item_price("HYPER_POTION"),
            f"the bag holds no bottles for the building while the purse can "
            f"still pay: money {g.st()['money']}, bag {g.st()['bag']}")
    return leave_mart(g)


def leave_mart(g):
    """The counter's own way out (door (40,21), the (4,6) mat): the shop and
    the aisle, then the press that hands the street back."""
    g.nav_to(4, 6, tries=60)
    g.face("down")
    g.d.press("down")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "SaffronCity", f"the mart exit: {g.pos()}")
    return g.st()


def lavender_to_saffron(g, item=None, hops=90):
    """Lavender Town to Saffron City the short way — the mirror of m19's own
    walk: the town's east seam onto Route 8 (its x71), the road west (its own
    trainers fence the lane, so `avoid=False` — m19's note), the road's west
    arrow mat (7,10) into the gate house, and the house's city door (1,5) onto
    Saffron's (58,27).  Every hop is idempotent, so the leg's ladder can call it
    again from wherever the game woke the player."""
    for _ in range(hops):
        item = item or road_item(g)
        st = g.st()
        m = st["map"]
        if m == "SaffronCity":
            return st
        if m in ("LavenderTown_PokemonCenter_1F", "SaffronCity_PokemonCenter_1F"):
            leave_center(g)
        elif m == "LavenderTown":
            walk(g, *LAVENDER_EAST_LANE, tries=400, item=item)
            for _ in range(4):
                if g.st()["map"] != "LavenderTown":
                    break
                g.face("left")
                g.d.press("left")
                g.step(24)
                g.wait("control_ready", 600, must=False)
        elif m == "Route8":
            walk(g, *ROUTE8_WEST_APPROACH, tries=900, item=item, avoid=False)
            take_door(g, ROUTE8_WEST_APPROACH, "left", "Route8_WestEntrance",
                      item=item)
        elif m == "Route8_WestEntrance":
            # the house's own guard row ((6,4..6)) is crossed on the way to the
            # city door; the tea's var is already written, so his row is a line
            walk(g, 9, 5, tries=700, item=item)
            page_scene(g)
            if g.st()["map"] != "SaffronCity":
                take_door(g, GATE_HOUSE_CITY_APPROACH, "left", "SaffronCity",
                          item=item)
        else:
            raise Replan(f"m20 cannot reach Saffron from {g.pos()}")
    require(g.st()["map"] == "SaffronCity", f"Saffron never came: {g.pos()}")
    return step_off_warp(g)


def silph_enter(g, item=ROAD_POTION):
    """In through Saffron's own door: the street tile below it (33,31), the
    press up, and 1F's own mat — which is a standing warp of its own (0x65), so
    the player steps *off* it.  Idempotent: a player already inside walks
    nothing."""
    for _ in range(12):
        st = g.st()
        m = st["map"]
        if m.startswith("SilphCo_"):
            return st
        if m == "SaffronCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "SaffronCity":
            walk(g, *SAFFRON_SILPH_STEP, tries=900, item=item)
            g.face("up")
            g.d.press("up")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m20 cannot reach Silph Co. from {g.pos()}")
    require(g.st()["map"].startswith("SilphCo_"),
            f"Silph Co.'s own door never came: {g.pos()}")
    return step_off_warp(g)


def m20_silph_co(g, ev, resume=None):
    """Silph Co.: the CARD KEY, the 7F rival and GIOVANNI.

    The leg is the cartridge's own end of the Saffron story — the building is
    where the Rockets' Saffron operation dies, and the flag GIOVANNI's defeat
    writes (`FLAG_HIDE_SAFFRON_ROCKETS`) is the key m17's locked gym door was
    waiting on.  It starts at m19's archive (Lavender's Center door, the POKé
    FLUTE in the bag): Route 8 west, its gate house, Saffron City, the city's
    own Center and Mart (the bag has no bottle at all — m19's tail spent them),
    the Silph Co. doorstep, and then the building floor by floor — 1F..5F's
    stair chain, 5F's pad round trip to the CARD KEY's corridor, the x10 column
    back up, 5F's west stair to 3F, 3F's locked door to (13,14)'s warp into 7F's
    west pocket (the rival), the (5,8) pad to 11F, the ring's locked door and
    GIOVANNI, the PRESIDENT's MASTER BALL, and the whole way back out to
    Saffron's streets — where the eight Rockets are gone and the civilians are
    back.

    M1043 splits the leg at four of its own edges (`SUB_BOUNDARIES`): the
    city's own kit (`m20a_saffron`), the CARD KEY (`m20b_cardkey`), the 7F
    rival (`m20c_rival`) and GIOVANNI (`m20d_giovanni`), so no segment carries
    more than one of the walk's long stretches."""
    item = road_item(g)
    trainers0 = g.st()["trainers"]
    rockets_before = [g.npc_at(*t) is not None for t in SAFFRON_ROCKETS]

    def to_saffron():
        # a whiteout *inside* the building wakes at 9F's own heal (her
        # `HealPlayerParty` re-arms the respawn), so the *heal* is already
        # done: the party is up and there is no road to walk.
        if g.st()["map"].startswith("SilphCo_"):
            # …but that heal does not restock the kit the ladder spends.
            # M1068: two captures in a row burned the hoard 18 -> 1 X ATTACK
            # over the ladder's six attempts with **nothing bought back** —
            # `the_card_key`'s restock call landed on the early return below,
            # so the building's ladder had no restock at all, and its last
            # attempts went in bare.  Walk out and run the errand when it
            # wants something: the shelf is one city over, and a player with
            # a dry hoard walks out for it.
            if not silph_kit_wanted(g):
                print(f"  [silph] the wake-up is the building's own heal: "
                      f"{g.pos()}", flush=True)
                at_boundary(g, "m20a_saffron")
                return
            # M1068 measured the counter run from here and it does **not**
            # work: the building is a chain of one-way door puzzles, and from
            # 9F's heal room the route out dies twice over — 9F's own Door2
            # ((12..13, 15..17), whose flag the map re-closes) is the only
            # crossing when the party stands west of it, and the 3F stair the
            # walk comes down onto ((4,6), from 5F) has no path to the exit
            # chain's own 3F way tile (14,14) — 3F's Door2 is opened from its
            # *east* stand ((22,13)), which is what `the_rival` does on the way
            # up.  The probe's log: `the counter run cannot leave (no path
            # (4,6) -> (14,14))`.  So the ladder's answer is the *hoard*, not a
            # mid-ladder counter run: `SILPH_X_ITEMS` (27: nine preludes) is
            # what pays for the retries, and this branch keeps the old wake-up
            # path so the ladder never walks into that dead end.
            print(f"  [silph] the wake-up is the building's own heal: "
                  f"{g.pos()} (the kit is dry — the hoard is the ladder's "
                  f"budget, docs/regression-m1068/notes.md §4.2)", flush=True)
            at_boundary(g, "m20a_saffron")
            return
        lavender_to_saffron(g, item)
        st = g.st()
        if st["map"] == "SaffronCity":
            print(f"  [silph] Saffron's streets: rockets "
                  f"{[g.npc_at(*t) is not None for t in SAFFRON_ROCKETS]}, the "
                  f"civilian {SAFFRON_CIVILIAN} "
                  f"{g.npc_at(*SAFFRON_CIVILIAN) is not None}", flush=True)
        saffron_center(g, item)
        # the purse first (M1061): the counter's SELL tab is what the deeper
        # kit below is paid for out of, and it is one visit — the bottles and
        # the X items are the same clerk's other two tabs on the way back
        saffron_mart(g, hyper_potions=SILPH_HYPER_POTIONS, item=item,
                     sell=SILPH_SELL_ORDER)
        # the X items are Celadon's own shelf (the city marts stop at bottles):
        # the 7F rival's FEATHERDANCE halves the lead's Attack for the rest of
        # the fight, and two X ATTACKs are what put CUT back above the bar
        # (M1043 §4.3's own measurements)
        celadon_x_items(g, count=SILPH_X_ITEMS, guards=2, item=item)
        st = g.st()
        print(f"  [silph] Saffron's own kit: money {st['money']}, "
              f"bag {st['bag'][-4:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
        at_boundary(g, "m20a_saffron")

    def the_card_key():
        # The city's own kit is what the building's ladder is paid for out of,
        # and a segment booted at `m20a_saffron` never runs it (`leg_parts`
        # skips everything at or before its resume edge).  M1060's own archive
        # carried ¥164 and nine X ATTACKs at that edge: three tries spent the
        # hoard and the rest went in bare.  So the errand is run here too, on
        # the terms a player would re-run it — while the bag still carries the
        # counter's vendor trash, or holds fewer X ATTACKs than the two boss
        # rooms want with a purse that can pay for them.  `to_saffron` is
        # idempotent, and the trigger goes quiet the moment the kit is in the
        # bag, so a ladder's later passes walk nothing.
        if silph_kit_wanted(g):
            to_saffron()
        silph_enter(g, item)
        silph_climb(g, SILPH_CLIMB[:4], item, mark)      # 1F -> 5F's landing
        silph_climb(g, SILPH_CLIMB[4:], item, mark)      # the column + the ride
        st = g.st()
        require(st["map"] == "SilphCo_5F",
                f"5F's own floor never came: {g.pos()}")
        silph_step(g, *SILPH_CARD_KEY_STAND, item=item, mark=mark)
        if not g.bag_count("CARD_KEY"):
            silph_take_card_key(g, item, mark)
        else:
            print("  [silph] the CARD KEY is already in the bag", flush=True)
        at_boundary(g, "m20b_cardkey")

    def the_rival():
        # the bottom corridor back to the x10 column (the pad's own round trip
        # from (11,20), the corridor's second mouth), then the column up and
        # 5F's west stair.  3F's Door2 is the only crossing west, so it is
        # opened by facing it from the (22,13) stand tile first.
        silph_climb(g, SILPH_BOUNCE_IN, item, mark)
        silph_nap(g, item, mark)
        silph_climb(g, SILPH_BOUNCE_OUT, item, mark)
        silph_climb(g, SILPH_TO_3F, item, mark)
        st = g.st()
        require(st["map"] == "SilphCo_3F", f"3F's own floor never came: {g.pos()}")
        silph_step(g, *SILPH_3F_DOOR_STAND, item=item, mark=mark)
        silph_door(g, SILPH_3F_DOOR_STAND, "left", SILPH_3F_DOOR_TILE,
                   item, mark)
        silph_climb(g, SILPH_3F_TO_7F, item, mark)
        st = g.st()
        require(st["map"] == "SilphCo_7F", f"7F's own floor never came: {g.pos()}")
        silph_rival(g, item, mark)
        at_boundary(g, "m20c_rival")

    def giovanni():
        # the rival fight leaves the lead down (m20's own trace: 0 HP, two
        # alternates with it) and the ring is the building's hardest room — the
        # 9F woman is the pause a player takes, and her room is the same stair
        # chain this leg walks anyway
        st = g.st()
        if (any(m["hp"] == 0 for m in st["party"]) or not party_fit(st, 0.6)
                or st["map"] == "SilphCo_9F"):
            print(f"  [silph] the ring's own road back "
                  f"({[(m['sp'], m['lv'], m['hp']) for m in st['party']]}) — "
                  f"9F's own heal and back (the party state is not the only "
                  f"reason: a wake-up there needs the walk, not the heal)",
                  flush=True)
            silph_climb(g, SILPH_BACK_TO_9F, item, mark)
            silph_nap(g, item, mark)
            silph_climb(g, SILPH_FROM_9F, item, mark)
        silph_climb(g, SILPH_TO_11F, item, mark)
        st = g.st()
        require(st["map"] == "SilphCo_11F",
                f"11F's own floor never came: {g.pos()}")
        silph_step(g, 2, 6, item=item, mark=mark)        # off the (2,5) pad
        st = g.st()
        print(f"  [silph] the ring's own door: bag {st['bag'][-4:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
        silph_step(g, *SILPH_11F_DOOR_STAND, item=item, mark=mark)
        silph_door(g, SILPH_11F_DOOR_STAND, "up", SILPH_11F_DOOR_TILE,
                   item, mark)
        silph_giovanni(g, item, mark)
        silph_president(g, item, mark)
        at_boundary(g, "m20d_giovanni")

    def out_of_the_building():
        silph_climb(g, SILPH_EXIT_ANY, item, mark)
        st = g.st()
        require(st["map"] == "SaffronCity",
                f"Saffron's own street never came back: {g.pos()}")
        step_off_warp(g)

    parts = [("m20a_saffron", to_saffron),
             ("m20b_cardkey", the_card_key),
             ("m20c_rival", the_rival),
             ("m20d_giovanni", giovanni)]
    mark = g.whiteouts
    # The climb's own dice: the segment runs the same save with a different
    # stream than the linear capture, and 11F's boardroom (Giovanni) has wiped
    # a segment's party three times running at (2,17) — the capture's own run
    # passed on its dice, so the ladder (not the state) is what gave out
    # (M1050 §7).  Six attempts is the headroom the other ladder of this size
    # uses (m21's is 5, m17's 3).  M1068: **ten** — the ladder now restocks its
    # X items between attempts (`to_saffron`'s own walk-out branch), so the
    # budget is the purse rather than the count, and the two captures that
    # died here both spent 18 X ATTACKs down to 1 on six attempts
    # (`docs/regression-m1068/notes.md` §4.1).
    attempts = 10
    for attempt in range(1, attempts + 1):
        try:
            mark = g.whiteouts
            for part in leg_parts(resume, parts, "m20_silph_co"):
                part()
                if g.whiteouts > mark:
                    raise Whiteout(g.last_whiteout)
            out_of_the_building()
            break
        except (Whiteout, Replan) as e:
            if attempt == attempts:
                raise
            print(f"  [silph] attempt {attempt}/{attempts}: {e} — "
                  f"back onto the road", flush=True)
            # the wake-up is Saffron's Center and a segment resuming at one of
            # the leg's own sub-boundaries skipped the parts that own the road
            # back *in* (`leg_parts`): walk them up to the resume edge (all
            # idempotent), which is the M1041 §5.8 rule one leg on.
            if resume is not None and g.st()["map"] not in (
                    "SilphCo_1F", "SilphCo_2F", "SilphCo_3F", "SilphCo_4F",
                    "SilphCo_5F", "SilphCo_6F", "SilphCo_7F", "SilphCo_8F",
                    "SilphCo_9F", "SilphCo_10F", "SilphCo_11F"):
                edge = boundary_index(resume)
                for sid, fn in parts:
                    if boundary_index(sid) > edge:
                        break
                    fn()
    st = g.st()
    require(st["map"] == "SaffronCity", f"off Saffron's streets: {g.pos()}")
    require("FLAG_WORLD_MAP_SILPH_CO_1F" in st["flags"],
            "the building's own world-map flag (1F's `OnTransition`)")
    require(g.bag_count("CARD_KEY") == 1, f"the CARD KEY in the bag: {st['bag']}")
    # The two doors the walk opened (their flags are what the map loads read).
    require("FLAG_SILPH_3F_DOOR_2" in st["flags"],
            f"3F's own door flag: {[f for f in st['flags'] if 'SILPH' in f]}")
    require("FLAG_SILPH_11F_DOOR" in st["flags"],
            f"11F's own door flag: {[f for f in st['flags'] if '11F' in f]}")
    # GIOVANNI's defeat is the story's own pair, and the street is what reads it.
    require("FLAG_HIDE_SAFFRON_ROCKETS" in st["flags"]
            and "saffron_rockets_gone" in st["flags"],
            f"the rockets' own flag (GIOVANNI's `setflag`): "
            f"{[f for f in st['flags'] if 'SAFFRON' in f]}")
    require("FLAG_HIDE_SAFFRON_CIVILIANS" not in st["flags"],
            f"the civilians are back (his `clearflag`): "
            f"{[f for f in st['flags'] if 'CIVILIAN' in f]}")
    require(g.bag_count("MASTER_BALL") == 1,
            f"the MASTER BALL in the bag: {st['bag']}")
    # NOTE (M1043, the M1041 §5.1 shape): the port's PRESIDENT is a hand-written
    # branch (`game.rs`'s `is_president`) that hands the ball over and pushes
    # its own story flag `master_ball`, but does **not** set the ROM row's
    # `FLAG_GOT_MASTER_BALL_FROM_SILPH` (`SilphCo_11F_EventScript_President`'s
    # own `setflag`).  The assertion leans on what the port really writes: the
    # item (the ROM's `giveitem_msg` lands it too) and the mirror flag — the
    # gap is named in the notes, not fixed here (no `crates/` in this slice).
    require("master_ball" in st["flags"]
            or "FLAG_GOT_MASTER_BALL_FROM_SILPH" in st["flags"],
            f"the PRESIDENT's own one-time flag: "
            f"{[f for f in st['flags'] if 'MASTER' in f or 'master' in f]}")
    gone = [t for t in SAFFRON_ROCKETS if g.npc_at(*t) is None]
    require(len(gone) == len(SAFFRON_ROCKETS),
            f"the street's Rockets: {[(t, g.npc_at(*t)) for t in SAFFRON_ROCKETS]} "
            f"(before the building they were {rockets_before})")
    require(g.npc_at(*SAFFRON_CIVILIAN) is not None,
            f"the civilian {SAFFRON_CIVILIAN} is back on the street")
    require("FLAG_BADGE04_GET" in st["flags"], "the Rainbow Badge still stands")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 4,
            f"four badges (the fifth is the story's to give): "
            f"{[f for f in st['flags'] if 'BADGE' in f]}")
    require(st["trainers"] > trainers0,
            f"the building's trainers were really fought "
            f"({trainers0} -> {st['trainers']})")
    print(f"  [silph] the building is clear: money {st['money']}, "
          f"bag {st['bag'][-3:]}, trainers {st['trainers']}, dex {st['dex']}, "
          f"party {[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
          flush=True)
    ev("m20", st)


# ── m21: Saffron Gym — the pad maze, the seven psychics, SABRINA ────────
#
# m20's own last flag (`FLAG_HIDE_SAFFRON_ROCKETS`) is the gym door's key, and
# the room behind it is the cartridge's warp-pad puzzle: nine little rooms in a
# 3x3, joined only by pairs of standing warps (`SaffronCity_Gym/events.json`'s
# 30 pads, each one's `dest_warp_id` resolving to its partner on the same map),
# plus the three entry mats on row 23 that walk back out to Saffron's (46,12).
# The pad graph and every walking lane below are solved offline off the port's
# own assets with the same rules the driver's `nav` uses (collision +
# behaviours + the warp table): `/tmp/m1044/probe/gym_route.py`.
#
# The route: the door lands the player on (14,23) (Saffron w3's
# `dest_warp_id 1`), B3's east mouth is the (18,20) pad to C3, and SABRINA's
# room (B2) hangs off A1's (0,7) pad alone — so a gym that fights its seven
# trainers walks the rooms in one sweep (C3 -> C2 -> C1 -> A1 -> A2 -> A3 ->
# B1 -> A1) and then enters her room; the party's own bottles are what the
# sweep spends, so the lane leaves the building, heals and restocks, and comes
# back for her (the capture's own state: m20's tail leaves the bag with no
# bottle at all and the lead at 0 HP).
#
# Every trainer faces down with sight 3, so the *first tile of his own row* is
# what a walk into the room crosses; the sight ritual is the fight, and the
# save's own trainer count (`defeated_trainers.len()`) is the proof it
# happened.  A beaten trainer keeps his tile but not his line (M568), so the
# same walk on a ladder's second attempt is silent — the leg's own set of
# fired rows is what the "seven were really fought" assertion reads.
GYM_ENTRY_LANDING = (14, 23)        # SaffronCity w3 -> the gym's w1 entry mat
GYM_SABRINA = (14, 11)              # the leader's own tile
GYM_SABRINA_STAND = (14, 12)        # the tile south of her (the talk stand)
# The way out is the *middle* mat: (13..15,23) all carry `SaffronCity` warps in
# the map data, but only (14,23)'s metatile has a warp behaviour (0x65 — the
# side two read 0), and the port (like the ROM's own `GetWarpEventAtPosition`
# gate) fires a warp only on a tile whose behaviour says so.  m21's first walk
# found it the hard way: the press onto (15,23) stood the player on the mat and
# nothing happened.
GYM_DOOR_MAT = GYM_ENTRY_LANDING     # (14,23) -> SaffronCity (46,12)
GYM_DOOR_MAT_STAND = (14, 22)
# (`name`, the trainer's own tile, the first tile of his sight row).
GYM_TRAINER_ROWS = (
    ("PSYCHIC_CAMERON", (24, 18), (24, 21)),
    ("PSYCHIC_TYRON", (24, 10), (24, 12)),
    ("PSYCHIC_JOHAN", (24, 2), (24, 4)),
    ("PSYCHIC_PRESTON", (4, 2), (4, 4)),
    ("CHANNELER_STACY", (4, 10), (4, 13)),
    ("CHANNELER_TASHA", (4, 18), (4, 21)),
    ("CHANNELER_AMANDA", (14, 2), (14, 5)),
)
# The lane's own rows, in the order the walk crosses them: ("walk", x, y) one
# walk of the room, ("pad", approach, press, landing) the step onto a pad (the
# approach tile plus the press *is* the pad), ("fight", row, name) the walk
# into a trainer's own row, ("out", approach, press) the walk out through the
# entry mats.  Every pad's `dest_warp_id` and landing is verified offline.
GYM_TO_SABRINA = (
    ("walk", (17, 20), "the (18,20) pad's own side"),
    ("pad", (17, 20), "right", (28, 23), "the (18,20) pad -> C3 (28,23)"),
    ("walk", (28, 21), "the (28,20) pad's own side"),
    ("pad", (28, 21), "up", (28, 12), "the (28,20) pad -> C2 (28,12)"),
    ("walk", (28, 14), "C2: south, below TYRON's own row"),
    ("walk", (21, 14), "C2: west along row 14 (his body blocks row 10)"),
    ("walk", (21, 12), "the (20,12) pad's own side"),
    ("pad", (21, 12), "left", (20, 4), "the (20,12) pad -> C1 (20,4)"),
    ("walk", (20, 6), "the (20,7) pad's own side"),
    ("pad", (20, 6), "down", (0, 4), "the (20,7) pad -> A1 (0,4)"),
    ("walk", (0, 6), "the (0,7) pad's own side"),
    ("pad", (0, 6), "down", (18, 15), "the (0,7) pad -> B2 (18,15)"),
    ("walk", (14, 12), "SABRINA's own talk stand (she is at (14,11))"),
)
# The seven trainers' sweep — **cheap rooms first** (m21's own measurement: the
# sweep is what the lead survives on, and PRESTON/STACY's one-mon rooms are
# what carries it up a level before JOHAN's four and CAMERON's three): A1's two
# rooms first, then A2/A3/B1, then back up through C1/C2/C3 on the way out —
# JOHAN's, TYRON's and CAMERON's rows are only walked then.  Every lane row is
# solved offline so each walk crosses the row it is *meant* to cross
# (`/tmp/m1044/probe/gym_tour.py`, which flags any walk that crosses an
# unfought trainer's line).
GYM_TOUR = (
    ("walk", (17, 20), "the (18,20) pad's own side"),
    ("pad", (17, 20), "right", (28, 23), "the (18,20) pad -> C3 (28,23)"),
    ("walk", (28, 21), "the (28,20) pad's own side (clear of CAMERON's x24 row)"),
    ("pad", (28, 21), "up", (28, 12), "the (28,20) pad -> C2 (28,12)"),
    ("walk", (28, 14), "C2: south, below TYRON's own row"),
    ("walk", (21, 14), "C2: west along row 14 (his body blocks row 10)"),
    ("walk", (21, 12), "the (20,12) pad's own side"),
    ("pad", (21, 12), "left", (20, 4), "the (20,12) pad -> C1 (20,4)"),
    ("walk", (20, 6), "the (20,7) pad's own side (clear of JOHAN's x24 row)"),
    ("pad", (20, 6), "down", (0, 4), "the (20,7) pad -> A1 (0,4)"),
    ("fight", (4, 4), "PSYCHIC_PRESTON"),
    ("walk", (7, 7), "the (8,7) pad's own side"),
    ("pad", (7, 7), "right", (0, 15), "the (8,7) pad -> A2 (0,15)"),
    ("fight", (4, 13), "CHANNELER_STACY"),
    ("walk", (7, 15), "the (8,15) pad's own side"),
    ("pad", (7, 15), "right", (8, 23), "the (8,15) pad -> A3 (8,23)"),
    ("fight", (4, 21), "CHANNELER_TASHA"),
    ("walk", (1, 23), "the (0,23) pad's own side"),
    ("pad", (1, 23), "left", (16, 7), "the (0,23) pad -> B1 (16,7)"),
    ("fight", (14, 5), "CHANNELER_AMANDA"),
    ("walk", (16, 5), "the (16,4) pad's own side"),
    ("pad", (16, 5), "up", (8, 4), "the (16,4) pad -> A1 (8,4)"),
    ("walk", (0, 5), "A1: the (0,4) pad's own side"),
    ("pad", (0, 5), "up", (20, 7), "the (0,4) pad -> C1 (20,7)"),
    ("fight", (24, 5), "PSYCHIC_JOHAN"),
    ("walk", (20, 5), "C1: the (20,4) pad's own side"),
    ("pad", (20, 5), "up", (20, 12), "the (20,4) pad -> C2 (20,12)"),
    ("fight", (24, 12), "PSYCHIC_TYRON"),
    ("walk", (27, 12), "the (28,12) pad's own side"),
    ("pad", (27, 12), "right", (28, 20), "the (28,12) pad -> C3 (28,20)"),
    ("fight", (24, 21), "PSYCHIC_CAMERON"),
    ("walk", (28, 22), "the (28,23) pad's own side"),
    ("pad", (28, 22), "down", (18, 20), "the (28,23) pad -> B3 (18,20)"),
    ("walk", GYM_DOOR_MAT_STAND, "the middle mat's own row"),
    ("out", GYM_DOOR_MAT_STAND, "down", "the (14,23) mat -> Saffron (46,12)"),
)
# ... and the way out, from A1 or from SABRINA's room: the pads run backwards
# (A1 -> A2 -> A3 -> C3 -> B3) and the entry mats hand the street back.
GYM_OUT_OF_A1 = (
    ("walk", (7, 7), "the (8,7) pad's own side"),
    ("pad", (7, 7), "right", (0, 15), "the (8,7) pad -> A2 (0,15)"),
    ("walk", (7, 15), "the (8,15) pad's own side"),
    ("pad", (7, 15), "right", (8, 23), "the (8,15) pad -> A3 (8,23)"),
    ("walk", (7, 20), "the (8,20) pad's own side"),
    ("pad", (7, 20), "right", (20, 23), "the (8,20) pad -> C3 (20,23)"),
    ("walk", (28, 22), "the (28,23) pad's own side"),
    ("pad", (28, 22), "down", (18, 20), "the (28,23) pad -> B3 (18,20)"),
    ("walk", GYM_DOOR_MAT_STAND, "the middle mat's own row"),
    ("out", GYM_DOOR_MAT_STAND, "down", "the (14,23) mat -> Saffron (46,12)"),
)
GYM_OUT_OF_B2 = (
    ("walk", (17, 15), "the (18,15) pad's own side"),
    ("pad", (17, 15), "right", (0, 7), "the (18,15) pad -> A1 (0,7)"),
) + GYM_OUT_OF_A1


# What the gym's kit sells when the purse cannot buy the trip, in order: the
# Nugget m12 handed over is vendor trash, and beyond it the TMs this party will
# never teach (TM19's GIGA DRAIN, TM03's WATER PULSE, TM28's DIG — the bag has
# two) are what a player with an empty purse parts with before a leader fight.
# (The Moon Stone is *not* on the counter: the port's own item table prices it
# at 0, and `ShopMenu::sellable` lists priced, non-key rows only — M1044's
# first attempt at the retry's sale found that out.)
GYM_SELL_ORDER = ("NUGGET", "TM19", "TM03", "TM28", "TM34", "TM39")
# The X items the leader's fight wants in the bag: `silph_boss` stacks three
# X ATTACKs while the hoard is >= 6 deep (M1043 §8.2's own rule), and three
# stages (x2.5) is what makes her ALAKAZAM a two-hit mon instead of a
# five-bottle grind.  Only Celadon's 5F shelf sells them, so the top-up is a
# detour — and it is skipped outright when the bag is already deep enough.
GYM_X_ITEMS = 6
# ... and the bottles the trip will not trade away for them.
GYM_MIN_BOTTLES = 4


def the_x_items(g, item=ROAD_POTION):
    """Top the X ATTACK hoard up to `GYM_X_ITEMS` (the shelf is Celadon's own
    — `celadon_x_items` walks there and back), but never at the bottles' own
    cost: a purse that cannot pay for both keeps the bottles (`GYM_MIN_BOTTLES`
    is the trip's floor).  Idempotent: a hoard already deep enough — or a purse
    that cannot reach the shelf — walks nothing."""
    if g.bag_count("X_ATTACK") >= GYM_X_ITEMS:
        return g.st()
    short = (GYM_X_ITEMS - g.bag_count("X_ATTACK")) * item_price("X_ATTACK")
    floor = GYM_MIN_BOTTLES * item_price("HYPER_POTION")
    if g.st()["money"] - short < floor:
        print(f"  [gym] the X-item shelf is out of reach: X_ATTACK "
              f"x{g.bag_count('X_ATTACK')}, money {g.st()['money']} (the "
              f"bottles' own floor is {floor})", flush=True)
        return g.st()
    st = celadon_x_items(g, count=GYM_X_ITEMS, guards=0, item=item)
    print(f"  [gym] the X-item shelf: X_ATTACK x{g.bag_count('X_ATTACK')}, "
          f"money {st['money']}", flush=True)
    return st


def gym_kit(g, item=None):
    """The bottle the gym's fights drink: the building's own (`silph_kit`) —
    m20's tail leaves the bag dry and the leg's first errand is the Mart."""
    return silph_kit(g, item)


def gym_field(g, item=None, mark=None, lead_only=True):
    """The gym's own field loop (`hideout_field`): a step's battle is played
    with the lead's best answer and the bottles stay on the lead — the
    alternates are L13..23 and the gym's own mons are L31..43.

    M1068: `avoid_disable` — the Saffron gym's own psychics open with DISABLE
    (the trace shows `CHARIZARD used CUT! … It was disabled!` and the lead
    standing in front of SLOWBRO's WATER GUN), and this ladder is the one the
    capture's m21 died on five times (`docs/regression-m1068/notes.md` §4.3).
    M1064 measured the same rule for the Route 22 rival's ALAKAZAM."""
    return hideout_field(g, gym_kit(g, item), mark, lead_only=lead_only,
                         avoid_disable=True)


def gym_step(g, x, y, item=None, mark=None, tries=8):
    """One walk of the gym's rooms (or of Saffron's streets, `saffron_gym_enter`'s
    own walk in).  The rooms' corridors *are* the sight rows — the seven psychics
    face down the room they stand in — so the walk goes straight through them
    (`avoid=False`): the fights are the road.  `nav_to`'s own battle handling
    is out (`fight=False`) and the field plays them, so the bottles stay on
    the lead (`walk`'s handler uses `road_battle`'s defaults, which M1043
    §4.2 measured letting the alternates drink)."""
    for _ in range(tries):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["mode"] == "overworld" and (st["x"], st["y"]) == (x, y):
            return st
        spray_repel(g)
        try:
            s = g.nav_to(x, y, tries=40, item=None, fight=False)
        except Whiteout:
            raise
        except AssertionError as e:
            raise AssertionError(f"the gym's walk to ({x}, {y}) never came: "
                                 f"{g.pos()} ({e})")
        if g.in_battle_chain(s):
            gym_field(g, item, mark)
    raise AssertionError(f"the gym's walk to ({x}, {y}) never came: "
                         f"{g.pos()} ({g.st()['mode']})")


def gym_pad(g, frm, press, landing, item=None, mark=None):
    """One of the gym's pads: the tile the walk *steps onto* is the ride (a
    standing warp, `is_standing_warp`'s 0x60..0x6F), so the walk goes to `frm`
    (the free tile beside it), faces and presses onto the pad, and the landing
    is the proof.  Idempotent: already standing on the landing walks nothing."""
    for _ in range(30):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        require(st["map"] == "SaffronCity_Gym",
                f"the gym's own floor: {g.pos()}")
        if (st["x"], st["y"]) == landing and not st.get("moving"):
            return st
        gym_step(g, *frm, item=item, mark=mark)
        g.face(press)
        g.d.press(press)
        for _ in range(60):
            g.step(4)
            st = gym_field(g, item, mark)
            if (st["x"], st["y"]) == landing and not st.get("moving"):
                return st
    raise AssertionError(f"the gym's pad at {frm} (press {press}) never landed "
                         f"{landing}: {g.pos()}, the tile pressed onto reads "
                         f"{g.grid()['grid'][frm[1]][frm[0]]!r}")


def gym_fight(g, row, who, item=None, mark=None):
    """Walk into `who`'s own sight row and let the field fight the ritual the
    sight starts.  True when this walk is what fought him, False when his row
    is silent because he is already down (a beaten trainer keeps his tile but
    not his line — M568, so a ladder's second attempt and a resumed segment
    both walk these rows again with the fight behind them).  The save's own
    trainer count is what says the battle happened."""
    for _ in range(20):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        before = st["trainers"]
        gym_step(g, *row, item=item, mark=mark)
        # the sight ritual fires a beat *after* the step lands: the row is
        # waited out (and fought) before it is read as silent
        for _ in range(30):
            st = gym_field(g, item, mark)
            if st["trainers"] > before:
                print(f"  [gym] {who} is down: trainers {st['trainers']}, "
                      f"party {[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
                      flush=True)
                return True
            if not g.in_battle_chain(st) and not st.get("script"):
                break
        g.step(16)
        st = gym_field(g, item, mark)
        if st["trainers"] > before:
            print(f"  [gym] {who} is down: trainers {st['trainers']}, "
                  f"party {[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
                  flush=True)
            return True
        if (st["x"], st["y"]) == tuple(row) and not st.get("moving"):
            print(f"  [gym] {who}'s row {row} is already silent (he is down)",
                  flush=True)
            return False
    raise AssertionError(f"the {who} row {row} never came: {g.pos()} "
                         f"trainers {g.st()['trainers']}")


def gym_out(g, item=None, mark=None):
    """The way out of the gym's own front room: stand on the entry mats' row
    and press down onto (15,23) — one of the three mats that walk back to
    Saffron's (46,12), the gym door's own tile — then `step_off_warp`'s press
    down to (46,13)."""
    for _ in range(20):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["map"] == "SaffronCity":
            return step_off_warp(g)
        require(st["map"] == "SaffronCity_Gym", f"the gym's own floor: {g.pos()}")
        gym_step(g, *GYM_DOOR_MAT_STAND, item=item, mark=mark)
        g.face("down")
        g.d.press("down")
        for _ in range(60):
            g.step(4)
            st = gym_field(g, item, mark)
            if st["map"] == "SaffronCity":
                return step_off_warp(g)
    raise AssertionError(f"the gym's own door never gave the street back: "
                         f"{g.pos()}")


def gym_lane(g, lane, item=None, mark=None):
    """Walk one of the gym's own lanes, every row in the order the route
    crosses it.  Returns the rows that fired a fight (the caller's proof the
    seven psychics were really fought)."""
    fired = []
    for row in lane:
        if row[0] == "walk":
            gym_step(g, row[1][0], row[1][1], item=item, mark=mark)
        elif row[0] == "pad":
            gym_pad(g, row[1], row[2], row[3], item=item, mark=mark)
        elif row[0] == "fight":
            if gym_fight(g, row[1], row[2], item=item, mark=mark):
                fired.append(row[2])
        elif row[0] == "out":
            gym_out(g, item=item, mark=mark)
        else:
            raise AssertionError(f"unknown gym lane row {row!r}")
    gym_field(g, item, mark)
    return fired


def saffron_gym_enter(g, item=None, mark=None):
    """Saffron's street to the gym's own floor: the door's approach (46,13) —
    the Rocket's own tile while the city is Rocket-held, empty once m20's
    GIOVANNI is down — the press up, the entry mat (14,23) and off it.
    Idempotent: a player already inside walks nothing."""
    for _ in range(12):
        st = g.st()
        m = st["map"]
        if m == "SaffronCity_Gym":
            return step_off_warp(g)
        if m == "SaffronCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "SaffronCity":
            gym_step(g, SAFFRON_GYM_APPROACH[0], SAFFRON_GYM_APPROACH[1],
                     item=item, mark=mark)
            g.face("up")
            g.d.press("up")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m21 cannot reach Saffron's gym from {g.pos()}")
    require(g.st()["map"] == "SaffronCity_Gym",
            f"the gym's own door never came: {g.pos()}")
    return step_off_warp(g)


def gym_walkthrough(g, item=ROAD_POTION):
    """The gym door's own walk, for the helper m17 owns (`saffron_gym_door`'s
    open state — the rockets scattered, the Marsh Badge slice's lane): in
    through the entry mat, across the pads to SABRINA's doorway, and back out
    to Saffron's street below the door.  No battle is fought (her room is only
    *reached*) — the badge is `m21`'s own."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "SaffronCity_PokemonCenter_1F":
            leave_center(g)
        elif m in ("SaffronCity", "SaffronCity_Gym"):
            saffron_gym_enter(g, item)
            gym_lane(g, GYM_TO_SABRINA, item=item)
            st = g.st()
            require(st["map"] == "SaffronCity_Gym"
                    and (st["x"], st["y"]) == GYM_SABRINA_STAND,
                    f"SABRINA's own doorway never came: {g.pos()}")
            print(f"  [gym] the pad maze crossed: at SABRINA's own doorway "
                  f"({GYM_SABRINA_STAND}), her tile {GYM_SABRINA} — "
                  f"trainers {st['trainers']}", flush=True)
            gym_lane(g, GYM_OUT_OF_B2, item=item)
            st = g.st()
            if st["map"] == "SaffronCity":
                walk(g, SAFFRON_GYM_APPROACH[0], SAFFRON_GYM_APPROACH[1] + 1,
                     tries=900, item=item)
                return g.st()
        else:
            raise Replan(f"m17 cannot walk the gym from {g.pos()}")
    raise AssertionError(f"the gym's own walkthrough never came back: {g.pos()}")


def m21_marsh_badge(g, ev, resume=None):
    """Saffron Gym: the pad maze, the seven psychics and the MARSH BADGE.

    The leg starts where m20 left the player — Saffron's street with the
    Rockets scattered — and the street state is the reason for its own shape:
    m20's tail leaves the bag with **no bottle at all** and the lead at 0 HP,
    so the first errand is the city's own Center and Mart (`m21a_kit`), the
    second is the gym's eight fights (`m21b_trainers` — the sweep that fights
    every one of the room's seven trainers on the way to SABRINA's room), and
    because that sweep is what spends the bottles, the lane walks *out* again,
    heals and restocks (`m21c_ring`) and comes back for the leader herself: her
    room hangs off A1's (0,7) pad alone, so the second entry is the short lane
    straight to her doorway, and the X-item prelude m20 measured
    (`boss_boost` — X ATTACK's stages are what out-run her ALAKAZUM L43's
    RECOVER) is spent on her fight alone.  GIOVANNI's own flag
    (`FLAG_HIDE_SAFFRON_ROCKETS`) is what opened the door; her defeat writes
    `FLAG_BADGE06_GET`, `FLAG_DEFEATED_SABRINA` and the cartridge's TM04
    (`FLAG_GOT_TM04_FROM_SABRINA`).

    The rooms are the pad graph (`GYM_TOUR` / `GYM_TO_SABRINA`), every hop's
    landing verified, and the trainers are fought by walking into their own
    sight rows — their `trainerbattle_single`, the way the cartridge hands
    them over.  The way out is the pads run backwards (`GYM_OUT_OF_B2`), the
    entry mats' own door and the Center's heal after it."""
    item = road_item(g)
    trainers0 = g.st()["trainers"]
    fought = set()
    resumed_past = (resume is not None
                    and boundary_index(resume) >= boundary_index("m21b_trainers"))

    def the_kit():
        # A segment can hand this leg a purse that spent itself in m20's own
        # rooms (M1044's parallel: money 9312 and an empty bag after the
        # building), so the kit is *computed*, not assumed: heal, then sell
        # down the reserve only as far as the bottle target needs, then spend
        # what is left on the X items the leader's fight is stacked with.
        saffron_center(g, item)
        want = 8                      # bottles the eight-fight trip wants
        sell, purse = [], g.st()["money"]
        for name in GYM_SELL_ORDER:
            if purse // item_price("HYPER_POTION") >= want:
                break
            have = g.bag_count(name)
            if have:
                # the counter pays half (`ShopMenu`'s own `price / 2`) and the
                # whole stack goes, so the *simulated* purse is what decides
                # how far down the reserve the visit has to go
                sell.append(name)
                purse += item_price(name) // 2 * have
        if sell:
            print(f"  [gym] the purse is short of {want} bottles — selling "
                  f"{list(sell)}", flush=True)
            # the sale happens at the counter (the same visit), and the
            # bottles are bought on the next pass — after the X items, which
            # the leader's fight is the one that wants
            saffron_mart(g, hyper_potions=0, revives=0, item=item,
                         sell=tuple(sell))
        the_x_items(g, item)
        saffron_mart(g, hyper_potions=want, revives=0, item=item)
        st = g.st()
        print(f"  [gym] the city's own kit: money {st['money']}, bag "
              f"{st['bag'][-5:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
        at_boundary(g, "m21a_kit")

    def the_trainers():
        # in, the seven rooms' sweep (the lane's own last row is the way back
        # out through the entry mats — the bottles the sweep spends are what
        # the leader's own trip re-buys)
        saffron_gym_enter(g, item, mark)
        fought.update(gym_lane(g, GYM_TOUR, item=item, mark=mark))
        st = g.st()
        require(st["map"] == "SaffronCity",
                f"the gym's own street never came back: {g.pos()}")
        # The proof is the **save's own trainer count**, not this pass's rows:
        # a ladder's first attempt can faint mid-sweep (the count is already
        # up — M1044's capture: four rows fought, a whiteout in JOHAN's, three
        # more on the retry), and what has to hold is that the seven went down
        # *somewhere* in this leg.  The rows this pass fired are the report;
        # the count is the assertion.
        require(st["trainers"] >= trainers0 + len(GYM_TRAINER_ROWS)
                or resumed_past,
                f"the gym's own seven psychics were really fought: trainers "
                f"{trainers0} -> {st['trainers']} (want "
                f"+{len(GYM_TRAINER_ROWS)}); this pass fired "
                f"{sorted(fought)} (resumed past the sweep: {resumed_past})")
        at_boundary(g, "m21b_trainers")

    def the_ring():
        # the leader's own trip: the Center again (the sweep's attrition is
        # what it heals), the Mart's top-up out of the sweep's own prize money
        # and the X-item shelf — her fight is the one the prelude is for
        saffron_center(g, item)
        saffron_mart(g, hyper_potions=8, revives=0, item=item)
        the_x_items(g, item)
        st = g.st()
        print(f"  [gym] the leader's own kit: money {st['money']}, bag "
              f"{st['bag'][-5:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
        saffron_gym_enter(g, item, mark)
        gym_lane(g, GYM_TO_SABRINA, item=item, mark=mark)
        st = g.st()
        require(st["map"] == "SaffronCity_Gym"
                and (st["x"], st["y"]) == GYM_SABRINA_STAND,
                f"SABRINA's own doorway never came: {g.pos()}")
        at_boundary(g, "m21c_ring")

    def the_badge():
        for _ in range(30):
            st = g.st()
            if mark is not None and g.whiteouts > mark:
                raise Whiteout(g.last_whiteout)
            if "FLAG_BADGE06_GET" in st["flags"]:
                break
            if g.in_battle_chain(st):
                # her own room: the X-item prelude (the rival's FEATHERDANCE
                # lesson, one gym later — GUARD_SPEC where the bag has one)
                # and then the road loop with the bottles kept for the lead
                silph_boss(g, item, mark, boosted_style="physical")
                continue
            if clear_prompts(g):
                continue
            require(g.npc_at(*GYM_SABRINA) is not None,
                    f"SABRINA is not in her room: {g.pos()}")
            gym_step(g, *GYM_SABRINA_STAND, item=item, mark=mark)
            g.face("up")
            g.d.press("a")
            g.step(10)
        st = g.st()
        require("FLAG_BADGE06_GET" in st["flags"],
                f"the MARSH BADGE never came: {g.pos()} "
                f"{[f for f in st['flags'] if 'BADGE' in f]}")
        page_scene(g)
        # out of her room, down the pads, out of the door, and the Center's
        # own heal — a player's own last errand of a gym
        gym_lane(g, GYM_OUT_OF_B2, item=item, mark=mark)
        st = g.st()
        require(st["map"] == "SaffronCity",
                f"the gym's own street never came back: {g.pos()}")
        saffron_center(g, item)
        st = g.st()
        walk(g, SAFFRON_GYM_APPROACH[0], SAFFRON_GYM_APPROACH[1] + 1,
             tries=1600, item=item)

    parts = [("m21a_kit", the_kit), ("m21b_trainers", the_trainers),
             ("m21c_ring", the_ring)]
    mark = g.whiteouts
    # Five tries, not three: the leader's fight is the one this leg cannot
    # stack away — her ALAKAZAM's RECOVER/CALM_MIND and VENOMOTH's SUPERSONIC
    # are dice the driver does not control (M1044's legs: won with four
    # bottles once, lost with nine the next).  Each retry re-heals at the
    # Center and re-arms out of the reserve the kit kept, so the ladder is
    # strictly better than the dice it replaces.
    attempts = 5
    for attempt in range(1, attempts + 1):
        try:
            mark = g.whiteouts
            for part in leg_parts(resume, parts, "m21_marsh_badge"):
                part()
                if g.whiteouts > mark:
                    raise Whiteout(g.last_whiteout)
            the_badge()
            break
        except (Whiteout, Replan) as e:
            if attempt == attempts:
                raise
            print(f"  [gym] attempt {attempt}/{attempts}: {e} — back onto the "
                  f"road", flush=True)
            # a wake-up lands at Saffron's Center (the leg's own heal): when
            # the segment booted past a part the wake-up still has to walk it
            # (the M1041 §5.8 rule, m20's own ladder)
            if resume is not None and g.st()["map"] != "SaffronCity_Gym":
                edge = boundary_index(resume)
                for sid, fn in parts:
                    if boundary_index(sid) > edge:
                        break
                    fn()
    st = g.st()
    require(st["map"] == "SaffronCity", f"off Saffron's streets: {g.pos()}")
    require("FLAG_DEFEATED_SABRINA" in st["flags"],
            f"SABRINA's own defeat flag: "
            f"{[f for f in st['flags'] if 'SABRINA' in f]}")
    require("FLAG_BADGE06_GET" in st["flags"], "FLAG_BADGE06_GET (Marsh Badge)")
    require("FLAG_GOT_TM04_FROM_SABRINA" in st["flags"]
            or "TM04" in st["flags"],
            f"the TM04 hand-over's own flag: "
            f"{[f for f in st['flags'] if 'TM0' in f]}")
    require(g.bag_count("TM04") == 1, f"TM04 in the bag: {st['bag']}")
    require("FLAG_BADGE04_GET" in st["flags"],
            "the Rainbow Badge still stands")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 5,
            f"five badges (KOGA's own is the story's to give): "
            f"{[f for f in st['flags'] if 'BADGE' in f]}")
    require(st["trainers"] > trainers0,
            f"the gym's trainers were really fought ({trainers0} -> "
            f"{st['trainers']})")
    require((st["x"], st["y"]) == (SAFFRON_GYM_APPROACH[0],
                                   SAFFRON_GYM_APPROACH[1] + 1),
            f"not in front of the gym door: {g.pos()}")
    print(f"  [gym] the MARSH BADGE: money {st['money']}, bag {st['bag'][-4:]}, "
          f"trainers {st['trainers']}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    ev("m21", st)


# ── m22: the POKé FLUTE's own road (Route 12's SNORLAX -> HM03) ─────────
#
# m19 spent the Tower on the flute and m20/m21 left it in the bag: the two
# sleeping SNORLAX (Route 12 south of Lavender, Route 16 west of Celadon) are
# what it was for, and each one fences a land road to Fuchsia — Route 16's the
# Cycling Road's, Route 12's the Silence Bridge's.  This leg takes the bridge:
# Saffron's own gate house back onto Route 8, Lavender Town (Center and Mart —
# m21's tail left the party healed but the *bag* without a bottle), the town's
# south seam onto Route 12, and then the map's own quirk: the strip below
# Lavender is fenced off from the rest of Route 12 by the inlet (`Route12`'s
# rows 16..21 are walls and water at every x the strip reaches), so the road
# crosses through its own north gate house (`Route12_NorthEntrance_1F`'s two
# doors) before it can reach the beast at (14,70) — the soul corridor at row 69
# is `(14,69)` alone, which is what makes the SNORLAX a roadblock.  Talking to
# it opens the cartridge's own question (`Want to use the POKé FLUTE?`), and
# YES throws the player into the L30 wild battle; the beast is flagged off the
# map *before* the fight, so the road south is open the moment control comes
# back.  Then the second half of Route 12, Route 13's own west lane, Route 14's
# descent and Route 15's west end (through its pass-through gate house — the
# ledge at row 9 fences the road's own two halves) into Fuchsia City.
#
# The Safari Zone's house is on Fuchsia's north side (`FuchsiaCity`'s (24,5)):
# the counter row asks the ¥500 (30 SAFARI BALLS, 600 steps — `EnterSafariMode`,
# the port's `try_enter_safari`), the house's own inner gate drops the player
# into the CENTER area's exit mats, and HM03 waits in the WEST area's Secret
# House — its attendant hands it over for `FLAG_GOT_HM03`.  The zone's own
# battles (no FIGHT, `SAFARI_BALL` only) are the piece the road does *not*
# want, so the walk keeps to the grass-free floor the BFS prefers and the leg's
# own run is the measurement of how far that holds.
#
# The WEST area is cut in two by **elevation cliffs** (M370's layer): the
# plateau at rows 12..25 sits at elevation 4 against the ground's 3, and the
# only crossings `IsElevationMismatchAt` lets through are the two elevation-0
# stair tiles `(29,23)/(30,23)` and `(14,26)/(15,26)` (both inside the eastern
# half).  The Secret House's own northwest region hangs off the NORTH area's
# **western** mouth alone — `North`'s `(10,34)/(11,34)` into WEST
# `(30,5)/(31,5)`; the eastern mouth `(21,34)` lands at `(38,5)` and cannot
# reach `(12,8)` at all (the engine's own BFS: `game.rs`'s
# `safari_west_cliffs_leave_one_mouth`).  The zone's walks run `elev_aware`
# (M1050): the collision-only grid plans straight over the cliffs, learns one
# refused tile per replan and stalls forever (M1049's 11-tile thrash).
SAFFRON_GATE_DOOR = (58, 27)         # SaffronCity w10 -> Route8_WestEntrance w1
SAFFRON_GATE_STAND = (57, 27)        # the door's own step (the mouth faces east)
GATE_HOUSE_ROUTE8_STAND = (10, 5)    # the house's east door (11,5) -> Route8 (7,10)
LAVENDER_SOUTH_SEAM = (11, 19)       # LavenderTown's south lane -> Route12 (11,0)
ROUTE12_GATE_DOOR = (14, 15)         # Route12 w1 -> Route12_NorthEntrance_1F
ROUTE12_GATE_STAND = (14, 14)        # the tile above the gate's own door
ROUTE12_GATE_OUT = (5, 10)           # the house's south door (5,11) -> Route12 (14,21)
ROUTE12_GATE_LANDING = (14, 21)      # the house's own mat, on Route12's south half
ROUTE12_SNORLAX = (14, 70)           # the sleeping beast
ROUTE12_SNORLAX_STAND = (14, 69)     # the tile above it (row 69's only floor)
ROUTE12_SOUTH_SEAM = (14, 118)       # Route12's last floor before Route13 (62,0)
ROUTE13_WEST_SEAM = (1, 11)          # Route13's west edge (0,11) -> Route14 (23,11)
ROUTE14_SOUTH_SEAM = (1, 52)         # Route14's west column -> Route15 (71,12)
ROUTE15_EAST_STAND = (17, 11)        # the road's own gate house mouth (16,11)
ROUTE15_EAST_GATE = (2, 6)           # the house's west door (1,6) -> Route15 (9,11)
ROUTE15_WEST_SEAM = (1, 11)          # Route15's west edge (0,11) -> Fuchsia (47,21)
FUCHSIA_SAFARI_DOOR_STAND = (24, 6)  # FuchsiaCity w0 (24,5): the Safari house
SAFARI_COUNTER_STAND = (4, 4)        # the entrance house's trigger row is y=3
SAFARI_INNER_STAND = (4, 2)          # the house's own gate (4,1) -> the Center
SAFARI_EAST_STAND = (42, 16)         # the CENTER's east mouth (43,16) -> the EAST area
SAFARI_NORTH_STAND = (9, 10)         # the EAST area's north mouth (8,10) -> the NORTH area
SAFARI_WEST_STAND = (11, 33)         # the NORTH area's *western* mouth (11,34) -> WEST (31,5)
SAFARI_HOUSE_DOOR_STAND = (12, 8)    # the WEST area's Secret House door (12,7)
SAFARI_ATTENDANT = (6, 5)            # the HM03 giver
SAFARI_ATTENDANT_STAND = (6, 6)      # the tile below him


def saffron_to_lavender(g, item=None, hops=90):
    """Saffron to Lavender the short way — the mirror of m20's own
    `lavender_to_saffron`: the city's west door (58,27) into the Route 8 gate
    house, the guard row crossed east, the house's road door (11,5), and then
    Route 8 itself east (`route8_to_lavender` walks the lane its own way — the
    road's trainers fence it, so it fights through).  Every hop is idempotent,
    so the leg's whiteout ladder can call it again from wherever the game woke
    the player."""
    for _ in range(hops):
        item = item or road_item(g)
        m = g.st()["map"]
        if m == "LavenderTown":
            return step_off_warp(g)
        if m in ("SaffronCity_PokemonCenter_1F", "LavenderTown_PokemonCenter_1F"):
            leave_center(g)
        elif m == "SaffronCity":
            take_door(g, SAFFRON_GATE_STAND, "right", "Route8_WestEntrance",
                      item=item)
        elif m == "Route8_WestEntrance":
            walk(g, *GATE_HOUSE_ROUTE8_STAND, tries=700, item=item)
            page_scene(g)
            take_door(g, GATE_HOUSE_ROUTE8_STAND, "right", "Route8", item=item)
        elif m == "Route8":
            route8_to_lavender(g, item)
        else:
            raise Replan(f"m22 cannot reach Lavender from {g.pos()}")
    require(g.st()["map"] == "LavenderTown", f"Lavender never came: {g.pos()}")
    return g.st()


def lavender_to_route12(g, item=None, hops=60):
    """Lavender's south seam onto Route 12: the town's own (11,19) lane, the
    press off it, and the strip's short walk south to the gate house's door
    (`ROUTE12_GATE_STAND`) — the strip itself is dead ground (the inlet fences
    it off from the rest of the map), so this helper stops at the door and the
    crossing is `route12_gate_bypass`'s.  Idempotent."""
    for _ in range(hops):
        item = item or road_item(g)
        st = g.st()
        m = st["map"]
        if m == "Route12":
            return st
        if m == "LavenderTown_PokemonCenter_1F":
            leave_center(g)
        elif m == "LavenderTown":
            walk(g, *LAVENDER_SOUTH_SEAM, tries=400, item=item)
            walk_to_map(g, "down", "Route12", presses=8, item=item)
            step_off_warp(g)
        elif m == "Route12_NorthEntrance_1F":
            # a ladder's wake-up can drop the player in the house: the road
            # out is its own south door
            walk(g, *ROUTE12_GATE_OUT, tries=400, item=item)
            take_door(g, ROUTE12_GATE_OUT, "down", "Route12", item=item)
        else:
            raise Replan(f"m22 cannot reach Route 12 from {g.pos()}")
    require(g.st()["map"] == "Route12", f"Route 12 never came: {g.pos()}")
    return g.st()


def route12_gate_bypass(g, item=None):
    """Route 12's own gate house, crossed the way the map writes it: the strip
    below Lavender is separated from the rest of the road by the inlet (rows
    16..21 are walls and water across every x the strip reaches), and the only
    floor between the halves is `Route12_NorthEntrance_1F`'s two doors —
    (14,15) north, (14,21) south.  Idempotent: a player already south of the
    house (y >= the south landing) walks nothing."""
    for _ in range(8):
        st = g.st()
        if st["map"] == "Route12" and st["y"] >= ROUTE12_GATE_LANDING[1]:
            return st
        if st["map"] == "Route12":
            take_door(g, ROUTE12_GATE_STAND, "down",
                      "Route12_NorthEntrance_1F", item=item)
        elif st["map"] == "Route12_NorthEntrance_1F":
            walk(g, *ROUTE12_GATE_OUT, tries=400, item=item)
            take_door(g, ROUTE12_GATE_OUT, "down", "Route12", item=item)
        else:
            raise Replan(f"m22 cannot cross Route 12's gate from {g.pos()}")
    require(g.st()["map"] == "Route12"
            and g.st()["y"] >= ROUTE12_GATE_LANDING[1],
            f"the gate house never put the player south of it: {g.pos()}")
    return g.st()


def route12_snorlax(g, item=None, mark=None):
    """The sleeping beast and the flute the Tower's errand was for.  A player
    walks down the strip's own corridor to the tile above it — row 69 is
    `(14,69)` alone, the beast's body blocks the only floor south — faces it
    and presses A: the cartridge's question (`Want to use the POKé FLUTE?`)
    goes up, YES plays the tune, and the L30 wild SNORLAX starts.  The port
    flags the beast off the map *before* the fight (`snorlax_answer`), so the
    proof of the open road is the object's absence plus the BFS through its
    tile; the fight itself is the road's own battle loop (`road_battle`).
    Idempotent: a resumed segment finds its own flag and walks nothing."""
    st = g.st()
    if "FLAG_HIDE_ROUTE_12_SNORLAX" in st["flags"] and g.npc_at(*ROUTE12_SNORLAX) is None:
        print("  [road] the beast's own flag is already up — the road is open",
              flush=True)
        return st
    require(g.bag_count("POKE_FLUTE") > 0
            or "FLAG_GOT_POKE_FLUTE" in st["flags"],
            f"the flute is not in the bag: {st['bag'][-5:]}")
    walk(g, *ROUTE12_SNORLAX_STAND, tries=1200, item=item)
    require(g.npc_at(*ROUTE12_SNORLAX) is not None,
            f"the sleeping SNORLAX is not on {ROUTE12_SNORLAX}: {g.pos()}")
    for _ in range(80):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if g.in_battle_chain(st):
            break
        if st.get("mchoice"):
            g.tap("a")                      # YES: play the flute
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if (st["x"], st["y"]) != ROUTE12_SNORLAX_STAND:
            walk(g, *ROUTE12_SNORLAX_STAND, tries=400, item=item)
        g.face("down")
        g.d.press("a")
        g.step(10)
    require(g.in_battle_chain(g.st()),
            f"the flute's own battle never came: {g.pos()}")
    b = g.st().get("battle") or {}
    foe = b.get("foe")
    if isinstance(foe, dict):
        require(foe.get("sp") == "SNORLAX",
                f"the wild battle in front of the flute is not the beast: {foe}")
    road_battle(g, item=item)
    for _ in range(300):
        st = g.st()
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if clear_prompts(g):
            continue
        break
    st = g.st()
    require("FLAG_HIDE_ROUTE_12_SNORLAX" in st["flags"],
            f"the beast's own hide flag is not up: "
            f"{[f for f in st['flags'] if 'SNORLAX' in f]}")
    return st


def route12_strip_out(g, item=None):
    """Route 12's dead strip north to Lavender's own seam (the strip's rows
    0..15 and the town's (11..12,19) are the map's connection) — the only road
    between the beast's half and the town, since the strip is fenced off from
    the rest of Route 12.  Idempotent."""
    for _ in range(6):
        m = g.st()["map"]
        if m == "LavenderTown":
            return step_off_warp(g)
        if m == "LavenderTown_PokemonCenter_1F":
            leave_center(g)
        elif m == "Route12":
            walk(g, 11, 1, tries=500, item=item)
            walk_to_map(g, "up", "LavenderTown", presses=8, item=item)
        else:
            raise Replan(f"m22 cannot reach Lavender from {g.pos()}")
    require(g.st()["map"] == "LavenderTown", f"Lavender never came: {g.pos()}")
    return g.st()


def route12_strip_in(g, item=None):
    """Lavender's seam back down onto Route 12's strip (the town's (11,19)
    lane, the press off it).  Idempotent."""
    for _ in range(6):
        st = g.st()
        if st["map"] == "Route12":
            return step_off_warp(g)
        if st["map"] == "LavenderTown_PokemonCenter_1F":
            leave_center(g)
        elif st["map"] == "LavenderTown":
            walk(g, *LAVENDER_SOUTH_SEAM, tries=400, item=item)
            walk_to_map(g, "down", "Route12", presses=8, item=item)
        else:
            raise Replan(f"m22 cannot reach Route 12 from {g.pos()}")
    require(g.st()["map"] == "Route12", f"Route 12 never came: {g.pos()}")
    return step_off_warp(g)


def lavender_pit_stop(g, potions=8):
    """Lavender's own Center and Mart, in the order a player takes them: the
    heal the road re-arms on, then the shelf the road's bottles come off."""
    heal_at_center(g, (6, 5), "up", "LavenderTown_PokemonCenter_1F",
                   stand=(7, 4), nurse_dir="up")
    lavender_mart(g, super_potions=potions)


def route12_beast_reload(g, item=None, kit=None):
    """The road out of the beast's own half, and the port gap it has to walk
    around (named in the notes, not fixed here): the hand-written
    `snorlax_interact` raises the hide flag but leaves the object on the
    *current* map instance — the cartridge's own `removeobject VAR_LAST_TALKED`
    (`Route12_OnResume` -> `TryRemoveSnorlax`) is what takes the body off the
    field, and the port only re-spawns a map's objects on a map load.  So the
    beast's body still fences row 69 until Route 12 reloads, and the gate house
    (the strip's only crossing) is the player's own way round: the south door
    in, the north door out (one load), and — when `kit` is given — the strip
    climbed back to Lavender for the Center and the Mart the long road wants,
    then down again and through the house to the south half (a second load).
    Neither load spawns the beast, so the road south is open when this
    returns."""
    take_door(g, (ROUTE12_GATE_LANDING[0], ROUTE12_GATE_LANDING[1] + 1), "up",
              "Route12_NorthEntrance_1F", item=item)
    walk(g, 5, 2, tries=500, item=item)
    take_door(g, (5, 2), "up", "Route12", item=item)
    st = g.st()
    require(st["map"] == "Route12" and st["y"] < ROUTE12_GATE_LANDING[1],
            f"the strip's own load never came: {g.pos()}")
    if kit is not None:
        route12_strip_out(g, item)
        kit()
        route12_strip_in(g, item)
    route12_gate_bypass(g, item)
    st = g.st()
    require(g.npc_at(*ROUTE12_SNORLAX) is None,
            f"the beast is still on the map after the reload: {g.pos()}")
    require(reachable(g, (ROUTE12_SNORLAX[0], ROUTE12_SNORLAX[1] + 1),
                      npcs=True),
            f"the road south of the beast is still closed: {g.pos()}")
    return st


def road_to_fuchsia(g, item=None, hops=200, flee=False):
    """Route 12's second half south, Route 13's own west lane, Route 14's
    descent and Route 15's west end: the land road Fuchsia City sits at the end
    of.  Route 15's own halves are fenced apart by its gate house and its row-9
    ledge, so the road crosses *through* the house (16,11) -> (1,6) -> (9,11)
    the way the map writes it.  Every hop is idempotent, so the leg's whiteout
    ladder can call it again from wherever the game woke the player.
    `flee` (M1074) is the road's own attrition posture, and m22 passes it: this
    is the game's longest land walk, and the two ladders before it (m20's Silph
    floors, m21's gym) can leave the purse empty (M1074's take-4 capture: ¥4100
    at m20 -> ¥0 by m22).  A walk that fights Route 12..15's *grass* as well as
    its trainers spends the party where it should spend money — so with
    `flee=True` the wild battles are run from (`road_flee`) while the
    sight-cone trainers still hand over their prize money (`road_battle`), the
    posture m28's own Victory Road measured.  The default stays the plain walk
    every earlier leg's numbers were taken with."""
    for _ in range(hops):
        item = item or road_item(g)
        st = g.st()
        m = st["map"]
        if m == "FuchsiaCity":
            return st
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "Route12":
            walk(g, *ROUTE12_SOUTH_SEAM, tries=1600, item=item, flee=flee,
                 flee_trainer=ROAD_GAUNTLET_OPTS if flee else None)
            walk_to_map(g, "down", "Route13", presses=8, item=item)
        elif m == "Route13":
            walk(g, *ROUTE13_WEST_SEAM, tries=1600, item=item, flee=flee,
                 flee_trainer=ROAD_GAUNTLET_OPTS if flee else None)
            walk_to_map(g, "left", "Route14", presses=8, item=item)
        elif m == "Route14":
            walk(g, *ROUTE14_SOUTH_SEAM, tries=1600, item=item, flee=flee,
                 flee_trainer=ROAD_GAUNTLET_OPTS if flee else None)
            walk_to_map(g, "left", "Route15", presses=8, item=item)
        elif m == "Route15":
            # the road's own two halves: the east part (x >= 16) has the gate
            # house's mouth, the west pocket (x <= 9) has the city's edge — the
            # house is the only floor between them (its row-9 ledge is a
            # one-way hop down), so which half the player stands on decides the
            # step
            if st["x"] >= 16:
                walk(g, *ROUTE15_EAST_STAND, tries=1600, item=item, flee=flee,
                     flee_trainer=ROAD_GAUNTLET_OPTS if flee else None)
                take_door(g, ROUTE15_EAST_STAND, "left",
                          "Route15_WestEntrance_1F", item=item)
            else:
                walk(g, *ROUTE15_WEST_SEAM, tries=900, item=item, flee=flee,
                     flee_trainer=ROAD_GAUNTLET_OPTS if flee else None)
                walk_to_map(g, "left", "FuchsiaCity", presses=8, item=item)
        elif m == "Route15_WestEntrance_1F":
            walk(g, *ROUTE15_EAST_GATE, tries=500, item=item, flee=flee,
                 flee_trainer=ROAD_GAUNTLET_OPTS if flee else None)
            take_door(g, ROUTE15_EAST_GATE, "left", "Route15", item=item)
        else:
            raise Replan(f"m22 cannot reach Fuchsia from {g.pos()}")
    require(g.st()["map"] == "FuchsiaCity", f"Fuchsia never came: {g.pos()}")
    return step_off_warp(g)


def safari_enter(g, item=None, mark=None):
    """Fuchsia's Safari Zone house (`FuchsiaCity`'s (24,5)) and the ¥500: the
    counter row (4,3) lands the cartridge's own ask ("For just ¥500, you can
    play the SAFARI GAME."), YES moves the purse and the house hands over 30
    `SAFARI_BALL`s and the 600-step visit (`try_enter_safari`, the port's
    `safari` state).  The house's inner gate (4,1) is the way in — the warp
    carries the fee too, so a player who never answered the counter still pays
    at the mat."""
    if g.st()["map"] == "FuchsiaCity_PokemonCenter_1F":
        # a resumed segment can boot at the city's Center (the leg's own heal
        # is what re-arms the respawn): the door's walk-out is the first step
        leave_center(g)
    take_door(g, FUCHSIA_SAFARI_DOOR_STAND, "up",
              "FuchsiaCity_SafariZone_Entrance", item=item)
    st = g.st()
    require(st["map"] == "FuchsiaCity_SafariZone_Entrance",
            f"the Safari house's own door never came: {g.pos()}")
    if st["safari"][0]:
        # a resumed segment booted inside the paid visit: the ticket is the
        # archive's own state, not this pass's errand
        take_door(g, SAFARI_INNER_STAND, "up", "SafariZone_Center", item=item)
        return g.st()
    # A player short of the ¥500 sells a few battle items first (M1085: the
    # tour's own dice left 454 here and the whole leg failed on the ticket).
    if st["money"] < 500:
        fuchsia_purse_top_up(g, need=600, item=item)
        # the errand left the player on the street (or at the mart's door):
        # back into the house this call belongs to
        take_door(g, FUCHSIA_SAFARI_DOOR_STAND, "up",
                  "FuchsiaCity_SafariZone_Entrance", item=item)
        st = g.st()
    mark_ticket = st["money"]
    for _ in range(80):
        st = g.st()
        if st["safari"][0]:
            break
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st.get("mchoice"):
            g.tap("a")                      # YES
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if (st["x"], st["y"]) != SAFARI_COUNTER_STAND:
            walk(g, *SAFARI_COUNTER_STAND, tries=300, item=item)
        g.face("up")
        g.d.press("up")                     # onto the trigger row (4,3)
        g.step(12)
    st = g.st()
    require(st["safari"][0],
            f"the ¥500 never left the purse (money {st['money']}): {g.pos()}")
    require(st["money"] <= mark_ticket - 500,
            f"the ticket's own ¥500: money {mark_ticket} -> {st['money']}")
    require(g.bag_count("SAFARI_BALL") >= 30,
            f"the 30 SAFARI BALLs: {st['bag'][-5:]}")
    page_scene(g)
    take_door(g, SAFARI_INNER_STAND, "up", "SafariZone_Center", item=item)
    st = g.st()
    require(st["map"] == "SafariZone_Center",
            f"the zone's own CENTER never came: {g.pos()}")
    return st


def safari_walk(g, item=None, mark=None):
    """The zone's own road from the CENTER area to the Secret House.

    The road is the map's, not the short line it looks like on paper: the
    CENTER area's west mouth (8,17..19) sits in a pocket the area's own lake
    fences off from the entry (the layout — byte-identical to the cartridge's
    `LAYOUT_SAFARI_ZONE_CENTER` — leaves no floor across rows 13..20 at any x
    the entry's own component reaches), so the walk the BFS finds is the long
    way the map writes: east into the EAST area (`Center`'s (43,16)), north
    through the NORTH area (`East`'s (8,10)), west into the WEST area through
    the NORTH area's **western** mouth (`North`'s (10,34)/(11,34), landing at
    `(30,5)/(31,5)`) and then the Secret House's own door (12,7).  That mouth
    is the only one that reaches the house: the WEST area's two halves meet
    only at elevation cliffs (see the m22 header), and `North`'s eastern mouth
    (21,34) lands in the far half.  Each landing is a warp tile and is stepped
    off.  Every hop runs `elev_aware` so the plan sees those cliffs (M1050),
    and `walk`'s BFS prefers the grass-free floor — the grass here is what the
    road does not want, a step of it can open a safari battle (the road's own
    `road_battle` answers those with the menu's RUN row; see its safari
    branch)."""
    st = g.st()
    require(st["map"] == "SafariZone_Center",
            f"the zone's own CENTER: {g.pos()}")
    step_off_warp(g)
    walk(g, *SAFARI_EAST_STAND, tries=900, item=item, elev_aware=True)
    take_door(g, SAFARI_EAST_STAND, "right", "SafariZone_East", item=item,
              elev_aware=True)
    st = g.st()
    require(st["map"] == "SafariZone_East",
            f"the zone's own EAST area never came: {g.pos()}")
    step_off_warp(g)
    walk(g, *SAFARI_NORTH_STAND, tries=1200, item=item, elev_aware=True)
    take_door(g, SAFARI_NORTH_STAND, "left", "SafariZone_North", item=item,
              elev_aware=True)
    st = g.st()
    require(st["map"] == "SafariZone_North",
            f"the zone's own NORTH area never came: {g.pos()}")
    step_off_warp(g)
    walk(g, *SAFARI_WEST_STAND, tries=1200, item=item, elev_aware=True)
    take_door(g, SAFARI_WEST_STAND, "down", "SafariZone_West", item=item,
              elev_aware=True)
    st = g.st()
    require(st["map"] == "SafariZone_West",
            f"the zone's own WEST area never came: {g.pos()}")
    step_off_warp(g)
    walk(g, *SAFARI_HOUSE_DOOR_STAND, tries=1200, item=item, elev_aware=True)
    take_door(g, SAFARI_HOUSE_DOOR_STAND, "up", "SafariZone_SecretHouse",
              item=item, elev_aware=True)
    st = g.st()
    require(st["map"] == "SafariZone_SecretHouse",
            f"the SECRET HOUSE's own door never came: {g.pos()}")
    return step_off_warp(g)


def safari_hm03(g, item=None, mark=None):
    """The Secret House's attendant and HM03: the tile below him (6,6), the A,
    and the corpus's own `giveitem_msg` scene (`FLAG_GOT_HM03`)."""
    st = g.st()
    if g.bag_count("HM03"):
        return st
    step_off_warp(g)
    walk(g, *SAFARI_ATTENDANT_STAND, tries=500, item=item)
    for _ in range(120):
        st = g.st()
        if g.bag_count("HM03"):
            break
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if (st["x"], st["y"]) != SAFARI_ATTENDANT_STAND:
            walk(g, *SAFARI_ATTENDANT_STAND, tries=300, item=item)
        g.face("up")
        g.d.press("a")
        g.step(10)
    require(g.bag_count("HM03") == 1, f"HM03 never came: {g.st()['bag'][-6:]}")
    for _ in range(200):
        st = g.st()
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if clear_prompts(g):
            continue
        break
    return g.st()


def m22_surf_hm(g, ev, resume=None):
    """Route 12's SNORLAX, the land road to Fuchsia and the Safari Zone's HM03.

    It starts where m21 left the player — Saffron's street, five badges, the
    POKé FLUTE in the bag — and its own shape is the story's: the flute's two
    beasts fence the two land roads, Route 12's is the one this leg takes
    (Route 16's road wants the Bicycle and starts in Celadon), and HM03 waits
    behind the Safari Zone's ¥500 ticket.  The four parts are the leg's own
    sub-boundaries: the road to the beast's row (`m22a_route12`), the flute and
    the L30 fight (`m22b_snorlax`), the road south and its city heal
    (`m22c_fuchsia`, which pays for itself out of the road's own prize money),
    and the zone's own four-area walk (`m22d_safari`) — the Secret House's
    attendant and HM03 are the leg's tail, past that edge."""
    item = road_item(g)
    trainers0 = g.st()["trainers"]

    def to_route12():
        saffron_to_lavender(g, item)
        st = g.st()
        require(st["map"] == "LavenderTown",
                f"the Route 8 walk never reached Lavender: {g.pos()}")
        # the town's own kit: m21's tail left the bag without a bottle, and the
        # road ahead (Route 8's trainers, the Silence Bridge, 13/14/15) is the
        # longest land walk so far
        lavender_mart(g, super_potions=4)
        heal_at_center(g, (6, 5), "up", "LavenderTown_PokemonCenter_1F",
                       stand=(7, 4), nurse_dir="up")
        lavender_to_route12(g, item)
        route12_gate_bypass(g, item)
        walk(g, *ROUTE12_SNORLAX_STAND, tries=1200, item=item)
        st = g.st()
        print(f"  [road] the beast's own row: money {st['money']}, bag "
              f"{st['bag'][-4:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
        at_boundary(g, "m22a_route12")

    def the_beast():
        before = g.st()["money"]
        route12_snorlax(g, item, mark)
        # the road's own pit stop, taken after the reload: Lavender's Center is
        # the last heal before Fuchsia (the beast's half fences the town off
        # behind the gate house) and the beast's own prize money is what the
        # long walk's shelf comes off
        route12_beast_reload(g, item, kit=lambda: lavender_pit_stop(g, 8))
        st = g.st()
        print(f"  [road] the SNORLAX woke and fell: money {before} -> "
              f"{st['money']}, trainers {trainers0} -> {st['trainers']}, bag "
              f"{st['bag'][-4:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
        at_boundary(g, "m22b_snorlax")

    def to_fuchsia():
        # M1074: the wild battles of the 12..15 road are run from here — the
        # two ladders before this leg can leave the purse empty, and the road
        # is where that shows (see `road_to_fuchsia`'s own `flee`).
        road_to_fuchsia(g, item, flee=True)
        st = g.st()
        require(st["map"] == "FuchsiaCity",
                f"the road never reached Fuchsia: {g.pos()}")
        heal_at_center(g, (25, 31), "up", "FuchsiaCity_PokemonCenter_1F",
                       stand=(7, 4), nurse_dir="up")
        # the heal lands *inside* the Center and the safari is across the
        # city: the door's own walk-out (the m20/m21 `saffron_center` shape)
        leave_center(g)
        st = g.st()
        print(f"  [road] Fuchsia's own Center: money {st['money']}, bag "
              f"{st['bag'][-4:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
        at_boundary(g, "m22c_fuchsia")

    def the_safari():
        mark_safari = g.st()["money"]
        safari_enter(g, item, mark)
        st = g.st()
        print(f"  [safari] the ticket: money {mark_safari} -> {st['money']}, "
              f"safari {st['safari']}, bag {st['bag'][-4:]}", flush=True)
        safari_walk(g, item, mark)
        st = g.st()
        print(f"  [safari] the Secret House: safari {st['safari']}, bag "
              f"{st['bag'][-4:]}", flush=True)
        at_boundary(g, "m22d_safari")

    parts = [("m22a_route12", to_route12), ("m22b_snorlax", the_beast),
             ("m22c_fuchsia", to_fuchsia), ("m22d_safari", the_safari)]
    # M1074: five, not three — the ladder walks the whole road again on every
    # retry (that is what the parts' own idempotence buys), and take-4's
    # capture spent all three on the same empty-purse road.
    attempts = 5
    for attempt in range(1, attempts + 1):
        try:
            mark = g.whiteouts
            for part in leg_parts(resume, parts, "m22_surf_hm"):
                part()
                if g.whiteouts > mark:
                    raise Whiteout(g.last_whiteout)
            # The leg's own tail (M1050): the Secret House's attendant.  It
            # sits *after* the `m22d_safari` edge, so the edge is a real cut —
            # a segment resuming there has the errand left to run — and the
            # milestone's own state is one save apart from the edge's (the
            # capture's "did the archive move" checks are what says so).
            safari_hm03(g, item, mark)
            st = g.st()
            print(f"  [safari] HM03: bag {st['bag'][-4:]}, "
                  f"safari {st['safari']}, party "
                  f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
                  flush=True)
            break
        except (Whiteout, Replan) as e:
            if attempt == attempts:
                raise
            print(f"  [road] attempt {attempt}/{attempts}: {e} — back onto the "
                  f"road", flush=True)
            # a wake-up lands at the last Center the road used: when the
            # segment booted past a part the wake-up still has to walk it (the
            # M1041 §5.8 rule m20/m21's ladders use).  A part that cannot reach
            # its own ground from where the game woke the player is *skipped* —
            # the parts are idempotent and map-guarded, and the next part
            # re-plans and fails loudly if the road really is broken.
            if resume is not None:
                edge = boundary_index(resume)
                for sid, fn in parts:
                    if boundary_index(sid) > edge:
                        break
                    try:
                        fn()
                    except (Whiteout, Replan) as skip:
                        print(f"  [road] {sid} is already behind the party: "
                              f"{skip}", flush=True)
                        break
    st = g.st()
    require(st["map"] == "SafariZone_SecretHouse",
            f"the Secret House is not where the leg ended: {g.pos()}")
    require("FLAG_GOT_HM03" in st["flags"],
            f"HM03's own flag: {[f for f in st['flags'] if 'HM03' in f]}")
    require(g.bag_count("HM03") == 1, f"HM03 in the bag: {st['bag'][-6:]}")
    require("FLAG_HIDE_ROUTE_12_SNORLAX" in st["flags"],
            "the Route 12 beast is off its road")
    require("woke_up_route12_snorlax" in st["flags"],
            f"the flute's own wake-up marker: "
            f"{[f for f in st['flags'] if 'SNORLAX' in f]}")
    require(st["safari"][0] == 1,
            f"the visit is still open (the ticket's own state): {st['safari']}")
    require(st["safari"][1] < 600,
            f"the zone's own steps were really spent: {st['safari']}")
    require(g.bag_count("SAFARI_BALL") > 0,
            f"the attendant's own 30 balls: {st['bag'][-6:]}")
    require("FLAG_BADGE06_GET" in st["flags"], "the Marsh Badge still stands")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 5,
            f"five badges (KOGA's own is the story's to give): "
            f"{[f for f in st['flags'] if 'BADGE' in f]}")
    # The road's own trainers: the linear run (and any segment whose parts
    # still have the road ahead) must have really fought them.  A segment
    # resuming at `m22c_fuchsia`/`m22d_safari` has only the safari errand left,
    # where no trainer is due — `trainers0` is that segment's own boot state.
    if resume is None or boundary_index(resume) < boundary_index(
            "m22c_fuchsia"):
        require(st["trainers"] > trainers0,
                f"the road's own trainers were really fought ({trainers0} -> "
                f"{st['trainers']})")
    print(f"  [safari] HM03 SURF: money {st['money']}, bag {st['bag'][-5:]}, "
          f"trainers {st['trainers']}, safari {st['safari']}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    ev("m22", st)


# ── m23: the Safari Zone's own way out, Fuchsia's Gym, KOGA ─────────────
#
# m22 left the player in the zone's Secret House with HM03 in the bag and the
# visit's own clock at 306 steps, and the cartridge's way out is the way in:
# the four areas walked backwards (WEST -> NORTH -> EAST -> CENTER through the
# same four mouths m22 entered by) and the CENTER's exit mats into the house.
# The visit's counter is this leg's own clock: the walk back is ~290 of the
# 306, so the ticket *can* run out on the last stretch — if it does, the port's
# step hook now runs the cartridge's own `SafariZone_EventScript_TimesUp`
# (`pret:data/scripts/safari_zone.inc:24-29`: PA chime, "Time's up!", `setvar
# …, 1`, `ExitSafariMode`, `warp` into the house, M1054), and the house's
# OnFrame row 1 (`ExitWarpIn`) says goodbye and walks the player out.
#
# The house's own lane is the cartridge's since M1054: the exit mats land the
# player on the door tile with `VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE`
# at 2, the house's OnFrame row 2 (`ExitEarly`) asks "Are you going to leave
# the SAFARI ZONE early?", and YES runs "Please return any SAFARI BALLS you may
# have left.", `applymovement …_Movement_Exit` (walk_down x2 — straight through
# the counter row, whose ¥500 ask is silent while the scene holds the field)
# and `ExitSafariMode` + `setvar …, 0` (`FuchsiaCity_SafariZone_Entrance/
# scripts.inc:6-52`).  `safari_house_out` pages that scene out and then walks
# the aisle; it never answers the counter's own question, which is exactly what
# a player who just left sees.
#
# Then the city: Fuchsia's Center (25,31) and Mart (11,15) — the gym behind
# the door is six trainers and a leader whose mons run L31..43, so the leg
# heals and restocks first.
#
# The gym itself is the story's famous one: the floor is drawn as a maze of
# **invisible walls** — secondary metatile 642, byte-identical to the
# cartridge's `LAYOUT_FUCHSIA_CITY_GYM` (collision 1 against the floor's 641,
# eight pixels of art between them).  The ROM has no "walls appear" mechanic
# (M1051's spec §1: no tileset animation, no coord events, no script — the
# generic `PlayerNotOnBikeCollide` turn-and-thud is all a bump gets), and the
# port reads the same `map.bin` collision bits, so nothing here is special
# cased: the walk is a plain BFS over that grid, (7,21) -> (7,14) being 51
# steps (U4 R5 U15 L2 D5 L D3 L7 D2 R2 D2 R3 through the maze's own gaps).
# The room's six trainers face down their corridors (KIRK at (11,11) looks
# right along x=13, the only north lane), so the sight cones close every
# detour: the walk goes straight through and fights what the cones start —
# the maze is at least one battle by construction.  KOGA stands at (7,13) on
# his own mat: face north from (7,14), press A, and his four mons (Koffing
# 37 / Muk 39 / Koffing 37 / Weezing 43, two HYPER POTIONs and a FULL HEAL in
# his own bag) are the leg's last coin.  The win writes FLAG_DEFEATED_KOGA,
# the SOUL BADGE (`FLAG_BADGE05_GET` — the fifth badge by number, the sixth
# in the bag: m21 already took BADGE06) and TM06
# (`FLAG_GOT_TM06_FROM_KOGA`, `FuchsiaCity_Gym/scripts.inc:12-29`).
SAFARI_HOUSE_OUT_STAND = (4, 8)      # the Secret House's own door mats (3..5,9)
SAFARI_WEST_NORTH_STAND = (31, 6)    # WEST: the mouth row (30..32,5) -> NORTH
SAFARI_NORTH_EAST_STAND = (47, 32)   # NORTH: the mouth (48,31..33) -> EAST
SAFARI_EAST_CENTER_STAND = (9, 27)   # EAST: the mouth (8,26..28) -> CENTER
SAFARI_CENTER_OUT_STAND = (26, 29)   # CENTER: the exit mats (25..27,30) -> the house
SAFARI_HOUSE_OUT_AISLE = (4, 6)      # the entrance house's own door aisle
FUCHSIA_CENTER_DOOR = (25, 31)       # FuchsiaCity w6 -> its own Center
FUCHSIA_MART_DOOR = (11, 15)         # FuchsiaCity w2 -> its own Mart
FUCHSIA_GYM_DOOR_STAND = (9, 33)     # the gym door (9,32)'s only approach
KOGA_STAND = (7, 14)                 # the tile in front of KOGA
KOGA = (7, 13)                       # the leader's own mat


def safari_house_out(g, item=None):
    """The entrance house's own way out — the cartridge's own exit scene, whose
    boxes the driver answers (M1054; the port runs it from data now).

    The exit mats land the player on the house's door tile (4,1) with the
    visit's own var up, and the house's OnFrame takes over:

      * row 2 (`ExitEarly`, `FuchsiaCity_SafariZone_Entrance/scripts.inc:40-52`)
        when the visit still has steps/balls — "Are you going to leave the
        SAFARI ZONE early?" — answered **YES** (the leg means to leave; NO is
        `…_ReturnToSafariZone`, `:54-61`, which warps the player back onto the
        CENTER's mat), then "Please return any SAFARI BALLS you may have left.";
      * row 1 (`ExitWarpIn`, `:27-37`) when the ticket ran out on the walk back
        — the PA's `TimesUp` line already played in the ZONE, so the house just
        says "Did you catch your fair share? Come again!".

    Either way the scene ends with `applymovement …_Movement_Exit` walking the
    player down through the counter row and `ExitSafariMode` + `setvar …, 0` —
    the ¥500 row is silent under it (`ProcessPlayerFieldInput` does not run
    while the field is locked, the ROM's own rule), so nothing here answers the
    attendant's question: the loop below only pages boxes and waits the scene
    out.  Then the aisle walk to the front door."""
    for _ in range(6):
        st = g.st()
        if st["map"] != "FuchsiaCity_SafariZone_Entrance":
            return st
        # The scene owns the field from the landing on: answer its boxes (the
        # early-leave ask with YES, the cursor to row 0 first — a resumed
        # segment can boot with the cursor anywhere) until the visit is closed
        # and the field is the player's again.
        for _ in range(600):
            st = g.st()
            if st.get("dchoice_live"):
                for _ in range(8):
                    cur = g.st().get("dchoice_cursor", 0)
                    if cur == 0:
                        break
                    g.d.press("up")
                    g.step(6)
                g.d.press("a")          # YES: leave for real
                g.step(10)
                continue
            if st["mode"] == "dialog":
                g.tap("a")
                continue
            if st.get("script") or st.get("locked"):
                g.step(6)               # the scene's own walk / chime beats
                continue
            if st["safari"][0]:
                # The landing frame: the OnFrame row starts within a frame or
                # two (a resumed segment lands straight in it).
                g.step(4)
                continue
            break
        st = g.st()
        if st["safari"][0]:
            raise AssertionError(
                f"the house's exit scene never closed the visit: "
                f"safari {st['safari']} at {g.pos()}, mode {st.get('mode')}"
            )
        walk(g, *SAFARI_HOUSE_OUT_AISLE, tries=400, item=item)
        take_door(g, SAFARI_HOUSE_OUT_AISLE, "down", "FuchsiaCity", item=item)
        return g.st()
    raise AssertionError(f"the house's own aisle never came out: {g.pos()}")


def safari_leave(g, item=None):
    """The zone's own way out — m22's four-area walk backwards: the Secret
    House's mats, WEST -> NORTH -> EAST -> CENTER through the same four mouths
    m22 entered by (every hop `elev_aware`: the WEST area's halves meet only on
    the elevation cliffs), and the CENTER's exit mats into the entrance house,
    the warp that ends the visit.  Idempotent: a player already on Fuchsia's
    street walks nothing, and a wake-up at the city's Center (the leg's own
    heal) leaves the Center and finds the visit already over."""
    for _ in range(20):
        st = g.st()
        m = st["map"]
        if m == "FuchsiaCity":
            return step_off_warp(g)
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "FuchsiaCity_SafariZone_Entrance":
            safari_house_out(g, item)
        elif m == "SafariZone_SecretHouse":
            take_door(g, SAFARI_HOUSE_OUT_STAND, "down", "SafariZone_West",
                      item=item)
        elif m == "SafariZone_West":
            step_off_warp(g)
            walk(g, *SAFARI_WEST_NORTH_STAND, tries=900, item=item,
                 elev_aware=True)
            take_door(g, SAFARI_WEST_NORTH_STAND, "up", "SafariZone_North",
                      item=item, elev_aware=True)
        elif m == "SafariZone_North":
            step_off_warp(g)
            walk(g, *SAFARI_NORTH_EAST_STAND, tries=1200, item=item,
                 elev_aware=True)
            take_door(g, SAFARI_NORTH_EAST_STAND, "right", "SafariZone_East",
                      item=item, elev_aware=True)
        elif m == "SafariZone_East":
            step_off_warp(g)
            walk(g, *SAFARI_EAST_CENTER_STAND, tries=1200, item=item,
                 elev_aware=True)
            take_door(g, SAFARI_EAST_CENTER_STAND, "left", "SafariZone_Center",
                      item=item, elev_aware=True)
        elif m == "SafariZone_Center":
            step_off_warp(g)
            walk(g, *SAFARI_CENTER_OUT_STAND, tries=900, item=item,
                 elev_aware=True)
            take_door(g, SAFARI_CENTER_OUT_STAND, "down",
                      "FuchsiaCity_SafariZone_Entrance", item=item,
                      elev_aware=True)
        else:
            raise Replan(f"m23 cannot leave the Safari Zone from {g.pos()}")
    require(g.st()["map"] == "FuchsiaCity",
            f"the zone's own exit never came: {g.pos()}")
    return step_off_warp(g)


def fuchsia_center(g, item=None):
    """Fuchsia's own Center (door (25,31)): the heal the gym's six fights want
    (`saffron_center`'s shape, one city later).  Only from the city or the
    Center itself, so a resumed segment that boots elsewhere says so."""
    st = g.st()
    if st["map"] in ("FuchsiaCity", "FuchsiaCity_PokemonCenter_1F"):
        heal_at_center(g, FUCHSIA_CENTER_DOOR, "up",
                       "FuchsiaCity_PokemonCenter_1F", stand=(7, 4))
        leave_center(g)
    return g.st()


TOUR_SELL_ORDER = ("X_ATTACK", "GUARD_SPEC", "X_DEFEND", "X_SPEED")
# The tour's own spare change: the story's hidden pickups leave dozens of
# battle items in the bag (M1085's capture carried X_ATTACK x76), and a player
# out of cash sells a few rather than walking away from the Safari's ¥500.


def fuchsia_purse_top_up(g, need=600, item=None):
    """Sell the tour's surplus at Fuchsia's own counter until the purse can pay
    `need` — the Safari's ¥500, in practice (M1085: a capture's dice left 454
    in the purse at the ticket counter and the whole leg failed on it).

    Only fires when the purse is actually short; the sell list is Fuchsia's
    own (the mart every Mart shares)."""
    if g.st()["money"] >= need:
        return False
    sold = []
    for _ in range(10):
        st = g.st()
        m = st["map"]
        if m == "FuchsiaCity_Mart":
            break
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "FuchsiaCity":
            walk(g, FUCHSIA_MART_DOOR[0], FUCHSIA_MART_DOOR[1] + 1,
                 tries=900, item=item)
            g.face("up")
            g.d.press("up")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            # anywhere else in the city's own pocket (the Safari house the
            # ticket errand starts in, most often): the generic way back to
            # the street
            leave_map_by_warp(g, "FuchsiaCity", item=item)
    require(g.st()["map"] == "FuchsiaCity_Mart", f"the mart door: {g.pos()}")
    for _ in range(8):
        if g.st()["money"] >= need:
            break
        name = next((n for n in TOUR_SELL_ORDER if g.bag_count(n)), None)
        if name is None:
            break
        g.nav_to(2, 5, tries=60)
        g.face("up")
        g.d.press("a")
        g.step(8)
        g.wait("shop_open", 600)
        n = max(1, min(g.bag_count(name), 8))
        g.shop_sell(name, n)
        sold.append(f"{name}x{n}")
        for _ in range(8):
            if g.st()["mode"] == "overworld":
                break
            g.step(8)
    st = g.st()
    print(f"  [purse] sold {sold or 'nothing'} -> {st['money']}", flush=True)
    # …and back out the door (the (4,6) mat every Mart shares — the same walk
    # `leave_mart` makes, without Saffron's own street assertion)
    # Back out of the counter first (the shop is still open after a sale: mode
    # "shop", M1085's first attempt at this walked the d-pad into it), the way
    # `saffron_mart` does after its own buys.
    for _ in range(8):
        st = g.st()
        if st["mode"] == "overworld":
            break
        if st["mode"] == "dialog":
            g.interact()
        else:
            g.d.press("b")
            g.step(6)
    require(g.st()["mode"] == "overworld", f"still in the shop: {g.st()['mode']}")
    for _ in range(6):
        st = g.st()
        if st["map"] == "FuchsiaCity":
            return True
        g.nav_to(4, 6, tries=60, item=item)
        g.face("down")
        g.d.press("down")
        g.step(20)
        g.wait("control_ready", 600, must=False)
    if g.st()["map"] != "FuchsiaCity":
        # the generic way out (the mart's own door warp) — the mat press above
        # is only the fast path
        leave_map_by_warp(g, "FuchsiaCity", item=item)
    require(g.st()["map"] == "FuchsiaCity", f"the mart exit: {g.pos()}")
    return True


def fuchsia_mart(g, super_potions=8, revives=1, item=None):
    """Fuchsia's own shelf (door (11,15), the clerk behind the (2,3) counter —
    the layout every Mart shares): ULTRA_BALL, GREAT_BALL, SUPER_POTION,
    REVIVE, FULL_HEAL, MAX_REPEL.  Only what is missing is bought, so a
    ladder's second pass tops the bag up instead of buying a second shelf."""
    for _ in range(10):
        st = g.st()
        m = st["map"]
        if m == "FuchsiaCity_Mart":
            break
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "FuchsiaCity":
            walk(g, FUCHSIA_MART_DOOR[0], FUCHSIA_MART_DOOR[1] + 1,
                 tries=900, item=item)
            g.face("up")
            g.d.press("up")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m23 cannot reach Fuchsia's mart from {g.pos()}")
    require(g.st()["map"] == "FuchsiaCity_Mart", f"the mart door: {g.pos()}")
    if (g.bag_count("SUPER_POTION") >= super_potions
            and g.bag_count("REVIVE") >= revives):
        # a visit with nothing to buy still *leaves* the counter (M1044's rule)
        st = g.st()
    else:
        g.nav_to(2, 5, tries=60)
        g.face("up")
        g.d.press("a")
        g.step(8)
        g.wait("shop_open", 600)
        money = g.st()["money"]
        n = min(max(0, super_potions - g.bag_count("SUPER_POTION")),
                money // item_price("SUPER_POTION"))
        if n:
            g.shop_buy("SUPER_POTION", n)
        n = min(max(0, revives - g.bag_count("REVIVE")),
                g.st()["money"] // item_price("REVIVE"))
        if n:
            g.shop_buy("REVIVE", n)
        for _ in range(8):
            if g.st()["mode"] == "overworld":
                break
            if g.st()["mode"] == "dialog":
                g.interact()
            else:
                g.d.press("b")
                g.step(6)
        require(g.st()["mode"] == "overworld",
                f"still in the shop: {g.st()['mode']}")
    g.nav_to(4, 6, tries=60)
    g.face("down")
    g.d.press("down")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "FuchsiaCity", f"the mart exit: {g.pos()}")
    return g.st()


def fuchsia_gym_enter(g, item=None, mark=None):
    """Fuchsia's street to the gym's own floor: the door at (9,32), whose only
    approach is the tile below it (9,33), and the landing (7,21) — stepped off
    (it is the exit mat row).  Idempotent."""
    for _ in range(12):
        st = g.st()
        m = st["map"]
        if m == "FuchsiaCity_Gym":
            return step_off_warp(g)
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "FuchsiaCity":
            walk(g, *FUCHSIA_GYM_DOOR_STAND, tries=900, item=item)
            g.face("up")
            g.d.press("up")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m23 cannot reach Fuchsia's gym from {g.pos()}")
    require(g.st()["map"] == "FuchsiaCity_Gym",
            f"the gym's own door never came: {g.pos()}")
    return step_off_warp(g)


def fuchsia_gym_maze(g, item=None, mark=None):
    """The gym's own floor, (7,21) to KOGA's doorway (7,14).

    The walls are invisible (metatile 642: collision 1, behavior 0, eight
    pixels from the floor's own art) and the port reads them off the same
    `map.bin` the cartridge ships, so the walk needs no special case — but the
    room's six trainers' sight cones do close every route *around* them (KIRK's
    own looks right along x=13, the only north lane), so the walk goes straight
    through (`avoid=False`) and fights what the cones start: the maze is at
    least one battle by construction.  Idempotent: a player already at the
    doorway walks nothing."""
    for _ in range(20):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        require(st["map"] == "FuchsiaCity_Gym",
                f"the gym's own floor: {g.pos()}")
        if (st["x"], st["y"]) == KOGA_STAND and not st.get("moving"):
            return st
        walk(g, *KOGA_STAND, tries=1200, item=item, avoid=False)
    raise AssertionError(
        f"the maze never reached KOGA's doorway {KOGA_STAND}: {g.pos()}")


def koga_battle(g, item=None, mark=None):
    """The leader's own mat: face north at (7,14) and press A — the
    cartridge's `trainerbattle_single` (KOGA's four mons and the two HYPER
    POTIONs + FULL HEAL in his own bag) and then the victory script's chain
    (`FLAG_DEFEATED_KOGA`, the badge, the TM06 handout).  Returns when the
    badge flag is up and the field is back."""
    for _ in range(60):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if "FLAG_BADGE05_GET" in st["flags"]:
            break
        if g.in_battle_chain(st):
            road_battle(g, item=item, lead_only=True)
            continue
        if clear_prompts(g):
            continue
        require(g.npc_at(*KOGA) is not None,
                f"KOGA is not on his own mat: {g.pos()}")
        walk(g, *KOGA_STAND, tries=600, item=item, avoid=False)
        g.face("up")
        g.d.press("a")
        g.step(10)
    require("FLAG_BADGE05_GET" in g.st()["flags"],
            f"the SOUL BADGE never came: {g.pos()} "
            f"{[f for f in g.st()['flags'] if 'BADGE' in f]}")
    return page_scene(g)


def m23_soul_badge(g, ev, resume=None):
    """Fuchsia Gym: the invisible-wall maze and KOGA — the SOUL BADGE.

    It starts where m22's tail left the player (the Secret House, HM03 in the
    bag, the visit's clock at 306 steps) and its three parts are its own
    sub-boundaries: the zone walked backwards with the ticket closed
    (`m23a_out` — Fuchsia's street, the house behind), the city's Center and
    Mart (`m23b_kit`, which is what the gym's six fights are paid for out of),
    and the gym's maze walked to KOGA's doorway (`m23c_maze`).  The leader
    himself is the leg's tail, past that edge: his fight and the cartridge's
    own victory chain leave the player on his mat with the badge and TM06.
    """
    item = road_item(g)
    trainers0 = g.st()["trainers"]

    def the_out():
        safari_leave(g, item)
        st = g.st()
        require(st["map"] == "FuchsiaCity",
                f"the zone's own exit never came: {g.pos()}")
        require(st["safari"][0] == 0,
                f"the visit is over at the house: {st['safari']}")
        print(f"  [gym] out of the zone: safari {st['safari']}, money "
              f"{st['money']}, bag {st['bag'][-4:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
        at_boundary(g, "m23a_out")

    def the_kit():
        fuchsia_center(g, item)
        fuchsia_mart(g, super_potions=8, revives=1, item=item)
        st = g.st()
        require(st["map"] == "FuchsiaCity", f"off the city's street: {g.pos()}")
        print(f"  [gym] the city's own kit: money {st['money']}, bag "
              f"{st['bag'][-5:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
        at_boundary(g, "m23b_kit")

    def the_maze():
        fuchsia_gym_enter(g, item, mark)
        fuchsia_gym_maze(g, item, mark)
        st = g.st()
        require(st["map"] == "FuchsiaCity_Gym"
                and (st["x"], st["y"]) == KOGA_STAND,
                f"KOGA's own doorway never came: {g.pos()}")
        print(f"  [gym] the invisible walls walked: trainers {trainers0} -> "
              f"{st['trainers']}, bag {st['bag'][-4:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
        at_boundary(g, "m23c_maze")

    parts = [("m23a_out", the_out), ("m23b_kit", the_kit),
             ("m23c_maze", the_maze)]
    # M1060's corrected rules (ENCORE/DISABLE off `gLastMoves`, INTIMIDATE on
    # every entry, volatiles cleared on switches) turned the gym leaders
    # into real fights: the segment's own dice lost KOGA four times running
    # (`/tmp/m1061/parallel2.log`), and the ladder is what the linear run
    # leans on too (m20's is 6).  Eight gives the same fight the runs a
    # capture gets.
    attempts = 8
    for attempt in range(1, attempts + 1):
        try:
            mark = g.whiteouts
            for part in leg_parts(resume, parts, "m23_soul_badge"):
                part()
                if g.whiteouts > mark:
                    raise Whiteout(g.last_whiteout)
            koga_battle(g, item, mark)
            break
        except (Whiteout, Replan) as e:
            if attempt == attempts:
                raise
            print(f"  [gym] attempt {attempt}/{attempts}: {e} — back onto the "
                  f"road", flush=True)
            # a wake-up lands at the city's Center (the leg's own heal): when
            # the segment booted past a part the wake-up still has to walk it
            # (the M1041 §5.8 rule m21/m22's ladders use)
            if resume is not None:
                edge = boundary_index(resume)
                for sid, fn in parts:
                    if boundary_index(sid) > edge:
                        break
                    try:
                        fn()
                    except (Whiteout, Replan) as skip:
                        print(f"  [gym] {sid} is already behind the party: "
                              f"{skip}", flush=True)
                        break
    st = g.st()
    require(st["map"] == "FuchsiaCity_Gym", f"the gym's own floor: {g.pos()}")
    require("FLAG_DEFEATED_KOGA" in st["flags"],
            f"KOGA's own defeat flag: "
            f"{[f for f in st['flags'] if 'KOGA' in f]}")
    require("FLAG_BADGE05_GET" in st["flags"], "FLAG_BADGE05_GET (Soul Badge)")
    require("FLAG_GOT_TM06_FROM_KOGA" in st["flags"],
            f"the TM06 hand-over's own flag: "
            f"{[f for f in st['flags'] if 'TM0' in f]}")
    require(g.bag_count("TM06") == 1, f"TM06 in the bag: {st['bag']}")
    beaten = g.cmd(cmd="get_flags")["defeated_trainers"]
    require("LEADER_KOGA" in beaten,
            f"KOGA is not among the beaten trainers: {beaten}")
    require("FLAG_HIDE_FAME_CHECKER_KOGA_JOURNAL" not in st["flags"],
            "KOGA's victory script clears the Fame Checker journal's hide flag")
    require(st["safari"][0] == 0,
            f"the visit was closed on the way out: {st['safari']}")
    require(st["trainers"] > trainers0,
            f"the gym's own trainers were really fought ({trainers0} -> "
            f"{st['trainers']})")
    require("FLAG_BADGE06_GET" in st["flags"], "the Marsh Badge still stands")
    # Five were already in the bag (BADGE01..04 and m21's BADGE06); SOUL is
    # the fifth *number*, the sixth badge.
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 6,
            f"six badges: {[f for f in st['flags'] if 'BADGE' in f]}")
    print(f"  [gym] the SOUL BADGE: money {st['money']}, bag {st['bag'][-5:]}, "
          f"trainers {st['trainers']}, safari {st['safari']}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    ev("m23", st)


# ── m24: Route 19/20's sea, the Seafoam crossing, Cinnabar's mansion ─────
#
# m23 left the player on KOGA's mat with six badges in the bag and HM03 in it,
# and this leg is the story's first **outdoor** SURF: the badge gate
# (`CursorCB_FieldMove`'s `FLAG_BADGE05_GET`, src/party_menu.c:3924-3928) is
# open, the sea is the road, and the road is Fuchsia -> Route 19 -> Route 20 ->
# Cinnabar Island.
#
# The party cannot surf — CHARIZARD, ODDISH, RATICATE and PIDGEY learn no SURF
# between them (`assets/tmhm_learnsets.json`'s HM03 = machine 53) and the bag
# has no rod — so the leg's first errand is a player's own: Fuchsia's House2
# (door (38,31)) hands over the GOOD ROD (`FuchsiaCity_House2/scripts.inc:
# 3-26`, `FLAG_GOT_GOOD_ROD`), and the rod needs open water to cast into.  The
# city's own pond is *walled* ((9..15,19..21) is ringed by blocks at x=8/16 and
# rows 18/22, so no tile on foot faces it); Route 19's beach is the shore that
# works: rows 9..13 of the strip are sand with the sea at x=7..8 and x=16 and
# the whole of row 14 (`Route19`'s own map.bin), and the GOOD ROD's slots there
# are HORSEA (60%) / MAGIKARP (20%) / KRABBY (20%)
# (`assets/encounters.json`'s Route19 fishing table).  HORSEA and KRABBY learn
# HM03; MAGIKARP learns nothing at all, so a cast that hooks one is fought off
# and the rod goes back in — the leg's own coin, played out by `surf_fish`.
#
# The sea itself is the map's, not a straight line: **Route 20 is cut in two by
# the Seafoam Islands** (the ROM's own rock walls — the four `0x12B`-style
# ocean metatiles ringed with `0x110/0x118` sea rocks that carry collision
# bits), and the west sea (the one Cinnabar's channel belongs to) never touches
# the east sea (the one Route 19 lands in).  The only crossing is the cave:
# Route 20's east sea reaches the island's north shore at (77,8) on foot, the
# island's land leads west to the **west** cave mouth at (60,8), and Seafoam
# Islands 1F's two Route 20 doors sit in two different components of 1F
# (`(6,21)` with the B1F stairs, `(32,21)` alone with (28,19)) — so the
# crossing is 1F -> B1F -> B2F -> B3F -> B2F -> B1F -> 1F, out of the *east*
# mouth at (72,14) onto Route 20's west sea.  The boulders on the way are not
# in the path (the B3F channel is crossed by surfing the calm layout's own row
# 13 — this save's `seafoam_b3f_current_stopped`/`seafoam_b4f_current_stopped`
# are already up, which is what swaps those two floors to the calm blocks);
# nothing on the crossing needs STRENGTH.
#
# Cinnabar's east channel (23, 8..17) is the landing, the island's Center
# (14,11) and Mart (19,11) are the kit, and the Pokémon Mansion is the leg's
# last errand: its four floors are a **metatile puzzle** — each floor's statue
# is a bg sign whose script (`PokemonMansion_EventScript_SecretSwitch`,
# data/scripts/pokemon_mansion.inc:1-21) toggles
# `FLAG_POKEMON_MANSION_SWITCH_STATE` and rewrites a fixed set of blocks
# (`setmetatile`, the fourth argument = the collision bit), and every floor's
# `OnLoad` re-applies its own set while the flag is up
# (`…_OnLoad`: `call_if_set FLAG_…SWITCH_STATE, …_PressSwitch_<floor>`).  The
# walk is therefore state-dependent, and the route the save needs is: 1F ->
# 2F -> 3F, press the **3F** statue (12,5) from (12,6) [flag up], down the
# (18,18) stair to 1F (19,22), the (25,27) stair to B1F, press the (24,29)
# statue [flag down], press the (27,5) statue [flag up] — the (12,8..12)
# corridor only opens with the flag up, and that is the way to the Secret Key's
# room — then stand at (5,6) and take the ball at (5,7)
# (`FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY`, the bag's own SECRET_KEY).
# Blaine's gym is the next leg's, not this one's.
FUCHSIA_HOUSE2_DOOR_STAND = (38, 32)     # FuchsiaCity w7 (38,31) -> House2
FUCHSIA_HOUSE2_GURU_STAND = (6, 6)       # the Fishing Guru's brother at (6,5)
FUCHSIA_MART_DOOR_STAND = (11, 16)       # the mart door (11,15)
ROUTE19_BEACH = (15, 13)                 # the beach's own last row of sand
ROUTE19_SURF = (15, 14)                  # the sea in front of it (enc 2)
ROUTE19_SEAM = (0, 48)                   # the water Route 20's seam sits on
ROUTE20_LANDING = (119, 10)              # Route 19's own landing on Route 20
ROUTE20_SHORE = (77, 8)                  # the Seafoam island's north shore
ROUTE20_SEAFOAM_APPROACH = (60, 9)       # the west cave mouth's own tile
SEAFOAM_1F_LANDING = (6, 21)             # 1F under (60,8)
SEAFOAM_1F_STAIR_APPROACH = (9, 6)       # 1F's own (10,6) B1F stair
SEAFOAM_B1F_LANDING = (10, 6)
SEAFOAM_B1F_STAIR_APPROACH = (8, 3)      # B1F's own (7,3) B2F stair
SEAFOAM_B2F_LANDING = (7, 4)
SEAFOAM_B2F_STAIR_APPROACH = (23, 8)     # B2F's own (24,8) hole down to B3F
SEAFOAM_B3F_LANDING = (23, 9)
SEAFOAM_B3F_WATER = (25, 13)             # the channel above its own outlet
SEAFOAM_B3F_OUTLET = (25, 14)            # the water the channel drops into
SEAFOAM_B3F_BANK = (25, 15)              # the east bank's own step (elev 3)
SEAFOAM_B3F_EAST = (30, 16)              # the channel's east bank, the stair
SEAFOAM_B2F_BACK = (31, 17)              # B3F's stair lands here
SEAFOAM_B2F_UP_APPROACH = (31, 14)       # B2F's own (32,14) B1F stair
SEAFOAM_B1F_BACK = (32, 14)
SEAFOAM_B1F_UP_APPROACH = (29, 19)       # B1F's own (28,19) 1F stair
SEAFOAM_1F_BACK = (28, 19)
SEAFOAM_1F_EAST_MAT = (32, 21)           # 1F's own Route 20 mouth: a
# …**south-pointing arrow mat** (`MB_SOUTH_ARROW_WARP`, the port's
# `arrow_warp_direction` = Down): the ride answers the pad held its own way, so
# the exit stands *on* the mat and holds "down" — the approach-tile form this
# leg used before (walk to (31,21) and press "right") only walked the player
# onto the mat and on across it (M1083, `seafoam_east_mouth`).
SEAFOAM_1F_EAST_APPROACH = (31, 21)      # the mat's west neighbour (kept for
# the entry direction that lands here from B1F's own climb)
ROUTE20_PENINSULA = (72, 15)             # Route 20 under the east mouth
ROUTE20_PENINSULA_SURF = (68, 15)        # the peninsula's own west bank
CINNABAR_CHANNEL = (23, 12)              # Cinnabar's east channel (water)
CINNABAR_SHORE = (22, 12)                # the island's own shore
CINNABAR_CENTER_DOOR = (14, 11)
CINNABAR_MART_DOOR = (19, 11)
MANSION_DOOR_STAND = (8, 4)              # CinnabarIsland w0 (8,3) -> 1F
MANSION_1F_LANDING = (7, 33)             # 1F under Cinnabar's door
MANSION_1F_UP_APPROACH = (9, 13)         # 1F's own (10,13) 2F stair
MANSION_2F_LANDING = (6, 14)
MANSION_2F_UP_APPROACH = (8, 3)          # 2F's own (9,3) 3F stair
MANSION_2F_STATUE = (2, 16)              # 2F's own statue sign (bg (2,16))
MANSION_2F_STATUE_STAND = (2, 17)        # ...faced from its south tile
MANSION_3F_LANDING = (8, 3)
MANSION_3F_STATUE = (12, 5)
MANSION_3F_STATUE_STAND = (12, 6)
MANSION_3F_DOWN_APPROACH = (18, 17)      # 3F's own (18,18) 1F stair
MANSION_1F_FROM_3F = (19, 22)
MANSION_1F_B1F_APPROACH = (26, 27)       # 1F's own (25,27) B1F stair
MANSION_B1F_LANDING = (34, 29)
MANSION_B1F_STATUE_A = (24, 29)
MANSION_B1F_STATUE_A_STAND = (24, 30)
MANSION_B1F_STATUE_B = (27, 5)
MANSION_B1F_STATUE_B_STAND = (27, 6)
MANSION_SECRET_KEY = (5, 7)              # the item ball
MANSION_SECRET_KEY_STAND = (5, 6)        # ... faced from the north
SURF_ROUTE19_SPECIES = ("HORSEA", "KRABBY", "TENTACOOL", "STARYU", "SHELLDER")


def leave_fuchsia_gym(g, item=None):
    """m23 leaves the player on the gym's own floor (KOGA's mat).  The room's
    exit row ((7,21), a standing warp) hands them back to Fuchsia's street —
    `leave_vermilion_gym`'s shape, one city later."""
    for _ in range(8):
        m = g.st()["map"]
        if m == "FuchsiaCity":
            return step_off_warp(g)
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "FuchsiaCity_Gym":
            step_off_warp(g)
            g.nav_to(7, 20, tries=300, item=item)
            g.face("down")
            g.d.press("down")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m24 cannot leave Fuchsia's gym from {g.pos()}")
    require(g.st()["map"] == "FuchsiaCity",
            f"still on the gym's own floor: {g.pos()}")
    return step_off_warp(g)


def fuchsia_house2(g, item=None, mark=None):
    """Fuchsia's House2 (door (38,31)) and the GOOD ROD: the guru's brother
    asks "Do you like to fish?" (`MSGBOX_YESNO`, `FuchsiaCity_House2/
    scripts.inc:3-13`) and YES runs his `giveitem_msg` hand-over.  Idempotent:
    a player who already has the rod walks in and straight back out."""
    for _ in range(10):
        st = g.st()
        m = st["map"]
        if m == "FuchsiaCity_House2":
            break
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "FuchsiaCity":
            walk(g, *FUCHSIA_HOUSE2_DOOR_STAND, tries=900, item=item, elev_aware=True)
            take_door(g, FUCHSIA_HOUSE2_DOOR_STAND, "up",
                      "FuchsiaCity_House2", item=item, elev_aware=True)
        else:
            raise Replan(f"m24 cannot reach Fuchsia's House2 from {g.pos()}")
    require(g.st()["map"] == "FuchsiaCity_House2", f"the house: {g.pos()}")
    if g.bag_count("GOOD_ROD"):
        return leave_house2(g)
    step_off_warp(g)
    for _ in range(120):
        st = g.st()
        if g.bag_count("GOOD_ROD") and ("FLAG_GOT_GOOD_ROD" in st["flags"]
                                        or "rod_good" in st["flags"]):
            # the hand-over's own order: `giveitem_msg` lands the rod first
            # and `setflag FLAG_GOT_GOOD_ROD` comes a few boxes later, so the
            # item alone is not the scene's end
            break
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st.get("dchoice_live"):
            for _ in range(8):
                if g.st().get("dchoice_cursor", 0) == 0:
                    break
                g.d.press("up")
                g.step(6)
            g.d.press("a")                  # YES: "Like your style!"
            g.step(10)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if (st["x"], st["y"]) != FUCHSIA_HOUSE2_GURU_STAND:
            walk(g, *FUCHSIA_HOUSE2_GURU_STAND, tries=300, item=item, elev_aware=True)
            continue
        g.face("up")
        g.d.press("a")
        g.step(10)
    require(g.bag_count("GOOD_ROD") == 1,
            f"the GOOD ROD never came: {g.st()['bag'][-6:]}")
    st = g.st()
    require("FLAG_GOT_GOOD_ROD" in st["flags"] or "rod_good" in st["flags"],
            f"the rod's own flag: {[f for f in st['flags'] if 'rod' in f.lower()]}")
    page_scene(g)
    return leave_house2(g)


def leave_house2(g):
    """House2's own way out: the door mat at (3,8) and the press south onto
    it from (3,7) (the warp tile itself is not a walkable grid tile)."""
    g.nav_to(3, 7, tries=120)
    g.face("down")
    g.d.press("down")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "FuchsiaCity", f"the house's door: {g.pos()}")
    return step_off_warp(g)


def fuchsia_surf_kit(g, super_potions=4, great_balls=4, max_repels=2,
                     full_heals=1, item=None):
    """Fuchsia's Mart with this leg's own shopping list: the crossing's bottles
    (the sea's eleven swimmers and Route 19/20's Tentacool are the attrition —
    the only heal on the far side is Cinnabar's Center, past the cave), the
    balls the surfer's catch is thrown with, and the two MAX REPELs the cave
    wants (Seafoam's floors are one long L20..35 encounter table; a spray is
    what a player crosses them on).  The purse the road arrives on (¥4316)
    cannot pay for all of it, so the visit *sells* first: the leader TMs this
    party will never teach are the same vendor trash m21's kit parts with
    (`GYM_SELL_ORDER`'s rule; the counter pays half, `ShopMenu::sellable`).
    Only what is missing is bought, so a ladder's second pass tops the bag up
    instead of buying a second shelf."""
    for _ in range(10):
        st = g.st()
        m = st["map"]
        if m == "FuchsiaCity_Mart":
            break
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "FuchsiaCity":
            walk(g, *FUCHSIA_MART_DOOR_STAND, tries=900, item=item, elev_aware=True)
            g.face("up")
            g.d.press("up")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m24 cannot reach Fuchsia's mart from {g.pos()}")
    require(g.st()["map"] == "FuchsiaCity_Mart", f"the mart door: {g.pos()}")
    if (g.bag_count("SUPER_POTION") >= super_potions
            and g.bag_count("GREAT_BALL") >= great_balls):
        return leave_mart24(g)
    g.nav_to(2, 5, tries=60)
    g.face("up")
    g.d.press("a")
    g.step(8)
    g.wait("shop_open", 600)
    for name in ("TM04", "TM06", "TM19", "TM34", "TM28", "TM03", "NUGGET"):
        if (g.bag_count("SUPER_POTION") >= super_potions
                and g.bag_count("GREAT_BALL") >= great_balls):
            break
        if g.bag_count(name) == 0:
            continue
        paid = g.shop_sell(name)
        print(f"  [mansion] the counter paid ¥{paid} for {name}: money "
              f"{g.st()['money']}", flush=True)
    n = min(max(0, super_potions - g.bag_count("SUPER_POTION")),
            g.st()["money"] // item_price("SUPER_POTION"))
    if n:
        g.shop_buy("SUPER_POTION", n)
    n = min(max(0, great_balls - g.bag_count("GREAT_BALL")),
            g.st()["money"] // item_price("GREAT_BALL"))
    if n:
        g.shop_buy("GREAT_BALL", n)
    n = min(max(0, max_repels - g.bag_count("MAX_REPEL")),
            g.st()["money"] // item_price("MAX_REPEL"))
    if n:
        g.shop_buy("MAX_REPEL", n)
    n = min(max(0, full_heals - g.bag_count("FULL_HEAL")),
            g.st()["money"] // item_price("FULL_HEAL"))
    if n:
        g.shop_buy("FULL_HEAL", n)
    for _ in range(8):
        if g.st()["mode"] == "overworld":
            break
        if g.st()["mode"] == "dialog":
            g.interact()
        else:
            g.d.press("b")
            g.step(6)
    require(g.st()["mode"] == "overworld", f"still in the shop: {g.st()['mode']}")
    print(f"  [mansion] the city's own kit: money {g.st()['money']}, bag "
          f"{g.st()['bag'][-5:]}", flush=True)
    return leave_mart24(g)


def leave_mart24(g):
    """Fuchsia's Mart counter and door (the (4,6) mat, the same aisle every
    Mart shares)."""
    g.nav_to(4, 6, tries=60)
    g.face("down")
    g.d.press("down")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "FuchsiaCity", f"the mart exit: {g.pos()}")
    return g.st()


def route19_beach(g, item=None):
    """Fuchsia's south gate row ((19..28,36..39)) onto Route 19 and the walk
    down its land strip to the beach: the strip's own ledges (rows 3/5/7) are
    one-way hops *south*, so the way down is the x=15..16 column the whole
    way.  Idempotent: a player already on the sand walks nothing."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "Route19" and (st["x"], st["y"]) == ROUTE19_BEACH:
            return st
        if m == "Route19":
            step_off_warp(g)
            walk(g, *ROUTE19_BEACH, tries=900, item=item, elev_aware=True)
            continue
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "FuchsiaCity":
            walk(g, 24, 38, tries=900, item=item, elev_aware=True)
            walk_to_map(g, "down", "Route19", presses=8, item=item)
        else:
            raise Replan(f"m24 cannot reach Route 19 from {g.pos()}")
    require(g.st()["map"] == "Route19"
            and (g.st()["x"], g.st()["y"]) == ROUTE19_BEACH,
            f"Route 19's own beach never came: {g.pos()}")
    return g.st()


def cast_rod(g, rod="GOOD_ROD", tries=240):
    """START -> BAG -> the rod's own pocket -> its row -> USE: the ROM's rod
    action (`FieldUseFunc_Rod` -> `StartFishing`, src/item.c; the key-items
    page walk `field_use_item` uses, minus the falling count — a rod is never
    spent).  Returns the `fishing` detail the moment the task is up."""
    require(not g.in_battle_chain(), "a cast during a battle?")
    pocket = pocket_of(rod)
    for _ in range(tries):
        st = g.st()
        if st.get("fishing") is not None:
            return st["fishing"]
        menu = st.get("menu") or {}
        state = menu.get("state")
        if state is None:
            if st["mode"] == "overworld":
                g.tap("start")
                g.step(8)
                continue
            if st["mode"] == "dialog":
                g.interact()
                continue
            raise AssertionError(f"the start menu never opened: {st['mode']}")
        if state == "root":
            for _ in range(2):              # POKéDEX, POKéMON, BAG
                g.d.press("down")
                g.step(4)
            g.tap("a")
            g.step(6)
            continue
        if state == "bag":
            if menu.get("pocket", 0) != pocket:
                g.d.press("right")
                g.step(6)
                continue
            rows = [row.rpartition("x")[0] for row in st["bag"]
                    if pocket_of(row.rpartition("x")[0]) == pocket]
            require(rod in rows, f"{rod} is not in the bag page: {rows}")
            row = rows.index(rod)
            for _ in range(8):              # pin the cursor to the top row
                g.d.press("up")
                g.step(2)
            for _ in range(row):
                g.d.press("down")
                g.step(2)
            g.tap("a")                      # the pocket's context menu
            g.step(6)
            g.tap("a")                      # its first row: USE
            g.step(8)
            continue
        g.d.press("b")                      # any other page: back out
        g.step(6)
    raise AssertionError("the rod was never used from the bag")


def reel_in(g, mark=None, tries=6):
    """One cast, played out to its end: wait the round's dots, take the bite's
    own line ("Oh! A bite!" is a beat, not a box), and hand back whether a
    wild battle is up.  The port's fishing states are the driver's clock
    (`get_state`'s `fishing` detail), so nothing here guesses frame counts.

    Returns True when the cast hooked a battle (`fishing_wild_encounter`), and
    False when the round came up "Not even a nibble" and the window closed."""
    for _ in range(400):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if g.in_battle_chain(st):
            return True
        f = st.get("fishing")
        if f is None:
            return False
        if f.get("line"):
            g.tap("a")                      # the on-hook line's own press
            g.step(20)
            continue
        if f.get("window"):
            g.step(20)                      # the dot round's own beats
            continue
        g.step(4)
    raise AssertionError(f"the cast never resolved: {g.st().get('fishing')}")


def surf_fish(g, item=None, mark=None, tries=12):
    """The shore, the rod and the surfer: cast, and either catch what the
    GOOD ROD's Route 19 slots hook (HORSEA/KRABBY) or fight off what it
    cannot use (MAGIKARP — no HM03 in its learnset, `assets/tmhm_learnsets
    .json`) and cast again.  Returns the party slot the new surfer sits in.
    Idempotent: a ladder's second pass that already owns a surfer fishes
    nothing (the catch and the HM03 lesson survive a whiteout)."""
    have = next((i for i, m in enumerate(g.st()["party"]) if "SURF" in m["moves"]),
                None)
    if have is not None:
        return have
    slot0 = len(g.st()["party"])
    for attempt in range(1, tries + 1):
        st = g.st()
        require(st["map"] == "Route19", f"the beach: {g.pos()}")
        if (st["x"], st["y"]) != ROUTE19_BEACH:
            walk(g, *ROUTE19_BEACH, tries=600, item=item, elev_aware=True)
        g.face("down")                      # the water at (15,14) is in front
        cast_rod(g, "GOOD_ROD")
        hooked = reel_in(g, mark)
        if not hooked:
            print(f"  [mansion] cast {attempt}: not even a nibble", flush=True)
            continue
        b = g.st().get("battle") or {}
        foe = b.get("foe")
        species = foe.get("sp") if isinstance(foe, dict) else foe
        if species is None:
            # the cast hands over through the wild intro (`mode` reads
            # "encounter" for its own frames): the battle detail lands with the
            # battle itself
            g.wait("battle", 900, must=False)
            b = g.battle_state()
            foe = b.get("foe")
            species = foe.get("sp") if isinstance(foe, dict) else foe
        print(f"  [mansion] cast {attempt}: {species} Lv{b.get('foe_lv')} on "
              f"the hook", flush=True)
        if species in SURF_ROUTE19_SPECIES and len(g.st()["party"]) < 6:
            # the first throw goes at the foe as it stands: a lead three times
            # the catch's level KOs it with any weakening round (KRABBY/HORSEA
            # come in at L5..15 against a L54 CHARIZARD), so the balls are
            # thrown at full HP — both species' catch rate is the ROM's 225, so
            # a GREAT_BALL is better than even money a throw.  The bag's own
            # POKé BALLs are the fallback when the better ball ran out.
            ball = "GREAT_BALL" if g.bag_count("GREAT_BALL") else "POKE_BALL"
            if g.bag_count(ball) == 0:
                if g.in_battle_chain():
                    road_battle(g, item=item)
                raise Replan("no balls left for the beach's own catch")
            result = g.catch_mon(ball=ball, balls=6, weaken=False)
            if result == "caught" and len(g.st()["party"]) > slot0:
                for i, m in enumerate(g.st()["party"]):
                    if m["sp"] == species and i >= slot0:
                        return i
            if g.in_battle_chain():
                road_battle(g, item=item)
            if result == "broke":
                raise Replan("the GREAT BALLs ran out on the beach")
            if len(g.st()["party"]) > slot0:
                return len(g.st()["party"]) - 1
        else:
            # the beast the rod cannot make a surfer of: fight it off
            road_battle(g, item=item)
    raise AssertionError("the GOOD ROD never hooked a surfer")


def teach_surf(g, slot, item=None):
    """HM03 -> the caught surfer (`teach_machine`'s own bag walk: START ->
    BAG -> TM/HM pocket -> HM03 -> USE -> the member).  The lesson is the
    move landing in that member's set, which is the assertion."""
    if any(m == "SURF" for m in g.st()["party"][slot]["moves"]):
        return g.st()
    moves = g.teach_machine("HM03", slot=slot, forget=0)
    require("SURF" in moves, f"HM03 never taught SURF: {moves}")
    require(g.bag_count("HM03") == 1,
            f"an HM is not consumed: {g.st()['bag'][-6:]}")
    return g.st()


def surf_water(g, item=None, slot=None, mark=None, facing=None):
    """HM03 from the party page, facing the sea: the ROM's own outdoor surf
    (`SetUpFieldMove_Surf` -> `FieldCallback_Surf` -> `FldEff_UseSurf`,
    src/party_menu.c:4061-4076 / src/field_effect.c:2982-3068) — the toss, the
    show-mon beat, the jump onto the water tile in front and the blob, which
    is what leaves the player *standing on the water* (the port's `surfing`,
    `player_riding` and `surf_blob`).  The row the page needs is the surf
    mon's own (`pick_field_move` walks the party page to `slot`); the port
    also lets a party that merely *knows* SURF walk onto water without the
    scene (M370's model), so this call is the faithful half of the pair — the
    legs that follow only need the water."""
    st = g.st()
    if st.get("surfing"):
        return st
    if slot is None:
        slot = next((i for i, m in enumerate(st["party"])
                     if "SURF" in m["moves"]), None)
    require(slot is not None, f"nobody in the party knows SURF: {st['party']}")
    if facing is not None:
        # the row's own gate is the tile *in front* (`IsPlayerFacingSurfable
        # FishableWater`), so the player has to be looking at the sea: the
        # walk that brought them here left whatever facing its last step had
        g.face(facing)
        st = g.st()
    before = (st["x"], st["y"])
    pick_field_move(g, "SURF", slot=slot)
    for _ in range(400):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if st["mode"] == "menu":
            g.d.press("b")
            g.step(6)
            continue
        if (st["x"], st["y"]) != before:
            break
        g.step(4)
    st = g.st()
    require((st["x"], st["y"]) != before,
            f"the surf scene never moved the player: {g.pos()}")
    # The ride is the *tile*: the debug state's own `riding` is the bike's,
    # and the surf flags (`surfing`/`player_riding`) are not exported, so the
    # proof is the landing tile the snapshot calls water.
    grid = g.grid()
    ch = grid["grid"][st["y"]][st["x"]]
    require(ch == "~",
            f"the surf's own landing is not water: {g.pos()} {ch!r}")
    print(f"  [mansion] SURF (HM03): {before} -> {g.pos()}, on the water "
          f"({ch!r}), party {[(m['sp'], m['lv']) for m in st['party']]}",
          flush=True)
    return st


def step_off_door(g):
    """`step_off_warp` only when the player really stands on a door/warp tile.
    A surfer's own tile reads `~` in the walkability grid, and `step_off_warp`
    would take that for "standing in a wall" and press them off the water (it
    did: m24's Cinnabar crossing looped, each pass surfing out and being pushed
    straight back onto the peninsula)."""
    st = g.st()
    grid = g.grid()
    ch = grid["grid"][st["y"]][st["x"]]
    if ch == "w" or st.get("warp"):
        return step_off_warp(g)
    return st


def route19_sea(g, item=None, mark=None):
    """Route 19's own water south and west: the beach's sea at row 14 down the
    route's whole length to the seam with Route 20 (`Route19`'s left edge at
    rows 43..57, the only rows where Route 20's (119, y) is water too), then
    the press west.  Idempotent."""
    for _ in range(20):
        st = g.st()
        m = st["map"]
        if m == "Route20":
            # the landing is the seam's own water (119, y): nothing to step off
            return g.st()
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "FuchsiaCity":
            route19_beach(g, item)
        elif m == "Route19":
            walk(g, *ROUTE19_SEAM, tries=1600, item=item, water=True, elev_aware=True)
            walk_to_map(g, "left", "Route20", presses=8, item=item)
        else:
            raise Replan(f"m24 cannot reach Route 20 from {g.pos()}")
    require(g.st()["map"] == "Route20", f"Route 20 never came: {g.pos()}")
    return step_off_warp(g)


def route20_to_seafoam(g, item=None, mark=None):
    """Route 20's east sea west to the Seafoam Islands' north shore, and the
    walk over the island's own land to the *west* cave mouth: the east sea
    (the one Route 19 lands in) is walled off from the west sea by the ROM's
    sea rocks, and the island's land — reached by surfing up to (78,8) — is
    the only ground that touches the (60,8) door.  Every hop `water` (the plan
    crosses sea and shore), and the cave mouth is a warp tile, so the last
    step is the press onto it."""
    for _ in range(20):
        st = g.st()
        m = st["map"]
        if m == "SeafoamIslands_1F":
            return step_off_warp(g)
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "FuchsiaCity":
            route19_beach(g, item)
        elif m == "Route19":
            route19_sea(g, item, mark)
        elif m == "Route20":
            step_off_door(g)
            # the island's shore: the sea's own landfall at (78,8) -> (77,8)
            walk(g, *ROUTE20_SHORE, tries=1600, item=item, water=True, elev_aware=True)
            walk(g, *ROUTE20_SEAFOAM_APPROACH, tries=1200, item=item,
                 water=True, elev_aware=True)
            g.face("up")
            g.d.press("up")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m24 cannot reach Seafoam from {g.pos()}")
    require(g.st()["map"] == "SeafoamIslands_1F",
            f"the west cave mouth never came: {g.pos()}")
    return step_off_warp(g)


def seafoam_cross(g, item=None, mark=None):
    """The cave's own crossing: 1F (6,21) -> B1F -> B2F -> B3F, the calm
    channel surfed, and back up B2F -> B1F -> 1F (28,19) -> (32,21), out of
    the east mouth.  Each hop is a stair tile with a real approach tile (the
    warp itself is not a walkable grid tile), so every leg is `take_door`'s
    own shape: the approach, the face, the press, the map change as proof."""
    hops = [
        # (from map, approach, direction, to map)
        ("SeafoamIslands_1F", SEAFOAM_1F_STAIR_APPROACH, "right",
         "SeafoamIslands_B1F"),
        ("SeafoamIslands_B1F", SEAFOAM_B1F_STAIR_APPROACH, "left",
         "SeafoamIslands_B2F"),
        ("SeafoamIslands_B2F", SEAFOAM_B2F_STAIR_APPROACH, "right",
         "SeafoamIslands_B3F"),
    ]
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "SeafoamIslands_B3F" and (st["x"], st["y"]) == SEAFOAM_B3F_LANDING:
            break
        if m == "Route20":
            route20_to_seafoam(g, item, mark)
            continue
        if m in ("SeafoamIslands_1F", "SeafoamIslands_B1F",
                 "SeafoamIslands_B2F"):
            here = next((h for h in hops if h[0] == m), None)
            require(here is not None, f"the cave's own chain: {g.pos()}")
            take_door(g, here[1], here[2], here[3], item=item, elev_aware=True)
            continue
        raise Replan(f"m24 cannot cross Seafoam from {g.pos()}")
    require(g.st()["map"] == "SeafoamIslands_B3F"
            and (g.st()["x"], g.st()["y"]) == SEAFOAM_B3F_LANDING,
            f"B3F never came: {g.pos()}")
    # The channel: B3F's own water, entered from the landing tile itself (the
    # (24,8) hole's calm tile is water at elevation 1, so the player arrives
    # *on* the sea) and left on the east bank at (30,16).
    for target in (SEAFOAM_B3F_WATER, SEAFOAM_B3F_OUTLET, SEAFOAM_B3F_BANK,
                   SEAFOAM_B3F_EAST):
        walk(g, *target, tries=900, item=item, water=True, elev_aware=True)
    for _ in range(6):
        st = g.st()
        m = st["map"]
        if m == "Route20":
            return step_off_warp(g)
        if m == "SeafoamIslands_B3F":
            take_door(g, SEAFOAM_B3F_EAST, "right", "SeafoamIslands_B2F",
                      item=item, elev_aware=True)
        elif m == "SeafoamIslands_B2F":
            take_door(g, SEAFOAM_B2F_UP_APPROACH, "right",
                      "SeafoamIslands_B1F", item=item, elev_aware=True)
        elif m == "SeafoamIslands_B1F":
            take_door(g, SEAFOAM_B1F_UP_APPROACH, "left", "SeafoamIslands_1F",
                      item=item, elev_aware=True)
        elif m == "SeafoamIslands_1F":
            # the east mouth is a south-pointing mat: stand on it, hold down
            # (`seafoam_east_mouth`, M1083)
            return seafoam_east_mouth(g, item)
        else:
            raise Replan(f"m24 cannot climb out of Seafoam from {g.pos()}")
    raise AssertionError(f"the east cave mouth never came: {g.pos()}")


def seafoam_east_mouth(g, item=None, tries=8):
    """Seafoam 1F's own way out to Route 20 — the (32,21) **south-pointing
    arrow mat**: stand *on* the mat and hold "down" (M1083).

    The mat's direction is south (`MB_SOUTH_ARROW_WARP` /
    `arrow_warp_direction` = Down), so the approach-tile form this leg used
    before — walk to (31,21), press "right" — only walked the player *onto* the
    mat and then across it (the port's arrow rule: a step that does not move
    the mat's own way is ordinary floor), and the call died inside
    `take_door`'s fallback when the first press of "down" start the ride
    before the turn landed.  The walk to the mat is a **warp-tile goal** now,
    which is the other half of what the planner learned this slice."""
    for _ in range(tries):
        st = g.st()
        if st["map"] == "Route20":
            return step_off_warp(g)
        require(st["map"] == "SeafoamIslands_1F",
                f"the east mouth is on 1F: {g.pos()}")
        if (st["x"], st["y"]) != SEAFOAM_1F_EAST_MAT:
            try:
                g.nav_to(*SEAFOAM_1F_EAST_MAT, item=item, tries=60,
                         elev_aware=True)
            except AssertionError:
                # arriving from the north answers the arrow on the way in, so
                # the ride may already have happened — the loop's map check
                # reads it
                pass
            continue
        g.d.press("down")
        g.step(24)
        g.wait("control_ready", 600, must=False)
    raise AssertionError(f"the east mouth never came: {g.pos()}")


def route20_to_cinnabar(g, item=None, mark=None):
    """Route 20's *west* sea, from the east cave mouth's own peninsula to
    Cinnabar's channel: the peninsula is the only land on the Cinnabar side
    (the (72,14) door puts the player on it), the sea in front of it is the
    west sea, and that sea touches Cinnabar's own east channel (23, 8..17)
    through the map connection.  The island's shore (22,12) is the landfall."""
    for _ in range(20):
        st = g.st()
        m = st["map"]
        if m == "CinnabarIsland":
            return step_off_door(g)
        if m in ("FuchsiaCity_PokemonCenter_1F",
                 "CinnabarIsland_PokemonCenter_1F"):
            # Both ends' Centers are whiteout wake-up points on this crossing
            # (Cinnabar's after the m24d heal): hand the player back out first,
            # the loop then reads the island's own street (M1064).
            leave_center(g)
        elif m in ("FuchsiaCity", "Route19"):
            route19_sea(g, item, mark)
        elif m.startswith("SeafoamIslands_"):
            seafoam_cross(g, item, mark)
        elif m == "Route20":
            step_off_door(g)
            st = g.st()
            if st["x"] > 90:
                # the east sea (Route 19's half): the cave is the only way on
                route20_to_seafoam(g, item, mark)
                continue
            grid = g.grid()
            on_water = (grid["grid"][st["y"]][st["x"]] == "~")
            if not on_water and 60 <= st["x"] <= 80 and st["y"] >= 12:
                # the cave's own east mouth lands on the peninsula (72,15):
                # the sea in front of it is the west sea's.  Once the surge
                # has carried the player onto the water this branch is done
                walk(g, *ROUTE20_PENINSULA_SURF, tries=900, item=item,
                     water=True, elev_aware=True)
                surf_water(g, item=item, mark=mark, facing="left")
                continue
            # the west sea itself: west to the Cinnabar seam and over it
            walk(g, 0, 12, tries=1600, item=item, water=True, elev_aware=True)
            walk_to_map(g, "left", "CinnabarIsland", presses=8, item=item)
        else:
            raise Replan(f"m24 cannot reach Cinnabar from {g.pos()}")
    require(g.st()["map"] == "CinnabarIsland",
            f"Cinnabar never came: {g.pos()}")
    return step_off_warp(g)


def cinnabar_land(g, item=None, mark=None):
    """Route 20's west sea onto Cinnabar's own land: the channel at (23,
    8..17) is the map connection's water, and (22,12) is the shore beside it.
    Idempotent: already on the island's own ground walks the shore."""
    def on_land():
        st = g.st()
        grid = g.grid()
        return (st["map"] == "CinnabarIsland"
                and grid["grid"][st["y"]][st["x"]] != "~")

    if not on_land():
        route20_to_cinnabar(g, item, mark)
    for _ in range(20):
        st = g.st()
        require(st["map"] == "CinnabarIsland",
                f"Cinnabar's own ground: {g.pos()}")
        if on_land():
            return st
        walk(g, *CINNABAR_SHORE, tries=900, item=item, water=True,
             elev_aware=True)
    raise AssertionError(f"the island's own shore never came: {g.pos()}")


def cinnabar_center(g, item=None):
    """Cinnabar's own Center (door (14,11)): the heal the mansion's floors
    want (`FuchsiaCity_PokemonCenter_1F`'s shape, one island later)."""
    st = g.st()
    if st["map"] in ("CinnabarIsland", "CinnabarIsland_PokemonCenter_1F"):
        heal_at_center(g, CINNABAR_CENTER_DOOR, "up",
                       "CinnabarIsland_PokemonCenter_1F", stand=(7, 4))
        leave_center(g)
    return g.st()


def cinnabar_mart(g, super_potions=4, hyper_potions=2, revives=0, item=None,
                  sell=(), repels=0, poke_balls=0, great_balls=0,
                  ultra_balls=0):
    """Cinnabar's own shelf (door (19,11), the clerk behind the (2,3)
    counter): the late-game stock is HYPER_POTION (and REVIVE), and only what
    is missing is bought.  The shelf carries no plain SUPER_POTION, so a caller
    that does not want that row asks for `super_potions=0` (M1057's m25, whose
    bag arrives empty enough that the top-up really walks the counter).

    `sell` is the counter's other tab (`saffron_mart`'s own channel, M1044):
    the named bag rows are sold before anything is bought, which is where a
    top-up's purse comes from when the wallet alone cannot pay (M1062's m25:
    BLAINE's fight wants the bottles the whiteout's prize money would swallow).

    `repels` is the shelf's MAX_REPEL row (M1064): the league road's long
    walks are encounter tables (Route 23's land is L32..44 at rate 21), and
    the driver's walks spray what the bag carries (`spray_repel`) — a league
    trip that does not carry one pays for the wild mons in bottles instead."""
    for _ in range(10):
        st = g.st()
        m = st["map"]
        if m == "CinnabarIsland_Mart":
            break
        if m == "CinnabarIsland_PokemonCenter_1F":
            leave_center(g)
        elif m == "CinnabarIsland":
            walk(g, CINNABAR_MART_DOOR[0], CINNABAR_MART_DOOR[1] + 1,
                 tries=900, item=item)
            g.face("up")
            g.d.press("up")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m24 cannot reach Cinnabar's mart from {g.pos()}")
    require(g.st()["map"] == "CinnabarIsland_Mart", f"the mart door: {g.pos()}")
    pending = [n for n in sell if g.bag_count(n)]
    if (g.bag_count("HYPER_POTION") >= hyper_potions
            and g.bag_count("SUPER_POTION") >= super_potions
            and g.bag_count("REVIVE") >= revives and not pending
            and g.bag_count("REPEL") + g.bag_count("SUPER_REPEL")
            + g.bag_count("MAX_REPEL") >= repels
            and g.bag_count("POKE_BALL") >= poke_balls
            and g.bag_count("GREAT_BALL") >= great_balls
            and g.bag_count("ULTRA_BALL") >= ultra_balls):
        return leave_mart_cinnabar(g)
    g.nav_to(2, 5, tries=60)
    g.face("up")
    g.d.press("a")
    g.step(8)
    g.wait("shop_open", 600)
    for name in sell:
        if g.bag_count(name) == 0:
            continue
        paid = g.shop_sell(name)
        print(f"  [gym] the counter paid ¥{paid} for {name}: money "
              f"{g.st()['money']}, bag {g.st()['bag']}", flush=True)
    # The shelf here is the late-game one (ULTRA_BALL, GREAT_BALL,
    # HYPER_POTION, REVIVE, FULL_HEAL, ESCAPE_ROPE, MAX_REPEL) — no plain
    # SUPER_POTION — so a caller that wants none of a row asks for 0 and the
    # counter is never walked to it (M1057: m25 heals at this Center with an
    # empty bag, where m24 only ever topped up its Fuchsia kit).
    for name, want in (("POKE_BALL", poke_balls),
                       ("GREAT_BALL", great_balls),
                       ("ULTRA_BALL", ultra_balls),
                       ("HYPER_POTION", hyper_potions),
                       ("SUPER_POTION", super_potions),
                       ("REVIVE", revives),
                       ("MAX_REPEL", repels)):
        have = (g.bag_count(name) if name != "MAX_REPEL"
                else sum(g.bag_count(n) for n in
                         ("REPEL", "SUPER_REPEL", "MAX_REPEL")))
        n = min(max(0, want - have), g.st()["money"] // item_price(name))
        if n:
            g.shop_buy(name, n)
    for _ in range(8):
        if g.st()["mode"] == "overworld":
            break
        if g.st()["mode"] == "dialog":
            g.interact()
        else:
            g.d.press("b")
            g.step(6)
    require(g.st()["mode"] == "overworld", f"still in the shop: {g.st()['mode']}")
    return leave_mart_cinnabar(g)


def leave_mart_cinnabar(g):
    """Cinnabar's Mart counter and door: the (4,6) mat, the press south."""
    g.nav_to(4, 6, tries=60)
    g.face("down")
    g.d.press("down")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "CinnabarIsland", f"the mart exit: {g.pos()}")
    return g.st()


M25_SELL_ORDER = ("GREAT_BALL", "POKE_BALL")   # the bag's own leftovers


def cinnabar_restock(g, item=None, hyper_potions=6, revives=1):
    """The gym trip's own top-up — the errand a segment booted at `m25b_quiz`
    otherwise never runs (M1062).

    `the_out`'s mart visit lives behind the `m25a_out` boundary, and a segment
    that resumes past it walks into BLAINE with whatever the checkpoint's bag
    held; the fight then spends those bottles over its first attempts and each
    whiteout pays the *whole* purse as the prize money
    (`whiteout_money_loss` caps at the wallet), so the later attempts come in
    with an empty bag and a wallet that cannot restock.  A player about to walk
    into a leader they have already lost to tops up *first* — and the counter is
    one walk away.

    Runs from the tail, before the gym re-entry, on every attempt: with the
    targets already in the bag (or no money and nothing to sell) it walks
    nothing, so a ladder's retries cost no extra steps.  `sell` spends the
    bag's own leftovers first (`M25_SELL_ORDER` — the balls m22's beach catch
    left behind; nothing after Cinnabar wants them), because the wallet alone
    cannot pay for the shelf `the_out` was already reaching for."""
    if (g.bag_count("HYPER_POTION") >= hyper_potions
            and g.bag_count("REVIVE") >= revives):
        return g.st()
    pending = [n for n in M25_SELL_ORDER if g.bag_count(n)]
    money = g.st()["money"] + sum(item_price(n) // 2 for n in pending)
    if money < item_price("HYPER_POTION"):
        return g.st()
    return cinnabar_mart(g, super_potions=0, hyper_potions=hyper_potions,
                         revives=revives, item=item, sell=M25_SELL_ORDER)


def mansion_enter(g, item=None, mark=None):
    """Cinnabar's street into the mansion: the door at (8,3), whose approach
    tile is (8,4).  The 1F landing (7,33) is stepped off (it is a door mat
    row)."""
    for _ in range(12):
        st = g.st()
        m = st["map"]
        if m == "PokemonMansion_1F":
            return step_off_warp(g)
        if m == "CinnabarIsland_PokemonCenter_1F":
            leave_center(g)
        elif m == "CinnabarIsland":
            walk(g, *MANSION_DOOR_STAND, tries=900, item=item, elev_aware=True)
            take_door(g, MANSION_DOOR_STAND, "up", "PokemonMansion_1F",
                      item=item, elev_aware=True)
        else:
            raise Replan(f"m24 cannot reach the mansion from {g.pos()}")
    require(g.st()["map"] == "PokemonMansion_1F",
            f"the mansion's door never came: {g.pos()}")
    return step_off_warp(g)


def mansion_switch(g, stand, statue, item=None, mark=None, flee=False):
    """One statue's own secret switch: stand on `stand`, face the statue, A,
    answer YES, and page the scene out.  The proof is the toggle itself —
    `FLAG_POKEMON_MANSION_SWITCH_STATE` flips exactly once per press
    (`PokemonMansion_EventScript_SecretSwitch`, data/scripts/pokemon_mansion
    .inc:1-21).

    `flee` is the m25 walk-out's own flag (M1057): the walk to the statue is a
    floor of the encounter table, and the leg that walks out does it with a
    party the capture phase left four-fifths fainted.  The m24 leg keeps the
    default (it fights what the floor rolls, which is the state its own
    checkpoint set was captured with)."""
    before = "FLAG_POKEMON_MANSION_SWITCH_STATE" in g.st()["flags"]
    for _ in range(120):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if ("FLAG_POKEMON_MANSION_SWITCH_STATE" in st["flags"]) != before:
            break
        if st.get("dchoice_live"):
            for _ in range(8):
                if g.st().get("dchoice_cursor", 0) == 0:
                    break
                g.d.press("up")
                g.step(6)
            g.d.press("a")                  # YES: "Who wouldn't?"
            g.step(10)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if clear_prompts(g):
            continue
        if (st["x"], st["y"]) != stand:
            walk(g, *stand, tries=600, item=item, elev_aware=True, flee=flee)
            continue
        g.face("up")
        g.d.press("a")
        g.step(10)
    st = g.st()
    require(("FLAG_POKEMON_MANSION_SWITCH_STATE" in st["flags"]) != before,
            f"the statue at {statue} never flipped the switch: {g.pos()}")
    print(f"  [mansion] the statue at {statue}: the switch state is now "
          f"{'up' if 'FLAG_POKEMON_MANSION_SWITCH_STATE' in st['flags'] else 'down'}",
          flush=True)
    return page_scene(g)


def mansion_walk(g, x, y, item=None, mark=None):
    """The mansion's own floors: the safe step of the walk is `walk` with the
    stair the caller means, so every hop in here goes through this (the
    trainers' sight cones are stepped around by `walk`'s own rule)."""
    if mark is not None and g.whiteouts > mark:
        raise Whiteout(g.last_whiteout)
    return walk(g, x, y, tries=1200, item=item, elev_aware=True)


def mansion_route(g, item=None, mark=None):
    """The mansion's own puzzle, played from wherever the player stands: 1F ->
    2F -> 3F, the 3F statue up, down the 3F hole at (18,18) to 1F (19,22), the
    1F B1F stair at (25,27), the B1F statues (24,29) [down] and (27,5) [up],
    then the Secret Key's own room and the ball at (5,7).  Idempotent in the
    sense the puzzle is: the switch state decides which of these hops is legal,
    so the map guard at the top re-walks from wherever a resumed segment
    booted."""
    for _ in range(16):
        st = g.st()
        m = st["map"]
        flag = "FLAG_POKEMON_MANSION_SWITCH_STATE" in st["flags"]
        if "FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY" in st["flags"]:
            return st
        if (m == "PokemonMansion_B1F"
                and reachable(g, MANSION_SECRET_KEY_STAND, npcs=True)):
            # the key's own room is open: the state's play is done
            return st
        if m == "PokemonMansion_1F":
            step_off_warp(g)
            if flag and reachable(g, MANSION_1F_B1F_APPROACH, npcs=True):
                # the flag's own half of 1F: the (25,27) B1F stair, which is
                # only on the player's side of the house when the 3F hole put
                # them there
                mansion_walk(g, *MANSION_1F_B1F_APPROACH, item=item, mark=mark)
                take_door(g, MANSION_1F_B1F_APPROACH, "left",
                          "PokemonMansion_B1F", item=item, elev_aware=True)
            else:
                # the entry's own half: the (10,13) stair up to 2F (a player
                # who booted on the door with the flag already up takes this
                # one too — 3F is where the state can be turned)
                mansion_walk(g, *MANSION_1F_UP_APPROACH, item=item, mark=mark)
                take_door(g, MANSION_1F_UP_APPROACH, "right",
                          "PokemonMansion_2F", item=item, elev_aware=True)
        elif m == "PokemonMansion_2F":
            step_off_warp(g)
            if flag and not reachable(g, MANSION_2F_UP_APPROACH, npcs=True):
                # The flag-up layout seals the (12,4..8) corridor the usual
                # (9,3) stair sits behind (`PressSwitch_2F` raises the
                # barrier there), so a party that woke on Cinnabar with the
                # state already up — the (2,16) statue is the one both layouts
                # leave reachable from the entry stair's own landing — puts
                # the state back down before the usual route resumes (M1064:
                # the mansion whiteout the m24 retry meets).
                mansion_walk(g, *MANSION_2F_STATUE_STAND, item=item, mark=mark)
                mansion_switch(g, MANSION_2F_STATUE_STAND, MANSION_2F_STATUE,
                               item=item, mark=mark)
                continue
            mansion_walk(g, *MANSION_2F_UP_APPROACH, item=item, mark=mark)
            take_door(g, MANSION_2F_UP_APPROACH, "right", "PokemonMansion_3F",
                      item=item, elev_aware=True)
        elif m == "PokemonMansion_3F":
            step_off_warp(g)
            if not flag:
                mansion_switch(g, MANSION_3F_STATUE_STAND, MANSION_3F_STATUE,
                               item=item, mark=mark)
                continue
            if not reachable(g, MANSION_3F_DOWN_APPROACH, npcs=True):
                # the state is up but this is not the room it opened: flip it
                # down and straight back up (two presses of the same statue)
                # so the way to the hole is the way the save needs
                mansion_switch(g, MANSION_3F_STATUE_STAND, MANSION_3F_STATUE,
                               item=item, mark=mark)
                mansion_switch(g, MANSION_3F_STATUE_STAND, MANSION_3F_STATUE,
                               item=item, mark=mark)
            mansion_walk(g, *MANSION_3F_DOWN_APPROACH, item=item, mark=mark)
            take_door(g, MANSION_3F_DOWN_APPROACH, "down", "PokemonMansion_1F",
                      item=item, elev_aware=True)
        elif m == "PokemonMansion_B1F":
            step_off_warp(g)
            if flag:
                # the (24,29) statue is the state's own toggle on this floor:
                # take it down, then the (27,5) one puts it back up
                mansion_switch(g, MANSION_B1F_STATUE_A_STAND,
                               MANSION_B1F_STATUE_A, item=item, mark=mark)
            else:
                mansion_switch(g, MANSION_B1F_STATUE_B_STAND,
                               MANSION_B1F_STATUE_B, item=item, mark=mark)
        else:
            raise Replan(f"m24 cannot play the mansion from {g.pos()}")
    raise AssertionError(f"the mansion's own route never finished: {g.pos()}")


def mansion_secret_key(g, item=None, mark=None):
    """The B1F ball: stand at (5,6) (the room's own north tile) and take it —
    `take_item_ball`'s `finditem` scene, whose flag is
    `FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY` and whose item is SECRET_KEY."""
    for _ in range(8):
        st = g.st()
        if "FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY" in st["flags"]:
            return st
        require(st["map"] == "PokemonMansion_B1F",
                f"the mansion's own basement: {g.pos()}")
        take_item_ball(g, *MANSION_SECRET_KEY, approach="down", item=item)
    raise AssertionError(f"the SECRET KEY never came: {g.pos()}")


def m24_secret_key(g, ev, resume=None):
    """Route 19/20's sea, the Seafoam crossing and the mansion's Secret Key.

    It starts where m23 left the player (KOGA's mat, six badges, HM03 in the
    bag) and its own shape is the story's first outdoor SURF: the party has no
    surfer yet, so the leg first plays the errand a player plays (Fuchsia's
    GOOD ROD, Route 19's beach, the catch that can learn HM03), then the sea
    (Route 19 south, Route 20 west), then the crossing the ROM's sea rocks
    force (the Seafoam Islands' four floors), then Cinnabar — its Center and
    Mart — and last the mansion's statue puzzle and the Secret Key.  The four
    sub-boundaries are its own edges: the kit (`m24a_kit`, the rod and the
    catch), the sea (`m24b_sea`, Route 19/20's water and the island's land),
    the cave (`m24c_cave`, the four-floor crossing), the island's own kit
    (`m24d_cinnabar`) and the mansion's floors (`m24e_mansion`)."""
    item = road_item(g)
    trainers0 = g.st()["trainers"]

    # A whiteout's wake-up point is the last Center the party healed at, and
    # this leg heals at Cinnabar (m24d) before the mansion: a faint inside the
    # mansion therefore drops the party on Cinnabar, from where the Fuchsia
    # errands cannot be walked.  The parts whose ground is already behind the
    # party stand down on those maps — the leg's own retry loop re-runs them
    # from wherever it woke (M1064's capture died here).
    AT_OR_PAST_CINNABAR = ("CinnabarIsland", "CinnabarIsland_PokemonCenter_1F",
                           "Route20", "SeafoamIslands_1F", "SeafoamIslands_B1F",
                           "SeafoamIslands_B2F", "SeafoamIslands_B3F",
                           "SeafoamIslands_B4F", "PokemonMansion_1F",
                           "PokemonMansion_2F", "PokemonMansion_3F",
                           "PokemonMansion_B1F")
    PAST_THE_KIT = AT_OR_PAST_CINNABAR + ("Route19", "Route19_South")

    def the_kit():
        if g.st()["map"] in PAST_THE_KIT:
            print(f"  [mansion] the surf kit is behind the party ({g.pos()})",
                  flush=True)
            return
        leave_fuchsia_gym(g, item)
        # m23's gym left the lead on 66 of its 154 HP (the checkpoint's own
        # row): the sea is the longest stretch without a Center on the far
        # side, so the leg heals *before* it takes the water
        fuchsia_center(g, item)
        fuchsia_house2(g, item, mark)
        fuchsia_surf_kit(g, item=item)
        route19_beach(g, item)
        slot = surf_fish(g, item, mark)
        teach_surf(g, slot, item)
        st = g.st()
        print(f"  [mansion] the surf kit: money {st['money']}, bag "
              f"{st['bag'][-5:]}, party "
              f"{[(m['sp'], m['lv']) for m in st['party']]}", flush=True)
        at_boundary(g, "m24a_kit")

    def the_sea():
        if g.st()["map"] in AT_OR_PAST_CINNABAR:
            print(f"  [mansion] the sea is behind the party ({g.pos()})",
                  flush=True)
            return
        # the beach's own sea, wet at last: HM03 from the party page facing
        # the water at (15,14)
        surf_water(g, item=item, mark=mark)
        route19_sea(g, item, mark)
        st = g.st()
        print(f"  [mansion] Route 20's east sea: {g.pos()}, bag "
              f"{st['bag'][-4:]}", flush=True)
        at_boundary(g, "m24b_sea")

    def the_cave():
        if g.st()["map"] in AT_OR_PAST_CINNABAR and g.st()["map"] != "Route20":
            print(f"  [mansion] the cave is behind the party ({g.pos()})",
                  flush=True)
            return
        route20_to_seafoam(g, item, mark)
        st = g.st()
        print(f"  [mansion] the west cave mouth: {g.pos()}", flush=True)
        seafoam_cross(g, item, mark)
        st = g.st()
        print(f"  [mansion] out of the east mouth: {g.pos()}, bag "
              f"{st['bag'][-4:]}, trainers {trainers0} -> {st['trainers']}",
              flush=True)
        at_boundary(g, "m24c_cave")

    def the_island():
        cinnabar_land(g, item, mark)
        cinnabar_center(g, item)
        cinnabar_mart(g, item=item)
        st = g.st()
        require(st["map"] == "CinnabarIsland",
                f"off Cinnabar's own street: {g.pos()}")
        print(f"  [mansion] Cinnabar's kit: money {st['money']}, bag "
              f"{st['bag'][-5:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
              flush=True)
        at_boundary(g, "m24d_cinnabar")

    def the_mansion():
        # The edge is the *statue state's* own end — the three presses walked
        # and the key's room open — and the ball itself is the leg's tail
        # (M1050's rule: a sub-boundary has to be a different save from the
        # milestone; taking the ball here made `m24e_mansion` and
        # `m24_secret_key` the same bytes and the capture's own self-check
        # refused it).
        mansion_enter(g, item, mark)
        mansion_route(g, item, mark)
        st = g.st()
        require(st["map"] == "PokemonMansion_B1F",
                f"the mansion's own basement: {g.pos()}")
        require("FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY" not in st["flags"],
                f"the ball is the tail's, not this edge's: {st['bag'][-4:]}")
        print(f"  [mansion] the statue state's own end: bag {st['bag'][-5:]}, "
              f"party {[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
              flush=True)
        at_boundary(g, "m24e_mansion")

    parts = [("m24a_kit", the_kit), ("m24b_sea", the_sea),
             ("m24c_cave", the_cave), ("m24d_cinnabar", the_island),
             ("m24e_mansion", the_mansion)]
    attempts = 4
    for attempt in range(1, attempts + 1):
        try:
            mark = g.whiteouts
            for part in leg_parts(resume, parts, "m24_secret_key"):
                part()
                if g.whiteouts > mark:
                    raise Whiteout(g.last_whiteout)
            # The leg's own tail (M1050/M1053): the ball at (5,7).  It sits
            # *after* the `m24e_mansion` edge, so the edge is a real cut — a
            # segment resuming there has the errand left to run.
            mansion_secret_key(g, item, mark)
            break
        except (Whiteout, Replan) as e:
            if attempt == attempts:
                raise
            print(f"  [mansion] attempt {attempt}/{attempts}: {e} — back onto "
                  f"the road", flush=True)
            if resume is not None:
                edge = boundary_index(resume)
                for sid, fn in parts:
                    if boundary_index(sid) > edge:
                        break
                    try:
                        fn()
                    except (Whiteout, Replan) as skip:
                        print(f"  [mansion] {sid} is already behind the "
                              f"party: {skip}", flush=True)
                        break
    st = g.st()
    require("FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY" in st["flags"],
            f"the SECRET KEY's own flag: "
            f"{[f for f in st['flags'] if 'MANSION' in f]}")
    require(g.bag_count("SECRET_KEY") == 1,
            f"the SECRET KEY in the bag: {st['bag'][-6:]}")
    require("FLAG_POKEMON_MANSION_SWITCH_STATE" in st["flags"],
            "the mansion's own switch state is up (the key's corridor)")
    require("FLAG_WORLD_MAP_POKEMON_MANSION_1F" in st["flags"],
            "the mansion's own world-map flag (its OnTransition)")
    require("FLAG_WORLD_MAP_CINNABAR_ISLAND" in st["flags"],
            "Cinnabar's own world-map flag")
    require("FLAG_GOT_GOOD_ROD" in st["flags"] or "rod_good" in st["flags"],
            "the GOOD ROD is the road's")
    require(g.bag_count("GOOD_ROD") == 1, f"the rod in the bag: {st['bag'][-6:]}")
    require(g.bag_count("HM03") == 1, "HM03 stays in the bag (an HM is never spent)")
    require(any("SURF" in m["moves"] for m in st["party"]),
            f"the surfer is still in the party: "
            f"{[(m['sp'], m['moves']) for m in st['party']]}")
    require("FLAG_BADGE05_GET" in st["flags"], "the Soul Badge still stands")
    require("FLAG_BADGE06_GET" in st["flags"], "the Marsh Badge still stands")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 6,
            f"six badges: {[f for f in st['flags'] if 'BADGE' in f]}")
    require(st["safari"][0] == 0, f"no safari visit is open: {st['safari']}")
    # The sea's own swimmers and the mansion's trainers: the linear run (and
    # any segment whose parts still have them ahead) must have really fought
    # them.  A segment resuming at `m24e_mansion` has only the ball left, where
    # no trainer is due — `trainers0` is that segment's own boot state (M1050's
    # rule for the m22 legs).
    if resume is None or boundary_index(resume) < boundary_index("m24e_mansion"):
        require(st["trainers"] > trainers0,
                f"the sea's own swimmers were really fought ({trainers0} -> "
                f"{st['trainers']})")
    print(f"  [mansion] the SECRET KEY: money {st['money']}, bag "
          f"{st['bag'][-6:]}, trainers {st['trainers']}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    ev("m24", st)


# ── m25: Cinnabar's gym — the SECRET KEY's door, the six quizzes, BLAINE ──
#
# m24 left the player in the mansion's B1F with the SECRET KEY in the bag and
# a party its own capture phase had walked to four fainted members (and two
# poisoned), so this leg's first errand is the player's own: the walk back out
# and Cinnabar's Center.
#
# The way out is the mansion's statue state machine, played **twice**, and the
# two flips are one per floor.  The switch flag is *up* (M1055's route put it
# there to open the key's own corridor), and the flag-up layout of B1F is the
# one that seals the basement: `PokemonMansion_EventScript_PressSwitch_B1F`
# puts the barrier row at (33..35, 20..21) up and the (16, 26..30) wall up, so
# the north half the key room lives in cannot reach the (34,29) stair at all
# (the driver's own BFS reports no path; the components are 422 tiles of north
# and 333 of south).  `ResetSwitch_B1F` — the (27,5) statue pressed again,
# which clears the flag — swaps those two: the (33..35, 20..21) row becomes
# basement floor and the way south opens, while the (12, 8..12) corridor the
# key room came in by closes behind the player.  The south half's own statue
# (24,29) then has to put the flag **back up** before the stair: the 1F's
# OnLoad replays its own set when the map is entered
# (`call_if_set FLAG_…SWITCH_STATE, …_PressSwitch_1F`), and with the flag down
# the 1F's stair pocket is sealed from its exits — the driver's BFS over the
# 1F grid gives the (25,27) landing a 121-tile component that touches neither
# the (8,33) front door nor the (34,33)/(35,34) east door, while with the flag
# up the same pocket reaches the east door (225 tiles).  So the exit is:
# (27,5) from (27,6) [flag down] -> south -> (24,29) from (24,30) [flag back
# up] -> the (33,29) stair -> 1F (25,27) -> its east door at (34,33), the only
# way out of that pocket and the one whose warp lands on Cinnabar's (8,3).
#
# Cinnabar's gym is then a ring of six doors around BLAINE, each opened by
# answering the sign beside it (`CinnabarIsland_Gym_EventScript_QuizN`): a
# right answer opens the door (`CorrectAnswer` -> `QuizNComplete`), a wrong one
# hands the room's own trainer the battle (`QuizNIncorrect` ->
# `Battle<name>`), and beating them opens it too (`Defeated<N>` ->
# `QuizNCompleteTrainer`).  The doors are metatile rewrites with the collision
# bit as their fourth argument, and the flags that hold them open are
# `FLAG_CINNABAR_GYM_QUIZ_1..6` (replayed by the map's OnLoad); door 4's
# retracted barrier keeps its imp 1, so that doorway opens at rows 22/23 only.
# The rooms chain: entrance column -> door 1 -> the top-right and middle-top
# rooms -> door 2 -> middle-middle -> door 3 -> middle-bottom -> door 4 ->
# bottom-left -> door 5 -> middle-left -> door 6 -> the top-left room, which is
# BLAINE's.  The answers are the ROM's own (text.inc): 1 YES ("CATERPIE
# evolves into METAPOD?"), 2 NO ("nine certified POKéMON LEAGUE BADGES?"),
# 3 NO ("POLIWAG evolves three times?"), 4 NO ("electric moves effective
# against GROUND-type POKéMON?"), 5 YES ("POKéMON of the same kind and level
# are not identical?"), 6 NO ("TM28 contains TOMBSTONY?").  This leg answers
# door 1 **wrong** on purpose — the wrong-answer branch is the one mechanic the
# content regression can only pin headlessly — and fights QUINN for it; the
# other five are answered right, which is the door the ROM's own rules page
# tells a player to take ("If you want to conserve your POKéMON for the GYM
# LEADER‥ Then get it right!").
CINNABAR_GYM_DOOR_STAND = (20, 5)        # the gym's door (20,4) from below
CINNABAR_QUIZ_STANDS = [
    # (quiz, the tile under its sign, the right answer)
    (1, (22, 11), "yes"),   # sign (22,10): CATERPIE evolves into METAPOD?
    (2, (15, 3), "no"),     # sign (15,2): nine certified LEAGUE BADGES?
    (3, (13, 11), "no"),    # sign (13,10): POLIWAG evolves three times?
    (4, (13, 18), "no"),    # sign (13,17): electric moves against GROUND?
    (5, (1, 19), "yes"),    # sign (1,18): same kind and level not identical?
    (6, (1, 11), "no"),     # sign (1,10): TM28 contains TOMBSTONY?
]
CINNABAR_QUIZ_WRONG = 1                 # the wrong answer this leg plays out
BLAINE = (5, 4)                          # the leader's own mat
BLAINE_STAND = (5, 5)                    # ...faced from its south tile
MANSION_B1F_STAIR_APPROACH = (33, 29)    # B1F's own (34,29) 1F stair
MANSION_1F_EXIT_STAND = (34, 32)         # north of 1F's own (34,33) door


def party_first_aid(g):
    """The bag's own first aid for a party the road's own capture phase left
    four-fifths fainted (and two members poisoned): one REVIVE into the lead.

    A player leaving the mansion with a fainting party does exactly this much
    and then walks to the Center — and the leg needs it because the poison
    chain (VAR_POISON_STEP_COUNTER's four-step tick) drops the last walking
    member *inside* the mansion: the whiteout that follows is what cost this
    leg's first run the whole purse the gym's bottles are bought with
    (`do_whiteout` charges the prize-money rule).  The REVIVE also clears the
    status the faint left (`bag_use.rs`: `mon.status = None`), so the revived
    lead cannot be re-poisoned on the way out; the *walking* members' own
    poisoning is cured first where a cure lands (`field_use_item` refuses a
    healthy member without spending the bottle, so a spent bottle is the
    cure — the same read `cure_poison` makes), because a poisoned survivor
    ticks 1/8 of its HP every four steps and can be the member that faints
    inside the mansion."""
    st = g.st()
    alive = [i for i, m in enumerate(st["party"]) if m["hp"] > 0]
    cured: set[int] = set()
    for item in ("ANTIDOTE", "FULL_HEAL"):
        for slot in alive:
            if slot in cured or g.bag_count(item) <= 0:
                continue
            try:
                g.field_use_item(item, slot=slot, tries=60)
            except Whiteout:
                raise
            except AssertionError:
                # a refused use leaves the page up: back out like a player
                for _ in range(16):
                    if g.st()["mode"] == "overworld" or not clear_prompts(g):
                        break
                continue
            print(f"  [gym] {item} on member {slot} at {g.pos()}", flush=True)
            cured.add(slot)
    st = g.st()
    if st["party"][0]["hp"] == 0 and g.bag_count("REVIVE") > 0:
        try:
            g.field_use_item("REVIVE", slot=0, tries=120)
            print(f"  [gym] REVIVE on the lead at {g.pos()}: "
                  f"{st['party'][0]['sp']} back at "
                  f"{g.st()['party'][0]['hp']} HP", flush=True)
        except Whiteout:
            raise
        except AssertionError as e:
            print(f"  [gym] the lead's revive did not land ({e}) — "
                  f"walking on", flush=True)
    return g.st()


def mansion_hop(g, x, y, item=None, mark=None):
    """One hop across the mansion's own floors: `walk` with `flee` (the
    floor's encounter table is a cost a half-fainted party cannot pay) and the
    whiteout mark the leg's own ladder reads."""
    if mark is not None and g.whiteouts > mark:
        raise Whiteout(g.last_whiteout)
    return walk(g, x, y, tries=1200, item=item, elev_aware=True, flee=True)


def mansion_leave(g, item=None, mark=None):
    """The mansion's own way out, from wherever its own puzzle left the
    player — and it is the statue state machine played **twice**:

    * B1F with the flag up (where m24's own route left it, the SECRET KEY in
      the bag): the flag-up layout seals the key room's half from the (33,29)
      stair (`PressSwitch_B1F` keeps the (33..35,20..21) row walled), so the
      (27,5) statue is pressed to clear it and the flag goes **down**;
    * the basement's south half: the (24,29) statue is pressed from its own
      south tile to put the flag back **up** — the 1F's own OnLoad replays the
      flag's set when the map is entered (`…_PressSwitch_1F`), and with the
      flag down that floor's stair pocket is sealed from *its* exit: the
      driver's BFS over the 1F's own grid reports the (25,27) landing's
      component as 121 tiles that touch neither the front door nor the
      (34,33)/(35,34) east door, while with the flag up the same pocket reaches
      the east door in 225;
    * the (33,29) stair, then 1F's east door at (34,33) — the only way out of
      that pocket, and the one whose own warp lands on Cinnabar's (8,3).

    Every hop is `mansion_hop`: the floors' own encounter table is what makes
    the walk out the leg's first resource question (see `road_flee`), and the
    stairs are pressed by hand so that the hop onto one is fled like the rest.

    Idempotent: a player already on Cinnabar's street walks nothing, and one
    the poison chain dropped at the island's Center is handed back out."""
    for _ in range(16):
        st = g.st()
        m = st["map"]
        if m == "CinnabarIsland":
            return step_off_warp(g)
        if m == "CinnabarIsland_PokemonCenter_1F":
            leave_center(g)
            continue
        if m == "PokemonMansion_B1F":
            step_off_warp(g)
            flag = "FLAG_POKEMON_MANSION_SWITCH_STATE" in st["flags"]
            if flag and reachable(g, MANSION_B1F_STATUE_B_STAND, npcs=True):
                mansion_switch(g, MANSION_B1F_STATUE_B_STAND,
                               MANSION_B1F_STATUE_B, item=item, mark=mark,
                               flee=True)
                continue
            if not flag and reachable(g, MANSION_B1F_STATUE_A_STAND, npcs=True):
                mansion_switch(g, MANSION_B1F_STATUE_A_STAND,
                               MANSION_B1F_STATUE_A, item=item, mark=mark,
                               flee=True)
                continue
            mansion_hop(g, *MANSION_B1F_STAIR_APPROACH, item=item, mark=mark)
            g.face("right")
            g.d.press("right")
            g.step(24)
            g.wait("control_ready", 600, must=False)
            require(g.st()["map"] == "PokemonMansion_1F",
                    f"the B1F stair never came: {g.pos()}")
        elif m == "PokemonMansion_1F":
            step_off_warp(g)
            mansion_hop(g, *MANSION_1F_EXIT_STAND, item=item, mark=mark)
            # The front door (34,33) is an `MB_SOUTH_ARROW_WARP`: the way out
            # is walking *south* onto it (M1064).
            g.face("down")
            g.d.press("down")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m25 cannot leave the mansion from {g.pos()}")
    require(g.st()["map"] == "CinnabarIsland",
            f"the mansion's own front door never came: {g.pos()}")
    return step_off_warp(g)


def cinnabar_gym_enter(g, item=None, mark=None):
    """Cinnabar's street to the gym's own floor: the door at (20,4), whose only
    approach is (20,5) — the tile the locked-door row refuses from while the
    bag has no SECRET KEY (the port's `CinnabarIsland` block reads the bag;
    decomp arms it through `CheckUnlockGym`).  The landing is the mat row
    (24..26,23); it is stepped off (it is a standing warp)."""
    for _ in range(12):
        st = g.st()
        m = st["map"]
        if m == "CinnabarIsland_Gym":
            return step_off_warp(g)
        if m == "CinnabarIsland_PokemonCenter_1F":
            leave_center(g)
        elif m == "CinnabarIsland":
            walk(g, *CINNABAR_GYM_DOOR_STAND, tries=900, item=item)
            g.face("up")
            g.d.press("up")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m25 cannot reach Cinnabar's gym from {g.pos()}")
    require(g.st()["map"] == "CinnabarIsland_Gym",
            f"the gym's own door never came: {g.pos()}")
    return step_off_warp(g)


def cinnabar_quiz(g, quiz, stand, answer, item=None, mark=None):
    """One door's own question: stand under its sign, face it, A, page the
    rules and the question out and take `answer` on the YES/NO row.  The proof
    is `FLAG_CINNABAR_GYM_QUIZ_<quiz>` — the flag the door's own `setmetatile`
    rides with (`QuizNComplete`, or a wrong answer's trainer win) — and the
    boxes the walk saw are returned for the caller's own assertions
    ("You're absolutely correct!" vs "Sorry! Bad call!").

    A wrong answer hands the room's trainer the battle (`QuizNIncorrect` ->
    `Battle<name>`): the fight is played with the road's own move pick, and its
    win runs the same `QuizNComplete`.  Idempotent: a door already flagged open
    walks nothing."""
    flag = f"FLAG_CINNABAR_GYM_QUIZ_{quiz}"
    if flag in g.st()["flags"]:
        return ""
    row = 0 if answer == "yes" else 1
    texts = []
    for _ in range(240):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        # The answer's own box rides the *same* frame the flag lands (the
        # port's `cinnabar_quiz_answer` sets both), so the page is read before
        # the flag is believed — otherwise the flag check below skips the very
        # box the caller asserts on (M1057's first run: quiz 2 opened its door
        # and the walk still reported the rules page alone).
        for t in st.get("dtext") or []:
            if t not in texts:
                texts.append(t)
        if flag in st["flags"]:
            break
        if g.in_battle_chain(st):
            road_battle(g, item=item)
            continue
        if st.get("dchoice_live"):
            for _ in range(6):
                if g.st().get("dchoice_cursor", 0) == row:
                    break
                g.d.press("down" if row else "up")
                g.step(6)
            g.d.press("a")
            g.step(10)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if clear_prompts(g):
            continue
        if (st["x"], st["y"]) != stand:
            walk(g, *stand, tries=900, item=item, avoid=False)
            continue
        g.face("up")
        g.d.press("a")
        g.step(10)
    require(flag in g.st()["flags"],
            f"quiz {quiz}'s own door never opened: {g.pos()}")
    # The answer's box ("You're absolutely correct!…", or the wrong answer's
    # "Bad call!" when no trainer was owed) can still be up: page it out so the
    # next sign's walk does not start on a box.
    tail = page_scene(g)
    if tail:
        texts.append(tail)
    return " ".join(" ".join(texts).split())


def cinnabar_gym_quizzes(g, item=None, mark=None):
    """The gym's own ring, in the order the rooms force: each sign answered
    (door 1 wrong on purpose — QUINN's own branch — and the rest right), each
    door walked through to the next room's sign.  The walk `avoid=False`
    because the quiz trainers stand *in* the rooms the doors open into and the
    only corridor to a sign can run through their tile; their sight range is 0
    (the object rows), so nothing ambushes on the way — a trainer fights only
    when the answer hands them the battle."""
    for quiz, stand, right in CINNABAR_QUIZ_STANDS:
        play = "no" if quiz == CINNABAR_QUIZ_WRONG else right
        open_now = f"FLAG_CINNABAR_GYM_QUIZ_{quiz}" not in g.st()["flags"]
        text = cinnabar_quiz(g, quiz, stand, play, item, mark)
        if not open_now:
            # a ladder's second pass: the door is already open and the sign is
            # silent — there is no box to assert on (M1057's leg10, whose
            # attempt 2 answered nothing and still had to walk the ring)
            print(f"  [gym] door {quiz}: already open, nothing to answer",
                  flush=True)
            continue
        if quiz == CINNABAR_QUIZ_WRONG:
            require("Bad call" in text,
                    f"quiz {quiz}'s wrong answer was not played wrong: "
                    f"{text[:160]!r}")
            require("absolutely correct" not in text,
                    f"quiz {quiz} accepted the wrong answer: {text[:160]!r}")
        else:
            require("absolutely correct" in text,
                    f"quiz {quiz}'s right answer: {text[:160]!r}")
        print(f"  [gym] door {quiz} ({play}): {g.pos()}, bag "
              f"{g.st()['bag'][-4:]}", flush=True)
    st = g.st()
    for quiz, _, _ in CINNABAR_QUIZ_STANDS:
        require(f"FLAG_CINNABAR_GYM_QUIZ_{quiz}" in st["flags"],
                f"the quiz flags: "
                f"{[f for f in st['flags'] if 'CINNABAR_GYM' in f]}")
    # The last sign's own room is the one door 6 opens into: the walk to the
    # leader's mat goes through it (the BFS re-plans over the grid the door's
    # own `setmetatile` rewrote).
    walk(g, *BLAINE_STAND, tries=900, item=item, avoid=False)
    return g.st()


def cinnabar_gym_leave(g, item=None, unseen=False):
    """The gym's own exit row ((24..26,23), a standing warp): the mat walked to
    and the press south — `leave_fuchsia_gym`'s shape, one gym later.  The
    door is a mat, not a lock: the SECRET KEY stays in the bag and the six
    quiz doors' own flags keep the way back in open (the map's OnLoad replays
    them).

    `unseen=True` hands the landing back **as it is** (M1059's m26): the
    island's own `MAP_SCRIPT_ON_FRAME_TABLE` row starts BILL's cutscene the
    moment the player is back on the street, and `step_off_warp` would page
    that scene's boxes on its way off the door — including its `MSGBOX_YESNO`,
    whose cursor sits on YES (the walk then sails to One Island on its own).
    A caller that wants the scene takes the tile and reads it."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "CinnabarIsland":
            return g.st() if unseen else step_off_warp(g)
        if m == "CinnabarIsland_PokemonCenter_1F":
            leave_center(g)
        elif m == "CinnabarIsland_Gym":
            if not unseen:
                step_off_warp(g)
            g.nav_to(25, 22, tries=600, item=item)
            g.face("down")
            g.d.press("down")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m25 cannot leave Cinnabar's gym from {g.pos()}")
    require(g.st()["map"] == "CinnabarIsland",
            f"the gym's own exit row never came: {g.pos()}")
    return g.st() if unseen else step_off_warp(g)


def blaine_battle(g, item=None, mark=None, boost=True, floor=0.6):
    """The leader's own mat: stand at (5,5), face north and press A — the
    cartridge's `trainerbattle_single` (BLAINE's four fire mons and the two
    HYPER POTIONs + FULL HEAL in his own bag) and then the victory script's
    chain (`FLAG_DEFEATED_BLAINE`, the badge, `setrespawn`, TM38).  Returns
    when the badge flag is up and the field is back.

    `boost` spends the bag's own X ATTACK on the fight's first turn (M1043's
    boss prelude): CHARIZARD's answers to four fire mons are its *neutral*
    moves — CUT (50) and SCRATCH (40); EMBER and METAL CLAW are both halved by
    the type chart — so the stages are what the fight is bought with.  M1062
    measured the rates off this leg's own protocol (`seg18` of
    `/tmp/m1061/parallel4`): GROWLITHE's own INTIMIDATE opens the fight at -1,
    where CUT hit its 98 HP for 47 (98 -> 51, the unboosted attempts), one X
    cancels the drop and the same CUT hit for 71 (98 -> 27), and the prelude
    therefore takes **two** uses while the hoard is deep (`n >= 5`, one per
    attempt after that — the fight is a race against BLAINE's four mons
    (98/90/106/141) and the two HYPER POTIONs in *his* bag).
    `style="physical"` rides to `best_move`: the stages are the Attack half of
    the split and CUT is the pick that spends them (the m20 rooms' own rule,
    M1061 §2.3).  `revive=True` is the boss rooms' second life (M1061 §2.4):
    the checkpoint's REVIVE was never spent before M1062 — a fallen lead left
    the fight to the L13..23 alternates, which is where every attempt ended.
    `follow_lead=True` is the bottles' own rule for this room: the lead levels
    up mid-fight (the first KO is enough), and the plain `lead_only` test then
    reads the bar as an alternate's and stops drinking — see `road_battle`'s
    own doc for the fresh measurement."""
    for _ in range(80):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if "FLAG_BADGE07_GET" in st["flags"]:
            break
        if g.in_battle_chain(st):
            if boost and g.bag_count("X_ATTACK") > 0:
                boost = False
                try:
                    boss_boost(g, item="X_ATTACK",
                               times=2 if g.bag_count("X_ATTACK") >= 5 else 1,
                               mark=mark)
                except Whiteout:
                    raise
                except AssertionError as e:
                    print(f"  [gym] the X ATTACK prelude did not land ({e}) "
                          f"— the fight goes in without it", flush=True)
                    for _ in range(12):
                        if not clear_prompts(g):
                            break
            road_battle(g, item=item, lead_only=True, style="physical",
                        revive=True, follow_lead=True, floor=floor)
            continue
        if clear_prompts(g):
            continue
        require(g.npc_at(*BLAINE) is not None,
                f"BLAINE is not on his own mat: {g.pos()}")
        walk(g, *BLAINE_STAND, tries=600, item=item, avoid=False)
        g.face("up")
        g.d.press("a")
        g.step(10)
    require("FLAG_BADGE07_GET" in g.st()["flags"],
            f"the VOLCANO BADGE never came: {g.pos()} "
            f"{[f for f in g.st()['flags'] if 'BADGE' in f]}")
    return page_scene(g)


CINNABAR_FISH_STAND = (5, 4)      # the island's north shore (the channel at (4,4))


def cinnabar_draw_ritual(g, item=None, mark=None, attempt=1):
    """The m25 ladder's own draw ritual (M1074): one to three rod casts at
    Cinnabar's north channel before a retry.

    This port seeds the battle RNG with a **constant**
    (`EncounterRng::new(0x1F2E3D4C)`, game.rs:14178) and advances it one step
    per draw, so a fight's dice are a function of *how many draws came before
    it* — the whole walk is deterministic (six captures of this tree agree
    bit for bit, `docs/regression-m1074/notes.md` §6.5) and, because the
    ladder's attempts are structurally identical, they replayed the same loss
    twenty-four times.  Fishing is the one draw the field itself offers without
    leaving the island (`Task_Fishing`'s own rolls, `roll_water` on any surf
    step): the cast count steps with the attempt, so every retry meets BLAINE
    on a different stream.  A hooked mon is run from (`road_flee`), which is
    more draws still."""
    # The cast count has to *differ* per attempt: measured off the checkpoint,
    # the fight wins about three shifts in eight (casts 0/1/12 won, 2/4/6/8/10
    # lost), but a short cycle would re-roll the same handful of states — the
    # ladder steps 3, 5, 7, … casts so every retry is a state of its own.
    for _ in range(2 * attempt + 1):
        walk(g, *CINNABAR_FISH_STAND, tries=900, item=item)
        g.face("left")
        cast_rod(g, "GOOD_ROD")
        if reel_in(g, mark):
            road_flee(g, item=item)
    print(f"  [gym] attempt {attempt}: the rod cast {2 * attempt + 1} time(s) "
          f"at the north channel", flush=True)


def m25_volcano_badge(g, ev, resume=None):
    """Cinnabar's own gym: the SECRET KEY's door, the six quizzes and BLAINE.

    It starts where m24 left the player (the mansion's B1F, (5,6), the SECRET
    KEY in the bag) and its two sub-boundaries are its own edges: the walk out
    and the island's kit (`m25a_out` — the B1F switch flipped back down, the
    (33,29) stair, 1F's front door, Cinnabar's Center and Mart), and the gym
    itself (`m25b_quiz` — the door unlocked by the key, the six quiz doors
    answered, at BLAINE's own mat).  The leader's fight is the leg's tail, past
    that edge: a player heals at the island's Center before the leader (the
    doors' own flags keep the way back in open), the bag's X ATTACK goes into
    the fight's first turn, and his four mons and the cartridge's own victory
    chain leave the player on his mat with the seventh badge and TM38."""
    trainers0 = g.st()["trainers"]

    def the_out():
        party_first_aid(g)
        mansion_leave(g, road_item(g), mark)
        cinnabar_center(g, road_item(g))
        # Cinnabar's shelf, not Fuchsia's: the bag this leg inherits has no
        # bottles left at all (the m24 phase spent them), so the gym's own kit
        # is bought here — two HYPER POTIONs for BLAINE's four fire mons and
        # the REVIVE the shelf keeps beside them; the ¥4072 the mansion's
        # SECRET KEY leaves behind pays for exactly that much.
        cinnabar_mart(g, super_potions=0, hyper_potions=3, revives=0,
                      item=road_item(g))
        st = g.st()
        require(st["map"] == "CinnabarIsland",
                f"off Cinnabar's own street: {g.pos()}")
        require(any(m["hp"] > 0 for m in st["party"]),
                f"the party never came back: {st['party']}")
        print(f"  [gym] Cinnabar's own kit: money {st['money']}, bag "
              f"{st['bag'][-5:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
              flush=True)
        at_boundary(g, "m25a_out")

    def the_quiz():
        item = road_item(g)
        cinnabar_gym_enter(g, item, mark)
        cinnabar_gym_quizzes(g, item, mark)
        st = g.st()
        require(st["map"] == "CinnabarIsland_Gym"
                and (st["x"], st["y"]) == BLAINE_STAND,
                f"BLAINE's own doorway never came: {g.pos()}")
        print(f"  [gym] the six quiz doors open: trainers "
              f"{trainers0} -> {st['trainers']}, bag {st['bag'][-4:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
              flush=True)
        at_boundary(g, "m25b_quiz")

    parts = [("m25a_out", the_out), ("m25b_quiz", the_quiz)]
    # M1060: BLAINE is a dice fight too (see m23's note).  M1074: 12 -> 24 —
    # take-6's capture measured the room's own failure shape: the ladder's
    # *first* ~5 attempts have the gym's prize money behind them (the quiz
    # doors hand ~¥3000 over on the way in) and the bottles `cinnabar_restock`
    # buys, but every whiteout pays the **whole purse** (`whiteout_money_loss`
    # caps at the wallet), so from about attempt 6 the bag and the counter are
    # both empty and the rest come in bare.  A bare attempt is still a real
    # roll — the wake-up heals the party to full — so the room's answer is
    # simply more of them: take-6 spent all 12 and ran out.  (The alternative
    # — funding the room — has no source on Cinnabar: X items are Celadon's
    # shelf and this leg's route never sees Celadon.)
    attempts = 24
    for attempt in range(1, attempts + 1):
        try:
            mark = g.whiteouts
            for part in leg_parts(resume, parts, "m25_volcano_badge"):
                part()
                if g.whiteouts > mark:
                    raise Whiteout(g.last_whiteout)
            # The tail: out of the gym and the island's Center first (the six
            # doors stay open — their flags are the map's own OnLoad), then the
            # trip's own top-up — a segment that booted past `m25a_out` never
            # ran `the_out`'s mart visit, and each whiteout pays the whole
            # purse, so without this the fight is entered on the checkpoint's
            # own bottles only (M1062's whole lesson) — and then back in to the
            # leader with the bag's X ATTACK and the bottles.
            item = road_item(g)
            cinnabar_gym_leave(g, item)
            if attempt > 1:
                cinnabar_draw_ritual(g, item, mark, attempt)
            cinnabar_center(g, item)
            cinnabar_restock(g, item)
            item = road_item(g)
            # M1074: the attempts are otherwise structurally identical, and a
            # battle's own dice here ride the input/frame stream (capture9
            # replayed the same loss 24 times, while a fresh segment from the
            # same checkpoint won on its first try).  A player does not walk
            # the same line twice either: idle a few more frames at the door on
            # each later attempt, which is what moves the fight onto a new
            # stream.
            cinnabar_gym_enter(g, item, mark)
            # M1074: the fight is won at the brink (the leg's own probes end
            # with the lead on 0 HP), so the ladder drinks *earlier* on the
            # later attempts — and, because every attempt otherwise replays the
            # same draws, the changed drinking turns are also what moves this
            # battle onto a different stream.
            # 0.6 is the measured win 0.85 is a measured *loss* from the same
            # checkpoint, so the ladder steps mildly: a little earlier each
            # block of attempts.
            floor = 0.6 if attempt <= 2 else (0.65 if attempt <= 10 else 0.7)
            blaine_battle(g, item, mark, floor=floor)
            break
        except (Whiteout, Replan) as e:
            if attempt == attempts:
                raise
            print(f"  [gym] attempt {attempt}/{attempts}: {e} — back onto the "
                  f"road", flush=True)
            if resume is not None:
                edge = boundary_index(resume)
                for sid, fn in parts:
                    if boundary_index(sid) > edge:
                        break
                    try:
                        fn()
                    except (Whiteout, Replan) as skip:
                        print(f"  [gym] {sid} is already behind the party: "
                              f"{skip}", flush=True)
                        break
    st = g.st()
    require(st["map"] == "CinnabarIsland_Gym", f"the gym's own floor: {g.pos()}")
    require("FLAG_DEFEATED_BLAINE" in st["flags"],
            f"BLAINE's own defeat flag: "
            f"{[f for f in st['flags'] if 'BLAINE' in f]}")
    require("FLAG_BADGE07_GET" in st["flags"], "FLAG_BADGE07_GET (Volcano Badge)")
    require("FLAG_GOT_TM38_FROM_BLAINE" in st["flags"],
            f"the TM38 hand-over's own flag: "
            f"{[f for f in st['flags'] if 'TM38' in f]}")
    require(g.bag_count("TM38") == 1, f"TM38 in the bag: {st['bag']}")
    beaten = g.cmd(cmd="get_flags")["defeated_trainers"]
    require("LEADER_BLAINE" in beaten,
            f"BLAINE is not among the beaten trainers: {beaten}")
    for quiz, _, _ in CINNABAR_QUIZ_STANDS:
        require(f"FLAG_CINNABAR_GYM_QUIZ_{quiz}" in st["flags"],
                f"quiz {quiz}'s door flag: "
                f"{[f for f in st['flags'] if 'CINNABAR_GYM' in f]}")
    require("BURGLAR_QUINN" in beaten,
            f"the wrong answer's own trainer was really fought: {beaten}")
    require("FLAG_HIDE_CINNABAR_BILL" not in st["flags"],
            "the victory script clears BILL's hide flag (he is on the island)")
    require("FLAG_BADGE06_GET" in st["flags"], "the Marsh Badge still stands")
    # Six were in the bag (BADGE01..06); VOLCANO is the seventh.
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 7,
            f"seven badges: {[f for f in st['flags'] if 'BADGE' in f]}")
    require(g.bag_count("SECRET_KEY") == 1,
            f"the SECRET KEY stays in the bag: {st['bag'][-6:]}")
    require(st["trainers"] > trainers0,
            f"the gym's own trainers were really fought ({trainers0} -> "
            f"{st['trainers']})")
    print(f"  [gym] the VOLCANO BADGE: money {st['money']}, bag "
          f"{st['bag'][-5:]}, trainers {st['trainers']}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    ev("m25", st)


# ── M1059: Viridian's own gym (the ArrowPad room, the eighth badge) ─────
#
# Two maps carry m26: the road home and the last gym.  The road is the
# **land** one — Cinnabar's north channel (`Route21_South`'s map connection,
# the water at x=2..4 of Cinnabar's own row 0) surfed north through Route 21's
# two halves to Pallet Town, then Route 1 back to Viridian.  The ferry the
# work order asked about does not exist for this trip: Cinnabar's own harbor
# object (`LOCALID_CINNABAR_SEAGALLOP`) is BILL's One Island boat, and the
# script that owns it (`CinnabarIsland_EventScript_SailToOneIsland`) only ever
# sails to One Island (`setvar VAR_0x8006, SEAGALLOP_ONE_ISLAND`) — there is no
# route to Viridian or Vermilion from Cinnabar at all.  The boat's *scene* is
# on the way, though, and cannot be skipped: BLAINE's victory script sets
# `VAR_MAP_SCENE_CINNABAR_ISLAND = 1` and clears `FLAG_HIDE_CINNABAR_BILL`, and
# the island's own `MAP_SCRIPT_ON_FRAME_TABLE` row runs
# `CinnabarIsland_EventScript_BillScene` the moment the player steps back onto
# the island (scripts.inc:15-16, :44-51).  The leg takes the scene's "no"
# branch (the player has a gym to beat): BILL walks into the Poké Center and
# `VAR_MAP_SCENE_CINNABAR_ISLAND` becomes 2, which is the state the island
# opens with from then on (his Center scene is the post-game Sevii trip).
#
# Viridian's gym is the ArrowPad room: one floor of `MB_SPIN_*` tiles
# (`data/layouts/ViridianCity_Gym`, the same tileset family as the Rocket
# Hideout's) and eight trainers whose sight cones own the only lanes.  Its
# door is Viridian's own coord event (map.json: `(36,11)`,
# `VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR == 0` ->
# `ViridianCity_EventScript_GymDoorLocked`), and the var is armed by the map's
# `OnTransition` row (`…_TryUnlockGym`, scripts.inc:10, :29-37): the door
# opens once badges **2..7** stand — BADGE01 is deliberately not asked for,
# the one badge check in Kanto that skips the Boulder Badge.  By m26 all seven
# stand, so the door is already unlocked and this leg walks through it.
#
# The lane itself (scripts.inc's objects + the layout's metatiles, both read
# tile by tile in docs/regression-m1059/notes.md §3): the entrance row's two
# ArrowPads sling the player west, the right-hand wall lane runs north to the
# middle room, and the only way to the leader's room is the x=10 column off
# row 6 — BLACK BELT TAKASHI's own watch (`(10,2)` facing down, sight 3, so
# (10,3)..(10,5) are his).  He walks up to the player who trips his eyes
# (`TrainerApproachPlayer`, src/trainer_see.c:246-253, and
# `TrainerSeeFunc_PrepareToEngage`'s `OverrideTemplateCoordsForObjectEvent`
# parks him where he stopped), which is what makes him the room's own gate:
# beaten, he stands at (10,4) and blocks the column, but the tile he *left*
# (`(10,2)`, the row-2 corridor's own seat) is what the long way round uses —
# back down to the entrance, up the right-hand ArrowPad at (19,14) to the top
# of the room, west along the ArrowPad at (19,2) (`MB_SPIN_LEFT`, whose stop
# tile is the (11,2) `MB_STOP_SPINNING`), and then west along row 2 through
# the vacated (10,2), the x=7 column down, row 6 west and up into GIOVANNI's
# room.  That is the route the room was built around (`readable in the pads'
# stop tiles alone), and the leg walks it: the ArrowPads' own chain is one
# forced step per tile in the port (see §4 of the notes for the ROM's longer
# ride and what the port does instead).
VIRIDIAN_CENTER_DOOR = (26, 26)          # the Center's own warp, from below
VIRIDIAN_MART_DOOR = (36, 19)            # the Mart's own warp, from below
VIRIDIAN_GYM_DOOR = (36, 10)             # the gym's warp (the locked doorstep)
VIRIDIAN_GYM_STAND = (36, 11)            # ...and the tile that faces it
GIOVANNI = (2, 2)                        # the leader's own mat
GIOVANNI_STAND = (2, 3)                  # ...faced from its south tile
# The lane in: entrance mat -> the right-hand wall -> the middle room -> the
# x=15/16 gap up to row 7 -> row 6 west -> the x=10 column's foot.
VIRIDIAN_GYM_IN = [
    (17, 21), (17, 15), (16, 15), (15, 15), (14, 15), (14, 14), (13, 13),
    (13, 10), (15, 10), (15, 6), (12, 6), (12, 7), (10, 7), (10, 6),
]
VIRIDIAN_GYM_SIGHT = (10, 5)             # the tile TAKASHI's eyes cover
VIRIDIAN_GYM_COLUMN = (10, 3)            # the column's top, beside his seat
# The long way round after he has moved: back down the lane, out to the
# entrance row and up the right-hand wall's own ArrowPad.
VIRIDIAN_GYM_BACK = [
    (10, 7), (12, 7), (12, 6), (15, 6), (15, 10), (13, 10), (13, 13),
    (14, 14), (14, 21), (19, 21), (19, 15),
]
VIRIDIAN_GYM_PAD_UP = (19, 14)           # MB_SPIN_UP: the ride to (19,3)
VIRIDIAN_GYM_PAD_ROW2 = (19, 2)          # MB_SPIN_LEFT: the ride to (11,2)
# ...and the row-2 walk behind him, the x=7 column and the room.
VIRIDIAN_GYM_ROW2 = [
    (11, 2), (9, 2), (7, 2), (7, 3), (7, 6), (1, 6), (1, 3), GIOVANNI_STAND,
]
# The same room reached *from the column's own top*: with TAKASHI beaten and
# back on his map-data seat (10,2) — a fresh map load, i.e. a ladder pass that
# re-enters the gym after a whiteout — the column's (10,3)..(10,7) are free,
# so row 3's corridor west is the lane (no row-2 detour: the seat itself is
# occupied again).
VIRIDIAN_GYM_BEHIND = [
    (10, 3), (9, 3), (7, 3), (7, 6), (1, 6), (1, 3), GIOVANNI_STAND,
]
ROUTE21_SURF_LEAD = (3, 1)               # Cinnabar's channel, above the shore
ROUTE21_SOUTH_NORTH = (3, 1)             # Route 21 South's own north gate
ROUTE21_NORTH_GATE = (8, 1)              # Route 21 North's gate to Pallet's sea
PALLET_SHORE = (8, 10)                   # ...where the sea meets Pallet's grass
PALLET_NORTH = (12, 2)                   # Pallet's own Route 1 exit
ROUTE1_NORTH = (11, 2)                   # Route 1's gate to Viridian


def bill_island_scene(g, item=None):
    """BILL's Cinnabar Island scene, answered **no**.

    The scene is the island's own `MAP_SCRIPT_ON_FRAME_TABLE` row, so it
    starts by itself the moment the player is back on the island with
    `VAR_MAP_SCENE_CINNABAR_ISLAND == 1` (BLAINE's victory script left it
    there).  It is a `lockall` cutscene: the "!" beat, BILL's walk-up, two
    boxes, the `MSGBOX_YESNO` ("Do you feel like coming with me?") and one of
    two branches.  The player's answer here is NO — the boat only goes to One
    Island (`CinnabarIsland_EventScript_SailToOneIsland`'s own
    `SEAGALLOP_ONE_ISLAND`) and the Earth Badge is the errand; the decline
    branch walks BILL into the Poké Center (`…_BillExitToPokeCenter`), clears
    `FLAG_HIDE_CINNABAR_POKECENTER_BILL` and leaves
    `VAR_MAP_SCENE_CINNABAR_ISLAND = 2`, which is the island's steady state
    from then on.  Returns the boxes it saw, for the caller's own assertion.

    A ladder pass that comes back here with the scene already played (the
    whiteout wake-up puts the party on Viridian's own street, so this is the
    first pass' own state) finds the field quiet and walks on: the row only
    fires while the var reads 1."""
    for _ in range(8):
        st = g.st()
        if st["map"] == "CinnabarIsland":
            break
        if st["map"] == "CinnabarIsland_PokemonCenter_1F":
            leave_center(g)
            continue
        require(st["map"] == "CinnabarIsland_Gym",
                f"m26 cannot reach Cinnabar's street from {g.pos()}")
        cinnabar_gym_leave(g, item, unseen=True)
    require(g.st()["map"] == "CinnabarIsland",
            f"the island's own street never came: {g.pos()}")
    # The row starts the scene a few frames after the landing: give it its
    # beat, then read it.  A pass whose earlier attempt already answered it
    # has no scene to read (the decline left the var at 2).
    started = False
    for _ in range(30):
        st = g.st()
        if st["locked"] or st["script"]:
            started = True
            break
        g.step(10)
    if not started:
        print(f"  [island] BILL's own scene is already played — "
              f"{g.pos()}", flush=True)
        return ""
    texts = []
    for _ in range(600):
        st = g.st()
        for t in st.get("dtext") or []:
            if t not in texts:
                texts.append(t)
        # The scene's own end: the island is the player's again, no lock, no
        # script, and every box it opened has been read.
        if (st["mode"] == "overworld" and not st["locked"]
                and not st["script"] and texts):
            break
        if st.get("dchoice_live"):
            # One ISLAND? -> NO is the second row (`MSGBOX_YESNO`'s grid:
            # YES on top, NO below).
            for _ in range(6):
                cur = g.st().get("dchoice_cursor", 0)
                if cur == 1:
                    break
                g.d.press("down" if cur < 1 else "up")
                g.step(6)
            g.d.press("a")
            g.step(10)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        g.step(6)
    text = " ".join(" ".join(texts).split())
    require(g.st()["map"] == "CinnabarIsland",
            f"BILL's scene was answered YES — the boat sailed to One Island: "
            f"{g.pos()}")
    require("too busy" in text,
            f"BILL's own scene never took its decline branch: {text[:160]!r}")
    require("FLAG_HIDE_CINNABAR_POKECENTER_BILL" not in g.st()["flags"],
            "the decline walks BILL into the Poké Center "
            "(clearflag FLAG_HIDE_CINNABAR_POKECENTER_BILL)")
    print(f"  [island] BILL's own scene: {len(texts)} boxes, declined — "
          f"{g.pos()}", flush=True)
    return text


def route21_cross(g, item=None, mark=None):
    """Cinnabar's north channel north: the land road home.

    The island's own sea at (2..4, 0..4) is the `Route21_South` connection's
    water (Cinnabar's map.json: `{map: MAP_ROUTE21_SOUTH, direction: up}`), so
    the crossing is a surf and then a plain edge walk: Route 21 South's whole
    length (its own north gate is the (2..4, 0) water), Route 21 North's, and
    Pallet Town's south sea at (7..10, 17..19).  The water is the ROM's — a
    surfer walks it; the land parts are the walking lanes."""
    for _ in range(20):
        st = g.st()
        m = st["map"]
        if m == "PalletTown":
            return st
        if m == "CinnabarIsland_PokemonCenter_1F":
            leave_center(g)
        elif m == "CinnabarIsland":
            walk(g, 5, 4, tries=900, item=item)
            surf_water(g, facing="left")
            walk(g, *ROUTE21_SURF_LEAD, tries=900, item=item, water=True,
                 elev_aware=True)
            walk_to_map(g, "up", "Route21_South", presses=12, item=item)
        elif m == "Route21_South":
            walk(g, *ROUTE21_SOUTH_NORTH, tries=1600, item=item, water=True,
                 elev_aware=True)
            walk_to_map(g, "up", "Route21_North", presses=10, item=item)
        elif m == "Route21_North":
            # (8,1) is the gate: Route 21 North's own row 0 is water at
            # x=7..10 only, and Pallet's (7..10, 19) is that sea.
            walk(g, *ROUTE21_NORTH_GATE, tries=2400, item=item, water=True,
                 elev_aware=True)
            walk_to_map(g, "up", "PalletTown", presses=10, item=item)
        else:
            raise Replan(f"m26 cannot reach Pallet Town from {g.pos()}")
    require(g.st()["map"] == "PalletTown",
            f"Pallet Town's own shore never came: {g.pos()}")
    return step_off_warp(g)


def pallet_to_viridian(g, item=None, mark=None):
    """Pallet Town's grass and Route 1's lane: the sea's shore to Viridian's
    own street (Route 1's north edge lands at Viridian (23,39)).  Idempotent
    — a resumed route walks on from wherever the player stands."""
    for _ in range(20):
        st = g.st()
        m = st["map"]
        if m == "ViridianCity":
            return step_off_warp(g)
        if m == "ViridianCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "PalletTown":
            walk(g, *PALLET_SHORE, tries=1200, item=item, water=True,
                 elev_aware=True)
            walk(g, *PALLET_NORTH, tries=900, item=item, elev_aware=True)
            walk_to_map(g, "up", "Route1", presses=10, item=item)
        elif m == "Route1":
            walk(g, *ROUTE1_NORTH, tries=2000, item=item, elev_aware=True)
            walk_to_map(g, "up", "ViridianCity", presses=10, item=item)
        else:
            raise Replan(f"m26 cannot reach Viridian City from {g.pos()}")
    require(g.st()["map"] == "ViridianCity",
            f"Viridian's own street never came: {g.pos()}")
    return step_off_warp(g)


def viridian_center(g, item=None):
    """Viridian's own Center (door (26,26)): the heal the gym's lane wants."""
    st = g.st()
    if st["map"] in ("ViridianCity", "ViridianCity_PokemonCenter_1F"):
        heal_at_center(g, VIRIDIAN_CENTER_DOOR, "up",
                       "ViridianCity_PokemonCenter_1F", stand=(7, 4))
        leave_center(g)
    return g.st()


def viridian_mart(g, potions=0, antidotes=0, item=None, balls=0, sell=()):
    """Viridian's own shelf (door (36,19), the clerk behind the (2,3)
    counter).  It is the *early* stock — POKé BALL, POTION, ANTIDOTE,
    PARALYZE HEAL (`ViridianCity_Mart_Items`, scripts.inc:65-70) — because the
    city's shop never grew with the story: the bottles the eighth badge is
    won with are bought on Cinnabar before the crossing.  Only what is missing
    is bought, so a resumed leg walks the counter once.  The layout is every
    Mart's (`LAYOUT_MART`): in at (4,7), the counter's own row faced from
    (2,5), out again down the (4,6) mat."""
    for _ in range(10):
        st = g.st()
        m = st["map"]
        if m == "ViridianCity_Mart":
            break
        if m == "ViridianCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "ViridianCity":
            walk(g, VIRIDIAN_MART_DOOR[0], VIRIDIAN_MART_DOOR[1] + 1,
                 tries=900, item=item)
            g.face("up")
            g.d.press("up")
            g.step(20)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m26 cannot reach Viridian's Mart from {g.pos()}")
    require(g.st()["map"] == "ViridianCity_Mart",
            f"Viridian's own shelf never came: {g.pos()}")
    wants = [(name, want) for name, want in (("POTION", potions),
                                             ("ANTIDOTE", antidotes),
                                             ("POKE_BALL", balls))
             if want > g.bag_count(name)]
    pending = [name for name in sell if g.bag_count(name)]
    if wants or pending:
        g.nav_to(2, 5, tries=60)
        g.face("up")
        g.d.press("a")
        g.step(8)
        g.wait("shop_open", 600)
        for name in pending:
            paid = g.shop_sell(name, qty=sell[name])
            print(f"  [mart] the counter paid ¥{paid} for {name}: money "
                  f"{g.st()['money']}", flush=True)
        for name, want in wants:
            # The how-many dial is walked one step at a time (`shop_buy`),
            # so a big buy is asked for in 60s rather than one run of 200.
            while g.bag_count(name) < want:
                n = min(want - g.bag_count(name),
                        g.st()["money"] // item_price(name), 60)
                if n <= 0:
                    break
                g.shop_buy(name, qty=n)
        for _ in range(8):
            if g.st()["mode"] == "overworld":
                break
            if g.st()["mode"] == "dialog":
                g.interact()
            else:
                g.d.press("b")
                g.step(6)
        require(g.st()["mode"] == "overworld",
                f"still at Viridian's counter: {g.st()['mode']}")
    g.nav_to(4, 6, tries=60)
    g.face("down")
    g.d.press("down")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "ViridianCity",
            f"Viridian's Mart door never gave the street back: {g.pos()}")
    return g.st()


def viridian_gym_enter(g, item=None, mark=None):
    """Viridian's street to the gym's own floor: the door at (36,10) walked
    into from (36,11).  The doorstep is a coord event, but with badges 2..7 in
    hand the map's own `OnTransition` has pushed
    `VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR` to 1 and the row never fires
    (`ViridianCity/scripts.inc:10, :29-37` — the one badge gate in Kanto that
    does *not* ask for BADGE01).  The landing is the warp row (16..18,22), the
    middle tile of which is the ArrowPad exit; it is stepped off
    (`step_off_warp`: a standing tile is not a tile to stand on)."""
    for _ in range(12):
        st = g.st()
        m = st["map"]
        if m == "ViridianCity_Gym":
            return step_off_warp(g)
        if m == "ViridianCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "ViridianCity":
            walk(g, *VIRIDIAN_GYM_STAND, tries=1200, item=item)
            g.face("up")
            g.d.press("up")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m26 cannot reach Viridian's gym from {g.pos()}")
    require(g.st()["map"] == "ViridianCity_Gym",
            f"the gym's own door never came: {g.pos()}")
    return step_off_warp(g)


def viridian_lane(g, route, item=None, mark=None):
    """Walk one of the gym's own lanes (`VIRIDIAN_GYM_*`'s waypoint rows),
    fighting whatever the lanes' sight cones hand over.

    `avoid=False`: the gym's cones are the room — the walk goes *through*
    them on purpose (TAKASHI's column, WARREN's row) instead of stepping
    around them, which is what vacates the row-2 seat the long way round
    needs.  A battle interrupts the hop: `road_battle` plays it out and the
    next waypoint re-plans from wherever the fight left the player."""
    for wp in route:
        s = g.nav_to(*wp, tries=60, item=None, fight=False)
        while g.in_battle_chain(s) or g.st()["mode"] in ("sight", "trainer_intro"):
            if not g.in_battle_chain(s):
                g.wait("battle", 600, must=False)
                s = g.st()
                if not g.in_battle_chain(s):
                    break
            if mark is not None and g.whiteouts > mark:
                raise Whiteout(g.last_whiteout)
            print(f"  [gym] a lane's own trainer at {g.pos()}", flush=True)
            road_battle(g, item=item, floor=0.6)
            s = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
    return g.st()


def viridian_takashi(g, item=None, mark=None):
    """BLACK BELT TAKASHI's own watch, the gym's one forced fight.

    He stands on row 2 at (10,2) facing down with sight 3, so the x=10
    column's (10,3)..(10,5) are his eyes and the column is the only way into
    the leader's half of the room.  The walk up it trips his sight
    (`CheckForTrainersWantingBattle` -> `CheckTrainer`,
    src/trainer_see.c:105-120), he walks down to the tile next to the player
    (`TrainerApproachPlayer(approachDistance - 1)`, :246-253) and the fight
    starts; `TrainerSeeFunc_PrepareToEngage`'s `OverrideTemplateCoords…`
    (:2628-2638) is what parks him at (10,4) afterwards — the proof below is
    that tile, read back off the NPC snapshot.  Returns his new tile."""
    walk(g, 10, 7, tries=900, item=item, avoid=False)
    walk(g, *VIRIDIAN_GYM_SIGHT, tries=900, item=item, avoid=False)
    for _ in range(60):
        st = g.st()
        if g.in_battle_chain(st):
            break
        if st["mode"] in ("sight", "trainer_intro"):
            g.step(20)
            continue
        if (st["x"], st["y"]) != VIRIDIAN_GYM_SIGHT or st["script"]:
            g.step(10)
            continue
        break
    for _ in range(20):
        st = g.st()
        if g.in_battle_chain(st):
            road_battle(g, item=item, floor=0.6)
            continue
        if st["script"] or st["locked"]:
            g.step(10)
            continue
        break
    if mark is not None and g.whiteouts > mark:
        raise Whiteout(g.last_whiteout)
    beaten = g.cmd(cmd="get_flags")["defeated_trainers"]
    require("BLACK_BELT_TAKASHI" in beaten,
            f"the column's own watch never fought: {beaten[-4:]}")
    tile = None
    for n in g.d.npcs():
        if n.get("trainer") == "BLACK_BELT_TAKASHI":
            tile = (n["x"], n["y"])
    require(tile is not None,
            f"TAKASHI left the room instead of stopping beside the player: "
            f"{g.pos()}")
    require(tile != (10, 2),
            f"TAKASHI never walked off his own seat (10,2): the row-2 way "
            f"round would stay shut — he is at {tile}")
    print(f"  [gym] TAKASHI's own watch: he stands at {tile} now, the "
          f"column's (10,4) is his — row 2's seat is open", flush=True)
    return tile


def viridian_pads(g, item=None, mark=None):
    """The long way round: the entrance's own right-hand ArrowPad up, the
    row-2 ArrowPad west, and the row-2 corridor behind the man.

    (19,14) is `MB_SPIN_UP` and (19,2) is `MB_SPIN_LEFT`; their stop tiles
    are (19,3) and (11,2) (`MB_STOP_SPINNING`), which is the room's own
    signposting — a ride that ended anywhere else would leave the stop tiles
    with nothing to stop.  The port takes one forced step per pad (see the
    notes' §4): the walk below rides one tile and *walks* the rest, which the
    closed-loop `nav_to` does on its own — both behaviours land the player on
    the same tile, so the lane reads the same either way."""
    walk(g, 19, 15, tries=1200, item=item, avoid=False)
    # the pad itself: the press is the step in, the ride is the port's
    g.face("up")
    g.d.press("up")
    for _ in range(30):
        g.step(6)
        st = g.st()
        if not st["moving"] and not g.in_battle_chain(st) and \
                (st["x"], st["y"]) != (19, 15):
            break
    walk(g, 19, 3, tries=600, item=item, avoid=False)
    require((g.st()["x"], g.st()["y"]) == (19, 3),
            f"the top of the right-hand pad never came: {g.pos()}")
    walk(g, *VIRIDIAN_GYM_PAD_ROW2, tries=600, item=item, avoid=False)
    # the ride west (one tile in the port, the stop tile in the ROM): the
    # lane's own way on is the row-2 walk either way
    if (g.st()["x"], g.st()["y"]) == (19, 2):
        g.face("left")
        g.d.press("left")
        for _ in range(30):
            g.step(6)
            st = g.st()
            if not st["moving"] and not g.in_battle_chain(st):
                break
    viridian_lane(g, VIRIDIAN_GYM_ROW2, item, mark)
    return g.st()


def viridian_gym_to_giovanni(g, item=None, mark=None):
    """The gym's own lane, entrance to the leader's doorway.

    Two shapes, and which one is the right one is the room's own state read
    off TAKASHI: while he is still on his seat the lane has to fight him (the
    only way in is his column), and afterwards he is standing *in* it, so the
    way on is the pads and row 2 (`VIRIDIAN_GYM_PAD_*`).  A ladder pass (a
    whiteout put the party back on the street) re-enters the room with him
    already beaten and standing on his own map-data seat (10,2) again — the
    port re-spawns the room's objects per map load, the ROM keeps his moved
    template (see the notes §4.2) — and then his sight is off
    (`GetTrainerFlagFromScriptPointer` skips the beaten), so the column walks
    straight past him to (10,3) and row 3's corridor west is the lane
    (`VIRIDIAN_GYM_BEHIND`)."""
    beaten = ("BLACK_BELT_TAKASHI"
              in g.cmd(cmd="get_flags")["defeated_trainers"])
    viridian_lane(g, VIRIDIAN_GYM_IN, item, mark)
    if not beaten:
        viridian_takashi(g, item, mark)
        # his own tile is the column's (10,4) now: back down the lane
        viridian_lane(g, VIRIDIAN_GYM_BACK, item, mark)
        viridian_pads(g, item, mark)
    else:
        walk(g, *VIRIDIAN_GYM_COLUMN, tries=900, item=item, avoid=False)
        viridian_lane(g, VIRIDIAN_GYM_BEHIND, item, mark)
    st = g.st()
    require(st["map"] == "ViridianCity_Gym"
            and (st["x"], st["y"]) == GIOVANNI_STAND,
            f"GIOVANNI's own doorway never came: {g.pos()}")
    return st


def giovanni_battle(g, item=None, mark=None):
    """The leader's own mat, faced from (2,3) — the cartridge's
    `trainerbattle_single` (`ViridianCity_Gym_EventScript_Giovanni`, NO_MUSIC)
    and then the victory script's chain: `DefeatedGiovanni` sets
    `FLAG_DEFEATED_LEADER_GIOVANNI`, `FLAG_BADGE08_GET`, the Route 22 scene var
    and the eight gym trainers' flags, then `goto GiveTM26` — the badge
    explanation, the TM26 hand-over and `FLAG_GOT_TM26_FROM_GIOVANNI` all run
    as the *defeat script's* own boxes, straight after the battle.  The
    victory script's tail is the `goto_if_unset FLAG_GOT_TM26_FROM_GIOVANNI`
    re-entry (a player who talked to him again gets the box then), so the leg
    takes it as a second pass when the first one was interrupted.  Returns the
    texts of the whole scene."""
    texts = []
    for _ in range(160):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        for t in st.get("dtext") or []:
            if t not in texts:
                texts.append(t)
        if ("FLAG_BADGE08_GET" in st["flags"]
                and "FLAG_GOT_TM26_FROM_GIOVANNI" in st["flags"]
                and not st["script"] and not st["locked"]
                and st["mode"] == "overworld"):
            break
        if g.in_battle_chain(st):
            road_battle(g, item=item, floor=0.65, lead_only=True)
            continue
        if clear_prompts(g):
            continue
        if (st["x"], st["y"]) != GIOVANNI_STAND:
            want = g.npc_at(*GIOVANNI)
            require(want is not None,
                    f"GIOVANNI is not on his own mat: {g.pos()}")
            walk(g, *GIOVANNI_STAND, tries=900, item=item, avoid=False)
            continue
        if st["mode"] == "overworld" and not st["script"] and not st["locked"]:
            # the mat's own press: the cartridge's `trainerbattle_single`
            # (his four-move intro), or — once the badge is his but the TM26
            # box was cut short — the `goto_if_unset` re-entry's own box
            g.face("up")
            g.d.press("a")
            g.step(16)
            continue
        g.step(8)
    return " ".join(" ".join(texts).split())


def m26_earth_badge(g, ev, resume=None):
    """Viridian's own city and gym: the eighth badge — the EARTH BADGE.

    It starts where m25 left the player (Cinnabar's gym floor, the Volcano
    Badge and TM38 in hand) and its two sub-boundaries are its own edges: the
    road home (`m26a_viridian` — BILL's island scene answered no, the
    island's Center and Mart taken, Route 21's two halves surfed north and
    Route 1 walked: Viridian City, healed and restocked), and the gym's own
    lane (`m26b_gym` — the door unlocked by badges 2..7, the right-hand lane,
    the middle room, BLACK BELT TAKASHI's column and the long way round his
    vacated row-2 seat: GIOVANNI's own doorway).  The leader's fight is the
    leg's tail: five ground mons led by two RHYHORNs whose ROCK BLAST is four
    times against the party's own CHARIZARD, so the Cinnabar shelf's HYPER
    POTIONs are the leg's kit and the first turn's answer each time is
    METAL CLAW."""
    trainers0 = g.st()["trainers"]

    def the_road():
        if g.st()["map"].startswith("ViridianCity"):
            # A ladder pass whose whiteout put the party down at Viridian's
            # own Center (the leg's last heal point): the road home is behind
            # it — the heal and the restock below are the whole errand.  Step
            # out of the Center first: the gate below wants the *street*, and
            # a whiteout wakes the player inside it (M1059's second capture
            # died exactly here).
            print(f"  [gym] the road home is already walked ({g.pos()})",
                  flush=True)
            leave_center(g)
        else:
            bill_island_scene(g)
            st = g.st()
            require(st["map"] == "CinnabarIsland",
                    f"off Cinnabar's own street: {g.pos()}")
            require("FLAG_GOT_TM38_FROM_BLAINE" in st["flags"],
                    "the Volcano Badge's own TM flag stands")
            cinnabar_center(g, road_item(g))
            # the last shelf before the sea: Cinnabar's own stock (the top of
            # the range — HYPER POTION and REVIVE) is what the eighth badge's
            # five ground mons cost, and the room's own lane (WARREN +
            # TAKASHI) drinks from the same bag on the way in; Viridian's
            # counter never grew past POTIONs.  The player buys the shelf out:
            # the money the badge's own purse leaves behind pays for six.
            cinnabar_mart(g, super_potions=0, hyper_potions=6, revives=0,
                          item=road_item(g))
            st = g.st()
            require(st["money"] >= 0, f"the kit was paid for: {st['money']}")
            route21_cross(g, road_item(g), mark)
            pallet_to_viridian(g, road_item(g), mark)
        st = g.st()
        require(st["map"] == "ViridianCity",
                f"Viridian's own street: {g.pos()}")
        # the door's own gate: badges 2..7 unlock it (BADGE01 is not asked
        # for), which is the var the map's OnTransition moved on the way in
        require(all(f in st["flags"]
                    for f in ("FLAG_BADGE02_GET", "FLAG_BADGE03_GET",
                              "FLAG_BADGE04_GET", "FLAG_BADGE05_GET",
                              "FLAG_BADGE06_GET", "FLAG_BADGE07_GET")),
                f"the door's own six badges stand: "
                f"{[f for f in st['flags'] if 'BADGE' in f]}")
        viridian_center(g, road_item(g))
        viridian_mart(g, potions=3, antidotes=1, item=road_item(g))
        st = g.st()
        require(any(m["hp"] > 0 for m in st["party"]),
                f"the party never came back: {st['party']}")
        print(f"  [gym] Viridian's own kit: money {st['money']}, bag "
              f"{st['bag'][-5:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
              flush=True)
        at_boundary(g, "m26a_viridian")

    def the_gym():
        item = road_item(g)
        viridian_gym_enter(g, item, mark)
        viridian_gym_to_giovanni(g, item, mark)
        st = g.st()
        require(st["map"] == "ViridianCity_Gym"
                and (st["x"], st["y"]) == GIOVANNI_STAND,
                f"GIOVANNI's own doorway never came: {g.pos()}")
        require(g.npc_at(*GIOVANNI) is not None,
                "GIOVANNI is not on his own mat")
        print(f"  [gym] the lane walked: trainers {trainers0} -> "
              f"{st['trainers']}, bag {st['bag'][-4:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
              flush=True)
        at_boundary(g, "m26b_gym")

    parts = [("m26a_viridian", the_road), ("m26b_gym", the_gym)]
    attempts = 4
    for attempt in range(1, attempts + 1):
        try:
            mark = g.whiteouts
            for part in leg_parts(resume, parts, "m26_earth_badge"):
                part()
                if g.whiteouts > mark:
                    raise Whiteout(g.last_whiteout)
            # The tail: the leader himself, then the badge's own chain.
            item = road_item(g)
            giovanni_battle(g, item, mark)
            break
        except (Whiteout, Replan) as e:
            if attempt == attempts:
                raise
            print(f"  [gym] attempt {attempt}/{attempts}: {e} — back onto the "
                  f"road", flush=True)
            if resume is not None:
                edge = boundary_index(resume)
                for sid, fn in parts:
                    if boundary_index(sid) > edge:
                        break
                    try:
                        fn()
                    except (Whiteout, Replan) as skip:
                        print(f"  [gym] {sid} is already behind the party: "
                              f"{skip}", flush=True)
                        break
    st = g.st()
    require(st["map"] == "ViridianCity_Gym", f"the gym's own floor: {g.pos()}")
    require("FLAG_DEFEATED_LEADER_GIOVANNI" in st["flags"],
            f"GIOVANNI's own defeat flag: "
            f"{[f for f in st['flags'] if 'GIOVANNI' in f]}")
    require("FLAG_BADGE08_GET" in st["flags"], "FLAG_BADGE08_GET (Earth Badge)")
    require("FLAG_GOT_TM26_FROM_GIOVANNI" in st["flags"],
            f"the TM26 hand-over's own flag: "
            f"{[f for f in st['flags'] if 'TM26' in f]}")
    require(g.bag_count("TM26") == 1, f"TM26 in the bag: {st['bag']}")
    beaten = g.cmd(cmd="get_flags")["defeated_trainers"]
    require("LEADER_GIOVANNI" in beaten,
            f"GIOVANNI is not among the beaten trainers: {beaten[-4:]}")
    # The victory script's own tail: `set_gym_trainers 8`'s `settrainerflag`
    # rows (the Vs Seeker's bookkeeping, `sTrainerFlags`) fold into the port's
    # trainer count, and `DefeatedGiovanni`'s first `setflag` takes Kanto's
    # remaining rockets off the map.  `VAR_MAP_SCENE_ROUTE22`'s own 3 is the
    # room's third hand-over — the port keeps it in the var layer, which the
    # debug state does not carry; the Rust test
    # `viridian_gym_awards_the_earth_badge_and_opens_route22` pins it.
    require("FLAG_BADGE07_GET" in st["flags"], "the Volcano Badge still stands")
    # Seven were in the bag (BADGE01..07); EARTH is the eighth.
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 8,
            f"eight badges: {[f for f in st['flags'] if 'BADGE' in f]}")
    require(st["trainers"] > trainers0,
            f"the gym's own trainers were really fought ({trainers0} -> "
            f"{st['trainers']})")
    # The room's own aftermath: the rockets' hide flag (Kanto's misc rockets
    # are gone) and the leader's own exit (`removeobject` after the boxes).
    require("FLAG_HIDE_MISC_KANTO_ROCKETS" in st["flags"],
            "the rockets' own hide flag (DefeatedGiovanni's first setflag)")
    print(f"  [gym] the EARTH BADGE: money {st['money']}, bag "
          f"{st['bag'][-5:]}, trainers {st['trainers']}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    ev("m26", st)


# ── m27: the road home, the WARDEN's GOLD TEETH and HM04 (STRENGTH) ─────
#
# m26 left the player on GIOVANNI's mat with Kanto's eight badges; this leg
# pays a debt M1057 §8 recorded: the WARDEN's GOLD TEETH and the HM04 they buy
# — the field move Victory Road's boulders want.  The road back to Fuchsia is
# the **land** one (the work order's own suggestion; the ferry does not exist
# and neither does HM02 in this party's bag — the notes record both), walked
# south on the roads m06/m08/m09 and m22 already built: Viridian's north gate
# and Viridian Forest (`cross_forest`, m06's own walk), Pewter (its Center's
# heal), Route 3's zigzag and Mt Moon's east crossing (`to_mt_moon` + the
# three hops of m09 — B1F's west half is joined to the east one only through
# B2F, which is why the (22,18) stair is on the way), Route 4's one-way ledge
# into Cerulean (its Center healed, its Mart's shelf taken) and then the leg's
# own new road: Cerulean's south strip.  The (26,32) tree is the *shortcut*
# into it and `m13_cerulean_south_lane` — the burgled house's back-wall hole —
# is the way the retail route takes (the cut tree's tile is not needed at all;
# the notes record both), Route 5 runs south to its own gate house
# (`Route5_SouthEntrance`, `LAYOUT_SAFFRON_CITY_NORTH_SOUTH_ENTRANCE`) and
# Saffron City's north gate; Saffron's Center and `saffron_to_lavender` (m22's
# helper) put the player on Route 8 and in Lavender (Center + Mart), and
# `lavender_to_route12` + `route12_gate_bypass` + `road_to_fuchsia` walk
# Routes 12/13/14/15 down into Fuchsia exactly as m22's leg once did (the
# beast off its road since then).
#
# The Safari Zone is one ticket's worth of steps (¥500 = the 600 the counter's
# `try_enter_safari` hands over).  The walk in is m22's four-area road stopped
# one area early (`safari_to_west`: the CENTER area's long way east into EAST,
# north into NORTH and through its **western** mouth — the only mouth the
# GOLD TEETH's own corridor hangs off, `elev_aware` on every hop because the
# WEST area's plateau is ringed with cliffs) — and the ball itself is eleven
# steps down the mouth landing's own (31,y) lane: `SafariZone_West`'s (28,14),
# `SafariZone_West_EventScript_ItemGoldTeeth` (`finditem ITEM_GOLD_TEETH`,
# reference `data/scripts/item_ball_scripts.inc:213-215`), faced from (28,15).
# The walk out is `safari_leave` (m23's own, whose WEST branch is the same
# walk backwards): the whole round trip fits the 600 with the margin the
# notes' §3 measures, and a visit that does time out is still handed to the
# house by the port's `TimesUp` scene (M1054), so the teeth are in the bag
# either way.
#
# The WARDEN's house (`FuchsiaCity`'s (33,31)) is the leg's last room, and it
# holds **the closest legal boulder in the game**: `FuchsiaCity_WardensHouse`
# (11,6) is a `pushable_boulder` whose own nook — (11,5), the RARE CANDY ball
# — is entered *through* it.  Stand east of it at (12,6), arm STRENGTH from
# the party page (`pick_field_move` -> the port's `SetUpFieldMove` STRENGTH
# branch -> `EventScript_FldEffStrength` -> `FLAG_SYS_USE_STRENGTH`, the
# ROM's own gate for `TryPushBoulder`), and one press west walks the boulder
# to (10,6): the push is the ROM's one-tile scene (the player's 16-frame
# walk-in-place, the boulder's `MOVE_SPEED_SLOWER` step, the dust puff and
# `SE_M_STRENGTH`, ported in `try_push_boulder`/`finish_boulder_push`).  The
# Seafoam Islands' B1F/B2F boulders the work order recommended are *not on the
# map* in this save — Route 20's OnTransition reset (`ResetSeafoamBouldersFor-
# B3F/B4F`, the port's `SEAFOAM_RESET_*`, game.rs) has their `FLAG_HIDE_*` set,
# which is what M1055's crossing walked past; the nearest pair outside the
# house is 1F's (22,12)/(32,9), and the notes record both sites' measured
# state.  The nook's RARE CANDY is the leg's last proof that the way opened.
ROUTE5_GATE_STAND = (24, 31)             # the gate house's north door (24,32)
ROUTE5_GATE_AISLE = (4, 4)               # inside: the (4,1) landing's column
ROUTE5_GATE_OUT = (4, 8)                 # ...and the (4,9) door -> Saffron
PEWTER_CENTER_DOOR = (17, 25)
VERMILION_CENTER_DOOR = (15, 6)          # VermilionCity w? -> its Center
                                         # (m14's own `heal_at_center`)

MTMOON_1F_STAIR = (5, 6)                 # 1F -> B1F (m09's own first hop)
MTMOON_B1F_DOWN = (22, 18)               # B1F's west half -> B2F
MTMOON_B2F_UP = (5, 10)                  # B2F -> B1F's east half
MTMOON_B1F_OUT = (45, 4)                 # B1F's east half -> Route 4
ROUTE4_LEDGE = (76, 9)                   # Route 4's one-way hop to Cerulean
SAFARI_TEETH = (28, 14)                  # the GOLD TEETH's own ball
SAFARI_TEETH_STAND = (28, 15)            # ...faced from its south tile
FUCHSIA_WARDEN_STAND = (33, 32)          # FuchsiaCity w8 (33,31) -> the house
WARDEN = (3, 5)                          # the WARDEN himself
WARDEN_STAND = (3, 6)                    # ...faced from below
WARDEN_BOULDER = (11, 6)                 # the house's own pushable boulder
WARDEN_BOULDER_STAND = (12, 6)           # its east side (the push's own tile)
WARDEN_BOULDER_LAND = (10, 6)            # ...and where one push puts it
WARDEN_RARE_CANDY = (11, 5)              # the ball the boulder's nook hides


def leave_viridian_gym(g, item=None):
    """Viridian's own gym floor back to the city: the entrance row's (17,22)
    `MB_SOUTH_ARROW_WARP` mat — stand on the row above it, face down and press
    (the port's `arrow_warp_direction` fires the fade warp).  It is the same
    mat m26 walked in through, and the room's own trainers are behind the
    party, so the walk out is a plain BFS over the pads."""
    for _ in range(10):
        st = g.st()
        m = st["map"]
        if m == "ViridianCity":
            return step_off_warp(g)
        if m == "ViridianCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "ViridianCity_Gym":
            walk(g, 17, 21, tries=900, item=item, avoid=False)
            g.face("down")
            g.d.press("down")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m27 cannot leave Viridian's gym from {g.pos()}")
    require(g.st()["map"] == "ViridianCity",
            f"Viridian's own street never came: {g.pos()}")
    return step_off_warp(g)


def mt_moon_east_half(g):
    """m09's own read of the cave: B1F's two halves are joined **through B2F**,
    so a BFS that cannot reach the (45,5) door from where the player stands
    means the (22,18) stair down is the way across."""
    st = g.st()
    if st["map"] != "MtMoon_B1F":
        return True
    try:
        g.bfs(g.grid(), (st["x"], st["y"]), (45, 5), True, blocked=set())
    except AssertionError:
        return False
    return True


def mt_moon_east(g, item=None, mark=None):
    """Mt Moon's own east crossing, the way m09 built it: 1F's (5,6) stair down
    into B1F's west half, the (22,18) stair into B2F and the (5,10) stair back
    up into B1F's **east** half, then the (45,4) door out onto Route 4.  The
    DOME FOSSIL is m09's errand, already behind the party, so the fossil room
    is not on this walk."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "Route4":
            return st
        if m == "Route4_PokemonCenter_1F":
            leave_center(g)
        elif m == "MtMoon_1F":
            enter_warp(g, MTMOON_1F_STAIR, "up", expect_map="MtMoon_B1F",
                       item=item)
        elif m == "MtMoon_B1F":
            if mt_moon_east_half(g):
                enter_warp(g, MTMOON_B1F_OUT, "up", expect_map="Route4",
                           item=item)
            else:
                enter_warp(g, MTMOON_B1F_DOWN, "right", expect_map="MtMoon_B2F",
                           item=item)
        elif m == "MtMoon_B2F":
            enter_warp(g, MTMOON_B2F_UP, "up", expect_map="MtMoon_B1F",
                       item=item)
        else:
            raise Replan(f"m27 cannot cross Mt Moon from {g.pos()}")
    require(g.st()["map"] == "Route4",
            f"Mt Moon's east door never came: {g.pos()}")
    return g.st()


def route4_to_cerulean(g, item=None):
    """Route 4's own road east: the cave door's piece is joined to Cerulean's
    by the one-way ledge at (76,10) — stand at (76,9), press down, the jump
    carries two tiles (m09's own hop) — then the flat walk to the city's west
    edge.  Idempotent: a player already east of the ledge walks the last
    stretch alone."""
    for _ in range(6):
        st = g.st()
        m = st["map"]
        if m == "CeruleanCity":
            return step_off_warp(g)
        if m == "Route4_PokemonCenter_1F":
            leave_center(g)
        elif m == "Route4":
            try:
                g.nav_to(ROUTE4_LEDGE[0], ROUTE4_LEDGE[1], tries=200, item=item)
            except AssertionError:
                pass                    # already east of the ledge
            st = g.st()
            if (st["x"], st["y"]) == ROUTE4_LEDGE:
                g.face("down")
                g.d.press("down")
                g.step(36)
                g.wait("control_ready", 600, must=False)
                require(g.pos()[2] >= 11,
                        f"the ledge hop did not land: {g.pos()}")
            g.nav_to(106, 10, tries=300, item=item)
            walk_to_map(g, "right", "CeruleanCity", presses=10, item=item)
        else:
            raise Replan(f"m27 cannot reach Cerulean from {g.pos()}")
    require(g.st()["map"] == "CeruleanCity", f"Cerulean never came: {g.pos()}")
    return step_off_warp(g)


def the_land_road(g, item=None, mark=None):
    """The road home's first half: Viridian -> Pewter -> Route 3 -> Mt Moon ->
    Route 4 -> Cerulean, every hop an earlier leg's own helper (m06's
    `cross_forest`, m08/m09's `to_mt_moon` and cave hops) with the two Centers
    the walk wants (Pewter's and Cerulean's) on the way."""
    cross_forest(g)
    st = g.st()
    require(st["map"] == "PewterCity", f"the forest walk: {g.pos()}")
    heal_at_center(g, PEWTER_CENTER_DOOR, "up", "PewterCity_PokemonCenter_1F",
                   stand=(7, 4))
    leave_center(g)
    to_mt_moon(g, item)                    # Pewter -> Route 3 -> MtMoon_1F
    mt_moon_east(g, item, mark)            # the cave's own east crossing
    route4_to_cerulean(g, item)            # Route 4's ledge -> Cerulean
    cerulean_center(g)
    cerulean_mart(g, potions=6, balls=0, antidotes=1)
    st = g.st()
    print(f"  [road] Cerulean's own kit: money {st['money']}, bag "
          f"{st['bag'][-4:]}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    return st


def cerulean_to_route5(g, item=None, mark=None):
    """Cerulean's south strip onto Route 5, the way the retail route has it:
    `m13_cerulean_south_lane` — the burgled House2's door, its back-wall hole
    into the fenced yard, the x39/40 fence lane and the city's south strip
    (this is the tree the (26,32) tile holds: the cut is a shortcut, not the
    way, and this leg takes the house).  The seam press lands the player in
    Route 5's row 0; its own lane then runs south to the gate house."""
    m13_cerulean_south_lane(g)
    st = g.st()
    require(st["map"] == "Route5", f"Route 5 never came: {g.pos()}")
    return step_off_warp(g)


def route5_to_saffron(g, item=None, mark=None):
    """Route 5's own lane south to its gate house and Saffron's north gate:
    the house's north door (24,32) faced from (24,31), the (4,1) landing's
    column walked down to the door mat (4,9) and the warp into Saffron's own
    (34,5) — `LAYOUT_SAFFRON_CITY_NORTH_SOUTH_ENTRANCE`'s only two doors."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "SaffronCity":
            return step_off_warp(g)
        if m == "Route5":
            walk(g, *ROUTE5_GATE_STAND, tries=1600, item=item)
            g.face("down")
            g.d.press("down")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        elif m == "Route5_SouthEntrance":
            walk(g, *ROUTE5_GATE_AISLE, tries=400, item=item)
            walk(g, *ROUTE5_GATE_OUT, tries=400, item=item)
            page_scene(g)
            take_door(g, ROUTE5_GATE_OUT, "down", "SaffronCity", item=item)
        else:
            raise Replan(f"m27 cannot reach Saffron from {g.pos()}")
    require(g.st()["map"] == "SaffronCity",
            f"Saffron's own north gate never came: {g.pos()}")
    return step_off_warp(g)


def the_east_road(g, item=None, mark=None):
    """Saffron -> Lavender -> Fuchsia: the city's Center, `saffron_to_lavender`
    (m22's helper: Route 8's west gate and the road east), Lavender's own
    Center and Mart, and m22's own three Fuchsia hops (`lavender_to_route12`,
    `route12_gate_bypass`, `road_to_fuchsia`)."""
    saffron_center(g, item)
    st = g.st()
    require(st["map"] == "SaffronCity", f"the city's own Center: {g.pos()}")
    saffron_to_lavender(g, item)
    st = g.st()
    require(st["map"] == "LavenderTown", f"Lavender never came: {g.pos()}")
    lavender_mart(g, super_potions=4)
    heal_at_center(g, (6, 5), "up", "LavenderTown_PokemonCenter_1F",
                   stand=(7, 4), nurse_dir="up")
    lavender_to_route12(g, item)
    route12_gate_bypass(g, item)
    road_to_fuchsia(g, item)
    st = g.st()
    require(st["map"] == "FuchsiaCity", f"Fuchsia never came: {g.pos()}")
    return st


def safari_to_west(g, item=None, mark=None):
    """The Safari Zone's own walk from the ticket house's inner gate to the
    WEST area's mouth landing: m22's four-area road stopped one area early —
    the CENTER's east mouth (43,16), the EAST area's north mouth (8,10) and
    the NORTH area's **western** mouth (10,34)/(11,34) into WEST (30,5)/(31,5),
    which is the only mouth the GOLD TEETH's own corridor hangs off.  Every hop
    is `elev_aware` (the WEST area's plateau is ringed with the elevation-4
    cliffs M1050 taught the BFS)."""
    st = g.st()
    require(st["map"] == "SafariZone_Center", f"the zone's own CENTER: {g.pos()}")
    step_off_warp(g)
    walk(g, *SAFARI_EAST_STAND, tries=900, item=item, elev_aware=True)
    take_door(g, SAFARI_EAST_STAND, "right", "SafariZone_East", item=item,
              elev_aware=True)
    step_off_warp(g)
    walk(g, *SAFARI_NORTH_STAND, tries=1200, item=item, elev_aware=True)
    take_door(g, SAFARI_NORTH_STAND, "left", "SafariZone_North", item=item,
              elev_aware=True)
    step_off_warp(g)
    walk(g, *SAFARI_WEST_STAND, tries=1200, item=item, elev_aware=True)
    take_door(g, SAFARI_WEST_STAND, "down", "SafariZone_West", item=item,
              elev_aware=True)
    step_off_warp(g)
    return g.st()


def safari_teeth(g, item=None, mark=None):
    """The GOLD TEETH's own ball: the mouth landing's (31,y) lane eleven steps
    south — the plateau's west wall on the party's left — into the ball's
    corridor at (28,14), faced from (28,15) and paged through the ROM's own
    `finditem` scene (`Std_FindItem` -> `EventScript_PickUpItem`).  The ball's
    own object flag is what says it left the map."""
    st = g.st()
    require(st["map"] == "SafariZone_West", f"the WEST area: {g.pos()}")
    walk(g, *SAFARI_TEETH_STAND, tries=900, item=item, elev_aware=True)
    require(g.npc_at(*SAFARI_TEETH) is not None,
            f"the GOLD TEETH's ball is not at {SAFARI_TEETH}: {g.pos()}")
    take_item_ball(g, *SAFARI_TEETH, approach="up", item=item)
    require(g.bag_count("GOLD_TEETH") == 1,
            f"the GOLD TEETH never came: {g.st()['bag'][-6:]}")
    require("FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH" in g.st()["flags"],
            "the ball's own hide flag (the object left the map)")
    return g.st()


def warden_hm04(g, item=None, mark=None):
    """The WARDEN's own house: the GOLD TEETH handed over for HM04.

    He stands at (3,5) behind his counter row; the first box is the cartridge's
    own gibberish question (`FuchsiaCity_WardensHouse_Text_HifFuffHefifoo`,
    `MSGBOX_YESNO` — YES keeps the conversation going) and, with the teeth's
    ball flag up, the next press runs the hand-over: the fanfare, "The WARDEN
    popped in his teeth!", the `giveitem_msg` for HM04 and the exchange's own
    flags (`removeitem ITEM_GOLD_TEETH`).  The port's Warden is the hand-written
    routine the interaction dispatch owns (`game.rs`), so what stands here is
    its story flag `got_hm04` — the notes record the difference from the
    corpus script's `FLAG_GOT_HM04`."""
    for _ in range(8):
        st = g.st()
        m = st["map"]
        if m == "FuchsiaCity_WardensHouse":
            break
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "FuchsiaCity":
            take_door(g, FUCHSIA_WARDEN_STAND, "up",
                      "FuchsiaCity_WardensHouse", item=item)
        else:
            raise Replan(f"m27 cannot reach the WARDEN's house from {g.pos()}")
    require(g.st()["map"] == "FuchsiaCity_WardensHouse",
            f"the WARDEN's house never came: {g.pos()}")
    for _ in range(200):
        st = g.st()
        if g.bag_count("HM04"):
            break
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st.get("dchoice_live"):
            # MSGBOX_YESNO's grid: YES on top.  The answer does not matter to
            # the hand-over (the branch keys on the teeth's own flag), but a
            # player answers the question they were asked.
            for _ in range(6):
                cur = g.st().get("dchoice_cursor", 0)
                if cur == 0:
                    break
                g.d.press("up" if cur > 0 else "down")
                g.step(6)
            g.d.press("a")
            g.step(10)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if clear_prompts(g):
            continue
        if (st["x"], st["y"]) != WARDEN_STAND:
            walk(g, *WARDEN_STAND, tries=400, item=item)
            continue
        if g.npc_at(*WARDEN) is None:
            raise Replan(f"the WARDEN is not at his own counter: {g.pos()}")
        g.face("up")
        g.d.press("a")
        g.step(12)
    st = g.st()
    require(g.bag_count("HM04") == 1, f"HM04 never came: {st['bag'][-6:]}")
    require(g.bag_count("GOLD_TEETH") == 0,
            f"the teeth were not handed over: {st['bag'][-6:]}")
    for _ in range(200):
        st = g.st()
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if clear_prompts(g):
            continue
        break
    return g.st()


def boulder_tiles(g):
    """Every pushable boulder's tile on the current map (the debug NPC
    snapshot's `sprite` is the object's own sprite name, `pushable_boulder`)."""
    return sorted((n["x"], n["y"]) for n in g.d.npcs()
                  if n.get("sprite") == "pushable_boulder")


def _row19_boulder(g):
    """2F's row-19 boulder, or None: the one the 3F fall reveals — the hall's
    other two sit at (8,7) and on the x=2 switch tile, so anything east of x=5
    on that row is the revealed one (at (33,19), or anywhere along the westward
    lane it is pushed down)."""
    return next((t for t in boulder_tiles(g) if t[1] == 19 and t[0] > 5),
                None)


def warden_push(g, item=None, mark=None):
    """HM04 taught, then the WARDEN's house's own boulder pushed one tile west.

    The two halves are the ROM's own pair: **using** STRENGTH arms the field
    (`EventScript_UseStrength` -> `setflag FLAG_SYS_USE_STRENGTH`, the gate
    `TryPushBoulder` reads) and **walking into** the boulder starts the push
    (`StartStrengthAnim` -> `Task_BumpBoulder`: the player's 16-frame
    walk-in-place, the boulder's `MOVE_SPEED_SLOWER` step, the dust puff and
    `SE_M_STRENGTH`; `DoBoulderFinish` persists the move).  Facing it from
    (12,6) and pressing west is the one push the room is built for: the nook
    it opens is (11,5)'s RARE CANDY ball, which `take_item_ball` then takes.
    The mon that learns HM04 is the lead — its EMBER slot (index 2) is the
    special move this party's physical answers never use."""
    st = g.st()
    require(g.bag_count("HM04") == 1, f"HM04 is not in the bag: {st['bag'][-5:]}")
    lead = st["party"][0]
    if "STRENGTH" not in lead["moves"]:
        moves = g.teach_machine("HM04", slot=0, forget=2)
        require("STRENGTH" in moves,
                f"HM04 never taught STRENGTH: {lead} -> {moves}")
        print(f"  [warden] HM04 taught {lead['sp']}: {lead['moves']} -> {moves}",
              flush=True)
    require(g.bag_count("HM04") == 1, "an HM is not consumed")
    before = boulder_tiles(g)
    require(WARDEN_BOULDER in before,
            f"the house's own boulder is not at {WARDEN_BOULDER}: {before}")
    walk(g, *WARDEN_BOULDER_STAND, tries=400, item=item)
    g.face("left")
    pick_field_move(g, "STRENGTH", slot=0)
    for _ in range(240):
        st = g.st()
        if st["mode"] == "dialog":
            g.tap("a")                      # Text_MonUsedStrengthCanMoveBoulders
            continue
        if st["mode"] == "menu":
            g.d.press("b")
            g.step(6)
            continue
        if (st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked")):
            break
        g.step(4)
    require("FLAG_SYS_USE_STRENGTH" in g.st()["flags"],
            f"using STRENGTH never armed the field: "
            f"{[f for f in g.st()['flags'] if 'STRENGTH' in f]}")
    st = g.st()
    require((st["x"], st["y"]) == WARDEN_BOULDER_STAND,
            f"the party left the boulder's own side: {g.pos()}")
    g.d.press("left")
    for _ in range(240):
        st = g.st()
        if g.in_battle_chain(st):
            road_battle(g, item=item, floor=0.6)
            continue
        if clear_prompts(g):
            continue
        if WARDEN_BOULDER not in boulder_tiles(g):
            break
        g.step(4)
    after = boulder_tiles(g)
    print(f"  [warden] the push: {before} -> {after}, player {g.pos()}, "
          f"steps={st['steps']}", flush=True)
    require(WARDEN_BOULDER not in after,
            f"the boulder never left {WARDEN_BOULDER}: {after}")
    require(after == [WARDEN_BOULDER_LAND],
            f"the push's own landing is {WARDEN_BOULDER_LAND}: {after}")
    # The persisted chain is the save's (`boulder_moves`), which is what the
    # archive this leg writes will carry: read it back off the save file.  The
    # landing (`DoBoulderFinish`) runs when the boulder's own 24-frame step
    # ends, so the bookkeeping is a few frames behind the tile the snapshot
    # shows: the loop gives the scene its frames before it reads the save.
    moves = []
    for _ in range(60):
        g.step(10)
        g.save()
        saved = json.loads(g.save_path.read_text())
        moves = [m for m in saved.get("boulder_moves", [])
                 if m.get("map") == "FuchsiaCity_WardensHouse"]
        if any(m.get("x") == WARDEN_BOULDER[0]
               and m.get("y") == WARDEN_BOULDER[1]
               and m.get("nx") == WARDEN_BOULDER_LAND[0]
               and m.get("ny") == WARDEN_BOULDER_LAND[1] for m in moves):
            break
    require(any(m.get("x") == WARDEN_BOULDER[0] and m.get("y") == WARDEN_BOULDER[1]
                and m.get("nx") == WARDEN_BOULDER_LAND[0]
                and m.get("ny") == WARDEN_BOULDER_LAND[1] for m in moves),
            f"the push was not persisted: {saved.get('boulder_moves')}")
    # The nook the boulder was guarding: the RARE CANDY ball at (11,5).
    take_item_ball(g, *WARDEN_RARE_CANDY, approach="up", item=item)
    require(g.bag_count("RARE_CANDY") == 1,
            f"the nook never opened: {g.st()['bag'][-6:]}")
    return g.st()


# ── m27e: the VS SEEKER's own money (the league kit's purse) ────────────
#
# The League's four rooms + the champion eat **~30-35 HYPER POTIONs and ~20 X
# items** in one clean run (M1066 measured it room by room), and the whole road
# between m27 and the plateau raises only ~¥20,000 — the rest is what the VS
# SEEKER is for.  The item is the Vermilion Pokémon Center 1F woman's
# (`VermilionCity_PokemonCenter_1F_EventScript_VSSeekerWoman`: no condition,
# `setflag FLAG_GOT_VS_SEEKER` + `giveitem ITEM_VS_SEEKER`); a use costs the
# step charge (`vs_seeker.c UpdateVsSeekerStepCounter`: one per step while the
# item is in the bag, 100 to a use, `VS_SEEKER_CHARGE_STEPS`) and marks every
# already-beaten rematchable trainer within eight tiles ready (`CanUseVsSeeker`
# + the port's own marking pass), and a **ready trainer talked to** fights the
# chain's *next stage* (`trainerbattle_rematch` → `GetRematchTrainerId`; the
# unit tests `vs_seeker_rematch_chain` / `vs_seeker_stage_progression` are its
# 走位说明书).
#
# The farm: **Route 13's BEAUTY SHEILA** — `BEAUTY_SHEILA_2` is CLEFAIRY /
# PERSIAN at L49 and pays `4 x 18 x 49` = **¥3,528 a round**
# (`assets/trainers.json` + `assets/rematches.json`), the best the road passes
# (Route 15's BEAUTY GRACE pays the same but the shops are away from it; Route
# 8's GAMER RICH only ¥2,160).  Her chain starts with her **base** fight
# (L29 pair, `BEAUTY_SHEILA`): the rematch stage is `stages[1 + wins]`, so a
# party that has never beaten her fights the base row first.  The charge is
# walked out on Route 13's own row-11 corridor, which passes four tiles under
# her — inside the eight-tile mark and outside her own three-tile sight line
# (she faces down), so the walk never starts a battle of its own.
SEEKER_MAP = "Route13"
SEEKER_BASE = "BEAUTY_SHEILA"
SEEKER_STAGE = "BEAUTY_SHEILA_2"
SEEKER_PAY = 3528                       # 4 x money_mult 18 x the L49 team
# M1068: 58 rounds — the League's budget, measured (docs/regression-m1068/
# notes.md §3).  The gauntlet at L62 cannot be won at any price this road can
# raise; the farm's own EXP (~2,009 a round) is what takes the lead to ~L70 by
# the Plateau, and the purse (58 x ¥3,528) buys the bottles, the X items and
# the REVIVEs the five rooms eat (a clean pass ~20 bottles, a failed attempt
# ~10-20).  The measured round is ~39 s of wall clock (the first cut: 272.3 s
# for seven rounds), so the farm itself is ~37 minutes.
SEEKER_ROUNDS = 58
# M1068: the farm is 58 rounds deep and its road kit is a handful of +20-point
# POTIONs — a L60 lead with 175 HP cannot run that on `seeker_heal_lead` alone,
# and the first capture that reached the farm died at round 17 (the whiteout
# ladder's last attempt, `docs/regression-m1068/notes.md` §4.4).  So the farm
# takes a **pit stop** every `SEEKER_HEAL_EVERY` rounds: Saffron's Center is
# free (full HP and PP for the whole party) and the walk there and back is the
# errand's own road.  Three: measured in the farm test — a full bar lasts about
# four rounds against the L49 pair (the lead was whiteouting on the fifth with
# the stop every six), and a whiteout costs ¥3,552 at eight badges *and* the
# walk back from Vermilion, which is a net loss on a ¥3,528 round.  Bottles stay for the round itself, which is why the kit's
# purse is still the league's.
SEEKER_HEAL_EVERY = 3
# The farm's own cut points: (the sub-boundary, its first round, its last).
# Seven or eight rounds a piece (≈5 minutes) so the parallel gate's budget
# covers the longest piece — the legs' own `at_boundary` writes each cut's
# archive and the plan walks them in order.
SEEKER_CUTS = [
    ("m27e_seeker", 1, 7),
    ("m27e_seeker2", 8, 14),
    ("m27e_seeker3", 15, 21),
    ("m27e_seeker4", 22, 28),
    ("m27e_seeker5", 29, 35),
    ("m27e_seeker6", 36, 42),
    ("m27e_seeker7", 43, 50),
    ("m27e_seeker8", 51, 58),
]
SEEKER_ITEM = "VS_SEEKER"
VS_SEEKER_STEPS = 100
SHEILA_TILE = (42, 7)                    # BEAUTY SHEILA (faces down)
# She is talked to from her **west** side (41,7): her own east neighbour
# (43,7) is BEAUTY LOLA's tile (the map's second rematchable beauty), and the
# pocket south of her is the two beauties' own rows — (42,8..10) is SHEILA's
# sight line, (43,8..10) is LOLA's.  The west corridor (row 7, x 23..41) is
# the one floor neither cone covers, and talking turns her to face west — at
# the corridor itself, which is harmless: a **beaten** trainer never makes eye
# contact again (the ROM's own `CheckTrainer` guard, M1067's fix).
SHEILA_STAND = (41, 7)
SHEILA_FACE = "right"
SEEKER_LANE_A = (33, 11)                 # the charge lane: Route 13's row 11
SEEKER_LANE_B = (62, 11)                 # ...its corridor (64+ is the lake)
SEEKER_USE_STAND = (36, 11)              # the seeker's own press: seven tiles
                                         # from her, on the lane itself
FUCHSIA_ROUTE15_SEAM = (46, 21)          # Fuchsia's east edge (47,21) -> Route 15
VERMILION_CENTER_STAND = (15, 7)         # the Center's own (15,6) door
ROUTE6_GATE_STAND = (4, 8)               # the house's own (4,9) south door
ROUTE6_MOUTH_STAND = (12, 6)             # Route 6's (12,5) mat into the house
ROUTE6_GATE_OUT = (4, 2)                 # ...and its north door (4,1)
SAFFRON_ROUTE6_STAND = (34, 45)          # Saffron's own (34,46) south door
# M1074: the split was measured off take-13's own capture — 130 HYPER POTIONs
# against 55 X ATTACKs, and the *league ladder* is what spends them: its
# prelude opens every room with its X ATTACKs (`M29_BOOST`'s own count — four
# since M1074's stream measurement) plus two X DEFENDs and a GUARD SPEC, so the
# X items ran out around attempt 13 of 16 while the bottles were still there —
# the bag's last rows read `[]` and the ladder's tail fought bare.  The X items
# are the rooms' currency (M1068's own ledger), so the kit goes where they do,
# at the same purse: fewer bottles, nearly twice the hoard.
SEEKER_KIT_HYPER = 100                  # ¥1,200 each, Saffron's counter
SEEKER_KIT_REVIVES = 10                 # ¥1,500 each
SEEKER_KIT_X_ATTACK = 100               # ¥500 each, Celadon's 5F
SEEKER_KIT_X_DEFEND = 24                # ¥550 each
# M1068: the gauntlet's own status cures — Saffron's shelf is the one that
# carries FULL HEAL (¥600, all five conditions) and the rooms paralyze,
# poison and sleep the lead on the way in (the traced champion probe's own
# `fully paralyzed` turns, §4.7).
SEEKER_KIT_FULL_HEALS = 12
# ... and the GUARD_SPECs the league's prelude opens with (Celadon's own shelf,
# one a room: `M29_BOOST`).
SEEKER_KIT_GUARD_SPECS = 12


def seeker_route13_north(g, item=None):
    """Route 13's own north-east corner onto Route 12: the map's connection
    sits at x=62..67 (Route 12's south seam (14,118) lands at (62,0)), and the
    x=63 column runs the whole map north-south, so the way up is that column
    and the last press walks the seam."""
    for _ in range(6):
        st = g.st()
        if st["map"] == "Route12":
            return step_off_warp(g)
        if st["map"] != "Route13":
            raise Replan(f"m27e cannot reach Route 12 from {g.pos()}")
        walk(g, 63, 2, tries=250, item=item, avoid=False)
        walk_to_map(g, "up", "Route12", presses=12, item=item)
    require(g.st()["map"] == "Route12", f"Route 12 never came: {g.pos()}")
    return g.st()


def seeker_road_to_saffron(g, item=None, hops=80, base=True):
    """Fuchsia -> Saffron, the m27 road walked the other way: Route 15's west
    pocket through its gate house into the east half, Route 14's climb, Route
    13's east-west lane (where SHEILA's base row is fought — her chain wants it
    before any rematch exists), Route 12's gate house crossed *north*, Lavender
    and Route 8 west into Saffron.  Idempotent, so the whiteout ladder can call
    it again from wherever the party woke."""
    for _ in range(hops):
        item = item or road_item(g)
        st = g.st()
        m = st["map"]
        if m == "SaffronCity":
            return st
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "FuchsiaCity":
            walk(g, *FUCHSIA_ROUTE15_SEAM, tries=250, item=item, avoid=False)
            walk_to_map(g, "right", "Route15", presses=8, item=item)
        elif m == "Route15":
            if st["x"] <= 9:
                walk(g, 8, 11, tries=250, item=item, avoid=False)
                take_door(g, (8, 11), "right", "Route15_WestEntrance_1F",
                          item=item)
            else:
                # the east half's row 12 (x 16..71) is the lane to Route 14;
                # BFS to its edge first — the road's own trainers fence it, and
                # one of them may be left standing in the corridor after a
                # sight battle, which a bare press-walk would only bump into
                walk(g, 70, 12, tries=250, item=item, avoid=False)
                walk_to_map(g, "right", "Route14", presses=8, item=item)
        elif m == "Route15_WestEntrance_1F":
            walk(g, 10, 6, tries=250, item=item, avoid=False)
            take_door(g, (10, 6), "right", "Route15", item=item)
        elif m == "Route14":
            # the switchback's own east seam: Route 14 (23,11) is the row the
            # map joins Route 13 at (offset 0), so the walk climbs the
            # switchback to it and the last press takes the seam
            walk(g, 23, 11, tries=250, item=item, avoid=False)
            walk_to_map(g, "right", "Route13", presses=8, item=item)
        elif m == "Route13":
            if base:
                beaten = g.cmd(cmd="get_flags")["defeated_trainers"]
                if not any(SEEKER_BASE in t for t in beaten):
                    seeker_base(g, item)
            seeker_route13_north(g, item)
        elif m in ("Route12", "Route12_NorthEntrance_1F"):
            # the strip, the gate house crossed north and the lane up to
            # Lavender: `seeker_route12_north` walks all three
            seeker_route12_north(g, item)
        elif m == "Route12_NorthEntrance_1F":
            walk(g, *ROUTE12_GATE_STAND, tries=400, item=item)
            take_door(g, ROUTE12_GATE_STAND, "up", "Route12", item=item)
        elif m == "LavenderTown":
            lavender_to_saffron(g, item)
        elif m == "LavenderTown_PokemonCenter_1F":
            leave_center(g)
        elif m == "Route8":
            walk_to_map(g, "left", "SaffronCity", presses=60, item=item)
        else:
            raise Replan(f"m27e cannot reach Saffron from {g.pos()}")
    require(g.st()["map"] == "SaffronCity", f"Saffron never came: {g.pos()}")
    return g.st()


def seeker_route12_north(g, item=None, hops=12):
    """Route 12's gate house crossed **north** and the strip's own lane on up
    to Lavender (m22's `route12_gate_bypass` is the southbound half): the strip
    below the town is fenced off from the road by the inlet, the house's two
    doors — (14,15) north, (14,21) south — are the only floor between the
    halves, and the strip's x=11 column is the town's own seam (0..4).
    Idempotent: a player already north of the house walks straight up."""
    for _ in range(hops):
        st = g.st()
        m = st["map"]
        if m == "LavenderTown":
            return step_off_warp(g)
        if m == "Route12":
            if st["y"] <= ROUTE12_GATE_DOOR[1]:
                walk(g, 11, 1, tries=250, item=item, avoid=False)
                walk_to_map(g, "up", "LavenderTown", presses=10, item=item)
            else:
                take_door(g, (ROUTE12_GATE_LANDING[0],
                              ROUTE12_GATE_LANDING[1] + 1),
                          "up", "Route12_NorthEntrance_1F", item=item)
        elif m == "Route12_NorthEntrance_1F":
            walk(g, *ROUTE12_GATE_STAND, tries=400, item=item)
            take_door(g, ROUTE12_GATE_STAND, "up", "Route12", item=item)
        else:
            raise Replan(f"m27e cannot cross Route 12's gate from {g.pos()}")
    require(g.st()["map"] == "LavenderTown",
            f"Lavender never came: {g.pos()}")
    return g.st()


def seeker_talk(g, stand, direction, item=None):
    """Walk to `stand`, face `direction` and press A until a battle starts —
    the ready-trainer talk the rematch hangs on (the port's own dispatch swaps
    the chain's next stage in).  Returns the battle's state."""
    for _ in range(900):
        st = g.st()
        if st["mode"] in ("battle", "dbattle"):
            return st
        if clear_prompts(g):
            continue
        if (st["x"], st["y"]) != stand:
            walk(g, *stand, tries=1600, item=item)
            continue
        g.face(direction)
        g.d.press("a")
        g.step(12)
    raise AssertionError(f"no battle ever started at {stand}: {g.pos()}")


def seeker_base(g, item=None, mark=None):
    """BEAUTY SHEILA's **base** row (CLEFAIRY 29 / MEOWTH 29, ¥2,088): her
    rematch chain reads `stages[1 + wins]`, so a party that has never beaten
    her fights this first and the chain's first rematch is `BEAUTY_SHEILA_2`.
    She faces down along her own three tiles, so the talk comes from her west
    side (41,7) — outside the cone — and `walk`'s sight avoidance keeps the
    approach out of it."""
    st = g.st()
    require(st["map"] == SEEKER_MAP, f"the base row is on Route 13: {g.pos()}")
    beaten = g.cmd(cmd="get_flags")["defeated_trainers"]
    if any(SEEKER_BASE in t for t in beaten):
        print(f"  [seeker] SHEILA's base row is already behind the party",
              flush=True)
        return st
    money0 = st["money"]
    # The approach is the corridor west of her (row 7, x 23..41): the pocket
    # south of her is the two beauties' own sight rows and her east neighbour
    # is LOLA's tile, so the west lane is the only way in.
    walk(g, *SHEILA_STAND, tries=250, item=item)
    st = seeker_talk(g, SHEILA_STAND, SHEILA_FACE, item)
    print(f"  [seeker] SHEILA's base row: {st.get('battle', {}).get('trainer')}",
          flush=True)
    road_battle(g, item=item, style="physical")
    st = g.st()
    require(st["money"] > money0,
            f"the base row's own purse: {money0} -> {st['money']}")
    beaten = g.cmd(cmd="get_flags")["defeated_trainers"]
    require(any(SEEKER_BASE in t for t in beaten),
            f"the base row's own trainer flag: {beaten[-3:]}")
    print(f"  [seeker] the base row is down: money {st['money']}", flush=True)
    return st


def seeker_woman(g, item=None):
    """Vermilion's Pokémon Center 1F: the woman at (6,4) hands the VS SEEKER
    over (`VermilionCity_PokemonCenter_1F_EventScript_VSSeekerWoman`: the
    `FLAG_GOT_VS_SEEKER` gate, `giveitem ITEM_VS_SEEKER` and the device's own
    explanation).  Her label is in the corpus' runnable set, so the generic
    dispatch runs it whole."""
    for _ in range(12):
        st = g.st()
        m = st["map"]
        if m == "VermilionCity_PokemonCenter_1F":
            break
        if m == "VermilionCity_PokemonCenter_2F":
            g.nav_to(1, 7, tries=200, item=item)
            g.face("up")
            g.d.press("up")
            g.step(16)
            g.wait("control_ready", 400, must=False)
        elif m == "VermilionCity":
            walk(g, *VERMILION_CENTER_STAND, tries=900, item=item)
            g.face("up")
            g.d.press("up")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m27e cannot reach Vermilion's Center from {g.pos()}")
    require(g.st()["map"] == "VermilionCity_PokemonCenter_1F",
            f"the Center's own door: {g.pos()}")
    step_off_warp(g)
    for _ in range(400):
        st = g.st()
        if g.bag_count(SEEKER_ITEM):
            break
        if clear_prompts(g):
            continue
        if (st["x"], st["y"]) != (6, 5):
            walk(g, 6, 5, tries=400, item=item)
            continue
        g.face("up")
        g.d.press("a")
        g.step(12)
    st = g.st()
    require(g.bag_count(SEEKER_ITEM) == 1,
            f"the VS SEEKER never came: {st['bag'][-6:]}")
    require("FLAG_GOT_VS_SEEKER" in st["flags"],
            "the woman's own flag: FLAG_GOT_VS_SEEKER")
    print(f"  [seeker] the VS SEEKER is in the bag: money {st['money']}, "
          f"bag {st['bag'][-4:]}", flush=True)
    for _ in range(12):
        st = g.st()
        if st["map"] == "VermilionCity":
            break
        if st["mode"] == "dialog":
            g.interact()
            continue
        leave_center(g)
    require(g.st()["map"] == "VermilionCity",
            f"Vermilion's own street: {g.pos()}")
    return step_off_warp(g)


def seeker_route6_north(g, item=None, hops=20):
    """Route 6's north end and its gate house (`Route6_NorthEntrance`: the
    (4,9)/(5,9) mats south, the (4,1)/(5,1) doors north) onto Saffron's south
    street.  `vermilion_to_route6` is the harbour half of the same road."""
    for _ in range(hops):
        st = g.st()
        m = st["map"]
        if m == "SaffronCity":
            return step_off_warp(g)
        if m == "VermilionCity":
            # the errand's own way back: the harbour's north lane onto Route 6
            vermilion_to_route6(g, item)
        elif m == "Route6":
            walk(g, *ROUTE6_MOUTH_STAND, tries=250, item=item)
            take_door(g, ROUTE6_MOUTH_STAND, "up", "Route6_NorthEntrance",
                      item=item)
        elif m == "Route6_NorthEntrance":
            walk(g, *ROUTE6_GATE_OUT, tries=400, item=item)
            take_door(g, ROUTE6_GATE_OUT, "up", "SaffronCity", item=item)
        else:
            raise Replan(f"m27e cannot reach Saffron from {g.pos()}")
    require(g.st()["map"] == "SaffronCity", f"Saffron never came: {g.pos()}")
    return g.st()


def seeker_saffron_to_route6(g, item=None, hops=20):
    """Saffron's south gate (34,46) down its own gate house onto Route 6's
    north end (12,5) — the mirror of `seeker_route6_north`, and the first half
    of the harbour road the item's errand walks."""
    for _ in range(hops):
        st = g.st()
        m = st["map"]
        if m == "Route6":
            return step_off_warp(g)
        if m == "SaffronCity":
            walk(g, *SAFFRON_ROUTE6_STAND, tries=900, item=item)
            g.face("down")
            g.d.press("down")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        elif m == "Route6_NorthEntrance":
            walk(g, *ROUTE6_GATE_STAND, tries=250, item=item, avoid=False)
            take_door(g, ROUTE6_GATE_STAND, "down", "Route6", item=item)
        else:
            raise Replan(f"m27e cannot reach Route 6 from {g.pos()}")
    require(g.st()["map"] == "Route6", f"Route 6 never came: {g.pos()}")
    return g.st()


def seeker_route6_south(g, item=None, hops=20):
    """Route 6's own south seam onto Vermilion's north lane: the harbour road
    walked south (`vermilion_to_route6` is its other half)."""
    for _ in range(hops):
        st = g.st()
        m = st["map"]
        if m == "VermilionCity":
            return step_off_warp(g)
        if m == "Route6":
            walk(g, 12, 38, tries=250, item=item, avoid=False)
            walk_to_map(g, "down", "VermilionCity", presses=12, item=item)
        else:
            raise Replan(f"m27e cannot reach Vermilion from {g.pos()}")
    require(g.st()["map"] == "VermilionCity", f"Vermilion never came: {g.pos()}")
    return g.st()


def seeker_saffron_to_vermilion(g, item=None):
    """Saffron to the harbour city: the south gate's own gate house down Route
    6, then the map's north lane (the `vermilion_to_route6` seam)."""
    seeker_saffron_to_route6(g, item)
    seeker_route6_south(g, item)
    return g.st()


def seeker_saffron_to_lane(g, item=None):
    """Saffron -> Route 13's own farm lane: Route 8 east into Lavender, Route
    12's strip south through its gate house, the map's south seam onto Route
    13, and the row-11 corridor west to the lane."""
    for _ in range(40):
        item = item or road_item(g)
        st = g.st()
        m = st["map"]
        if m == SEEKER_MAP:
            walk(g, *SEEKER_LANE_B, tries=1600, item=item)
            return g.st()
        if m == "SaffronCity":
            saffron_to_lavender(g, item)
        elif m == "SaffronCity_Mart":
            leave_mart(g)
        elif m == "Route8":
            # the road east into Lavender (west is Saffron, the other way)
            walk_to_map(g, "right", "LavenderTown", presses=90, item=item)
        elif m == "Route8_WestEntrance":
            walk(g, *GATE_HOUSE_ROUTE8_STAND, tries=250, item=item, avoid=False)
            take_door(g, GATE_HOUSE_ROUTE8_STAND, "right", "Route8", item=item)
        elif m in ("LavenderTown_PokemonCenter_1F", "SaffronCity_PokemonCenter_1F"):
            leave_center(g)
        elif m == "LavenderTown":
            lavender_to_route12(g, item)
        elif m == "Route12":
            st = route12_gate_bypass(g, item)
            if st["y"] >= ROUTE12_GATE_LANDING[1]:
                walk(g, *ROUTE12_SOUTH_SEAM, tries=1600, item=item)
                walk_to_map(g, "down", "Route13", presses=12, item=item)
        else:
            raise Replan(f"m27e cannot reach Route 13 from {g.pos()}")
    require(g.st()["map"] == SEEKER_MAP, f"Route 13 never came: {g.pos()}")
    return g.st()


def seeker_lane_to_saffron(g, item=None):
    """Route 13's lane back to Saffron: the north-east corner onto Route 12,
    the gate house crossed north, Lavender and Route 8 west."""
    for _ in range(40):
        st = g.st()
        m = st["map"]
        if m == "SaffronCity":
            return st
        if m == "Route13":
            seeker_route13_north(g, item)
        elif m == "Route12":
            seeker_route12_north(g, item)
        elif m == "Route12_NorthEntrance_1F":
            walk(g, *ROUTE12_GATE_STAND, tries=400, item=item)
            take_door(g, ROUTE12_GATE_STAND, "up", "Route12", item=item)
        elif m == "LavenderTown":
            lavender_to_saffron(g, item)
        elif m == "LavenderTown_PokemonCenter_1F":
            leave_center(g)
        elif m == "Route8":
            walk_to_map(g, "left", "SaffronCity", presses=60, item=item)
        else:
            raise Replan(f"m27e cannot reach Saffron from {g.pos()}")
    raise AssertionError(f"Saffron never came: {g.pos()}")


def seeker_saffron_to_fuchsia(g, item=None):
    """The road home: Saffron's west door onto Route 8, Lavender, Route 12's
    gate house south, Route 13's lane, Route 14 and Route 15's gate house into
    Fuchsia — `saffron_to_lavender` + m22's three Fuchsia hops."""
    saffron_to_lavender(g, item)
    st = g.st()
    require(st["map"] == "LavenderTown", f"Lavender never came: {g.pos()}")
    lavender_to_route12(g, item)
    route12_gate_bypass(g, item)
    road_to_fuchsia(g, item)
    st = g.st()
    require(st["map"] == "FuchsiaCity", f"Fuchsia never came: {g.pos()}")
    return st


def seeker_use(g, item=SEEKER_ITEM):
    """Use the VS SEEKER from the field: START -> BAG -> the KEY ITEMS pocket
    -> its row -> USE.  The proof is the **charge**, not a falling count — the
    item is never consumed (`vs_seeker.c CanUseVsSeeker`) — so this is
    `field_use_item`'s own page walk with the drain as its evidence, and the
    use's line ("The VS SEEKER is responding!") is paged out before the field
    comes back."""
    st = g.st()
    require(g.bag_count(item) > 0, f"{item} is not in the bag: {st['bag']}")
    vss0 = st.get("vss", 0)
    require(vss0 >= VS_SEEKER_STEPS,
            f"the VS SEEKER is not charged yet: {vss0}/{VS_SEEKER_STEPS} steps")
    pocket = pocket_of(item)
    for _ in range(200):
        st = g.st()
        if st.get("vss", 0) < vss0:
            break
        menu = st.get("menu") or {}
        state = menu.get("state")
        if state is None:
            if st["mode"] == "overworld":
                g.tap("start")
                g.step(8)
                continue
            if st["mode"] == "dialog":
                g.interact()
                continue
            raise AssertionError(f"the start menu never opened: {g.pos()}")
        if state == "root":
            for _ in range(2):             # POKéDEX, POKéMON, BAG
                g.d.press("down")
                g.step(4)
            g.tap("a")
            g.step(6)
            continue
        if state == "bag":
            if menu.get("pocket", 0) != pocket:
                g.d.press("right")
                g.step(6)
                continue
            rows = [row.rpartition("x")[0] for row in st["bag"]
                    if pocket_of(row.rpartition("x")[0]) == pocket]
            require(item in rows, f"{item} is not in the bag page: {rows}")
            row = rows.index(item)
            for _ in range(8):
                g.d.press("up")
                g.step(2)
            for _ in range(row):
                g.d.press("down")
                g.step(2)
            g.tap("a")
            g.step(6)
            g.tap("a")                     # the pocket's first row: USE
            g.step(8)
            continue
        g.d.press("b")
        g.step(6)
    st = g.st()
    require(st.get("vss", 0) < vss0,
            f"the VS SEEKER was not used: {st.get('vss')}")
    require(st.get("vss", 0) == 0,
            f"the use drains the whole charge: {st.get('vss')}")
    for _ in range(30):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            break
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if st["mode"] == "menu":
            g.d.press("b")
            g.step(6)
            continue
        g.step(6)
    st = g.st()
    require(st["mode"] == "overworld", f"the bag page stayed up: {st['mode']}")
    return st


def seeker_heal_lead(g, floor=0.8, item=None):
    """Between two rounds: the farm is six fights with **no nurse between
    them** (the errand's own Center is behind the party), and M1067's first
    capture died of exactly this — the lead's bar ran 62 -> 12 -> 0 over three
    rounds, the fourth "won" on a mutual KO and paid, and the walk to the fifth
    started with a fainted lead and whiteouted.  A fainted lead is the bag's
    REVIVE first (`field_use_item` refuses a potion on a fainted mon), then the
    road's own bottle under `floor` of the bar."""
    for _ in range(10):
        st = g.st()
        if st["mode"] != "overworld":
            if clear_prompts(g):
                continue
            return st
        lead = st["party"][0]
        if lead["hp"] == 0:
            for revive in ("MAX_REVIVE", "REVIVE"):
                if g.bag_count(revive) == 0:
                    continue
                try:
                    g.field_use_item(revive, slot=0)
                    break
                except AssertionError:
                    continue
            else:
                return st
            continue
        if lead["hp"] * 100 >= lead["max"] * floor:
            return st
        bottle = item or road_item(g)
        if g.bag_count(bottle) == 0:
            return st
        g.field_use_item(bottle, slot=0)
    return g.st()


def seeker_heal_trip(g, item=None):
    """The farm's own pit stop (M1068): Saffron's Center, walked there and
    back along the errand's own road (`seeker_lane_to_saffron` /
    `seeker_saffron_to_lane`, both idempotent).  The farm's rounds are won by
    the *lead* — the alternates are L13..23 — and the road's bottles are +20
    POTIONs, so 58 rounds of `seeker_heal_lead` alone leave it entering rounds
    hurt and whiteouting (the first capture that got here died at round 17).
    The Center heals the body for free, which is what keeps the purse whole
    for the league's kit (bought after the farm)."""
    st = g.st()
    if st["map"] == SEEKER_MAP:
        seeker_lane_to_saffron(g, item)
    st = g.st()
    if st["map"] in ("SaffronCity", "SaffronCity_PokemonCenter_1F"):
        saffron_center(g, item)
    st = g.st()
    if st["map"] != SEEKER_MAP:
        seeker_saffron_to_lane(g, item)
    st = g.st()
    require(st["map"] == SEEKER_MAP, f"the pit stop never came back: {g.pos()}")
    print(f"  [seeker] the pit stop: party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    return st


def seeker_to_lane(g, item=None):
    """Back to Route 13's farm lane from wherever a whiteout woke the party:
    the harbour's Center, the city streets, Route 6, Saffron, Route 8, Lavender
    or Route 12.  Every hop is one of the errand's own, run the other way."""
    for _ in range(40):
        item = item or road_item(g)
        st = g.st()
        m = st["map"]
        if m == SEEKER_MAP:
            return st
        if m.endswith("_PokemonCenter_1F"):
            leave_center(g)
        elif m in ("VermilionCity", "VermilionCity_Mart", "Route6",
                   "Route6_NorthEntrance"):
            seeker_route6_north(g, item)
        elif m == "SaffronCity_Mart":
            leave_mart(g)
        elif m == "SaffronCity":
            seeker_saffron_to_lane(g, item)
        elif m in ("Route8", "Route8_WestEntrance", "LavenderTown",
                   "Route12", "Route12_NorthEntrance_1F"):
            seeker_saffron_to_lane(g, item)
        elif m in ("FuchsiaCity", "FuchsiaCity_Mart", "Route15",
                   "Route15_WestEntrance_1F", "Route14"):
            seeker_road_to_saffron(g, item, base=False)
        else:
            raise Replan(f"m27e cannot reach Route 13's lane from {g.pos()}")
    require(g.st()["map"] == SEEKER_MAP,
            f"Route 13's lane never came: {g.pos()}")
    return g.st()


def seeker_charge(g, item=None, need=VS_SEEKER_STEPS):
    """Walk Route 13's own row-11 corridor until the charge reads `need`
    (`vs_seeker.c UpdateVsSeekerStepCounter`: one per step while the item is in
    the bag, 100 to a use).  The lane's two ends are 33 tiles apart, four tiles
    under SHEILA — inside the eight-tile mark and outside her three-tile sight
    line — and `walk`'s own sight avoidance keeps the party out of the cone, so
    the walk starts no battle of its own."""
    st = g.st()
    require(st["map"] == SEEKER_MAP, f"the charge lane is Route 13: {g.pos()}")
    for _ in range(12):
        st = g.st()
        if st.get("vss", 0) >= need:
            return st
        # M1068: `avoid=False` — the lane is Route 13's own corridor, but the
        # map's *un-beaten* trainers (the dice decide which of its roads the
        # party took) can hold sight rows across it, and the avoiding walk then
        # burns 1600 replans a lap (`[road] the sight lines close (62,11) …`)
        # before falling through to the same walk.  A sight battle on the way
        # is the road's own fight: the lead wins it and the round's purse event
        # is still the talk with SHEILA.
        walk(g, *SEEKER_LANE_B, tries=1600, item=item or road_item(g),
             avoid=False)
        st = g.st()
        if st.get("vss", 0) >= need:
            return st
        walk(g, *SEEKER_LANE_A, tries=1600, item=item or road_item(g),
             avoid=False)
    st = g.st()
    require(st.get("vss", 0) >= need,
            f"the VS SEEKER never charged: {st.get('vss')} < {need}")
    return st


def seeker_fight(g, item=None, mark=None, stage=SEEKER_STAGE):
    """One rematch: stand on SHEILA's west side, talk (`trainerbattle_rematch`
    own path — the port's ready-trainer dispatch swaps the chain's next stage
    in), and play the fight with the road's loop.  The purse's own jump is the
    proof the *stage* was the paid one and not the base row."""
    st = g.st()
    require(st["map"] == SEEKER_MAP, f"the farm is Route 13: {g.pos()}")
    money0 = st["money"]
    st = seeker_talk(g, SHEILA_STAND, SHEILA_FACE, item)
    require(mark is None or g.whiteouts == mark,
            f"the talk's own battle is the party's: whiteouts {g.whiteouts}")
    # M1068: the bottle and the second life stay on the lead (`lead_only` +
    # `revive`, the boss rooms' own rules) — the alternates are L13..23 and
    # drinking for them is drinking for nobody.
    road_battle(g, item=item, style="physical", lead_only=True, revive=True,
                follow_lead=True)
    st = g.st()
    paid = st["money"] - money0
    require(paid >= SEEKER_PAY,
            f"the round's own purse: money {money0} -> {st['money']} "
            f"(wanted >= {SEEKER_PAY} — the base row pays only 2,088)")
    wins = [w for b, w in st.get("rematches", [])] if isinstance(
        st.get("rematches"), list) else st.get("rematches")
    print(f"  [seeker] SHEILA paid ¥{paid}: money {st['money']}, lead "
          f"{st['party'][0]['sp']} L{st['party'][0]['lv']} "
          f"{st['party'][0]['hp']}/{st['party'][0]['max']}, rematches {wins}",
          flush=True)
    return st


def seeker_kit(g, item=None, hyper=SEEKER_KIT_HYPER, revives=SEEKER_KIT_REVIVES,
               x_attack=SEEKER_KIT_X_ATTACK, x_defend=SEEKER_KIT_X_DEFEND,
               full_heals=SEEKER_KIT_FULL_HEALS,
               guards=SEEKER_KIT_GUARD_SPECS):
    """The gauntlet's own kit, bought where M1066's ledger says it lives:
    HYPER POTIONs and REVIVEs at Saffron's counter (`saffron_mart`) and the X
    items at Celadon's 5F (`celadon_x_items`' own detour — the only shelf in
    Kanto that sells them).  Only the purse's own half is bought: the buy is a
    top-up, so a whiteout ladder that runs this twice does not double-buy."""
    st = g.st()
    require(st["map"] == "SaffronCity", f"the kit is bought in Saffron: {g.pos()}")
    saffron_mart(g, hyper_potions=hyper, revives=revives,
                 full_heals=full_heals, item=item or road_item(g))
    st = g.st()
    celadon_x_items(g, count=x_attack, guards=guards,
                    item=item or road_item(g), defends=x_defend)
    st = g.st()
    require(st["map"] == "SaffronCity", f"the store trip's own way back: {g.pos()}")
    print(f"  [seeker] the kit: money {st['money']}, bag "
          f"{[r for r in st['bag'] if r.split('x')[0] in ('HYPER_POTION', 'X_ATTACK', 'X_DEFEND', 'REVIVE')]}",
          flush=True)
    return st


def m27ea_item(g, item=None, mark=None):
    """The VS SEEKER errand's own road half: Fuchsia's east seam onto Route 15
    and the gate house, Route 14's switchback, Route 13's lane (SHEILA's base
    row fought on the way — her chain wants it before any rematch exists),
    Route 12's gate house crossed north, Lavender, Route 8 west into Saffron,
    Route 6 down to the harbour and Vermilion's Pokémon Center 1F for the
    item, then the same road back to Route 13's own farm lane.  It is its own
    cut (`m27ea_item`) because the errand and the farm are two segments' worth
    of wall clock."""
    st = g.st()
    require(st["map"].startswith("FuchsiaCity"),
            f"m27ea starts in Fuchsia: {g.pos()}")
    mark = g.whiteouts if mark is None else mark
    seeker_road_to_saffron(g, item)             # SHEILA's base row on the way
    seeker_saffron_to_vermilion(g, item)
    seeker_woman(g, item)
    seeker_route6_north(g, item)
    seeker_saffron_to_lane(g, item)
    return g.st()


def m27e_seeker(g, item=None, mark=None, first=1, last=SEEKER_ROUNDS):
    """The VS SEEKER's own farm — the purse the League's kit is paid from.
    `first`..`last` are the rounds this call plays of the leg's `SEEKER_ROUNDS`
    rematches of `BEAUTY_SHEILA_2` (M1068: the farm is deep enough to want
    cutting, so each call owns one of `SEEKER_CUTS`' pieces), off the seeker's
    100-step charge, every hop idempotent so the leg's whiteout ladder can
    call it again from wherever the party woke.  A run that boots from the
    *leg's own start* (Fuchsia) plays the errand's road half first
    (`m27ea_item`, its own cut); a segment booting at `m27ea_item` lands on
    Route 13's lane and goes straight to the farm."""
    st = g.st()
    if st["map"].startswith("FuchsiaCity"):
        m27ea_item(g, item, mark)
    st = g.st()
    if st["map"] != SEEKER_MAP:
        # a whiteout's wake-up can leave the party at any Center along the
        # errand: the lane is the farm's own state, and the way back is the
        # errand's own hops run backwards
        seeker_to_lane(g, item)
    for i in range(first, last + 1):
        # the pit stop comes first as well: the errand leaves the lead at
        # whatever the road cost it (the first capture's farm opened with the
        # lead at 38/167 and lost the round)
        if i == first or (i - 1) % SEEKER_HEAL_EVERY == 0:
            seeker_heal_trip(g, item)
        seeker_heal_lead(g, item=item)
        seeker_charge(g, item)
        # the mark is an *eight-tile* one (`CanUseVsSeeker`): the use belongs
        # beside her, not at the lane's far end
        walk(g, *SEEKER_USE_STAND, tries=1600, item=item or road_item(g),
             avoid=False)
        seeker_use(g)
        seeker_fight(g, item=item, mark=mark)
        if i % 4 == 0 or i == last:
            print(f"  [seeker] round {i}/{last}: money {g.st()['money']}",
                  flush=True)
    return g.st()


def m27_strength(g, ev, resume=None):
    """The road home, the WARDEN's GOLD TEETH and HM04: STRENGTH.

    It starts where m26 left the player (Viridian's gym floor, the eighth
    badge and TM26 in hand) and its four sub-boundaries are its own edges: the
    road home's land half (`m27a_road` — Viridian's forest walk to Pewter,
    Mt Moon's east crossing, Cerulean, Route 5's gate house, Saffron and
    Routes 8/12/13/14/15 down to Fuchsia), the Safari Zone walked to the GOLD
    TEETH's own ground (`m27b_safari` — the ¥500 ticket's 600 steps and the
    four-area road to the WEST area's plateau lane), the ball and the walk
    back out (`m27c_teeth` — `finditem`, `safari_leave` and Fuchsia's Center),
    and the WARDEN's house (`m27d_warden` — his counter, the exchange and
    HM04's flag).  The leg's tail is the move itself: STRENGTH taught to the
    lead, used from the party page to arm `FLAG_SYS_USE_STRENGTH`, and the
    house's own boulder pushed one tile west — the RARE CANDY nook it opens
    is the last check."""
    trainers0 = g.st()["trainers"]

    def the_road():
        st = g.st()
        require(st["map"] == "ViridianCity_Gym", f"m26 left the party here: {g.pos()}")
        require("FLAG_BADGE08_GET" in st["flags"], "the eighth badge still stands")
        require(g.bag_count("TM26") == 1, f"TM26 is in the bag: {st['bag'][-5:]}")
        leave_viridian_gym(g, road_item(g))
        viridian_center(g, road_item(g))
        viridian_mart(g, potions=3, antidotes=1, item=road_item(g))
        the_land_road(g, road_item(g), mark)
        cerulean_to_route5(g, road_item(g), mark)
        route5_to_saffron(g, road_item(g), mark)
        the_east_road(g, road_item(g), mark)
        fuchsia_center(g, road_item(g))
        st = g.st()
        require(st["map"] == "FuchsiaCity", f"Fuchsia's own street: {g.pos()}")
        print(f"  [road] Fuchsia again: money {st['money']}, bag "
              f"{st['bag'][-5:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
        at_boundary(g, "m27a_road")

    def the_safari():
        mark_safari = g.st()["money"]
        safari_enter(g, road_item(g), mark)
        st = g.st()
        require(st["safari"][0] == 1,
                f"the ticket's own visit: {st['safari']}")
        print(f"  [safari] the ticket: money {mark_safari} -> {st['money']}, "
              f"safari {st['safari']}, bag {st['bag'][-4:]}", flush=True)
        safari_to_west(g, road_item(g), mark)
        st = g.st()
        print(f"  [safari] the WEST area: safari {st['safari']}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
        at_boundary(g, "m27b_safari")

    def the_teeth():
        safari_teeth(g, road_item(g), mark)
        st = g.st()
        print(f"  [safari] the GOLD TEETH: safari {st['safari']}, bag "
              f"{st['bag'][-5:]}", flush=True)
        safari_leave(g, road_item(g))
        st = g.st()
        require(st["map"] == "FuchsiaCity",
                f"the zone's own way out: {g.pos()}")
        require(st["safari"][0] == 0,
                f"the visit is closed: {st['safari']}")
        fuchsia_center(g, road_item(g))
        st = g.st()
        print(f"  [safari] out with the teeth: money {st['money']}, safari "
              f"{st['safari']}, bag {st['bag'][-5:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
        at_boundary(g, "m27c_teeth")

    def the_warden():
        warden_hm04(g, road_item(g), mark)
        st = g.st()
        require("got_hm04" in st["flags"],
                f"the WARDEN's own flag: "
                f"{[f for f in st['flags'] if 'HM04' in f or 'hm04' in f]}")
        print(f"  [warden] the exchange: money {st['money']}, bag "
              f"{st['bag'][-5:]}, trainers {trainers0} -> {st['trainers']}",
              flush=True)
        # The move itself is this part's own tail (M1067): STRENGTH taught to
        # the lead, armed from the party page and the house's boulder pushed
        # one tile west.  It used to be the leg's tail, but the VS SEEKER's
        # errand leaves the house next, so the push has to land before the
        # boundary the segment cuts at.
        warden_push(g, road_item(g), mark)
        st = g.st()
        # The move's own evidence belongs *here* (M1067): `FLAG_SYS_USE_STRENGTH`
        # is a field-state flag the map loads on the way home clear, and the
        # boulder tiles are the house's own grid — by the time the seeker leg
        # has walked to Vermilion and back, both reads are about another map.
        require("FLAG_SYS_USE_STRENGTH" in st["flags"],
                "STRENGTH was used: FLAG_SYS_USE_STRENGTH")
        require(boulder_tiles(g) == [WARDEN_BOULDER_LAND],
                f"the push's own landing: {boulder_tiles(g)}")
        print(f"  [warden] the boulder: {st['money']}, bag "
              f"{st['bag'][-5:]}", flush=True)
        at_boundary(g, "m27d_warden")

    def the_seeker_item():
        # The part starts where m27d_warden left the party — the WARDEN's own
        # house, HM04 in hand and the boulder behind it.
        st = g.st()
        if st["map"] == "FuchsiaCity_WardensHouse":
            warden_house_out(g, road_item(g))
        m27ea_item(g)
        st = g.st()
        require(g.bag_count("VS_SEEKER") == 1,
                f"the VS SEEKER is in the bag: {st['bag'][-5:]}")
        at_boundary(g, "m27ea_item")

    def the_seeker_cut(name, first, last):
        def run():
            m27e_seeker(g, first=first, last=last)
            st = g.st()
            require(st["map"] == SEEKER_MAP,
                    f"the farm's own lane: {g.pos()}")
            print(f"  [seeker] rounds {first}-{last}: money {st['money']}, "
                  f"lead {st['party'][0]['sp']} L{st['party'][0]['lv']}",
                  flush=True)
            at_boundary(g, name)
        return run

    parts = [("m27a_road", the_road), ("m27b_safari", the_safari),
             ("m27c_teeth", the_teeth), ("m27d_warden", the_warden),
             ("m27ea_item", the_seeker_item)]
    # M1068: the farm is 58 rounds (~39 s of wall clock each — the first cut
    # measured 272.3 s for its seven — ~37 minutes in one piece) — far over
    # any parallel segment's budget — so it is cut at
    # its own round edges (`SEEKER_CUTS`): every piece is seven or eight
    # rounds (≈5 minutes), and each cut is its own `at_boundary`, which is
    # what both the capture's archives and the plan's rows read.
    parts += [(name, the_seeker_cut(name, first, last))
              for name, first, last in SEEKER_CUTS]
    attempts = 4
    # M1067: the ladder resumes at the part it died in.  A whiteout wakes the
    # party at the last Center *it* used — half-way through the seeker leg that
    # is Vermilion's, not the leg's own start — and the parts behind the cursor
    # are the archive's state already (`the_road`'s own first `require` is a
    # Viridian gym that a re-run from a Centre cannot satisfy: M1067's capture
    # lost 51 minutes to exactly that).
    todo = leg_parts(resume, parts, "m27_strength")
    todo_ids = [sid for sid, _ in parts
                if resume is None
                or boundary_index(sid) > boundary_index(resume)]
    cursor = 0
    for attempt in range(1, attempts + 1):
        try:
            mark = g.whiteouts
            while cursor < len(todo):
                sid, fn = todo_ids[cursor], todo[cursor]
                fn()
                if g.whiteouts > mark:
                    raise Whiteout(g.last_whiteout)
                cursor += 1
            # The leg's own tail (M1067): the purse the farm raised is turned
            # into the League's kit at the two counters — Saffron's mart for
            # the bottles and REVIVEs, Celadon's 5F for the X items — and the
            # party walks home to Fuchsia with it.  It sits after the retry
            # ladder's parts on purpose: a segment resuming at `m27e_seeker`
            # (the farm's own edge) owns this half, so a boot at that boundary
            # does not farm again, and a faint on the road home still gets the
            # ladder's retry.
            seeker_lane_to_saffron(g, road_item(g))
            seeker_kit(g, road_item(g))
            seeker_saffron_to_fuchsia(g, road_item(g))
            break
        except (Whiteout, Replan) as e:
            if attempt == attempts:
                raise
            print(f"  [road] attempt {attempt}/{attempts}: {e} — back onto the "
                  f"road from {todo_ids[cursor] if cursor < len(todo) else 'the tail'}",
                  flush=True)
    st = g.st()
    require(st["map"] == "FuchsiaCity",
            f"Fuchsia's own street, with the seeker's errand behind it: {g.pos()}")
    require(g.bag_count("HM04") == 1, f"HM04 in the bag: {st['bag'][-6:]}")
    require(g.bag_count("GOLD_TEETH") == 0,
            f"the teeth were handed over: {st['bag'][-6:]}")
    require("got_hm04" in st["flags"],
            f"the exchange's own flag: "
            f"{[f for f in st['flags'] if 'HM04' in f or 'hm04' in f]}")
    require("STRENGTH" in st["party"][0]["moves"],
            f"the lead knows STRENGTH: {st['party'][0]['moves']}")
    # The strength flag and the house's boulder belong to `the_warden`'s own
    # part (see there): this tail runs after the seeker leg has crossed the
    # region twice, and both reads would be about another map.
    require(g.bag_count("RARE_CANDY") == 1,
            f"the nook's own prize: {st['bag'][-5:]}")
    require("FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH" in st["flags"],
            "the teeth's own ball flag stands")
    require("FLAG_GOT_HM03" in st["flags"], "the Surf HM still stands")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 8,
            f"the eight badges still stand: "
            f"{[f for f in st['flags'] if 'BADGE' in f]}")
    print(f"  [warden] HM04 (STRENGTH): money {st['money']}, bag "
          f"{st['bag'][-6:]}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    ev("m27", st)


# ── m28: Route 22's late rival, Route 23's badge gates, Victory Road ─────
#
# m27 left the player in the WARDEN's house with HM04 in hand; this leg walks
# the league road the badges bought.  The road home to Viridian is the **sea**
# one (Fuchsia's beach, Route 19's water, the Seafoam crossing and Route 20's
# west sea into Cinnabar — m24's own helpers, walked in the same direction —
# then m26's Route 21 North and Route 1), because the land road is the m27
# walk in reverse and the ferry/FLY do not exist in this save (M1063 §1).
#
# Route 22's **late rival** is the gate the story put there: GIOVANNI's fall
# set `VAR_MAP_SCENE_ROUTE22` to 3, and the three tiles at x=33 (rows 4..6) are
# the fence's only crossing, so the fight cannot be walked around (the west
# half's gate house is otherwise reachable only by surfing the pond).  His
# team is the SQUIRTLE line's: PIDGEOT 47, RHYHORN 45, GROWLITHE 45,
# EXEGGCUTE 45, ALAKAZAM 47 and BLASTOISE 53, and the fight is the leg's
# boss room — four X ATTACKs bought before the rivalry give STRENGTH (80) the
# damage the party's one strong mon needs, and ALAKAZAM's DISABLE is what
# `avoid_disable` walks around (four dead turns measured without it).  He
# cannot be reached without the pond: Route 22's halves are joined by the
# water m24's HM03 taught (`surf_water` + a `water=True` walk), the same
# surf the lake on Route 23 needs.
#
# Route 22's north gate house holds the **Boulder Badge check** (tier 1 of the
# eight; `Route22_NorthEntrance/scripts.inc`), Route 23's seven policemen the
# rest (`data/scripts/route23.inc`): each trigger row is armed while
# `VAR_MAP_SCENE_ROUTE23` still reads the previous tier, the recognition plays
# the fanfare and `copyvar`s the tier up, and the leg asserts every one of the
# eight (`VAR_MAP_SCENE_ROUTE23 == 8` read back off the save; the refusal
# branch walks the player back down and is what a missing badge would leave).
#
# Victory Road is a real Strength crossing, and the first boulder the game
# wants is 2F's (6,17): the switch tile (2,19) is its own room's floor button
# (`MB_STRENGTH_BUTTON`, `VR_SWITCHES`), the push is the ladder m27 measured
# (`try_push_boulder`'s 24-frame boulder step + the 16-frame walk-in-place),
# and the barrier it opens — (13,10)/(13,11), the wall between 2F's west room
# and the hall — is what the way east needs.  From there the crossing is the
# three floors' own alternation: up 2F's (34,9) stair to 3F's ridge, the
# (32,5) boulder walked down the ridge onto 3F's own (7,7) switch (its
# (12,12)/(12,13) barrier is 3F's only way south), the (33,18) boulder pushed
# east into the floor hole and the player's own fall after it onto 2F's
# (34,19), the boulder the fall revealed walked west along row 19 onto the
# (14,19) switch (its (33,16)/(33,17) wall opens the east pocket), and the
# (36,17) stair up into 3F's east pocket, whose (37,10) hop comes back down
# into 2F's **east** chamber (38,9): that chamber's (48,12) door is Route 23's
# north road (`18,28`).  The eight gates'
# road and that road's own maze lead north to the Indigo Plateau, whose
# Pokémon Center — the league's own front room — is this milestone's end
# (LORELEI's door is m29's).
M28_SELL_ORDER = ("TM26", "TM38", "RARE_CANDY")   # the road's own spare money


def _on_sea_road(map_name):
    """The maps the sea road's own walk can start from (Fuchsia's side)."""
    return map_name in (
        "FuchsiaCity", "FuchsiaCity_PokemonCenter_1F", "FuchsiaCity_Mart",
        "Route19", "Route20", "SeafoamIslands_1F", "SeafoamIslands_B1F",
        "SeafoamIslands_B2F", "SeafoamIslands_B3F", "SeafoamIslands_B4F")



ROUTE22_LANE = (36, 5)                   # the east half's row, east of the fence
ROUTE22_RIVAL = (33, 5)                  # the fence gap the late rival holds
ROUTE22_POND_EDGE = (22, 7)              # the pond's own north shore
ROUTE22_POND_LAND = (21, 11)             # ...and the grass on its west bank
ROUTE22_GATE_STAND = (8, 6)              # the North Entrance's door tile (8,5)
ROUTE22_GATE_LANDING = (7, 10)           # where that door puts the player
ROUTE22_GATE_CHECK = (7, 2)              # the Boulder guard's own trigger row
ROUTE22_GATE_OUT = (7, 1)                # ...and the door on to Route 23
ROUTE23_LANDING = (8, 153)               # Route 23's own first tile
ROUTE23_GATES = [                        # (trigger tile, badge the guard asks)
    ((13, 149), "CASCADE"),
    ((7, 140), "THUNDER"),
    ((12, 123), "RAINBOW"),
    ((13, 112), "SOUL"),                 # this one is out on the lake
    ((9, 94), "MARSH"),
    ((12, 61), "VOLCANO"),
    ((5, 35), "EARTH"),
]
ROUTE23_SHORE = (12, 118)                # the lake's south shore (surf here)
ROUTE23_LAKE_LAND = (9, 77)              # ...and the north bank
ROUTE23_MOUTH_STAND = (5, 29)            # the Victory Road mouth's approach
VR_1F_LANDING = (11, 20)                 # Route 23's west mouth lands here
VR_1F_STAIR_STAND = (4, 2)               # the 1F -> 2F stair's own approach
# 1F's own boulder (7,18) walked to the floor button (20,16): the mine-cart
# lane the room is built for (each row is (stand, direction)).  The button
# opens the rock barrier at (12,14)/(12,15) — the wall between the grass
# plateau and the east column that leads north; without it the room's only
# other north way (the x=4/5 column) is blocked by 1F's second boulder at
# (4,12), which no push can clear (it can only move along its own column and
# the tile north of it is a wall).
VR_1F_PUSH_LANE = [
    ((7, 17), "down"),                                  # (7,18) -> (7,19)
    ((6, 19), "right"), ((7, 19), "right"), ((8, 19), "right"),
    ((9, 19), "right"), ((10, 19), "right"),            # -> (12,19)
]
# The north leg's pusher stands on (12,20), the pocket the lane's ↑2 needs.  Its
# only other door is the cave mouth (11,20) — an `MB_SOUTH_ARROW_WARP`, and an
# arrow mat answers only the pad held its own way (`TryArrowWarp`,
# src/field_control_avatar.c:826-853), so crossing it *eastwards* from (10,20)
# is ordinary floor: the pocket is entered without any map change, and the
# boulder the lane parked at (12,19) stays put (a push lives for its visit).
VR_1F_PUSH_LANE_B = [
    ((12, 20), "up"), ((12, 19), "up"),                 # -> (12,17)
    ((11, 17), "right"), ((12, 17), "right"), ((13, 17), "right"),
    ((14, 17), "right"), ((15, 17), "right"), ((16, 17), "right"),
    ((17, 17), "right"),                                # -> (19,17)
    ((19, 18), "up"), ((19, 17), "up"),                 # -> (19,15)
    ((18, 15), "right"),                                # -> (20,15)
    ((20, 14), "down"),                                 # -> (20,16): the button
]
VR_1F_BUTTON = (20, 16)
VR_1F_BARRIER = (12, 14)                 # the rock the button swaps out
VR_2F_LANDING = (1, 9)                   # 1F's stair lands here
VR_PUSH_EAST = (7, 17)                   # east of the boulder the switch wants
VR_PUSH_LANE = [((7, 17), "left"), ((6, 17), "left"),  # (5,17) -> (4,17)
                ((4, 16), "down"), ((4, 17), "down"),  # (4,18) -> (4,19)
                ((5, 19), "left"), ((4, 19), "left")]  # (3,19) -> (2,19)
VR_BOULDER = (6, 17)
VR_SWITCH = (2, 19)
# The 2F hall's second switch: the room's own (33,19) boulder is walked west
# along row 19 to (14,19) — nineteen pushes, the lane's stands re-derived from
# the boulder's own tile each time (the push scene leaves the player on its
# *stand*, one tile east of the boulder, so the lane walks him on) — and
# the rock barrier it opens is (33,16)/(33,17), the wall between the hall and
# the east pocket the (36,17) stair hangs off.  That boulder is the one 3F's
# fall reveals (`FLAG_HIDE_VICTORY_ROAD_2F_BOULDER`: Route23's OnTransition
# sets it on the way in, the falling object's own reveal flag clears it), and
# the only stand east of it — (34,19) — is the hole's own 2F landing.
VR_2F_SWITCH2 = (14, 19)
VR_2F_BARRIER2 = (33, 16)                # the wall that switch's own rock hides
VR_BARRIER = (13, 10)                    # the wall the switch's own rock hides
VR_2F_STAIR_STAND = (33, 9)              # the (34,9) stair up to 3F (34,9)
# 3F's own floor switch (7,7): the northeast boulder (32,5) walked down the
# ridge on the game's own lane (up 2, west 22, down 1, west 4, down 3, east 1 —
# the Bulbapedia walkthrough's numbers, re-derived against this map), and the
# rock barrier it opens, (12,12)/(12,13), is 3F's only way south: the ridge and
# the southern area (with the hole) are otherwise split — the lone corridor
# between them, the (19,15) boulder's own tile, is one no push clears (pushing
# it south parks it in the corridor's own doorway, and the player only reaches
# the tile below it from the south side, which is the side the barrier opens).
VR_3F_SWITCH = (7, 7)
VR_3F_BARRIER = (12, 12)
VR_3F_BOULDER = (32, 5)
VR_3F_PUSH_RUNS = [("up", 2), ("left", 22), ("down", 1), ("left", 4),
                   ("down", 3), ("right", 1)]
# The floor hole: the (33,18) boulder pushed east into (34,18) — the floor's
# only MB_FALL_WARP — drops to 2F, and the player follows it down the same
# hole, landing at 2F (34,19) with the revealed boulder right beside it.  (The
# map's own warp event at (34,19) names a 3F id that does not exist and never
# fires; the engine leaves the tile an ordinary walkable one, which is what the
# row-19 lane's first stand needs.)
VR_3F_HOLE_STAND = (32, 18)
VR_3F_HOLE_BOULDER = (33, 18)
VR_3F_HOLE_SEND = (34, 18)
VR_2F_HOLE_LANDING = (34, 19)
VR_2F_EAST_STAND = (35, 17)              # the (36,17) stair into 3F's east pocket
# The rides' own landings, read off the port's warp table (and the ROM's
# `data/maps/VictoryRoad_{2F,3F}/map.json`): 2F (36,17) → 3F (39,17), and 3F
# (37,10) → 2F (38,9).  They used to be written one step south of these —
# the old `step_off_warp` pressed "down" off the stair first, so the legs'
# assertions read the *stepped-off* tile; M1083's step-off picks the
# connected side instead, so the constants are the tiles the rides really
# land on and the asserts read them with `face_and_press(..., settle=False)`.
VR_3F_EAST_LANDING = (39, 17)            # ...and where it lands
VR_3F_LANDING = (34, 9)
VR_3F_STAIR_STAND = (38, 10)             # 3F's (37,10) hop into 2F's east room
VR_2F_EAST_LANDING = (38, 9)             # the hop's own 2F tile (38,9)
VR_2F_MOUTH_STAND = (47, 12)             # the (48,12) door back onto Route 23
VR_2F_DOOR = (48, 12)                    # ...the MB_SOUTH_ARROW_WARP itself
ROUTE23_EAST_DOOR = (18, 28)             # the (48,12) door's own tile
ROUTE23_EAST_LANDING = (18, 29)          # ...and where its walk-out leaves the player
ROUTE23_TOP = (11, 1)                    # the maze's own top, at the seam
INDIGO_LANDING = (11, 19)                # the plateau the seam lands on
INDIGO_DOOR_STAND = (11, 7)              # the Center's door tile (11,6)
INDIGO_CENTER_STAND = (11, 16)           # where that door puts the player
INDIGO_NURSE_STAND = (13, 12)            # the league's own nurse's counter row

# Victory Road's own walks (M1064).  The floors are an encounter table (rate 7)
# under a trainer gauntlet, and the party crosses with one carry: the wild mons
# are run from (`flee` — a L60 lead outruns the cave's L28..40 tables, and the
# ~15 HP a fight costs per encounter is what emptied a nine-bottle bag on the
# capture's own crossing), while the sight-cone battles the walk cannot step
# around are played with the party's bottles and the boss room's habit.
VR_FLEE_TRAINER = {"revive": True, "follow_lead": True, "avoid_disable": True}

# The m22 road's own trainer-battle posture (M1074).  Routes 12..15 are the
# game's longest land gauntlet and the leg walks it with a single strong lead
# (CHARIZARD L53 and three bodies that cannot fight) and whatever the purse
# bought — and the *plain* road posture stops drinking the moment the lead
# levels up mid-road (`follow_lead`'s own note: the frozen party row keeps the
# pre-battle `max`, so the bar reads as an alternate's).  That is how take-6
# lost the road three times in a row with six SUPER POTIONs still in the bag.
# `flee=True`'s wild battles stay runs-away; this dict is only for the
# sight-cone trainers the walk cannot step around.
ROAD_GAUNTLET_OPTS = {"revive": True, "follow_lead": True}


def warden_house_out(g, item=None):
    """m27 left the party in the WARDEN's house: the door row (6,8) faced down
    is the house's own (6,9) mat, and the street beyond it."""
    for _ in range(10):
        st = g.st()
        m = st["map"]
        if m == "FuchsiaCity":
            return step_off_warp(g)
        if m == "FuchsiaCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "FuchsiaCity_WardensHouse":
            walk(g, 6, 8, tries=900, item=item)
            g.face("down")
            g.d.press("down")
            g.step(24)
            g.wait("control_ready", 600, must=False)
        else:
            raise Replan(f"m28 cannot leave the WARDEN's house from {g.pos()}")
    require(g.st()["map"] == "FuchsiaCity",
            f"Fuchsia's own street never came: {g.pos()}")
    return step_off_warp(g)


def the_sea_road(g, item=None, mark=None):
    """Fuchsia's beach to Cinnabar's shore: m24's own sea helpers in the
    order that leg walked them (Route 19's beach and water, the Seafoam
    crossing's four floors, Route 20's west sea) and m26's Cinnabar landing
    (`cinnabar_land`).  Every hop is idempotent, so a whiteout that drops the
    party back on Fuchsia's Center replans from wherever it woke."""
    st = g.st()
    if st["map"] == "CinnabarIsland":
        return step_off_warp(g)
    route19_beach(g, item)
    route19_sea(g, item, mark)
    route20_to_seafoam(g, item, mark)
    seafoam_cross(g, item, mark)
    route20_to_cinnabar(g, item, mark)
    cinnabar_land(g, item, mark)
    require(g.st()["map"] == "CinnabarIsland",
            f"Cinnabar's own shore never came: {g.pos()}")
    return step_off_warp(g)


def the_north_road(g, item=None, mark=None):
    """Cinnabar to Viridian: m26's `route21_cross` and `pallet_to_viridian`
    (Route 21 South/North surfed, Pallet's shore and grass, Route 1's lane).
    Both are idempotent; the island's BILL scene is already behind the party
    (`VAR_MAP_SCENE_CINNABAR_ISLAND == 2`)."""
    st = g.st()
    if st["map"] == "ViridianCity":
        return step_off_warp(g)
    route21_cross(g, item, mark)
    pallet_to_viridian(g, item, mark)
    require(g.st()["map"] == "ViridianCity",
            f"Viridian's own street never came: {g.pos()}")
    return step_off_warp(g)


def route22_cross(g, item=None, mark=None):
    """Viridian's west street onto Route 22's east half, the fence line crossed.

    Walking west off Viridian lands on Route 22's (47,7); the fence row's only
    gap is the x=33 tiles, and the late rival's own three trigger tiles sit on
    them (VAR_MAP_SCENE_ROUTE22 == 3, set by GIOVANNI's fall), so the fight is
    walked into, not around: the lane west along row 5 to (34,5) and then the
    press onto (33,5)."""
    for _ in range(10):
        st = g.st()
        m = st["map"]
        if m == "Route22":
            break
        if m == "ViridianCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "ViridianCity":
            walk(g, 1, 17, tries=1200, item=item)
            walk_to_map(g, "left", "Route22", presses=8, item=item)
        else:
            raise Replan(f"m28 cannot reach Route 22 from {g.pos()}")
    require(g.st()["map"] == "Route22", f"Route 22 never came: {g.pos()}")
    return step_off_warp(g)


def route22_rival(g, item=None, mark=None):
    """The late rival on Route 22's fence line — the leg's boss room.

    The prelude is m21's own X ATTACK pair (the stage moves the **physical**
    half, which is why `style="physical"`), and `avoid_disable` is M1064's
    answer to ALAKAZAM: without it the fight stalls on four "It was disabled!"
    turns while PSYCHIC halves the lead.  His team is the SQUIRTLE line's
    (`TRAINER_RIVAL_ROUTE22_LATE_SQUIRTLE`, picked by `VAR_STARTER_MON`): the
    physical answers are METAL CLAW into RHYHORN (rock: 2x), STRENGTH into the
    rest, and the lead's own bottles.  Winning sets
    `VAR_MAP_SCENE_ROUTE22` to 4 and disarms the row."""
    texts = []
    started = False
    for _ in range(400):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        for t in st.get("dtext") or []:
            if t not in texts:
                texts.append(t)
        if st["mode"] in ("battle", "dbattle"):
            started = True
            break
        # the boxes and the walk-in are the script's own: page the dialog
        # (`clear_prompts`), let the movement beats run, then the fence row's
        # press — stepping onto (33,5) arms the trigger
        if clear_prompts(g):
            continue
        if st["locked"] or st["script"]:
            g.step(6)
            continue
        if (st["x"], st["y"]) != ROUTE22_RIVAL:
            if (st["x"], st["y"]) != (ROUTE22_RIVAL[0] + 1, ROUTE22_RIVAL[1]):
                walk(g, *ROUTE22_LANE, tries=1200, item=item)
                walk(g, ROUTE22_RIVAL[0] + 1, ROUTE22_RIVAL[1], tries=600,
                     item=item)
        g.face("left")
        g.d.press("left")
        g.step(24)
    require(started,
            f"the late rival never challenged the party: {g.pos()} {texts[-3:]}")
    print(f"  [route22] the rival's own row: {g.pos()}, bag "
          f"{g.st()['bag'][-4:]}", flush=True)
    boss_boost(g, "X_ATTACK", times=4 if g.bag_count("X_ATTACK") >= 4 else
               g.bag_count("X_ATTACK"), mark=mark)
    road_battle(g, item=road_item(g), floor=0.5, lead_only=True,
                style="physical", revive=True, follow_lead=True,
                avoid_disable=True)
    for _ in range(300):
        st = g.st()
        if st["mode"] == "overworld" and not st["script"] and not st["locked"]:
            break
        if clear_prompts(g):
            continue
        g.step(6)
    st = g.st()
    require(any("POKéMON LEAGUE" in t for t in texts)
            or any("careless" in t for t in texts),
            f"the rival's own boxes never played: {texts[-3:]}")
    print(f"  [route22] the rival is down: money {st['money']}, bag "
          f"{st['bag'][-5:]}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    return st


def viridian_road_back(g, item=None, mark=None):
    """The rival's own purse turned into bottles: the fence row walked back
    east into Viridian (the city sits two tiles past the seam), the Center's
    heal and the Mart's POTION shelf — the only counter between Route 22 and
    the league — and then the road west again for the gate house."""
    for _ in range(10):
        st = g.st()
        m = st["map"]
        if m == "ViridianCity":
            break
        if m == "ViridianCity_PokemonCenter_1F":
            leave_center(g)
        elif m == "Route22":
            walk(g, 46, 7, tries=2400, item=item)
            walk_to_map(g, "right", "ViridianCity", presses=8, item=item)
        else:
            raise Replan(f"m28 cannot walk back to Viridian from {g.pos()}")
    require(g.st()["map"] == "ViridianCity",
            f"Viridian's own street never came: {g.pos()}")
    viridian_center(g, item)
    # the rival's prize is the purse: POTIONs are Viridian's only shelf and
    # the cave's own attrition is what they are for
    viridian_mart(g, potions=9, antidotes=1, item=item)
    st = g.st()
    print(f"  [route22] the purse spent: money {st['money']}, bag "
          f"{st['bag'][-5:]}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    route22_cross(g, item, mark)
    return g.st()


def route22_north_gate(g, item=None, mark=None):
    """Route 22's west half and the North Entrance: the pond surfed (m24's
    HM03, the halves' only join), the (8,5) door entered from (8,6), the
    Boulder Badge check's own row (7,2) paged through, and the (7,1) door out
    onto Route 23."""
    for _ in range(12):
        st = g.st()
        m = st["map"]
        if m == "Route23":
            return step_off_warp(g)
        if m == "Route22":
            walk(g, *ROUTE22_POND_EDGE, tries=2000, item=item)
            if not g.st().get("surfing"):
                surf_water(g, item=item, mark=mark, facing="down")
            walk(g, *ROUTE22_POND_LAND, tries=2000, item=item, water=True,
                 elev_aware=True)
            walk(g, *ROUTE22_GATE_STAND, tries=1600, item=item)
            face_and_press(g, "up", expect_map="Route22_NorthEntrance")
        elif m == "Route22_NorthEntrance":
            walk(g, *ROUTE22_GATE_CHECK, tries=600, item=item)
            page_scene(g)
            # the house's north door (7,1) is a warp tile, so it is pressed
            # into from the row below (the check's own tile), not walked onto
            face_and_press(g, "up", expect_map="Route23", presses=6)
        else:
            raise Replan(f"m28 cannot reach the North Entrance from {g.pos()}")
    require(g.st()["map"] == "Route23",
            f"Route 23's own first tile never came: {g.pos()}")
    return step_off_warp(g)


def face_and_press(g, direction, expect_map=None, presses=4, item=None,
                   settle=True):
    """Face a door/stair tile and press into it until the map changes (the
    warp tile itself is usually a wall the press walks into).

    An arrow mat (`MB_*_ARROW_WARP`) answers only the pad held its own way —
    `TryArrowWarp` (src/field_control_avatar.c:826-853) fires when the player
    stands on the mat with the direction pad matching the arrow, while the
    step onto it is ordinary floor — so a press in the wrong direction only
    walks/turns.  When the first pass has not moved the map, the other three
    directions get the same treatment (M1064: the Seafoam mouths and Victory
    Road's own doors are mats, and the legs used to lean on the port's
    direction-blind arrival).

    `settle=False` hands the state back **on the ride's landing tile**.  A
    caller that asserts the landing needs that: `step_off_warp` (the default,
    `settle=True`) walks the player off the stair, and since M1083 it walks
    toward the connected side, which moved Victory Road's (36,17) landing
    three tiles east before the leg's own check read it."""
    order = (direction,) + tuple(d for d in ("up", "down", "left", "right")
                                 if d != direction)
    for d in order:
        for _ in range(presses):
            if expect_map is not None and g.st()["map"] == expect_map:
                return step_off_warp(g) if settle else g.st()
            g.face(d)
            g.d.press(d)
            g.step(24)
            g.wait("control_ready", 600, must=False)
    if expect_map is not None:
        require(g.st()["map"] == expect_map,
                f"{expect_map} never came: {g.pos()} {g.st()['mode']}")
    return step_off_warp(g) if settle else g.st()


def route23_gates(g, item=None, mark=None):
    """Route 23's badge checkpoints, the lake and the Victory Road mouth.

    Seven policemen hold the road (`data/scripts/route23.inc`): each one's
    trigger row is armed while `VAR_MAP_SCENE_ROUTE23` still reads his own
    tier (1..7, the Boulder check's house is tier 0), the recognition plays
    the fanfare and `copyvar`s the var up.  The lake between the Rainbow and
    Soul gates is the surf the route's own signposts (the m24 HM03), and the
    seven recognitions are read back as the eight tiers at the end."""
    st = g.st()
    require(st["map"] == "Route23", f"Route 23's own road: {g.pos()}")
    seen = []
    for tile, badge in ROUTE23_GATES:
        for _ in range(4):
            st = g.st()
            if mark is not None and g.whiteouts > mark:
                raise Whiteout(g.last_whiteout)
            if st["map"] != "Route23":
                raise Replan(f"m28 left Route 23 at the {badge} gate: "
                             f"{g.pos()}")
            grid = g.grid()
            on_lake = grid["grid"][tile[1]][tile[0]] == "~"
            if on_lake and grid["grid"][st["y"]][st["x"]] != "~":
                # the gate sits out on the lake: the shore is where the surf
                # starts (`surf_water` wants the water tile in front, and the
                # lake's water is *north* of the shore tile)
                walk(g, *ROUTE23_SHORE, tries=2400, item=item, flee=True)
                surf_water(g, item=item, mark=mark, facing="up")
            try:
                walk(g, *tile, tries=2400, item=item, water=True,
                     elev_aware=True, flee=True)
            except (Replan, Whiteout):
                raise
            except AssertionError as e:
                print(f"  [route23] the {badge} walk replans: {e}",
                      flush=True)
                continue
            seen.append((badge, page_scene(g)))
            break
        else:
            raise AssertionError(f"the {badge} gate's own row never came: "
                                 f"{g.pos()}")
    walk(g, *ROUTE23_MOUTH_STAND, tries=2400, item=item, water=True,
         elev_aware=True, flee=True)
    st = g.st()
    require((st["x"], st["y"]) == ROUTE23_MOUTH_STAND,
            f"the Victory Road mouth's own approach: {g.pos()}")
    print(f"  [route23] the gates walked: money {st['money']}, bag "
          f"{st['bag'][-4:]}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    for badge, text in seen:
        print(f"  [route23] the {badge} gate: "
              f"{' '.join(text.split())[:110]!r}", flush=True)
    return st


def victory_road(g, item=None, mark=None):
    """Victory Road crossed: 1F's stair, 2F's boulder onto the floor switch,
    the barrier it opens, 3F's own switch and its lane, the floor hole the
    (33,18) boulder is pushed into, the player's own fall after it, 2F's hall
    boulder walked onto the second switch, and the east chamber — Route 23's
    north road.

    The shape is the map's own, so a ladder pass that whiteout'd inside the
    cave resumes on the floor it woke on: the mouth is pressed from (5,29),
    1F's landing walks to the (3,2) stair, 2F's landing to the push lane (the
    switch's own boulder is only pushed while the save has not pressed it —
    `VAR_MAP_SCENE_VICTORY_ROAD_2F_BOULDER1`, exactly the gate the map's
    OnLoad rebuilds the barrier from), the cave's middle alternates floors on
    its own vars (`VAR_MAP_SCENE_VICTORY_ROAD_3F` and
    `VAR_MAP_SCENE_VICTORY_ROAD_2F_BOULDER2`), and the east chamber is a
    straight walk to the (47,12) door."""
    plane = _saved_boulder_var(g, "VAR_MAP_SCENE_VICTORY_ROAD_2F_BOULDER1")
    if g.st()["map"] == "Route23":
        walk(g, *ROUTE23_MOUTH_STAND, tries=2400, item=item, flee=True,
             flee_trainer=VR_FLEE_TRAINER, elev_aware=True)
        face_and_press(g, "up", expect_map="VictoryRoad_1F")
    # 1F: the landing's own grass up to the (3,2) stair
    if g.st()["map"] == "VictoryRoad_1F" and \
            _saved_boulder_var(g, "VAR_MAP_SCENE_VICTORY_ROAD_1F") != 100:
        # the room's own puzzle first: the boulder onto the floor button, so
        # the rock barrier between the plateau and the east column opens
        if _saved_boulder_var(g, "VAR_MAP_SCENE_VICTORY_ROAD_1F") != 100:
            boulder_push_lane(g, item, mark, VR_1F_PUSH_LANE, flee=True,
                              flee_trainer=VR_FLEE_TRAINER)
            if VR_1F_BUTTON not in boulder_tiles(g):
                # The north leg's first stand is the (12,20) pocket, whose only
                # other door is the cave mouth (11,20) — an
                # `MB_SOUTH_ARROW_WARP`, and an arrow mat answers only the pad
                # held its own way (`TryArrowWarp`, src/field_control_avatar.c:
                # 826-853), so *crossing* it eastwards is ordinary floor.  Step
                # in from (10,20) with the pad east: no map change, so the
                # boulder the lane just parked at (12,19) stays where it is
                # (a visit is what a push lives for — M1064's engine note).
                walk(g, 10, 20, tries=900, item=item, elev_aware=True,
                     flee=True, flee_trainer=VR_FLEE_TRAINER)
                for _ in range(4):
                    st = g.st()
                    if (st["x"], st["y"]) == (12, 20):
                        break
                    require(st["map"] == "VictoryRoad_1F",
                            f"the pocket walk left the floor: {g.pos()}")
                    g.face("right")
                    g.d.press("right")
                    g.step(24)
                    g.wait("control_ready", 400, must=False)
                require((g.st()["x"], g.st()["y"]) == (12, 20),
                        f"the (12,20) pocket never came: {g.pos()}")
                boulder_push_lane(g, item, mark, VR_1F_PUSH_LANE_B, flee=True,
                                  flee_trainer=VR_FLEE_TRAINER)
            require(VR_1F_BUTTON in boulder_tiles(g),
                    f"the 1F boulder is not on the button {VR_1F_BUTTON}: "
                    f"{boulder_tiles(g)}")
            grid = g.grid()
            require(grid["grid"][VR_1F_BARRIER[1]][VR_1F_BARRIER[0]] != "#",
                    f"the 1F button never opened the barrier at "
                    f"{VR_1F_BARRIER}: "
                    f"{grid['grid'][VR_1F_BARRIER[1]][VR_1F_BARRIER[0]]!r}")
            print(f"  [victory] the 1F button: boulder {boulder_tiles(g)}, "
                  f"the barrier at {VR_1F_BARRIER} open", flush=True)
        walk(g, *VR_1F_STAIR_STAND, tries=2400, item=item, flee=True,
             flee_trainer=VR_FLEE_TRAINER, elev_aware=True)
        face_and_press(g, "left", expect_map="VictoryRoad_2F")
    if g.st()["map"] == "VictoryRoad_2F" and plane != 100:
        # the switch's boulder — the push lane the notes measure — then the
        # barrier it opens
        boulder_push_lane(g, item, mark, VR_PUSH_LANE, flee=True,
                          flee_trainer=VR_FLEE_TRAINER)
        require(VR_SWITCH in boulder_tiles(g),
                f"the boulder is not on the switch tile {VR_SWITCH}: "
                f"{boulder_tiles(g)}")
        grid = g.grid()
        require(grid["grid"][VR_BARRIER[1]][VR_BARRIER[0]] != "#",
                f"the switch never opened the barrier at {VR_BARRIER}: "
                f"{grid['grid'][VR_BARRIER[1]][VR_BARRIER[0]]!r}")
        print(f"  [victory] the 2F switch: boulder {boulder_tiles(g)}, the "
              f"barrier at {VR_BARRIER} open", flush=True)
    # The cave's own middle: 3F's switch and the hole (the crossing the first
    # two barriers only open the way to).  The floors alternate, so the loop
    # walks the ladder between them: up the (34,9) stair to 3F, down 3F's own
    # lane with the (7,7) switch, south through the barrier it opens, the
    # (33,18) boulder pushed east into the floor hole, and the player after it
    # — the fall lands on 2F's (34,19) beside the boulder the fall itself
    # revealed, which is then walked west along row 19 onto the second switch.
    for _ in range(10):
        m = g.st()["map"]
        if m == "VictoryRoad_3F":
            if _saved_boulder_var(g, "VAR_MAP_SCENE_VICTORY_ROAD_3F") != 100:
                _boulder_push_runs(g, item, mark, VR_3F_PUSH_RUNS,
                                   boulder=VR_3F_BOULDER, flee=True,
                                   flee_trainer=VR_FLEE_TRAINER)
                require(VR_3F_SWITCH in boulder_tiles(g),
                        f"the ridge's boulder is not on 3F's own switch "
                        f"{VR_3F_SWITCH}: {boulder_tiles(g)}")
                grid = g.grid()
                require(grid["grid"][VR_3F_BARRIER[1]][VR_3F_BARRIER[0]]
                        != "#",
                        f"3F's switch never opened the barrier at "
                        f"{VR_3F_BARRIER}: "
                        f"{grid['grid'][VR_3F_BARRIER[1]][VR_3F_BARRIER[0]]!r}")
                print(f"  [victory] the 3F switch: boulder {boulder_tiles(g)}, "
                      f"the barrier at {VR_3F_BARRIER} open", flush=True)
                continue
            if _saved_boulder_var(
                    g, "VAR_MAP_SCENE_VICTORY_ROAD_2F_BOULDER2") != 100:
                if VR_3F_HOLE_BOULDER in boulder_tiles(g):
                    _push_boulder_once(g, item, mark, VR_3F_HOLE_STAND,
                                       "right", flee=True,
                                       flee_trainer=VR_FLEE_TRAINER)
                    require(VR_3F_HOLE_BOULDER not in boulder_tiles(g),
                            f"the hole's own boulder never fell: "
                            f"{boulder_tiles(g)}")
                    print(f"  [victory] the 3F hole: boulder {boulder_tiles(g)}"
                          f" — the drop reveals 2F's (33,19)", flush=True)
                # Down the hole after it.  The push scene leaves the player on
                # its *stand* (one tile behind the boulder), so the first press
                # only walks onto the boulder's old tile — the fall is the next
                # one: press into the hole until 2F takes the party.
                #
                # M1067: the hole's own tile is an encounter tile like the rest
                # of the cave floor, and a **wild battle on the step onto it
                # preempts the fall** — the party then stands on the hole with
                # the send warp unfired, and the old six blind presses walked
                # east instead (the third capture died exactly there, at 3F
                # (33,18) `battle`).  So the loop reads the field: a battle is
                # fled (`road_flee`), a party already on the send tile steps
                # *off* and back on, and only then is the press made again.
                for _ in range(10):
                    st = g.st()
                    if st["map"] == "VictoryRoad_2F":
                        break
                    if g.in_battle_chain(st):
                        road_flee(g, item=item, trainer_opts=VR_FLEE_TRAINER)
                        continue
                    if clear_prompts(g):
                        continue
                    if (st["x"], st["y"]) == VR_3F_HOLE_SEND:
                        g.face("left")
                        g.d.press("left")
                        g.step(24)
                        continue
                    # the press is made from the stand **or** from the
                    # boulder's old tile (one step short of the hole): the
                    # first press walks onto the old tile, the second falls —
                    # walking back to the stand between them oscillated
                    # forever (M1067's fourth capture died on exactly that)
                    if (st["x"], st["y"]) not in (VR_3F_HOLE_STAND,
                                                  VR_3F_HOLE_BOULDER):
                        walk(g, *VR_3F_HOLE_STAND, tries=200, item=item,
                             flee=True, flee_trainer=VR_FLEE_TRAINER)
                        continue
                    g.face("right")
                    g.d.press("right")
                    for _ in range(60):
                        st = g.st()
                        if st["map"] == "VictoryRoad_2F" or g.in_battle_chain(st):
                            break
                        g.step(4)
                g.wait("control_ready", 900, must=False)
                require(g.st()["map"] == "VictoryRoad_2F"
                        and (g.st()["x"], g.st()["y"]) == VR_2F_HOLE_LANDING,
                        f"the hole's own fall: {g.pos()} {g.st()['mode']}")
                print(f"  [victory] the fall: {g.pos()}, the revealed boulder "
                      f"{_row19_boulder(g)}", flush=True)
                continue
        if m == "VictoryRoad_2F":
            if _saved_boulder_var(g, "VAR_MAP_SCENE_VICTORY_ROAD_3F") != 100:
                walk(g, *VR_2F_STAIR_STAND, tries=2400, item=item, flee=True,
                     flee_trainer=VR_FLEE_TRAINER, elev_aware=True)
                face_and_press(g, "right", expect_map="VictoryRoad_3F")
                continue
            if _saved_boulder_var(
                    g, "VAR_MAP_SCENE_VICTORY_ROAD_2F_BOULDER2") != 100:
                if _row19_boulder(g) is None:
                    # the fall has not happened yet: the reveal is the only
                    # way the hall's own boulder appears, so back up the stair
                    walk(g, *VR_2F_STAIR_STAND, tries=2400, item=item,
                         flee=True, flee_trainer=VR_FLEE_TRAINER,
                         elev_aware=True)
                    face_and_press(g, "right", expect_map="VictoryRoad_3F")
                    continue
                (bx, by) = _row19_boulder(g)
                _boulder_push_runs(g, item, mark,
                                   [("left", bx - VR_2F_SWITCH2[0])],
                                   boulder=(bx, by), flee=True,
                                   flee_trainer=VR_FLEE_TRAINER)
                require(VR_2F_SWITCH2 in boulder_tiles(g),
                        f"the hall's second boulder is not on its switch "
                        f"{VR_2F_SWITCH2}: {boulder_tiles(g)}")
                grid = g.grid()
                require(grid["grid"][VR_2F_BARRIER2[1]][VR_2F_BARRIER2[0]]
                        != "#",
                        f"the hall's switch never opened the pocket wall at "
                        f"{VR_2F_BARRIER2}: "
                        f"{grid['grid'][VR_2F_BARRIER2[1]][VR_2F_BARRIER2[0]]!r}")
                print(f"  [victory] the 2F hall's switch: boulder "
                      f"{boulder_tiles(g)}, the wall at {VR_2F_BARRIER2} open",
                      flush=True)
        break
    if g.st()["map"] == "VictoryRoad_2F":
        # The hall's own east half: the second switch's barrier, then the
        # (36,17) stair into 3F's east pocket (M1064 measured the floors'
        # shape: the (34,9) stair leads to 3F's *ridge*, whose east pocket is
        # walled off from that landing's side by the (35,y) column, while the
        # (36,17) stair lands in the pocket itself, which walks straight up to
        # the (37,10) stair back down into 2F's east chamber).
        # Every hop is elevation-aware: the cave's floors are plateaus ringed
        # by cliffs, and a plan that ignores them walks into a refused step
        # and thrashes — M1064's own stall at (7,11), where an elevation-4
        # tile's only neighbour north is a 3.
        walk(g, *VR_2F_EAST_STAND, tries=2400, item=item, flee=True,
             flee_trainer=VR_FLEE_TRAINER, elev_aware=True)
        # `settle=False`: this ride's *landing* is the next assertion (M1083 —
        # stepping off first walked the player three tiles east of it)
        face_and_press(g, "right", expect_map="VictoryRoad_3F", settle=False)
    # 3F: the east pocket's own walk up to the (37,10) stair, which drops back
    # into 2F's east chamber
    if g.st()["map"] == "VictoryRoad_3F":
        require((g.st()["x"], g.st()["y"]) == VR_3F_EAST_LANDING,
                f"the (36,17) stair's own landing: {g.pos()}")
        step_off_warp(g)
        walk(g, *VR_3F_STAIR_STAND, tries=2400, item=item, flee=True,
             flee_trainer=VR_FLEE_TRAINER, elev_aware=True)
        face_and_press(g, "left", expect_map="VictoryRoad_2F", settle=False)
    require((g.st()["x"], g.st()["y"]) == VR_2F_EAST_LANDING,
            f"the east room's own landing: {g.pos()}")
    # The east chamber's (48,12) door is an `MB_SOUTH_ARROW_WARP`: step onto it
    # (walking east across an arrow mat is ordinary floor) and hold the pad its
    # own way — the mat answers that, not the step (M1064).
    walk(g, *VR_2F_MOUTH_STAND, tries=2400, item=item, flee=True,
         flee_trainer=VR_FLEE_TRAINER, elev_aware=True)
    for _ in range(4):
        st = g.st()
        if (st["x"], st["y"]) == VR_2F_DOOR:
            break
        require(st["map"] == "VictoryRoad_2F",
                f"the mouth walk left the floor: {g.pos()}")
        g.face("right")
        g.d.press("right")
        g.step(24)
        g.wait("control_ready", 400, must=False)
    require((g.st()["x"], g.st()["y"]) == VR_2F_DOOR,
            f"the (48,12) mouth never came: {g.pos()}")
    face_and_press(g, "down", expect_map="Route23", presses=6)
    require((g.st()["x"], g.st()["y"]) in (ROUTE23_EAST_DOOR,
                                           ROUTE23_EAST_LANDING),
            f"Route 23's own north road: {g.pos()}")
    print(f"  [victory] Victory Road crossed: {g.pos()}, trainers "
          f"{g.st()['trainers']}, bag {g.st()['bag'][-4:]}", flush=True)
    return g.st()


def _saved_boulder_var(g, name):
    """A var's value as the save file carries it (the debug state has no vars
    layer): the checkpoint-shaped read the push's own gate needs."""
    g.save()
    saved = json.loads(g.save_path.read_text())
    return next((v for k, v in saved.get("vars", []) if k == name), 0)


def arm_strength(g, direction, item=None):
    """Arm the field (`FLAG_SYS_USE_STRENGTH`) by **asking the boulder in
    front**: the object's own `EventScript_StrengthBoulder` (badge 4, the
    party's STRENGTH, the YES/NO ask `Text_UseStrength` and the field effect
    that sets the flag).  M1064 measured both of the ROM's roads here: the
    party page's FIELD MOVES row (`pick_field_move` -> the engine script
    `EventScript_FldEffStrength`) leaves the flag unset on Victory Road's
    floors — its `dofieldeffect`/`waitstate` beat never hands the field back —
    while the boulder's own ask sets it in one scene.  The flag survives
    inside a map and `ClearTempFieldEventData` wipes it on the way out, so
    each floor arms its own push."""
    if "FLAG_SYS_USE_STRENGTH" in g.st()["flags"]:
        return g.st()
    g.face(direction)
    g.d.press("a")
    g.step(12)
    for _ in range(400):
        st = g.st()
        if "FLAG_SYS_USE_STRENGTH" in st["flags"]:
            break
        if st.get("dchoice_live"):
            cur = st.get("dchoice_cursor", 0)
            if cur != 0:
                g.d.press("up" if cur > 0 else "down")
                g.step(6)
                continue
            g.tap("a")
            g.step(10)
            continue
        if st["mode"] in ("dialog", "menu"):
            if st["mode"] == "dialog":
                g.tap("a")
            else:
                g.d.press("b")
            g.step(6)
            continue
        g.step(6)
    require("FLAG_SYS_USE_STRENGTH" in g.st()["flags"],
            f"asking the boulder ({direction}) never armed STRENGTH: "
            f"{g.pos()} {g.st()['mode']}")
    # the ask's own closing box ("...STRENGTH made it possible to move
    # boulders around!") is still up the frame the flag lands: page it out, or
    # the push's first press is spent on the box
    for _ in range(200):
        st = g.st()
        if st["mode"] == "overworld" and not st["script"] and not st["locked"]:
            break
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if st["mode"] == "menu":
            g.d.press("b")
        g.step(6)
    require(g.st()["mode"] == "overworld",
            f"the boulder's ask never gave the field back: {g.st()['mode']}")
    return g.st()


def _push_boulder_once(g, item=None, mark=None, stand=None, direction=None,
                       flee=False, flee_trainer=None):
    """One measured push: the walk to `stand` (the tile behind the boulder),
    the Strength arming, the facing and the press.

    The press has to *be* the held direction while the player is still: a
    one-frame pad edge spent on a turn beat never reaches `TryPushBoulder`, so
    the direction is faced first (M1064's second push stalled exactly there —
    the walk arrived facing the last step's way).  The landing
    (`DoBoulderFinish`) runs when the boulder's own 24-frame step ends — a few
    frames after its tile moves — so the scene is given its frames before the
    row is left (M1064: the floor switch reads that landing).

    `flee`/`flee_trainer` ride through to the walk to the stand (M1064): a
    cave lane's long walks are an encounter table, and Victory Road's own
    lanes are measured with the wilds run from and the sight-cone fights
    played with the party's bottles."""
    st = g.st()
    if mark is not None and g.whiteouts > mark:
        raise Whiteout(g.last_whiteout)
    walk(g, *stand, tries=1600, item=item, flee=flee,
         flee_trainer=flee_trainer)
    arm_strength(g, direction)
    g.face(direction)
    before = boulder_tiles(g)
    g.d.press(direction)
    for _ in range(300):
        g.step(2)
        if g.in_battle_chain(g.st()):
            road_battle(g, item=item, floor=0.6)
            continue
        if boulder_tiles(g) != before:
            for _ in range(40):
                if clear_prompts(g):
                    continue
                g.step(4)
            break
    require(boulder_tiles(g) != before,
            f"the boulder never moved from {before} at {stand} ({direction})")
    return g.st()


def boulder_push_lane(g, item=None, mark=None, lane=(), flee=False,
                      flee_trainer=None):
    """Push the map's boulder along a measured lane: each row is (stand,
    direction), and the Strength field is armed where the push is about to
    happen (`arm_strength` — the map clears the flag on every load).

    A row whose boulder is not in front of its stand is skipped: the lane is
    a fixed path, so on a resume (a whiteout puts the party back at a Center,
    the pushed tiles the save carries stay pushed) the rows already walked
    find their boulder elsewhere and only the remaining rows push.

    `flee`/`flee_trainer` are `_push_boulder_once`'s (M1064): Victory Road's
    lanes pass them, the WARDEN's house lane does not (`None`)."""
    for stand, direction in lane:
        d = {"up": (0, -1), "down": (0, 1),
             "left": (-1, 0), "right": (1, 0)}[direction]
        if (stand[0] + d[0], stand[1] + d[1]) not in boulder_tiles(g):
            continue
        for _ in range(6):
            try:
                _push_boulder_once(g, item, mark, stand, direction,
                                   flee=flee, flee_trainer=flee_trainer)
            except AssertionError as e:
                print(f"  [victory] the push lane replans at {stand}: {e}",
                      flush=True)
                continue
            break
        else:
            raise AssertionError(f"the push at {stand} never landed")
    return g.st()


def _boulder_push_runs(g, item=None, mark=None, runs=(), boulder=None,
                       flee=False, flee_trainer=None):
    """A long lane as *runs* — (direction, push count) rows — pushed from
    `boulder`'s spawn tile: the whole path is laid out up front, and each push
    is skipped when the boulder already stands past it.  A lane interrupted by
    a whiteout (the party wakes at a Center, the pushed tiles the save carries
    stay pushed) therefore resumes wherever the boulder stopped instead of
    pressing against an empty tile, and the map's *other* boulders are off the
    path, so the path itself identifies the one being walked.

    `flee`/`flee_trainer` are `_push_boulder_once`'s (M1064)."""
    path = [boulder]
    for direction, count in runs:
        d = {"up": (0, -1), "down": (0, 1),
             "left": (-1, 0), "right": (1, 0)}[direction]
        for _ in range(count):
            path.append((path[-1][0] + d[0], path[-1][1] + d[1]))
    i = 0
    for direction, count in runs:
        for _ in range(count):
            i += 1
            want = path[i]
            tiles = boulder_tiles(g)
            here = next((t for t in tiles if t in path), None)
            require(here is not None,
                    f"the lane's own boulder is not on its path "
                    f"{path[i - 1]} -> {want}: {tiles}")
            k = path.index(here)
            if k >= i:
                continue                      # this push already happened
            require(k == i - 1,
                    f"the boulder is behind its own lane at {here} "
                    f"(expected {path[i - 1]})")
            d = {"up": (0, -1), "down": (0, 1),
                 "left": (-1, 0), "right": (1, 0)}[direction]
            stand = (here[0] - d[0], here[1] - d[1])
            _push_boulder_once(g, item, mark, stand, direction,
                               flee=flee, flee_trainer=flee_trainer)
    return g.st()


def indigo_road(g, item=None, mark=None):
    """Route 23's north road and the Indigo Plateau: the maze's lane north to
    the map's seam, the plateau's own ground, and the league's Pokémon Center
    — the milestone's end (LORELEI's door is m29's)."""
    st = g.st()
    require(st["map"] == "Route23", f"Route 23's own north road: {g.pos()}")
    walk(g, *ROUTE23_TOP, tries=3000, item=item)
    face_and_press(g, "up", expect_map="IndigoPlateau_Exterior", presses=6)
    require(g.st()["map"] == "IndigoPlateau_Exterior",
            f"the plateau's own ground never came: {g.pos()}")
    walk(g, *INDIGO_DOOR_STAND, tries=1200, item=item)
    face_and_press(g, "up", expect_map="IndigoPlateau_PokemonCenter_1F")
    require(g.st()["map"] == "IndigoPlateau_PokemonCenter_1F",
            f"the league's own Center never came: {g.pos()}")
    step_off_warp(g)
    nurse_heal(g, "IndigoPlateau_PokemonCenter_1F", stand=INDIGO_NURSE_STAND,
               nurse_dir="up")
    return g.st()


def m28_indigo(g, ev, resume=None):
    """The league road: Route 22's late rival, Route 23's eight badge gates
    and Victory Road's crossing — the Indigo Plateau.

    It starts where m27 left the player (the WARDEN's house, HM04 in hand)
    and its sub-boundaries are its own edges: the sea road home (`m28a_road`
    — Fuchsia's beach, the Seafoam crossing, Cinnabar's shore, Route 21 and
    Route 1 into Viridian, healed and restocked), the badge road
    (`m28a_route23` — Route 22's fence line and its late rival, the North
    Entrance's Boulder check, the pond surf, Route 23's seven gates and the
    lake), and Victory Road (`m28b_victory` — 1F's stair, 2F's boulder onto
    the floor switch, the barrier, 3F's own switch and the hole (the floor
    boulder dropped into it and the player's fall after it), 2F's hall boulder
    walked onto the second switch, and the east chamber).  The
    milestone itself is the Indigo Plateau's Pokémon Center — the league's
    front room, with LORELEI's door left for m29."""
    trainers0 = g.st()["trainers"]

    def the_road():
        st = g.st()
        if st["map"] == "FuchsiaCity_WardensHouse":
            require(g.bag_count("HM04") == 1,
                    f"HM04 is in the bag: {st['bag'][-5:]}")
            require("STRENGTH" in st["party"][0]["moves"],
                    f"the lead knows STRENGTH: {st['party'][0]['moves']}")
            warden_house_out(g, road_item(g))
            fuchsia_center(g, road_item(g))
        st = g.st()
        if _on_sea_road(st["map"]):
            the_sea_road(g, road_item(g), mark)
            cinnabar_center(g, road_item(g))
            # the last shelf the road passes: Cinnabar's counter is the only
            # one with HYPER POTIONs before the league, and the purse it is
            # paid from is the leader TMs the party never teaches (m20/m21's
            # own `GYM_SELL_ORDER` rule — a TM nobody in the party learns is
            # money) and the RARE CANDY m27's nook held, a bottle's worth of
            # money the league's road needs more than the party does.
            cinnabar_mart(g, super_potions=0, hyper_potions=4, revives=1,
                          repels=4, sell=M28_SELL_ORDER, item=road_item(g))
        elif st["map"] in ("CinnabarIsland", "CinnabarIsland_PokemonCenter_1F"):
            cinnabar_center(g, road_item(g))
        else:
            print(f"  [road] the sea road is already behind the party "
                  f"({g.pos()})", flush=True)
        st = g.st()
        if st["map"] in ("CinnabarIsland", "CinnabarIsland_PokemonCenter_1F",
                         "Route21_South", "Route21_North", "PalletTown",
                         "Route1"):
            the_north_road(g, road_item(g), mark)
        elif st["map"] == "ViridianCity_PokemonCenter_1F":
            leave_center(g)
        if g.st()["map"] in ("ViridianCity", "ViridianCity_Mart"):
            viridian_center(g, road_item(g))
        st = g.st()
        if st["map"] not in ("ViridianCity", "ViridianCity_PokemonCenter_1F"):
            # a ladder pass whose whiteout woke the party past the city: the
            # road home is behind it (the wake-up healed it)
            print(f"  [road] the road home is already walked ({g.pos()})",
                  flush=True)
            return
        print(f"  [road] Viridian, before Route 22: money {st['money']}, bag "
              f"{st['bag'][-5:]}, party "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
              flush=True)
        at_boundary(g, "m28a_road")

    def the_gates():
        st = g.st()
        if st["map"] in ("Route23", "VictoryRoad_1F", "VictoryRoad_2F",
                         "VictoryRoad_3F", "IndigoPlateau_Exterior",
                         "IndigoPlateau_PokemonCenter_1F"):
            print(f"  [route23] the gate road is already behind the party "
                  f"({g.pos()})", flush=True)
            return
        route22_cross(g, road_item(g), mark)
        st = g.st()
        require(st["map"] == "Route22", f"Route 22's own road: {g.pos()}")
        require("FLAG_BADGE08_GET" in st["flags"],
                "the eighth badge stands before the rival's own row")
        beaten = g.cmd(cmd="get_flags")["defeated_trainers"]
        if not any("RIVAL_ROUTE22_LATE" in t for t in beaten):
            route22_rival(g, road_item(g), mark)
            # the rival's own purse is the road's next shopping money: a
            # player who just spent the bag walks back to Viridian (two tiles
            # east) for the nurse and the bottles the cave's trainers want
            viridian_road_back(g, road_item(g), mark)
        route22_north_gate(g, road_item(g), mark)
        st = g.st()
        require(st["map"] == "Route23", f"Route 23's own road: {g.pos()}")
        if (st["x"], st["y"]) != ROUTE23_MOUTH_STAND:
            route23_gates(g, road_item(g), mark)
        at_boundary(g, "m28a_route23")

    def the_cave():
        victory_road(g, road_item(g), mark)
        at_boundary(g, "m28b_victory")

    parts = [("m28a_road", the_road), ("m28a_route23", the_gates),
             ("m28b_victory", the_cave)]
    # The league road is a dice walk (m25's BLAINE ladder's own reason): the
    # party is a solo carry (the L60 lead) through Route 22's late rival and
    # the cave's L40+ trainers, and the linear capture's first 28-leg run
    # rolled four whiteouts inside one pass of this leg — a fifth attempt
    # exists now instead of failing the whole walk (M1064's re-capture).
    attempts = 12
    for attempt in range(1, attempts + 1):
        try:
            mark = g.whiteouts
            for part in leg_parts(resume, parts, "m28_indigo"):
                part()
                if g.whiteouts > mark:
                    raise Whiteout(g.last_whiteout)
            indigo_road(g, road_item(g), mark)
            break
        except (Whiteout, Replan) as e:
            if attempt == attempts:
                raise
            print(f"  [road] attempt {attempt}/{attempts}: {e} — back onto "
                  f"the road", flush=True)
            if resume is not None:
                edge = boundary_index(resume)
                for sid, fn in parts:
                    if boundary_index(sid) > edge:
                        break
                    try:
                        fn()
                    except (Whiteout, Replan) as skip:
                        print(f"  [road] {sid} is already behind the party: "
                              f"{skip}", flush=True)
                        break
    st = g.st()
    require(st["map"] == "IndigoPlateau_PokemonCenter_1F",
            f"the league's own Center: {g.pos()}")
    require(g.bag_count("HM04") == 1, f"HM04 in the bag: {st['bag'][-6:]}")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 8,
            f"the eight badges still stand: "
            f"{[f for f in st['flags'] if 'BADGE' in f]}")
    require("FLAG_DEFEATED_LEADER_GIOVANNI" in st["flags"],
            "GIOVANNI's own defeat stands")
    require("got_hm04" in st["flags"], "the WARDEN's own flag stands")
    require(any(m["hp"] > 0 for m in st["party"]),
            f"the party is on its feet: {st['party']}")
    beaten = g.cmd(cmd="get_flags")["defeated_trainers"]
    require(any("RIVAL_ROUTE22_LATE" in t for t in beaten),
            f"the late rival is among the beaten trainers: {beaten[-4:]}")
    # The road's own battles belong to the legs the segments are cut at: a run
    # that boots from `m28b_victory` (the plan's own cut, the cave mouth) has
    # the rival and the cave behind it in its archive and only walks Route 23's
    # north road, so the count cannot move — the rival's own defeat above is
    # the save-level proof there, and the strict delta stays for every run that
    # still has the road ahead of it.  M1083 widened the hatch to
    # `m28a_route23`: a run resumed there walks the cave with the leg's own
    # flee policy, and a planner that finds a clean line past every sight line
    # defeats nobody — a legal walk whose delta is honestly 0 (measured: 148 ->
    # 148 with the whole cave crossed), while the linear capture (no resume)
    # still owes the delta.
    resumed_past_the_road = (resume is not None
                             and boundary_index(resume)
                             >= boundary_index("m28a_route23"))
    require(st["trainers"] > trainers0 or resumed_past_the_road,
            f"the road's own trainers were really fought ({trainers0} -> "
            f"{st['trainers']})")
    require(st["trainers"] >= trainers0,
            f"the road's trainers are not lost ({trainers0} -> "
            f"{st['trainers']})")
    # The cave's own evidence is `victory_road`'s (each switch asserted there
    # with its boulder on the tile and its wall open).  There is nothing left
    # to read out of the save here: a map load drops the pushes of the visit
    # before it (`LoadObjEventTemplatesFromHeader` on every load; the port's
    # `drop_boulder_pushes_for`, M1064), and the party re-enters all three
    # floors after their switches (2F the second time for the fall, 3F the
    # second time for the east pocket), so every floor's chain is empty by the
    # time the milestone lands — exactly the reference's own model, where the
    # puzzle is a visit's work.  The road's trainers (checked above) are the
    # save-level proof that the cave was really crossed.
    print(f"  [indigo] the INDIGO PLATEAU: money {st['money']}, bag "
          f"{st['bag'][-6:]}, trainers {st['trainers']}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    ev("m28", st)


# ── m29: the Elite Four, the Champion, the Hall of Fame and the credits ──
#
# m28 left the party in the league's own Center with LORELEI's door the next
# tile over; this leg is the cartridge's ending: the four rooms' ladder
# (LORELEI -> BRUNO -> AGATHA -> LANCE), the champion's room, the Hall of
# Fame, and the staff roll the plateau's own scene plays out.
#
# **The ladder is a one-way gauntlet** (M1065 measured the walls): each room's
# `OnFrame` runs `PokemonLeague_EventScript_EnterRoom` — the player's own
# `Common_Movement_WalkUp5` up the entry platform, then `CloseEntry`'s
# metatiles, which stay `collision=1` — so the Center behind the first door is
# gone the moment the party walks in, and a loss is the only way out.  The
# room's own `OnLoad` reads `VAR_MAP_SCENE_POKEMON_LEAGUE` (0 -> 1 -> 2 -> 3 ->
# 4) and the leader's `FLAG_DEFEATED_*` opens the door north ((6,1)/(6,2) in
# the first three rooms, (6,4)/(6,5) in LANCE's).  There is **no heal between
# the rooms** — no nurse, no shop, no way back — so everything the gauntlet
# eats is carried through LORELEI's door, and a whiteout is the ladder's own
# reset: `EventScript_ResetEliteFour` (`clearflag`s + the var back to 0,
# M1065's second engine fix) drops the party back at the Center with the four
# leaders standing again (m30's ladder relies on that).
#
# **The bag the gauntlet wants** (M1066's own measurements, see
# `docs/regression-m1066/notes.md`): the lead is CHARIZARD L60 with
# SCRATCH / CUT / STRENGTH / METAL_CLAW (all physical, 0 IVs), and the league's
# own counter is the only shelf left — FULL_RESTORE ¥3000 / MAX_POTION ¥2500 /
# REVIVE ¥1500.  A HYPER POTION (¥1200, +200 HP) heals the lead's 170-190 whole
# and the road sells it at Saffron and Cinnabar, so that is the bottle this leg
# spends; the X ITEMS are what makes the fights short enough to afford
# (X_ATTACK x3 is +3 stages = x2.5 STRENGTH, X_DEFEND x1-2 halves the incoming
# half of the damage), and both are bought at Celadon's 5F counter before the
# league.  `M29_BOOST`/`M29_FLOOR` are the policy; the items are topped up by
# the bag's own leftovers when a capture carries fewer.
#
# **Status (M1067): the ladder is walkable end to end, and the milestone is
# still NOT in `MILESTONES` — the wall is the **budget**, now measured with the
# money leg in place.**  This片 fixed the three engine gaps the first real walk
# found (below) and built the purse (`m27e_seeker`: Route 13's VS SEEKER farm),
# but a *clean* pass through the five rooms costs ~35-50 HYPER POTIONs
# (~¥45,000-60,000) and a retry ladder multiplies that: the probes ran the whole
# leg with 30 / 60 / 99 / 120 bottles —
#
#   * 30 bottles + 12 X ATTACK: 8 whiteouts, out of items in LORELEI's room;
#   * 60 + 24 X ATTACK + 10 X DEFEND: 8 attempts, the EXP took the lead
#     L60 -> L67, and BRUNO/LANCE killed it every time;
#   * 99 (the M1066 policy): reaches the **champion's room** at L70 with 11
#     bottles left — the champion alone wants ~10-15 more;
#   * 120 + 40 X ATTACK + 24 X DEFEND: still 8 whiteouts — a run spends ~15-20
#     bottles an attempt, and `EventScript_ResetEliteFour` resets the ladder's
#     flags on every loss, so each retry pays for the rooms again.
#
# At ¥3,528 a `BEAUTY_SHEILA_2` round that is **~35-45 rounds** of farm — the
# measured round is ~60 s of wall clock, so 35-45 minutes — for a coin flip at
# the end, and the farm's own EXP (~2,300 a round) buys less than one attempt's
# worth of levels.  Registering it would put a red milestone in the capture, the
# parallel gate and the battery, so it stays out; `docs/regression-m1067/
# notes.md` has the numbers, the per-room account and the next片's options (a
# smaller gauntlet policy, more levels, or the ETHER/MAX_ETHER pickups M1066
# listed).
#
# **The three gaps this片 fixed** (all with unit tests): LANCE's own script was
# held out of the runnable set by one unimplemented `special`
# (`Script_TryGainNewFanFromCounter` — his `setflag` and `OpenDoorLance` live
# behind it, so the ladder stopped dead in his room); the champion's room's
# `OnFrame` scene (the walk-in off the entry platform, the intro and the fight
# on the starter-matched team) was held out by `special GetStarterSpecies`, and
# the hand-written story binding fought the wrong team besides; and a **beaten**
# trainer used to re-challenge on sight once the VS SEEKER had marked them,
# which the ROM's own `CheckTrainer` guard refuses.
LEAGUE_DOOR_STAND = (4, 2)               # the Center's (4,1) door, faced from below
M29_ITEM = "HYPER_POTION"                # ¥1200 for 200 HP: the road's own bottle
# M1068 measured this four ways, and the trace says what the number has to
# beat: the champion's BLASTOISE (L63, iv 255) lands **HYDRO PUMP for
# ~130-160 on a fire/flying lead** (`It's super effective!`), i.e. up to 78% of
# the lead's 204-HP bar — and every traced loss is the same shape: the lead
# sat at 116-124 (above whatever floor was in force), the driver *attacked*
# instead of drinking, and one Hydro Pump took it from there to zero.
#   0.45 → that exact death;
#   0.65/0.70 → it drinks after *every* hit and the kit burns out (~15
#   bottles a room, and a traced probe emptied 128 in one attempt);
#   0.80 → keeps the bar above the biggest single hit, which is the only band
#   where the bottle is ahead of the burst.  It costs bottles, and that is
#   affordable exactly once: the **first** attempt carries the ELIXIR (the
#   only PP restore) and ~100 bottles, so the first attempt is the one that
#   has to win — `docs/regression-m1068/notes.md` §4.7.
# The rooms' own floor: cheap (the rooms' hits are ~60-90, so a low floor
# keeps the bottle for the *next* fight) — `M29_CHAMPION_FLOOR` below is the
# one the champion's burst needs.
M29_FLOOR = 0.45                         # drink under this much of the bar
# M1068: the champion's room wants its own, higher floor.  The trace says why:
# BLASTOISE (L63, iv 255) lands **HYDRO PUMP for ~130-160** on a fire/flying
# lead — up to 78% of its 204-HP bar — and every traced loss is the same shape,
# the lead sitting at 116-124 (above the rooms' 0.45 floor), attacking instead
# of drinking, and dying to that one hit.  A floor above the burst (0.80) is
# the band where the fight is survivable: the lead attacks whenever the bar is
# over it and drinks under it, one hit and one drink a cycle, and with
# `M29_BOOST`'s X ATTACK stages each strike ends a mon in one hit.  The
# same floor across the *rooms* stalls instead (their hits are smaller, so the
# bar never climbs back over it: the four rooms' fights never end).
M29_CHAMPION_FLOOR = 0.8
# M1068: PP is the champion's room's own wall, and the answer is the bag's
# **ELIXIR** (the Tower 4F ball, m19's leg) — +10 PP to every move, no move
# menu, so a field use is one page walk.  The four rooms drink the lead dry
# (STRENGTH's 15 PP is gone by LORELEI's room; M1068's numbers in
# `docs/regression-m1068/notes.md` §2), and the champion's six-mon row then
# cannot be out-damaged by the leftovers.  `M29_PP_KEEP` is the floor the
# restore tops the *weakest* move back over before the door.
M29_PP_ITEM = "ELIXIR"
M29_PP_KEEP = 10
# The ladder's own length: a clean pass is ~15-25 bottles and every attempt
# that dies in the rooms ~10-20, so the farm's kit is the real bound — the
# count is one more than the kit can pay for, kept as a safety rail.
# M1074: 16 -> 24 — the ladder's pass rate is the room's own dice, and
# take-13 spent all sixteen (the rooms' reset replays LORELEI every time).
# The kit above is sized for the longer ladder.
M29_ATTEMPTS = 24
# The prelude's own order: **defense first** — every use spends the turn, so
# the stages that cut the free hits' damage come before the ones that shorten
# the fight (M1067 measured the order's own worth: the same kit goes further
# with it).  M1068: **six** X ATTACKs, not three — the traced champion probe
# has the lead's STRENGTH landing ~134 at +3 stages: one shot for every
# champion mon except BLASTOISE (192 HP), and the one that survives answers
# with HYDRO PUMP (~124 on the lead's 202, which is how the room kept being
# lost).  +6 stages (x4, the cap) makes the hit ~215 and every mon a one-shot,
# so the room's whole turn count — and with it the burst damage and the PP
# bill — falls; the kit's 55 X ATTACKs pay for nine armed attempts.
# M1068: **GUARD_SPEC first** — the champion's RHYDON opens with SCARY FACE
# and ROCK TOMB (`CHARIZARD | SPEED fell!` in every traced fight) and a
# slowed lead lets BLASTOISE's HYDRO PUMP land before its own one-shot does;
# GUARD_SPEC's MIST blocks the drop (`battle.rs`'s `mist_blocked`, the same
# rule m20's boss prelude uses), so the X ATTACK stages and the lead's speed
# both hold for the room.
# M1074: **four** X ATTACKs, not six.  The prelude's uses are *free hits* for
# the champion, and on the battery's own m29 stream (a fresh process from
# `m28_indigo`: the save carries no rng, so that stream is fixed) six of them
# left the lead too low to survive BLASTOISE's HYDRO PUMP — the ladder lost
# all 24 attempts with the room never cleared.  Measured on that stream with
# `/tmp/m1074/ladder_tune.py` (one attempt a run): 6, 5 and 3 X ATTACKs lose
# the champion's room at floors 0.8/0.9/0.95, **4 wins it at 0.8, 0.85 and
# 0.9** (5 battles, no whiteout, ~45 s).  The four stages still take most of
# the champion's team in one hit — the lead enters the fight two free hits
# healthier, which is what the room was actually short of.
M29_BOOST = (("GUARD_SPEC", 1), ("X_DEFEND", 2), ("X_ATTACK", 4))
LEAGUE_ROOMS = [                          # the ladder, in the order it is walked
    # (room, leader, the leader's own stand, the door north, the flag, the cut)
    ("PokemonLeague_LoreleisRoom", "LORELEI", (6, 6), (6, 3),
     "FLAG_DEFEATED_LORELEI", "m29a_lorelei"),
    ("PokemonLeague_BrunosRoom", "BRUNO", (6, 6), (6, 3),
     "FLAG_DEFEATED_BRUNO", "m29b_bruno"),
    ("PokemonLeague_AgathasRoom", "AGATHA", (6, 6), (6, 3),
     "FLAG_DEFEATED_AGATHA", "m29c_agatha"),
    ("PokemonLeague_LancesRoom", "LANCE", (6, 9), (6, 6),
     "FLAG_DEFEATED_LANCE", "m29d_lance"),
]
CHAMPION_ROOM = "PokemonLeague_ChampionsRoom"
HOF_ROOM = "PokemonLeague_HallOfFame"
HOF_ROOM_LANDING = (5, 12)               # the champion's own warp tile


def league_settle(g, budget=1800):
    """One league room's own entry scene: `lockall` (the room's OnFrame) with
    the player's `Common_Movement_WalkUp5` (LANCE's room: the corridor walk),
    the metatile close, `SE_UNLOCK` and the `VAR_MAP_SCENE_POKEMON_LEAGUE`
    write.  Page/step it out and hand the field back."""
    for _ in range(budget):
        st = g.st()
        if st["mode"] == "overworld" and not st.get("script") and not st.get("locked"):
            return st
        if clear_prompts(g):
            continue
        g.step(4)
    return g.st()


def league_take_door(g, stand, expect_map, item=None):
    """Face a room's own door north and take it.  The door's `setmetatile`
    keeps its top tile a wall and only the *mid* tile walkable, and the warp
    sits on that mid tile, so the press from the stand is the warp itself."""
    for _ in range(5):
        st = g.st()
        if st["map"] == expect_map:
            return league_settle(g)
        if (st["x"], st["y"]) != stand:
            walk(g, *stand, tries=1500, item=item)
            continue
        g.face("up")
        g.d.press("up")
        g.step(24)
        g.wait("control_ready", 900, must=False)
    require(g.st()["map"] == expect_map,
            f"the league door never came: {expect_map}, at {g.pos()}")
    return league_settle(g)


def league_heal_lead(g, floor=0.8):
    """The gap between two fights is a bag, not a nurse: bring the lead back
    over `floor` of its bar before the next room's X-item prelude, whose uses
    are free hits for the leader.  A lead that went **down** on the last turn
    of a room is the bag's REVIVE first (a potion answers "It won't have any
    effect." on a fainted mon and is not spent) — the bench the rooms drop it
    to is not coming back on its own."""
    # M1068: the status first — the rooms' own mons poison, sleep and paralyze
    # (AGATHA's ARBOK, LORELEI's JYNX, the psychics' DISABLE/paralysis) and a
    # crippled lead loses turns for the rest of the gauntlet, which is what
    # killed the champion's room in every traced run (§4.6/§4.7).
    league_cure(g)
    for _ in range(8):
        st = g.st()
        lead = st["party"][0]
        if st["mode"] != "overworld":
            clear_prompts(g)
            continue
        if lead["hp"] == 0:
            for revive in ("MAX_REVIVE", "REVIVE"):
                if g.bag_count(revive) == 0:
                    continue
                try:
                    g.field_use_item(revive, slot=0)
                    break
                except AssertionError:
                    continue
            else:
                return st
            continue
        if lead["hp"] * 100 >= lead["max"] * floor or g.bag_count(M29_ITEM) == 0:
            return st
        g.field_use_item(M29_ITEM, slot=0)
    return g.st()


def league_boost(g, mark=None, boost=M29_BOOST, floor=0.7):
    """The room's own prelude: the X items the bag carried in, one stage each.

    Every use spends the turn — the leader strikes free — so the lead is topped
    up whenever the bar drops under `floor`, and **DEFENSE goes up before
    ATTACK** (`M29_BOOST`'s own order): the first X DEFEND already cuts the
    free hits, the second halves them, and only then do the ATTACK stacks start
    paying for themselves.  If the lead goes down under the free hits the
    prelude hands the fight over (`road_battle`'s own revive is what picks the
    lead back up) instead of asserting."""
    plan = []
    for name, times in boost:
        plan += [name] * min(times, g.bag_count(name))
    for name in plan:
        for _ in range(120):
            if mark is not None and g.whiteouts > mark:
                raise Whiteout(g.last_whiteout)
            b = g.battle_state()
            if b.get("phase") == "menu":
                break
            if not g.in_battle_chain():
                raise Whiteout(g.last_whiteout)
            g.tap("a")
        else:
            raise AssertionError(f"the battle menu never came for {name}: "
                                 f"{g.st()['mode']}")
        for _ in range(2):              # the bar first: free hits add up
            b = g.battle_state()
            if b.get("phase") != "menu" or b.get("hp", 0) <= 0:
                break
            if b.get("hp", 0) * 100 >= b.get("max", 1) * floor * 100:
                break
            if g.bag_count(M29_ITEM) == 0:
                break
            g.use_item_in_battle(M29_ITEM)
        b = g.battle_state()
        if b.get("phase") != "menu" or b.get("hp", 0) <= 0:
            print(f"  [league] the lead went down under the {name} prelude — "
                  f"the fight's own loop takes it", flush=True)
            return g.st()
        n0 = g.bag_count(name)
        g.battle_action("BAG")
        g.bag_use(name)
        rose = False
        for _ in range(240):
            b = g.battle_state()
            if not b:
                break
            flat = " ".join((b.get("msg") or "").split())
            if "won't have any" in flat:
                raise AssertionError(f"{name} refused: {flat}")
            if "rose!" in flat or "hustle" in flat or "MIST" in flat:
                rose = True
            if b.get("phase") == "menu" and g.bag_count(name) < n0:
                break
            g.tap("a")
        require(g.bag_count(name) < n0, f"{name} was not consumed")
        require(rose, f"{name}'s own line never came: "
                      f"{(g.battle_state() or {}).get('msg')!r}")
        for _ in range(12):
            b = g.battle_state()
            if not b or (b.get("phase") == "menu" and not b.get("cursor")):
                break
            if b.get("phase") != "menu":
                g.tap("a")
                continue
            cur = b.get("cursor", 0)
            g.d.press("up" if (cur & 2) else "left")
            g.step(4)
    st = g.st()
    print(f"  [league] the prelude: party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}, bag "
          f"{[r for r in st['bag'] if r.split('x')[0] in ('HYPER_POTION', 'REVIVE', 'X_ATTACK', 'X_DEFEND')]}",
          flush=True)
    return st


def league_fight(g, room, who, stand, flag, item=None, mark=None,
                 floor=M29_FLOOR, boost=M29_BOOST):
    """One Elite Four room: the leader's own stand, the press onto the trigger
    tile, the X-item prelude and the fight.

    The fight is a damage race the party wins by stacking the *physical* half
    (`style="physical"`: the lead's strong moves are both physical — M1067
    added EARTHQUAKE to STRENGTH) and
    keeping the bottle on the lead alone (`lead_only` + `follow_lead`, M1061/
    M1062's own boss-room rules); `avoid_disable` walks around a locked move
    (AGATHA's GENGAR's own DOUBLE TEAM/SHADOW PUNCH kit prints "It was
    disabled!"), and `revive` spends the bag's REVIVEs on the lead when it
    falls."""
    st = g.st()
    require(st["map"] == room, f"the {who} room is {room}: {g.pos()}")
    require(flag not in st["flags"], f"{who} is already down ({flag})")
    league_heal_lead(g)
    started, texts = False, []
    for _ in range(900):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        for t in st.get("dtext") or []:
            if t not in texts:
                texts.append(t)
        if st["mode"] in ("battle", "dbattle"):
            started = True
            break
        if clear_prompts(g):
            continue
        if st.get("script") or st.get("locked"):
            g.step(4)
            continue
        if (st["x"], st["y"]) != stand:
            walk(g, *stand, tries=1500, item=item)
            continue
        g.face("up")
        g.d.press("a")
        g.step(12)
    require(started,
            f"{who} never challenged the party: {g.pos()} {texts[-2:]}")
    league_boost(g, mark, boost)
    # `style="physical"` keeps the pick on the half M29_BOOST's stages pay for
    # (M1067 taught the lead EARTHQUAKE next to STRENGTH — the same physical
    # half, ten more PP of it; `best_move` re-asks the tables every turn).
    road_battle(g, item=M29_ITEM, floor=floor, lead_only=True,
                style="physical", revive=True, follow_lead=True,
                avoid_disable=True)
    # The win's own script (`setflag FLAG_DEFEATED_<leader>` + the door) runs on
    # the field *after* the battle hands it back, and the driver can read the
    # quiet field one frame before it starts: the loop waits for the flag
    # itself, not for "the battle is over".  A stray press can also leave the
    # field's own menu open (`road_battle`'s switch-back racing the last page):
    # `clear_prompts` backs out of it.
    for _ in range(1200):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            # the party fainted under the room's own leader: the wake-up owns
            # the field (it lands on the Center's counter) and the ladder's
            # reset is the climb's problem, not this room's
            raise Whiteout(g.last_whiteout)
        if clear_prompts(g):
            continue
        if (flag in st["flags"] and st["mode"] == "overworld"
                and not st.get("script") and not st.get("locked")):
            break
        g.step(6)
    st = g.st()
    if mark is not None and g.whiteouts > mark:
        raise Whiteout(g.last_whiteout)
    require(flag in st["flags"],
            f"{who}'s own flag never came: {flag}")
    print(f"  [league] {who} is down: party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}, bag "
          f"{[r for r in st['bag'] if r.split('x')[0] in ('HYPER_POTION', 'REVIVE', 'X_ATTACK', 'X_DEFEND')]}",
          flush=True)
    return st


def league_climb(g, target_room, item=None, mark=None, floor=M29_FLOOR,
                 boost=M29_BOOST):
    """Walk the ladder from wherever the party stands to `target_room`,
    beating any leader still standing on the way.

    This is what makes a whiteout's retry work: `do_whiteout` runs
    `EventScript_ResetEliteFour`, so a loss drops the party back at the Center
    with **every** room's door shut and every leader standing again — the
    climb re-fights the ones already down on its way back up, and the ladder's
    own `FLAG_DEFEATED_*` flags are what says which room still wants a
    fight."""
    names = [r[0] for r in LEAGUE_ROOMS] + [CHAMPION_ROOM]
    for _ in range(24):
        try:
            st = g.st()
            m = st["map"]
            if m == target_room:
                return st
            if m == "IndigoPlateau_PokemonCenter_1F":
                step_off_warp(g)
                # M1068: a whiteout wakes the party **on the Center's own door
                # tile** (`back at ('IndigoPlateau_PokemonCenter_1F', 6, -1)`),
                # and `step_off_warp` steps off the warp they are standing on —
                # which can take the door *out* to the plateau.  The walk to
                # `LEAGUE_DOOR_STAND` then ran on the Exterior, whose (4,2) is a
                # wall: the AssertionError that killed the m29 segment (and the
                # single leg) on its tenth attempt (`no path (11,7) -> (4,2) …
                # at IndigoPlateau_Exterior`).  Re-read the map instead.
                if g.st()["map"] != "IndigoPlateau_PokemonCenter_1F":
                    continue
                walk(g, *LEAGUE_DOOR_STAND, tries=1500, item=item)
                league_take_door(g, LEAGUE_DOOR_STAND,
                                 "PokemonLeague_LoreleisRoom", item)
                continue
            if m == "IndigoPlateau_Exterior":
                # the plateau's own ground: back in through the Center's door
                walk(g, *INDIGO_DOOR_STAND, tries=1500, item=item)
                face_and_press(g, "up",
                               expect_map="IndigoPlateau_PokemonCenter_1F")
                step_off_warp(g)
                continue
            at = names.index(m)
            room, who, stand, door, flag, _cut = LEAGUE_ROOMS[at]
            if flag not in st["flags"]:
                league_fight(g, room, who, stand, flag, item=item, mark=mark,
                             floor=floor, boost=boost)
                continue
            league_take_door(g, door, names[at + 1], item)
        except Whiteout:
            # M1074: a whiteout is the *attempt* loop's business, not a
            # navigation hiccup.  `Whiteout` is an `AssertionError` subclass
            # (`frlg.py:141`), so the handler below used to swallow it too —
            # the climb then walked on with the faint unaccounted for, and
            # after the first lost attempt the ladder's retry loop burned its
            # whole budget in back-to-back whiteouts without starting a fight
            # (tail2/tail3, `m29-contingency.md` §8: twenty whiteouts in two
            # minutes, not one `[league] the prelude:` line).  Re-raising hands
            # the faint to `m29_game_clear`'s own retry, which resets `mark`
            # and climbs again from the Center the party just woke up at.
            raise
        except (Replan, AssertionError) as e:
            # M1068: every hop here can be *flaky* — a whiteout wakes the party
            # on the Center's own door tile, and a walk started in the frames
            # the map is still settling can read a bogus grid (`(10,6) -> (4,2)`
            # with both tiles '#'), push through the door and end up on the
            # plateau; the next loop reads the map again.  The ladder's own
            # `attempts` and `league_fight`'s assertions are unchanged — this
            # only keeps a *navigation* hiccup from killing the whole segment
            # (it did, twice: `no path (11,7) -> (4,2) … at
            # IndigoPlateau_Exterior`).
            print(f"  [league] the climb's own hop went sideways ({e}) — "
                  f"reading the map again from {g.pos()}", flush=True)
            continue
    raise AssertionError(f"the league ladder never reached {target_room}: "
                         f"{g.pos()}")


def league_champion(g, item=None, mark=None, floor=M29_CHAMPION_FLOOR,
                    boost=M29_BOOST):
    """The champion's room: its own OnFrame scene walks the party in and starts
    the fight by itself (`trainerbattle_no_intro`, no A press to give), so the
    scene is paged until the battle opens."""
    require(g.st()["map"] == CHAMPION_ROOM, f"the champion's room: {g.pos()}")
    started = False
    for _ in range(4000):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["mode"] in ("battle", "dbattle"):
            started = True
            break
        if clear_prompts(g):
            continue
        g.step(4)
    require(started, f"the champion never challenged the party: {g.pos()}")
    league_boost(g, mark, boost)
    # `style="physical"` keeps the pick on the half M29_BOOST's stages pay for
    # (M1067 taught the lead EARTHQUAKE next to STRENGTH — the same physical
    # half, ten more PP of it; `best_move` re-asks the tables every turn).
    road_battle(g, item=M29_ITEM, floor=floor, lead_only=True,
                style="physical", revive=True, follow_lead=True,
                avoid_disable=True)
    st = g.st()
    print(f"  [league] the champion is down: party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    return st


def league_pp(g, slot=0):
    """The lead's move PP, as the **save file** carries it: the debug state's
    party rows keep the move *names* only (`game.rs`'s `"moves": … n.clone()`),
    and the PP is what `league_restore` has to read.  `g.save()` then the
    archive's own `party[slot]["moves"]` rows — `[[name, pp], …]` — the same
    round trip `_saved_boulders` makes."""
    g.save()
    saved = json.loads(g.save_path.read_text())
    return [(n, pp) for n, pp in saved["party"][slot]["moves"]]


def league_status(g, slot=0):
    """The lead's status condition, as the **save file** carries it (the same
    round trip `league_pp` makes: the debug state's party rows have neither PP
    nor a condition field).  `StatusCondition`'s own names — `Poison`,
    `Burn`, `Paralysis`, `Freeze`, `Sleep(n)`, `Confusion(n)` — or `None`."""
    g.save()
    saved = json.loads(g.save_path.read_text())
    return saved["party"][slot].get("status")


def league_cure(g):
    """M1068: cure the lead's status before a room.  The gauntlet's leaders
    *status* as much as they damage — the traced champion probe has the lead
    `fully paralyzed` on and off through the whole room (25% of its turns
    gone, which is how a six-mon fight outlasts a 200-HP bar and 100 bottles),
    and the four rooms' own GENGAR/ARBOK/JYNX/psychics poison, sleep and
    paralyze on the way in.  A **FULL HEAL** (Saffron's own shelf, ¥600) cures
    every one of them; the old `cure_poison` covered poison only and the bag
    held a single copy besides."""
    st = league_status(g)
    if st in (None, "None"):
        return False
    for _ in range(3):
        if g.bag_count("FULL_HEAL") == 0:
            break
        before = g.st()["bag"]
        try:
            g.field_use_item("FULL_HEAL", slot=0)
            print(f"  [league] the lead's own cure: {st} -> {league_status(g)}",
                  flush=True)
            return True
        except Whiteout:
            raise
        except AssertionError:
            break
    # the single-condition bottles, if the shelf's own is gone
    single = {"Poison": "ANTIDOTE", "Paralysis": "PARALYZE_HEAL",
              "Burn": "BURN_HEAL", "Freeze": "ICE_HEAL", "Sleep": "AWAKENING"}
    name = single.get(str(st).split("(")[0].strip())
    if name and g.bag_count(name):
        try:
            g.field_use_item(name, slot=0)
            print(f"  [league] the lead's own cure: {st} -> {league_status(g)}",
                  flush=True)
            return True
        except Whiteout:
            raise
        except AssertionError:
            pass
    return False


def league_restore(g, item=M29_PP_ITEM, keep=M29_PP_KEEP, floor=0.95):
    """LANCE's room's own tail, run before the champion's door: bring the lead
    back to a full bar and its moves back off the four rooms' fumes.

    The wall M1068 measured: a lead with the *bar* to spare still loses the
    champion's room when its moves are dry — the best physical pick is
    STRENGTH (15 PP), it dies in LORELEI's room, and the fight then runs on
    METAL_CLAW against a team of six Full Restores (`docs/regression-m1068/
    notes.md` §2: the same level wins the room with PP in the tank and loses
    it without, every time).  The bar comes first (`HYPER POTION`), then the
    bag's own all-move restore — an **ELIXIR** (+10 PP to every move) needs no
    move-choice menu, so the field use is `field_use_item`'s own page walk
    (`bag_use.rs`'s `elixir_restores_every_move_without_a_menu`); the
    single-move ETHER family would need a move cursor the driver does not
    have.  Idempotent: nothing to drink means nothing happens."""
    league_cure(g)
    for _ in range(8):
        st = g.st()
        lead = st["party"][0]
        if st["mode"] != "overworld":
            clear_prompts(g)
            continue
        if lead["hp"] * 100 >= lead["max"] * floor * 100 \
                or g.bag_count(M29_ITEM) == 0:
            break
        g.field_use_item(M29_ITEM, slot=0)
    for _ in range(4):
        if g.bag_count(item) == 0:
            break
        if min(pp for _, pp in league_pp(g)) >= keep:
            break
        g.field_use_item(item, slot=0)
    st = g.st()
    print(f"  [league] the champion's own kit: party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}, moves "
          f"{league_pp(g)}, bag "
          f"{[r for r in st['bag'] if r.split('x')[0] in (M29_ITEM, item, 'REVIVE')]}",
          flush=True)
    return st


def league_ending(g, mark=None, budget=8000):
    """The champion's own scene (Blue's defeat line, Oak's walk-in, the way out
    to the Hall of Fame), the Hall of Fame's (`dofieldeffect
    FLDEFF_HALL_OF_FAME_RECORD`) and `EnterHallOfFame` — the staff roll owns
    the frame from there.  Every box is paged; every movement beat is waited."""
    for _ in range(budget):
        st = g.st()
        if st["mode"] == "credits":
            return st
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if clear_prompts(g):
            continue
        if st["map"] == HOF_ROOM and st["mode"] == "overworld" \
                and not st.get("script") and not st.get("locked"):
            g.step(4)
            continue
        g.step(4)
    raise AssertionError(f"the credits never came: {g.pos()} {g.st()['mode']}")


def league_credits(g):
    """Skip the staff roll the way a player does: A advances a page (`THE END`
    page: A closes it) — the roll's own `CREDITS_PAGE_HOLD` is 150 frames a
    page otherwise.  Returns the field's state once the roll is done."""
    for _ in range(900):
        st = g.st()
        if st["mode"] != "credits":
            break
        g.tap("a")
        g.step(4)
    require(g.st()["mode"] != "credits",
            f"the roll never ended: {g.st()['mode']}")
    st = settle_field(g)
    return st


def m29_game_clear(g, ev, resume=None):
    """The Elite Four, the Champion, the Hall of Fame and the credits — the
    cartridge's ending, from the league's own front room.

    The leg starts at m28's archive (the Indigo Plateau's Pokémon Center, the
    party healed by its nurse) and its sub-boundaries are the four rooms' own
    leader edges (`m29a_lorelei` .. `m29d_lance`): a segment cut there boots
    with that leader already down and the door north open.  The milestone
    itself is the ending's own save-level marks: `FLAG_SYS_GAME_CLEAR`, the
    Hall of Fame record (`hof`), the roll run out, the continue-warp reset to
    Pallet Town (`lastheal`) and the party still standing on the plateau."""
    mark = g.whiteouts
    trainers0 = g.st()["trainers"]

    def beat(room, who, stand, flag, cut):
        league_climb(g, room, item=road_item(g), mark=mark)
        st = g.st()
        if flag not in st["flags"]:
            league_fight(g, room, who, stand, flag, item=road_item(g),
                         mark=mark)
        at_boundary(g, cut)

    def the_lorelei():
        beat("PokemonLeague_LoreleisRoom", "LORELEI", (6, 6),
             "FLAG_DEFEATED_LORELEI", "m29a_lorelei")

    def the_bruno():
        beat("PokemonLeague_BrunosRoom", "BRUNO", (6, 6),
             "FLAG_DEFEATED_BRUNO", "m29b_bruno")

    def the_agatha():
        beat("PokemonLeague_AgathasRoom", "AGATHA", (6, 6),
             "FLAG_DEFEATED_AGATHA", "m29c_agatha")

    def the_lance():
        beat("PokemonLeague_LancesRoom", "LANCE", (6, 9),
             "FLAG_DEFEATED_LANCE", "m29d_lance")

    def the_champion():
        # M1068: the champion's room is the one fight the lead cannot reach on
        # the four rooms' fumes.  The restore runs in LANCE's room (the walk
        # north is the door into the champion's own OnFrame scene, which starts
        # the battle by itself — there is no field beat left on the far side).
        league_restore(g)
        st = league_climb(g, CHAMPION_ROOM, item=road_item(g), mark=mark)
        require("FLAG_DEFEATED_LANCE" in st["flags"],
                "LANCE stands before the champion's own room")
        league_champion(g, item=road_item(g), mark=mark)
        for _ in range(900):
            st = g.st()
            if clear_prompts(g):
                continue
            if st["mode"] == "credits":
                break
            g.step(6)
        league_ending(g, mark)

    parts = [("m29a_lorelei", the_lorelei), ("m29b_bruno", the_bruno),
             ("m29c_agatha", the_agatha), ("m29d_lance", the_lance)]
    # M1068: the retry ladder's own length is a *budget* question now, not a
    # coin flip — with the PP restore in place a clean pass costs ~15-25
    # bottles, an attempt that dies in the rooms ~10-20, and the farm that
    # pays for the whole leg is sized for `M29_ATTEMPTS × ~20 + the pass`
    # (`docs/regression-m1068/notes.md` §3).  The ladder stops when the items
    # do; a capture that runs it out fails honestly.
    attempts = M29_ATTEMPTS
    for attempt in range(1, attempts + 1):
        try:
            mark = g.whiteouts
            for part in leg_parts(resume, parts, "m29_game_clear"):
                part()
                if g.whiteouts > mark:
                    raise Whiteout(g.last_whiteout)
            the_champion()
            break
        except (Whiteout, Replan) as e:
            if attempt == attempts:
                raise
            # M1074 diagnostics: the retry's own state — a ladder that keeps
            # whiteouting without a fight (seg34 of battery17: 24 whiteouts,
            # four battles) has to say whether the party came back healed and
            # where the driver woke up.
            diag = g.st()
            bag = [r for r in diag["bag"]
                   if r.split("x")[0] in ("HYPER_POTION", "REVIVE", "X_ATTACK",
                                          "X_DEFEND", "GUARD_SPEC", "FULL_HEAL")]
            print(f"  [league] attempt {attempt}/{attempts}: {e} — the ladder "
                  f"resets, back from the Center: at {g.pos()} "
                  f"mode {diag['mode']}, party "
                  f"{[(m['sp'], m['lv'], m['hp'], m['max']) for m in diag['party']]}, "
                  f"money {diag['money']}, bag {bag}, "
                  f"whiteouts {g.whiteouts}", flush=True)
            mark = g.whiteouts
    st = league_credits(g)
    require("FLAG_SYS_GAME_CLEAR" in st["flags"],
            f"the game-clear flag never came: {[f for f in st['flags'] if 'CLEAR' in f]}")
    require(st.get("hof", 0) >= 1,
            f"the Hall of Fame record never landed: hof={st.get('hof')}")
    require(st.get("lastheal") == map_id("PalletTown"),
            f"the continue warp is {st.get('lastheal')}, expected "
            f"{map_id('PalletTown')}")
    # M1074: the roll's own end drops the player on the **continue warp** —
    # `CB2_Credits` closes with `SoftReset(RESET_ALL)` (src/credits.c:745-750)
    # and the cartridge's continue lands on the warp
    # `post_battle_event_funcs.c:31-33` parked at Pallet Town's heal point, so
    # the port's field does the same (game.rs's credits-end note).  That is the
    # tile m30's own leg starts from — the walk back down Route 23 is a dead
    # end in this map data (the maze's only southward join is Victory Road's
    # one-way drop), which is why the ending has to place the player here.
    require(st["map"] == "PalletTown",
            f"the ending left the party at {g.pos()}")
    require((st["x"], st["y"]) == (4, 8),
            f"the continue warp's own tile: {g.pos()}")
    # The ladder's own flags are **gone** by now — and that is the cartridge's
    # own ending: the Hall of Fame's scene calls
    # `EventScript_SetDefeatedEliteFourFlagsVars` → `EventScript_ResetEliteFour`
    # (`PokemonLeague_HallOfFame_OnFrame`, data/maps/.../scripts.inc), which
    # clears FLAG_DEFEATED_LORELEI/BRUNO/AGATHA/LANCE/CHAMP and the six
    # champion trainer bits: the League is back at its head for a rematch the
    # moment the player is inducted.  The port carries that reset through to
    # its own record — `clear_flag`'s `FLAG_DEFEATED_<TRAINER>` arm drops the
    # matching `defeated_trainers` row too (game.rs:23547, M789's test), so
    # the four leaders are *not* readable here (M1068 measured exactly that:
    # the older assertion could never pass).  What stands as the walk's own
    # evidence is the *reset itself* (`VAR_MAP_SCENE_POKEMON_LEAGUE` back to
    # 0), the Hall of Fame record, the game-clear flag and the continue warp,
    # and each leader's own `FLAG_DEFEATED_*` was asserted the moment its room
    # fell (`league_fight`, and the `m29a..d` checkpoints archive it).
    left = [f for f in ("FLAG_DEFEATED_LORELEI", "FLAG_DEFEATED_BRUNO",
                        "FLAG_DEFEATED_AGATHA", "FLAG_DEFEATED_LANCE",
                        "FLAG_DEFEATED_CHAMP") if f in st["flags"]]
    require(not left,
            f"the Hall of Fame's own reset clears the ladder: {left}")
    # The reset's other half is the League's own scene var, and only the *save
    # file* carries the variable block (the debug state's snapshot has no
    # `vars`): `g.save()` then the archive's `vars` rows, the same round trip
    # `league_pp` makes for PP.
    g.save()
    saved = json.loads(g.save_path.read_text())
    league_var = dict(saved.get("vars", [])).get("VAR_MAP_SCENE_POKEMON_LEAGUE")
    require(league_var == 0,
            f"the League's own scene var is back at its head: {league_var}")
    require(sum(1 for f in st["flags"] if f.startswith("FLAG_BADGE0")
                and f.endswith("_GET")) == 8,
            f"the eight badges still stand: "
            f"{[f for f in st['flags'] if 'BADGE' in f]}")
    require(st["trainers"] >= trainers0,
            f"the league's own trainers are not lost ({trainers0} -> "
            f"{st['trainers']})")
    print(f"  [league] GAME CLEAR: money {st['money']}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}, hof "
          f"{st.get('hof')}, lastheal {st.get('lastheal')}", flush=True)
    ev("m29", st)


# ── m30: the post-game first trip to One Island (M1074) ─────────────────
#
# The cartridge's own post-game opening, walked end to end.  Its three
# stations are the ROM's own script chain, and every one of them is *data*
# since M1074 (the One Island Pokémon Center was the last map held back by
# `MAP_SCRIPTS_HAND_WRITTEN`):
#
#   1. **Cinnabar's Pokémon Center.**  The Hall of Fame left BILL waiting
#      there (`FLAG_HIDE_CINNABAR_POKECENTER_BILL` was cleared by m26's own
#      decline), and his talk is the trip's start:
#      `CinnabarIsland_PokemonCenter_1F_EventScript_Bill` asks
#      `MSGBOX_YESNO`, and YES sets `VAR_MAP_SCENE_CINNABAR_ISLAND_2 = 1`,
#      clears `FLAG_HIDE_CINNABAR_BILL` and warps the pair out to the island's
#      own (14,11).  (The street's *other* Bill scene — the one m26 answered
#      "no" — is armed by `VAR_MAP_SCENE_CINNABAR_ISLAND == 1`, so it does not
#      fire here; the var has read 2 since m26.)
#
#   2. **The street scene and the ferry.**  `CinnabarIsland_OnFrame`'s
#      `VAR_MAP_SCENE_CINNABAR_ISLAND_2, 1` row runs
#      `…_EventScript_ExitPokeCenterForOneIsland` → `…_SailToOneIsland`:
#      `FLAG_TEMP_2` was set by the map's own OnTransition
#      (`…_ReadyObjectsSailToOneIslandFromPokeCenter` parks BILL at (15,12)
#      and the boat at (30,12)), so the boat is already at the shore — the
#      scene approaches it, boards, and hands over to `EventScript_SetSail`
#      (`data/scripts/seagallop.inc:93-100`): fade to black,
#      `special DoSeagallopFerryScene`, `waitstate`.  The crossing itself is
#      the port's ferry task (160 frames), and `sSeag` docks ONE ISLAND at
#      `OneIsland_Harbor (8,5)`.
#
#   3. **One Island.**  The harbor's own rows
#      (`VAR_MAP_SCENE_ONE_ISLAND_HARBOR` 1 → 2) turn the player north and
#      walk them out to `OneIsland (12,18)`; the outdoor map's row (2 → 3)
#      runs BILL's "let's go see CELIO", the walk to the Center's door
#      (`opendoor 14,5`) and the warp into the 1F at (9,9); and the Center's
#      own OnFrame row (`VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 0`)
#      plays `…_EventScript_MeetCelioScene` — the meeting the milestone is
#      named for: the METEORITE hand-over (`msgreceiveditem` + `additem`), the
#      TRI PASS (`giveitem_msg`), `FLAG_SYS_SEVII_MAP_123`, the TOWN MAP
#      page, `FLAG_SYS_PC_STORAGE_DISABLED`, and the var at 1.
#
# Two things this leg deliberately does **not** do, both recorded in
# `docs/regression-m1074/notes.md`: the Vermilion harbor's cross-version
# sailor (the Tri Pass's own gate, `VAR_MAP_SCENE_VERMILION_CITY == 3` +
# `checkitem ITEM_TRI_PASS`) and Oak's National-Dex upgrade (it needs
# `FLAG_WORLD_MAP_ONE_ISLAND` + 60 caught, i.e. the trip this leg *makes*).
# The walk back down Route 23 is a dead end in this map data — the north
# maze's only southward join is Victory Road's one-way drop — which is why
# m29's ending now places the player on the continue warp at Pallet Town
# (game.rs's credits-end note) and this leg starts from the shore there.
PALLET_SEA_EDGE = (8, 16)            # Pallet's own shore above the south sea
ROUTE21_NORTH_EDGE = (3, 48)         # Route 21 North's south water row
ROUTE21_SOUTH_EDGE = (3, 49)         # Route 21 South's own, over Cinnabar
CINNABAR_NORTH_LAND = (5, 4)         # ...and Cinnabar's north shore
CINNABAR_BILL_STAND = (10, 5)        # the counter's west end, beside BILL
ONE_ISLAND_PC_WARP = (9, 9)          # where the outdoor scene's door lands
M30_HAZARD = ("METEORITE", "TRI_PASS")


def route21_southbound(g, item=None, mark=None):
    """Pallet Town's sea south to Cinnabar's own shore.

    m26's `route21_cross` walked this water the other way; this is the same
    route in the same order the map's connections lay it out: Pallet's south
    sea is water at rows 17..19 x=7..10 (the shore is (8,16)), it opens into
    **Route 21 North**'s channel at x=7..10, that half's south water row is
    the seam to **Route 21 South**, and the second half's own south row feeds
    Cinnabar's north channel (x=2..4 of its row 0) — the (5,4) shore the
    Cinnabar legs already land on."""
    for _ in range(20):
        st = g.st()
        m = st["map"]
        if m == "CinnabarIsland":
            # the channel's own shore: Cinnabar's north water is x=2..4 of row
            # 0 and the (5,4) tile is the land the Cinnabar legs already use
            if g.grid()["grid"][st["y"]][st["x"]] == "~":
                walk(g, *CINNABAR_NORTH_LAND, tries=1600, item=item,
                     water=True, elev_aware=True)
            return g.st()
        if m == "PalletTown":
            walk(g, *PALLET_SEA_EDGE, tries=900, item=item)
            if not g.st().get("surfing"):
                surf_water(g, item=item, mark=mark, facing="down")
            walk_to_map(g, "down", "Route21_North", presses=14, item=item)
        elif m == "Route21_North":
            walk(g, *ROUTE21_NORTH_EDGE, tries=2400, item=item, water=True,
                 elev_aware=True)
            walk_to_map(g, "down", "Route21_South", presses=12, item=item)
        elif m == "Route21_South":
            # the map's own south sea is the Cinnabar connection, and the only
            # column of it Cinnabar can receive is its own x=2..4 channel
            # (`map.json`'s down connection; Cinnabar's row 0 is a wall at
            # x=5..11)
            walk(g, *ROUTE21_SOUTH_EDGE, tries=2400, item=item, water=True,
                 elev_aware=True)
            walk_to_map(g, "down", "CinnabarIsland", presses=12, item=item)
        elif m == "CinnabarIsland_PokemonCenter_1F":
            leave_center(g)
        else:
            raise Replan(f"m30 cannot reach Cinnabar from {g.pos()}")
    raise AssertionError(f"Cinnabar's own shore never came: {g.pos()}")


def cinnabar_bill_sails(g, item=None, mark=None):
    """BILL's own scene in Cinnabar's Pokémon Center, answered **YES**, and the
    street scene it hands over to — the ferry to One Island.

    The Center's door is the island's (14,11) warp; BILL stands at (11,5)
    behind the counter row, so he is talked to from (11,6) facing up.  His
    script is the ROM's whole scene (M1074 made his own label runnable long
    ago — the Center's *map* scripts were what the port held back): the
    `MSGBOX_YESNO`, the three-way exit walk keyed on `VAR_FACING`, the
    `setvar VAR_MAP_SCENE_CINNABAR_ISLAND_2, 1` + `clearflag
    FLAG_HIDE_CINNABAR_BILL` + `warp MAP_CINNABAR_ISLAND, 14, 11`.  The
    street's own OnFrame row takes it from there, and the leg waits the
    crossing out (the port's ferry task warps to `sSeag`'s dock).  Returns
    the boxes it saw."""
    for _ in range(8):
        st = g.st()
        if st["map"] == "CinnabarIsland_PokemonCenter_1F":
            break
        if st["map"] == "CinnabarIsland":
            walk(g, CINNABAR_CENTER_DOOR[0], CINNABAR_CENTER_DOOR[1] + 1,
                 tries=900, item=item)
            face_and_press(g, "up", expect_map="CinnabarIsland_PokemonCenter_1F")
        else:
            raise Replan(f"m30 cannot reach Cinnabar's Center from {g.pos()}")
    require(g.st()["map"] == "CinnabarIsland_PokemonCenter_1F",
            f"the Center's own door never came: {g.pos()}")
    # BILL stands behind the counter at (11,5): its own row is a wall at
    # x=11..12 on rows 6 and 7, so the reachable sides are his west tile
    # (10,5) and his north (11,4) — a player walks around the counter's end
    # and talks across it.
    for stand, direction in (((10, 5), "right"), ((11, 4), "down")):
        walk(g, *stand, tries=900, item=item)
        g.face(direction)
        g.d.press("a")
        g.step(10)
        st = g.st()
        if (st.get("dchoice_live") or st.get("script") or st.get("locked")
                or st["mode"] == "dialog"):
            break
    require(g.st().get("script") or g.st().get("locked")
            or g.st()["mode"] == "dialog",
            f"BILL's own talk never started from {g.pos()}")
    texts = []
    said_yes = False
    for _ in range(900):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["map"] == "OneIsland_Harbor":
            break
        if st.get("dchoice_live") and not said_yes:
            # `Ready to sail to ONE ISLAND?` -> YES is the grid's first row
            for _ in range(6):
                if g.st().get("dchoice_cursor", 0) == 0:
                    break
                g.d.press("up")
                g.step(6)
            g.d.press("a")
            g.step(10)
            said_yes = True
            continue
        for t in st.get("dtext") or []:
            if t not in texts:
                texts.append(t)
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if clear_prompts(g):
            continue
        if st["mode"] == "overworld" and not st.get("script") \
                and not st.get("locked") and not said_yes:
            g.face("up")
            g.d.press("a")
            g.step(10)
            continue
        g.step(6)
    require(said_yes, f"BILL never asked: {g.pos()}")
    require(g.st()["map"] == "OneIsland_Harbor",
            f"the crossing never docked at One Island: {g.pos()}")
    st = g.st()
    require(st.get("x") == 8 and st.get("y") == 5,
            f"`sSeag`'s own dock tile: {g.pos()}")
    text = " ".join(" ".join(texts).split())
    print(f"  [sail] BILL asked, YES: {len(texts)} boxes, docked at ONE "
          f"ISLAND {g.pos()}", flush=True)
    return text


def one_island_arrival(g, item=None, mark=None):
    """One Island's own two rows: the harbor walks the player out to the
    street (`VAR_MAP_SCENE_ONE_ISLAND_HARBOR` 1 → 2 → 3) and the street's row
    runs BILL's walk to the Pokémon Center's door and the warp into its 1F.

    The door is *opened* by the scene (`opendoor 14,5` + `waitdooranim`), the
    pair walks in and the door closes behind them — the row's own warp lands
    at (9,9), which is the Center's door tile inside.  The milestone's
    assertion is the var reading 3, i.e. the outdoor scene ran to its end."""
    texts = []
    for _ in range(900):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["map"] == "OneIsland_PokemonCenter_1F":
            break
        for t in st.get("dtext") or []:
            if t not in texts:
                texts.append(t)
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if clear_prompts(g):
            continue
        g.step(6)
    require(g.st()["map"] == "OneIsland_PokemonCenter_1F",
            f"the Center's own door never came: {g.pos()}")
    var = saved_var(g, "VAR_MAP_SCENE_ONE_ISLAND_HARBOR")
    require(var == 3,
            f"the outdoor scene's own end: VAR_MAP_SCENE_ONE_ISLAND_HARBOR "
            f"= {var}, expected 3")
    print(f"  [harbor] ONE ISLAND's own street: {len(texts)} boxes, in the "
          f"Center at {g.pos()}", flush=True)
    return " ".join(" ".join(texts).split())


def celio_meet_scene(g, item=None, mark=None):
    """The Pokémon Center's `MeetCelioScene` — the milestone's own scene.

    `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F` reads 0, so the map's
    OnTransition parked BILL (9,8) and CELIO (15,6) for the first meeting and
    the OnFrame row fires the moment the field is the player's: the two walks
    to the counter, the "!" beat, CELIO's three boxes, BILL's introduction,
    the champion line (`FLAG_SYS_GAME_CLEAR` is up, so
    `…_IntroducePlayerChamp`), the METEORITE (`msgreceiveditem` + `additem`),
    the TRI PASS (`giveitem_msg`), the TOWN MAP page, `FLAG_SYS_SEVII_MAP_123`,
    `FLAG_SYS_PC_STORAGE_DISABLED` and the var at 1.  Returns the boxes."""
    texts = []
    for _ in range(1200):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        for t in st.get("dtext") or []:
            if t not in texts:
                texts.append(t)
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if clear_prompts(g):
            continue
        if (st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked")):
            break
        g.step(6)
    require(not g.st().get("script") and not g.st().get("locked"),
            f"the meeting never gave the field back: {g.pos()}")
    text = " ".join(" ".join(texts).split())
    require("METEORITE" in text or "BILL" in text,
            f"the meeting's own boxes: {text[:200]!r}")
    print(f"  [celio] the first meeting: {len(texts)} boxes — "
          f"{text[:110]!r}", flush=True)
    return text


def m30_sevii_first_trip(g, ev, resume=None):
    """The post-game first trip to One Island: Cinnabar's Center, BILL's YES,
    the seagallop crossing, One Island's own street and the CELIO meeting.

    The leg starts on m29's continue warp (Pallet Town's shore, (4,8) — the
    roll's own end places the player there).

    The leg has **no sub-boundary of its own** (M1074 §5.6).  Every step of it
    from the ferry on is a *map script that fires by itself* the moment the
    field is free — the harbor's `OnFrame` walks the player out, OneIsland's
    runs BILL's walk to the Center, the Center's plays the meeting — so a cut
    placed anywhere in that cascade lands with the next scene **already
    running**: `capture_checkpoint`'s `settle_field` would then run the scene
    out before saving (`m30b_harbor` would *be* the post-meeting state, and the
    milestone's own capture would have moved nothing but its clock), and the
    resumed segment would find nothing of its cut left.  A cut placed *after*
    the meeting has the same problem from the other side: nothing is left to
    do.  So the whole Cinnabar → One Island run is one segment, and its only
    checkpoint is the milestone's own.

    The milestone's own assertions are the three the work order names plus the
    scene's second flag: METEORITE and TRI PASS in the bag,
    `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 1`,
    `FLAG_SYS_SEVII_MAP_123` and `FLAG_SYS_PC_STORAGE_DISABLED`."""
    require(resume is None,
            f"m30 has no sub-boundary to resume from (its whole run is a chain "
            f"of self-firing map scenes); got {resume!r}")
    mark = g.whiteouts
    # The four stations in the order the cartridge plays them: the sea road,
    # BILL's ask and the crossing, One Island's own street, the meeting.
    route21_southbound(g, item=road_item(g), mark=mark)
    cinnabar_bill_sails(g, item=road_item(g), mark=mark)
    one_island_arrival(g, item=road_item(g), mark=mark)
    celio_meet_scene(g, item=road_item(g), mark=mark)
    settle_field(g)
    st = g.st()
    g.save()
    saved = json.loads(g.save_path.read_text())
    vars_ = dict(saved.get("vars", []))
    scene_var = vars_.get("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F")
    require(scene_var == 1,
            f"the meeting's own var: VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F"
            f" = {scene_var}, expected 1")
    flags = st["flags"]
    for flag in ("FLAG_SYS_SEVII_MAP_123", "FLAG_SYS_PC_STORAGE_DISABLED"):
        require(flag in flags, f"the scene's own flag {flag} is not up")
    bag = {name: count for name, count in
           (slot for slot in saved.get("bag", {}).get("slots", []))}
    for name in M30_HAZARD:
        require(bag.get(name, 0) >= 1,
                f"the meeting's own hand-over {name}: {sorted(bag.items())}")
    require(st["map"] == "OneIsland_PokemonCenter_1F",
            f"the meeting left the party at {g.pos()}")
    print(f"  [sevii] the trip done: METEORITE x{bag.get('METEORITE')}, "
          f"TRI PASS x{bag.get('TRI_PASS')}, var {scene_var}, money "
          f"{st['money']}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    ev("m30", st)


# ── m31: Two Island's game corner, Three Island's gang, Berry Forest ─────
#
# The leg's own shape, station by station (M1079):
#
#   ① One Island's Center → the street → the harbor, where the **sailor's
#      Tri Pass menu** is the only way across: `EventScript_ChooseDestFrom
#      Island` (data/scripts/seagallop.inc:64-74) opens the map's own
#      `multichoice` — TWO ISLAND first on One Island's list — and the
#      crossing is `EventScript_SetSail`'s `DoSeagallopFerryScene`.  The port
#      used to bridge the docks with a tile row in `STORY_WARPS`
#      (`OneIsland_Harbor (3,3) → TwoIsland_Harbor` and `TwoIsland_Harbor
#      (15,3) → ThreeIsland_Harbor`); both left in M1079, so a leg that cannot
#      answer the menu cannot sail and this leg *is* the menu's own evidence.
#   ② Two Island: the game corner's door runs the map's own OnFrame row 0
#      (`…_HelpFindLostelleScene`) the frame the player walks in — the
#      father's plea, the punk who walks in and out, `clearflag
#      FLAG_HIDE_THREE_ISLAND_LONE_BIKER` and `VAR_MAP_SCENE_THREE_ISLAND = 2`.
#   ③ …and the same menu again to Three Island (row 1 of Two Island's list).
#   ④ Three Island's own two tile rows: y=27 (armed at
#      `VAR_MAP_SCENE_THREE_ISLAND == 2`) is the gang's argument scene, which
#      moves the var to 3; y=26 at 3 is the four-fight scene (goons ×3 then
#      PAXTON), which `fadescreen`s the seven of them away and moves the var
#      to 4.
#   ⑤ Bond Bridge west and into Berry Forest (the map's `setescapewarp` points
#      back at Bond Bridge (12,6)), where LOSTELLE is the whole scene: the
#      plea, the wild L30 HYPNO, and after it the IAPAPA BERRY, the two flags
#      that move her home and the warp to the game corner (6,6).
#   ⑥ The game corner's OnFrame row 2 (the reunion) and the father's own
#      `…_GiveDaddyMeteorite`: the METEORITE goes, the MOON STONE comes, and
#      `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F` moves to 2 — which is what
#      arms Bill's "we got it done" rows in the Center, the next片's own edge.
#
# No sub-boundary (the same reason m30 gave): every step from the second the
# player lands on Two Island is a map script that starts by itself, so a cut
# would land with the next scene already running.
TWO_ISLAND_HARBOR_DOCK = (8, 5)      # `sSeag`'s own tile in the harbors
TWO_ISLAND_JGC_DOOR = (39, 9)        # the game corner's door on the street
TWO_ISLAND_JGC_OUT = (5, 8)          # …and its own door tile inside
TWO_ISLAND_HARBOR_DOOR = (10, 8)     # the harbor's door on Two Island
THREE_ISLAND_PORT_DOCK = (12, 13)    # Three Island's port → harbor warp
THREE_ISLAND_BIKER_ROW = (9, 27)     # the boss-intro row (armed at var 2)
THREE_ISLAND_FIGHT_ROW = (9, 26)     # the four-fight row (armed at var 3)
BOND_BRIDGE_FOREST_DOOR = (12, 6)    # Bond Bridge → Berry Forest
BERRY_FOREST_EXIT = (43, 41)         # …where the forest puts the player down
BERRY_FOREST_LOSTELLE = (4, 8)       # she stands here until the rescue
BERRY_FOREST_TREES = ((12, 11), (19, 7), (23, 17), (38, 23), (44, 23),
                      (44, 29), (16, 43), (17, 39), (14, 39), (11, 39))
M31_BAG = ("MOON_STONE",)


def sailor_sail(g, stand, row, dest_map, item=None, mark=None):
    """Talk to a harbor's sailor and take his Tri Pass menu to `row`.

    `EventScript_ChooseDestFromIsland` (data/scripts/seagallop.inc:64-74) is
    the map's own `multichoice`: the cursor is driven with the pad
    (`g.st()["mchoice"]`'s `cursor`, the same field the elevator's floor list
    rides) and A confirms.  The crossing that follows is
    `EventScript_SetSail` — the departure box, the fade, `DoSeagallopFerryScene`
    — and it lands the player on `sSeag`'s dock tile in `dest_map`."""
    st = g.st()
    require(st["map"].endswith("_Harbor"),
            f"the sailor's menu is a harbor's business: {g.pos()}")
    walk(g, *stand, tries=900, item=item)
    # The sailor's own talk: `lock` -> `faceplayer` -> the "where do you want
    # to sail?" `message` (its printer is ~160 frames for that line) ->
    # `waitmessage` -> the `multichoice`.  The loop re-reads until the menu is
    # up; the budget has to cover the printer, not just a box.
    for _ in range(240):
        st = g.st()
        if st.get("mchoice"):
            break
        # A level-up's learn prompt, a naming screen, the evolution scene or
        # a door animation stops the wait without being a box: back it out and
        # re-read.  A *box* is deliberately **not** left to `clear_prompts`
        # here — its `interact()` walks a whole interaction, and the sailor's
        # ask is a `message` whose own A opens the `multichoice` under it
        # (answering a row with the same press sailed the ship out from under
        # the menu check, M1079's leg5).  One tap per box, the way a player
        # pages one.
        if st["mode"] in ("menu", "name", "evolution", "warp"):
            clear_prompts(g)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if st.get("script") or st.get("locked"):
            g.step(4)
            continue
        g.face("down")   # the sailor stands at (8,6), one tile south
        g.d.press("a")
        g.step(10)
    have = g.st().get("mchoice")
    require(have, f"the sailor's Tri Pass menu never opened: {g.pos()}")
    cur = have["cursor"]
    for _ in range(8):
        if cur == row:
            break
        g.d.press("down" if cur < row else "up")
        g.step(6)
        cur = (g.st().get("mchoice") or {}).get("cursor", cur)
    require(cur == row,
            f"the Tri Pass cursor sits on {cur}, not row {row} ({dest_map})")
    g.d.press("a")
    g.step(10)
    for _ in range(9000):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["map"] == dest_map:
            break
        # A level-up's learn prompt, a naming screen, the evolution scene or
        # a door animation stops the wait without being a box: back it out and
        # re-read.  A *box* is deliberately **not** left to `clear_prompts`
        # here — its `interact()` walks a whole interaction, and the sailor's
        # ask is a `message` whose own A opens the `multichoice` under it
        # (answering a row with the same press sailed the ship out from under
        # the menu check, M1079's leg5).  One tap per box, the way a player
        # pages one.
        if st["mode"] in ("menu", "name", "evolution", "warp"):
            clear_prompts(g)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        g.step(6)
    require(g.st()["map"] == dest_map,
            f"the seagallop never reached {dest_map}: {g.pos()}")
    print(f"  [sail] the Tri Pass menu took row {row} → {dest_map} "
          f"{g.pos()}", flush=True)
    return g.st()


def the_game_corner_scene(g, item=None, mark=None):
    """Walk into the Joyful Game Corner and let its OnFrame row run."""
    st = g.st()
    require(st["map"] == "TwoIsland",
            f"the game corner's door is a Two Island tile: {g.pos()}")
    enter_warp(g, TWO_ISLAND_JGC_DOOR, "up",
               expect_map="TwoIsland_JoyfulGameCorner", item=item)
    for _ in range(3000):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if (st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked")
                and saved_var(g, "VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER") == 1):
            break
        # A level-up's learn prompt, a naming screen, the evolution scene or
        # a door animation stops the wait without being a box: back it out and
        # re-read.  A *box* is deliberately **not** left to `clear_prompts`
        # here — its `interact()` walks a whole interaction, and the sailor's
        # ask is a `message` whose own A opens the `multichoice` under it
        # (answering a row with the same press sailed the ship out from under
        # the menu check, M1079's leg5).  One tap per box, the way a player
        # pages one.
        if st["mode"] in ("menu", "name", "evolution", "warp"):
            clear_prompts(g)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        g.step(6)
    require(saved_var(g, "VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER") == 1,
            f"the father's plea never finished: {g.pos()}")
    print("  [gc] the game corner's own scene ran (var 1: go to THREE "
          "ISLAND)", flush=True)
    # …and out again: the door tile is (5,8), one step south of the arrival.
    walk(g, 5, 7, tries=400, item=item)
    enter_warp(g, TWO_ISLAND_JGC_OUT, "down", expect_map="TwoIsland", item=item)
    return g.st()


def three_island_gang(g, item=None, mark=None):
    """Three Island's two biker rows, from the port north.

    The rows are the town's own coord events (`ThreeIsland/scripts.inc:150-258`)
    and they are walked, not talked to: y=27 (x=7..11) while
    `VAR_MAP_SCENE_THREE_ISLAND` reads 2, then y=26 while it reads 3."""
    for step_ in range(400):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["map"] == "ThreeIsland":
            break
        # A level-up's learn prompt, a naming screen, the evolution scene or
        # a door animation stops the wait without being a box: back it out and
        # re-read.  A *box* is deliberately **not** left to `clear_prompts`
        # here — its `interact()` walks a whole interaction, and the sailor's
        # ask is a `message` whose own A opens the `multichoice` under it
        # (answering a row with the same press sailed the ship out from under
        # the menu check, M1079's leg5).  One tap per box, the way a player
        # pages one.
        if st["mode"] in ("menu", "name", "evolution", "warp"):
            clear_prompts(g)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if st.get("script") or st.get("locked"):
            g.step(6)
            continue
        if st["map"] == "ThreeIsland_Harbor":
            enter_warp(g, (8, 2), "up", expect_map="ThreeIsland_Port", item=item)
            continue
        if st["map"] == "ThreeIsland_Port":
            walk(g, *THREE_ISLAND_PORT_DOCK, tries=900, item=item)
            walk_to_map(g, "up", "ThreeIsland", presses=14, item=item)
            continue
        g.step(6)
    require(g.st()["map"] == "ThreeIsland",
            f"the port never handed over to the town: {g.pos()}")
    # The argument row first (the var is 2 — the game corner's own write).
    walk(g, *THREE_ISLAND_BIKER_ROW, tries=1800, item=item)
    for _ in range(3000):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if (st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked")
                and saved_var(g, "VAR_MAP_SCENE_THREE_ISLAND") == 3):
            break
        # A level-up's learn prompt, a naming screen, the evolution scene or
        # a door animation stops the wait without being a box: back it out and
        # re-read.  A *box* is deliberately **not** left to `clear_prompts`
        # here — its `interact()` walks a whole interaction, and the sailor's
        # ask is a `message` whose own A opens the `multichoice` under it
        # (answering a row with the same press sailed the ship out from under
        # the menu check, M1079's leg5).  One tap per box, the way a player
        # pages one.
        if st["mode"] in ("menu", "name", "evolution", "warp"):
            clear_prompts(g)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        g.step(6)
    require(saved_var(g, "VAR_MAP_SCENE_THREE_ISLAND") == 3,
            f"the gang's argument scene never finished: {g.pos()}")
    # …then the fight row: four `trainerbattle_no_intro`s the row starts.
    walk(g, *THREE_ISLAND_FIGHT_ROW, tries=1800, item=item)
    fought = []
    for _ in range(40000):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if g.in_battle_chain(st):
            b = st.get("battle") or {}
            tid = b.get("trainer") or b.get("trainer_id")
            if tid and tid not in fought:
                fought.append(tid)
            road_battle(g, item=item)
            continue
        if (st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked")
                and saved_var(g, "VAR_MAP_SCENE_THREE_ISLAND") == 4):
            break
        # A level-up's learn prompt, a naming screen, the evolution scene or
        # a door animation stops the wait without being a box: back it out and
        # re-read.  A *box* is deliberately **not** left to `clear_prompts`
        # here — its `interact()` walks a whole interaction, and the sailor's
        # ask is a `message` whose own A opens the `multichoice` under it
        # (answering a row with the same press sailed the ship out from under
        # the menu check, M1079's leg5).  One tap per box, the way a player
        # pages one.
        if st["mode"] in ("menu", "name", "evolution", "warp"):
            clear_prompts(g)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        g.step(6)
    require(saved_var(g, "VAR_MAP_SCENE_THREE_ISLAND") == 4,
            f"the four fights never finished: {g.pos()} ({fought})")
    print(f"  [gang] the four fought the row's own way: {fought}", flush=True)
    return g.st()


def berry_forest_rescue(g, item=None, mark=None):
    """West over Bond Bridge into Berry Forest, and LOSTELLE's own scene."""
    for _ in range(600):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["map"] == "ThreeIsland_BondBridge":
            break
        # A level-up's learn prompt, a naming screen, the evolution scene or
        # a door animation stops the wait without being a box: back it out and
        # re-read.  A *box* is deliberately **not** left to `clear_prompts`
        # here — its `interact()` walks a whole interaction, and the sailor's
        # ask is a `message` whose own A opens the `multichoice` under it
        # (answering a row with the same press sailed the ship out from under
        # the menu check, M1079's leg5).  One tap per box, the way a player
        # pages one.
        if st["mode"] in ("menu", "name", "evolution", "warp"):
            clear_prompts(g)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if st.get("script") or st.get("locked"):
            g.step(6)
            continue
        if st["map"] == "ThreeIsland":
            # West is a *connection*, and the town's own walls mean it can
            # only be crossed from the rows the map opens on: the west edge is
            # walkable at y=7..11 and at y=13, but the y=13 stubs (x=0..5) are
            # a pocket of their own — the wall at (6,13) cuts them off from the
            # street.  The reachable crossing is row 11 (`x=0..10`), fed by the
            # corridor north from the gang's pocket (x=7..11 up to y=17, out at
            # y=16, then up and west).
            walk(g, 2, 11, tries=2600, item=item)
            walk_to_map(g, "left", "ThreeIsland_BondBridge", presses=60, item=item)
            continue
        g.step(6)
    require(g.st()["map"] == "ThreeIsland_BondBridge",
            f"Bond Bridge never came: {g.pos()}")
    # The forest's door is a north-facing one at (12,6): stand south of it and
    # walk up (`enter_warp`'s own nav_to handles the approach).
    enter_warp(g, BOND_BRIDGE_FOREST_DOOR, "up",
               expect_map="ThreeIsland_BerryForest", item=item)
    # The forest is a maze of CUT trees: fell whichever one is the only floor
    # between the player and her (the tree's flag is temporary, so it grows
    # back on the next load — the check rides each walk).
    for tree in BERRY_FOREST_TREES:
        if reachable(g, (BERRY_FOREST_LOSTELLE[0], BERRY_FOREST_LOSTELLE[1] + 1),
                     npcs=True):
            break
        cut_if_blocking(g, tree, (BERRY_FOREST_LOSTELLE[0], BERRY_FOREST_LOSTELLE[1] + 1),
                        item=item)
    walk(g, BERRY_FOREST_LOSTELLE[0], BERRY_FOREST_LOSTELLE[1] + 1,
         tries=2600, item=item)
    g.face("up")
    g.d.press("a")
    g.step(10)
    # The plea, the L30 HYPNO, then the scene's own tail.
    for _ in range(20000):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if g.in_battle_chain(st):
            road_battle(g, item=item)
            continue
        # A level-up's learn prompt, a naming screen, the evolution scene or
        # a door animation stops the wait without being a box: back it out and
        # re-read.  A *box* is deliberately **not** left to `clear_prompts`
        # here — its `interact()` walks a whole interaction, and the sailor's
        # ask is a `message` whose own A opens the `multichoice` under it
        # (answering a row with the same press sailed the ship out from under
        # the menu check, M1079's leg5).  One tap per box, the way a player
        # pages one.
        if st["mode"] in ("menu", "name", "evolution", "warp"):
            clear_prompts(g)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if (st["map"] == "TwoIsland_JoyfulGameCorner"
                and not st.get("script") and not st.get("locked")
                and saved_var(g, "VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER") == 3):
            break
        g.step(6)
    require("FLAG_RESCUED_LOSTELLE" in g.st()["flags"],
            f"the rescue never landed its flag: {g.pos()}")
    print(f"  [forest] LOSTELLE rescued, home at {g.pos()}", flush=True)
    return g.st()


def the_moon_stone(g, item=None, mark=None):
    """The father's own `…_GiveDaddyMeteorite`: the METEORITE goes, the MOON
    STONE comes, and Bill's Center counter is armed (the var moves to 2)."""
    st = g.st()
    require(st["map"] == "TwoIsland_JoyfulGameCorner",
            f"the father's ask is the game corner's: {g.pos()}")
    walk(g, 5, 6, tries=900, item=item)
    g.face("up")          # he stands at (5,5)
    g.d.press("a")
    g.step(10)
    for _ in range(4000):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if ("FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER" in st["flags"]
                and st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked")):
            break
        # A level-up's learn prompt, a naming screen, the evolution scene or
        # a door animation stops the wait without being a box: back it out and
        # re-read.  A *box* is deliberately **not** left to `clear_prompts`
        # here — its `interact()` walks a whole interaction, and the sailor's
        # ask is a `message` whose own A opens the `multichoice` under it
        # (answering a row with the same press sailed the ship out from under
        # the menu check, M1079's leg5).  One tap per box, the way a player
        # pages one.
        if st["mode"] in ("menu", "name", "evolution", "warp"):
            clear_prompts(g)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        g.step(6)
    require("FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER" in g.st()["flags"],
            f"the MOON STONE never came: {g.pos()}")
    return g.st()


def m31_lostelle(g, ev, resume=None):
    """Two Island's game corner → Three Island's gang → Berry Forest's rescue
    → the MOON STONE.  Runs from m30's own checkpoint (the One Island Center,
    where the METEORITE and the TRI PASS were handed over).

    No sub-boundary: see the block note above (every station from the second
    the player lands on Two Island is a map script that starts by itself)."""
    require(resume is None,
            f"m31 has no sub-boundary to resume from (its whole run is a chain "
            f"of self-firing map scenes); got {resume!r}")
    mark = g.whiteouts
    item = road_item(g)
    # ① One Island's Center → the street → the harbor → the Tri Pass menu.
    enter_warp(g, (9, 9), "down", expect_map="OneIsland", item=item)
    # The harbor's door is OneIsland's (12,18) — walked into from (12,17).
    enter_warp(g, (12, 18), "down", expect_map="OneIsland_Harbor", item=item)
    sailor_sail(g, TWO_ISLAND_HARBOR_DOCK, 0, "TwoIsland_Harbor",
                item=item, mark=mark)
    # ② Two Island: ashore, over the street, into the game corner.
    enter_warp(g, (8, 2), "up", expect_map="TwoIsland", item=item)
    walk(g, TWO_ISLAND_JGC_DOOR[0], TWO_ISLAND_JGC_DOOR[1] + 1,
         tries=2600, item=item)
    the_game_corner_scene(g, item=item, mark=mark)
    # ③ The same menu to Three Island (row 1 of Two Island's list).  The
    # game-corner scene left the player on the street at its own door (39,9);
    # the harbor's is (10,8), twenty-odd tiles west.
    # The harbor's door is a north-facing one: the player stands **above** it
    # (10,7) and walks down onto the tile (`enter_warp` nav_to's the tile one
    # step back along the step's own way).
    enter_warp(g, TWO_ISLAND_HARBOR_DOOR, "down",
               expect_map="TwoIsland_Harbor", item=item)
    sailor_sail(g, TWO_ISLAND_HARBOR_DOCK, 1, "ThreeIsland_Harbor",
                item=item, mark=mark)
    # ④ The town's two rows and the four fights.
    three_island_gang(g, item=item, mark=mark)
    # ⑤ Bond Bridge, Berry Forest, the rescue.
    berry_forest_rescue(g, item=item, mark=mark)
    # ⑥ The reunion is the game corner's OnFrame row 2; then the father.
    for _ in range(3000):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if (st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked")
                and saved_var(g, "VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER") == 3):
            break
        # A level-up's learn prompt, a naming screen, the evolution scene or
        # a door animation stops the wait without being a box: back it out and
        # re-read.  A *box* is deliberately **not** left to `clear_prompts`
        # here — its `interact()` walks a whole interaction, and the sailor's
        # ask is a `message` whose own A opens the `multichoice` under it
        # (answering a row with the same press sailed the ship out from under
        # the menu check, M1079's leg5).  One tap per box, the way a player
        # pages one.
        if st["mode"] in ("menu", "name", "evolution", "warp"):
            clear_prompts(g)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        g.step(6)
    the_moon_stone(g, item=item, mark=mark)
    settle_field(g)
    st = g.st()
    g.save()
    saved = json.loads(g.save_path.read_text())
    vars_ = dict(saved.get("vars", []))
    bag = {name: count for name, count in saved.get("bag", {}).get("slots", [])}
    flags = st["flags"]
    # The chain's own state, as the ROM's scripts leave it.
    require(bag.get("METEORITE", 0) == 0,
            f"the METEORITE is handed over, not kept: {sorted(bag.items())}")
    for name in M31_BAG:
        require(bag.get(name, 0) >= 1, f"the MOON STONE never came: {sorted(bag)}")
    require("FLAG_RESCUED_LOSTELLE" in flags, "the rescue's own flag")
    require("FLAG_GOT_MOON_STONE_FROM_JOYFUL_GAME_CORNER" in flags,
            "the father's own flag")
    require("FLAG_HIDE_LOSTELLE_IN_BERRY_FOREST" in flags, "she left the forest")
    for name, want in (("VAR_MAP_SCENE_THREE_ISLAND", 4),
                       ("VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER", 3),
                       ("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 2)):
        got = vars_.get(name)
        require(got == want, f"{name} = {got}, expected {want}")
    require(st["map"] == "TwoIsland_JoyfulGameCorner",
            f"the moon stone scene left the party at {g.pos()}")
    print(f"  [sevii] the rescue done: MOON_STONE x{bag.get('MOON_STONE')}, "
          f"METEORITE x{bag.get('METEORITE', 0)}, vars "
          f"[THREE_ISLAND {vars_.get('VAR_MAP_SCENE_THREE_ISLAND')}, "
          f"GAME_CORNER {vars_.get('VAR_MAP_SCENE_TWO_ISLAND_JOYFUL_GAME_CORNER')}, "
          f"ONE_ISLAND_PC {vars_.get('VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F')}], "
          f"money {st['money']}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    ev("m31", st)


# ── m32: back to KANTO — the Center's own send-off ──────────────────────
#
# The chain (M1080), station by station:
#
#   ① Two Island's Joyful Game Corner → its door → the harbour: the sailor's
#      Tri Pass menu (`EventScript_ChooseDestFromTwoIsland`, the map's own
#      `MULTICHOICE_ISLAND_13`), row 0 = ONE ISLAND.
#   ② One Island's harbour → the street → the Center's door → the **four exit
#      tiles** at x=12, y=6..9 (`OneIsland_PokemonCenter_1F/map.json`'s coord
#      events, armed while `VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F == 2` —
#      exactly what handing the METEORITE over left behind, m31's own edge).
#   ③ The scene itself (`OneIsland_PokemonCenter_1F/scripts.inc:413-470`):
#      BILL's "Oh, hey!" beat, the walk-to-him the tile's own `VAR_TEMP_1`
#      picks, CELIO's promise to show the player around, the two exit walks,
#      `FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL` + the scene var to **3** +
#      `clearflag FLAG_HIDE_CINNABAR_BILL` + `VAR_MAP_SCENE_CINNABAR_ISLAND = 3`
#      and `EventScript_SetSail` with `VAR_0x8004 = SEAGALLOP_ONE_ISLAND` /
#      `VAR_0x8006 = SEAGALLOP_CINNABAR_ISLAND`.
#   ④ Cinnabar's street: its OnFrame row at `VAR_MAP_SCENE_CINNABAR_ISLAND == 3`
#      is `CinnabarIsland_EventScript_ReturnFromSeviiIslands`
#      (`data/maps/CinnabarIsland/scripts.inc:63-74`): the "If you have a TRI
#      PASS…" box, BILL's six-step walk off the pier and his `removeobject`,
#      the var to **4** and the two LOSTELLE flags that move her home.
#
# **Where the crossing lands**: `sSeag[SEAGALLOP_CINNABAR_ISLAND]` is
# `MAP_CINNABAR_ISLAND (21,7)` (`src/seagallop.c:72`), i.e. the pair BILL
# boards at One Island steps off on **Cinnabar's own street** — not at
# Vermilion, and there is no Cinnabar harbour in this ROM (the island's objects
# are a woman, an old man, BILL and the boat sprite; the boat carries no
# script).  So the milestone's third assertion is the **menu gate**, not a
# second crossing: `VAR_MAP_SCENE_CINNABAR_ISLAND == 4` is what
# `EventScript_ChooseDestFromOneIsland` (`data/scripts/seagallop.inc:3-13`)
# reads to swap `MULTICHOICE_ISLAND_23` for `MULTICHOICE_SEAGALLOP_V23` — the
# island menus' new **VERMILION** row.  The leg reads the *before* side of
# that gate at the harbour it passes through (three rows: TWO ISLAND /
# THREE ISLAND / EXIT) and the milestone asserts the var the gate reads; the
# *after* side — the same harbour's menu at 4, VERMILION on row 0, and the
# `EventScript_SailToVermilion2` crossing that docks at Vermilion's pier — is
# `content_regression`'s `sevii-return-to-kanto` case, which may set the
# station up and then lets the scripts run (the case convention).
#
# No sub-boundary (m30's and m31's reason): from the moment the player steps
# onto the exit tile, every station of this leg is a map script that starts by
# itself — the Center's scene, `EventScript_SetSail`'s crossing and Cinnabar's
# OnFrame row — so a cut would land with the next scene already running.
ONE_ISLAND_HARBOR_DOOR = (8, 2)      # the harbour's own door tile (OneIsland)
ONE_ISLAND_CENTER_DOOR = (14, 5)     # the Center's door on One Island's street
ONE_ISLAND_EXIT_ROW = (12, 9)        # the four exit tiles' southern-most
CINNABAR_SEAGALLOP_DOCK = (21, 7)    # `sSeag[SEAGALLOP_CINNABAR_ISLAND]`
CINNABAR_PIER_ROW = ((21, 8), (21, 9), (21, 10), (21, 11), (21, 12), (21, 13))


def leave_game_corner(g, item=None, mark=None):
    """The Joyful Game Corner's own door, back out to Two Island's street."""
    st = g.st()
    require(st["map"] == "TwoIsland_JoyfulGameCorner",
            f"the game corner's door is its own map's business: {g.pos()}")
    walk(g, TWO_ISLAND_JGC_OUT[0], TWO_ISLAND_JGC_OUT[1] - 1, tries=400,
         item=item)
    enter_warp(g, TWO_ISLAND_JGC_OUT, "down", expect_map="TwoIsland",
               item=item)
    print(f"  [gc] out of the game corner: {g.pos()}", flush=True)
    return g.st()


def sailor_menu(g, stand=(8, 5), item=None, what=""):
    """Open a harbour sailor's Tri Pass menu, read it, and back out with B.

    `sailor_sail` (m31) drives the same window to a *destination*; this is the
    other half of it — what the list **is**.  The port's debug state carries
    the rows' own labels (`mchoice.items`, M1080) beside the cursor, so the
    destination list is legible to a driver without OCR: what
    `EventScript_ChooseDestFrom…` picked is `mc`'s own window
    (`ScriptMenu_Multichoice`'s rows from `assets/multichoice.json`), and the
    list's *shape* — three rows at `VAR_MAP_SCENE_CINNABAR_ISLAND < 4`, four
    with VERMILION first at ≥ 4 — is the gate.

    Backing out is B (`Task_MultichoiceMenu_HandleInput`'s cancel, the same
    press `clear_prompts` sends a menu); the script's own `EventScript_
    CancelSail` then releases the field.  Returns the labels.
    """
    st = g.st()
    require(st["map"].endswith("_Harbor"),
            f"the sailor's menu is a harbour's business: {g.pos()}")
    walk(g, *stand, tries=900, item=item)
    for _ in range(240):
        st = g.st()
        if st.get("mchoice"):
            break
        # A level-up's learn prompt, a naming screen, the evolution scene or
        # a door animation stops the wait without being a box; a *box* is one
        # A press at a time (the sailor's ask is a `message` whose own A opens
        # the `multichoice` under it — `interact()` there would answer a row).
        if st["mode"] in ("menu", "name", "evolution", "warp"):
            clear_prompts(g)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        if st.get("script") or st.get("locked"):
            g.step(4)
            continue
        g.face("down")   # the sailor stands at (8,6), one tile south
        g.d.press("a")
        g.step(10)
    mc = g.st().get("mchoice")
    require(mc, f"the sailor's Tri Pass menu never opened: {g.pos()}")
    require(g.st()["map"].endswith("_Harbor"),
            f"a press answered the menu instead of opening it: {g.pos()}")
    rows = list(mc["items"])
    g.d.press("b")
    g.step(10)
    for _ in range(200):
        st = g.st()
        if (not st.get("mchoice") and not st.get("script")
                and not st.get("locked")):
            break
        # No A presses here: the sailor's own ask is the `message` under the
        # menu, and an A would open a *new* one (`interact()` walks a whole
        # interaction). The cancel's own `EventScript_CancelSail` releases the
        # field by itself.
        g.step(4)
    left = g.st().get("mchoice")
    require(not left, f"the Tri Pass menu never closed: {g.pos()} {left}")
    print(f"  [sail] {what}: the Tri Pass menu reads {rows}", flush=True)
    return rows


def one_island_center_exit(g, item=None, mark=None):
    """One Island's harbour → street → the Center → the four exit tiles, then
    BILL's whole send-off scene out to the crossing.

    The tiles are **walked**, not talked to: the player lands on the Center's
    door tile (9,9) and the first row it can reach is the southern-most one
    (12,9), whose own `VAR_TEMP_1 = 4` picks `…_PlayerWalkToBillBottom`.  The
    scene ends in `EventScript_SetSail`, so the wait is the crossing itself —
    `fadescreen FADE_TO_BLACK` + `DoSeagallopFerryScene` (160 frames of sea,
    `Task_Seagallop_3`'s `sSeag` warp) — and it ends on Cinnabar's street.
    Returns the boxes it saw."""
    enter_warp(g, ONE_ISLAND_HARBOR_DOOR, "up", expect_map="OneIsland",
               item=item)
    enter_warp(g, ONE_ISLAND_CENTER_DOOR, "up",
               expect_map="OneIsland_PokemonCenter_1F", item=item)
    texts = []
    # The last tile *before* the row, then the step onto it by hand: the row's
    # own scene starts on that step (`lockall` + BILL's exclamation), and the
    # pager below has to own the frame it starts on — a `walk` to the tile
    # itself pages the first box away inside its own step loop.
    walk(g, ONE_ISLAND_EXIT_ROW[0] - 1, ONE_ISLAND_EXIT_ROW[1], tries=900,
         item=item)
    g.face("right")
    g.d.press("right")
    g.step(6)
    for _ in range(6000):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st["map"] == "CinnabarIsland":
            break
        for t in st.get("dtext") or []:
            if t not in texts:
                texts.append(t)
        if st["mode"] in ("menu", "name", "evolution", "warp"):
            clear_prompts(g)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        g.step(6)
    require(g.st()["map"] == "CinnabarIsland",
            f"the send-off's own crossing never docked: {g.pos()}")
    st = g.st()
    require((st["x"], st["y"]) == CINNABAR_SEAGALLOP_DOCK,
            f"`sSeag`'s own Cinnabar tile is {CINNABAR_SEAGALLOP_DOCK}: "
            f"{g.pos()}")
    var = saved_var(g, "VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F")
    require(var == 3,
            f"the send-off's own write: VAR_MAP_SCENE_ONE_ISLAND_POKEMON_"
            f"CENTER_1F = {var}, expected 3")
    text = " ".join(" ".join(texts).split())
    require("Oh, hey" in text,
            f"BILL's own opening box: {text[:220]!r}")
    require("We got it done" in text,
            f"the scene's own second box: {text[:220]!r}")
    require("head back to KANTO" in text,
            f"the scene's own send-off line: {text[:220]!r}")
    require("show you around" in text,
            f"CELIO's own promise: {text[:220]!r}")
    print(f"  [send-off] the Center's own scene: {len(texts)} boxes, docked "
          f"at CINNABAR {g.pos()}", flush=True)
    return text


def cinnabar_return_scene(g, item=None, mark=None):
    """Cinnabar's street: the OnFrame row at `VAR_MAP_SCENE_CINNABAR_ISLAND ==
    3` — `…_ReturnFromSeviiIslands`, BILL's good-bye and his walk off the pier.

    The row is armed by the Center's own scene (the crossing lands with the var
    already at 3), so it runs the frame the ferry hands the field over: the
    "If you have a TRI PASS, you can go again" box, `waitmovement`,
    `removeobject LOCALID_CINNABAR_BILL`, the var to 4 and the two LOSTELLE
    flags.  Returns the boxes it saw."""
    texts = []
    for _ in range(3000):
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        for t in st.get("dtext") or []:
            if t not in texts:
                texts.append(t)
        if (st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked")
                and saved_var(g, "VAR_MAP_SCENE_CINNABAR_ISLAND") == 4):
            break
        if st["mode"] in ("menu", "name", "evolution", "warp"):
            clear_prompts(g)
            continue
        if st["mode"] == "dialog":
            g.tap("a")
            continue
        g.step(6)
    var = saved_var(g, "VAR_MAP_SCENE_CINNABAR_ISLAND")
    require(var == 4,
            f"the return scene's own write: VAR_MAP_SCENE_CINNABAR_ISLAND "
            f"= {var}, expected 4")
    text = " ".join(" ".join(texts).split())
    require("TRI-PASS" in text,
            f"the scene's own box (`CinnabarIsland_Text_IfYouHaveTriPass"
            f"YouCanGoAgain`): {text[:220]!r}")
    require("VERMILION" in text,
            f"the box that names the menu's new row: {text[:240]!r}")
    print(f"  [return] Cinnabar's own row: {len(texts)} boxes — "
          f"{text[:110]!r}", flush=True)
    return text


def m32_return_to_kanto(g, ev, resume=None):
    """Back to KANTO: One Island's Center empties out, BILL takes the player
    across to **Cinnabar's** street, and the island menus' own VERMILION row
    opens up — the post-game's third leg, run from m31's own checkpoint (the
    Joyful Game Corner, the METEORITE gone and the scene var at 2).

    The three assertions are the work order's: the Center's var at **3**, the
    island var (the menu gate) at **4**, and the Tri Pass list itself — read
    on the way *in* (the harbour the leg passes through, three rows and no
    VERMILION) and pinned as a gate by the var the scripts read; the after
    side, four rows with VERMILION first, is `sevii-return-to-kanto`'s
    (`content_regression.py`) and the port's own unit test's."""
    require(resume is None,
            f"m32 has no sub-boundary to resume from (its whole run is a chain "
            f"of self-firing map scenes); got {resume!r}")
    mark = g.whiteouts
    item = road_item(g)
    # ① The game corner → Two Island's street → its harbour → ONE ISLAND.
    leave_game_corner(g, item=item, mark=mark)
    walk(g, TWO_ISLAND_HARBOR_DOOR[0], TWO_ISLAND_HARBOR_DOOR[1] - 1,
         tries=2600, item=item)
    enter_warp(g, TWO_ISLAND_HARBOR_DOOR, "down",
               expect_map="TwoIsland_Harbor", item=item)
    sailor_sail(g, TWO_ISLAND_HARBOR_DOCK, 0, "OneIsland_Harbor",
                item=item, mark=mark)
    # ② The gate's own *before* side, read while the player is standing on the
    # harbour's dock tile (the sailor is one tile south of it).
    before = sailor_menu(g, TWO_ISLAND_HARBOR_DOCK, item=item,
                         what="One Island, CINNABAR at 3")
    require("VERMILION" not in before,
            f"the VERMILION row is behind the var the story has not written "
            f"yet: {before}")
    require(len(before) == 3,
            f"One Island's pre-gate list is TWO ISLAND / THREE ISLAND / EXIT: "
            f"{before}")
    # ③ The Center's own four tiles and the send-off out to Cinnabar.
    send_off = one_island_center_exit(g, item=item, mark=mark)
    # ④ Cinnabar's street: BILL's good-bye, the var to 4.
    goodbye = cinnabar_return_scene(g, item=item, mark=mark)
    settle_field(g)
    st = g.st()
    g.save()
    saved = json.loads(g.save_path.read_text())
    vars_ = dict(saved.get("vars", []))
    flags = st["flags"]
    for name, want in (("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 3),
                       ("VAR_MAP_SCENE_CINNABAR_ISLAND", 4)):
        got = vars_.get(name)
        require(got == want, f"{name} = {got}, expected {want}")
    require("FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL" in flags,
            "BILL left the Center's counter (the scene's own setflag)")
    require("FLAG_HIDE_CINNABAR_BILL" in flags,
            "his own `removeobject` raised the hide flag — the half that "
            "survives a map reload (`RemoveObjectEventByLocalIdAndMap`, "
            "src/event_object_movement.c:1520-1528)")
    require("FLAG_HIDE_TWO_ISLAND_GAME_CORNER_LOSTELLE" in flags,
            "the return scene's own LOSTELLE flag")
    require("FLAG_HIDE_LOSTELLE_IN_HER_HOME" not in flags,
            "…and the house she is back in")
    require(st["map"] == "CinnabarIsland",
            f"the good-bye left the party at {g.pos()}")
    # BILL's own `removeobject`: the pier he walked down is empty (the boat
    # sprite it walked past keeps its flag, set since m30's crossing, so it is
    # not in the NPC list either).
    near = [n for n in g.d.npcs()
            if n["x"] in (20, 21, 23) and 5 <= n["y"] <= 15]
    require(not near, f"BILL's own `removeobject` left somebody on the pier: "
                      f"{near}")
    print(f"  [kanto] the send-off done: vars [ONE_ISLAND_PC "
          f"{vars_.get('VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F')}, "
          f"CINNABAR {vars_.get('VAR_MAP_SCENE_CINNABAR_ISLAND')}], money "
          f"{st['money']}, party "
          f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}", flush=True)
    ev("m32", st)


# ── m33: Oak's own sixty — the NATIONAL DEX ─────────────────────────────
#
# The gate is the ROM's, in the lab's own two scripts:
#
#   * `PalletTown_ProfessorOaksLab_EventScript_ProfOak` sends a game-cleared
#     save to `…_TryStartNationalDexScene` (`goto_if_set FLAG_SYS_GAME_CLEAR`,
#     PalletTown_ProfessorOaksLab/scripts.inc:565);
#   * that scene rates the dex in person and only goes on when **60 Kanto
#     species are caught** and `FLAG_WORLD_MAP_ONE_ISLAND` is up
#     (`goto_if_lt VAR_0x8009, 60, …_DontStartNationalDexScene`, :904-908);
#   * it then plays the two dex units, the upgrade fanfare and
#     `special EnableNationalPokedex` (:107) — which is `FLAG_SYS_NATIONAL_DEX`
#     *and* the `VAR_NATIONAL_DEX = 0x6258` it is mirrored in
#     (src/event_data.c:99-113) — and the lab's own OnTransition moves the scene
#     var on as the player walks back in (:17-18).
#
# `PalletTown`'s street scene (`PalletTown_OnFrame`'s `VAR_MAP_SCENE_PALLET_
# TOWN_OAK == 2`, PalletTown/scripts.inc:38) is the *other* door into the same
# scene, and this save has **already spent it**: m26 walked through Pallet
# Town after the league and the var reads 3 (the "honest effort" row, the
# sub-sixty branch).  So the leg walks into the lab, which is where a player
# who has already been rated once would go.
#
# Two states that are easy to confuse, and this leg keeps them apart:
# `national_dex_ready` is the **port's** own post-game marker (raised by the
# Hall of Fame in m29) and `FLAG_SYS_NATIONAL_DEX` is the **ROM's**
# `IsNationalPokedexEnabled`.  The leg reads both *before* the scene — the
# marker is up (the league is done) and the flag is not (Oak has not spoken) —
# and both after it, so the upgrade is the thing that raised the flag and
# nothing here re-raises the marker.  The Dunsparce Tunnel's two port-side
# writers used to read the port's marker instead (M1079 §6.1); M1082 moved them
# onto this same rule and let the map's compiled `OnTransition` run, so the two
# spellings are the same state everywhere the field asks.  The control lives in
# the content case `dunsparce-tunnel-national-dex`.
M33_ALREADY = ("CHARMANDER", "CHARMELEON", "CHARIZARD", "PIDGEY", "RATTATA",
               "RATICATE", "ODDISH", "KRABBY")
M33_LAB_DOOR = (16, 13)          # the lab's own door tile on Pallet's street
M33_LAB_STAND = (16, 14)         # ...faced from below
M33_OAK_STAND = (6, 4)           # OAK's desk (6,3), faced from below
CERULEAN_CAVE_DOOR = (1, 12)     # Cerulean's own cave warp
CERULEAN_CAVE_STAND = (1, 13)    # ...whose approach is the tile below
VIRIDIAN_POND_STAND = (14, 25)   # the pond's (11..16, 26..30) north bank
VIRIDIAN_POND_PATCH = [(11, 26), (16, 30)]
ROUTE22_PATCH = [(35, 10), (38, 12)]   # the east half's grass (the fence row
                                       # splits the route; the walk arrives in
                                       # the east half)
CINNABAR_CHANNEL_PATCH = [(4, 4), (4, 1)]  # the north channel (rate 2)


def oak_national_dex(g, ev, caught, ledger, mark):
    """The leg's tail: Pallet Town's lab, OAK's desk and the upgrade scene.

    The two-state check the work order asks for is the pair of reads at the
    door: `national_dex_ready` (the Hall of Fame's own marker, m29) is up and
    `FLAG_SYS_NATIONAL_DEX` is **not** — so the scene is what raises the ROM
    flag, and the port's marker is not a re-spelling of it."""
    for _ in range(12):
        st = g.st()
        m = st["map"]
        if m == "PalletTown_ProfessorOaksLab":
            break
        if m == "CinnabarIsland":
            # The sea road home leaves the player *on* Cinnabar's water: the
            # north channel's own crossing starts from the island's shore, so
            # the surfer climbs out first.
            walk(g, *CINNABAR_SHORE, tries=900, item=road_item(g), water=True,
                 elev_aware=True)
            st = g.st()
            if g.grid()["grid"][st["y"]][st["x"]] == "~":
                continue
        if m in ("CinnabarIsland", "Route21_South", "Route21_North",
                 "PalletTown"):
            route21_cross(g, road_item(g), mark)
            st = g.st()
            # The crossing lands the player in Pallet's *sea*: the lab's door
            # is on the grass above it.
            if (st["map"] == "PalletTown"
                    and g.grid()["grid"][st["y"]][st["x"]] == "~"):
                walk(g, *PALLET_SHORE, tries=900, item=road_item(g),
                     water=True, elev_aware=True)
            continue
        if m == "PalletTown_PokemonCenter_1F":
            leave_center(g)
            continue
        raise Replan(f"m33 cannot reach Oak's lab from {g.pos()}")
    st = g.st()
    require("FLAG_SYS_NATIONAL_DEX" not in st["flags"],
            "the national dex was already enabled before the scene ran")
    walk(g, *M33_LAB_STAND, tries=900, item=road_item(g))
    g.face("up")
    g.d.press("up")
    g.step(20)
    g.wait("control_ready", 600, must=False)
    require(g.st()["map"] == "PalletTown_ProfessorOaksLab",
            f"the lab's own door: {g.pos()}")
    for _ in range(30):
        if g.st()["map"] == "PalletTown_ProfessorOaksLab":
            break
        g.step(10)
    walk(g, *M33_OAK_STAND, tries=900, item=road_item(g))
    # Face the desk with real presses: `face` alone leaves the first A on the
    # turn's own frames (the content case's `national-dex-upgrade` measured the
    # same thing — the box only opens once the facing has landed).
    for _ in range(2):
        g.d.press("up")
        g.step(4)
    # The scene is a run of boxes, `waitbuttonpress` beats, two `delay`s and a
    # fanfare — a player leaning on A.  The naming screen cannot come up here
    # (no mon is caught), so `clear_prompts` is only the level-up/evolution
    # safety net.
    for _ in range(6000):
        st = g.st()
        if "FLAG_SYS_NATIONAL_DEX" in st["flags"]:
            break
        if clear_prompts(g):
            continue
        g.tap("a")
    st = g.st()
    require("FLAG_SYS_NATIONAL_DEX" in st["flags"],
            f"the upgrade scene never ran: {g.pos()} mode {st['mode']}")
    saved_var(g, "VAR_NATIONAL_DEX")
    saved = json.loads(g.save_path.read_text())
    vars_ = dict(saved.get("vars", []))
    require(vars_.get("VAR_NATIONAL_DEX") == 0x6258,
            f"VAR_NATIONAL_DEX = {vars_.get('VAR_NATIONAL_DEX')!r}, expected "
            f"0x6258 (`EnableNationalPokedex`'s own magic pair)")
    require("national_dex_ready" in saved.get("story_flags", []),
            "the Hall of Fame's own marker is still up next to the ROM flag — "
            f"story flags {saved.get('story_flags', [])[-4:]}")
    require(vars_.get("VAR_MAP_SCENE_PALLET_TOWN_OAK") == 3,
            "the street scene's own var moved")
    settle_field(g)
    st = g.st()
    print(f"  [oak] the dex upgraded: {len(caught)} caught, "
          f"{len(ledger)} this leg, money {st['money']}, party "
          f"{[(m['sp'], m['lv']) for m in st['party']]}", flush=True)
    ev("m33", st)
    return st


def safari_catch(g, targets, patch=None, laps=60, item=None, mark=None,
                 balls_floor=2):
    """The Safari Zone's own ball (M1081): the action menu's first row is
    **BALL** (`gText_SafariZoneMenu`'s "BALL BAIT\\nROCK RUN",
    src/battle_main.c's safari branch), and the throw is
    `throw_safari_ball` — no weakening round, no bag page, and a Safari Ball's
    own 1.5x factor.  A target takes the ball until it lands or the visit runs
    out of balls; anything else is RUN (the menu's fourth row).

    Returns the same ledger rows `hunt` does."""
    want = list(dict.fromkeys(targets))
    caught = []
    for lap in range(laps):
        if not want:
            break
        st = g.st()
        if mark is not None and g.whiteouts > mark:
            raise Whiteout(g.last_whiteout)
        if st.get("safari") and not st["safari"][0]:
            print(f"  [safari] the visit is over: {st['safari']}", flush=True)
            break
        if g.bag_count("SAFARI_BALL") <= balls_floor:
            print(f"  [safari] {g.bag_count('SAFARI_BALL')} balls left — "
                  f"leaving the rest of the list {want}", flush=True)
            break
        if st["mode"] == "dialog":
            g.interact()
            continue
        if clear_prompts(g):
            continue
        if g.in_battle_chain(st):
            b = g.battle_state()
            if not b:
                g.wait("battle", 900, must=False)
                b = g.battle_state()
            if not b:
                continue
            if b.get("trainer"):
                road_battle(g, item=item)
                continue
            sp = foe_species(b)
            before = st["dex"][1]
            if sp in want:
                g.battle_menu_to(0)          # BALL
                g.d.press("a")
                g.step(12)
                for _ in range(600):
                    st2 = g.st()
                    if st2["dex"][1] > before:
                        page_caught_mon(g)
                        caught.append({"sp": sp, "ball": "SAFARI_BALL",
                                       "balls": 0, "lv": b.get("foe_lv")})
                        want = [t for t in want if t != sp]
                        print(f"  [safari] {sp} Lv{b.get('foe_lv')} in the "
                              f"ball — {len(want)} left: {want}", flush=True)
                        break
                    if not g.in_battle_chain(st2):
                        break
                    if (st2.get("battle") or {}).get("phase") == "menu":
                        g.battle_menu_to(0)
                        g.d.press("a")
                        g.step(12)
                        continue
                    g.tap("a")
                continue
            # not this one: RUN (the menu's fourth row)
            g.battle_menu_to(3)
            g.d.press("a")
            g.step(12)
            for _ in range(120):
                if not g.in_battle_chain(g.st()):
                    break
                g.tap("a")
            continue
        if patch is None:
            patch = grass_patch(g)
        x, y = patch[lap % len(patch)]
        g.nav_to(x, y, tries=300, avoid_grass=False, fight=False)
    if want:
        print(f"  [safari] the visit ended with {want} still missing "
              f"(dex caught {g.st()['dex'][1]})", flush=True)
    return caught


def leave_map_by_warp(g, dest_map, item=None, tries=30):
    """Step onto a warp tile of the current map whose destination is
    `dest_map` (M1081: a cave's or a building's way out, where the leg only
    knows the name it came from).

    The driver's planner refuses `w` tiles (`NAV_BLOCKED`) and a warp fires on
    *arrival*, so this is `take_door`'s shape: stand on a walkable neighbour
    of the map's own warp and press toward it.  A floor can have several
    neighbours and only one of them in the player's own pocket (the Tower's 6F
    is a warren), so every candidate is tried before the stop gives up."""
    for _ in range(tries):
        st = g.st()
        if st["map"] == dest_map:
            return st
        snap = g.d.map()
        grid = snap["grid"]
        if grid[st["y"]][st["x"]] == "w":
            # Standing on a warp tile (the stair a climb just landed on): the
            # planner refuses `w`, so step off it first.
            step_off_warp(g)
            continue
        cands = []
        for cand in snap["warps"]:
            if cand["dest"] != dest_map:
                continue
            if grid[cand["y"]][cand["x"]] != "w":
                continue
            for dx, dy, direction in ((0, 1, "up"), (0, -1, "down"),
                                      (1, 0, "left"), (-1, 0, "right")):
                ax, ay = cand["x"] + dx, cand["y"] + dy
                if (0 <= ay < len(grid) and 0 <= ax < len(grid[0])
                        and grid[ay][ax] in ".g"):
                    cands.append(((ax, ay), direction))
        require(cands, f"no warp from {st['map']} to {dest_map}")
        for approach, direction in cands:
            try:
                take_door(g, approach, direction, dest_map, item=item)
                break
            except (AssertionError, Replan):
                if g.st()["map"] != st["map"]:
                    # The map changed under the attempt — a whiteout, or a
                    # press that rode a different stair than the one the walk
                    # was aiming at (M1083's Tower run: the 6F list was tried
                    # from 5F, where those approaches do not exist).  The
                    # candidate list belongs to the old map: re-read everything
                    # instead of spending the rest of the list on coordinates
                    # of a floor the player has left.
                    break
                continue
        else:
            raise Replan(f"no walkable approach to the {dest_map} warp from "
                         f"{g.pos()}")
    require(g.st()["map"] == dest_map,
            f"the warp to {dest_map} never fired: {g.pos()}")
    return g.st()


def center_restock(g, door, center_map, stand=(7, 4), pp_floor=0.5,
                   hp_floor=0.6):
    """A player's own habit between stops: when the lead's **PP** (or its bar)
    has run down, walk into the town's Center and take the heal.

    The Center is the only thing that restores PP on a fresh capture — the bag
    carries no PP item and the marts sell none, and the tour's own lead is
    what has to carry a chain of ~30 battles (M1084; M1083 §5's whiteouts were
    exactly this: CHARIZARD's SCRATCH/CUT/STRENGTH/METAL_CLAW are 115 PP all
    told, and the party fainted on the far side of the Tower with them spent).
    Returns whether the trip happened."""
    party = (g.st().get("party") or [])
    if not party:
        return False
    lead = party[0]
    hp_frac = lead["hp"] / max(1, lead["max"])
    pp_frac = g.pp_frac()
    if pp_frac > pp_floor and hp_frac > hp_floor:
        return False
    before = g.pp_left()
    heal_at_center(g, door, "up", center_map, stand=stand)
    leave_center(g)
    print(f"  [restock] {lead['sp']} at {pp_frac:.0%} PP / {hp_frac:.0%} HP "
          f"-> {g.pp_left()} PP ({before} before)", flush=True)
    return True


def the_tower(g, tour, item=None, mark=None):
    """Lavender's Pokémon Tower up to 7F and back — its own table is GASTLY
    (20), CUBONE (5) and 7F's HAUNTER (ten), one stair above `tower_climb`'s
    6F.  The climb is the leg's own helpers; the way down is the floors' stair
    warps (`leave_map_by_warp`), and the two warp-tile steps the planner used
    to refuse are what M1083 taught it (a staircase may be a *goal*).

    The floors are a fight chain (Channelers, the 2F rival's own row, the
    ghosts) and the tour's party is one strong lead with low-level backups, so
    the stop is a **ladder** like m19's: heal and stock SUPER POTIONs in the
    town first, then walk the errand up to three times — a whiteout inside the
    Tower wakes the player at 5F's purified zone, which is where the
    idempotent `tower_climb` picks the walk up again."""
    def tower_heal():
        """5F's own purified zone — the Tower's only heal, three rows below
        the 7F table.  `tower_purify` walks down to it only when the lead
        cannot carry what is ahead, and `tower_climb` is the way back up
        (idempotent, so it resumes from whatever floor the trip left).

        The trip starts by stepping off 7F when the hunt calls this from the
        top floor: `tower_purify`'s own descent is written from 6F (its stair
        is the (18,10) tile entered from (18,9)), and 7F has no such approach
        — the walk died on a wall there in M1083's third capture."""
        if party_fit(g.st(), 0.5):
            return
        if g.st()["map"] == "PokemonTower_7F":
            leave_map_by_warp(g, "PokemonTower_6F", item=item)
        if tower_purify(g, item, mark):
            tower_climb(g, item, mark)

    def tower_town_heal():
        """Walk out of the Tower and take the Lavender Center's own heal.

        The Center restores **PP**, which is what a long catch tour's lead
        actually runs out of: the m33 party's CHARIZARD carries SCRATCH/CUT/
        STRENGTH/METAL_CLAW (115 PP all told) and the tour fights ~100 battles
        before the Tower, so the tail of the chain ends in Struggle recoil —
        the parallel gate's own tower segment fainted twice at exactly this
        (M1083).  5F's purified zone heals HP and status but not PP, so the
        counter-faint answer is the town's Center."""
        for _ in range(12):
            st = g.st()
            if st["map"] == "LavenderTown":
                break
            if st["map"] == "LavenderTown_PokemonCenter_1F":
                break
            if not st["map"].startswith("PokemonTower_"):
                raise Replan(f"the Tower's own door: {g.pos()}")
            floor = tower_floor(st["map"])
            nxt = (f"PokemonTower_{floor - 1}F" if floor > 1
                   else "LavenderTown")
            leave_map_by_warp(g, nxt, item=item)
        if g.st()["map"] == "LavenderTown":
            heal_at_center(g, LAVENDER_CENTER_DOOR, "up",
                           "LavenderTown_PokemonCenter_1F", stand=(7, 4))
        leave_center(g)
        # the town's shelf too: the next chain starts on a fresh bar
        lavender_mart(g, super_potions=5)
        return g.st()

    for attempt in range(1, 4):
        stake = g.whiteouts if mark is None else mark
        try:
            if attempt > 1:
                # a faint (or a dry-move Struggle) is what threw the last
                # attempt: the town's Center is the only thing that restores
                # the PP the chain spent
                tower_town_heal()
            st = g.st()
            if st["map"] in ("LavenderTown", "LavenderTown_PokemonCenter_1F"):
                # The town's own ritual before the Tower (m19's habit): the
                # seven floors are a chain of trainers and the tour's backups
                # are low — a lead that arrives at 100 % still leaves the
                # last floor at half (M1083's first two captures both fainted
                # somewhere on 5F/6F).  Unconditional, so the stop never
                # starts a chain on a bar the previous road left dented.
                if st["map"] != "LavenderTown_PokemonCenter_1F":
                    heal_at_center(g, LAVENDER_CENTER_DOOR, "up",
                                   "LavenderTown_PokemonCenter_1F",
                                   stand=(7, 4))
                leave_center(g)
                if g.bag_count("SUPER_POTION") < 3:
                    lavender_mart(g, super_potions=5)
            st = g.st()
            if st["map"] == "LavenderTown_PokemonCenter_1F":
                leave_center(g)
                st = g.st()
            if not st["map"].startswith("PokemonTower_"):
                tower_gate(g, item)
            st = g.st()
            if st["map"] != "PokemonTower_6F":
                tower_climb(g, item, mark)
            tower_heal()
            st = g.st()
            if st["map"] == "PokemonTower_6F":
                # 7F is one more stair — 6F's own (11,16) warp, which is the
                # floor's first to `PokemonTower_7F`.  GASTLY (20), CUBONE (5)
                # and HAUNTER (10) are its table.
                leave_map_by_warp(g, "PokemonTower_7F", item=item)
                st = g.st()
                if st["map"] == "PokemonTower_7F":
                    tour(["GASTLY", "CUBONE", "HAUNTER"],
                         map_name="PokemonTower_7F", laps=300,
                         heal=tower_heal)
                    leave_map_by_warp(g, "PokemonTower_6F", item=item)
            for floor in ("PokemonTower_5F", "PokemonTower_4F",
                          "PokemonTower_3F", "PokemonTower_2F",
                          "PokemonTower_1F"):
                if g.st()["map"] == floor:
                    break
                leave_map_by_warp(g, floor, item=item)
            leave_map_by_warp(g, "LavenderTown", item=item)
            require(g.st()["map"] == "LavenderTown",
                    f"the Tower's own door: {g.pos()}")
            # The errand ends at the town's own counter: a player restocks
            # before the road south, and the Center is the only thing that puts
            # the chain's spent PP back (M1083's tower segment fainted *after*
            # the Tower, on Route 12's grass, with the lead's 115 PP spent).
            tower_town_heal()
            return g.st()
        except AssertionError as thrown:
            # A whiteout inside the Tower does not always surface as
            # `Whiteout`: the walks around it raise their own errors (a
            # `Replan` from the stair ladder, or a plain assertion from a
            # helper that read the *old* floor's warp list — M1083's "no warp
            # from 5F to 7F" was a fainted party at 5F's zone).  The whiteout
            # counter is the honest signal, so a moved counter retries the
            # errand and anything else re-raises.
            if attempt == 3:
                raise
            if g.whiteouts > stake or isinstance(thrown, (Whiteout, Replan)):
                print(f"  [tower] the Tower threw the party back "
                      f"(whiteouts {stake} -> {g.whiteouts}, "
                      f"{type(thrown).__name__}: {thrown}); on "
                      f"{g.pos()[0]}, climbing again", flush=True)
                continue
            raise
    raise AssertionError(f"the Tower never came: {g.pos()}")


def the_cerulean_cave(g, tour, item=None, mark=None):
    """Cerulean Cave's first floor — the post-game cave behind the city.

    Its table (rate 7, levels 46..61) is where the tour's last Kanto species
    live: PARASECT and MAGNETON in its twenty-weight slots, MACHOKE, PRIMEAPE
    and DITTO at ten, ELECTRODE and WOBBUFFET at five and four.  The cave is
    *dangerous* for this party (the wilds are five levels under the lead and
    hit back), so the stop drinks its HYPER POTIONs through `hunt`'s own
    `drink` and walks back out to Cerulean's Center whenever the lead is under
    half — the city is one warp away."""
    st = g.st()
    require(st["map"] == "CeruleanCity", f"the cave's doorstep: {g.pos()}")

    def top_up():
        leave_map_by_warp(g, "CeruleanCity", item=item)
        cerulean_center(g)
        walk(g, *CERULEAN_CAVE_STAND, tries=900, item=item)
        enter_warp(g, CERULEAN_CAVE_DOOR, "up",
                   expect_map="CeruleanCave_1F", item=item)

    walk(g, *CERULEAN_CAVE_STAND, tries=900, item=item)
    enter_warp(g, CERULEAN_CAVE_DOOR, "up", expect_map="CeruleanCave_1F",
               item=item)
    tour(["PARASECT", "MACHOKE", "ELECTRODE", "PRIMEAPE", "WOBBUFFET",
          "MAGNETON", "DITTO"], map_name="CeruleanCave_1F", laps=280,
         heal=top_up)
    leave_map_by_warp(g, "CeruleanCity", item=item)
    return g.st()


def m33_national_dex(g, ev, resume=None):
    """Oak's sixty: the catch tour out of Cinnabar and back, and the upgrade
    scene in his lab.

    Run from **m32**'s own checkpoint (Cinnabar's street, BILL's good-bye done,
    eight species caught).  The tour is the reusable `hunt`/`fish_new` parts:
    a stop is one map's own encounter table plus the species this tour has not
    caught yet, and the ledger is folded into `caught` as it goes.  The
    sub-boundaries are the stops' own ends, so the parallel plan can cut the
    long walk the way it cuts m27's seeker farm."""
    mark = g.whiteouts
    caught = set(M33_ALREADY)
    ledger = []

    def tour(targets, **kw):
        """One stop: hand the hunt only what is still missing, fold what lands
        back in, and keep the ledger."""
        todo = [t for t in targets if t not in caught]
        fish = kw.pop("fish", False)
        if not todo:
            return []
        rows = (fish_new if fish else hunt)(g, todo, item=road_item(g),
                                            mark=mark, **kw)
        for row in rows:
            caught.add(row["sp"])
            ledger.append(row)
        st = g.st()
        print(f"  [tour] dex caught {st['dex'][1]} ({len(caught)} accounted, "
              f"{len(ledger)} this leg); bags "
              f"{[(b, g.bag_count(b)) for b in BALL_ORDER if g.bag_count(b)]}",
              flush=True)
        return rows

    def the_kit():
        st = g.st()
        require(st["map"] in ("CinnabarIsland", "CinnabarIsland_Mart"),
                f"m32 left the party on Cinnabar's street: {g.pos()}")
        cinnabar_mart(g, super_potions=0, hyper_potions=0, repels=0,
                      great_balls=40, ultra_balls=0, item=road_item(g))
        st = g.st()
        balls = sum(g.bag_count(b) for b in BALL_ORDER)
        require(balls >= 30, f"the kit never came: {st['bag'][-6:]}")
        print(f"  [kit] {balls} balls, purse {st['money']}", flush=True)
        at_boundary(g, "m33a_kit")

    def the_shore():
        """Cinnabar's own water: the rod's HORSEA/MAGIKARP off the north
        channel, then TENTACOOL out of the sea itself."""
        st = g.st()
        if st["map"] == "CinnabarIsland_PokemonCenter_1F":
            leave_center(g)
        elif st["map"] == "CinnabarIsland_Mart":
            leave_mart_cinnabar(g)
        walk(g, *CINNABAR_FISH_STAND, tries=900, item=road_item(g))
        g.face("left")
        tour(["HORSEA", "MAGIKARP"], fish=True, laps=40)
        if "TENTACOOL" not in caught:
            # the channel in front of the stand is the sea's own table (rate
            # 2) and the whole of it is TENTACOOL: the surf walk is the roll,
            # and the channel's own column (4, 0..14) is the lap
            surf_water(g, facing="left")
            tour(["TENTACOOL"], patch=[(4, 1), (4, 14)], water=True, laps=140)
            walk(g, *CINNABAR_FISH_STAND, tries=900, item=road_item(g),
                 water=True, elev_aware=True)
            require(g.st()["map"] == "CinnabarIsland"
                    and (g.st()["x"], g.st()["y"]) == CINNABAR_FISH_STAND,
                    f"the shore walk back: {g.pos()}")
        at_boundary(g, "m33b_shore")

    def the_mansion():
        mansion_enter(g, item=road_item(g), mark=mark)
        tour(["GRIMER", "KOFFING", "GROWLITHE", "WEEZING"],
             map_name="PokemonMansion_1F", laps=300)
        walk(g, 8, 32, tries=900, item=road_item(g))
        g.face("down")
        g.d.press("down")
        g.step(20)
        g.wait("control_ready", 600, must=False)
        require(g.st()["map"] == "CinnabarIsland",
                f"the mansion's front door: {g.pos()}")
        at_boundary(g, "m33c_mansion")

    def the_road_home():
        """Route 21 north: the surf home, and TANGELA's own island."""
        route21_cross(g, road_item(g), mark)
        st = g.st()
        require(st["map"] == "PalletTown", f"Pallet's shore: {g.pos()}")
        if "TANGELA" not in caught:
            walk(g, *PALLET_SEA_EDGE, tries=900, item=road_item(g), water=True,
                 elev_aware=True)
            if g.st()["map"] == "PalletTown":
                walk_to_map(g, "down", "Route21_North", presses=12,
                            item=road_item(g))
            tour(["TANGELA"], map_name="Route21_North", laps=160, water=True,
                 tries=900)
            for _ in range(20):
                if g.st()["map"] == "PalletTown":
                    break
                if g.st()["map"] == "Route21_North":
                    walk(g, *ROUTE21_NORTH_GATE, tries=900, item=road_item(g),
                         water=True, elev_aware=True)
                    walk_to_map(g, "up", "PalletTown", presses=10,
                                item=road_item(g))
                else:
                    raise Replan(f"m33 is off Route 21: {g.pos()}")
        st = g.st()
        require(st["map"] == "PalletTown", f"Pallet Town: {g.pos()}")
        at_boundary(g, "m33d_route21")

    def the_west_road():
        """Route 1 to Viridian: the pond's own table, the ball shelf, and
        Route 22's grass."""
        pallet_to_viridian(g, road_item(g), mark)
        viridian_center(g, road_item(g))
        # The counter first: the tour's purse is the seeker farm's own and the
        # early shelf's POKé BALL is a fifth of Cinnabar's GREAT BALL — the
        # stack of HYPER POTIONs m27's farm left is what buys the 200-odd
        # balls the rest of the walk spends.
        viridian_mart(g, potions=0, antidotes=0, item=road_item(g), balls=218,
                      sell={"HYPER_POTION": 45})
        st = g.st()
        require(g.bag_count("POKE_BALL") >= 100,
                f"Viridian's ball shelf never came: {st['bag'][-5:]}")
        require(st["money"] >= 500,
                f"the Safari Zone's ¥500 has to survive the counter: "
                f"money {st['money']}")
        if "POLIWAG" not in caught or "GOLDEEN" not in caught:
            st = g.st()
            if (st["x"], st["y"]) != VIRIDIAN_POND_STAND:
                walk(g, *VIRIDIAN_POND_STAND, tries=900, item=road_item(g))
            g.face("down")
            tour(["POLIWAG", "GOLDEEN"], fish=True, laps=40)
        if "PSYDUCK" not in caught:
            walk(g, *VIRIDIAN_POND_STAND, tries=900, item=road_item(g))
            surf_water(g, facing="down")
            tour(["PSYDUCK"], patch=VIRIDIAN_POND_PATCH, water=True, laps=80)
            # …and off the water again: the pond's north bank is (14,25)
            walk(g, 14, 26, tries=900, item=road_item(g), water=True,
                 elev_aware=True)
            walk(g, *VIRIDIAN_POND_STAND, tries=900, item=road_item(g),
                 water=True, elev_aware=True)
            require(g.st()["map"] == "ViridianCity",
                    f"the pond's bank: {g.pos()}")
            require(g.grid()["grid"][g.st()["y"]][g.st()["x"]] != "~",
                    f"still on the pond: {g.pos()}")
        route22_cross(g, road_item(g), mark)
        tour(["MANKEY", "SPEAROW"], map_name="Route22", patch=ROUTE22_PATCH,
             laps=200)
        # back across the seam (the city sits two tiles past it): m28's own
        # `viridian_road_back` walks this way and then crosses to Route 22
        # *again* for the gates, so the tour does its own two hops
        walk(g, 46, 7, tries=2400, item=road_item(g))
        walk_to_map(g, "right", "ViridianCity", presses=8, item=road_item(g))
        st = g.st()
        require(st["map"] == "ViridianCity",
                f"Viridian's own street: {g.pos()}")
        at_boundary(g, "m33e_viridian")

    def the_forest():
        """Route 2's south grass, Viridian Forest's own five, and Pewter.

        `cross_forest` (m06's crossing) walks the whole hop but fights what it
        meets; this leg wants the forest's table *caught*, so the same four
        warps are walked here with a `hunt` on each half."""
        st = g.st()
        require(st["map"] == "ViridianCity", f"Viridian's street: {g.pos()}")
        to_route2_south(g)
        tour(["CATERPIE", "WEEDLE"], map_name="Route2", laps=220)
        enter_warp(g, (5, 51), "up",
                   expect_map="Route2_ViridianForest_SouthEntrance",
                   item=road_item(g))
        enter_warp(g, (7, 1), "up", expect_map="ViridianForest",
                   item=road_item(g))
        tour(["METAPOD", "KAKUNA", "PIKACHU"], map_name="ViridianForest",
             laps=260)
        # out of the maze by its own north door, then Route 2's north half
        g.nav_to(5, 10, tries=200)
        enter_warp(g, (5, 9), "up",
                   expect_map="Route2_ViridianForest_NorthEntrance",
                   item=road_item(g))
        enter_warp(g, (7, 1), "up", expect_map="Route2", item=road_item(g))
        # Diglett's Cave's own north mouth is on this half (17,11): the two
        # Digletts live in B1F, DROWZEE's grass is out the *south* mouth on
        # Route 11, and the trip is an out-and-back through the same cave.
        if not {"DIGLETT", "DUGTRIO", "DROWZEE"} <= caught:
            # Route 2's north half is split by its own CUT tree at (11,13):
            # the east pocket (the cave's mouth) is reached only through it.
            if g.npc_at(11, 13) is not None:
                cut_tree(g, (11, 13), item=road_item(g))
            leave_map_by_warp(g, "DiglettsCave_NorthEntrance",
                              item=road_item(g))
            leave_map_by_warp(g, "DiglettsCave_B1F", item=road_item(g))
            st = g.st()
            if st["map"] == "DiglettsCave_B1F":
                tour(["DIGLETT", "DUGTRIO"], map_name="DiglettsCave_B1F",
                     laps=300)
                if "DROWZEE" not in caught:
                    leave_map_by_warp(g, "DiglettsCave_SouthEntrance",
                                      item=road_item(g))
                    leave_map_by_warp(g, "Route11", item=road_item(g))
                    if g.st()["map"] == "Route11":
                        tour(["DROWZEE"], map_name="Route11", laps=260)
                        leave_map_by_warp(g, "DiglettsCave_SouthEntrance",
                                          item=road_item(g))
                        leave_map_by_warp(g, "DiglettsCave_B1F",
                                          item=road_item(g))
                leave_map_by_warp(g, "DiglettsCave_NorthEntrance",
                                  item=road_item(g))
                leave_map_by_warp(g, "Route2", item=road_item(g))
        st = g.st()
        require(st["map"] == "Route2", f"back on Route 2: {g.pos()}")
        # The cut tree's own state is the *save's* (`cut_trees`), so a map
        # reload can put the object back: the walk north is guarded, and the
        # tree is felled again if it stands.
        for _ in range(3):
            if g.npc_at(11, 13) is not None:
                cut_tree(g, (11, 13), item=road_item(g))
            try:
                g.nav_to(9, 3, tries=200)
                break
            except AssertionError as e:
                print(f"  [forest] the north walk again ({e})", flush=True)
        walk_to_map(g, "up", "PewterCity", presses=12, item=road_item(g))
        st = g.st()
        require(st["map"] == "PewterCity", f"the forest crossing: {g.pos()}")
        print(f"  [forest] through: {st['map']} "
              f"{[(m['sp'], m['lv'], m['hp']) for m in st['party']]}",
              flush=True)
        at_boundary(g, "m33f_forest")

    def the_route3():
        """Pewter's east road: Route 3's grass and Mt Moon's first room."""
        st = g.st()
        require(st["map"] == "PewterCity", f"the forest crossing: {g.pos()}")
        # The tour's lead burns a move's PP every fight or two and the bag
        # carries no PP item: the Center is the only thing that restocks it
        # (M1083 — the parallel gate's own m33g segment fainted with the lead
        # on Struggle recoil).  Pewter is the last Center before Mt Moon, so
        # the restock policy asks there (M1084: it only walks in when the
        # lead's PP or bar has actually run down).
        center_restock(g, PEWTER_CENTER_DOOR, "PewterCity_PokemonCenter_1F")
        pewter_to_route3(g)
        tour(["JIGGLYPUFF", "NIDORAN_M", "NIDORAN_F"], map_name="Route3",
             laps=300)
        to_mt_moon(g, road_item(g))
        tour(["ZUBAT", "GEODUDE", "PARAS", "CLEFAIRY"],
             map_name="MtMoon_1F", laps=300)
        at_boundary(g, "m33g_route3")

    def the_cerulean():
        """Mt Moon's east crossing, Route 4's grass and Route 24's."""
        mt_moon_east(g, road_item(g), mark)
        st = g.st()
        require(st["map"] == "Route4", f"Mt Moon's east door: {g.pos()}")
        # The one-way ledge at (76,10) is the only way east (m27's own hop),
        # and the grass EKANS lives in sits just past it — so the hop comes
        # first and the hunt after it.
        g.nav_to(ROUTE4_LEDGE[0], ROUTE4_LEDGE[1], tries=600,
                 item=road_item(g))
        st = g.st()
        if (st["x"], st["y"]) == ROUTE4_LEDGE:
            g.face("down")
            g.d.press("down")
            g.step(36)
            g.wait("control_ready", 600, must=False)
        require(g.pos()[2] >= 11,
                f"the ledge hop did not land: {g.pos()}")
        tour(["EKANS"], map_name="Route4", patch=[(78, 12), (86, 16)],
             laps=200)
        route4_to_cerulean(g, road_item(g))
        cerulean_center(g)
        cerulean_to_route24(g)
        tour(["ABRA"], map_name="Route24", laps=200)
        route24_to_cerulean(g)
        # Cerulean Cave's own first floor is off this walk until the pond's
        # west pocket can be reached (`the_cerulean_cave`): the warp is at
        # (1,12) and the pocket around it is walled off from the city by the
        # water at x=4..6, so a leg that has no surf plan for the pond cannot
        # get to it.  Recorded in docs/regression-m1081/notes.md §7.
        at_boundary(g, "m33h_cerulean")

    def the_east_road():
        """Cerulean's south strip, Saffron's own Center, and Route 6."""
        cerulean_to_route5(g, road_item(g), mark)
        route5_to_saffron(g, road_item(g), mark)
        # (M1086's TM28 errand lived here for one round and left: DIG is
        # GROUND, and GASTLY/HAUNTER have **LEVITATE** — the store's six TMs
        # (TM05/15/28/31/43/45) cannot land on the Tower's ghosts at all.  The
        # real fix is the driver's own move pick, `battle_loop`'s
        # `_pick_landing_move`.)
        seeker_saffron_to_route6(g, road_item(g))
        st = g.st()
        require(st["map"] == "Route6", f"Route 6's own mouth: {g.pos()}")
        # Route 5's grass sits behind the route's own one-way ledges (the
        # driver's `nav_to` cannot hop them), so MEOWTH comes off Route 6's
        # open grass instead — the same table row, weight 20 either way.
        tour(["MEOWTH"], map_name="Route6", laps=220)
        seeker_route6_south(g, road_item(g))
        st = g.st()
        require(st["map"] == "VermilionCity",
                f"Saffron's Route 6 road: {g.pos()}")
        at_boundary(g, "m33i_vermilion")

    def the_south_road():
        """Route 9 and 10, Rock Tunnel's own crossing, and Lavender Town."""
        st = g.st()
        require(st["map"] == "VermilionCity", f"Vermilion's street: {g.pos()}")
        # …and the same question at Vermilion's own counter before the
        # longest stretch without a Center (Route 9, 10, the plant detour and
        # Rock Tunnel: M1083/M1084)
        center_restock(g, VERMILION_CENTER_DOOR, "VermilionCity_PokemonCenter_1F")
        road_to_cerulean(g, road_item(g))
        cerulean_to_route9(g, road_item(g))
        route9_cross(g, road_item(g))
        st = g.st()
        if st["map"] == "Route10":
            # The Power Plant is off Route 10's own river: the north pool's
            # bank at (18,4) is the only land that touches the water, the
            # column x=19..21 runs the whole map, and the plant's door tile
            # (7,40) is reached from the west bank at (18,45)/(7,41).  The
            # trip is an out-and-back over the same water (the plant's own
            # exit lands on Route 10's *south* half, which is a different
            # walk), so the surf is played twice.
            walk(g, 18, 4, tries=900, item=road_item(g))
            surf_water(g, item=road_item(g), facing="right")
            for target in ((19, 20), (19, 45), (18, 45), (14, 44), (7, 41)):
                walk(g, *target, tries=1200, item=road_item(g), water=True,
                     elev_aware=True)
            st = g.st()
            if st["map"] == "Route10" and (st["x"], st["y"]) == (7, 41):
                g.face("up")
                g.d.press("up")
                g.step(24)
                g.wait("control_ready", 600, must=False)
            st = g.st()
            if st["map"] == "PowerPlant":
                tour(["VOLTORB", "MAGNEMITE", "MAGNETON", "ELECTABUZZ"],
                     map_name="PowerPlant", laps=300)
                # …and back the same way: the plant's own door out, then the
                # river north to the bank the walk left from
                leave_map_by_warp(g, "Route10", item=road_item(g))
                st = g.st()
                if st["map"] == "Route10":
                    walk(g, 18, 45, tries=900, item=road_item(g), water=True,
                         elev_aware=True)
                    surf_water(g, item=road_item(g), facing="right")
                    for target in ((19, 40), (19, 20), (19, 4), (18, 4)):
                        walk(g, *target, tries=1200, item=road_item(g),
                             water=True, elev_aware=True)
            # Route 10's grass (VOLTORB's own four slots) is behind the plant
            # then: only the missing ones are hunted
            tour(["VOLTORB"], map_name="Route10", patch=[(6, 6), (16, 10)],
                 laps=200)
        # …and only then the cave road south (`route10_north_to_tunnel` walks
        # the player *into* the tunnel, which is why the plant trip has to
        # happen first)
        route10_north_to_tunnel(g, road_item(g))
        st = g.st()
        if st["map"] == "Route10":
            take_door(g, (8, 20), "up", "RockTunnel_1F", item=road_item(g))
        # Rock Tunnel's own floor: MACHOP at ten and ONIX at four (the rest of
        # its table is ZUBAT/GEODUDE/MANKEY, all caught already)
        tour(["MACHOP", "ONIX"], map_name="RockTunnel_1F", laps=420)
        rock_tunnel_cross(g, road_item(g))
        road_to_lavender(g, road_item(g))
        st = g.st()
        require(st["map"] == "LavenderTown", f"Lavender: {g.pos()}")
        # The longest stretch of the tour starts here (Route 12..15, Fuchsia,
        # Route 18/19/20, Seafoam): the lead restocks at the town's own counter
        # before it (M1084 — this is the stretch M1083's whiteouts died on).
        center_restock(g, LAVENDER_CENTER_DOOR, "LavenderTown_PokemonCenter_1F")
        # The Tower stop lives in `the_pallet` (the next part): the leg wakes in
        # Lavender and walks it before the road south, so the m33j boundary
        # keeps the state m22's own chapter left (M1083).
        # Route 8's own grass is one map west of the town (GROWLITHE at ten;
        # the rest of its table is already caught): m16's own out-and-back.
        if "GROWLITHE" not in caught:
            st = g.st()
            if st["map"] == "LavenderTown":
                lavender_to_route8(g, road_item(g))
                if g.st()["map"] == "Route8":
                    tour(["GROWLITHE"], map_name="Route8", laps=260)
                route8_to_lavender(g, road_item(g))
        at_boundary(g, "m33j_tunnel")

    def the_pallet():
        """The road home: the Tower's own three species, Route 12's grass, the
        SAFARI ZONE's table on the ¥500 ticket, and the sea's crossing over the
        Seafoam Islands."""
        st = g.st()
        require(st["map"] == "LavenderTown", f"Lavender: {g.pos()}")
        # The Tower stays out of the tour, and M1086 finally measured *why*
        # (M1085's "a GHOST is immune to all four moves" was wrong — STEEL
        # lands, and the Tower's own fights never used the generic loop):
        #   * the tour's trainer fights go through `tower_field` →
        #     `hideout_field` → `road_battle` → **`best_move`**, which already
        #     picks an answer that lands;
        #   * what is left is dice: a party of one L77 lead and five L5..24
        #     backups loses the chain when the lead goes down mid-floor (three
        #     faints in the M1085 gate run, three more in M1086's second
        #     capture — and zero in the runs where the dice were kind);
        #   * the *generic* loop did have the move-1 habit M1086 measured, and
        #     that is now fixed where it matters (`battle_loop`'s
        #     `_pick_landing_move`: steer to the first slot that can land when
        #     the current one cannot — the walk encounters and the catch
        #     errands' own fights).
        # The stop waits for a tour whose *backups* can survive a floor, not
        # for a better walk: docs/regression-m1086/notes.md §5.
        # Route 12's own grass sits on the strip the inlet fences off from the
        # town (the same split `route12_gate_bypass` exists for), and the
        # hunt's patch cannot be reached from Lavender's side — so the road
        # south is walked the way m22 built it and the stop's species come
        # from the Safari Zone instead.
        lavender_to_route12(g, road_item(g))
        # The gate house puts the player on Route 12's *south* half — the one
        # whose grass is reachable: GLOOM (4) and VENONAT (20) are its own
        # additions.
        route12_gate_bypass(g, road_item(g))
        st = g.st()
        if st["map"] == "Route12":
            tour(["GLOOM", "VENONAT"], map_name="Route12", patch=None,
                 laps=260)
        # The road south is `road_to_fuchsia` in hops, so each of its own maps
        # gets its table looked at (DITTO is Route 14's own ten-weight slot,
        # PIDGEOTTO the four-weight one on 14/15).
        for _ in range(16):
            st = g.st()
            if st["map"] == "FuchsiaCity":
                break
            if st["map"] in ("Route12", "Route13", "Route14", "Route15"):
                tour(["GLOOM", "DITTO", "PIDGEOTTO"], map_name=st["map"],
                     laps=240)
            try:
                # one hop at a time: the road's own `require` wants Fuchsia, so
                # a short call stops wherever the hop lands
                road_to_fuchsia(g, road_item(g), hops=1)
            except AssertionError as e:
                print(f"  [road] a hop at a time ({e})", flush=True)
        st = g.st()
        require(st["map"] == "FuchsiaCity", f"the road south: {g.pos()}")
        st = g.st()
        require(st["map"] == "FuchsiaCity", f"the road south: {g.pos()}")
        fuchsia_center(g, road_item(g))
        # …the SAFARI ZONE: the ¥500 ticket, 30 SAFARI BALLs and the visit's
        # 600 steps (m22's own `safari_enter`), then the CENTER area's table
        # on the menu's own first row (BALL) — the one place in Kanto where
        # the ball is thrown without a battle round.
        safari_enter(g, road_item(g), mark)
        take_door(g, SAFARI_INNER_STAND, "up", "SafariZone_Center",
                  item=road_item(g))
        rows = safari_catch(g, ["EXEGGCUTE", "RHYHORN", "NIDORINA", "NIDORINO",
                                "PARASECT", "VENONAT", "DODUO", "CHANSEY",
                                "SCYTHER", "KANGASKHAN", "TAUROS",
                                "VENOMOTH"],
                            item=road_item(g), mark=mark, laps=90)
        for row in rows:
            caught.add(row["sp"])
            ledger.append(row)
        print(f"  [tour] dex caught {g.st()['dex'][1]} after the safari "
              f"({len(ledger)} this leg)", flush=True)
        # …and a second ticket for the **EAST** area's table (DODUO,
        # KANGASKHAN, NIDORAN_F, PARASECT, SCYTHER are not in the CENTER's):
        # the mouth is (42,15) faced right at (43,16), and the walk there is
        # elevation-aware (the area's halves meet on the cliffs).
        if not {"DODUO", "KANGASKHAN"} <= caught:
          try:
            safari_enter(g, road_item(g), mark)
            take_door(g, SAFARI_INNER_STAND, "up", "SafariZone_Center",
                      item=road_item(g))
            walk(g, 42, 15, tries=900, item=road_item(g), elev_aware=True)
            take_door(g, SAFARI_EAST_STAND, "right", "SafariZone_East",
                      item=road_item(g), elev_aware=True)
            rows = safari_catch(g, ["DODUO", "KANGASKHAN", "NIDORAN_F",
                                    "PARASECT", "SCYTHER", "VENOMOTH"],
                                item=road_item(g), mark=mark, laps=90)
            for row in rows:
                caught.add(row["sp"])
                ledger.append(row)
            # …and the NORTH area is one mouth further on (CHANSEY, TAUROS and
            # VENOMOTH are in neither of the other two areas' tables)
            if g.st()["map"] == "SafariZone_East":
                walk(g, SAFARI_NORTH_STAND[0], SAFARI_NORTH_STAND[1] + 1,
                     tries=900, item=road_item(g), elev_aware=True)
                take_door(g, SAFARI_NORTH_STAND, "up", "SafariZone_North",
                          item=road_item(g), elev_aware=True)
                rows = safari_catch(g, ["CHANSEY", "TAUROS", "VENOMOTH",
                                        "NIDORINA", "NIDORINO"],
                                    item=road_item(g), mark=mark, laps=90)
                for row in rows:
                    caught.add(row["sp"])
                    ledger.append(row)
            print(f"  [tour] dex caught {g.st()['dex'][1]} after the safari's "
                  f"second ticket ({len(ledger)} this leg)", flush=True)
          except (AssertionError, Replan) as e:
            print(f"  [safari] the second ticket ended early ({e})",
                  flush=True)
        # out of the zone the way the house writes it (m23's own four-mouth
        # walk backwards, every hop elevation-aware), then the sea
        safari_leave(g, road_item(g))
        st = g.st()
        require(st["map"] == "FuchsiaCity", f"Fuchsia's street: {g.pos()}")
        # …and the tour restocks here rather than always walking in (M1085):
        # the road ahead of this point is Route 18's grass, Route 19/20's water
        # and Seafoam's own floor — the stretch M1083's whiteouts died on.
        center_restock(g, FUCHSIA_CENTER_DOOR, "FuchsiaCity_PokemonCenter_1F")
        # Route 18 is Fuchsia's own west connection (the city's left edge is
        # open only at rows 18..20): its grass is DODUO (20) and FEAROW (4),
        # and the way back is the east lane's own right edge.
        if not {"DODUO", "FEAROW"} <= caught:
            walk(g, 2, 19, tries=900, item=road_item(g))
            walk_to_map(g, "left", "Route18", presses=20, item=road_item(g))
            if g.st()["map"] == "Route18":
                st = g.st()
                start = (st["x"], st["y"])
                tour(["DODUO", "FEAROW"], map_name="Route18", laps=300)
                st = g.st()
                if st["map"] == "Route18":
                    # the way back is the east lane's own top-right corner
                    # ((58,8)); the right edge off *there* is the seam
                    walk(g, 58, 8, tries=900, item=road_item(g),
                         elev_aware=True)
                    walk_to_map(g, "right", "FuchsiaCity", presses=20,
                                item=road_item(g))
                    if g.st()["map"] != "FuchsiaCity":
                        walk(g, 49, 12, tries=900, item=road_item(g))
                        walk_to_map(g, "up", "Route17", presses=20,
                                    item=road_item(g))
        st = g.st()
        require(st["map"] == "FuchsiaCity", f"Fuchsia's own street: {g.pos()}")
        # the second question of the same errand: the grass trip just spent
        # another chain's worth of PP, and the sea is the last long stretch
        center_restock(g, FUCHSIA_CENTER_DOOR, "FuchsiaCity_PokemonCenter_1F")
        route19_beach(g, road_item(g))
        route19_sea(g, road_item(g), mark)
        route20_to_seafoam(g, road_item(g), mark)
        # The cave's own chain down to B3F (m24's three stair hops): its table
        # is the one with SEEL (20/10), GOLDUCK (10) and DEWGONG (4) in it —
        # 1F's is only ZUBAT/PSYDUCK/GOLBAT.  The way out is
        # `route20_to_cinnabar`'s own (`seafoam_cross` climbs from wherever
        # the hunt left the player).
        for frm, approach, press, dest in (
                ("SeafoamIslands_1F", SEAFOAM_1F_STAIR_APPROACH, "right",
                 "SeafoamIslands_B1F"),
                ("SeafoamIslands_B1F", SEAFOAM_B1F_STAIR_APPROACH, "left",
                 "SeafoamIslands_B2F"),
                ("SeafoamIslands_B2F", SEAFOAM_B2F_STAIR_APPROACH, "right",
                 "SeafoamIslands_B3F")):
            if g.st()["map"] == frm:
                take_door(g, approach, press, dest, item=road_item(g),
                          elev_aware=True)
        st = g.st()
        if st["map"] == "SeafoamIslands_B3F":
            # The landing tile is the channel's own water (the (24,8) hole
            # drops the player *onto* the sea), so the lap plans over the sea
            # the way the crossing's own walks do.
            tour(["SEEL", "GOLDUCK", "DEWGONG", "GOLBAT"],
                 map_name="SeafoamIslands_B3F", laps=320, water=True)
            # …and back to the landing tile the crossing's own chain expects
            walk(g, *SEAFOAM_B3F_LANDING, tries=900, item=road_item(g),
                 water=True, elev_aware=True)
        route20_to_cinnabar(g, road_item(g), mark)
        cinnabar_land(g, road_item(g), mark)
        at_boundary(g, "m33k_sea")

    parts = [
        ("m33a_kit", the_kit),
        ("m33b_shore", the_shore),
        ("m33c_mansion", the_mansion),
        ("m33d_route21", the_road_home),
        ("m33e_viridian", the_west_road),
        ("m33f_forest", the_forest),
        ("m33g_route3", the_route3),
        ("m33h_cerulean", the_cerulean),
        ("m33i_vermilion", the_east_road),
        ("m33j_tunnel", the_south_road),
        ("m33k_sea", the_pallet),
    ]
    for part in leg_parts(resume, parts, "m33"):
        part()
    # The tail is *outside* the parts: a segment that resumes at the last
    # sub-boundary (`--from m33k_sea`) has no parts left to run, and the Oak
    # walk is the whole of what it owes the milestone.
    oak_national_dex(g, ev, caught, ledger, mark)


def saved_var(g, name):
    """One script variable as the *save file* carries it — the debug state's
    snapshot has no `vars`, so a leg that asserts one saves first (the round
    trip m29's League-var check and `_saved_boulder_var` both make)."""
    g.save()
    saved = json.loads(g.save_path.read_text())
    return dict(saved.get("vars", [])).get(name)


def _saved_boulders(g, map_name):
    """The boulder chain the save file carries for `map_name`, as (x, y, nx,
    ny) rows — the persisted half of a push (`finish_boulder_push`'s own
    bookkeeping, the proof m27 read back the same way)."""
    g.save()
    saved = json.loads(g.save_path.read_text())
    return [(m["x"], m["y"], m["nx"], m["ny"])
            for m in saved.get("boulder_moves", []) if m.get("map") == map_name]


def engine_commit():
    """The tree's HEAD, for the report's `engine_commit` and the checkpoint
    manifest. `FRLG_ENGINE_COMMIT` overrides it: the M1024 runs happen in a
    worktree made with `rsync --exclude .git` (the main tree's release binary is
    being rebuilt by another agent), so the isolation a run needs and the commit
    the evidence has to name are two different things — the override is how the
    isolated run still names the source it was built from."""
    override = os.environ.get("FRLG_ENGINE_COMMIT")
    if override:
        return override.strip()
    try:
        return subprocess.check_output(["git", "rev-parse", "HEAD"], text=True,
                                       cwd=ROOT).strip()
    except Exception as e:
        print(f"[git] no HEAD in {ROOT} ({e.__class__.__name__}) — set "
              f"FRLG_ENGINE_COMMIT to name the source commit", flush=True)
        return None


# ── M1024: the checkpoint set (segments' starting saves) ────────────────

# What makes a checkpoint set stale.  The manifest carries this text so the
# answer travels with the files, and `scripts/playthrough_parallel.py` prints
# the set's `engine_commit` against the tree's HEAD on every run (a report, not
# a gate: a moved HEAD says "check whether the legs below the segment still
# land the same state", not "this run is wrong").
RECAPTURE_WHEN = [
    "a milestone leg's own walking / resource ledger changed (playthrough_frlg.py's"
    " m-functions, frlg.py's nav/grind/catch helpers): the state each later segment"
    " starts from is the state that leg leaves behind",
    "engine behavior changed what a milestone's state *is* (money, party, bag, flags,"
    " map/x/y): the checkpoint is a save of that state, so it drifted with it",
    "practical check: re-run the capture below and diff scripts/playthrough-checkpoints/"
    "manifest.json — a sha256 that moved means the set is stale (and the parallel"
    " run was green against a state the tree no longer produces)",
    "the harness protocol changed (debug state keys the legs read, --load/--save"
    " semantics): a set whose archives cannot boot the current binary is dead weight",
]


# ── M1025: the sub-boundaries' two hooks ────────────────────────────────
#
# A leg calls `at_boundary(g, <sub>)` where it crosses one of its own
# `SUB_BOUNDARIES`.  That one call does both things a sub-boundary needs:
#
#   * the capture (`_BOUNDARY_HOOK` set, i.e. a run with `--checkpoints` and no
#     `--from`) saves an archive there, exactly like a milestone's own;
#   * a segment whose `--until` *is* that boundary stops right there
#     (`_STOP_AT` set) — the leg raises `SegmentStop` and `main` closes the run
#     as a pass, with no milestone claimed: the leg it stopped inside is the
#     next segment's `--from`.
#
# Everything else is a no-op, so a plain segment walks the same code path.
class SegmentStop(Exception):
    """`--until <sub>`'s stop: the boundary was crossed, the leg stops there."""


_BOUNDARY_HOOK = None
_STOP_AT = None


def boundary_index(bid):
    """A boundary's position in the whole walk (`boundary_ids()`); legs compare
    their own sub-boundaries through it."""
    ids = boundary_ids()
    require(bid in ids, f"unknown boundary {bid!r}")
    return ids.index(bid)


def leg_parts(resume, parts, leg):
    """The parts of a leg a run still has to play.  `resume` is the
    sub-boundary a segment booted at (`None` = the leg's own start, from its own
    milestone checkpoint); `parts` is the leg's `[(sub_boundary, callable), …]`
    in the order the leg crosses them.  Everything at or before `resume` is
    already in the archive the segment booted from, so only the parts after it
    run — a leg's own tail (the part that ends in `ev`) is the caller's."""
    if resume is None:
        return [fn for _, fn in parts]
    known = [sid for sid, _ in parts]
    require(resume in known,
            f"{leg} cannot resume from {resume!r} — its sub-boundaries are "
            f"{known}")
    at = boundary_index(resume)
    return [fn for sid, fn in parts if boundary_index(sid) > at]


def at_boundary(g, bid):
    """A leg reached one of its own sub-boundaries (M1025): capture it when
    this run is a capture, stop the segment when this is the `--until` edge."""
    if _BOUNDARY_HOOK is not None:
        _BOUNDARY_HOOK(g, bid)
    if _STOP_AT is not None and bid == _STOP_AT:
        raise SegmentStop(bid)


def settle_field(g, frames=900):
    """Let the field come back before a checkpoint's own save.  A milestone's
    last assertion can land while a box, a warp or a scene's walk is still
    running (`ev` is called at the leg's own edge): the save wants the player in
    the overworld, so page/step the tail out first — the same "lean on A until
    the game hands control back" a player does.  Falls back to whatever the
    field reads once the budget is out: `capture_checkpoint` is what decides."""
    spent = 0
    while spent < frames:
        st = g.st()
        if (st["mode"] == "overworld" and not st.get("script")
                and not st.get("locked")):
            return st
        if clear_prompts(g):
            spent += 6
            continue
        g.step(4)
        spent += 4
    return g.st()


# The save's own per-frame counters: they move every frame a leg walks or
# fights, so they are exactly what a "did this checkpoint move?" check must
# *not* look at (M1074).
CKPT_VOLATILE = ("play_frames", "total_steps", "ledges_hopped",
                 "vs_seeker_steps", "game_stats", "escape_warp",
                 "repel_steps", "safari_steps")


def checkpoint_fingerprint(raw: bytes) -> str:
    """What a checkpoint *is*, without its clock: the save's own content —
    `map`/`x`/`y`/`facing`, the party, the bag, the flags, the vars, the story
    markers — hashed with `CKPT_VOLATILE` dropped (M1074).

    The capture's self-check used to compare the archive's *byte count* with
    the edge before it, and that is a size heuristic, not a content one: m20's
    own tail (the walk out of Silph Co.) moved the player from
    `SilphCo_11F (9,10)` to `SaffronCity (33,31)` — a different map **of the
    same name length**, a different tile and a different facing — while the
    JSON stayed at 24167 bytes, and the 2026-10-04 capture died on it.  The
    content is what has to move, so the check reads the content."""
    saved = json.loads(raw)
    for key in CKPT_VOLATILE:
        saved.pop(key, None)
    return hashlib.sha256(json.dumps(saved, sort_keys=True).encode()).hexdigest()


def capture_checkpoint(g, mid, ckpt_dir, state, content_must_move=True):
    """`g.save()` at the milestone's edge, then copy the archive out and check
    it (M1024).  Three ways a checkpoint set can lie, all checked here:

    * the write never happened — the archive is missing, empty, or byte-identical
      to what it was before the save (a `save` command that no-ops would hand the
      next segment yesterday's state while the run stays green);
    * the archive is the *previous* milestone's — its own content (`map`/tile/
      facing, party, bag, flags, vars, story markers) did not move from one
      checkpoint to the next, clock aside (`checkpoint_fingerprint`, M1074: the
      byte-count test this replaces is a *size* heuristic and false-positived on
      m20's walk-out tail — see the module note above it);
    * the save was taken inside a dialogue, a menu or a battle — the resumed
      segment would boot into a screen none of its legs plan for.  `mode` at the
      write is what says so.

    `content_must_move` is the middle check, and it is a *milestone's* check: a
    sub-boundary (M1025) can legitimately land on a state whose content is the
    edge before it plus a battle's own bookkeeping (`m10b_caught` to
    `m10c_grind` is one level when the ODDISH was caught at the cut's own
    level), so a capture passes `content_must_move=False` for the boundaries
    that are not milestones.  Note what the check does *not* say: the
    fingerprint drops the frame clock and the step counters, so "the bytes
    changed" is **not** the test (they always change) — the content is."""
    settle_field(g)
    st = g.st()
    require(st["mode"] == "overworld",
            f"checkpoint {mid}: the field is in mode {st['mode']!r} at "
            f"{st['map']} ({st['x']},{st['y']}) — a save from there would resume "
            f"into that screen; the milestone has to give control back first")
    src = Path(g.save_path)
    before = src.read_bytes() if src.exists() else None
    g.save()
    require(src.exists() and src.stat().st_size > 0,
            f"checkpoint {mid}: {src} did not appear after save")
    after = src.read_bytes()
    fingerprint = checkpoint_fingerprint(after)
    # M1074 (take-16): a save that wrote *the same bytes* is not automatically a
    # no-op the set should refuse — `m29_game_clear` itself calls `g.save()` one
    # line before `ev("m29", st)` (the save file is the only place the League's
    # own `vars` block is readable, `playthrough_frlg.py:16052`), so the capture's
    # own save has nothing left to write and the byte test read "the save did not
    # write" on a walk that had just finished.  What the test is *for* — a stale
    # file handed to the next segment — is what the content test below reads, so
    # when the content check is in force (the milestones) the byte test yields to
    # it; the boundaries keep the byte test (their content is allowed not to
    # move, so there is nothing else to catch a stale file with).
    content_moves = (state.get("fingerprint") is None
                     or fingerprint != state["fingerprint"])
    require(before != after or (content_must_move and content_moves),
            f"checkpoint {mid}: {src} is byte-identical to what it was before "
            f"the save ({len(after)} bytes) — the save did not write")
    if content_must_move and state.get("fingerprint") is not None:
        require(fingerprint != state["fingerprint"],
                f"checkpoint {mid}: the save's own content is unchanged from "
                f"{state.get('id')} ({len(after)} bytes) — only its clock "
                f"moved, so the leg did not progress between milestones")
    dst = ckpt_dir / f"{mid}.json"
    shutil.copyfile(src, dst)
    digest = hashlib.sha256(after).hexdigest()
    state.update({"id": mid, "bytes": len(after), "sha256": digest,
                  "fingerprint": fingerprint})
    return {"id": mid, "file": dst.name, "bytes": len(after), "sha256": digest,
            "map": st["map"], "x": st["x"], "y": st["y"], "mode": st["mode"]}


def write_checkpoint_manifest(ckpt_dir, progress, output, argv, segment):
    """`DIR/manifest.json`: what the set is, what produced it, and when it has
    to be recaptured.  Written after every capture (a run that dies at m09 still
    leaves a manifest for the checkpoints that did land) and once more at the
    end with the run's own verdict."""
    captured = [{"id": c["id"], "file": c["file"], "bytes": c["bytes"],
                 "sha256": c["sha256"], "map": c["map"], "x": c["x"], "y": c["y"],
                 "wall_seconds": c["wall_seconds"],
                 "leg_seconds": c["leg_seconds"]}
                for c in progress.get("checkpoints", [])]
    manifest = {
        "kind": "playthrough-checkpoints",
        "engine_commit": progress.get("engine_commit"),
        "captured_at": datetime.datetime.now().astimezone().isoformat(
            timespec="seconds"),
        "captured_from": str(ROOT),
        "command": " ".join(argv),
        "capture_output": str(output),
        "status": progress.get("status", "running"),
        "segment_run": segment,
        "wall_seconds": progress.get("wall_seconds"),
        "battles": progress.get("battles"),
        "whiteouts": progress.get("whiteouts"),
        "checkpoints": captured,
        "checkpoint_count": len(captured),
        "resume_one": ("python3 scripts/playthrough_frlg.py --checkpoints "
                       "scripts/playthrough-checkpoints --from <MID> --until <MID> "
                       "--output <empty dir>"),
        "resume_parallel": ("python3 scripts/playthrough_parallel.py --checkpoints "
                            "scripts/playthrough-checkpoints --jobs 4 --output <empty dir>"),
        "recapture_when": RECAPTURE_WHEN,
    }
    (ckpt_dir / "manifest.json").write_text(json.dumps(manifest, indent=2))
    return manifest


MILESTONE_FNS = {
    "m01_boot": m01_boot_milestone,
    "m02_starter": m02_starter,
    "m03_to_viridian": m03_to_viridian,
    "m04_parcel": m04_parcel,
    "m05_dex": m05_dex,
    "m06_forest": m06_forest,
    "m07_boulder": m07_boulder,
    "m08_route3": m08_route3,
    "m09_cerulean": m09_cerulean,
    "m11_rival": m11_rival,
    "m10_cascade": m10_cascade,
    "m12_bill_ticket": m12_bill_ticket,
    "m13_captain_hm01": m13_captain_hm01,
    "m14_thunder_badge": m14_thunder_badge,
    "m15_rock_tunnel": m15_rock_tunnel,
    "m16_rainbow_badge": m16_rainbow_badge,
    "m17_saffron_city": m17_saffron_city,
    "m18_silph_scope": m18_silph_scope,
    "m19_poke_flute": m19_poke_flute,
    "m20_silph_co": m20_silph_co,
    "m21_marsh_badge": m21_marsh_badge,
    "m22_surf_hm": m22_surf_hm,
    "m23_soul_badge": m23_soul_badge,
    "m24_secret_key": m24_secret_key,
    "m25_volcano_badge": m25_volcano_badge,
    "m26_earth_badge": m26_earth_badge,
    "m27_strength": m27_strength,
    "m28_indigo": m28_indigo,
    "m29_game_clear": m29_game_clear,
    "m30_sevii_first_trip": m30_sevii_first_trip,
    "m31_lostelle": m31_lostelle,
    "m32_return_to_kanto": m32_return_to_kanto,
    "m33_national_dex": m33_national_dex,
}


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--output", type=Path,
                    help="new evidence directory (default /tmp)")
    ap.add_argument("--checkpoints", type=Path, metavar="DIR",
                    help="checkpoint directory (M1024).  Without --from this is "
                         "the capture destination: each milestone's archive is "
                         "written to DIR/<milestone>.json plus DIR/manifest.json.  "
                         "With --from it is the read-only source: the segment boots "
                         "from DIR/<from>.json and writes nothing back into the "
                         "shared set (--write-set opts out — see below).")
    ap.add_argument("--from", dest="frm", metavar="MID", default=None,
                    help="segment mode: run from the checkpoint named by this "
                         "boundary — a milestone ('that one just finished') or "
                         "one of its sub-boundaries ('its own leg resumes "
                         f"here') — starting from DIR/<from>.json ('{START_MARKER}'"
                         " = from the new game, i.e. the whole table)")
    ap.add_argument("--until", metavar="MID", default=None,
                    help="segment mode: the boundary to stop at — a milestone "
                         "(run it, inclusive; the default is the table's last) "
                         "or one of its sub-boundaries (a leg that then is *not* "
                         "finished: this segment claims no milestone for it)")
    ap.add_argument("--write-set", action="store_true",
                    help="segment mode (M1074): write this segment's captures "
                         "back into --checkpoints instead of the read-only "
                         "default.  This is the completion path for a capture "
                         "whose run died at this very boundary — the archives "
                         "land exactly as the full run would have written them "
                         "(the boundary hook and the milestone captures are the "
                         "same code); the battery's segments must keep the "
                         "default (they run side by side against one set).")
    args = ap.parse_args()
    global _BOUNDARY_HOOK, _STOP_AT
    ids = milestone_ids()
    bounds = boundary_ids()
    if args.frm is not None and args.frm not in [START_MARKER, *bounds]:
        ap.error(f"unknown --from {args.frm!r}; known: {START_MARKER}, "
                 f"{', '.join(bounds)}")
    if args.until is not None and args.until not in bounds:
        ap.error(f"unknown --until {args.until!r}; known: {', '.join(bounds)}")
    segment = segment_ids(args.frm, args.until)
    # A segment whose --until is a *sub*-boundary claims no milestone: the leg it
    # stops inside is run as a tail, with the stop installed (`at_boundary`
    # raises `SegmentStop` there) and the milestone left to the next segment.
    tail = partial_leg(args.frm, args.until)
    resumes = resume_boundary(args.frm)
    if tail is not None and resumes.get(tail) is not None:
        require(boundary_index(resumes[tail]) < boundary_index(args.until),
                f"--from {args.frm} is at (or past) --until {args.until}: "
                f"nothing to run")
    require(segment or tail,
            f"nothing to run: --from {args.frm} --until {args.until}")

    output = args.output or Path(tempfile.mkdtemp(prefix="frlg-first-clear-"))
    require(not output.exists() or not any(output.iterdir()),
            "use an empty output directory")
    output.mkdir(parents=True, exist_ok=True)

    # A segment boots from its checkpoint: the copy *is* `--save`'s path, so the
    # game's own `load = save_path.exists()` rule picks it up (frlg.py:186) and
    # the run's later saves land in its own output directory, never in the set.
    start_save = None
    if args.frm not in (None, START_MARKER):
        require(args.checkpoints is not None,
                "--from needs --checkpoints DIR (the segment's starting archive)")
        start_save = args.checkpoints / f"{args.frm}.json"
        require(start_save.exists(),
                f"the checkpoint {start_save} is missing — capture it first "
                f"(playthrough_frlg.py --checkpoints {args.checkpoints})")
        shutil.copyfile(start_save, output / "play.json")
        print(f"[ckpt] segment starts from {start_save} "
              f"({start_save.stat().st_size} bytes)", flush=True)
    capture_dir = None
    if args.checkpoints is not None:
        args.checkpoints.mkdir(parents=True, exist_ok=True)
        if args.frm in (None, START_MARKER) or args.write_set:
            capture_dir = args.checkpoints
            if args.frm not in (None, START_MARKER):
                print(f"[ckpt] --write-set: this segment's captures land in "
                      f"{args.checkpoints} (completing the set from "
                      f"{args.frm})", flush=True)
        else:
            print(f"[ckpt] --from is set: {args.checkpoints} is read-only for "
                  f"this segment (nothing is written back into the shared set)",
                  flush=True)

    trace = output / "protocol.jsonl"
    g = Game(save_path=output / "play.json", trace=trace)
    progress = {"milestones": [], "engine_commit": engine_commit()}
    if args.frm is not None or args.until is not None:
        progress["segment"] = {"from": args.frm or START_MARKER,
                               "until": args.until or ids[-1],
                               "milestones": segment,
                               "stops_at": args.until if tail is not None else None,
                               "resumes_at": next(iter(resumes.values()), None),
                               "checkpoint": str(start_save) if start_save else None}
    if capture_dir is not None:
        progress["checkpoints"] = []
    started = time.monotonic()
    # What the previous archive's bytes were, for `capture_checkpoint`'s
    # "did this save actually move" checks (the segment's starting archive for a
    # segment run, the previous archive's for a full one — a sub-boundary is one
    # of those too, M1025).
    ckpt_state = {}
    if start_save is not None:
        ckpt_state = {"id": f"{args.frm} (segment's start)",
                      "bytes": start_save.stat().st_size,
                      "sha256": hashlib.sha256(start_save.read_bytes()).hexdigest()}
    # The clock of the last archive this run wrote: `leg_seconds` is measured
    # from it, so a leg that crosses sub-boundaries is reported in its own parts
    # (the sum over the parts is the leg's own time), while a milestone's own
    # `wall_seconds` still reads the run's clock exactly as it always did.
    last_capture = {"wall": 0.0}

    def record_capture(full):
        # The content check is a milestone's check: a sub-boundary may land one
        # level further along than the edge before it, whose save can be the same
        # content (see `capture_checkpoint`).
        record = capture_checkpoint(g, full, capture_dir, ckpt_state,
                                    content_must_move=full in milestone_ids())
        record["wall_seconds"] = round(time.monotonic() - started, 1)
        record["leg_seconds"] = round(record["wall_seconds"] - last_capture["wall"], 1)
        last_capture["wall"] = record["wall_seconds"]
        progress["checkpoints"].append(record)
        (output / "first-clear-progress.json").write_text(json.dumps(progress, indent=2))
        print(f"[ckpt] {full}: {record['bytes']} bytes, sha256 "
              f"{record['sha256'][:12]} -> {capture_dir / record['file']}",
              flush=True)
        write_checkpoint_manifest(capture_dir, progress, output,
                                  ["python3", "scripts/playthrough_frlg.py"] +
                                  _checkpoint_argv(args), segment)

    def boundary_hook(_g, bid):
        """A leg crossed one of its own sub-boundaries during a capture."""
        if any(c["id"] == bid for c in progress["checkpoints"]):
            # the leg crossed the edge again (m07's ladder grinds once more after
            # a whiteout): the first crossing's archive stands — the second would
            # overwrite a state the plan's own estimate was measured on
            print(f"[ckpt] {bid}: already captured on this walk — kept",
                  flush=True)
            return
        record_capture(bid)

    if capture_dir is not None:
        _BOUNDARY_HOOK = boundary_hook
    _STOP_AT = args.until if tail is not None else None

    def ev(mid, st):
        progress["milestones"].append({
            "id": mid,
            "wall_seconds": round(time.monotonic() - started, 1),
            "snapshot": {k: st[k] for k in ("map", "x", "y", "money", "party",
                                            "flags", "bag", "dex") if k in st},
        })
        (output / "first-clear-progress.json").write_text(json.dumps(progress, indent=2))
        print(f"[ok] {mid} at {st['map']} ({st['x']},{st['y']}) "
              f"t={round(time.monotonic() - started, 1)}s", flush=True)
        if capture_dir is None:
            return
        record_capture(full_milestone_id(mid))

    status, error, failed_at = "pass", None, None
    try:
        for mid in [*segment, *([tail] if tail is not None else [])]:
            failed_at = mid
            MILESTONE_FNS[mid](g, ev, **({"resume": resumes[mid]}
                                         if mid in resumes else {}))
            failed_at = None
    except SegmentStop as stop:
        # `--until <sub>`: the leg stopped at its own edge with the milestone
        # still open — a pass, and no milestone row (the next segment's --from
        # is that same edge, and it finishes the leg).
        st = g.st()
        print(f"[ckpt] segment stops at {stop} (--until {args.until}) — at "
              f"{st['map']} ({st['x']},{st['y']}); the leg is the next "
              f"segment's --from", flush=True)
        progress["stopped_at"] = {"boundary": str(stop), "leg": failed_at,
                                  "map": st["map"], "x": st["x"], "y": st["y"]}
        failed_at = None
    except Exception as e:
        status = "fail"
        # the report has to say *where* it stopped: the milestone, the map and
        # the tile (a bare assertion message loses the scene).
        try:
            st = g.st()
            where = f"{st['map']} ({st['x']},{st['y']})"
            progress["failure_state"] = st
        except Exception:
            where = "?"
        error = f"{failed_at or '?'}: {type(e).__name__}: {e} — at {where}"
        # the report keeps the Python stack too: the message alone does not
        # say *which* walk raised (a whiteout can surface far from its cause)
        progress["traceback"] = traceback.format_exc()
    finally:
        g.close()
    progress["status"] = status
    progress["error"] = error
    progress["wall_seconds"] = round(time.monotonic() - started, 1)
    progress["battles"] = g.battles
    progress["whiteouts"] = g.whiteouts
    # The frame-by-frame protocol trace is the *debugging* evidence — every
    # run writes ~650 MB of it, and a green run's copy is dead weight in /tmp
    # (M787: the m780-m787 backlog was 76 GB). Keep it only when the run failed.
    if status == "pass" and trace.exists():
        trace.unlink()
        print("(the protocol trace was dropped: the run passed)", flush=True)
    if capture_dir is not None:
        write_checkpoint_manifest(capture_dir, progress, output,
                                  ["python3", "scripts/playthrough_frlg.py"] +
                                  _checkpoint_argv(args), segment)
    progress["milestones_reached"] = len(progress["milestones"])
    progress["milestones_total"] = len(segment)
    (output / "first-clear-report.json").write_text(json.dumps(progress, indent=2))
    summary = {"status": status, "error": error,
               "reached": [m["id"] for m in progress["milestones"]],
               "milestones_total": len(segment),
               "battles": g.battles,
               "whiteouts": g.whiteouts,
               "wall_seconds": progress["wall_seconds"]}
    if "segment" in progress:
        summary["segment"] = progress["segment"]
    print(json.dumps(summary))
    return int(status != "pass")


def _checkpoint_argv(args):
    """The capture's own arguments, for the manifest's `command` line."""
    argv = []
    if args.checkpoints is not None:
        argv += ["--checkpoints", str(args.checkpoints)]
    if args.frm not in (None, START_MARKER):
        argv += ["--from", args.frm]
    if args.until is not None:
        argv += ["--until", args.until]
    if args.write_set:
        argv += ["--write-set"]
    argv += ["--output", str(args.output or "(tempdir)")]
    return argv


if __name__ == "__main__":
    raise SystemExit(main())
