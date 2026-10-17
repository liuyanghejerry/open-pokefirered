# Trainer OT creation and entry phase

`firered/tools/compare/verify_trainer_ot_rom.py` executes the full original
BPRE `CreateMon` at 0x0803da54, including original Random at 0x08044ec8,
using controlled Unicorn RAM and the private ROM SHA1
41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc. No ROM instructions are patched.

The 41-row fixture includes 25 OT_ID_RANDOM_NO_SHINY cases and 16 player-OT
controls. Random32 takes the first draw as its low half. Shiny OT candidates
are rejected; the matrix forces one and two rejections. Player-OT controls
consume zero draws. Two complete runs were byte-identical; trace SHA256:
fd30bd054e7f3389f132fb1cb5649011ab29a4ed22a9ad0eb2bb77f8c7c8a853.
The Rust helper test checks all 25 nonshiny vectors against this fixture.

Original battle_main.c CB2_InitBattle creates ordinary trainer parties after
the field transition, using fixed trainer PIDs and random nonshiny OTs.
Game now waits for that transition to release, then assigns OTs in party
order on its shared RNG before battle processing. Trainer Tower retains its
separate initialization. Roamer CreateMonWithIVsPersonality uses fixed IVs,
fixed PID and player OT: reconstruction consumes no Random.

Live doubles defer entry abilities until all send-out intro pages finish.
The seeded standalone constructor retains immediate entry effects for
component fixtures. The following double-entry-order stage implements the speed-sorted weather
and native-id Intimidate/Trace passes (../regression-double-entry-order.md).
Exact original CPU cycle/video phase remains unverified.

Native evidence in assets/recreation-trainer-ot-init/native-qa uses a private
v57 save copy, warps to the actual Lorelei room entrance, follows its entry
walk and interacts normally. The observed final 13 transition callbacks each
consume only VBlank; the first active battle callback consumes one VBlank
plus ten OT draws for five mons. Its intro PNG was inspected. This is a
focused initialization check, not a natural League completion or acceptance
of the complete original battle renderer. The original checkpoint is unchanged.
