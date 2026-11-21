#!/usr/bin/env python3
"""Visual oracle (M358) — pixel-level comparison against the real FireRed
ROM, modeled on open-pokered's visual-oracle MVP.

The ROM is used as a *rendering oracle only*: the mgba-headless driver
(tools/mgba/headless.c + visual.lua) boots the ROM, advances fixed input
scripts and saves PNG frames. No memory is read to observe state and no
save-layout offset is decoded — state alignment is by mGBA savestates,
captured once during a one-time setup drive (the new-game intro), then
replayed deterministically. That setup writes exactly one thing (a bag
fixture for the mail scene, `bag_item` in visual.lua — the ROM-side twin of
the debug server's `give_item`); every scene run itself is input-only.

Scenes (stable, NPC-free):
  bedroom   post-introom bedroom, player one step below spawn (6,7)
  house_1f  players house 1F, player mid-room below the stairs
  pallet_outdoor  outside the players house (6,8), tileset animations docked
  battle_intro  the battle's opening frame: the trainer pictures have slid in,
      the party tray is up and the greeting is (nearly) typed out — the ROM's
      drive stops 120 frames after the tray appeared
  battle_moves  the same battle one step further in: FIGHT opens the move list
      (the ROM's drive is the action-menu one plus a confirming A).
  battle_oaks_lab_rival  the first battle's action menu (rival throws in)
      — the ROM run is driven through Oak's intercept and starter scene;
      the Rust side builds the same state from the documented setup
      injection (warp + give_pokemon + starter_chosen) and real inputs.
  battle_throw  the whole send-out, one frame at a time (M1005; the parked
      M914/M917/M921 probe, registered and widened): the player's own
      send-out from its t=0 — the ball in the trainer's hand as the picture
      walks out — through the throw, the ball's 43-frame flight, the release
      and its white burst's particles, the mon's climb out of the ball and
      its silhouette-to-colours blend, up to the two healthboxes' slide, and
      on through the dark stage, the window swap and the first battle's
      voiceover line. 161 frames, one capture a frame on both sides, every
      one of them byte-identical (docs/regression-m1005). The window is the
      whole timeline because the five beats the scene exists for span its
      first 118 frames and the rest is the same clock's tail; the drive's
      cost is one shot/capture per frame either way.
  battle_transition  the wild encounter's own opening (M1006): Route 1's
      grass, four steps east and the battle that starts there, one shot a
      frame on both sides from the first gray blink through the whole body —
      `Task_Intro`'s 32 frames, the task chain's own hand-over frame, and
      `B_TRANSITION_WHITE_BARS_FADE`'s 51 (the six bars lighting their rows
      as they sweep, the palette-wide white, `WhiteBarsFade_End`'s darkening
      to black). 83 frames, every one byte-identical (docs/regression-m1006);
      the field behind it is in the window too, so its own flower animation
      and the last step's tall-grass rustle are gated with it.
  battle_transition_trainer  the *trainer* side of the same chain (M1007):
      the Oak's-lab rival battle — the first trainer battle the story plays —
      driven through the whole starter chain on both sides, one shot a frame
      from the first gray blink through `B_TRANSITION_ANGLED_WIPES`' seven
      sweeps and its black. 109 frames (32 blinks + the chain's hand-over +
      76); with the two aide bands out of the count it is byte-identical on
      87 of those frames and off by 2 px on the other 22 (a field-tile pair
      under the last sliver — §2.3 of docs/regression-m1007), so the scene
      gates at the verdict level rather than in `SEQUENCE_EXACT_SCENES`. The
      lab's two LOOK_AROUND aides turn on their own RNG on either side (see
      SCENE_EXCLUDE); the third one wanders up and down and happens to line
      up.
  battle_turn  one battle *turn*, one frame at a time (M1009): the Oak's-lab
      rival battle (the first battle the story plays) is driven FIGHT → the
      first move (SCRATCH) on both sides and scanned/shot a frame at a time
      across the whole turn. The scene gates the part that *is* aligned: the
      strike's own animation, from the frame its first pixels land on through
      its last — 20 frames, each one byte-identical (docs/regression-m1009).
      M1014 made the turn's message lines type out (the box's first character
      lands with the line the way the ROM's does), gave each step the script's
      own beat in place of the flat 60-frame hold and delayed the animation to
      after the line, which left this window untouched (both sides carry the
      whole line by then).
  battle_oak_page  the first battle's Oak tutorial page (M1014):
      `gText_InflictingDamageIsKey`'s first 40 frames — the frame the field
      window swaps in with the line's first character, and the nine that follow
      at one beat a character. `PrintOakText_InflictingDamageIsKey` (src/
      battle_controller_oak_old_man.c:719) hangs off the *foe's* own healthbar
      beat (`CompleteOnHealthbarDone`, src/battle_controller_opponent.c:298-311),
      and the port had no such page at all: it now runs the same state machine
      (dark stage → window swap → printer → press → fade back). The two sides
      reach the page at different absolute frames — everything before it is the
      turn's typing, animation and bar, which M1009 measured to be out of
      phase — so the window is anchored on the page's *own* first frame
      (`battle.oak_page.t == 35`, the ROM's f224). All 40 frames are
      byte-identical.
  menu_start  the START menu paged open on the bedroom savestate (both sides
      press START once). The ROM's frame is the blue standard window scrolled
      to BAG with the bag description in the message box; ours is still the
      placeholder list, so this scene is the work order for the field menus.
  bag_open  the BAG page, opened from that same menu (START then A: the
      savestate's cursor already sits on BAG, ours walks down to it).
  mail_read  the MAIL read view (`ReadMail`, src/mail.c:440): the bag's own
      CHECK on the mail its savestate carries — `CB2_CheckMail` passes
      `messageExists` FALSE (src/item_use.c:250), so the stationery is the
      whole screen (its words, sender line and holder icon appear only on the
      party page's READ, docs/regression-m506).
  mail_read_text  the same view with `messageExists` TRUE: a mail that really
      carries a message, written with the ROM's own EASY CHAT screen
      (`DoEasyChatScreen(EASY_CHAT_TYPE_MAIL, …)`, src/easy_chat_2.c:108)
      during the setup drive, read back from the party page's MAIL → READ —
      so the stationery carries the phrase and the "From <name>" line
      (docs/regression-m509).
  field_dialogue  the field message box itself (M593): the 1F savestate is
      walked around the table to face the player's-house TV, one A types the
      page out, and the capture is the printer's `\\l` park — the rounded
      `menu_message` frame, two lines of FONT_NORMAL and the blinking
      waiting cursor. The cursor animates (four 8-frame phases), so the
      scene captures a whole cycle and the comparison docks the phase.
  field_typing  the same TV box *mid-page* (M895): both sides walk the START
      menu to OPTION and take TEXT SPEED to SLOW first, so a glyph lands
      every eight frames and the frame two glyphs in is a state both can be
      stopped on. Every other box scene captures a settled page; this one
      gates the printer's own beat — the first glyph's frame (the box's own
      frame prints nothing: the ROM draws the box one frame before its
      printer runs, src/field_message_box.c:38-46) and the interval after
      it. Where the two sides sit on that beat was the whole question:
      docs/regression-m895.
  field_box  the box's own *arrival* (M896), on the same TV box and at the
      savestate's default text speed: the frame the A is pressed plus the ten
      frames after it, one capture each, compared frame for frame. Nothing is
      on screen until the fourth frame after the press (the box's task draws
      it and the window's copy lands on the next frame) and the first glyph
      reaches the screen on the fifth — the port used to put the box up on
      the press frame itself, four frames early, and this scene is what
      pinned that down: docs/regression-m896.
  field_page  the *page turn* (M897): the same TV box and the same default
      speed, driven through the page's `\\l` (one press starts its scroll) and
      then into the `\\p` at its end — the window's fill on that press has no
      copy of its own (`RENDER_STATE_CLEAR` returns RENDER_UPDATE, and only
      RENDER_PRINT copies, src/text_printer.c:108-127), so the parked page's
      pixels stay up for the four frames after the press and the new page's
      first glyph lands on the fifth, *with* the cleared window. The port used
      to clear on the press frame itself and print the glyph a frame early.
      The window is the twelve frames after the press, one capture each,
      compared frame for frame: docs/regression-m897.
  battle_typing  the *battle* box's printer mid-message (M898): the rival
      battle's greeting ("RIVAL AAAAAAA\\nwould like to battle!") typing out
      on the savestate's default MID speed, captured one frame at a time from
      the frame the box's window lands on (`rom_battle_typing_scene_lines`'s
      grid). The window covers the box's arrival, the whole of the message's
      first line, the line break and the first four glyphs of the second.
      The port's glyphs came every four frames like the ROM's and its first
      line sat on the ROM's grid, but the *line break* cost it nothing while
      the ROM's printer spends `per - 1` frames on `CHAR_NEWLINE` (the
      `RENDER_REPEAT` re-entry of `RenderText`'s counter), so every glyph of
      the second line landed three frames early. The scene is exact (no 0.5 %
      verdict) and keeps the party tray's own ball/bar rows out of the count
      (see SCENE_EXCLUDE): docs/regression-m898.
  field_typing_nl  the field box's *line break* (M899): the same TV box, walk
      and one-A press as `field_box`/`field_page`, at the same default speed,
      but the window sits on the message's first `\\n` — "There's a movie on
      TV.\\nFour boys are walking on railroad\\ltracks." The first line's last
      glyph lands 89 frames after the press and the second line's first glyph
      is the beat that follows: the ROM's `CHAR_NEWLINE` spends `per - 1`
      frames there (the `RENDER_REPEAT` re-entry, docs/regression-m898), the
      pre-M899 port none — so every glyph of the second line landed three
      frames early. Frames 88..104 after the press, one capture each, compared
      frame for frame: the first line's own beat, the break, and the second
      line's first three glyphs. The page's `\\l` (at the second line's end,
      long after this window) is *not* in it — that boundary parks the printer
      on the waiting cursor instead of charging a frame (docs/regression-m899).
  field_scroll  the field box's `\\l` *scroll* (M905): the same TV box, walk
      and first A as the three above, then the press the `field_page` drive
      makes for the text's `\\l` ("…walking on railroad\\ltracks."), with one
      capture per frame from the frame after it. `CHAR_PROMPT_SCROLL` parks
      the printer on the waiting cursor; that press is where
      `RENDER_STATE_SCROLL_START` clears the arrow into the window's *buffer*
      (its copy lands a frame later) and installs `scrollDistance` = 15 px,
      and `RENDER_STATE_SCROLL` then moves the window
      `sWindowVerticalScrollSpeeds[MID]` = 2 px a frame — its last step
      clamped to what is left of the 15 — copying every frame, before the
      printer spends `scrollDistance == 0` and `textSpeed` = 3 frames of its
      own counter putting the pen back on the glyphs. The pre-M905 port
      dropped the arrow on the press frame itself, started the scroll on the
      frame after it and printed the next glyph as soon as the scroll ran out:
      one frame early on the arrow, one on every scroll step and three on the
      first glyph after it — all three were read off the pre-fix port in
      docs/regression-m897 §1.4 and re-measured here (14 of this window's 18
      frames were red before the fix). One capture a frame over a window that
      carries all of it, compared frame for frame: docs/regression-m905.
  field_grass  the walking half of the field (M996): Route 1's tall grass,
      standing on it — a same-direction tap (the step's first frame moves 1 px
      and the tile it enters rustles), a perpendicular tap (M994's eight-frame
      `WALK_IN_PLACE_FAST` beat: the facing flips on its first frame and not a
      pixel is crossed) and then another tap west (the step into grass, whose
      own rustle — M995 — plays its first two pictures inside the window).
      Forty frames, one capture each, compared frame for frame: the two steps'
      walk phases, the beat's `[step x4][still x4]` pose split and the rustle's
      ten-frame picture beats. Both sides drive single-frame taps only, so the
      frame indices line up by construction (the ROM reads the pad in VBlank,
      the port on the frame itself — see `rom_field_grass_scene_lines` and the
      `field_grass` drive in `rust_scenes`); the two engines' flower clocks are
      docked by `SCENE_GRASS_ROM_WAIT`/`SCENE_GRASS_SETTLE` (docs/regression-
      m996).
  field_bump  the wall-bump's own legs (M999): the bedroom, the player at (6,7)
      facing south with the NES's sign tile two north of it, the pad held
      north — the turn beat (`WALK_IN_PLACE_FAST`, leg B), the step into the
      wall's neighbour (leg A) and then two `WALK_IN_PLACE_SLOW` beats, the
      first on leg B and the second on leg A: the leg *carried across* the
      beats is what M998 changed, and it lives here on pixels. Seventy-three
      frames, one capture each, compared frame for frame. The ROM holds the
      pad; the port cannot (the debug server's queue alternates a press frame
      with a released one — `debug_frame_input`), so its presses sit on the
      four hand-off frames that read it (the turn beat, the step and each
      beat's first frame) and both sides skip those frames — the ROM with a
      `wait 1` — exactly as `field_grass` skips its taps (see
      `rom_field_bump_scene_lines` and the `field_bump` drive in
      `rust_scenes`). Every frame comes back byte-identical (docs/regression-
      m999).
  starter_yesno  the game's first YES/NO (M626): the lab savestate is the
      CHARMANDER ball's confirm — Oak's two-page "you're claiming …?" typed
      out inside a standard message box, the ball's `showmonpic` box beside
      it, and the 6x4 YES/NO window (frame-0 user frame, `gText_YesNo` on
      14-px rows, the ▶ on YES) sitting on the question. The port drives the
      same chain with real inputs and stops on the same page.
  field_sign  the same box as a *signpost* plaque (M594): the outdoor
      savestate walked under the player's-house sign, whose finished message
      draws the grey `signpost` art in `stdpal_1` — and no waiting cursor
      (the printer ends with the text; the script holds the box).
  field_furniture  the map's own furniture (M595): the 1F savestate walked to
      the kitchen counter, whose flavor text (`GetInteractedMetatileScript`)
      comes up in the blue dialogue box — furniture is not a sign.
  intro_oak  the new-game Oak speech (M596-M599): the ROM savestate is its last
      paragraph parked on the trailing `\\p` with the waiting cursor up — the
      shared intro backdrop, Oak's portrait on the platform, the standard field
      box and the typed text all in one screen. The port drives a fresh boot to
      the same page (its own `intro.page`) and the cursor's phase is docked.
  intro_gender  the new-game gender question (M612-M614): the ROM savestate is
      the "Now tell me. Are you a boy?" message with its BOY/GIRL window up —
      the player's portrait cleared, the platform's OBJ weight at zero. The
      port drives a fresh boot to the same message and lets the printer finish.
  intro_pikachu  the new-game Pikachu page 1 (M604-M605): the ROM savestate is
      that page fully typed — the pika art behind the transparent window, the
      three animated pieces, the blinking cursor and the top bar. The port
      drives a fresh boot to the same page (`intro.page == 7`) and lets the
      typewriter finish; the sprite frames and the cursor's bob ride the
      32-frame capture window (`ANIMATED_SCENES` docks them).
  intro_typing  the new-game typewriter itself (M900): the Oak speech's *first*
      message — "Hello, there!\\nGlad to meet you!" — caught as it prints. The
      window is the sixty frames from the frame the box lands, one capture a
      frame on both sides: the ROM's `OakSpeechPrintMessage` draws the box,
      creates the printer and copies the window in one frame, so the box and
      the first glyph arrive together (`AddTextPrinter` starts the counter at
      0, and `CB2_NewGameScene` runs `RunTextPrinters` after its tasks), then
      one glyph every four frames at the new game's default MID — through the
      `\\n` (which costs the ROM's counter `per - 1` = 3 frames, the beat M899
      measured on the field box) and the second line's first two glyphs. The
      port's own printer used to start a whole `per` after the box and never
      charged the break, so every frame of the window was a glyph or two off:
      docs/regression-m900.
  intro_handoff  the Pikachu section's *exit* (M901): the press that leaves the
      third Pikachu page — "Press the A Button, and let your adventure begin!"
      — and the whole chain the ROM runs before the Oak speech's first message
      appears (`PIKACHU_INTRO_EXIT` → `Task_PikachuIntro_Clear` →
      `Task_OakSpeech_Init` → `Task_OakSpeech_WelcomeToTheWorld`,
      src/oak_speech.c:1051-1153). 305 frames from the *press frame* on both
      sides: the cursor's removal, the 24 frames the ROM spends counting down,
      the fade to black, an 80-frame hold, the Oak screen's load and its own
      fade in (delay 5, a step every seven frames), the second 80-frame hold
      and the first message's box with its first glyph. The pre-m901 port had
      none of it: one 26-frame `Flip` took the third page straight to the Oak
      screen and its box on its print frame (`Flip::PRINT` = 18), so this
      window was ~283 frames of one engine showing a picture the other had not
      drawn yet.

  intro_guide_handoff  the controls guide's *exit* (M902): the press that
      leaves the third guide page — "If you need help playing the game…" —
      and the chain the ROM runs before the Pikachu intro's page 1 is up
      (`Task_ControlsGuide_HandleInput` → `Task_ControlsGuide_ChangePage` →
      `Task_ControlsGuide_Clear` → `Task_PikachuIntro_LoadPage1`,
      src/oak_speech.c:839-978).  The ROM's A press on the third guide page
      starts *no* blend at all (the guide's own page-turn blend is for pages
      1 and 2); the frame after it begins the whole-screen fade to black
      (`BeginNormalPaletteFade(PALETTES_ALL, 2, 0, 16, 0)`), the screen goes
      black, the guide's windows and its text cursor are cleared, and the
      Pikachu page is loaded *in the dark* — the port had none of it: its
      press printed the Pikachu page's box on the press frame itself and the
      page was simply there.  The window is the frames from the press on both
      sides, one capture a frame (docs/regression-m902).  Both Ⓐ cursors in it
      (the guide's and, after the load, the Pikachu page's) are gated since
      M904 gave the cursor its own clock (`IntroScene::cursor_frames`); the two
      cells this scene used to dock are gone.

  intro_guide_turn  the controls guide's *own* page turn (M903): the A press
      on page 1 — "The various buttons will be explained in the order of their
      importance." — and the 45-frame chain the ROM runs before that page's
      task looks at input again (`Task_ControlsGuide_HandleInput` →
      `Task_ControlsGuide_ChangePage` → `Task_ControlsGuide_LoadPage`,
      src/oak_speech.c:839-890).  The blend is the guide's own
      `BeginNormalPaletteFade(PALETTES_OBJECTS | 0xDFFF, -1, 0, 16,
      GetTextWindowPalette(2)[15])`: a *negative* delay, so `deltaY` is 3 and
      the walk takes six two-frame steps — and its target colour is the text
      window's own backdrop, not black, so the page dims to the guide's blue
      and the top bar (BG palette 13, the one palette `0xDFFF` clears) stays
      lit through the whole turn.  The Ⓐ cursor riding through it is gated too
      (M904): the page's load costs the ROM's main loop nine frames, so the
      cursor sits on one `y2` for eighteen — the cell this scene used to dock.  The port had a 12-frame cross-fade there
      (`GuideFlip`: `SWAP` 6 / `IN_END` 12, three units a frame), which is what
      this scene exists to measure (docs/regression-m903).

  pc_pokemon_storage  the storage system's own box screen (M886-M888), reached
      at the Pokémon-Center terminal: the M884 chain (counter, (11, 2), face
      the machine, six A presses) lands on the box, whose `viridian_box.ss1`
      state carries the lab starter in box slot 0.  The cursor sits *on* that
      mon, so the scene gates the whole display-mon state: the box icon, the
      PKMN DATA panel's other half, the 64x64 front picture, the
      nickname/species/gender-and-level lines, the waveform pair running its
      「on」 anims and the marking combo.  Three clocks never settle — the BG3
      plane drifts half a pixel a frame, the hand bounces 30 frames a pose and
      the waveform steps every 8 — so the scene captures a 480-frame span (the
      lcm of their 32/60/24-frame cycles) and the comparison docks them
      (ANIMATED_SCENES).

  pc_storage_empty  the same box screen with the box still empty (M888) — the
      state `pc_pokemon_storage` itself gated before M888 moved that scene onto
      the boxed mon: the cursor opens on box slot 0, nothing is there, so the
      PKMN DATA panel keeps its 「no display mon」 half.  Only the plane and the
      hand animate, so its capture window is the 96 frames the M886 scene used.

  evolution  the evolution cutscene's closing page (M863): the field BAG's
      RARE CANDY on a party mon one level below its evolution (the ROM drives
      the whole party-menu chain — "grew to LV. 16!", the stat pages — and the
      scene's own spin; the port's bag goes straight into the scene). The
      capture is the page the scene ends on: the PLAIN battle terrain at the
      scene's own BG3 scroll, the new form's front picture and the message box
      printing "Congratulations! Your {nick} evolved into {species}!" with the
      printer's waiting cursor bobbing (so the comparison docks the cursor's
      phase).

Comparison: both frames are quantized to GBA 5-bit color per channel and
compared exactly; an offset search (±8 px) separates camera drift from
real diffs; a bounding box localizes them. Calibration (all must pass for
the report to be valid): ROM self-comparison = 0, Rust self-comparison = 0,
an injected 8x8 patch is detected exactly.

Run:
  python3 scripts/visual_oracle.py --output ../tmp/vo-run [--setup-only] [--scenes bedroom,house_1f]

Exit 0 = experiment ran and calibration passed (NOT a parity verdict —
per-scene diffs live in report.json).
"""
import argparse
import hashlib
import json
import shutil
import subprocess
import time
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

from frlg import MGBA_HEADLESS, ROOT, SCRATCH_ROOT, Game, ensure_mgba, m01_boot, new_run_dir, require

REPO = ROOT.parent
ROM_SRC = REPO / "assets" / "1636 - Pokemon Fire Red (U)(Squirrels).gba"
VISUAL_LUA = ROOT / "tools" / "mgba" / "visual.lua"
# 真机 savestate 的共享缓存（`build_rom_states` 的产物）：`level_up` /
# `dex_registration` / `field_move` 这几个阶段要的 `battle_oaks_lab_rival.ss1`
# 与 `mail_text.ss1` 都出自这一套驱动。各脚本 `--state` 的默认路径若在就用
# 那份，不在就查这里，都没有才跑一次 setup（~30 秒）补上 —— 见 `ensure_rom_state`。
ROM_STATES_CACHE = SCRATCH_ROOT / "vo-states" / "states"
# 缓存指纹（M872）：这一套 savestate 是"哪份驱动 + 哪份 ROM"造出来的，落在
# `<cache>/.fingerprint`；对不上就重造（照 `scripts/.debug-binary-sha` 的做法，
# 免得驱动或 ROM 改过之后大家还在吃旧帧）。
ROM_STATES_STAMP = ROM_STATES_CACHE.parent / ".fingerprint"
# M883's item PC — the *bedroom* terminal (`PalletTown_PlayersHouse_2F`'s own
# bg event at (1,1), `PalletTown_PlayersHouse_2F_EventScript_PC`): the A on it
# runs `AnimatePcTurnOn`'s CRT flicker and the boot line ("PLAYER booted up the
# PC."), then `special BedroomPC` puts up the three-item menu
# (ITEM STORAGE / MAILBOX / TURN OFF over "What would you like to do?"), ITEM
# STORAGE opens the submenu (WITHDRAW ITEM / DEPOSIT ITEM / CANCEL with "Take
# out items from the PC."), and WITHDRAW ITEM lands on the item list itself —
# the screen this scene takes: the orange plaque, the list window with POTION
# x1 and CANCEL, and the blue description band with POTION's own description
# and icon.  Four A presses with a 120-frame gap is what the sweep measured
# (`p4` is the list; `p3` is still the top menu and `p5` already opens the
# cursor row's WITHDRAW/GIVE/CANCEL menu) — each gap is well past a line's
# four-frames-a-character, so no press can be eaten by the typing.
PC_ITEM_SCENE = "pc_item_storage"
PC_ITEM_A_PRESSES = 4
PC_ITEM_A_GAP = 120
# M886's storage system — the *Pokémon-Center* terminal (the M884 probe's own
# chain off the `viridian.ss1` state): walk to the counter, step up to (11, 2)
# facing it and press A seven times; the seventh lands on the storage screen
# (the box with the hand on slot 0, no option menu up yet).  The screen is the
# one with two moving pieces:
#
#   * `CB2_PokeStorage` runs `ScrollBackground()` every frame — BG3's pattern
#     drifts half a pixel a frame (+x, -y), which a 16-colour BG shows as a
#     whole pixel every *second* frame (the register is `bg_x >> 8`), so the
#     plane's 32x32 patch cycles in 64 frames;
#   * the hand cursor bounces: `sAnim_Cursor_Bouncing` holds tile 0 for 30
#     frames, then tile 16 for 30 (a fresh screen opens on that anim — only a
#     cursor *move* starts the still one);
#   * with a mon under the cursor the two waveform sprites run their 「on」
#     anims, three frames of eight frames each (`sAnim_Waveform_LeftOn` /
#     `RightOn`), so the panel's squiggles step every 8 frames too.
#
# Their combination therefore repeats every 480 frames, so the port captures a
# whole span that covers every pairing (see PC_STORAGE_FRAMES): 96 frames give
# each of the plane's phases three visits, and each phase then shows both
# cursor poses whatever the two clocks' relative offset is (M888 added the
# waveform's 24-frame cycle to that set: with a mon under the cursor the panel
# animates too, and 480 — the lcm of 32, 60 and 24 — is what covers all three
# at once, see PC_STORAGE_FRAMES).
PC_STORAGE_SCENE = "pc_pokemon_storage"
# The ROM's own A-press chain into the storage screen (the M884/M885 probe) —
# six presses here, not seven: the storage screen is up after the sixth, and
# with a mon under the cursor the seventh would open its slot menu
# (WITHDRAW/SUMMARY/…).  The scene's own state (`viridian_box.ss1`) carries
# that mon in box 0 slot 0.
PC_STORAGE_A_PRESSES = 6
PC_STORAGE_A_GAP = 200
# The M886-era state as its own scene (M888): the *empty* box — the cursor on
# an empty slot, so the PKMN DATA panel shows its 「no display mon」 half and
# none of the display-mon pieces are up.  It is the screen `pc_pokemon_storage`
# used to gate before that scene moved onto the boxed mon, and its clocks are
# only the plane and the hand (no waveform anim), so a 96-frame window covers
# it (`PC_STORAGE_EMPTY_FRAMES`).
PC_STORAGE_EMPTY_SCENE = "pc_storage_empty"
PC_STORAGE_EMPTY_A_PRESSES = 7
PC_STORAGE_EMPTY_FRAMES = 96
# The port's capture window: 480 frames — one whole period of the three
# clocks that run on this screen (the plane's 32-frame cycle, the hand's 60,
# and, once a mon is under the cursor, the waveform's 24; their lcm is 480),
# so every combination of the three appears somewhere in the window.  The
# 96-frame window M886 used only had to cover the plane and the hand.
PC_STORAGE_FRAMES = 480
# M889's storage *root* menu — `Task_PCMainMenu` (src/pokemon_storage_system_menu.c),
# the screen `EventScript_PCMainMenu` reaches through "SOMEONE'S PC": the five
# rows WITHDRAW POKéMON / DEPOSIT POKéMON / MOVE POKéMON / MOVE ITEMS / SEE YA!
# in a 17x10-tile window at (8, 8), with the row's own description in the
# field's message box under it, drawn over the running map.  The A chain is
# the one the three storage scenes drive (below, minus the press that enters
# the boxes) — five presses land on the menu, the sixth opens the box screen.
#
# `PC_MENU_PRE_WAIT` parks the ROM's own look-around draw: the Viridian
# Center's LOOK_AROUND boy (4, 7) is on screen in the bottom-left corner, and
# the ROM re-poses him — `MovementType_LookAround_Step4` picks a direction
# with `directions[Random() & 3]` every `gMovementDelaysMedium[Random() & 3]`
# frames (src/event_object_movement.c:3017-3066) — so this many idle frames
# before the first A decide which *draw* the `lockall` in `EventScript_PC`
# freezes into the frame (the M889 measurement of this wait was live: 0-200
# frames there gave a 66 px corner against the port's then-fixed stand-in,
# 380-500 another draw).  The port re-poses its own objects the same way, off
# its own stream, so the two sides' draws have no reason to agree — the boy's
# cell is an exclusion band in the four scenes driven from here (see
# SCENE_EXCLUDE).
PC_MENU_SCENE = "pc_storage_menu"
PC_MENU_DEPOSIT_SCENE = "pc_storage_menu_deposit"
PC_MENU_A_PRESSES = 5
PC_MENU_A_GAP = 200
PC_MENU_PRE_WAIT = 420
# M890's "Which PC should be accessed?" selector — `CreatePCMenu`
# (src/script_menu.c:977-1036), the screen `EventScript_PCMainMenu` puts up
# before either path: the prompt in the field's message box and a window of
# three rows (SOMEONE'S PC / BILL'S PC, the player's own name, LOG OFF) that
# grows to four with `FLAG_SYS_POKEDEX_GET` and five with
# `FLAG_SYS_GAME_CLEAR`.  A is `VAR_RESULT` and B `SCR_MENU_CANCEL`; both
# LOG OFF and the cancel go to `EventScript_TurnOffPC`.
#
# Two presses land on it: the first opens the terminal (the boot line), the
# second closes that box and lets `EventScript_PCMainMenu` bring the selector
# up — the M884 probe's own `p3a`.  The five-press constant above counts the
# same chain one path further (`SOMEONE'S PC` -> the two "Accessed…" lines ->
# the storage root menu), which is what keeps the two scenes' presses in step.
PC_SELECT_SCENE = "pc_selector"
PC_SELECT_A_PRESSES = 2
# M891's boot line — `EventScript_PC`'s own `msgbox Text_BootedUpPC`
# (data/scripts/pc.inc:10, "{PLAYER} booted up the PC."), the page that comes
# up under the turn-on flicker and is dismissed with the next A
# (`Std_MsgboxDefault`: `message` + `waitmessage` + `waitbuttonpress`).  One
# press deep, so its ROM drive is the walk (with the pose wait) and a single A.
PC_BOOT_SCENE = "pc_boot_message"
SCENES = ["bedroom", "house_1f", "pallet_outdoor", "field_sign", "field_furniture", "intro_oak", "intro_pikachu", "intro_gender", "intro_typing", "intro_pause", "intro_handoff", "intro_nidoran", "intro_guide_handoff", "intro_guide_turn", "battle_intro", "battle_typing", "battle_oaks_lab_rival", "battle_moves", "battle_sendout", "battle_throw", "battle_turn", "battle_oak_page", "battle_transition", "battle_transition_trainer", "battle_move_anim", "battle_move_anim_growl", "battle_move_anim_sting",
        "battle_move_anim_pound", "battle_move_anim_watergun", "battle_move_anim_jumpkick", "battle_move_anim_stringshot", "battle_move_anim_earthquake", "battle_move_anim_earthquake_terrain", "battle_move_anim_fissure", "battle_use_potion", "menu_start", "option_menu", "option_menu_fade", "bag_open", "mail_read", "mail_read_text", "field_party", "field_party_menu", "summary_info", "summary_skills", "summary_moves", "summary_moves_info", "summary_moves_twoword", "summary_flip", "double_battle", PC_ITEM_SCENE, PC_STORAGE_SCENE, PC_STORAGE_EMPTY_SCENE, PC_BOOT_SCENE, PC_SELECT_SCENE, PC_MENU_SCENE, PC_MENU_DEPOSIT_SCENE, "field_dialogue", "field_typing", "field_box", "field_page", "field_scroll", "field_typing_nl", "starter_yesno", "map_banner", "pokecenter", "trainer_card", "pokedex_toc", "pokedex_list", "pokedex_mon",
         "pokedex_area", "pokedex_atoz", "pokedex_habitat", "save_prompt", "naming_screen",
         "evolution", "field_grass", "field_bump", "field_npc_rank"]
# M867's Water Gun scene: the message chain it used to be held back by is in
# place (`attackstring` prints "CHARMANDER used\nWATER GUN!" alone, the script
# waits the animation out — `waitanimation` — and `resultmessage` prints the
# effectiveness line afterwards), so the scene is registered.  It captures
# MOVE_ANIM4_FRAME, the frame the ROM's own probe dump and the port's drive
# agree on; the frame's whole box and field compare 0 px.  A sweep of later
# frames (docs/regression-m867) shows the *message box* still matching
# everywhere, with a small residue on the droplets' own pixels (113 px at
# frame 70, 19-28 px around 100) that is the affine wobble's sampling rather
# than this chain — it is not part of the gated frame.
# The move-animation scene's anchor: the running script's own frame (see
# rom_move_anim_scene_lines). Frame 12 of SCRATCH is mid-lunge on the ROM —
# the slash sprite and the attacker's displacement are both up.
MOVE_ANIM_FRAME = 12
MOVE_ANIM_LABEL = "Move_SCRATCH"
# M895's mid-page scene: the field box's printer caught two glyphs in. The
# capture is the same frame index on both sides — the ROM's 14th frame after
# its one-frame A (`hold A 1`, thirteen `wait`s, then the shot, which itself
# runs a frame) and the port's 14th stepped frame after its own A. The box's
# typing beat is what the frame shows: the ROM puts the first glyph on the
# frame *after* the box appears (`Task_DrawFieldMessageBox` draws the box on
# its first frame and only runs the printer on the next,
# src/field_message_box.c:38-46) and one every `sTextSpeedFrameDelays` after
# that — eight at the SLOW the scene's drive selects — while the port used to
# wait a whole `sTextSpeedFrameDelays` after the box before its first glyph,
# seven frames behind at SLOW. The frame index is the one that shows the
# difference: 33 px at the second glyph's cell (docs/regression-m895), 0 px
# once the port's printer starts on its own first run the way `RenderText`
# does (its `delayCounter` starts at 0, src/text_printer.c:78-81 /
# src/text.c:642-656).
SCENE_TYPING_FRAMES = 14
# M896's box-arrival scene: the frame the A is pressed plus ten frames after
# it, one capture each on both sides. The port puts its box up on the press
# frame itself and starts printing the frame after (m895's fix), while the
# ROM's `msgbox` reaches `ShowFieldMessage` two frames after the press and
# `Task_DrawFieldMessageBox` then spends a frame loading the window's gfx and
# one drawing it — its tilemap only lands in VRAM at the end of that frame,
# so the box's first pixels are the **fourth** frame after the press and its
# first glyph the fifth. Ten frames cover the empty field before the box, the
# box's own frame, the first glyph's beat and the second's (four frames on at
# the savestate's MID speed) — docs/regression-m896.
SCENE_BOX_FRAMES = 10
# M897's page-turn scene, on that same TV text: the TV's page one carries a
# `\l` ("…walking on railroad" / "tracks.") and its page *break*, so the drive
# presses A three times — the box, the `\l` scroll and finally the `\p` — and
# captures every frame from the frame after the `\p` press. The press frames
# are fixed (240 and 80 frames apart, on the savestate's MID speed: the page
# types out in 62 glyphs of four frames each) with a measured margin on both
# sides — twenty and eleven frames for the `\l` press (the port's page parks at
# 220, the ROM's at 229), forty-five and thirty-seven for the `\p` one — so
# every press lands on a parked printer in both drives. Twelve frames cover the
# parked page's last frames (the ROM keeps its pixels up for the four frames
# after the press), the frame the cleared window and the new page's first glyph
# land on together, and the two glyph beats after it — docs/regression-m897.
SCENE_PAGE_FRAMES = 12
SCENE_PAGE_TURN_PRE = 240
SCENE_PAGE_TURN_GAP = 80
# M899's *line-break* scene: the same TV box the three above use and the same
# one-A press, but the window sits on the message's first `\n` instead of on
# the box's arrival or its `\l`. The TV text's first line is "There's a movie
# on TV." — 22 glyphs — so at the savestate's MID speed its last glyph ('.')
# is the press frame + 89 (the box lands on +4, the printer's first run on +5,
# then one glyph every four frames). The `\n` after it is where the ROM's
# `CHAR_NEWLINE` spends `per - 1` = 3 frames (the `RENDER_REPEAT` re-entry of
# `RenderText`'s counter, docs/regression-m898), which puts the second line's
# first glyph ('F') on +96 where a printer that does not charge the break
# lands it on +93. The window starts one frame before the '.' (frame 88 after
# the press, one capture a frame) and runs to +104: it carries the first
# line's own beat, the break and the second line's first three glyphs — 'F'
# 96, 'o' 100, 'u' 104 — docs/regression-m899.
SCENE_NL_FIRST = 88
SCENE_NL_FRAMES = 17
# M905's `\l`-scroll scene: the same TV box, walk and first A as the three
# scenes above and the same second press `field_page`'s drive makes for the
# text's `\l` (`SCENE_PAGE_TURN_PRE` frames after the box). The window is the
# frames after that press, one capture a frame, and it carries the whole of
# the ROM's chain (`src/text.c:872-899`): the frame the arrow's own erase
# reaches the screen on (`TextPrinterClearDownArrow` fills the window's
# *buffer* and the copy that lifts it there is the next frame's), the eight
# frames the window itself moves on (`RENDER_STATE_SCROLL` shifts it
# `sWindowVerticalScrollSpeeds[MID]` = 2 px a frame — 2, 4 … 14 and the last
# step clamped to the 15 that are left — with a `CopyWindowToVram` of its
# own every frame), the four the printer then spends getting its pen back on
# the glyphs (`scrollDistance == 0` is a frame of the state machine by
# itself, then `textSpeed` = 3 frames of the counter) and the first glyph
# that follows them, on the press frame + 14.
#
# Both sides are parked on the waiting cursor when the press lands: the port's
# printer stops on the `\l` at frame 225 of the box (its `dscroll.wait` turns
# non-null there; m899's `\n` charge put it three frames later than the 220
# m897 read) and the ROM's last glyph is on frame 224 (the cursor's own first
# frame after it is 229) — measured with `probes/port_scroll.py --mode park`
# and `probes/rom_scroll_scan.py`. The press at `SCENE_SCROLL_PRESS` — the
# same frame `field_page`'s own `\l` press uses — therefore lands fifteen
# frames after both sides are parked.
SCENE_SCROLL_PRESS = SCENE_PAGE_TURN_PRE
SCENE_SCROLL_FRAMES = 18
# M996 的走路场景（`field_grass`）：1 号道路草丛里的 40 帧。这一片把 M994
#（步行转向 beat）与 M995（高草晃动）从"单测 + 一次性实测"变成长期门控 ——
# 旧的 70 个场景里没有一帧画着这两个特性。两侧的驱动都是**单帧 tap**（不长按），
# 于是每一个内容帧都能一一对上（ROM 在 VBlank 读键、端口当帧读，差 1 帧，
# 处理办法见 `rom_field_grass_scene_lines`）：
#
#   * 内容帧 0：DOWN 的 tap —— 同向基线起步（第 1 帧就位移 1px），走进 (12,8)
#     的草格，M995 的晃动用**这一帧**在那一格生成；
#   * 内容帧 17：LEFT 的 tap —— 垂向按键 = M994 的 8 帧原地 beat（第 1 帧翻
#     朝向、一像素不走；tap 只有一帧 pad，所以 beat 完就站着面向 LEFT），
#     beat 占内容帧 17..24；
#   * 内容帧 26：LEFT 再 tap —— 同向起步，走向 (11,8) 的草格，第二个晃动在
#     这一帧生成，窗口尾段带着它的**图 1 与图 2**（每图 10 帧，`sAnim_TallGrass`
#     = `FRAME(1,10)…`）。
#
# 40 帧的窗口同时装下：基线那一步的整个 16 帧走相、完整 8 帧 beat、第一个晃动的
# 图 1..4、第二个晃动的图 1..2（生成帧 + 两张图）。40 帧与 `SEQUENCE_FRAMES`
# 的默认值同宽，但这里显式写出来，并挂上 `SEQUENCE_SCENES` / `SCENE_SEQ_FRAMES` /
# `SEQUENCE_EXACT_SCENES`（40 帧逐帧 0 px 是 M1002 收的，见那张表上面的注释）。
SCENE_GRASS_FRAMES = 40
# 两侧的**花丛动画相位**对齐（`field_grass` 的画面里有 `gTileset_General` 的
# `Flower`：counter 每帧 +1、到 640 回绕，花图每 16 帧换一张、5 张一轮 ——
# src/tileset_anims.c:176-188，端口 `tick_tileset_anims` 同一套）。ROM 的
# counter 是全局的（不随换图清零），端口的是**换图时清零**（`enter_map` 的
# `tileset_anim_counters.clear()`），所以两边的相位必须由"各走多少帧"凑出来。
# 实测：`route1_grass.ss1` 载入时 `sPrimaryTilesetAnimCounter`（IWRAM
# 0x03000FAE，探针 `/tmp/m996/probe/counter_read.lua` 直接读）= 430，每帧 +1；
# ROM 从载入到窗口第一帧（`shot f00`）走 48 + 1 + 1 + 1 = **51** 帧
#（`wait W` + `hold DOWN 1` + `wait 1` + 第一张 shot），所以那边是 481。端口
# 侧同一个量由 settle 决定（`warp` 换图清零，之后每帧 +1；实测 `warp` 那一帧
# 自己也会记一次），取 `SCENE_GRASS_SETTLE = 478` ⇒ 窗口第一帧 = 481，与 ROM
# 相等 —— 实测结果：478 让窗口 40 帧的花丛**逐帧 0 px**，479/480 各有 5 帧
# 差着一张花图（花图每 16 帧一换、5 张一轮，差一帧就整片不一样）。
SCENE_GRASS_ROM_WAIT = 48
SCENE_GRASS_SETTLE = 478
# M1006 的野生遇敌切换场景（`battle_transition`）：同一张 `route1_grass.ss1`，
# 从 (12,7) **向东走进草里**直到遇敌 —— `Random()` 在固定 savestate + 固定输入带
# 下是确定的，四次 16 帧的步子后第 72 帧落在 (16,7)，那次遇敌（`WhiteBarsFade`
# 那条 row：ROM 侧这一张存盘的队伍是**空的**，`GetSumOfPlayerPartyLevel(1)` = 0，
# 于是任何等级都走 row[1]；端口侧给一只**濒死**的 L5 CHARMANDER，它的
# `lead_level` 也是 0 —— 同一支 row，同一条 body）。
#
# 窗口取**整条切换**：`Task_Intro` 的 32 帧灰闪 + 链条的交接帧 + body
# `WhiteBarsFade` 的 51 帧（白条扫过 → 调色板整片变白 → 变黑），83 帧逐帧
# 0 px（判决计数；两条排除带见 `SCENE_EXCLUDE`，是场地自己的两处动画 ——
# 带外的每一帧也是 0 px）。两侧的相位关系是量出来的：两边的"第一帧灰闪"落在同一个内容帧上
# （ROM 侧 `press RIGHT` 之后第 77 帧 = `wait 76` 之后的第一张 shot；端口侧时钟
# 73 = `intro.frame` 1），所以 shot i 对 capture i，一对一。
SCENE_TRANS_FRAMES = 83
# ROM 侧 `press RIGHT` 到窗口第一帧之间的 `wait`：切换的第一帧灰闪在 f76
#（f0..f72 是 8 帧转向 beat + 四次 16 帧的步子，f73..f75 是落步之后那三帧静止，
# 遇敌在 f75 那一帧上锁、f76 起两次灰闪）。
SCENE_TRANS_ROM_WAIT = 76
# 端口侧的 settle：`route1_grass.ss1` 的**花丛相位**要靠它凑（`field_grass` 的
# `SCENE_GRASS_SETTLE = 478` 是给那条窗口的；这一场从 warp 到窗口第一帧走
# `462 + 73` 帧（447/462..464/475/479 都量过，462 让顶端那条活动图块的带最小
# —— 差一帧整片不一样）。端口侧窗口第一帧 = warp 后 `settle + 73` 帧。
SCENE_TRANS_SETTLE = 462
# M1012 的"正常练度"野生切换场景（`battle_transition_slice`）：**同一张地图、
# 同一条走路、同一个遇敌帧**，只有队伍不同 —— `route1_slice.ss1`（setup 里把
# 研究所那只 L5 CHARMANDER 练到 L10、搬进 `gPlayerParty[0]`）对上同一片草丛，
# 于是 `GetWildBattleTransition`（src/battle_setup.c:612-620）的
# `enemyLevel < GetSumOfPlayerPartyLevel(1)` 成立，走
# `sBattleTransitionTable_Wild[NORMAL]` 的 **row[0] = `B_TRANSITION_SLICE`**
# ——正常游玩时最常见的那一支（两支存盘的走路/遇敌帧完全相同：实测都是
# `press RIGHT` 后第 75 帧建任务，只有 `Task_BattleTransition` 的 `data[1]`
# 从 9 变成 **8**，见 docs/regression-m1012 §1）。
#
# 窗口取**整条切换**：`Task_Intro` 的 32 帧灰闪 + 链条的交接帧（`Task_Intro`
# 销毁的那一帧）+ body 的两帧"看不见的初始化"（`Transition_StartMain` 建
# `Task_Slice` 的那一帧、以及 `Slice_Init` + `Slice_Main` #1 同帧跑完、屏上
# 还是 Init 值的那一帧）+ `Slice_Main` 的 37 帧（每一帧的写入要被下一个 VBlank
# 的 `DmaCopy16(buffers[0] → buffers[1])` 搬过去才上屏，所以 Main #n 的效
# 果显示在第 n+1 帧）—— 32 + 1 + 2 + 37 = **72 帧**，末帧是
# `Slice_Main` #37（`tEffectX` 到 240，窗口全空、整片黑）。
#
# 两侧相位：ROM 侧 `press RIGHT` 之后第 76 帧是第一帧灰闪（端口侧
# `intro.frame == 1`），shot i 对 capture i；窗口只在**ROM 的末帧**结束，
# 之后的黑帧与战斗开场不在门控里（那段两边都是黑，量不出东西）。
SCENE_TRANS_SLICE_FRAMES = 72
# **这个场景目前是 parked 的（M1012）**：它**不在 `SCENES` 里**，所以默认的严格
# oracle（77 场景）不跑它；想单跑用
#
#     python3 scripts/visual_oracle.py --scenes bedroom,battle_transition_slice \
#         --output /tmp/m1012/slice
#
# 它保留在 `SEQUENCE_SCENES` / `SCENE_SEQ_FRAMES`（72）与 `SCENE_EXCLUDE` 里，
# 一旦残差收掉就把它加回 `SCENES`（挂 `SEQUENCE_EXACT_SCENES` 得先逐帧 0 px）。
# 现在的残差（`/tmp/m1012/s2/report.json`，同一份代码）：
#
#   * 第 0..31 帧（32 帧灰闪）**0 px**；
#   * 第 32..68 帧（交接 + body 的 36 帧）**21..147 px/帧** —— 全部在判决线
#     （0.5 % = 192 px）以下，内容是第 0 行的重画残余（`slice_row0`，44..147 px）
#     与活动图块/精灵那两条排除带；
#   * 第 69 帧 **1280 px**（bbox `[0,0,8,160]`）—— 这是**唯一**超线的一帧：
#     ROM 自己最后两个 `Slice_Main`（`tEffectX` 232 与 240）各上屏**两帧**
#     （实测：第 68/69 帧的行黑都是 232、第 70/71 帧都是 240，第 69 帧不是
#     240 的全黑），端口现在每个 Main 只上屏一帧，于是第 69 帧差一整段
#     8 px 窗口（1280 px）。这一笔没量出机制（`Slice_Main` 只写缓冲、
#     `Slice_End` 与 Main #37 同帧），所以**先 parked**，不要为它裁窗口/
#     加带/放宽阈值（docs/regression-m1012 §5）。
# M1007 的训练家战开场场景（`battle_transition_trainer`）：同一张
# `battle_oaks_lab_rival.ss1` —— 研究所那场对手战，也就是剧情里的第一场训练家战。
# `GetTrainerBattleTransition`（src/battle_setup.c:624-657）在 NORMAL 行上按
# **两边的等级和**挑 body：对手的 SQUIRTLE 是 L5、玩家的 CHARMANDER 也是 L5，
# `enemyLevel < playerLevel` 为假 ⇒ `sBattleTransitionTable_Trainer[NORMAL]` 的
# **row[1] `B_TRANSITION_ANGLED_WIPES`**（端口侧同一支 row：`trainer_transition
# (Kind::Normal, 5, 5) == AngledWipes`，debug 状态里的 `tintro.id` = 0x15）。
#
# 窗口取**整条切换**：`Task_Intro` 的 32 帧灰闪 + 链条的交接帧 + `Task_AngledWipes`
# 的 76 帧（七条斜扫把每条扫描线的窗口从一侧收掉，最后一次 `FadeScreenBlack`）
# = **109 帧**。两侧的相位是量出来的，不是推的：ROM 侧从 `press A` 之后的第 735 帧
# 起逐帧 shot（`SCENE_TRAINER_TRANS_TAPS` 与那两帧 `wait` 就是把这个相位钉出来的），
# 端口侧从 `tintro.frame == 1` 那一帧起逐帧 capture —— 两边的"第一帧灰闪"是同一张画
# （灰闪的逐帧 diff 0 px，/tmp/m1007/table.txt）。
SCENE_TRAINER_TRANS_FRAMES = 109
# ROM 侧到窗口第一帧之前先走的那几个 box 的 A 拍：`battle_intro` 那条驱动的
# 前 5 个 tap（每个 = `hold A 4` + `wait 84` = 88 帧），第 6 个 tap 的 A 按下之后
# 再走 2 帧就是灰闪的第一帧（`press A` + `wait 2`）。量出来的：`press A` 落在
# drive 的第 733 帧、灰闪第一帧 = 735。
SCENE_TRAINER_TRANS_TAPS = 5
# 端口侧把**整条剧情链**跑到同一步（`battle_intro` 那套注入不够：它给的场地对象
# 状态与存盘差三处 —— 对手的位置、两颗被拿走的球、助手们的朝向/游走，见
# SCENE_EXCLUDE）。这条链就是 `starter_yesno` 那条（下楼、出门、Oak 拦路、进研究
# 所、走到球那一排、拿 CHARMANDER、YES/NO 按 YES、昵称问按 NO），再到 (10,5)
# 之后按**和 ROM 驱动一样的七步**走进触发行 (6,8)：Down 2 / Left 4 / Down 1 ——
# 步数一致是为了走相的腿跨 (M998) 也跟着一致。
SCENE_TRAINER_TRANS_WALK = [("down", 2), ("left", 4), ("down", 1)]

# `field_grass` 的两个后 tap 落在哪两张 shot / capture 上（两侧同一个索引）：
# 一帧的索引 = 它捕捉的内容帧 - 1（第一个 index 是内容帧 16 的 LEFT tap
# = M994 的 beat，第二个是内容帧 25 的 LEFT tap = 走进 (11,8) 的那一步）。
# ROM 侧在 `shot f15` / `shot f23` 上按住 LEFT（这一帧的 VBlank 读到它、下一帧
# 才起 beat / 起步），端口侧在 `capture f15` / `capture f23` 之后 `drive(["left"])`
# —— 端口的按下帧是 ROM 按键读帧的**下一帧**，两边的内容帧因此一一对应。
SCENE_GRASS_LEFT_SHOTS = (15, 23)
# M1004 的"玩家与 NPC 重叠"场景（`field_npc_rank`）：玩家之家 1F 的**女主人**
# （地图上唯一的活动对象事件，`MOVEMENT_TYPE_FACE_LEFT`，(8,4)）与玩家上下相邻
# 的 136 帧。玩家从 (10,5) 走到她正上方 (8,3)、停住、转向她，再绕到她正下方
# (8,5)、停住、转回来 —— 两个"能看见谁压谁"的几何（上/下）都在窗口里，而且
# 每一步的**半路**也都在（框的重叠从 0 长到 16 列）。
#
# 为什么是这一间屋：女主人是这间屋唯一的活动对象事件（没有 wander / look-around
# 的随机朝向要另算）；房间比屏幕还小（相机两端都夹住，没有 `field_bump` 那种
# "画面追状态"的隐患）；这间屋的 tileset 动画也是静止的（探针实测 21 帧逐字节
# 相同，`/tmp/m1004/rom/mom2_shots`），所以两侧没有相位要凑，静置只是让两边
# 的驱动形状一致。
SCENE_NPC_RANK_FRAMES = 136
# 窗口里每一次 tap 落在哪一张 capture / shot 上（两侧同一个索引）：一帧的 pad
# 起一个动作 —— 转向 beat（8 帧）或走一格（16 帧），间隔因此取 9 / 17 帧。
SCENE_NPC_RANK_TAPS = {
    0: "left",    # 走一格进她正上方 (8,3)
    17: "down",   # 转身面向她
    26: "right",
    35: "right",  # 回到 (9,3)
    52: "down",
    61: "down",   # (9,4)
    78: "down",   # (9,5)
    95: "left",
    104: "left",  # 走一格进她正下方 (8,5)
    121: "up",    # 转回来
}
# M999 的撞墙踏步场景（`field_bump`）：卧室里顶着 NES 那个 sign 格连踏两个
# `WALK_IN_PLACE_SLOW` beat（32 帧 `[步 ×16][still ×16]`），把 M998 的"腿跨 beat
# 携带"从单测变成像素门控。ROM 侧用现成的 `bedroom.ss1`（玩家 (6,7) 朝南、精灵
# 停在 Go 动画的 still 索引 1 上 ⇒ **下一次移动是 B 腿**，M998 §1.2d），drive 是
# 一整套按住 UP：内容帧 0..7 转向 beat（B 腿）、8..23 向北走一格（(6,7)→(6,6)，
# A 腿）、24..55 撞墙 beat #1（B 腿）、56.. 撞墙 beat #2（**A 腿** —— 交替就在
# 56 那一帧）。窗口 73 帧 = 内容帧 1..76（beat #2 的步相 16 帧全在窗口里）。
#
# 端口侧**不能按住**：debug server 的输入队列每帧消费一个按键、按下一帧后必跟
# 一帧全松（debug_srv.rs 的 `debug_frame_input`），所以端口的 pad 只能在需要它
# 的那几帧上按下 —— 也就是动作的四个交界：转向 beat 的第一帧（0）、起步那一帧
# （8）、两个 beat 的第一帧（24、56）。中间松着的帧不影响：走一步与 beat 都是
# held movement（`bump_frames` 没有 pad 也照样走，`buttons_off`/`bump_locks` 把
# pad 吞掉），只有交界那一帧要读它来起下一段。于是两侧窗口都是 73 张：端口的
# 按下帧（0、8、24、56）不入 capture（`drive()` 的按下帧之后才是 release 帧），
# ROM 侧在对应处各 `wait 1` 跳过 —— 与 M996 的 tap 约定同一条规矩，只是这里有
# 四个交界（一个在窗口前）。
SCENE_BUMP_FRAMES = 73
# ROM 侧载入后到按键之间的静置。卧室的 tileset（`Building` + `GenericBuilding1`）
# 在原作里**没有任何动画回调**（`InitTilesetAnim_*` 只给 General、CeladonCity、
# SilphCo、MtEmber、VermilionGym、CeladonGym 注册），实测 `bedroom.ss1` 载入时
# 两个计数器（IWRAM `0x03000FAE` 主 / `0x03000FB2` 副）都是 0 且 max 也是 0，
# 之后一直不动 —— 所以这张场景没有动画相位要凑，静置只是让两侧的驱动形状一致
# （端口 warp 之后要 settle）。
SCENE_BUMP_ROM_WAIT = 30
# 端口 `warp` 到 (6,6) 之后的静置（与 ROM 侧那个 `wait` 各自独立：这张场景两侧
# 都没有相位要凑，各自只要让地图加载落定）。实测两个不同的 settle 值给出逐帧
# **完全相同**的 73 张 capture（见 notes §1）。
SCENE_BUMP_SETTLE = 30
# 走一步 (6,6)→(6,7) 之后、窗口开始之前再静置的帧数：端口的**画面**比状态慢
# ——小地图里相机会追着玩家走，走完一格之后还要约十几帧、每帧 1px 才到位（实测
# 见 notes §1.5：把窗口紧接在走步之后就抓，整屏背景会逐帧错位 2..14px）。ROM 侧
# 没有这回事（相机是瞬时的），它在自己的 savestate 上等，不受这个值影响。
SCENE_BUMP_STEP_SETTLE = 40
# 端口的 pad 在哪几帧按下（端口自己的内容帧编号，0 = 转向 beat 的第一帧，
# 也就是 ROM 的 `wait 2` 里那第二帧）。
SCENE_BUMP_PRESSES = (8, 24, 56)
# M900's intro-printer scene: the Oak speech's first message captured from the
# frame its box lands on (see the scene list above). Sixty frames carry the
# whole first line — "Hello, there!", thirteen glyphs at `per` = 4 frames each
# (the new game's default MID) — the `\n`'s own `per - 1` = 3 frames and the
# second line's first two glyphs ("Gl" of "Glad to meet you!"), which is both
# ends the scene has to hold: the printer's first beats and a break. The
# anchor is the box's own arrival on *both* sides (the ROM's savestate is the
# frame before it; since M901 the port's drive walks the exit chain's own grid
# and stops when the page's reveal shows the first glyph), because the two
# engines' ways into that page are not frame-aligned at all — the ROM walks a
# 24-frame exit blend, a fade to black, an 80-frame timer and an 80-frame fade
# in, and the port has to walk the same 289 frames (docs/regression-m901).
SCENE_INTRO_TYPING_FRAMES = 60
# M908's intro `\p` scene: the same first message, captured from the *press*
# that leaves its first paragraph (`"Hello, there!\nGlad to meet you!\p"` —
# the `\p` parks the printer on the waiting cursor). The press lands
# `SCENE_INTRO_PAUSE_PRESS` frames after the box's arrival — well past the
# park (the message's last glyph is on 119 and the cursor is up by ~149, the
# intro's own beat, docs/regression-m900 §1.3) — and the window is the twelve
# frames after it: the parked page for the first frames (nothing copies, so
# those pixels are frozen), the cleared window and the second paragraph's
# first glyph, then its glyphs every four frames. What it gates is the beat
# the port used to *derive* instead of measure: `RENDER_STATE_CLEAR` fills the
# window and returns to `HANDLE_CHAR` without re-arming the counter
# (src/text.c:863-871), so the new paragraph's first glyph lands `per` frames
# after the press (docs/regression-m897 measured the field box's page turn the
# same way).
SCENE_INTRO_PAUSE_PRESS = 152
SCENE_INTRO_PAUSE_FRAMES = 12
# M910's NidoranF scene: the frames from the ball's arrival through the mon
# landing on Oak's platform. Both sides put frame 0 on the same event — the
# frame the ball appears on: the ROM's savestate (`intro_nidoran.ss1`) is the
# drive's frame before `Task_OakSpeech_ReleaseNidoranFFromPokeBall` runs, so a
# plain load + one `shot` a frame is the grid, and the port's drive steps until
# its own chain's frame 0 and captures a frame at a time from there.
#
# What the window has to hold (measured one frame at a time off the ROM, see
# `rom_intro_nidoran_scene_lines` and docs/regression-m910 §1):
#
#   * frame 0 — the ball at (100, 66), `sDelay = 32` (nothing else moves);
#   * frames 0..32 — the closed ball, the "This world…" line already printed;
#   * frame 33 — the ball's opening frame, the burst's first particle, and the
#     mon at 40/256 of its size on the ball's spot, all at once: the ROM's
#     `sDelay` hits zero in the same frame `tTimer` reads 32, which is also
#     where it prints "…is inhabited far and wide by…" and plays the cry;
#   * frames 33..43 — the ball's two five-frame frames and the frame it goes
#     invisible on, the mon's 32-frame flight and 12-frame grow;
#   * frames 34..71 — the white flash (`LaunchBallFadeMonTask`): the BG bank
#     steps 2 every two frames from 34, the OBJ bank one behind, white from 48,
#     and the way back from 55 to 70 — the mon's own palette follows the OBJ
#     half throughout (measured: its colours read the OBJ coefficient on 675
#     and 676 alike);
#   * frame 66 — `sTrigIdx` reaches 128: the mon snaps to (96, 96) and the ball
#     sprite is destroyed.
SCENE_INTRO_NIDORAN_FRAMES = 120
# M922: 72 → 120. The chain's own beats end at 71, but the **sprite stays on
# the field** until the "I study POKéMON" page recalls it — and `mon_tint`'s
# coefficient runs past its own 16 there (a `cargo run` panic:
# `attempt to subtract with overflow`, game.rs's `mon_tint`). A window that
# stops exactly on 71 cannot see that; the extra 48 frames are the static
# wait after the flash, where the mon must come back to its normal palette.
# M1005 的送出场逐帧窗口（`battle_throw`）：整条送出时间线，**161 帧**（送出自己的
# t=0..160），一座逐帧比对 —— 球在训练家手里（t=0..33 立绘走出去）→ 抛出（球 t=34
# 离手）→ 落地/释放（t=77..80 球停在落点、开口、白爆发的粒子从 81 起）→ 显形
#（t=94..117 白闪平台 + 由粉剪影混到本色）→ 血条框落位（t=95..117 两只框滑进并停住），
# 后面还带着暗场（t=123..147）、换窗与旁白（t=154..160）。
#
# 窗口为什么是整条：这五拍本身就跨 f0..f117，再往后到 f160 是同一段时间线的尾巴
#（M925 的暗场、M927 的换窗与旁白），两者都没有逐帧门控 —— 而驱动的代价对这一场
# 是常数（ROM 侧一次 prologue 约 1.5k 帧 + 每帧一张 shot，端口侧一套完整对战 +
# 每帧一张 capture），加长只多几十张 PNG。所以不裁。
#
# 两侧的驱动都是现成的（M914/M917/M921 那套 parked 的）：
#   * ROM 侧 `rom_battle_throw_scene_lines`：`battle_oaks_lab_rival.ss1` + 十二次
#     A 的 prologue，然后 `wait 143` + 161 张逐帧 shot（t=0 落在绝对 21703 帧，
#     M921 §2 的重量）；
#   * 端口侧 `rust_enter_rival_battle(..., capture_throw=True)`：真输入走到
#     "Go! CHARMANDER!" 之后按自己的 t 钟逐帧 capture。
# 相位关系是量出来的（不是猜的）：两端都是"t=0 = 送出自己的第一帧"。注意端口的
# `sendout_t` 比 ROM 的帧号**大 1**（`/tmp/m1005/probe/sendout_t.py` 在每一张
# capture 上读 `st['battle']['sendout']`：capture i 上读 `i+1`），这条偏移是场景
# 本来就用着的约定（M921 §2），也是 `SEND_OUT_DISPLAY_HOLD`（端口钟 95 = ROM 的
# f94）的来历。
#
# 161 帧逐帧 **0 px**（M1005；见 docs/regression-m1005 的逐帧表）。M917 当年把它
# 只当脚手架（"立绘只有一张、球差 ±2–4 px"），M963–M967 用 parked 探针把它收到
# 271 px，本片把最后两块收掉并登记成正式场景。
SCENE_THROW_FIRST = 0
SCENE_THROW_FRAMES = 161
# ROM 侧 prologue 结束（绝对 21560 帧）到窗口第一帧之间的 `wait` 数：窗口的
# t=0 就是绝对 21703 帧（M921 §2：M914 的 21740 是 t=36 那条两帧领先的旧读数），
# 所以 `wait` = 143 + FIRST。
SCENE_THROW_ROM_WAIT = 143
# M1009 的"一个回合"场景（`battle_turn`）：**出手那一拍的招式动画**（20 帧）。
#
# 这一场量的是剧情里第一场战斗（研究所对手战）的一个完整回合：两侧同输入
#（FIGHT → 第一招 SCRATCH），从选招那一拍逐帧 shot/capture 到回合结束。量出来的
# 结果是**整条回合**在两侧**对不上**（见 docs/regression-m1009 的逐帧表）：
#
#   * 端口的回合消息是**整行上屏**（不打字），ROM 那边每行按 `per_char` 一帧一个字
#     （"CHARMANDER used\nSCRATCH!" = 23 字 × 4 帧 + 换行 3 帧 = 95 帧）；
#   * 端口的每一拍是**固定 60 帧的 hold**（`t > 60`），ROM 那边每一拍的等待是脚本
#     自己的（`pause`/`waitmessage`/动画结束），长短各不相同；
#   * 第一场战斗（`BATTLE_TYPE_FIRST_BATTLE`）里 ROM 还会插 **Oak 的教程页**
#     （`PrintOakText_InflictingDamageIsKey`，src/battle_controller_oak_old_man.c:719
#     由 `battle_controller_opponent.c:307` 在**敌箱血条落位后**挂上），端口没有这
#     一段；
#   * 两侧的随机流**不同相**（§1.4）：这一回合 ROM 的 SCRATCH 打 5 点、端口的打 4 点
#     （同一招、同一对数值），ROM 的 SQUIRTLE 用 TAIL WHIP、端口的用 TACKLE。
#
# 于是**回合长的窗口**（端口 192 帧 / ROM 1139 帧）没法逐帧 1:1。真正逐帧对齐的
# 只有一段：**招式动画的可见画面**（ROM 的 f115..f137 = 端口的 anim 第 5..27 帧，
# 逐帧 0 px，/tmp/m1009/analysis/hashmap.txt + M1023 §10）。这一场就门控这一段 ——
# 两侧的锚都是**动画第一张画了东西的画面**：ROM 侧是选招那一拍之后的第 115 帧
# （`SCENE_TURN_ROM_WAIT`），端口侧是 `battle.anim.label == "Move_SCRATCH" && frame == 5`。
#
# 为什么端口从 anim 第 5 帧起、不从第 1 帧起：端口的动画**第 4 帧画的是 ROM 两帧之后
# 那张姿势**（量出来：port f003 == rom f117，而 port f004 == rom f115/f116），也就是
# 它的第一张可见画面是错的（§5 的遗留）。这是**动画表头**的账，不是这一场窗口的账；
# 窗口把它让过去，逐帧 0 px 才成立（否则那一帧 726 px = 1.9%，判决级也过不去）。
#
# 窗口长度 20 → **23**（M1023 §10）：`Cmd_end` 的第三道闸（`sMonAnimTaskIdArray[]`）
# 接上之后，SCRATCH 的动画从 25 帧长到 **28** 帧（真机 29），多出来的 3 帧在**末尾**
# ——正是 `clearmonbg`（端口第 25 帧 = 真机 f135）那三拍。窗口跟着长到 23 帧
# （端口 5..27 = 真机 f115..f137），把这三拍也逐帧比掉；窗口末尾仍然正好落在端口
# 动画的最后一帧（27 = 5 + 23 - 1）上，所以下面那条"再走一帧就结束"的结构断言
# **不必放宽**（放宽它才是错的：它现在验的是新窗长与新末帧）。
#
# 窗口长度 23 → **24**（M1036）：M1035 的计数闸门补丁（`waitforvisualfinish` /
# `end` 读"上一帧末"的计数）把 SCRATCH 的动画补齐到 **29 帧 = 真机自己的 29**，
# 末尾那一帧（端口第 28 帧 = 真机 f138）就是闸门晚放行的那一帧 —— 与 M1023 那次
# 一样，窗口跟着长一帧、末尾仍落在动画最后一帧（28 = 5 + 24 - 1），结构断言照旧
# **不放宽**。
SCENE_TURN_FRAMES = 24
SCENE_TURN_ROM_WAIT = 115
# 端口侧的锚：`battle.anim.label == "Move_SCRATCH"` 且 `anim.frame == 5`
# （动画第一张画了东西的画面 —— 见上面那条"为什么从第 5 帧起"）。
SCENE_TURN_ANIM_FRAME = 5
SCENE_TURN_LABEL = "Move_SCRATCH"
# M1014 的大木教程页场景（`battle_oak_page`）：第一场战斗里那页
# `gText_InflictingDamageIsKey`（"OAK: Inflicting damage on the foe / is the key
# to any battle."）的**前 40 帧** —— 换窗那一帧 + 前十个字的打字机。
#
# 为什么锚在"换窗那一帧"上：这一页的两侧在同一场、同一回合、同一招下**都在**
# 敌箱血条落位之后才出来（`PrintOakText_InflictingDamageIsKey`，
# src/battle_controller_oak_old_man.c:719，由 `CompleteOnHealthbarDone` 挂在
# **敌箱血条落位**那一拍上，src/battle_controller_opponent.c:298-311），可是它
# 之前那一串拍（打字、招式动画、血条下滑）两侧的长度不同（那正是 M1009 量出来的
# 账）。所以窗口开在这一页**自己的第一张画**上：ROM 侧 = 选招那一拍之后的第 224
# 帧（`SCENE_OAK_ROM_WAIT`，`/tmp/m1014/analysis/rom_oak_typing.txt`：那一帧上
# 场地窗换上来、第一个字 "O" 一起落），端口侧 = 页面的 `t == OAK_PAGE_SWAP`
# （`battle.oak_page.t`，`/tmp/m1014/analysis/port_oak_typing.txt`）。
#
# 窗口内的 40 帧两侧都是"这一页自己的"节奏：打字机每字 4 帧（MID），换行多 3 帧
# （`glyphs_revealed` 的同一把尺），所以能逐帧 0 px。窗口**收在**第一个字之后的
# 第 40 帧：再往后 ROM 会在这一页打完时画出等待按键的红箭头（量到：最后一个字
# f455，箭头 f460 起，9 帧一相），端口这一版还没画它（§5 的遗留），窗口把它让过去。
SCENE_OAK_FRAMES = 40
SCENE_OAK_ROM_WAIT = 224
SCENE_OAK_PAGE = ["OAK: Inflicting damage on the foe", "is the key to any battle."]
# 端口侧的锚：`battle.oak_page.t == 35`（`OAK_PAGE_SWAP`）那一帧 = 换窗 + 第一个字。
SCENE_OAK_PAGE_T = 35
# M901's hand-off scene: the frames from the press that leaves the Pikachu
# section through the Oak speech's first message. Both sides put frame 0 on the
# same event — the *press frame*, the one the game's own input read sees the
# button on: the ROM's savestate (`intro_handoff.ss1`) is the drive's frame
# before that press, so a plain load + one `shot` a frame is the grid, and the
# port's drive captures the state, presses A, and captures once a frame.
#
# What the window has to hold (measured one frame at a time off the ROM, see
# `rom_intro_handoff_scene_lines` and docs/regression-m901):
#
#   * frames 0/1 — the third Pikachu page with its blinking cursor (the press
#     frame itself changes nothing: `PIKACHU_INTRO_HANDLE_INPUT` only sets
#     `gMain.state` to `PIKACHU_INTRO_EXIT`);
#   * frame 2 — the cursor is gone (`PIKACHU_INTRO_EXIT`'s
#     `DestroyTextCursorSprite`, which lands the frame after it runs);
#   * frames 3..25 — the rest of the 24-frame count-down the ROM's
#     `tBlendTarget` spends with nothing else happening (the cursor's frame is
#     its first);
#   * frames 26..59 — the fade to black (`BeginNormalPaletteFade(PALETTES_ALL,
#     2, 0, 16, RGB_BLACK)`, started on 26): the BG bank dims on 30, 34, … 58
#     and the OBJ bank one frame behind it, so the screen is black from 59;
#   * frames 60..145 — the black hold (`tTimer = 80`, from the frame
#     `Task_PikachuIntro_Clear` runs on, 65) and, on 146, the Oak screen's load
#     (`Task_OakSpeech_Init`: the backdrop, the portrait, the platform) with the
#     fade in's own start;
#   * frames 147..202 — that fade in (`BeginNormalPaletteFade(PALETTES_ALL, 5,
#     16, 0, RGB_BLACK)`): one step every seven frames, first dark frame on
#     153, the platform sprites one frame behind the background;
#   * frames 203..288 — the second 80-frame hold and, on 289, the message's own
#     frame (`OakSpeechPrintMessage` draws the box and creates the printer in
#     one frame, so the box and the first glyph land together);
#   * frames 290..304 — the printer's first four glyph beats, the same `per` = 4
#     frames the `intro_typing` scene walks.
SCENE_INTRO_HANDOFF_FRAMES = 305
# The third Pikachu page — the one whose A press leaves the section — and the
# `pika_frames` phase the port's drive has to wait for on it. The ROM's own
# frames show the pieces' 30-frame half-cycle stepping *down* on the window's
# frame 4 — the body's `sPikachuIntro_PikachuBody_Anim` runs 30 ticks on image
# 0, 30 on the 1px-lower image 16 — so `pika_frames` has to sit in the image-16
# half with the switch three frames on: ≡ 116 (mod 180) at the state the drive
# *leaves*, 180 being the two clocks' common period (60 ticks for the body, 36
# for the text cursor's `[1, 2, 1, 0]` bob, docs/regression-m901 §1.5). The
# window's frame 0 is the press frame's *next* frame on both sides (the ROM's
# `wait 1` + first `shot`, the port's `drive(["a"], frames=1)`, which costs the
# press frame plus the release frame `debug_step` flushes), so at capture 0 the
# clock reads 118 — the pieces are in the image-16 half with the switch three
# frames on (capture 3, the frame the ROM's f004 carries, is clock 121) and the
# cursor `y2` reads 0, which is what the ROM's own frame shows. The two engines'
# offsets into that section differ, so the drive waits for the phase instead of
# trusting its own arrival.
INTRO_HANDOFF_PAGE = 5
INTRO_HANDOFF_PIKA_PHASE = 116
INTRO_HANDOFF_PHASE_CYCLE = 180
# M902's guide-hand-off scene: the frames from the press that leaves the
# *controls guide* through the Pikachu intro's first page coming up out of the
# dark. Both sides put frame 0 on the same event — the press frame, the one the
# game's own input read sees the button on (the ROM's savestate is the drive's
# frame before that press, the port's drive presses A itself; docs/regression
# -m901 fixed this grid). What the window has to hold, measured one frame at a
# time off the ROM (`probes/rom_guide_scan.py`):
#
#   * frame 0 — the third guide page; the press changes nothing (`Task
#     ControlsGuide_HandleInput` only sets `tDelta`/`func`, and on the third
#     page not even a blend);
#   * frames 1..33 — `Task_ControlsGuide_ChangePage` begins
#     `BeginNormalPaletteFade(PALETTES_ALL, 2, 0, 16, 0)` on frame 1 and the
#     screen walks to black in eight two-unit steps four frames apart (first
#     dark frame 5, black from 33);
#   * frames 34..87 — black: `Task_ControlsGuide_Clear` clears the guide's
#     windows and its text cursor and starts `tTimer = 32`, and
#     `Task_PikachuIntro_LoadPage1` loads the Pikachu page 1 on 84 — still
#     black (nothing on that screen is visible until the fade in's first step);
#   * frames 88..116 — the page's own fade in (`BeginNormalPaletteFade
#     (PALETTES_ALL, 2, 16, 0, 0)`, the same delay-2 walk the section's entry
#     uses): eight two-unit steps four frames apart, so the page is fully up on
#     116;
#   * frames 117..119 — the page settled; the window stops here (the ROM hands
#     input back 8 frames later, which `intro_pikachu` and `intro_handoff`
#     cover from their own anchors).
SCENE_INTRO_GUIDE_HANDOFF_FRAMES = 120
# The port's own page indices the drive above moves between: the third guide
# page (`GUIDE_PAGES - 1` in the port's numbering — the page whose A press
# leaves the section) and the Pikachu intro's first page, which the same chain's
# load frame turns to (`Self::oak_speech_start() - 3`).
GUIDE_PAGE_3_INDEX = 2
INTRO_GUIDE_HANDOFF_PORT_PAGE = 3
# M903's guide-page-turn scene: the controls guide's *own* turn, page 1 → 2
# (the press iteration 1 of the setup drive lands, `INTRO_GUIDE_TURN_ITER`).
# Both sides put frame 0 on the same event — the press frame, the one the
# game's own input read sees the button on (the ROM's savestate is the drive's
# frame before that press, the port's drive presses A itself).  Read off the
# ROM's own frames one at a time (`probes/rom_guide_scan.py`; the readings are
# in docs/regression-m903/notes.md §1):
#
#   * frame 0 — page 1; the press changes nothing (the blend it arms is the
#     fade out, and `BeginNormalPaletteFade` only writes `y` on its own first
#     pass);
#   * frames 2, 4 … 12 — that fade out: six three-unit steps two frames apart
#     (`delay` is negative, so `deltaY` = 3), the screen dimming to the text
#     window's backdrop — `PALETTES_OBJECTS | 0xDFFF` covers every BG palette
#     *except* 13, so the top bar (palette 13) never dims;
#   * frames 3, 5 … 13 — the OBJ half of the same walk, one frame behind it:
#     the guide's Ⓐ cursor goes with it;
#   * frames 14..29 — nothing moves; `Task_ControlsGuide_ChangePage` runs
#     invisibly in there and the new page's top bar lands on 20;
#   * frames 30, 32 … 40 — the fade back in (`BeginNormalPaletteFade(…, -1,
#     16, 0, …)`, the same three-unit walk the section's entry uses), with the
#     OBJ half on 31, 33 … 41;
#   * frames 41..45 — the walk's finishing tail; the page task looks at input
#     again on 45 (the drive's iteration 2 press, one frame earlier, is
#     swallowed — docs/regression-m902 §1.1's table).
#
# The window stops at frame 46: far enough to hold the whole chain and the
# frame input comes back on. The Ⓐ cursor's own steps are at 1, 10, then 28
# (the 9-frame main-loop stop the page's load costs it, M904) — the cell is
# gated now that `text_cursor_y2` is driven by the cursor's own clock.
SCENE_INTRO_GUIDE_TURN_FRAMES = 46
# The port's page-1 index — the page the drive above presses A on.
GUIDE_PAGE_1_INDEX = 0
INTRO_GUIDE_TURN_PORT_PAGE = 1
# The Ⓐ cursor's own phase at the frame the port's drive has to press on. The
# ROM's clock at its press frame sits at `y2` 0 with its next step one frame on
# (the arrow's top row is 148 on the press frame and 149 from the press + 1;
# the next steps are + 10, then the 9-frame stop, then + 28, + 37 …). The port
# draws `text_cursor_y2` off `IntroScene::cursor_frames`, whose value on the
# press frame has to be the same one — `guide_frames` 17 (the drive reads the
# state one frame before it presses, docs/regression-m904 §3).
INTRO_GUIDE_TURN_CURSOR_PHASE = 16
INTRO_GUIDE_TURN_CURSOR_CYCLE = 36
# The same anchor for the *exit* scene (M904): its drive presses as soon as the
# third guide page is up, so the Ⓐ cursor's own clock is wherever the two page
# turns before it left it — and the ROM's own press happens at a fixed point of
# that clock (its `y2` is 2 on frames 0…4, 1 on 5…13, …). The drive therefore
# waits for the same phase the turn's does, read off the cursor's own counter
# (`intro.cursor_frames`, M904's debug field): 29 (mod 36) at the state read,
# which is 67 on the capture the ROM's `shot 0` carries — the 2 slot.
INTRO_GUIDE_HANDOFF_CURSOR_PHASE = 29
INTRO_GUIDE_HANDOFF_CURSOR_CYCLE = 36
# M898's battle-printer scene: the rival battle's greeting, one capture a frame
# from the frame the message box's window lands on (`rom_battle_typing_scene
# _lines` makes the box's arrival the first shot on the ROM side and its own
# tray frame the first capture on the port's). The window has to reach past the
# message's *line break* — that is the beat that was wrong — so it covers the
# box's arrival, the first line's thirteen glyphs (`per` = 4 frames each), the
# break, and the second line's first four glyphs: 70 frames, ending while the
# second line is still typing (the port's printer parks on the waiting cursor
# 21 glyphs later, its own 8-frame clock, which this window stays clear of).
SCENE_BATTLE_TYPING_FRAMES = 70
# The port's frame for that window's first frame, i.e. its own tray's frame
# (`battle_intro`'s mapping: our frame 120 is the ROM's tray frame, and the
# tray lands on the frame the box's window does) — measured, not derived: the
# two drives' frames compare byte for byte from there on, apart from the
# printer's own beat and the tray's ball rows below.
#
# M1007 把它从 119 重定标到 **120**：那个"少一帧"（训练家侧链条的交接帧，
# `INTRO_HANDOVER_FRAMES`，docs/regression-m1007 §2.1）把端口在切换之后的一切
# 推后了一帧，而这条（还有 `battle_intro` 的）驱动的钟是拿 ROM 那条**绝对
# 帧数**的驱动定的 —— ROM 的 `wait 42` + 逐帧 shot 钉的是切换**之前**起算的
# 帧号，端口这边是"走到战斗出现 + N 帧"，于是 N 要 +1。量的：改前口径下
# 带内 16 帧非零（各 34..43 px，都是打印机那个 4 帧一拍的字模），`ours f_{i+1}`
# 对 `rom f_i` 则 70 帧逐帧 **0 px**（docs/regression-m1007 §4）。
BATTLE_TYPING_PORT_FRAME = 120
# M584's second move: GROWL is the list's second entry — the two-column grid
# takes a RIGHT — and its own animation starts 107 frames after the press
# begins (measured with the same dev probe; SCRATCH's is 115). GROWL is a
# status move: a cry and the ShakeMon pair instead of a slash and a damage
# beat, so the scene covers a different mechanism.
MOVE_ANIM2_SCENE = "battle_move_anim_growl"
MOVE_ANIM2_LABEL = "Move_GROWL"
MOVE_ANIM2_FRAME = 20
MOVE_ANIM2_PRESS_OFFSET = 102
# M857's third move: POISON STING, which the savestate's Lv5 CHARMANDER does
# not know, so both sides have it patched into the party's first move slot
# (ROM: the `set_move` fixture; port: `give_pokemon`'s own `moves`).  Its
# message is five characters longer than SCRATCH's, and the animation's first
# script frame sits 137 frames after the move-select press begins (measured on
# the ROM with tools/mgba/stinger_probe.lua: `gAnimScriptActive` first reads 1
# on the press+137th frame, and the needle — ANIM_TAG_NEEDLE in `gSprites`,
# whose `data[0]` counts 19..0 — spawns nine frames into the script, the three
# `loadspritegfx` costing three frames each).
#
# The scene shoots the needle mid-flight (the port's own frame 19, i.e. the
# state the ROM's `wait 152` frame ends on: the port's tick N is the ROM's
# animation frame N, and the ROM's own screenshot trails its frame counter by
# one — SCRATCH's scene pairs `110 + N` with the same tick N off its 115-frame
# offset).  There the needle is the only thing on screen the port did not
# already draw for SCRATCH.
MOVE_ANIM3_SCENE = "battle_move_anim_sting"
MOVE_ANIM3_LABEL = "Move_POISON_STING"
MOVE_ANIM3_FRAME = 19
MOVE_ANIM3_PRESS_OFFSET = 133
MOVE_ANIM3_MOVES = ["POISON_STING", "GROWL"]
# M1017's POUND: the *shake* family's own scene — `AnimTask_ShakeMon`, the
# half wave (0/+amp, src/battle_anim_mon_movement.c:94-137), which the port
# used to draw as an `on/off` amplitude with the wrong phase (docs/regression
# -m1017 §1/§2).  The frame pinned here is the animation's own frame 7, the
# second stretch of the third write: the ROM carries `x2 = +3` there (its
# `gSprites[]` dump, and its own picture at frame 8 — the sweep's alignment),
# and so does the port.  The whole comparable window (port frames 0..13) is
# 0 px in M1017's sweep (`/tmp/m1017/sweep_shake/report.json`); the one frame
# past it is the hit splat's own one-frame phase, which is *not* this scene's
# subject — the port's animation stops a frame before the ROM's there, so this
# scene stays a single-frame pin rather than a `SEQUENCE_EXACT_SCENES` window.
MOVE_ANIM10_SCENE = "battle_move_anim_pound"
MOVE_ANIM10_LABEL = "Move_POUND"
MOVE_ANIM10_FRAME = 7
# Measured with `tools/mgba/visual.lua`'s `waitanim` on the same drive the
# other move scenes use (and the same state): POUND's message is five letters
# shorter than POISON STING's, and its animation starts 103 frames after the
# press begins (POISON STING's 133 and WATER GUN's 119 come out of the same
# measurement — docs/regression-m1017 §2.2).
MOVE_ANIM10_PRESS_OFFSET = 103
MOVE_ANIM10_MOVES = ["POUND", "GROWL"]
# M866's Water Gun: the move's own droplet (`gWaterGunDropletSpriteTemplate`)
# is the first sprite the port draws through a real `affineAnims` table — the
# shared `gAffineAnims_Droplet`, `FRAME(-0x10, +0x10, 0, 6)` /
# `FRAME(+0x10, -0x10, 0, 6)` / `JUMP(0)`, so the droplet wobbles ±0x10 around
# 1:1 across its whole flight (src/battle_anim_water.c:336-345, the table in
# src/battle_anim_poison.c:130-140).  The press offset is measured with
# tools/mgba/stinger_probe.lua (`M857_MOVE=55 M857_PP=25 M857_TAG=10155`): its
# dump's first `anim=1` frame is index 119, and the probe's index is the
# scene's own press offset — the same run for Poison Sting reads 133, which is
# the M857 scene's constant (`docs/regression-m866`).  The captured frame is
# the ROM's own frame 163, i.e. animation frame 44: the water sprite is
# mid-flight there and the box reads "CHARMANDER used\nWATER GUN!" — the two
# things M866 and M867 each brought onto the gate.
MOVE_ANIM4_SCENE = "battle_move_anim_watergun"
MOVE_ANIM4_LABEL = "Move_WATER_GUN"
MOVE_ANIM4_FRAME = 44
MOVE_ANIM4_PRESS_OFFSET = 119
MOVE_ANIM4_MOVES = ["WATER_GUN", "GROWL"]
# M870's Jump Kick: `gJumpKickSpriteTemplate`'s hand/foot (32x32, the tag
# ANIM_TAG_HANDS_AND_FEET) is `AnimJumpKick` -> `AnimSlideHandOrFootToTarget`
# -> `AnimTravelDiagonally` (src/battle_anim_fight.c:416-436,
# src/battle_anim_mons.c:1482-1510): it is parked on the *target* — the
# script's args[5] names it, the createsprite's own byte names the attacker —
# and flies to that battler's own X_2/Y_PIC_OFFSET over args[4] = 10
# callbacks.  The press offset is measured with tools/mgba/stinger_probe.lua
# (`M857_MOVE=26 M857_PP=25 M857_TAG=10143`, ANIM_SPRITES_START + 143): its
# dump's first `anim=1` frame is index 119 — the same press offset WATER GUN
# measures, the two names being the same nine letters — and the sprite itself
# shows up twelve script frames later at x=144 y=68 with x2/y2 walking
# (3, -1) → (31, -15) over the ten callbacks of its flight
# (docs/regression-m870).  MOVE_ANIM5_FRAME is mid-flight there: the port's
# tick 17 is the state the ROM's `wait 136` frame ends on.
MOVE_ANIM5_SCENE = "battle_move_anim_jumpkick"
MOVE_ANIM5_LABEL = "Move_JUMP_KICK"
MOVE_ANIM5_FRAME = 17
MOVE_ANIM5_PRESS_OFFSET = 119
MOVE_ANIM5_MOVES = ["JUMP_KICK", "GROWL"]
# M875's String Shot: the move whose script opens with
# `createsprite gSimplePaletteBlendSpriteTemplate, ANIM_ATTACKER, 5, F_PAL_BG,
# 2, 0, 9, RGB_BLACK` — a *software palette fade* over the battle background
# that holds the field dimmed to 9/16 for the bulk of the animation and only
# blends it back at the very end.  That fade is what the scene gates.
# MOVE_ANIM6_FRAME lands in the strings' own stretch: `AnimStringWrap` blinks
# its sheet every third call (`invisible ^= 1`) and the three strings run four
# calls apart, so the whole screen there is the darkened field, the two mons,
# the two boxes and the message box — no anim sprite is drawn at all.  The
# ROM's own per-frame dump (tools/mgba/stinger_probe.lua with `M857_SHOT`,
# `M857_MOVE=81 M857_PP=40`) is what says so: its field is at y=9 from script
# frame 29 on, its three strings are hidden across frames 138..140, and the
# press offset the same probe measures (`M857_TAG=10179`,
# ANIM_SPRITES_START + 179) is its first `anim=1` frame, index 127.
MOVE_ANIM6_SCENE = "battle_move_anim_stringshot"
MOVE_ANIM6_LABEL = "Move_STRING_SHOT"
MOVE_ANIM6_FRAME = 138
MOVE_ANIM6_PRESS_OFFSET = 127
MOVE_ANIM6_MOVES = ["STRING_SHOT", "GROWL"]
# M881's Earthquake: the move whose animation scrolls the *terrain* itself —
# `AnimTask_HorizontalShake` with `args[0] = MAX_BATTLERS_COUNT + 1` writes
# `gBattle_BG3_X` every second frame for the opening phase (amplitude
# `gAnimMovePower / 10 + 3` = 13 for Earthquake's 100 power, the sign flipping
# per write), so the frame shows the BG3 map's own neighbouring columns.  The
# terrain assets carry 16 px of margin on either side for exactly this (M881);
# before that the port's blit could only clamp and the frame was unreachable.
# The press offset is measured with tools/mgba/stinger_probe.lua
# (`M857_MOVE=89 M857_PP=25`), whose dump's first `anim=1` frame is index 127;
# the ROM shot at `wait PRESS_OFFSET + n` lands on probe index `n + 128` (both
# frames below are also identified in the dump: index 130 = the field at +13
# with both mon sprites at rest, index 131 = the same field with their half up
# at +7, `gSprites[].x2` landing a frame behind the terrain's register write).
MOVE_ANIM7_SCENE = "battle_move_anim_earthquake"
MOVE_ANIM7_LABEL = "Move_EARTHQUAKE"
# The ROM frame to shoot: the animation's own frame 4, i.e. the probe's index
# 131 — the second frame of the first terrain write's stretch, with the
# battlers' half of the shake already showing.  The port's driver stops on the
# same animation frame (`rust_earthquake_anim_frame`, frame 4), which is the
# frame its own screen carries that pair of offsets.
MOVE_ANIM7_FRAME = 3
MOVE_ANIM7_PRESS_OFFSET = 127
MOVE_ANIM7_MOVES = ["EARTHQUAKE", "GROWL"]
# The scroll the captured frame must carry: the shake's first write puts the
# field at +amplitude (`tInitialX + 13`), which is what the port's own
# `terrain_x` reads there — the scene checks it, so a drive that reached the
# frame with the wrong phase fails instead of comparing the wrong thing.
MOVE_ANIM7_TERRAIN_X = 13
# …and the frame *before* the battlers' half lands on it: the ROM's index 130
# (the animation's own frame 3), the field already at +13 with both mon
# sprites still at rest.  The port's frame sequence carries the same lag
# (`MoveAnim::drawn_mon_sprite_offsets`), so this is the screen a port without
# it cannot draw — it would show the battlers a frame early.
MOVE_ANIM8_SCENE = "battle_move_anim_earthquake_terrain"
MOVE_ANIM8_LABEL = "Move_EARTHQUAKE"
MOVE_ANIM8_FRAME = 2
MOVE_ANIM8_PRESS_OFFSET = 127
MOVE_ANIM8_MOVES = ["EARTHQUAKE", "GROWL"]
MOVE_ANIM8_TERRAIN_X = 13
# M882's Fissure: the same two-task shake (`loadspritegfx ANIM_TAG_MUD_SAND`
# then the terrain task at `args[1] = 10` and a *single-battler* task on
# `ANIM_TARGET`, data/battle_anim_scripts.s:2666-2671), so the amplitude is the
# same 13 — but only the foe rides the second write (the player stays put), and
# the `loadspritegfx` costs its VRAM frame before the two tasks exist: the
# animation's own first write is frame 6 after the script goes active, not 3.
# The ROM dump (`tools/mgba/stinger_probe.lua M857_MOVE=90 M857_PP=10`, see
# docs/regression-m882/rom_fissure_probe.tsv) puts the press-relative offset at
# 111 and the compared frame — first write up, foe at +7, player still — at
# index 118.
#
# One catch the fixture carries: Fissure is an OHKO move (`EFFECT_OHKO`,
# accuracy 30), and `Cmd_tryKO`'s own `Random() % 100 < 30` roll decides
# whether the move reaches `attackanimation` at all — a failed roll goes to
# `BattleScript_KOFail` and the animation *never runs* (the probe's first run
# over 240 frames had no `anim=1` at all; the screenshots show "…'s attack
# missed!").  The roll's RNG value at that point moves with the drive, so the
# probe's own drive needed three idle frames after the state load
# (`M882_PRE=3` on the lua copy) before it landed on the KO half.
#
# The oracle's drive does *not*: it needed none — `pre_frames = 0` below.  The
# two drives are not frame-for-frame identical (the probe's hardcoded preamble
# is two frames and the oracle's `load` line costs its own few), so where their
# `Random()` streams stand at the roll differs by a few frames; the sweep
# (`/tmp/m882/pre_sweep.py`: 0,2,6,7,8 ran the animation, 1,3,4,5 did not) is
# what pinned 0.  The frames follow only from the savestate and the drive, so a
# *different* fixture would have to be re-swept — the scene's `shot` compares
# the pre-animation screen and fails loudly if the roll ever flips.
MOVE_ANIM9_SCENE = "battle_move_anim_fissure"
MOVE_ANIM9_LABEL = "Move_FISSURE"
MOVE_ANIM9_FRAME = 6
MOVE_ANIM9_PRESS_OFFSET = 111
MOVE_ANIM9_PRE_FRAMES = 0
MOVE_ANIM9_MOVES = ["FISSURE", "GROWL"]
MOVE_ANIM9_TERRAIN_X = 13
# M868's in-battle item scene: the battle BAG -> SUPER POTION -> USE -> the
# party screen's own "Use on which POKéMON?" -> the mon -> the box's HP crawl
# (`Task_PartyMenuModifyHP`, one point a frame) -> "…'s HP was restored by
# {n} point(s)."  The ROM's fixture is `bag_item 22 5` (a SUPER POTION: the
# lab battle's tutorial prints its own Oak line for a *POTION* —
# `CompleteWhenChoseItem`'s ITEM_POTION branch, battle_controller_oak_old_man.c:
# 389-395) plus `set_hp 0 8`: the tutorial keeps CHARMANDER untouched (its
# `accuracycheck`/`critcalc` guards, battle_script_commands.c:1007-1014), so
# without the poke a healing item would find nothing to heal.  The port's
# twins are `give_item` + `give_pokemon`'s own `hp` field.
# M869 converged the two drives and registered the scene (docs/regression-m869):
# the ROM's page of the party screen's Oak voiceover is nine A taps and the
# tenth is the pick, and the port waits for the party screen itself before it
# presses anything.  The capture is the state the restore line parks in; both
# sides compare 0 px.
MOVE_ITEM_SCENE = "battle_use_potion"
MOVE_ITEM_LABEL = "SUPER_POTION"
# ITEM_SUPER_POTION (include/constants/items.h:26).
MOVE_ITEM_ID = 22
MOVE_ITEM_HP = 8
# The ROM's own framing, measured beat by beat (docs/regression-m869/notes.md
# has the filmstrip): the action menu takes one RIGHT + A, the bag page one A,
# the row's menu one A, USE one A, and the party screen's Oak voiceover —
# `FirstBattleEnterParty_*`, four printed pages, party_menu.c:2600-2620 — one
# A each; the *next* A is the pick itself (`ItemUseCB_Medicine`), and the two
# are the ones this count separates.  After the pick the box's HP crawls a
# point a frame and the restored-HP line types out; the line then waits for a
# press, so the shot just idles on it.
MOVE_ITEM_VOICEOVER_TAPS = 9
MOVE_ITEM_SETTLE = 200
# Scenes whose camera window contains a wandering NPC: the diff inside this
# rectangle (x0, y0, x1, y1) is reported but not gated (the wanderer's frame
# is RNG-driven on both sides; the title screen's ember band set the precedent).
SCENE_EXCLUDE = {"battle_transition": [
    # 两处**场地自己的动画**，不是切换本身 —— M1006 逐帧量出来的两块残差
    #（每帧 0..217 px，全部落在这两条带里；带外 83 帧逐帧 0 px）：
    #
    #   * (155, 0, 213, 5)：屏幕顶端那一排**活动图块**（`gTileset_General`
    #     的动画帧写的那几格）。ROM 的 counter 是全局的（这张存盘载入时 433，
    #     见 `SCENE_GRASS_SETTLE` 那段注释），端口换图清零，相位靠"各走多少
    #     帧"凑 —— `SCENE_TRANS_SETTLE = 462` 把它从 ~47 px/帧收到 ~11 px/帧，
    #     但没有归零（447/462..464/475/479 都量过，最小就是 462）。
    #   * (78, 73, 132, 89)：玩家最后一步踩过的那几格草上的**高草晃动**
    #     （`FLDEFF_TALL_GRASS`）—— 它的生成帧两边都是第 72 帧（落步），但这条
    #     带的 ~93 px/帧**与 settle 无关**（几个 settle 值一样多），是精灵美术/
    #     图序上的一处遗留（§5）。
    #
    # 两条带加起来 1154 px（屏的 3.0 %），切换自己的像素 —— 32 帧灰闪的每一帧、
    # 六条白条扫过的每一行、整片变白、`WhiteBarsFade_End` 的变黑斜坡 —— 全在带外
    # 逐帧 0 px。
    (155, 0, 213, 5),
    (78, 73, 132, 89),
], "battle_transition_slice": [
    # M1012 的场面与 `battle_transition` 是同一张图、同一个落点、同一条走路，
    # 场地自己的那两处动画因此**同款**（都逐帧量过）：
    #
    #   * (155, 0, 213, 5)：屏幕顶端那一排活动图块（`SCENE_TRANS_SETTLE` 凑到
    #     462 后仍留 ~11 px/帧的相位差）；
    #   * (78, 73, 132, 89)：玩家最后一步踩过的那几格草上的**高草晃动**精灵
    #     （`FLDEFF_TALL_GRASS`，M1006 登记的精灵美术/图序遗留）。
    #
    # 带外：32 帧灰闪 + `Slice` 的整条 body **逐帧 0 px**（`Slice_Main` 的
    # 37 帧、每行的 ±`tEffectX`、以及第 0 行的两条账 —— 见
    # docs/regression-m1012 §1.3/§4）。`Slice` 的逐行移位在端口是对**整帧**做
    # 的后处理，而原作只写 `BG1/2/3HOFS`（OBJ 层不动）—— 这一笔落在第二条带
    # 里（玩家/草叶精灵所在的 78..89 行），如实记在 §5。
    (155, 0, 213, 5),
    (78, 73, 132, 89),
], "battle_transition_trainer": [
    # 研究所那场对手战的两个**助手**（M1007）：AIDE1 在 (3,11)、AIDE2 在
    # (11,10)，两条 `MOVEMENT_TYPE_LOOK_AROUND`（map.json）—— 原作每转一次头是
    # `directions[Random() & 3]`、再等 `gMovementDelaysMedium[Random() & 3]`
    # 帧（src/event_object_movement.c:3017-3066），端口用自己那条 `npc_rng`
    # 走同一条链（game.rs 的 `NpcMovement::LookAround`）：**两边各自掷**，
    # 于是同一条扫描线上的朝向常常不同（正面/侧面是整张精灵，逐帧量出来
    # 173 px / 164 px 一整块换掉）。两条带就是这两格从 109 帧里量到的**并集**
    # （x192..207/y100..119 与 x64..79/y115..136，各留 1 px 余量）。
    #
    # 带外的像素是**切换自己**的：32 帧灰闪的每一帧、七条斜扫把的每一条边与
    # 它的收尾（`AngledWipes_DoWipe` 的逐行窗口）、`FadeScreenBlack` 的变黑
    # 斜坡 —— 除 (129,147)/(130,147) 那 2 px 外逐帧 0 px；那 2 px 是场地那一格
    # 图块自己的账（§2.3），**没有**放进带里。
    (192, 99, 208, 121),
    (64, 115, 80, 137),
], "intro_pause": [
    # The waiting cursor's own cell while the intro's first message is parked
    # (the `\p`'s ▼): the ROM steps its pose every nine frames and the port on
    # its own clock, so the parked frames show it a pose out — the same axis
    # `field_page` docks (and M902/M903's two intro cursor cells). Everything
    # outside the cell gates: the parked page's persistence, the clear and the
    # new paragraph's first glyph.
    (112, 136, 128, 150),
], "pokecenter": [
    # The lobby's YOUNGSTER wanders (`MOVEMENT_TYPE_WANDER_AROUND` around
    # (2, 3), data/maps/ViridianCity_PokemonCenter_1F/map.json): its frame is
    # RNG-driven on both sides. The band is its 3x3-tile range plus the
    # sprite's own 16x32 box.
    (16, 32, 64, 80),
    # …and the lobby's boy at (4, 7) is a `MOVEMENT_TYPE_LOOK_AROUND` object:
    # `MovementType_LookAround_Step4` gives him a facing from
    # `gStandardDirections[Random() & 3]` and Step2 docks him
    # `gMovementDelaysMedium[Random() & 3]` frames before the next one
    # (src/event_object_movement.c:3017-3066). The port draws its own two
    # values, so his pose matches this savestate only by luck. The band is his
    # sprite's 16x32 box at (4, 7) on this camera.
    (64, 104, 80, 136),
], "pallet_outdoor": [
    # the wandering NPC's box (its frame is RNG-driven on both sides)
    (32, 96, 112, 160),
], "starter_yesno": [
    # The lab's Aide2 at (11, 10) (`MOVEMENT_TYPE_LOOK_AROUND`,
    # data/maps/PalletTown_ProfessorOaksLab/map.json) stands under Oak's
    # question, and the ROM gives him a new facing every dock:
    # `MovementType_LookAround_Step4` draws it with `directions[Random() & 3]`
    # over `gStandardDirections` and Step2 docks him for
    # `gMovementDelaysMedium[Random() & 3]` frames — 32/64/96/128 —
    # (src/event_object_movement.c:3017-3066). The port draws the same two
    # values from its own stream, so no deterministic run can match this
    # savestate's own draw by anything but luck: the band is his cell, the
    # sprite's 16x32 box at (11, 10) on this camera (screen x 128..144, top
    # row 136 — only its lower part is on screen). Everything else in the
    # scene — the ball's picture, Oak's question, the YES/NO window, the
    # other objects — gates at 0 px.
    (128, 136, 144, 160),
], PC_BOOT_SCENE: [
    # The Pokémon Center's corner boy again (4, 7), this time at the screen's
    # bottom-left edge with only the top of his head on screen — and frozen
    # into the frame by `EventScript_PC`'s `lockall` at the first A, i.e. on
    # whichever `Random() & 3` draw the ROM's own clock had reached by then
    # (see `PC_MENU_PRE_WAIT` and the `pokecenter` band). The port's draw is
    # its own, so the band is his sprite's 16x32 box (its visible part
    # 136..160); everything else — the boot line, the box, the field —
    # gates.
    (0, 136, 16, 160),
], PC_SELECT_SCENE: [
    (0, 136, 16, 160),  # the corner boy's cell — see PC_BOOT_SCENE's band
], PC_MENU_SCENE: [
    (0, 136, 16, 160),  # the corner boy's cell — see PC_BOOT_SCENE's band
], PC_MENU_DEPOSIT_SCENE: [
    (0, 136, 16, 160),  # the corner boy's cell — see PC_BOOT_SCENE's band
], "field_page": [
    # The waiting cursor's own cell while the page is parked: the ROM steps
    # its pose every nine frames (`downArrowDelay` counts `CURSOR_DELAY` back
    # to zero before redrawing, src/text.c:478-518) and the port every eight
    # (`wait_frames / CURSOR_DELAY`) — a clock of its own, the same axis
    # `field_dialogue` docks by capturing a whole cycle. Both sides freeze the
    # pose they are showing when the press lands (nothing is copied after it),
    # so the cell is what this scene reports without gating; everything
    # outside it must be 0 px (docs/regression-m897).
    (53, 137, 64, 151),
], "battle_typing": [
    # The battle party tray's own slide clock: its ball sprites' leading edge
    # sits one pixel off on the frames inside each entry step (the ROM's and
    # the port's trays are otherwise identical — the frames between the steps
    # compare 0 px over the whole screen), which is the tray's own axis
    # (docs/regression-m415/m418), not the printer's. The two bands are the
    # trays' ball and bar rows (y 32..38 and 88..94 are the balls, 40..43 and
    # 96..99 the bars underneath); everything outside them — the mon pictures,
    # the platforms, the whole message box and its typing — must be 0 px
    # (docs/regression-m898).
    (0, 30, 240, 44),
    (0, 86, 240, 100),
]}
# Scenes whose tiles animate: the Rust side captures one frame per animation
# phase (16-frame cycles, per src/tileset_anims.c) and the comparison docks the
# phase, so the animated tiles are compared like the rest of the scene. The
# field dialogue's waiting cursor runs a 32-frame cycle (four 8-frame phases,
# src/text.c's CURSOR_DELAY), so a scene may capture a whole cycle.
ANIMATED_SCENES = {"pallet_outdoor", "double_battle", "field_dialogue",
                   "trainer_card", "pokedex_toc", "pokedex_list", "pokedex_atoz",
                   "pokedex_habitat",
                   "field_sign", "intro_oak", "intro_pikachu", "map_banner",
                   "naming_screen", "evolution", PC_STORAGE_SCENE,
                   PC_STORAGE_EMPTY_SCENE}
# How many phase frames a scene may capture (the comparison walks this many
# and skips the ones the scene did not record).
ANIMATED_FRAMES = 32
# Scenes whose own clocks need a longer window than one 32-frame cycle.  The
# storage screen's plane drifts 0.5 px a frame (16 whole-pixel phases every 32
# frames) while its hand bounces on the ROM's 30+30 — the pair only repeats
# every 480 frames, so the capture has to span at least 3 plane cycles (96
# frames) for every phase to be seen in both poses whatever the clocks'
# relative offset (see PC_STORAGE_FRAMES).
SCENE_ANIM_FRAMES = {PC_STORAGE_SCENE: PC_STORAGE_FRAMES,
                    PC_STORAGE_EMPTY_SCENE: PC_STORAGE_EMPTY_FRAMES}
# Scenes captured as a per-frame sequence (the page flip's own frames): each
# frame i is compared against the ROM's frame i in order, and the worst frame
# is what gates — the animation must line up frame by frame, not just end up
# in the right place.
SEQUENCE_SCENES = {"summary_flip", "field_box", "field_page", "field_scroll",
                   "field_typing_nl", "battle_typing", "intro_typing",
                   "intro_pause", "intro_nidoran",
                   "intro_handoff", "intro_guide_handoff", "intro_guide_turn",
                   "field_grass", "field_bump", "field_npc_rank",
                   "battle_throw", "battle_turn", "battle_oak_page",
                   "battle_transition", "battle_transition_slice",
                   "battle_transition_trainer"}
# How many frames a sequence scene captures (the page flip's own frames).
SEQUENCE_FRAMES = 40
# …and the sequence scenes with a window of their own (`field_box`'s arrival
# window is ten frames wide — the box's four frames and the first two glyph
# beats, not a whole 40-frame page; `field_page`'s is the twelve frames after
# its `\p` press; `battle_typing`'s is the seventy frames from the battle
# message box's arrival through the two lines' first beats).
SCENE_SEQ_FRAMES = {"field_box": SCENE_BOX_FRAMES,
                    "field_page": SCENE_PAGE_FRAMES,
                    "field_scroll": SCENE_SCROLL_FRAMES,
                    "field_typing_nl": SCENE_NL_FRAMES,
                    "battle_typing": SCENE_BATTLE_TYPING_FRAMES,
                    "intro_typing": SCENE_INTRO_TYPING_FRAMES,
                    "intro_pause": SCENE_INTRO_PAUSE_FRAMES,
                    "intro_nidoran": SCENE_INTRO_NIDORAN_FRAMES,
                    "intro_handoff": SCENE_INTRO_HANDOFF_FRAMES,
                    "intro_guide_handoff": SCENE_INTRO_GUIDE_HANDOFF_FRAMES,
                    "intro_guide_turn": SCENE_INTRO_GUIDE_TURN_FRAMES,
                    "field_grass": SCENE_GRASS_FRAMES,
                    "field_bump": SCENE_BUMP_FRAMES,
                    "field_npc_rank": SCENE_NPC_RANK_FRAMES,
                    "battle_throw": SCENE_THROW_FRAMES,
                    "battle_turn": SCENE_TURN_FRAMES,
                    "battle_oak_page": SCENE_OAK_FRAMES,
                    "battle_transition": SCENE_TRANS_FRAMES,
                    "battle_transition_slice": SCENE_TRANS_SLICE_FRAMES,
                    "battle_transition_trainer": SCENE_TRAINER_TRANS_FRAMES}
# The sequence scenes whose *every* frame has to come back byte-identical
# (0 px, not "under the 0.5 % verdict"): `field_box` and `field_page` gate
# hand-offs between two engines' frame counts, where a single frame of slack is
# exactly the thing being measured — the pre-m896 port sat four frames early on
# the box, the pre-m897 one cleared the box on the press frame and printed a
# frame ahead, and the frames that showed each were hundreds to thousands of
# pixels apart, so a threshold would only hide the next such slip
# (docs/regression-m896, m897). `field_page` keeps its parked cursor's own cell
# out of the count (see SCENE_EXCLUDE) — that one is a clock of its own.
# `battle_typing` joins them for the same reason a threshold would never see
# its own bug: the pre-m898 port's second-line glyphs landed three frames early
# and each of those frames differed by 20–34 px, far under the 0.5 % verdict
# (192 px) — only "every frame byte-identical" can hold the printer's beat.
# `field_typing_nl` is the same story on the *field* box's printer: its second
# line led the ROM's by three frames (a single glyph's cell) on nine of its
# seventeen frames, 24–32 px each, which the 0.5 % verdict would never have
# caught either.
# `intro_typing` joins them for the *intro*'s own printer: the pre-m900 port
# started that page's typewriter a whole `per` = 4 frames after the box (the
# ROM draws the box and prints its first glyph in the same frame) and charged
# nothing at the `\n`, so its frames were a glyph or two off throughout —
# 20–140 px a frame, under a percent of the screen, and invisible to the
# verdict.
# `intro_handoff` is the widest of them: it walks the whole exit chain two
# engines' frame counts apart on (the pre-m901 port jumped from the third
# Pikachu page to the Oak screen's box in 18 frames; the ROM spends 289), and
# its beats are one-frame edges — the cursor's removal, each dim step of a
# palette fade, the box's arrival — spread over 305 frames. A 0.5 % threshold
# (192 px) would see none of them: the cursor's own cell is 40 px, a glyph's
# 20–40, and the fade's steps move every palette entry by one or two units
# (thousands of pixels but no verdict on their own).
# `intro_guide_handoff` is the same shape one section earlier: the guide's own
# exit walks a fade to black, a 32-frame hold and a fade in (the pre-m902 port
# put the Pikachu page up on the press frame itself), and every beat it has is
# a single frame's edge — the first dark frame, the last one before black, the
# first dim frame of the Pikachu page.
# `field_scroll` is the field box's own `\l`: the pre-m905 port cleared the
# waiting cursor on the press frame itself, started the scroll a frame early
# (589–1291 px on each of the window's first eight frames) and printed the
# glyph after it three frames early (a single glyph's cell, 19–26 px, on six
# more) — a threshold would have seen none of the last ones.
SEQUENCE_EXACT_SCENES = {"field_box", "field_page", "field_scroll",
                         "field_typing_nl",
                         "battle_typing", "intro_typing", "intro_pause",
                         "intro_nidoran",
                         "intro_handoff",
                         "intro_guide_handoff", "intro_guide_turn",
                         "field_bump", "field_grass", "summary_flip",
                         "field_npc_rank", "battle_throw", "battle_turn",
                         "battle_oak_page", "battle_transition"}
# `summary_flip`（M465 起在场景表里，**M1003 起在这张表里**）：40 帧逐帧 **0 px**，
# 连那张 EXP 条的排除带都撤了（原带 (150,126,240,138) 是"M465 量的填充右半晚一帧"，
# M1003 证明那不是条子自己的相位，而是**条子被压在哪一层下面**）。翻页的四帧差异
# （f09 25 px、f29 1 px、f30/f31 各 15 px）与 f11 被带子藏住的 379 px 全是同一层账：
# 真机的 HP/EXP 条**每一片都一直在自己的终点 x 上**（`PokeSum_SetHpExpBarCoordsFullLeft`
# /`FullRight` 在翻页前就摆好，`ShowOrHide…` 只在翻页的第一个 case 亮一次），
# 翻页帧看见多少，取决于**上面那页**盖住多少 —— 而端口原来把条子画在滑动层**之上**，
# 还按帧数逐片"揭示"（k==1 两片、k>=2 九片、k>=3 EXP 整条）。M1003 把条子挪到
# 滑动层**之下**、两串一律画满，f09 的 25 px 与 f11 的 379 px 一次收掉；剩下两处
# 是滑动层自己在窗口区的那一列（见 docs/regression-m1003）。
# `field_bump`（M999）在这张表里：它是本仓库第一张给 M998 的"撞墙踏步腿跨 beat
# 携带"上像素门控的场景，73 帧逐帧 **0 px**（同一份驱动重跑、换 settle 值都逐字节
# 一致，见 docs/regression-m999 §2/§3）。它的窗口里同时有：转向 beat 的
# `[步 ×4][still ×4]`（B 腿）、走一格的 `[步 ×8][still ×8]`（A 腿）、撞墙 beat #1
# 的 `[步 ×16][still ×16]`（B 腿）与 beat #2 的前 21 帧（**A 腿** —— 交替的那一帧
# 在窗口里）。这正是"每一帧都得逐字节相同"的那类场景：腿错一条只差 46 px
#（M999 §1.4 量的），0.5% 的判决（192 px）根本看不见。
# `field_npc_rank`（M1004）在这张表里：136 帧逐帧 **0 px**，窗口里同时有
# "玩家站在 NPC 正上方/正下方"（谁压谁）与两段走步、四个转向 beat。这张场景是
# 头一条"两个走路人的名次"门控：改前（NPC 一整块 + 玩家最后画）玩家永远在最前，
# 正上方那 20 帧的差在重叠处（16x16）逐帧 10..20 px —— 0.5% 的判决（192 px）
# 看不见它（见 docs/regression-m1004 §3/§4）。它的驱动里多了三条原地转向，是
# 为了把端口的腿跨相位对齐到 savestate 的走路历史（同 §4 的说明）。
# `field_grass`（M996）**M1002 起在这张表里**：40 帧逐帧 **0 px**。它曾经不在这
# 里，理由是那些草叶像素：M996 时 40 帧都带着差异（3..106 px），端口把草叶画在
# 走路人的**身后**，而原作会把它们顶到走路人**身前** ——
# `UpdateGrassFieldEffectSubpriority` 的第二段遍历（src/field_effect_helpers.c:
# 1398-1420），M995 只移植了它上面那行 `SetObjectSubpriorityByElevation`（:1397）。
# M997 把那趟遍历补上了（`rustle_in_front_of_the_player`，对着真机逐帧读出的
# `subpriority` 校过），只剩 19 帧、每帧 2..36 px；M1001 又收掉一批，最后 3 帧
# （f09 17 px、f15 30 px、f33 36 px）由 M1002 收干净，两处都是**一帧的相位账**：
#
#   * `f09` / `f33`：晃动的 `+4`（`animCmdIndex == 0 ? 4 : 0`，
#     src/field_effect_helpers.c:320-332）在端口少算了一帧 —— 精灵回调跑在
#     `AnimateSprite` 推进之前（src/sprite.c:256-268），计数器排空的那一帧回调读到
#     的 `animCmdIndex` 还是 0，所以第一条命令是**十一**帧（真机探针 f0037 就是
#     `cmd=1` 配 `sub=127+4`）。少这一帧，草叶就在走路人踩进来那一格上早一帧顶到
#     人身前，`f09`/`f33` 各差十几到三十几个像素。
#   * `f15`：晃动的"主人那一半"（`previousCoords` 收拢与 `data[7]`）原来跑在走路人
#     的步**之前**，而真机那边它是精灵回调、跑在对象事件之后 —— 所以走路人**落地
#     那一帧**就该收掉的那只晃动，端口晚了一帧。M1002 把它拆成
#     `tick_grass_rustle_owners`，挂在玩家这一步之后。
#
# 剩下那 1 px 的"逐精灵亚像素残留"（M997 §5 记的）在这 40 帧里没有露面：两端像素
# 逐帧相等。证据与逐帧账见 docs/regression-m1002 §1/§3。
# `battle_throw`（M1005）在这张表里：送出场整条 **161 帧逐帧 0 px**。它此前是
# parked 的中间帧探针（M963–M967 从 53848 px 收到 271 px），最后两块——托盘那六个
# 球精灵的**混合对象**（ROM 的 `BLDCNT` 2nd target 是层底下的 BG，不是它压住的
# 立绘）与白爆发粒子的**时钟**（ROM 它的 f93/f94 逐字节相同：整层精灵停一帧，
# 粒子的代码锚点因此要配一个停帧）——由 M1005 收掉。这一场是**唯一**能看见它们的
# 门控：两个 5 像素级别的账（每帧 2..55 px）都在 0.5% 判决线以下，判决级永远看不见
#（45 px 在 f8/f9/f16/f17/f24、226 px 在 f87..f93），这正是"逐帧 0 px"这条规矩
# 的由来。见 docs/regression-m1005。
# `battle_transition_trainer`（M1007）**不在**这张表里：它的 109 帧里有 2 px/帧
# （f73..f94 的 (129,147)/(130,147)）是场地那一格图块自己的账，不是 0 px，于是按
# "逐帧 0 px 才挂精确表"的规矩留在判决级；判决数（带内不计）在那 22 帧是 2 px、
# 其余 87 帧 0 px，最差帧 2/38400 = 0.005 % —— 与 `battle_transition` 同级
# （见 docs/regression-m1007 §2.3、§4）。
# The POKéDEX scenes' fixture: the national dex numbers `dex_probe.lua` marks
# seen+caught (the ROM's `set_dex`) and the port's own `set_dex` spells out.
# Every one of them is a grassland or forest species, which is what leaves the
# other seven habitats greyed out on the table of contents.
ROM_DEX_SPECIES = [1, 2, 3, 10, 13, 16, 19, 21, 29, 32]
ROM_DEX_NAMES = [
    "BULBASAUR", "IVYSAUR", "VENUSAUR", "CATERPIE", "WEEDLE",
    "PIDGEY", "RATTATA", "SPEAROW", "NIDORAN_F", "NIDORAN_M",
]

# The TRAINER CARD scene's savestate (`pallet_outdoor.ss1`) carries these
# numbers on its card; the port's drive has to set the same ones or every
# digit differs (docs/regression-m661).
ROM_TRAINER_CARD_FIXTURE = {
    "name": "AAAAAAA",
    "trainer_id": 11291,
    "money": 3000,
    "play_frames": 60 * 60,  # 0:01
}

SETTLE_FRAMES = 30
# battle_bg.c: gym/lab interiors share the TERRAIN_INDOOR background.
BATTLE_TERRAIN_INDOOR = 8
# The delayed intro lines ("...played with the NES.") need this dance:
# page them out with A, close any re-examined box with B, step down to
# break the NES-facing, land the scene tile.
ROM_SETUP_TAIL = [
    "wait 300",
    *[x for _ in range(30) for x in ("hold A 4", "wait 60")],
    "hold B 4", "wait 40",
    "hold B 4", "wait 40",
    "hold DOWN 18", "wait 60",
]
# The starter confirm's own presses: each iteration's A tap lands on the
# YES/NO box, the fanfare or the nickname prompt. The iterations listed here
# also drop a frame-exact savestate of whatever is on screen at that moment
# (`save` costs the emulator no frames, so the drive itself is unchanged) —
# `starter_yesno` replays the one whose box is fully drawn, and the rest are
# there to re-find it if the drive ever shifts.
STARTER_PROBE_ITERS = (0, 1, 2, 3, 4, 5, 6, 7, 8)
STARTER_YESNO_ITER = 7
# M900's intro-printer savestate: the setup drive's 17th iteration (`i == 16`)
# is the one the Oak speech's first message prints under. Its `hold A 4` is the
# press that lets the speech's background fade in, and the box lands 26 frames
# into that iteration, so the wait is split and the state is taken one frame
# *before* the box — the frame the `intro_typing` scene's window starts from
# (`shot 0` = the box's arrival). `save` costs the emulator no frames, and the
# split adds no frames either: every later savestate (the gender question's,
# the naming sweep's, the bedroom's) is exactly where it was.
INTRO_TYPING_ITER = 16
INTRO_TYPING_WAIT = 21
# M910's NidoranF savestate: iteration 31's press is the one that lands on page
# 7's ("This world…") post-print delay — measured off the drive frame by frame
# (docs/regression-m910 §1: the last glyph's frame is the drive's 634, the `$`
# read 637 and the ball 639, and the drive's press frames are the setup grid's
# `hold A 4`s at the drive's 20 + 44k). The state is taken three frames *into*
# that iteration's `hold A 4`, i.e. on the frame before the release: the drive
# split (`press A`, `wait 3`, `save`, `wait 1`, `release A`) holds the key for
# the same four frames and adds no frames of its own, so every later savestate
# is exactly where it was.
INTRO_NIDORAN_ITER = 31
INTRO_NIDORAN_WAIT = 3
# M901's hand-off savestate: iteration 10's press is the one that leaves the
# Pikachu section (iterations 8 and 9 are the two page flips — page 1 → 2 and
# 2 → 3 — and 16 is the message whose box the `intro_typing` state holds,
# 6 iterations + 25 frames later). The state is taken *before* that iteration's
# `hold A 4`: the drive has just finished iteration 9's `wait 40`, so the next
# frame it runs is the press frame itself — the frame the game's own input read
# sees the button on, which is what `shot 0` of the `intro_handoff` scene
# carries (the same grid its port drive lands on). `save` costs the emulator no
# frames, so every later state is exactly where it was.
INTRO_HANDOFF_ITER = 10
# M902's guide-hand-off savestate: iteration 5's press is the one that leaves
# the *controls guide* (iteration 0's press lands while the guide is still
# fading in and iterations 1 and 3 are the two page turns — 1 → 2 and 2 → 3 —
# whose own blends swallow iterations 2's and 4's presses; 5 is the first press
# the third page sees, and the ROM answers it with the fade to black this scene
# walks). Like M901's, the state is taken *before* that iteration's `hold A 4`:
# the drive has just finished iteration 4's `wait 40`, so the next frame it runs
# is the press frame itself. `save` costs the emulator no frames, so every later
# state is exactly where it was.
INTRO_GUIDE_HANDOFF_ITER = 5
# M903's guide-turn savestate: iteration 1's press is the guide's *own* page
# turn, page 1 → 2 (iteration 0's press lands while the guide is still fading
# in and is swallowed whole — `Task_ControlsGuide_HandleInput` only looks at
# the keys once `gPaletteFade.active` is down, and that press is inside the
# section's entry blend; iterations 2 and 4 are swallowed by this very turn's
# own blends instead; 3 is the second turn, 2 → 3). Like M901's and M902's,
# the state is taken *before* that iteration's `hold A 4`: the drive has just
# finished iteration 0's `wait 40`, so the next frame it runs is the press
# frame itself. `save` costs the emulator no frames, so every later state —
# `intro_guide_handoff.ss1` included — is exactly where it was.
INTRO_GUIDE_TURN_ITER = 1


def rom_setup_battle(work):
    """After the three overworld states, keep driving the same ROM run into the
    first battle: Oak's intercept at Pallet Town's north exit, the starter
    scene, the CHARMANDER ball and its confirm dialogue, ending on the free
    tile (10,5) of the lab — the savestate the battle scene replays from.
    Oak's intercept fires when the player steps into the north exit corridor
    (12,1); the corridor column is x=12 for both Pallet Town and the walk back."""
    return [
    "wait 20",
    "hold RIGHT 96", "wait 20",      # (6,8) -> (12,8), the middle column
    "hold UP 112", "wait 90",        # -> (12,1); Oak's cut-scene takes over
    # Oak's lines + the walk into the lab; 40 taps is what the cut-scene
    # needs (extra taps land on no object at the entry tile).
    *[x for _ in range(40) for x in ("hold A 4", "wait 40")],
    # The starter scene: page the four boxes with A. The DOWN is a no-op
    # while the scene holds the player, so once it releases he drifts clear
    # of Oak's facing line instead of re-opening his box.
    *[x for _ in range(22) for x in ("hold DOWN 16", "wait 30",
                                     "hold A 4", "wait 50")],
    # Back up into Oak (blocked at (6,4) -> a known tile), then along row 5
    # to the CHARMANDER ball at (10,4) and press A facing up.
    "hold UP 300", "wait 30",
    "hold DOWN 16", "wait 30",
    "hold RIGHT 64", "wait 30",
    "hold UP 2", "wait 24",
    "hold A 4", "wait 40",
    # Confirm scene: the mon picture + "you're claiming ... CHARMANDER?"
    # (YES is the default cursor), then the fanfare and the nickname prompt.
    *[x
      for it in range(18)
      for x in ([f"save {work / 'states' / f'starter_probe_{it}.ss1'}"]
                + ([f"save {work / 'states' / 'starter_yesno.ss1'}"]
                   if it == STARTER_YESNO_ITER else [])
                if it in STARTER_PROBE_ITERS else [])
      + ["hold A 4", "wait 60"]],
    # Nickname prompt: DOWN moves the cursor to NO, A answers it (a plain
    # message box ignores DOWN, so this is safe wherever the prompt lands).
    "wait 120",
    "hold DOWN 4", "wait 30", "hold A 4", "wait 60",
    # The rival's post-choice lines and the walk-out animation.
    *[x for _ in range(10) for x in ("hold A 4", "wait 60")],
    "wait 300",
]


def rom_setup_double_lines(work, shots):
    """The double battle's own savestate: the lab chain's starter duplicated
    into party slot 1 (`party_copy` — trainerbattle_double refuses a one-mon
    party), then a warp the ROM never planned.

    Route 12's young couple is the game's only two-on-two trainer battle and
    it sits ten maps and a Poké Flute past Pallet Town, so the drive does not
    walk there: it walks into the lab's *own* exit mat and rewrites the pending
    warp record (`stamp_warp`, sWarpDestination) while the door consumes it.
    `ApplyCurrentWarp()` copies that struct into gSaveBlock1Ptr->location, so
    the load that follows is the engine's own — tilesets, layout, object
    events and all — just aimed at (18,64) beside Gia instead of Pallet Town.

    The last leg is the talk: Gia's intro pages, the transition, the send-out
    pages, and the press that opens the action menu on "What will CHARMANDER
    do?" with both sides' healthboxes up. One shuffle west and back first — the
    interaction matches on elevation, and a freshly warped player carries the
    elevation of the tile they landed on, not of the one they walk onto."""
    return [
        "load " + str(work / "states" / "battle_oaks_lab_rival.ss1"),
        "wait 30",
        # the rival battle, the same drive rom_mail_text_scene_lines uses
        "hold DOWN 32", "wait 30",
        "hold LEFT 64", "wait 30",
        "hold DOWN 16", "wait 90",
        *[x for _ in range(39) for x in ("hold A 4", "wait 84")],
        *[x for _ in range(90) for x in ("hold A 4", "wait 70")],
        "wait 60",
        "party_copy",
        # down onto the lab's exit mat (6,12), stamping Route 12's record
        "stamp_warp DOWN 160 3 30 18 64",
        "wait 500",
        # onto the pier beside Gia and back (the elevation refresh), then east
        "hold LEFT 30", "wait 20",
        "hold RIGHT 30", "wait 20",
        "hold RIGHT 24", "wait 20",
        # talk to Gia, page her intro and the battle transition
        "hold A 4",
        *[x for _ in range(14) for x in ("wait 40", "hold A 4")],
        "wait 300",
        # the intro's own pages: the trays, both throws, the foes' line
        *[x for _ in range(10) for x in ("hold A 4", "wait 45")],
        "wait 120",
        # the press that clears the send-out line and opens the action menu
        "hold A 4",
        "wait 60",
        f"shot {shots / 'setup_double.png'}",
        "save " + str(work / "states" / "double.ss1"),
        "wait 30",
        f"shot {shots / 'setup_double_stability.png'}",
    ]


def quantize5(img):
    """GBA palettes are 5 bits per channel; quantize both sides so 8-bit
    rounding differences in our renderer can't fabricate diffs."""
    return img.point(lambda v: (v >> 3) << 3)


def load(path):
    img = Image.open(path).convert("RGB")
    require(img.size == (240, 160), f"{path}: expected 240x160, got {img.size}")
    return quantize5(img)


def diff_stats(a, b, max_offset=8, exclude=None):
    """Exact pixel diff after quantization + translation search. Returns
    full-frame stats, the best (dx, dy) offset by residual, and the diff
    bounding box at that offset. `exclude` (x0, y0, x1, y1) is reported
    separately as the wandered-NPC band and left out of the gated count."""
    w, h = a.size
    ab, bb = a.tobytes(), b.tobytes()

    rects = [] if exclude is None else (exclude if isinstance(exclude, list) else [exclude])

    def inside(x, y):
        return any(r[0] <= x < r[2] and r[1] <= y < r[3] for r in rects)

    def count(ca, cb):
        n = 0
        for i in range(0, len(ca), 3):
            if ca[i:i + 3] != cb[i:i + 3] and not inside((i // 3) % w, (i // 3) // w):
                n += 1
        return n

    def count_all(ca, cb):
        n = 0
        for i in range(0, len(ca), 3):
            if ca[i:i + 3] != cb[i:i + 3]:
                n += 1
        return n

    total = w * h
    best = (0, 0, count(ab, bb))
    offsets = [(0, 0)]
    for r in range(1, max_offset + 1):
        offsets += [(r, 0), (-r, 0), (0, r), (0, -r)]
    for dx, dy in offsets:
        shifted = b.transform((w, h), Image.AFFINE, (1, 0, dx, 0, 1, dy),
                              fillcolor=None)
        n = count(ab, shifted.tobytes())
        if n < best[2]:
            best = (dx, dy, n)
    bx, by, bd = best
    # bbox at the best offset
    shifted = b.transform((w, h), Image.AFFINE, (1, 0, bx, 0, 1, by), fillcolor=None)
    mask = ImageChops.difference(a, shifted)
    bbox = mask.getbbox()
    out = {
        "diff_pixels": bd,
        "diff_pct": round(100.0 * bd / total, 4),
        "best_offset": [bx, by],
        "bbox": list(bbox) if bbox else None,
    }
    if rects:
        out["excluded_bands"] = [list(r) for r in rects]
        out["excluded_diff_pixels"] = count_all(ab, shifted.tobytes()) - bd
    return out


def composite(rom_path, ours_path, out_path, stats):
    rom = Image.open(rom_path).convert("RGB")
    ours = Image.open(ours_path).convert("RGB")
    heat = ImageChops.difference(load(rom_path), load(ours_path)).convert("L")
    panel = Image.new("RGB", (240 * 3 + 20, 160), (24, 24, 24))
    panel.paste(rom, (0, 0))
    panel.paste(ours, (250, 0))
    panel.paste(Image.merge("RGB", (heat, Image.new("L", heat.size, 0),
                                     Image.new("L", heat.size, 0))), (500, 0))
    d = ImageDraw.Draw(panel)
    d.text((4, 2), "ROM", fill=(255, 255, 0))
    d.text((254, 2), "OURS", fill=(255, 255, 0))
    d.text((504, 2), f"DIFF {stats['diff_pct']}% off={stats['best_offset']}",
           fill=(255, 255, 0))
    panel = panel.resize((panel.width * 2, panel.height * 2), Image.NEAREST)
    panel.save(out_path)


# ── ROM side ────────────────────────────────────────────────────────────

def run_rom_script(work, script_lines, tag, mgba_headless):
    """One headless mGBA run over `script_lines`; returns its log text."""
    script = work / f"{tag}.txt"
    log = work / f"{tag}.log"
    script.write_text("\n".join(script_lines) + "\n")
    sidecar = ROOT / "tools" / "mgba" / "visual_script.txt"
    sidecar.write_text(f"{script}\n{log}\n")
    proc = subprocess.run(
        [str(mgba_headless), str(work / "rom.gba"), "visual.lua"],
        cwd=str(ROOT / "tools" / "mgba"), capture_output=True, text=True,
        timeout=600)
    require("script finished" in proc.stdout + proc.stderr,
            f"rom run {tag} failed: {proc.stderr[-400:]}")
    return log.read_text()


def rom_setup_states(work, shots, mgba):
    """One-time: drive the new-game intro on the (sav-less) ROM copy and
    capture the scene savestates. Deterministic bounded replay — if this
    ever desyncs it fails loudly instead of comparing wrong states."""
    lines = ["wait 1900", "hold START 8", "wait 90", "hold A 4", "wait 60"]
    for i in range(146):
        if i == INTRO_GUIDE_TURN_ITER:
            # The press that turns the controls guide's first page (see
            # INTRO_GUIDE_TURN_ITER): taken before the iteration's own
            # `hold A 4`, i.e. one frame short of the press frame the
            # `intro_guide_turn` scene's `shot 0` carries. `save` costs no
            # frames.
            lines += ["save " + str(work / "states" / "intro_guide_turn.ss1")]
        if i == INTRO_GUIDE_HANDOFF_ITER:
            # The press that leaves the controls guide (see
            # INTRO_GUIDE_HANDOFF_ITER): taken before the iteration's own
            # `hold A 4`, i.e. one frame short of the press frame the
            # `intro_guide_handoff` scene's `shot 0` carries. `save` costs no
            # frames.
            lines += ["save " + str(work / "states" / "intro_guide_handoff.ss1")]
        if i == INTRO_HANDOFF_ITER:
            # The press that leaves the Pikachu section (see
            # INTRO_HANDOFF_ITER): the state is taken *before* the iteration's
            # own `hold A 4`, i.e. on the drive's last frame of iteration 9 —
            # one frame short of the press frame the `intro_handoff` scene's
            # `shot 0` carries. `save` costs no frames.
            lines += ["save " + str(work / "states" / "intro_handoff.ss1")]
        if i == INTRO_TYPING_ITER:
            # The Oak speech's first message (see INTRO_TYPING_ITER): the wait
            # is split around the savestate, and the two halves still add up to
            # the drive's 40 frames.
            lines += ["hold A 4", f"wait {INTRO_TYPING_WAIT}",
                      "save " + str(work / "states" / "intro_typing.ss1"),
                      f"wait {40 - INTRO_TYPING_WAIT}"]
        elif i == INTRO_NIDORAN_ITER:
            # The NidoranF release (see INTRO_NIDORAN_ITER): iteration 31's
            # press is the one that lands on page 7's post-print delay, and the
            # state is taken `INTRO_NIDORAN_WAIT` frames into that iteration's
            # `hold A 4` — the frame *before* the ball appears (`shot 0` of the
            # `intro_nidoran` scene). The hold is written out as
            # press/wait/save/wait/release so the key is held for the same four
            # frames and the drive's own frame count does not move (`save`
            # costs the emulator no frames).
            lines += ["press A", f"wait {INTRO_NIDORAN_WAIT}",
                      "save " + str(work / "states" / "intro_nidoran.ss1"),
                      f"wait {4 - INTRO_NIDORAN_WAIT}", "release A", "wait 40"]
        else:
            lines += ["hold A 4", "wait 40"]
        if i == 7:
            # The Pikachu intro's first page: by this iteration's press the
            # page is up with its text typed out (the guide pages behind it
            # are 7 screens, so the three Pikachu pages are iterations 7-9) —
            # the `intro_pikachu` scene's savestate, and like the Oak one it
            # costs the emulator no frames.
            lines += ["save " + str(work / "states" / "intro_pikachu.ss1")]
        if i == 57:
            # The gender question (`gOakSpeech_Text_AskPlayerGender`): the
            # BOY/GIRL window is up and the message is typed out. Found with a
            # savestate sweep of the drive's own iterations 48..70
            # (docs/regression-m612 §4): i == 57 is the first with the window's
            # white showing.
            lines += ["save " + str(work / "states" / "intro_gender.ss1")]
        if i == 29:
            # The Oak speech's last paragraph: the press that opens this
            # iteration skips the typewriter to the page's end, so the drive
            # leaves it fully typed and parked on its trailing `\p` (the
            # waiting cursor is up) — the `intro_oak` scene's savestate. Taken
            # with `save` alone: it costs the emulator no frames, and the
            # scenes after this point are frame-count sensitive (a `shot` here
            # would shift every later savestate).
            lines += ["save " + str(work / "states" / "intro_oak.ss1")]
        if 60 <= i <= 88 and i % 2 == 0:
            # The naming screen sits somewhere past the gender question; this
            # sweep pins the iteration whose frame has the keyboard settled
            # (64: the keyboard window is up, the entry line still empty).
            # `save` alone costs no frames — docs/regression-m630.
            lines += ["save " + str(work / "states" / f"naming_probe_{i}.ss1")]
            if i == 64:
                lines += ["save " + str(work / "states" / "naming_screen.ss1")]
    lines += ROM_SETUP_TAIL
    lines += [
        f"shot {shots / 'setup_bedroom.png'}",
        "save " + str(work / "states" / "bedroom.ss1"),
        "wait 300",
        f"shot {shots / 'setup_bedroom_stability.png'}",
        # 1F: east to col 11, north to row 2, then a LONG LEFT onto the
        # stair tile (UP_LEFT_STAIR_WARP carries the player while the
        # direction is held; a short press enters the tile but never warps),
        # then the walk-in cutscene settles below the stairs
        "hold RIGHT 80", "wait 12",
        "hold UP 80", "wait 12",
        "hold LEFT 60", "wait 240",
        "hold DOWN 50", "wait 60",
        f"shot {shots / 'setup_house_1f.png'}",
        "save " + str(work / "states" / "house_1f.ss1"),
        # Out the front door: down to the doormat row, left onto the mat,
        # then the door cutscene dumps the player on the doorstep (6,7);
        # one step south settles the outdoor scene.
        "hold DOWN 64", "wait 20",
        "hold LEFT 96", "wait 400",
        "hold DOWN 18", "wait 90",
        # The "PALLET TOWN" banner's popup is somewhere in this settle
        # (`Task_MapNamePopup`: 12 frames in, 121 held, 12 out). A 4-frame
        # sweep of savestates pins the slide exactly; `save` costs the
        # emulator no frames, and the residual wait keeps the drive's total
        # unchanged (the later savestates are frame-count sensitive).
        *[x
          for i in range(40)
          for x in (["save " + str(work / "states" / f"banner_{i:02d}.ss1")]
                    + (["save " + str(work / "states" / "map_banner.ss1")]
                       if i == 5 else [])
                    + (["wait 4"] if i < 39 else []))],
        # Let the "PALLET TOWN" banner finish its popup on the ROM side (our
        # capture happens later in the settle, so the banner is gone there).
        "wait 444",
        f"shot {shots / 'setup_pallet_outdoor.png'}",
        "save " + str(work / "states" / "pallet_outdoor.ss1"),
    ]
    lines += rom_setup_battle(work)
    lines += [
        f"shot {shots / 'setup_battle_oaks_lab_rival.png'}",
        "save " + str(work / "states" / "battle_oaks_lab_rival.ss1"),
    ]
    # The MAIL scene's own state: the bedroom carrying a mail in the bag. The
    # ROM's new game never hands one out and Pallet Town holds none, so the
    # setup pokes the ITEMS pocket's first slot (`bag_item`, visual.lua's one
    # write — the scenes themselves only load savestates). Built last so it
    # cannot disturb the states the other scenes replay.
    lines += [
        "load " + str(work / "states" / "bedroom.ss1"),
        "wait 30",
        "bag_item 121 1",        # ITEM_ORANGE_MAIL (src/data/items.h)
        "save " + str(work / "states" / "mail.ss1"),
    ]
    # …and the *written* mail's state: the mail goes to the party's starter with
    # the bag's GIVE, which opens the ROM's own EASY CHAT screen; the drive
    # walks it (its first group after POKéMON is TRAINER, whose displayed list
    # starts at "BAG" — `GetUnlockedWordsInECGroup` hands the list out through
    # the words' alphabeticalOrder), confirms, then reads the mail back from
    # the party page's MAIL → READ and saves *that* frame's state.
    lines += [
        "load " + str(work / "states" / "battle_oaks_lab_rival.ss1"),
        "wait 30",
        # the field-party drive: into the rival battle, page it and play it out
        "hold DOWN 32", "wait 30",
        "hold LEFT 64", "wait 30",
        "hold DOWN 16", "wait 90",
        *[x for _ in range(39) for x in ("hold A 4", "wait 84")],
        *[x for _ in range(90) for x in ("hold A 4", "wait 70")],
        "wait 60",
        "hold START 4", "wait 90",
        "hold A 4", "wait 240",          # the party page
        "bag_item 121 1",                # the mail fixture
        "hold B 4", "wait 90",           # out of the party page
        "hold DOWN 4", "wait 30",        # POKéMON -> BAG
        "hold A 4", "wait 120",          # the bag page, on the mail's row
        "hold A 4", "wait 60",           # the A menu
        "hold DOWN 4", "wait 30",        # GIVE
        "hold A 4", "wait 90",           # the party chooser
        "hold A 4", "wait 180",          # hand it over -> EASY CHAT opens
        "hold A 4", "wait 90",           # the group list
        "hold RIGHT 4", "wait 60",       # POKéMON -> TRAINER
        "hold A 4", "wait 90",           # TRAINER's own word list
        "hold A 6", "wait 90",           # "BAG" into the first field
        "hold START 4", "wait 60",       # "The MAIL message / is as shown. Okay?"
        "hold A 4", "wait 300",          # YES -> committed, the give message
        "wait 180",
        "hold B 4", "wait 150",          # the party page -> the bag page
        "hold B 4", "wait 150",          # …-> the START menu
        "hold UP 4", "wait 40",          # BAG -> POKéMON
        "hold A 4", "wait 240",          # the party page
        "hold A 4", "wait 120",          # the mon's action window
        "hold DOWN 4", "wait 40",        # SUMMARY -> MAIL
        "hold A 4", "wait 120",          # the mail's READ / TAKE / CANCEL
        "hold A 6", "wait 200",          # READ -> the mail, message and all
        f"shot {shots / 'setup_mail_read_text.png'}",
        "wait 30",
        f"shot {shots / 'setup_mail_read_text_stability.png'}",
        "save " + str(work / "states" / "mail_text.ss1"),
    ]
    lines += rom_setup_double_lines(work, shots)
    lines += rom_setup_viridian_lines(work, shots)
    lines += rom_setup_shop_lines(work, shots)
    lines += rom_setup_pewter_shop_lines(work, shots)
    # The POKéMON STORAGE scene's own state: one mon *in* the box (M887).  The
    # town chain never takes the starter, so the Viridian savestate's party is
    # empty — the mon is carried out of the lab battle's party (its Lv5
    # CHARMANDER) by `grab_box_mon` / `put_box_mon`, a writer pair because the
    # mon and the destination live in different states.  Built last, like the
    # mail fixture, so it cannot disturb the states the other scenes replay —
    # and both writes happen between state loads, so the saved state costs the
    # emulator no frames and matches `viridian.ss1` in everything but the box.
    lines += [
        "load " + str(work / "states" / "battle_oaks_lab_rival.ss1"),
        "grab_box_mon 0",
        "load " + str(work / "states" / "viridian.ss1"),
        "put_box_mon 0 0",
        "save " + str(work / "states" / "viridian_box.ss1"),
    ]
    lines += rom_setup_route1_lines(work)
    lines += rom_setup_route1_slice_lines(work)
    return run_rom_script(work, lines, "rom_setup", mgba)


def rom_setup_route1_lines(work):
    """M996 的草丛 savestate（`route1_grass.ss1`）：从常磐市往南出城，走到 1 号
    道路第一片草丛里站住 —— `field_grass` 场景的起点。

    同一段路 M995 的实测探针（`/tmp/m995/agent/probe8.lua`）走过：`hold DOWN
    168` 从 `viridian.ss1` 一路南行，第 161 帧（探针自己的编号）在 (19,12) 的
    台阶格跳下、落在 (19,13)，第 162 帧起步走进 (19,14)、松开方向键后第 177 帧
    那一格走完站住。ROM 的对象事件坐标比地图块坐标多一个 `MAP_OFFSET`（7）——
    `TrySpawnObjectEventTemplate` 给模板坐标加 7（src/event_object_movement.c:
    1355-1356），VMap 的地图数据也落在 (7,7) 起的偏移上（fieldmap.c:161-174）——
    所以 ROM 的 (19,14) 就是 1 号道路布局里的 **(12,7)**：`assets/maps/Route1/
    map.bin` 第 7 行第 12 列，`MB_TALL_GRASS`。端口侧的 `warp` 用的是布局坐标，
    直接落 (12,7)。

    `wait 20` 让最后一步（探针的 f162-f177，本段里的第 192-207 帧）走完：状态
    取在**站立**的那一帧上（朝向 DOWN、脚下一格草、西边 (11,7) 也是草），
    `wait 20` 让最后一步落地；这时 M995 的晃动精灵还在那一格上（步进版、
    `data[7] = 0`，人会站着它就不消失），但它的 50 帧动画已经播完，画的是
    图 0（"草恢复原样"的那张）——`save` 不推进帧，所以状态里就是这个相位。

    这一段放在 setup 驱动的**最末尾**（`viridian_box.ss1` 之后）：它只 `load`
    自己的起点、`save` 自己的产物，前面的每一个 savestate 都与它无关，`save`
    也不推进帧，所以既不会扰动既有的 70 个场景，也不会改变本段之后的东西
    （它后面没有别的了）。"""
    return [
        "load " + str(work / "states" / "viridian.ss1"),
        "wait 30",
        "hold DOWN 168",             # 南出常磐市，跨过 (19,12) 的台阶跳进草丛
        "wait 20",                   # 最后一步走完（站在 (19,14) = 布局 (12,7)）
        "save " + str(work / "states" / "route1_grass.ss1"),
    ]


def rom_setup_route1_slice_lines(work):
    """M1012 的"有队伍"草丛 savestate（`route1_slice.ss1`）：`route1_grass.ss1`
    原样，只把一只**练到 L10 的健康怪**放进 `gPlayerParty[0]` —— 也就是正常游玩
    时 1 号道路野生遇敌的样子。

    为什么要有它：`sBattleTransitionTable_Wild[NORMAL]` 的 row 由
    `GetWildBattleTransition`（src/battle_setup.c:612-620）按
    `enemyLevel < GetSumOfPlayerPartyLevel(1)` 挑（:542-559：第一只**非蛋、非空、
    HP ≠ 0** 的怪的等级）。`route1_grass.ss1` 的队伍是**空的**（和 = 0），于是
    任何等级的野生怪都走 row[1] = `B_TRANSITION_WHITE_BARS_FADE`；等级和 > 0 时
    才走 row[0] = `B_TRANSITION_SLICE` —— 也就是端口 M1008 §5.4 记的"唯一没量的
    逐行 body"。这条 fixture 只改队伍，不碰地图/输入/RNG：两只状态的走路与遇敌
    帧完全相同（实测都是第 75 帧），换的只是 `Task_BattleTransition` 的
    `data[1]`：9 → **8**。

    配方（两个 setup-only writer，`tools/mgba/visual.lua`）：

    1. `battle_oaks_lab_rival.ss1`（研究所那场对手战前的存盘，全游戏唯一一只
       在队里的怪）上 `set_level 0 10 560` —— CHARMANDER 的 growthRate 是
       `GROWTH_MEDIUM_SLOW`（src/data/pokemon/species_info.h:148），L10 = 560 经验
       （experience_tables.h:7 的式子：6·10³/5 − 15·10² + 100·10 − 140）；
    2. `grab_party_mon 0` 把整个 0x64 字节的槽（含**未加密的尾巴**：`MON_DATA_LEVEL`
       读的是 0x54 那个明文字节，`MON_DATA_HP` 读 0x56）搬到 `route1_grass.ss1`
       的 `gPlayerParty[0]`。

    这一段同样放在 setup 驱动的**最末尾**、`route1_grass.ss1` 之后：它只 `load`
    两个已有状态、`save` 自己的产物，`save` 不推进帧（两次 `load` 之间也不跑帧），
    所以既不动既有的 77 个场景、也不动前面每一个 savestate 的相位。"""
    return [
        "load " + str(work / "states" / "battle_oaks_lab_rival.ss1"),
        "set_level 0 10 560",
        "grab_party_mon 0",
        "load " + str(work / "states" / "route1_grass.ss1"),
        "put_party_mon 0",
        "save " + str(work / "states" / "route1_slice.ss1"),
    ]


def rom_states_fingerprint() -> str:
    """造这套 savestate 的输入指纹（M872）：驱动代码（本文件 —— `rom_setup_states`
    与它调用的每一段都在这里）、真机侧执行脚本那一半（`tools/mgba/visual.lua`）、
    以及 ROM 与它旁边的 `.sav` 的大小/mtime。缓存指纹是它，对不上说明这套
    savestate 已经不是"当前代码 + 当前 ROM"的产物，该重造。"""
    h = hashlib.sha256()
    for p in (Path(__file__).resolve(), ROOT / "tools" / "mgba" / "visual.lua"):
        h.update(p.read_bytes())
        h.update(b"\0")
    for p in (ROM_SRC, ROM_SRC.with_suffix(".sav")):
        if p.exists():
            st = p.stat()
            h.update(f"{p.name}:{st.st_size}:{st.st_mtime_ns}\0".encode())
    return h.hexdigest()[:16]


def build_rom_states(work: Path, mgba: Path, log=print) -> str:
    """把这一套 setup 驱动跑进 `work`（缺 ROM 拷贝就现拷一份）并返回它的
    `rom_setup` 日志尾巴。`work/states/` 里落的就是全部 savestate ——
    `battle_oaks_lab_rival.ss1`、`mail_text.ss1`、`bedroom.ss1` … 都在，
    跑完把输入指纹写进 `work/.fingerprint`。

    M871：这也是 `level_up` / `dex_registration` / `field_move` 自己补 savestate
    的路（`ensure_rom_state`），所以它不写任何临时目录以外的东西，失败就把
    日志尾巴抛出去。约 30 秒。"""
    work = Path(work)
    shots = work / "shots"
    (work / "states").mkdir(parents=True, exist_ok=True)
    shots.mkdir(parents=True, exist_ok=True)
    require(ROM_SRC.exists(), f"missing ROM {ROM_SRC}")
    rom_copy = work / "rom.gba"
    if not rom_copy.exists():
        shutil.copy(ROM_SRC, rom_copy)
    log("[setup] driving the ROM new-game intro + the Oak-lab chain "
        "(one-time, ~30s)...")
    text = rom_setup_states(work, shots, mgba)
    require((work / "states" / "battle_oaks_lab_rival.ss1").exists(),
            "setup missed battle_oaks_lab_rival.ss1 — setup log tail:\n"
            + "\n".join(text.strip().splitlines()[-6:]))
    (work / ".fingerprint").write_text(rom_states_fingerprint())
    return text


def ensure_rom_state(name: str, state: Path | None = None,
                     mgba: Path | None = None, out_dir: Path | None = None,
                     log=print) -> Path:
    """某个 savestate 的可用路径，按"调用方给的 → 共享缓存 → 现造"三级来：

    1. `state`（各脚本 `--state` 的默认路径）存在就直接用它（那份是调用方
       自己的，指纹管不着）；
    2. 否则看 `ROM_STATES_CACHE / name` —— 但缓存整体要过 `ROM_STATES_STAMP`
       那一关：指纹（驱动 + `visual.lua` + ROM/`.sav`）对不上就当没有，
       重造一遍（M872）；
    3. 都没有就跑一次 `build_rom_states` 进缓存（约 30 秒，一次凑齐整套），
       再把这一份拷进 `out_dir/states/`（给了 `out_dir` 时）当证据。

    造不出来就抛 RuntimeError（**不静默跳过**）—— 电池宁可红，也不要拿旧帧
    比对。"""
    if state is not None and Path(state).exists():
        return Path(state)
    cached = ROM_STATES_CACHE / name
    stamp_ok = (ROM_STATES_STAMP.exists()
                and ROM_STATES_STAMP.read_text().strip() == rom_states_fingerprint())
    if cached.exists() and not stamp_ok:
        log(f"[states] {ROM_STATES_CACHE} 的指纹对不上（驱动或 ROM 变过），"
            f"重造这套 savestate…")
    if not cached.exists() or not stamp_ok:
        mgba = ensure_mgba(mgba)
        build_rom_states(ROM_STATES_CACHE.parent, mgba, log=log)
        if not cached.exists():
            raise RuntimeError(
                f"setup 驱动跑完了却没有 {cached} —— 见 "
                f"{ROM_STATES_CACHE.parent}/rom_setup.log")
    if out_dir is not None:
        dst = Path(out_dir) / "states"
        dst.mkdir(parents=True, exist_ok=True)
        shutil.copy(cached, dst / name)
    return cached


def rom_setup_viridian_lines(work, shots):
    """A savestate *past the starter*, in Viridian City (M633).

    Every scene so far lives in Pallet Town or the lab, because that is where
    the drive ends: the first route out is Route 1, whose grass canyons force
    wild battles a frame-driven script cannot replan around (the port's own
    playthrough needs a whole whiteout-retry loop for it). The drive instead
    uses the same trick the double-battle scene does: hold a direction across
    a warp tile while rewriting the pending record (`stamp_warp`,
    sWarpDestination), so the door consumes *our* destination instead of the
    map's. The lab's exit mat at (6, 12) is the nearest one — after the rival
    battle the player is inside the lab, and walking down to row 12 and then
    left crosses it."""
    return [
        # From the doorstep state: one step back up onto the house's doormat
        # with the record stamped — the door consumes it and the player lands
        # in Viridian City (gMapGroup_TownsAndRoutes = 3, MAP_VIRIDIAN_CITY = 1,
        # the same encoding `MAP_GROUP`/`MAP_NUM` build from
        # include/constants/map_groups.h:204). No Route 1, no wild battles, and
        # no rival battle either: the stamp fires on the *house* door.
        "load " + str(work / "states" / "pallet_outdoor.ss1"),
        "wait 30",
        "stamp_warp up 48 3 1 24 36",
        "wait 300",
        f"shot {shots / 'setup_viridian.png'}",
        "save " + str(work / "states" / "viridian.ss1"),
    ]


def rom_setup_shop_lines(work, shots):
    """The Poké Mart counter, the first *menu* past the opening (M634).

    From the Viridian savestate the drive walks the city's main road north to
    the Mart's door (36, 19) — the port's own BFS path (up 5, left 2, up 11,
    right 14), with the ledge and the wall stopping two of the legs so the
    alignment cannot drift — then inside to the clerk's counter and A, which
    opens the buy menu (`Mart_EventScript` → `StartMenuBuy`)."""
    return [
        "load " + str(work / "states" / "viridian.ss1"),
        "wait 30",
        "hold UP 96", "wait 30",          # the ledge stops the walk at row 31
        "hold LEFT 40", "wait 30",        # the wall stops it at column 21
        "hold UP 176", "wait 30",         # 11 tiles: row 31 -> row 20
        # east to the map's edge (column 41), then back five tiles: the wall
        # makes this column exact whatever the walk above drifted by.
        "hold RIGHT 400", "wait 30",
        "hold LEFT 80", "wait 30",        # (41, 20) -> (36, 20)
        "hold B 4", "wait 30",            # close any box the walk opened
        f"shot {shots / 'setup_mart_door.png'}",
        "hold B 4", "wait 20",
        "hold UP 32", "wait 240",         # one step onto the door mat -> inside
        f"shot {shots / 'setup_mart_inside.png'}",
        # The first visit opens with the parcel scene (`ViridianCity_Mart_
        # EventScript_Clerk` hands over OAK'S PARCEL once): page it out, then
        # walk to the counter and press A again for the buy menu.
        *[x for _ in range(20) for x in ("hold A 4", "wait 60")],
        "wait 120",
        *[x for _ in range(10) for x in ("hold A 4", "wait 90")],
        "wait 120",
        # To the aisle tile under the clerk (2, 3): the port's playthrough
        # opens the same menu from (2, 5). The scene's own movement leaves the
        # player somewhere in the shop, so every leg is referenced to a wall —
        # down to the bottom wall (row 7), up two rows, left to the west wall
        # (column 0), right two — which lands the column exactly.
        "hold DOWN 64", "wait 20",        # the bottom wall
        "hold UP 32", "wait 20",          # -> row 5
        "hold LEFT 96", "wait 20",        # -> column 0
        "hold RIGHT 32", "wait 20",       # -> column 2
        "hold UP 16", "wait 20",          # face the counter
        # the scene's lines are long and its walk owns the frames: keep
        # pressing with generous waits, then let the buy menu settle.
        *[x for _ in range(24) for x in ("hold A 4", "wait 150")],
        "wait 300",
        "hold A 4", "wait 300",
        f"shot {shots / 'setup_shop.png'}",
        "save " + str(work / "states" / "shop.ss1"),
    ]


def rom_setup_pewter_shop_lines(work, shots):
    """The Poké Mart *counter* — the first real shop menu (M635).

    Viridian's clerk stops selling once the parcel scene has run (M634), so the
    buy menu lives in Pewter City's Mart. The drive reuses M634's tuned walk to
    the Viridian Mart's door and stamps *that* door for Pewter City instead
    (`MAP_PEWTER_CITY` = (2 | (3 << 8)), landing on the boulevard at (24, 32)),
    then walks up to the Mart's sidewalk (28, 19) and in to the aisle tile
    under the clerk (2, 5) — every leg referenced to a wall or a straight run,
    the same way M634 tuned the inside walk."""
    return [
        "load " + str(work / "states" / "viridian.ss1"),
        "wait 30",
        "hold UP 96", "wait 30",          # the ledge stops the walk at row 31
        "hold LEFT 40", "wait 30",        # the wall stops it at column 21
        "hold UP 176", "wait 30",         # 11 tiles: row 31 -> row 20
        "hold RIGHT 400", "wait 30",      # east to the wall
        "hold LEFT 80", "wait 30",        # back five tiles
        "hold B 4", "wait 30",
        # Land *on the Mart's sidewalk* (28, 20) — the stamp chooses the tile,
        # so no city walk is needed: one step up is the door (28, 18), whose
        # own warp record is ignored because ours is stamped over it.
        "stamp_warp up 48 3 2 28 20",
        "wait 300",
        f"shot {shots / 'setup_pewter.png'}",
        "hold UP 32", "wait 30",          # -> (28, 19), the sidewalk
        "hold UP 40", "wait 300",         # -> the door (28, 18)
        f"shot {shots / 'setup_pewter_mart.png'}",
        # inside: down to the south wall, up two rows, left to the west wall,
        # right two -> the aisle under the clerk (2, 3)
        "hold DOWN 96", "wait 20",
        "hold UP 32", "wait 20",
        "hold LEFT 96", "wait 20",
        "hold RIGHT 32", "wait 20",
        "hold UP 16", "wait 20",
        "hold A 4", "wait 300",
        f"shot {shots / 'setup_shop.png'}",
        "save " + str(work / "states" / "shop.ss1"),
    ]


def rom_battle_scene_lines(state, png, png_stability):
    """Battle scene script: walk into the rival's sight/step trigger, page
    the rival-battle cut-scene and stop on the action menu.

    The stopping point is the 39th tap at this cadence (88 frames apart) —
    the tap that lands after Oak's last tutorial line closes the box and
    lets the menu come up; the next tap would open the FIGHT list. The
    cadence and the count are what the drive was converged on (see
    docs/regression-m381/): each tap is a separate 4-frame press so a
    typewriter line and a page turn are distinct presses, exactly like a
    player reading the boxes.
    """
    return [
        "load " + str(state),
        "wait 30",
        "hold DOWN 32", "wait 30",   # (10,5) -> (10,7), the desk row
        "hold LEFT 64", "wait 30",   # -> (6,7), the rival's column
        "hold DOWN 16", "wait 90",   # -> (6,8): the battle trigger tile
        *[x for _ in range(39) for x in ("hold A 4", "wait 84")],
        "wait 60",
        "shot " + str(png),
        # The action menu holds until input, so a second shot 30 frames
        # later must be identical — a desynced drive lands in an animation.
        "wait 30",
        "shot " + str(png_stability),
    ]


def rom_move_anim_sting_scene_lines(state, png, anim_frame):
    """M857's Poison Sting frame: the move-list drive with the party's first
    move patched to POISON STING (`set_move` — the ROM savestate's Charmander
    knows SCRATCH/GROWL only), then the A that picks it and the wait that
    lands on the animation's own frame `anim_frame`.

    The animation's first script frame sits 137 frames after the press begins
    (the probe that also read the needle's own `data[0]`; SCRATCH's is 115,
    and five more letters of message cost twenty frames), and the emulator's
    framebuffer trails its own frame counter by one — the wait that lands on
    the state the port calls `anim.frame == N` is `133 + N` (SCRATCH's scene
    pairs `110 + N` with the same counter off its 115-frame offset)."""
    lines = rom_moves_scene_lines(state, png, png)[:-4]
    # The patch has to come *after* the state load (a savestate restores the
    # party) and *before* the battle starts (the engine copies the party into
    # gBattleMons once, when the battle begins — the move list reads that).
    return lines[:1] + ["set_move 0 40 35"] + lines[1:] + [
        "hold A 4",                  # pick the first move (POISON STING)
        f"wait {MOVE_ANIM3_PRESS_OFFSET + anim_frame}",
        "shot " + str(png),
    ]


def rom_move_anim_watergun_scene_lines(state, png, anim_frame):
    """M866's Water Gun frame: the move-list drive with the party's first move
    patched to WATER GUN (`set_move 0 55 25` — the ROM savestate's Charmander
    knows SCRATCH/GROWL only), then the A that picks it and the wait that
    lands on the animation's own frame `anim_frame`.

    The animation's first script frame sits 119 frames after the press (the
    probe's own `gAnimScriptActive` counter, drained with M857_MOVE=55); the
    wait is `PRESS_OFFSET + anim_frame` like the other two move scenes (the
    `shot` command's own frame is the -1 the offsets already carry)."""
    lines = rom_moves_scene_lines(state, png, png)[:-4]
    # The patch has to come *after* the state load (a savestate restores the
    # party) and *before* the battle starts (the engine copies the party into
    # gBattleMons once, when the battle begins — the move list reads that).
    return lines[:1] + ["set_move 0 55 25"] + lines[1:] + [
        "hold A 4",                  # pick the first move (WATER GUN)
        f"wait {MOVE_ANIM4_PRESS_OFFSET + anim_frame}",
        "shot " + str(png),
    ]


def rom_move_anim_jumpkick_scene_lines(state, png, anim_frame):
    """M870's Jump Kick frame: the same move-list drive with the party's first
    move patched to JUMP KICK (`set_move 0 26 25`), then the A that picks it
    and the wait that lands on the animation's own frame `anim_frame`.

    The animation's first script frame sits 119 frames after the press (the
    probe's own `gAnimScriptActive` counter, drained with `M857_MOVE=26`); the
    wait is `PRESS_OFFSET + anim_frame` like the other three move scenes."""
    lines = rom_moves_scene_lines(state, png, png)[:-4]
    # The patch has to come *after* the state load (a savestate restores the
    # party) and *before* the battle starts (the engine copies the party into
    # gBattleMons once, when the battle begins — the move list reads that).
    return lines[:1] + ["set_move 0 26 25"] + lines[1:] + [
        "hold A 4",                  # pick the first move (JUMP KICK)
        f"wait {MOVE_ANIM5_PRESS_OFFSET + anim_frame}",
        "shot " + str(png),
    ]


def rom_move_anim_stringshot_scene_lines(state, png, anim_frame):
    """M875's String Shot frame: the same move-list drive with the party's
    first move patched to STRING SHOT (`set_move 0 81 40`), then the A that
    picks it and the wait that lands on the animation's own frame
    `anim_frame`.

    The animation's first script frame sits 127 frames after the press (the
    probe's own `gAnimScriptActive` counter, drained with `M857_MOVE=81`); the
    wait is `PRESS_OFFSET + anim_frame` like the other four move scenes."""
    lines = rom_moves_scene_lines(state, png, png)[:-4]
    # The patch has to come *after* the state load (a savestate restores the
    # party) and *before* the battle starts (the engine copies the party into
    # gBattleMons once, when the battle begins — the move list reads that).
    return lines[:1] + ["set_move 0 81 40"] + lines[1:] + [
        "hold A 4",                  # pick the first move (STRING SHOT)
        f"wait {MOVE_ANIM6_PRESS_OFFSET + anim_frame}",
        "shot " + str(png),
    ]


def rom_move_anim_earthquake_scene_lines(state, png, anim_frame,
                                         press_offset=MOVE_ANIM7_PRESS_OFFSET):
    """M881's Earthquake frames: the same move-list drive with the party's first
    move patched to EARTHQUAKE (`set_move 0 89 25`), the A that picks it, and
    the wait that lands on the animation's own frame `anim_frame` — the first
    terrain write's stretch, where `gBattle_BG3_X` sits at +13.

    The animation's first script frame sits 127 frames after the press (the
    probe's own `gAnimScriptActive` counter, drained with `M857_MOVE=89`); the
    wait is `PRESS_OFFSET + anim_frame` like the other move scenes."""
    lines = rom_moves_scene_lines(state, png, png)[:-4]
    # The patch has to come *after* the state load (a savestate restores the
    # party) and *before* the battle starts (the engine copies the party into
    # gBattleMons once, when the battle begins — the move list reads that).
    return lines[:1] + ["set_move 0 89 25"] + lines[1:] + [
        "hold A 4",                  # pick the first move (EARTHQUAKE)
        f"wait {press_offset + anim_frame}",
        "shot " + str(png),
    ]


def rom_move_anim_fissure_scene_lines(state, png, anim_frame,
                                      pre_frames=MOVE_ANIM9_PRE_FRAMES):
    """M882's Fissure frame: the same move-list drive with slot 0 patched to
    FISSURE (`set_move 0 90 10`), the A that picks it, and the wait that lands
    on the shake's first write with the foe's half up.

    `pre_frames` idle frames sit right after the state load: Fissure is an OHKO
    move whose `Cmd_tryKO` roll decides whether `attackanimation` runs at all
    (src/battle_script_commands.c:7104-7158, accuracy 30 + level difference),
    and the roll depends on where the drive's `Random()` stream stands.  Three
    frames is what the probe needed for the KO half
    (`tools/mgba/stinger_probe.lua` with the same knob; see the MOVE_ANIM9_*
    constants)."""
    lines = rom_moves_scene_lines(state, png, png)[:-4]
    return lines[:1] + [
        f"wait {pre_frames}",
        "set_move 0 90 10",
    ] + lines[1:] + [
        "hold A 4",                  # pick the first move (FISSURE)
        f"wait {MOVE_ANIM9_PRESS_OFFSET + anim_frame}",
        "shot " + str(png),
    ]


def rom_pc_item_scene_lines(state, png):
    """M883's item-storage screen: the bedroom savestate walked to the PC at
    (1,1) and paged through its own chain (see the PC_ITEM_* constants).  The
    two walks end on the room's west wall and the row-1 wall, so their lengths
    cannot drift; the shot waits out the item screen's own fade-in."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold LEFT 200", "wait 30",   # the west wall stops it at column 1
        "hold UP 200", "wait 30",     # up to row 2, facing the PC at (1,1)
        *[
            x
            for _ in range(PC_ITEM_A_PRESSES)
            for x in ("hold A 4", f"wait {PC_ITEM_A_GAP}")
        ],
        "wait 30",
        "shot " + str(png),
    ]


def rom_pc_pokemon_storage_scene_lines(state, png):
    """M886/M887's POKéMON STORAGE screen: the `viridian_box.ss1` state (the
    Viridian savestate with the lab starter copied into box 0 slot 0) walked to
    the Pokémon-Center counter, up to (11, 2) facing the terminal and paged
    through the M884 probe's A-press chain — six presses, which is where the
    box screen appears; the seventh would open the slot menu under the cursor
    now that the slot is not empty.  One RIGHT then moves the hand off that
    slot onto the empty one beside it, which is also what keeps the PKMN DATA
    panel in its 「no display mon」 state (with the cursor *on* a mon the panel
    swaps to that mon's own copy — a neighbour this scene does not model).
    Each press waits 200 frames — well past the screen's own fade and the
    cursor's slide — and the shot then waits out nothing else: the two animated
    pieces (the drifting BG3 plane and the bouncing hand) never settle, so the
    comparison docks their phases (ANIMATED_SCENES)."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold UP 96", "wait 30",
        "hold LEFT 40", "wait 30",
        "hold UP 64", "wait 30",
        "hold RIGHT 400", "wait 30",
        "hold LEFT 240", "wait 30",
        "hold B 4", "wait 30",
        "hold UP 32", "wait 240",
        "wait 60",
        "hold UP 64", "wait 60",     # the counter, (7,4)
        "hold RIGHT 64", "wait 20",  # -> (11,4)
        "hold UP 32", "wait 20",     # -> (11,2)
        "hold UP 8", "wait 20",      # face the terminal (blocked above)
        *[
            x
            for _ in range(PC_STORAGE_A_PRESSES)
            for x in ("hold A 4", f"wait {PC_STORAGE_A_GAP}")
        ],
        "wait 120",
        "shot " + str(png),
    ]


def rom_pc_storage_empty_scene_lines(state, png):
    """M886's screen as a scene of its own (M888): the plain `viridian.ss1`
    box, seven A presses deep — the box is empty, so the seventh press (which
    on `pc_pokemon_storage` would open the slot menu, and does not exist here)
    is harmless, and the cursor sits on an empty slot: the PKMN DATA panel
    keeps its 「no display mon」 half and none of the display-mon pieces are up.
    Only the plane and the hand animate here."""
    lines = rom_pc_pokemon_storage_scene_lines(state, png)
    # `rom_pc_pokemon_storage_scene_lines` presses six times; the empty box
    # wants the M884 probe's own seventh (a no-op on an empty slot).
    lines = lines[:-2] + ["hold A 4", f"wait {PC_STORAGE_A_GAP}"] + lines[-2:]
    return lines


def rom_pc_storage_menu_scene_lines(state, png, deposit=False):
    """M889's storage *root* menu — the screen `Task_PCMainMenu` puts up.

    The same `viridian.ss1` walk the three storage scenes drive (the Center's
    counter, then up to the terminal at (11, 2) facing it), but stopped five A
    presses in: after the boot line, "Which PC should be accessed?", "Accessed
    someone's PC." and "POKéMON Storage System opened." the ROM opens the five
    rows over the map — the sixth press is the one that enters the boxes.

    `PC_MENU_PRE_WAIT` idle frames sit between the walk and the first A: they
    land on a settled look-around pose for the corner boy, which `lockall`
    freezes at that press (which pose it is, is the ROM's own draw — see the
    constant's note).  `deposit` adds the one DOWN that moves
    the cursor to DEPOSIT POKéMON — and with it the message box's own line —
    which is the second thing the scene gates."""
    lines = [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold UP 96", "wait 30",
        "hold LEFT 40", "wait 30",
        "hold UP 64", "wait 30",
        "hold RIGHT 400", "wait 30",
        "hold LEFT 240", "wait 30",
        "hold B 4", "wait 30",
        "hold UP 32", "wait 240",
        "wait 60",
        "hold UP 64", "wait 60",     # the counter, (7,4)
        "hold RIGHT 64", "wait 20",  # -> (11,4)
        "hold UP 32", "wait 20",     # -> (11,2)
        "hold UP 8", "wait 20",      # face the terminal (blocked above)
        f"wait {PC_MENU_PRE_WAIT}",
        *[
            x
            for _ in range(PC_MENU_A_PRESSES)
            for x in ("hold A 4", f"wait {PC_MENU_A_GAP}")
        ],
    ]
    if deposit:
        lines += ["hold DOWN 4", "wait 60"]
    lines += ["wait 30", "shot " + str(png)]
    return lines


def _pc_terminal_walk_lines(state):
    """The walk every field-terminal scene shares: the Viridian savestate into
    the Pokémon Center, to the terminal at (11, 2) facing it, then
    `PC_MENU_PRE_WAIT` idle frames that land on a settled look-around pose for
    the corner boy (`lockall` freezes it at the first A; which pose it is is
    the ROM's own `Random()` draw)."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold UP 96", "wait 30",
        "hold LEFT 40", "wait 30",
        "hold UP 64", "wait 30",
        "hold RIGHT 400", "wait 30",
        "hold LEFT 240", "wait 30",
        "hold B 4", "wait 30",
        "hold UP 32", "wait 240",
        "wait 60",
        "hold UP 64", "wait 60",     # the counter, (7,4)
        "hold RIGHT 64", "wait 20",  # -> (11,4)
        "hold UP 32", "wait 20",     # -> (11,2)
        "hold UP 8", "wait 20",      # face the terminal (blocked above)
        f"wait {PC_MENU_PRE_WAIT}",
    ]


def rom_pc_boot_scene_lines(state, png):
    """M891's boot line: the chain's very first page, one A press deep.

    `EventScript_PC` (data/scripts/pc.inc:1-12) ends its opening with
    `msgbox Text_BootedUpPC` — `Std_MsgboxDefault`, i.e. shown, typed out,
    then `waitbuttonpress` — so the screen the A lands on is the field's
    message box with "PLAYER" booted up the PC." and nothing else (the M884
    probe's own `p2a`)."""
    return _pc_terminal_walk_lines(state) + [
        "hold A 4", f"wait {PC_MENU_A_GAP}",
        "wait 30",
        "shot " + str(png),
    ]


def rom_pc_selector_scene_lines(state, png):
    """M890's "Which PC should be accessed?" selector: the same Viridian
    Center walk the storage scenes drive, stopped **two** A presses in — the
    first is the terminal's own boot (`AnimatePcTurnOn` + SE_PC_ON + the boot
    line), the second closes that box and lets `EventScript_PCMainMenu` put
    the selector up (`CreatePCMenu`), with "Which PC should be accessed?" in
    the message box under it.  The savestate's flags are the row count: no
    POKéDEX, no game-clear, `FLAG_SYS_NOT_SOMEONES_PC` clear, so three rows
    (SOMEONE'S PC / PLAYER's PC / LOG OFF).

    `PC_MENU_PRE_WAIT` lands on a settled corner-boy look-around pose exactly
    as the storage scenes' drives do (`lockall` freezes it at the first A)."""
    return _pc_terminal_walk_lines(state) + [
        *[
            x
            for _ in range(PC_SELECT_A_PRESSES)
            for x in ("hold A 4", f"wait {PC_MENU_A_GAP}")
        ],
        "wait 30",
        "shot " + str(png),
    ]


def rom_use_potion_scene_lines(state, png):
    """M868's in-battle item chain: the battle drive (the cut-scene paged to
    the action menu) plus the fixtures, then RIGHT into BAG, the row's A menu
    ("SUPER POTION is selected." over USE/CANCEL), USE, the party screen (the
    tutorial's Oak voiceover is *first* there — `EnterPartyFromItemMenuInBattle`
    sets `FIRST_BATTLE_MSG_FLAG_PARTY_MENU` after it, so this is a one-time
    page), the pick, and the heal: the box's HP crawls a point a frame and the
    restored-HP line follows.  The shot waits both out, on the state the line
    parks in (`{PAUSE_UNTIL_PRESS}`)."""
    lines = rom_battle_scene_lines(state, png, png)[:-4]
    # Fixtures come after the state load (a savestate restores the party and
    # the bag) and before the battle starts (the engine copies the party into
    # gBattleMons once, when the battle begins).
    return lines[:1] + [
        f"bag_item {MOVE_ITEM_ID} 5",
        f"set_hp 0 {MOVE_ITEM_HP}",
    ] + lines[1:] + [
        "hold RIGHT 4", "wait 30",        # the action menu: FIGHT -> BAG
        "hold A 4", "wait 90",            # the bag page
        "hold A 4", "wait 40",            # the row's menu (USE / CANCEL)
        "hold A 4", "wait 150",           # USE -> the party screen + voiceover
        *[x for _ in range(MOVE_ITEM_VOICEOVER_TAPS)
          for x in ("hold A 4", "wait 120")],
        "hold A 4",                       # the pick (the mon's own row)
        "wait 60",                        # the crawl (1 HP a frame) + typing
        f"wait {MOVE_ITEM_SETTLE}",
        "shot " + str(png),
    ]


def rom_move_anim_pound_scene_lines(state, png, anim_frame):
    """M1017's POUND frame: the move-list drive with the party's first move
    patched to POUND (`set_move 0 1 35` — the ROM savestate's Charmander knows
    SCRATCH/GROWL only, the same fixture Poison Sting's scene uses), then the A
    that picks it and the wait that lands on the animation's own frame
    `anim_frame` (its start is 103 frames after the press begins — M1017 §2.2)."""
    lines = rom_moves_scene_lines(state, png, png)[:-4]
    # The patch goes after the state load and before the battle starts, like
    # the other move scenes' fixtures.
    return lines[:1] + ["set_move 0 1 35"] + lines[1:] + [
        "hold A 4",                  # pick the first move (POUND)
        f"wait {MOVE_ANIM10_PRESS_OFFSET + anim_frame}",
        "shot " + str(png),
    ]


def rom_move_anim_growl_scene_lines(state, png, anim_frame):
    """The move-list drive plus a RIGHT (the list's second entry, GROWL) and
    the A that picks it, then the wait that lands on the animation's own
    frame `anim_frame` (its start is 107 frames after the press begins,
    measured on this state — see rom_move_anim_scene_lines)."""
    lines = rom_moves_scene_lines(state, png, png)[:-4]
    return lines + [
        "hold RIGHT 4",
        "wait 20",
        "hold A 4",
        f"wait {MOVE_ANIM2_PRESS_OFFSET + anim_frame}",
        "shot " + str(png),
    ]


def rom_move_anim_scene_lines(state, png, anim_frame):
    """A *move animation frame* (M583): the move-list drive plus the A that
    picks SCRATCH, then a wait that lands on the animation's own frame
    `anim_frame`.

    The ROM starts the battle-anim script (`gAnimScriptActive`, EWRAM
    `0x02037EE1`) 115 frames after the move-select press begins — measured
    once with a dev-time probe on this very state (docs/regression-m583) —
    and runs SCRATCH's script for 29 frames. `shot` advances one frame before
    it screenshots, so `wait 110 + N` puts the shot on the animation's frame
    N. The action menu stays on screen while the attack animation plays on
    the ROM (the FIGHT window is dismissed by the message task that follows
    it); our own frame is the same animation frame, whatever its own UI is
    doing — that difference is part of what the scene measures."""
    lines = rom_moves_scene_lines(state, png, png)  # the drive; shots dropped
    # The 110 is measured, not inherited: at 1-frame resolution the slash
    # sprite first shows at press+120 and lives 20 frames (five art frames of
    # four ticks), and the shot at press+127 is at its best alignment with the
    # port (191 px). 109 costs 196 px and 111 costs 807 px — one frame is a
    # whole art frame here, so the knob is not free to move.
    return lines[:-4] + [
        "hold A 4",                  # pick the first move (SCRATCH)
        f"wait {110 + anim_frame}",
        "shot " + str(png),
    ]


def rom_battle_intro_scene_lines(state, png, png_stability):
    """The battle's opening frame: same walk as the action-menu scene, but the
    taps stop while the greeting is on screen.

    The ROM's tray appears 834 frames after the walk-in (the drive's own frame
    numbers, docs/regression-m415) and the greeting types out over the next
    ~136 frames. Nine taps (792 frames) plus the waits land at the tray's age
    ~120 — the pictures settled, the tray up, the greeting fully typed.
    """
    return [
        "load " + str(state),
        "wait 30",
        "hold DOWN 32", "wait 30",
        "hold LEFT 64", "wait 30",
        "hold DOWN 16", "wait 90",
        *[x for _ in range(9) for x in ("hold A 4", "wait 84")],
        "wait 42",                   # -> 834 frames: the tray appears
        "wait 120",                  # -> the tray's age 120: the greeting is typed
        "shot " + str(png),
        "wait 30",
        "shot " + str(png_stability),
    ]


def rom_sendout_scene_lines(state, png, png_stability):
    """The send-out frame: twelve intro taps (the greeting, the foe's send-out
    and "Go! CHARMANDER!"), then the throw's own timeline.

    The drive's frames were mapped one-to-one against the 1-frame capture in
    docs/regression-m420: the trainer's slide-out starts at that run's frame
    21712, so t=110 — the mon coloured, the healthbox done sliding, the fade
    not yet started — is frame 21822, which is 261 frames past the twelfth
    tap's wait.
    """
    return [
        "load " + str(state),
        "wait 30",
        "hold DOWN 32", "wait 30",
        "hold LEFT 64", "wait 30",
        "hold DOWN 16", "wait 90",
        *[x for _ in range(12) for x in ("hold A 4", "wait 84")],
        "wait 261",
        "shot " + str(png),
        "wait 30",
        "shot " + str(png_stability),
    ]


def rom_battle_throw_scene_lines(state, shots):
    """M914/M917: the player's whole send-out, one frame at a time.

    The prologue is `rom_sendout_scene_lines`'s (twelve A's: the greeting, the
    foe's throw and "Go! CHARMANDER!"), and the send-out's own t=0 is absolute
    frame **21703** — `SCENE_THROW_ROM_WAIT` = 143 past the prologue's own
    21560. M921 re-derived that anchor from the ROM's *own* frames (M914's 179 /
    21740 was a two-frame lead: it put the scene's first shot on t=36), and
    every frame measured against the port since agrees on it (`rom_f00 ==
    ours_f00`, pixel-exact) — see docs/regression-m921 §2. M1005 kept the grid
    and moved the window's start from t=34 to t=0 (`SCENE_THROW_FIRST`), so the
    `wait` is the constant plus that start.
    """
    return [
        "load " + str(state),
        "wait 30",
        "hold DOWN 32", "wait 30",
        "hold LEFT 64", "wait 30",
        "hold DOWN 16", "wait 90",
        *[x for _ in range(12) for x in ("hold A 4", "wait 84")],
        f"wait {SCENE_THROW_ROM_WAIT + SCENE_THROW_FIRST}",
        *["shot " + str(shots / f"rom_battle_throw_f{i:02d}.png")
          for i in range(SCENE_THROW_FRAMES)],
    ]


def rom_battle_turn_scene_lines(state, shots):
    """M1009：第一场战斗的**一个回合**里逐帧对齐的那一段（招式动画的可见画面）。

    驱动与 `rom_moves_scene_lines` 同一条（39 个 A 拍走到行动菜单 + 一个 A 开招式表），
    再 `hold A 4` 选第一招 SCRATCH —— 那 4 帧就是"选招那一拍"。之后 `wait 115` 让
    ROM 把 "CHARMANDER used\\nSCRATCH!" 打完（23 字 × 4 帧 + 换行的 3 帧 = 95 帧，
    外加箱子落位与 `pause`），窗口第一帧落在**动画第一张画了东西的画面**上
    （量出来的：`/tmp/m1009/analysis/hashmap.txt` 里 rom f115 == port anim 第 5 帧）。
    `SCENE_TURN_FRAMES` 张逐帧 shot 就是动画的可见画面（M1009 是 20 张 = rom
    f115..f134；M1023 起 23 张 = rom f115..f137，把 `Cmd_end` 的 `monbg` 副本闸
    多出来的那三拍也比上；M1036 起 24 张 = rom f115..f138，末帧是计数闸门补丁
    补出来的那一帧 —— 真机自己的动画就是 29 帧）。"""
    return [
        "load " + str(state),
        "wait 30",
        "hold DOWN 32", "wait 30",
        "hold LEFT 64", "wait 30",
        "hold DOWN 16", "wait 90",
        *[x for _ in range(39) for x in ("hold A 4", "wait 84")],
        "wait 60",
        "hold A 4", "wait 90",      # FIGHT -> the move list
        "hold A 4",                 # pick the first move (SCRATCH)
        f"wait {SCENE_TURN_ROM_WAIT}",
        *["shot " + str(shots / f"rom_battle_turn_f{i:02d}.png")
          for i in range(SCENE_TURN_FRAMES)],
    ]


def rom_battle_oak_page_scene_lines(state, shots):
    """M1014：第一场战斗的大木教程页（`gText_InflictingDamageIsKey`）的前 40 帧。

    驱动与 `rom_battle_turn_scene_lines` 完全同一条（39 个 A 拍 → 行动菜单 → A 开
    招式表 → `hold A 4` 选 SCRATCH），之后 `wait SCENE_OAK_ROM_WAIT`(224) —— 那一
    帧上场地窗换上来、这页的第一个字 "O" 一起落（`/tmp/m1014/analysis/
    rom_oak_typing.txt`：f224 = 换窗 + 第 1 个字，f228 = 第 2 个……每字 4 帧、
    换行多 3 帧）。窗口 40 帧收在第一个字之后第 40 帧 —— ROM 的等待箭头（f460 起）
    与端口这一版还没画它的那一段都在窗口之外。"""
    return [
        "load " + str(state),
        "wait 30",
        "hold DOWN 32", "wait 30",
        "hold LEFT 64", "wait 30",
        "hold DOWN 16", "wait 90",
        *[x for _ in range(39) for x in ("hold A 4", "wait 84")],
        "wait 60",
        "hold A 4", "wait 90",      # FIGHT -> the move list
        "hold A 4",                 # pick the first move (SCRATCH)
        f"wait {SCENE_OAK_ROM_WAIT}",
        *["shot " + str(shots / f"rom_battle_oak_page_f{i:02d}.png")
          for i in range(SCENE_OAK_FRAMES)],
    ]


def rom_battle_transition_scene_lines(state, shots):
    """M1006：1 号道路这次野生遇敌的**整条切换**，一帧一张 shot。

    `route1_grass.ss1` 是 M996 的那张存盘（玩家在 (12,7) 的草里、朝南）。按
    DOWN 已经走完（savestate 就取在站住那一帧上），这里按 **RIGHT**：8 帧
    `PlayerTurnInPlace` 的 beat、四次 16 帧的步子走进 (16,7)，第 72 帧落步 ——
    第 75 帧那一帧上遇到野生（`Random()` 在固定存盘 + 固定输入带下确定），
    切换从第 76 帧起（`Task_Intro` 的第一次灰闪）。

    窗口因此是 f76..f158（83 帧 = 32 帧灰闪 + 51 帧 body），`press RIGHT` 之后
    `SCENE_TRANS_ROM_WAIT` 帧再开始逐帧 shot。相位是量出来的：端口侧的
    `enc.frame == 1` 那一帧与这里的 f76 逐字节相同（第 1 张 shot 对第 1 张
    capture），见 docs/regression-m1006 §1。"""
    return [
        "load " + str(state),
        "wait 30",
        "press RIGHT",
        f"wait {SCENE_TRANS_ROM_WAIT}",
        *["shot " + str(shots / f"rom_battle_transition_f{i:02d}.png")
          for i in range(SCENE_TRANS_FRAMES)],
        "release RIGHT",
    ]


def rom_battle_transition_slice_scene_lines(state, shots):
    """M1012：同一场 1 号道路野生遇敌，队伍里有一只 **L10** 的怪 ——
    `sBattleTransitionTable_Wild[NORMAL]` 的 **row[0] = `B_TRANSITION_SLICE`**。

    驱动与 `rom_battle_transition_scene_lines` 一模一样（同一张地图、同一个
    起点、同一条 RIGHT 走路、同样 `SCENE_TRANS_ROM_WAIT` 帧到第一帧灰闪）：
    两侧的存盘只差 `gPlayerParty[0]`，走路与遇敌帧因此完全相同（实测第 75 帧
    建 `Task_BattleTransition`），换的只是 ROM 自己挑出来的 `data[1]`：9（空队伍
    ⇒ row[1] `WhiteBarsFade`）→ **8**（row[0] `Slice`）。这一场就是"正常练度
    下真的走 Slice"的证据，也是 `Slice` 那条 body 的逐帧窗口。"""
    return [
        "load " + str(state),
        "wait 30",
        "press RIGHT",
        f"wait {SCENE_TRANS_ROM_WAIT}",
        *["shot " + str(shots / f"rom_battle_transition_slice_f{i:02d}.png")
          for i in range(SCENE_TRANS_SLICE_FRAMES)],
        "release RIGHT",
    ]


def rom_trainer_transition_scene_lines(state, shots):
    """M1007：研究所那场对手战的**整条训练家战开场**，一帧一张 shot。

    `battle_oaks_lab_rival.ss1` 是 `rom_setup_battle` 那条链（Oak 拦路 → 研究所
    → 拿 CHARMANDER → 对手拿 SQUIRTLE）跑出来的存盘：玩家站在 (10,5)。这里的
    驱动与 `battle_intro` 同一条 —— `wait 30` 之后 Down 2 / Left 4 / Down 1 走
    到触发行 (6,8)（`VAR_MAP_SCENE_…_LAB` = 3 的 Mid 触发），再用 A 把那条链的
    box 逐个拍过去：**前 5 个 tap** 是 `hold A 4` + `wait 84`，第 6 个 tap 的 A
    按下之后 2 帧就是 `Task_Intro` 的**第一帧灰闪**（量出来的：窗口第一帧 = drive
    的第 735 帧，`/tmp/m1007/rom/scan1` 的逐帧扫描）。

    窗口因此是 109 帧 = 32 帧灰闪 + 链条交接帧 + `Task_AngledWipes` 的 76 帧；
    端口侧同一张画起逐帧 capture（相位见 docs/regression-m1007 §1）。"""
    return [
        "load " + str(state),
        "wait 30",
        "hold DOWN 32", "wait 30",      # (10,5) -> (10,7)
        "hold LEFT 64", "wait 30",      # -> (6,7)
        "hold DOWN 16", "wait 90",      # -> (6,8): the Mid trigger row
        *[x for _ in range(SCENE_TRAINER_TRANS_TAPS)
          for x in ("hold A 4", "wait 84")],
        "press A", "wait 2", "release A",
        *["shot " + str(shots / f"rom_battle_transition_trainer_f{i:02d}.png")
          for i in range(SCENE_TRAINER_TRANS_FRAMES)],
    ]


def rom_menu_scene_lines(state, png, png_stability):
    """START-menu scene: the bedroom savestate with the menu paged open.

    The menu slides in over ~16 frames, so the capture waits it out and takes
    a second frame 30 later — an unlocked (animating) menu would show up as a
    non-zero stability diff.
    """
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold START 4", "wait 90",
        # The savestate's cursor starts on BAG and the drive below ends on
        # OPTION (measured off its frame); ours walks to the top first so the
        # same row is reached without depending on the start position.
        *[x for _ in range(8) for x in ("hold DOWN 4", "wait 20")],
        "shot " + str(png),
        "wait 30",
        "shot " + str(png_stability),
    ]


def rom_option_menu_scene_lines(state, png, png_stability):
    """OPTION scene: the bedroom savestate's START menu walks down to OPTION
    (the savestate's own cursor sits on BAG) and opens it.

    The screen fades in from black on entry (`BeginNormalPaletteFade(PALETTES_
    ALL, 0, 0x10, 0, RGB_BLACK)`, src/option_menu.c:369), so the capture waits
    it out and takes a second frame 30 later — the settled screen draws
    nothing per frame, so any diff there is a real one.
    """
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold START 4", "wait 90",
        *[x for _ in range(3) for x in ("hold DOWN 4", "wait 20")],
        "hold A 4", "wait 180",
        "shot " + str(png),
        "wait 30",
        "shot " + str(png_stability),
    ]


def rom_option_menu_fade_scene_lines(state, png):
    """OPTION screen mid-fade: the screen opens from black
    (`BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, RGB_BLACK)`,
    src/option_menu.c:369) and steps `gPaletteFade.y` down by two a frame.

    The ROM's own numbering here is measured (docs/regression-m640): the
    fade-in starts ~48 frames after the press (the previous screen fades out
    and the option menu loads its BGs and palettes first), then walks
    y = 14, 12, 10, 8, 6, 4, 2, 0 one step a frame. This scene takes the
    y = 8 frame — `hold A 4` plus 52 frames. The port enters the screen on
    the press frame itself, so its side steps five frames.
    """
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold START 4", "wait 90",
        *[x for _ in range(3) for x in ("hold DOWN 4", "wait 20")],
        "hold A 4",
        "wait 52",
        "shot " + str(png),
    ]


def rom_pokecenter_scene_lines(state, png, png_stability):
    """The Poké Center's counter, standing where the nurse is talked to.

    From the Viridian savestate the drive walks the city's main road to the
    Center's door (26, 26) the same way the Mart scene does — every leg ends
    on an obstacle so the alignment cannot drift — steps onto the door mat,
    and walks up to (7, 4) facing the counter. Nothing on this screen moves
    (the nurse and the two visitors stand), so the second shot is a plain
    stability check.
    """
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold UP 96", "wait 30",      # the ledge stops the walk at row 31
        "hold LEFT 40", "wait 30",    # the wall stops it at column 22
        "hold UP 64", "wait 30",      # 4 tiles: row 31 -> row 27
        "hold RIGHT 400", "wait 30",  # east to the map's edge (column 41)
        "hold LEFT 240", "wait 30",   # 15 tiles back: (41, 27) -> (26, 27)
        "hold B 4", "wait 30",        # close any box the walk opened
        "hold UP 32", "wait 240",     # onto the door mat -> inside, (7, 8)
        "wait 60",
        "hold UP 64", "wait 60",      # (7, 8) -> (7, 4), facing the counter
        "shot " + str(png),
        "wait 30",
        "shot " + str(png_stability),
    ]


def rom_bag_scene_lines(state, png, png_stability):
    """Bag scene: the bedroom savestate with the BAG page open (the savestate's
    start-menu cursor already sits on BAG, so START then A gets there)."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold START 4", "wait 90",
        "hold A 4", "wait 120",
        "shot " + str(png),
        "wait 30",
        "shot " + str(png_stability),
    ]


def rom_field_dialogue_scene_lines(state, png):
    """The field message box (M593): the 1F savestate walked around the table
    to face the TV at (6,2) — UP to row 3, LEFT to column 6, UP onto the
    screen's tile — one A, and 400 frames for the page to type out. The
    capture is the printer's `\\l` park ("There's a movie on TV." over "Four
    boys are walking on railroad"), which is the state the waiting cursor
    sits in; nothing moves afterwards but the cursor's own bounce."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold UP 32", "wait 20",        # (10,5) -> (10,3)
        "hold LEFT 64", "wait 20",      # -> (6,3)
        "hold UP 16", "wait 20",        # -> (6,2), facing the TV
        "hold A 4", "wait 20",
        "wait 380",
        "shot " + str(png),
    ]


def rom_field_typing_scene_lines(state, png):
    """The printer mid-page (M895): the same 1F savestate and the same walk to
    the TV, but the START menu first takes TEXT SPEED to SLOW (`sTextSpeedFrame
    Delays[SLOW]` = 8 frames a character, src/new_menu_helpers.c:27-32) — the
    START menu's own cursor sits on POKéDEX, so three DOWNs reach OPTION and
    one LEFT takes TEXT SPEED from MID to SLOW.

    Then one frame of A on the TV and `SCENE_TYPING_FRAMES` frames of it: the
    field box's first visible frame carries no glyph at all (that is the frame
    `DrawDialogueFrame` lands on, and the printer only runs from
    `Task_DrawFieldMessageBox`'s next one, src/field_message_box.c:38-46), and
    the glyphs start on the frame after it and repeat every eight. The shot is
    what runs the last frame, so the sequence's 14th frame after the press —
    two glyphs in ("Th" of "There's a movie on TV.") — is the frame the port
    is stopped on too."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        # START -> OPTION (the 1F savestate's own START cursor is on POKéDEX)
        "hold START 4", "wait 90",
        "hold DOWN 4", "wait 20",
        "hold DOWN 4", "wait 20",
        "hold DOWN 4", "wait 20",
        "hold A 4", "wait 180",
        # OPTION's first row is TEXT SPEED: MID -> SLOW
        "hold LEFT 4", "wait 60",
        "hold B 4", "wait 90",
        "hold B 4", "wait 90",
        # the field_dialogue scene's walk, then ONE frame of A
        "hold UP 32", "wait 20",
        "hold LEFT 64", "wait 20",
        "hold UP 16", "wait 20",
        "hold A 1",
        f"wait {SCENE_TYPING_FRAMES - 1}",
        "shot " + str(png),
    ]


def rom_field_box_scene_lines(state, shots, frames=SCENE_BOX_FRAMES):
    """The box's arrival (M896): the `field_dialogue` walk to the TV tile, then
    exactly one frame of A and one `shot` per frame after it. `shot` runs a
    frame and then captures what it left on screen (measured: the shot after
    `runFrame` carries the frame that just ran, docs/regression-m896's
    calibration), so shot `i` is the content of the frame `i + 1` after the
    press — the grid the port's own capture loop lands on.

    Nothing is on screen for the first three of them: the script's `msgbox`
    only reaches `ShowFieldMessage` two frames after the press and
    `Task_DrawFieldMessageBox` draws the box on the frame after that, with its
    copy reaching the screen one frame later. The box's first pixels are shot
    3 (the frame after it holds the first glyph — the printer's first run is
    case 2, the same frame the box's own draw lands on)."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold UP 32", "wait 20",        # (10,5) -> (10,3)
        "hold LEFT 64", "wait 20",      # -> (6,3)
        "hold UP 16", "wait 20",        # -> (6,2), facing the TV
        "hold A 1",
    ] + [f"shot {shots / f'rom_field_box_f{i:02d}.png'}" for i in range(frames)]


def rom_field_page_scene_lines(state, shots, frames=SCENE_PAGE_FRAMES):
    """The page turn (M897): the same walk to the TV tile and three one-frame
    A presses — the box, then the page's `\\l` at `SCENE_PAGE_TURN_PRE` frames
    (`hold A 1` runs the press frame, so the `wait` before each press counts
    the frames from the one after the previous press) — and one `shot` per
    frame from the frame after the `\\p` press, which is the grid the port's
    own capture loop lands on.

    The presses are 240 and 80 frames apart on the savestate's MID speed (four
    frames a glyph): page one types out as 62 glyphs and its `\\l` parks at 220
    on the port's side and around 229 on the ROM's (the text's own beat; the
    press lands 20 / 11 frames after them), and its `\\p` parks 45 / 37 frames
    before the second press — so both drives are parked on the waiting cursor
    when it arrives. `shot i` is the frame `i + 1` after the `\\p` press: the
    parked page for the first four (the window's fill has no copy of its own,
    so those pixels are frozen), the cleared window *and* the new page's first
    glyph on the fifth, then its glyphs every four."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold UP 32", "wait 20",        # (10,5) -> (10,3)
        "hold LEFT 64", "wait 20",      # -> (6,3)
        "hold UP 16", "wait 20",        # -> (6,2), facing the TV
        "hold A 1",                     # the box opens
        f"wait {SCENE_PAGE_TURN_PRE - 1}",
        "hold A 1",                     # the `\l` scroll
        f"wait {SCENE_PAGE_TURN_GAP - 1}",
        "hold A 1",                     # the `\p` page turn
    ] + [f"shot {shots / f'rom_field_page_f{i:02d}.png'}"
         for i in range(frames)]


def rom_field_scroll_scene_lines(state, shots, frames=SCENE_SCROLL_FRAMES):
    """The field box's `\\l` scroll (M905): the same walk to the TV tile, one
    frame of A (the box), `SCENE_SCROLL_PRESS - 1` frames to the message's
    `\\l` (the same press frame `field_page`'s drive uses) and then one `shot`
    per frame from the frame after that press — the grid the port's own
    capture loop lands on (`shot i` is the content of the frame `i + 1` after
    the press, docs/regression-m896's calibration).

    Both sides are parked on the waiting cursor when the press lands (the
    port's printer stops on the `\\l` at frame 225 of the box, the ROM's last
    glyph is on 224 — see the scene's own note above `SCENE_SCROLL_PRESS`),
    so the window is the ROM's chain and nothing else: the arrow's erase on
    screen (the press + 1), the eight frames the window moves on
    (`RENDER_STATE_SCROLL` shifts it 2 px a frame at MID, 2 … 14 and the last
    step clamped to the 15 left, copying every frame — so the screens are the
    press + 2 … + 9), the four frames the printer spends putting its pen back
    on the glyphs and the first glyph after the scroll (the press + 14)."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold UP 32", "wait 20",        # (10,5) -> (10,3)
        "hold LEFT 64", "wait 20",      # -> (6,3)
        "hold UP 16", "wait 20",        # -> (6,2), facing the TV
        "hold A 1",                     # the box opens
        f"wait {SCENE_SCROLL_PRESS - 1}",
        "hold A 1",                     # the `\l`: the arrow is cleared and
                                        # the window starts moving
    ] + [f"shot {shots / f'rom_field_scroll_f{i:02d}.png'}"
         for i in range(frames)]


def rom_field_grass_scene_lines(state, shots, frames=SCENE_GRASS_FRAMES):
    """M996 的草地逐帧窗口：`route1_grass.ss1`（站在 1 号道路草丛里、朝 DOWN）
    载入后静置 `SCENE_GRASS_ROM_WAIT` 帧，然后三个**单帧 tap**、每个 tap 一帧
    `shot`/`wait` 地错位对齐，最后 40 张 `shot` 逐帧捕捉。

    两侧的相位关系（写在 `SCENE_GRASS_SETTLE` 那条注释里）：ROM 在 VBlank 读键，
    按下那帧（tap 的 `hold X 1`）本身不产生动作，**下一帧**才动；端口当帧就读、
    当帧就动，而且它的 `drive()` 还要多跑一个"释放帧"（debug_srv.rs:197-206）。
    所以一个 tap 在 ROM 侧写成 `hold X 1` + 之后一帧不计入内容（`wait 1`），
    端口侧写成 `drive([X], frames=1)`：两边都是 2 帧，且

        ROM 的 `hold X 1` 那帧 == 端口的按下帧 - 1

    —— 内容帧（两侧同索引的那一帧）以**端口的按下帧**为 0。于是：

      * `wait SCENE_GRASS_ROM_WAIT` + `hold DOWN 1` + `wait 1`：内容帧 -1 / 0；
      * 内容帧 1..16 的 16 张 shot（第 16 张 = 内容帧 16，那一帧 ROM 要读到
        LEFT，所以它前后是 `press LEFT` / `release LEFT` —— 这两条不占帧）；
      * 端口按下 LEFT 的那帧（内容帧 17）两边都不入窗口：ROM 用 `wait 1`；
      * 内容帧 18..25（8 张）——M994 的 beat 正好落在内容帧 17..24，两边都装下；
      * 内容帧 25 的那张（第 8 张）同样带 `press/release LEFT`，端口按下那帧
        （内容帧 26）再用 `wait 1` 跳过；
      * 内容帧 27..42（16 张）——第二个晃动的图 1 与图 2 都在里面。

    40 张 shot 的总帧数是 `2 + 16 + 1 + 8 + 1 + 16` = 44 帧的内容跨度（少了两个
    端口按下帧），与端口侧 `SCENE_GRASS_FRAMES` 张 capture 一一对应。"""
    window = []
    for i in range(frames):
        # 内容帧 16 与 25 是后两个 tap 的按键读帧（shot 的索引 = 内容帧 - 1）：
        # ROM 在这一帧的 VBlank 读到方向，下一帧（端口的按下帧）才起步/起 beat。
        if i in SCENE_GRASS_LEFT_SHOTS:
            window += ["press LEFT"]
        window.append(f"shot {shots / f'rom_field_grass_f{i:02d}.png'}")
        if i in SCENE_GRASS_LEFT_SHOTS:
            # 跳过紧接着的那一帧 —— 端口的按下帧（`drive()` 的按下帧不入 capture）。
            window += ["release LEFT", "wait 1"]
    return [
        "load " + str(state),
        f"wait {SCENE_GRASS_ROM_WAIT}",   # 花丛相位对齐（见 SCENE_GRASS_SETTLE）
        "hold DOWN 1",                    # tap #1 的按键读帧（内容帧 -1）
        "wait 1",                         # 内容帧 0：ROM 这一帧才起步
    ] + window


def rom_field_bump_scene_lines(state, shots, frames=SCENE_BUMP_FRAMES):
    """M999 的撞墙踏步窗口：`bedroom.ss1`（玩家 (6,7) 朝南、顶北面 (6,5) 的
    NES sign 格）载入后静置 `SCENE_BUMP_ROM_WAIT`，然后把 UP **按住不放**，逐帧
    `shot` 73 张 —— 整套动作（转向 beat → 走一格 → 撞墙 beat #1 → beat #2）都在
    一个持续的 pad 下跑完。

    两侧的相位按 M996 的规矩（ROM 在 VBlank 读键、屏幕晚一帧；端口当帧读、当帧
    就画）：

      * `press UP`（不占帧）+ `wait 2`：ROM 的头两个状态帧 —— 第 1 帧是按键读帧
        （屏幕还是站姿），第 2 帧是转向 beat 的第一帧。后者在端口那边**就是按下
        帧本身**，而端口的按下帧不入 capture（`drive()` 先跑按下帧、再跑 release
        帧），所以这两帧两侧都不入窗口；
      * 之后每 `shot` 一帧捕捉一张：`shot f{i}` = ROM 的第 `i + 3` 帧的屏幕
        = 端口的第 `i + 1` 帧；
      * 端口在交界帧（自己的第 8、24、56 帧 = 起步那一帧与两个撞墙 beat 的第一
        帧）要重新按下 —— 它的按下帧同样不入 capture，ROM 侧对应处补一个
        `wait 1` 跳过同一帧（与 `field_grass` 里 `SCENE_GRASS_LEFT_SHOTS` 的
        `press`/`release`+`wait 1` 是同一件事）。

    73 张 shot 加 3 个 `wait 1` 加开头的 `wait 2`：窗口跨 ROM 的 78 帧 = 端口的
    77 帧（按下帧多花的那些帧）。"""
    window = []
    frame = 1      # 端口的内容帧编号；capture i 捕捉的是端口的第 `frame` 帧
    for i in range(frames):
        window.append(f"shot {shots / f'rom_field_bump_f{i:02d}.png'}")
        if frame + 1 in SCENE_BUMP_PRESSES:
            # 端口的下一帧是它的按下帧（不入 capture）：ROM 这里跳过同一帧。
            window.append("wait 1")
            frame += 2
        else:
            frame += 1
    return [
        "load " + str(state),
        f"wait {SCENE_BUMP_ROM_WAIT}",
        "press UP",      # 按住不放：整套动作都在一个持续的 pad 下跑
        "wait 2",        # 按键读帧 + 转向 beat 的第一帧（端口的按下帧，两边都不入窗口）
    ] + window


def rom_field_npc_rank_scene_lines(state, shots, frames=SCENE_NPC_RANK_FRAMES):
    """M1004 的重叠窗口：`house_1f.ss1`（玩家 (10,5) 朝南、女主人 (8,4) 朝左）载入后
    静置 30 帧，再用五个 tap 把玩家走到 (9,3)（她右侧那一格）朝左，然后按
    `SCENE_NPC_RANK_TAPS` 逐帧 `shot` `SCENE_NPC_RANK_FRAMES` 张。

    窗口前那一段与 `field_grass` 的规矩一样：ROM 的 `hold X 1` 是一帧 pad、端口
    的 `drive([X], frames=1)` 是"按下帧 + 释放帧"两帧，所以两侧窗口之前的**帧数
    不必相等**（这张场景没有 tileset 动画要凑相位），只要窗口开始时两边都停在
    (9,3) 朝左。

    窗口里的每一次 tap：

      * ROM 在 `shot f{i}` **那一帧**按住键（VBlank 读到它，动作从下一帧起）；
      * 端口的按下帧是 `capture f{i}` 的**下一帧**（`drive()` 的按下帧不入
        capture，后面那帧 release 也不入），所以两侧的内容帧一一对应；
      * `release` + `wait 1` 跳过端口那两帧里的一帧（与 `field_grass` 里
        `SCENE_GRASS_LEFT_SHOTS` 的 `press`/`release`+`wait 1` 同一件事）。"""
    window = []
    for i in range(frames):
        key = SCENE_NPC_RANK_TAPS.get(i)
        if key:
            window.append(f"press {key.upper()}")
        window.append(f"shot {shots / f'rom_field_npc_rank_f{i:02d}.png'}")
        if key:
            window += [f"release {key.upper()}", "wait 1"]
    return [
        "load " + str(state),
        "wait 30",
        # (10,5) -> (9,3)：两个 UP 步（各 16 帧）、一个 UP->LEFT 的转向 beat
        # （8 帧）、一个 LEFT 步。
        "hold UP 1", "wait 10",      # the turn beat (south -> north)
        "hold UP 1", "wait 17",      # -> (10,4)
        "hold UP 1", "wait 17",      # -> (10,3)
        "hold LEFT 1", "wait 10",    # the turn beat (north -> west)
        "hold LEFT 1", "wait 17",    # -> (9,3): the window's own starting tile
    ] + window


def rom_field_typing_nl_scene_lines(state, shots, frames=SCENE_NL_FRAMES):
    """The field box's line break (M899): the same walk to the TV tile and one
    frame of A, then `wait SCENE_NL_FIRST - 1` to the frame before the first
    line's last glyph and one `shot` per frame from there — the same grid the
    port's capture loop lands on (`shot i` is the content of the frame `i + 1`
    after the press, docs/regression-m896's calibration, so the first shot here
    is the press frame + `SCENE_NL_FIRST`).

    The TV text's first line is "There's a movie on TV." (22 glyphs) and the
    savestate's text speed is the default MID (four frames a glyph), so the
    line's last glyph is the press frame + 89: the box lands on +4
    (`FIELD_BOX_DRAW_FRAMES`, m896), the printer's first run prints on +5
    (m895) and every glyph after it is four frames on (`RenderText`'s counter
    re-arms at `textSpeed` = delays - 1). The window then carries the `\\n` —
    the beat the ROM spends `per - 1` = 3 frames on (m898) — and the second
    line's first three glyphs at +96 / +100 / +104."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold UP 32", "wait 20",        # (10,5) -> (10,3)
        "hold LEFT 64", "wait 20",      # -> (6,3)
        "hold UP 16", "wait 20",        # -> (6,2), facing the TV
        "hold A 1",                     # the box opens
        f"wait {SCENE_NL_FIRST - 1}",
    ] + [f"shot {shots / f'rom_field_typing_nl_f{i:02d}.png'}"
         for i in range(frames)]


def rom_intro_typing_scene_lines(state, shots, frames=SCENE_INTRO_TYPING_FRAMES):
    """The intro's own typewriter (M900): the `intro_typing.ss1` savestate is
    the setup drive's frame *before* the Oak speech's first message lands, so a
    plain load + one `shot` per frame is the window — shot `i` is the frame
    `i` after the box's arrival, the same grid the port's own capture loop
    lands on (it steps until its flip shows the speech's first page, which is
    the frame the box's pixels appear on).

    The message is "Hello, there!\\nGlad to meet you!" and the text speed is
    the new game's default MID (`SetDefaultOptions`, src/new_game.c:62 — the
    Oak speech reads it once into `sOakSpeechResources->textSpeed`,
    src/oak_speech.c:761), so `per` is 4 frames a glyph: the box and the first
    glyph arrive *together* (`OakSpeechPrintMessage` draws the box, creates the
    printer and copies the window in one frame, and `CB2_NewGameScene` runs
    `RunTextPrinters` after its tasks), the thirteen glyphs of the first line
    land on 0, 4 … 48, the `\\n`'s `per - 1` = 3 frames push the second line's
    first glyph to 55 ("G" of "Glad"), and the second one to 59."""
    return [
        "load " + str(state),
    ] + [f"shot {shots / f'rom_intro_typing_f{i:02d}.png'}"
         for i in range(frames)]


def rom_intro_nidoran_scene_lines(state, shots, frames=SCENE_INTRO_NIDORAN_FRAMES):
    """The NidoranF release (M910): the `intro_nidoran.ss1` savestate is the
    frame *before* `Task_OakSpeech_ReleaseNidoranFFromPokeBall` runs (the ball
    appears on its next frame), so a plain load + one `shot` a frame is the
    window — the same grid `intro_typing` uses.

    Read off these frames one by one (docs/regression-m910 §1):

      * 0 — the ball: `CreatePokeballSpriteToReleaseMon` built it at (100, 66)
        with `sDelay = 32`, and its 16x16 sheet is centred there (the red top
        reads (94, 60)-(106, 72));
      * 1..32 — the ball sits still while `SpriteCB_PokeballReleaseMon` counts
        `sDelay` down to zero;
      * 33 — `StartSpriteAnim(sprite, 1)`: the sheet's *opening* frame, and
        the 16-open burst's first particle; the mon (`invisible = FALSE` +
        `BATTLER_AFFINE_EMERGE`) shows at 40/256 of its size on the ball;
      * 33..38 — that opening frame, then the lid-off shell (33 + 5);
      * 39..43 — the shell, and the sprite goes invisible on 44
        (`ANIMCMD_END`); `tTimer == 32` here too: the ROM prints "…is inhabited
        far and wide by creatures called POKéMON." and plays the cry;
      * 34..65 — the mon flies out (`SpriteCB_ReleasedMonFlyOut`: `sTrigIdx`
        steps 4 a frame to 128) and grows 18/256 a frame for twelve frames;
      * 34..71 — `LaunchBallFadeMonTask`'s all-palettes white fade: the BG bank
        steps 2 every two frames from 34 to 48, the OBJ bank one frame behind,
        the screen is white from 48, and `Task_FadeMon_ToNormal` brings it back
        from 55 (its own `BlendPalette` on the mon's palette loses to that walk
        every frame, so the mon reads the OBJ coefficient)."""
    return [
        "load " + str(state),
    ] + [f"shot {shots / f'rom_intro_nidoran_f{i:02d}.png'}"
         for i in range(frames)]


def rom_intro_pause_scene_lines(state, shots, frames=SCENE_INTRO_PAUSE_FRAMES,
                                press=SCENE_INTRO_PAUSE_PRESS):
    """The intro's `\\p` page turn (M908): the `intro_typing.ss1` savestate is
    the frame *before* the Oak speech's first message lands, so `wait press`
    runs that many frames (the box's arrival is the savestate's next frame, the
    same grid `intro_typing` uses) and `hold A 1` runs the press frame itself —
    the convention `field_page` and `field_scroll` share. `shot i` is then the
    frame `i + 1` after the press, the grid the port's own capture loop lands
    on."""
    return [
        "load " + str(state),
        f"wait {press}",
        "hold A 1",
    ] + [f"shot {shots / f'rom_intro_pause_f{i:02d}.png'}"
         for i in range(frames)]


def rom_intro_handoff_scene_lines(state, shots, frames=SCENE_INTRO_HANDOFF_FRAMES):
    """The Pikachu section's exit (M901): the `intro_handoff.ss1` savestate is
    the setup drive's frame *before* its press, so the scene replays that press
    itself — four frames of A, the drive's own `hold A 4` — and shot `i` is then
    the frame `i` after the press frame, the same grid the port's own capture
    loop lands on (it captures the state, presses A and captures once a frame).

    Read off these frames one by one (docs/regression-m901 §1):

      * 0 — the press frame itself: `PIKACHU_INTRO_HANDLE_INPUT` only sets
        `gMain.state = PIKACHU_INTRO_EXIT`, so the picture does not move (frame
        1, the case itself, is identical);
      * 2 — the cursor's cell (221,145)-(231,151) goes empty
        (`DestroyTextCursorSprite` lands a frame after the case runs);
      * 3..25 — nothing moves but the sprites' own animation (the body's
        30-frame half-cycle steps at 4);
      * 26 — `BeginNormalPaletteFade(PALETTES_ALL, 2, 0, 16, RGB_BLACK)` starts
        (`Task_PikachuIntro_HandleInput`'s `default` found `tBlendTarget` at 0):
        its first pass writes `y` = 0, so the frame is unchanged;
      * 30, 34, … 58 — the BG bank's steps (the bar's blue reads 0,123,198 at
        29 and 0,107,173 / 0,90,148 / … after), the OBJ bank's one frame behind
        them (31, 35, … 59), so the screen is black from 59;
      * 65 — `Task_PikachuIntro_Clear` runs (invisible: everything is black);
      * 146 — `Task_OakSpeech_Init`'s load (the backdrop, `CreateNidoranFSprite`
        — invisible —, `LoadTrainerPic(OAK_PIC)`, the platform) plus
        `BeginNormalPaletteFade(PALETTES_ALL, 5, 16, 0, RGB_BLACK)`;
      * 153, 160, … 202 — that fade in's steps (seven frames apart at delay 5),
        the platform pieces one frame behind;
      * 209 — `Task_OakSpeech_WelcomeToTheWorld`'s `tTimer = 80` starts;
      * 289 — `OakSpeechPrintMessage` prints the first message: the box and its
        first glyph arrive together (9492 px with the 'H' inside), then one
        glyph every four frames (293, 297, 301, …)."""
    return [
        "load " + str(state),
        "press A",
        # The drive's own `hold A 4`: the press frame itself, then the four
        # frames it stays down for. `wait 1` steps the press frame, so the
        # first `shot` is its *next* frame — the same grid the port's own drive
        # lands on (`drive(["a"], frames=1)` is the press frame plus the release
        # frame `debug_step` flushes, so its first capture is one past the press
        # too; docs/regression-m896's `field_box` made the same choice).
        "wait 1",
    ] + [f"shot {shots / f'rom_intro_handoff_f{i:02d}.png'}" for i in range(3)] + [
        "release A",
    ] + [f"shot {shots / f'rom_intro_handoff_f{i:02d}.png'}"
         for i in range(3, frames)]


def rom_intro_guide_turn_scene_lines(state, shots,
                                     frames=SCENE_INTRO_GUIDE_TURN_FRAMES):
    """The controls guide's own page turn (M903): `intro_guide_turn.ss1` is the
    setup drive's frame *before* its press, so the scene replays that press
    itself — the drive's own `hold A 4` — and shot `i` is then the frame `i`
    after the press frame, the grid the port's own capture loop lands on
    (docs/regression-m901).

    Read off these frames one by one (`docs/regression-m903/probes/frame_
    scan.py` over the scan `probes/rom_guide_scan.py` takes; the numbers are
    relative to the press frame):

      * 0 — page 1, unchanged: `Task_ControlsGuide_HandleInput` arms
        `tDelta`/`func` and hands `BeginNormalPaletteFade` a walk whose own
        first pass still carries `y` = 0;
      * 2, 4 … 12 — the fade out: `BeginNormalPaletteFade(PALETTES_OBJECTS |
        0xDFFF, -1, 0, 16, GetTextWindowPalette(2)[15])` walks three units a
        step, one step every two frames, toward the text window's backdrop —
        the page dims to the guide's blue (the top bar does not: palette 13 is
        the one `0xDFFF` clears);
      * 3, 5 … 13 — the OBJ half, one frame behind: the Ⓐ cursor dims with it;
      * 14..29 — still: the blend's four-call finishing tail, then
        `Task_ControlsGuide_ChangePage` (windows cleared — invisible under the
        blend) and `Task_ControlsGuide_LoadPage`, whose top-bar print is the
        one visible thing in there (it lands on 20);
      * 30, 32 … 40 — the walk back (`BeginNormalPaletteFade(…, -1, 16, 0, …)`
        on the load frame): the new page's windows come up out of the blue, six
        three-unit steps two frames apart;
      * 31, 33 … 41 — the OBJ half again, the cursor coming back one frame
        behind the page;
      * 42..45 — the finishing tail; the page task reads input again on 45
        (iteration 2's press, at 44, is swallowed — that is what makes the
        drive's iteration 3 the second turn)."""
    return [
        "load " + str(state),
        "press A",
        "wait 1",
    ] + [f"shot {shots / f'rom_intro_guide_turn_f{i:02d}.png'}" for i in range(3)] + [
        "release A",
    ] + [f"shot {shots / f'rom_intro_guide_turn_f{i:02d}.png'}"
         for i in range(3, frames)]


def rom_intro_guide_handoff_scene_lines(state, shots,
                                       frames=SCENE_INTRO_GUIDE_HANDOFF_FRAMES):
    """The controls guide's exit (M902): `intro_guide_handoff.ss1` is the setup
    drive's frame *before* its press, so the scene replays that press itself
    and shot `i` is then the frame `i` after the press frame — the same grid the
    port's own capture loop lands on (it presses A and captures once a frame;
    docs/regression-m901).

    Read off these frames one by one (`probes/rom_guide_scan.py`):

      * 0 — the press frame itself: the third guide page, unchanged
        (`Task_ControlsGuide_HandleInput` only arms `func`/`tDelta`, and the
        guide's own blend is pages 1-2 only);
      * 5, 9 … 33 — `Task_ControlsGuide_ChangePage`'s fade to black
        (`BeginNormalPaletteFade(PALETTES_ALL, 2, 0, 16, 0)` on frame 1): eight
        two-unit steps every four frames, so the screen is black from 33;
      * 34..87 — black (the guide's windows and cursor cleared, the Pikachu
        page's own load on 84, all of it invisible);
      * 88, 92 … 116 — the page's fade in (`BeginNormalPaletteFade(PALETTES_ALL,
        2, 16, 0, 0)` on the load frame): the same eight-step walk back, first
        dim frame 88, fully up on 116."""
    return [
        "load " + str(state),
        "press A",
        "wait 1",
    ] + [f"shot {shots / f'rom_intro_guide_handoff_f{i:02d}.png'}" for i in range(3)] + [
        "release A",
    ] + [f"shot {shots / f'rom_intro_guide_handoff_f{i:02d}.png'}"
         for i in range(3, frames)]


def rom_battle_typing_scene_lines(state, shots, frames=SCENE_BATTLE_TYPING_FRAMES):
    """The battle box's printer mid-message (M898): the `battle_intro` drive
    cut one tap short — the walk onto the trigger row, eight A taps (the
    greeting, the tray and the box are all up by the eighth; the ninth starts
    the send-out), then `wait 42` to the frame the tray appears on — and one
    `shot` per frame from there, which is the grid the port's own capture loop
    lands on.

    The drive's frame numbers are the ones docs/regression-m419 mapped the
    port's clock onto (the ROM's tray appears 834 frames after the walk-in and
    the box's window arrives with it). Shot `i` is the frame `i + 1` past that
    wait: the box's own arrival, the greeting's thirteen-glyph first line at
    `per` = 4 frames a glyph, the line break the ROM spends `per - 1` frames
    on, and the second line's first four glyphs."""
    return [
        "load " + str(state),
        "wait 30",
        "hold DOWN 32", "wait 30",   # (10,5) -> (10,7), the desk row
        "hold LEFT 64", "wait 30",   # -> (6,7), the rival's column
        "hold DOWN 16", "wait 90",   # -> (6,8): the battle trigger tile
        *[x for _ in range(8) for x in ("hold A 4", "wait 84")],
        "wait 42",                   # -> the tray's frame (the box's window)
    ] + [f"shot {shots / f'rom_battle_typing_f{i:02d}.png'}"
         for i in range(frames)]


def rom_pokedex_toc_scene_lines(state, png):
    """The POKéDEX's table of contents (M659): the Pallet Town savestate with
    the dex granted and the same ten species the port's own fixture sees
    (`set_dex`), one A on the START menu's first row. The screen's scroll
    arrow bobs, so the caller captures a window of frames."""
    species = " ".join(str(n) for n in ROM_DEX_SPECIES)
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        f"set_dex {species}",
        "wait 30",
        "hold START 4", "wait 40",
        "hold A 4",
        "wait 160",
        "shot " + str(png),
    ]


def rom_pokedex_list_scene_lines(state, png):
    """The POKéDEX's NUMERICAL MODE list (M667): the table of contents' own
    drive plus one more A on its first row. The list fades in from white
    (`BeginNormalPaletteFade(…, RGB_WHITEALPHA)`, src/pokedex_screen.c) and
    its scroll arrow bobs, so the caller captures a window of frames."""
    species = " ".join(str(n) for n in ROM_DEX_SPECIES)
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        f"set_dex {species}",
        "wait 30",
        "hold START 4", "wait 40",
        "hold A 4",
        "wait 160",
        "hold A 4",
        "wait 160",
        "shot " + str(png),
    ]


def rom_pokedex_mon_scene_lines(state, png):
    """The POKéDEX's mon page (M668): the list's own drive plus one more A on
    its first row (No001 BULBASAUR, caught in the fixture — and the A only
    opens the page for a *seen* species). Nothing on the page moves once its
    16-frame fade in from white is done, so the single settled shot is
    compared as-is."""
    species = " ".join(str(n) for n in ROM_DEX_SPECIES)
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        f"set_dex {species}",
        "wait 30",
        "hold START 4", "wait 40",
        "hold A 4",
        "wait 160",
        "hold A 4",
        "wait 160",
        "hold A 4",
        "wait 160",
        "shot " + str(png),
    ]


def rom_pokedex_atoz_scene_lines(state, png):
    """The dex's A TO Z list (M670): the table of contents' ▶ walks eleven
    rows down (it skips the headings, so eleven lands on A TO Z MODE) and A
    opens it. The list is the numerical list's own page with `SEARCH` in the
    header band and the *seen* species in alphabetical order; its scroll arrow
    bobs, so the caller captures a window."""
    species = " ".join(str(n) for n in ROM_DEX_SPECIES)
    lines = [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        f"set_dex {species}",
        "wait 30",
        "hold START 4", "wait 40",
        "hold A 4",
        "wait 160",
    ]
    for _ in range(11):
        lines += ["hold DOWN 3", "wait 10"]
    lines += ["hold A 4", "wait 160", "shot " + str(png)]
    return lines


def rom_pokedex_habitat_scene_lines(state, png):
    """The dex's habitat page (M671): the table of contents' ▶ walks one row
    down (the first habitat, GRASSLAND POKéMON) and A opens it. The fixture's
    own species put RATTATA on its first page, so the page carries one plate;
    both the plate's cursor colour and the flip arrows pulse on 16-frame
    cycles, so the caller captures a window."""
    species = " ".join(str(n) for n in ROM_DEX_SPECIES)
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        f"set_dex {species}",
        "wait 30",
        "hold START 4", "wait 40",
        "hold A 4",
        "wait 160",
        "hold DOWN 3", "wait 10",
        "hold A 4",
        "wait 160",
        "shot " + str(png),
    ]


def rom_pokedex_area_scene_lines(state, png):
    """The POKéDEX's habitat page (M669): the mon page's own drive plus one
    more A (No001 BULBASAUR, caught in the fixture — and with no wild area at
    all, so the page shows the AREA UNKNOWN ellipse; the oracle's scene only
    needs the one settled frame, nothing on it moves)."""
    species = " ".join(str(n) for n in ROM_DEX_SPECIES)
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        f"set_dex {species}",
        "wait 30",
        "hold START 4", "wait 40",
        "hold A 4",
        "wait 160",
        "hold A 4",
        "wait 160",
        "hold A 4",
        "wait 160",
        "hold A 4",
        "wait 160",
        "shot " + str(png),
    ]


def rom_trainer_card_scene_lines(state, png):
    """The TRAINER CARD's front (M661): the Pallet Town savestate opened with
    START, the cursor walked to the player-name row (UP saturates on POKéDEX,
    then three DOWNs) and A, which slides the card in. The card's own numbers
    are the savestate's — IDNo.11291, 3000 yen, 0:01 — so the port's drive
    sets the same ones (`set_trainer_card`/`set_name`/`set_money`)."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold B 4", "wait 20",
        "hold START 4", "wait 40",
        "hold UP 3", "wait 14",
        "hold UP 3", "wait 14",
        "hold UP 3", "wait 14",
        "hold UP 3", "wait 14",
        "hold UP 3", "wait 14",
        "hold UP 3", "wait 14",
        "hold UP 3", "wait 14",
        "hold UP 3", "wait 14",
        "hold UP 3", "wait 14",
        "hold UP 3", "wait 14",
        "hold UP 3", "wait 14",
        "hold UP 3", "wait 14",
        "hold DOWN 3", "wait 16",
        "hold DOWN 3", "wait 16",
        "hold DOWN 3", "wait 16",
        "hold A 4",
        "wait 120",
        "shot " + str(png),
    ]


def rom_field_sign_scene_lines(state, png):
    """The signpost plaque (M594): the outdoor savestate walked two tiles west
    to stand under the player's house sign (4,7) — the UP is a wall bump, so it
    only turns the player north — then one A. The capture is the finished
    message: "*'s house" on the grey plaque, with **no** waiting cursor (the
    printer ends with the text and the box is held by `waitbuttonpress`,
    `Std_MsgboxSign`, data/scripts/std_msgbox.inc:10)."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold LEFT 32", "wait 20",      # (6,8) -> (4,8)
        "hold UP 20", "wait 20",        # bump the house wall: facing the sign
        "hold A 4", "wait 20",
        "wait 300",                     # the 15-char line types out well before
        "shot " + str(png),
    ]


def rom_field_furniture_scene_lines(state, png):
    """The map's own furniture (M595): the 1F savestate walked to the kitchen
    counter — UP to row 3, LEFT to column 1, UP under the counter — one A.
    "It smells delicious! / Somebody's been cooking here." on the *blue*
    dialogue box: furniture is not a sign, so no plaque and (the message ends
    with the text) no waiting cursor either."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold UP 32", "wait 20",        # (10,5) -> (10,3)
        "hold LEFT 144", "wait 20",     # -> (1,3)
        "hold UP 16", "wait 20",        # -> (1,2), facing the counter
        "hold A 4", "wait 20",
        "wait 200",
        "shot " + str(png),
    ]


def rom_moves_scene_lines(state, png, png_stability):
    """Move-list scene: the battle drive plus the A that opens FIGHT's list."""
    lines = rom_battle_scene_lines(state, png, png_stability)
    return lines[:-4] + ["hold A 4", "wait 90"] + lines[-4:]


def rom_field_party_menu_scene_lines(state, png, png_stability):
    """The field party page with a mon selected: the same drive as
    field_party, then one A opens the action window (SUMMARY/ITEM/CANCEL for
    the savestate's single-mon party — `SetPartyMonFieldSelectionActions`
    leaves SWITCH out when there is no second mon) and the page's message
    becomes the window's "Do what with this POKéMON?". The window slides in
    over a few frames, so the shot waits it out and the second one checks it
    settled."""
    # field_party's drive minus its own three shot lines: the page is up
    # and settled, and the A below opens the window on the first mon.
    return rom_field_party_scene_lines(state, png, png_stability)[:-3] + [
        "hold A 4",
        "wait 90",
        "shot " + str(png),
        "wait 30",
        "shot " + str(png_stability),
    ]


def rom_mail_scene_lines(state, png, png_stability):
    """The MAIL read view: the bedroom savestate with the mail the setup drive
    poked into the bag, START -> BAG -> A (the bag's own A menu: CHECK / GIVE
    / TOSS / CANCEL) -> A, which is `FieldUseFunc_Mail` -> `CB2_CheckMail` ->
    `ReadMail(&mail, CB2_BagMenuFromStartMenu, FALSE)` (src/item_use.c:239).

    `mail.ss1` already carries the fixture, so this drive is all input — the
    START menu's cursor sits on BAG in that state (the property `bag_open`
    relies on too). The screen fades in over its 16 frames and then waits for
    a press (`ShowMailCB_WaitButton`), so the stability shot 30 frames later
    must be identical."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "hold START 8", "wait 90",
        "hold A 4", "wait 120",      # the bag page, cursor on the mail's row
        "hold A 4", "wait 60",       # its A menu
        "hold A 6", "wait 150",      # CHECK -> the read view, faded in
        "shot " + str(png),
        "wait 30",
        "shot " + str(png_stability),
    ]


def rom_mail_text_scene_lines(state, png, png_stability):
    """The written mail's read view: the state the setup's own EASY CHAT drive
    saved, i.e. the ROM is already on `ReadMail`'s screen with its message —
    all this drive does is let the fade finish and take a stability frame 30
    frames later (the screen waits for a press, `ShowMailCB_WaitButton`)."""
    return [
        "load " + str(state),
        f"wait {SETTLE_FRAMES}",
        "shot " + str(png),
        "wait 30",
        "shot " + str(png_stability),
    ]


def rom_field_party_scene_lines(state, png, png_stability):
    """Field party screen: from the battle savestate, walk into the rival
    battle, page the tutorial through, play it out (Oak stops it after the
    starter has had its turn), then START -> POKéMON (the menu's cursor opens
    on POKéMON in this state — the player has no dex yet). The screen is a
    settled menu, so the second shot must be identical."""
    lines = ["load " + str(state), "wait 30",
             "hold DOWN 32", "wait 30",   # (10,5) -> (10,7)
             "hold LEFT 64", "wait 30",   # -> (6,7)
             "hold DOWN 16", "wait 90"]   # -> (6,8): the battle trigger
    for _ in range(39):
        lines += ["hold A 4", "wait 84"]
    # FIGHT + the first move, then page the battle out.
    for _ in range(90):
        lines += ["hold A 4", "wait 70"]
    lines += ["wait 60",
              "hold START 4", "wait 90",
              "hold A 4", "wait 240",
              "shot " + str(png),
              "wait 30",
              "shot " + str(png_stability)]
    return lines


def rom_summary_info_scene_lines(state, png, png_stability):
    """The selected mon's summary page, INFO side: the field party drive, an A
    to open the action window and another to take its first row (SUMMARY).
    The page slides in, so the shot waits it out."""
    # field_party_menu's drive minus its three shot lines: the action window
    # is up and settled, and the A below takes its first row (SUMMARY).
    return rom_field_party_menu_scene_lines(state, png, png_stability)[:-3] + [
        "hold A 4",
        "wait 150",
        "shot " + str(png),
        "wait 30",
        "shot " + str(png_stability),
    ]


def rom_summary_skills_scene_lines(state, png, png_stability):
    """The same drive as the INFO page plus one RIGHT: `PokeSum_FlipPages`
    walks to the SKILLS page, whose own tilemap and field come up."""
    return rom_summary_info_scene_lines(state, png, png_stability)[:-2] + [
        "hold RIGHT 4",
        "wait 150",
        "shot " + str(png),
        "wait 30",
        "shot " + str(png_stability),
    ]


def rom_summary_moves_scene_lines(state, png, png_stability):
    """The SKILLS drive plus one more RIGHT: the KNOWN MOVES page."""
    return rom_summary_info_scene_lines(state, png, png_stability)[:-2] + [
        "hold RIGHT 4",
        "wait 150",
        "hold RIGHT 4",
        "wait 150",
        "shot " + str(png),
        "wait 30",
        "shot " + str(png_stability),
    ]


# M858's two-word fixture: the summary savestate's mon knows SCRATCH and
# GROWL, so the KNOWN MOVES page can never show a name with a space in it.  The
# scene patches slot 1 (GROWL -> TAIL WHIP, the move SQUIRTLE leads with) with
# the `set_move` fixture from the M857 needle probe, and *not* slot 0: the ROM
# drive leads the tutorial battle with the first move, so patching slot 0 would
# change the battle that sets the mon's level and exp up.
MOVE_TWOWORD_SCENE = "summary_moves_twoword"
MOVE_TWOWORD_ID = 39      # MOVE_TAIL_WHIP
MOVE_TWOWORD_PP = 30
MOVE_TWOWORD_MOVES = ["SCRATCH", "TAIL_WHIP"]


def rom_summary_moves_twoword_scene_lines(state, png, png_stability):
    """The KNOWN MOVES drive with slot 1 patched to a two-word move: the page
    prints `gMoveNames`, so the row reads "TAIL WHIP" rather than the
    identifier's run-together `TAILWHIP` (the font has no `_` glyph at all).

    The patch goes in right after the state load and before the battle: the
    party is what the summary reads, and the battle the drive plays out first
    is the one that sets the mon's level and exp up."""
    lines = rom_summary_moves_scene_lines(state, png, png_stability)
    # Slot 2 of the party's mon (the `set_move` fixture's own move index).
    return (
        lines[:1]
        + [f"set_move 0 {MOVE_TWOWORD_ID} {MOVE_TWOWORD_PP} 1"]
        + lines[1:]
    )


def rom_summary_moves_info_scene_lines(state, png, png_stability):
    """The KNOWN MOVES drive plus an A: the summary opens the selected move's
    own page (PSS_PAGE_MOVES_INFO)."""
    return rom_summary_moves_scene_lines(state, png, png_stability)[:-2] + [
        "hold A 4",
        "wait 150",
        "shot " + str(png),
        "wait 30",
        "shot " + str(png_stability),
    ]


def rom_evolution_scene_lines(state, png):
    """The evolution cutscene's closing page (M863). The ROM has no way to
    start one from the field but the BAG, so the drive is that whole chain:
    park the lab starter one level below CHARMELEON (the `set_level` fixture —
    CHARMANDER's MEDIUM_SLOW curve puts level 15 at 2035 exp), drop a RARE
    CANDY in the ITEMS pocket, and walk START -> BAG -> the item's USE -> the
    party chooser -> slot 0. The item's own pages follow ("CHARMANDER grew to
    LV. 16!", the two stat pages) and then the scene itself: the "What? …
    is evolving!" page, the spin (the moving background and the sparkles) and
    the closing page the capture wants — the terrain back at the scene's own
    BG3 scroll, the new form's picture and the box printing
    "Congratulations! …" with its waiting cursor up.

    Frame anchors measured with tools/mgba/evolution_probe.lua: the item lands
    on the chooser's press + 300…540 (the stat pages), the scene's page fades
    in about 550 frames after that, and the line is fully typed 240 frames
    later, so the shot waits 1000 past the last press."""
    return [
        "load " + str(state),
        "wait 30",
        "set_level 0 15 2035",      # one level below CHARMELEON's 16
        "bag_item 68 1",            # ITEM_RARE_CANDY (src/data/items.h)
        "wait 4",
        "hold START 4", "wait 90",  # the START menu (its cursor sits on POKéMON)
        "hold DOWN 4", "wait 30",   # POKéMON -> BAG
        "hold A 4", "wait 120",     # the bag page, ITEMS pocket, row 0
        "hold A 4", "wait 90",      # USE -> the party chooser
        "hold A 4", "wait 300",     # slot 0: the candy lands, "grew to LV. 16!"
        *[x for _ in range(8) for x in ("hold A 4", "wait 240")],
        "wait 1000",                # the page: the line typed, the cursor up
        "shot " + str(png),
    ]


def rom_summary_flip_scene_lines(state, shots, frames=SEQUENCE_FRAMES):
    """The INFO page's drive, then one RIGHT press and a shot per frame — the
    page flip (`PokeSum_FlipPages`) runs its own frames and the incoming page
    settles — then the same backwards: a LEFT press and the second half of the
    frames. `frames` counts both halves (docs/regression-m465/466)."""
    lines = rom_summary_info_scene_lines(
        state, shots / "rom_summary_flip_settled.png",
        shots / "rom_summary_flip_stability.png")[:-3]
    half = frames // 2
    for press, first in (("RIGHT", 0), ("LEFT", half)):
        if first:
            # Let the forward flip's task finish and its windows print before
            # the backward press (a press landing while the task still runs is
            # swallowed, docs/regression-m468).
            lines.append("wait 60")
        lines.append(f"press {press}")
        for i in range(first, first + half):
            lines.append("shot " + str(shots / f"rom_summary_flip_f{i:02d}.png"))
        lines.append(f"release {press}")
    return lines


def rom_scene(work, shots, scene, mgba):
    state = work / "states" / f"{scene}.ss1"
    png = shots / f"rom_{scene}.png"
    if scene == "battle_moves":
        run_rom_script(work, rom_moves_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "bag_open":
        run_rom_script(work, rom_bag_scene_lines(
            work / "states" / "bedroom.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "mail_read":
        run_rom_script(work, rom_mail_scene_lines(
            work / "states" / "mail.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "mail_read_text":
        run_rom_script(work, rom_mail_text_scene_lines(
            work / "states" / "mail_text.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "summary_info":
        run_rom_script(work, rom_summary_info_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "summary_skills":
        run_rom_script(work, rom_summary_skills_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "summary_moves":
        run_rom_script(work, rom_summary_moves_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "summary_moves_info":
        run_rom_script(work, rom_summary_moves_info_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "summary_moves_twoword":
        run_rom_script(work, rom_summary_moves_twoword_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "summary_flip":
        run_rom_script(work, rom_summary_flip_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", shots),
            f"rom_{scene}", mgba)
        png = shots / "rom_summary_flip_f15.png"
    elif scene == "field_party_menu":
        run_rom_script(work, rom_field_party_menu_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "field_party":
        run_rom_script(work, rom_field_party_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "menu_start":
        # The menu opens on the bedroom savestate (no extra setup state).
        run_rom_script(work, rom_menu_scene_lines(
            work / "states" / "bedroom.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "option_menu":
        # The same savestate, walked down to OPTION and opened.
        run_rom_script(work, rom_option_menu_scene_lines(
            work / "states" / "bedroom.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == PC_ITEM_SCENE:
        # The bedroom terminal: the savestate's own room, no extra state.
        run_rom_script(work, rom_pc_item_scene_lines(
            work / "states" / "bedroom.ss1", png), f"rom_{scene}", mgba)
    elif scene == PC_STORAGE_SCENE:
        # The Pokémon-Center terminal on the Viridian state the `pokecenter`
        # scene uses, plus the boxed starter the setup copies in (M886-M888).
        run_rom_script(work, rom_pc_pokemon_storage_scene_lines(
            work / "states" / "viridian_box.ss1", png), f"rom_{scene}", mgba)
    elif scene == PC_STORAGE_EMPTY_SCENE:
        # …and the same screen with the box still empty (M886's own state).
        run_rom_script(work, rom_pc_storage_empty_scene_lines(
            work / "states" / "viridian.ss1", png), f"rom_{scene}", mgba)
    elif scene == PC_BOOT_SCENE:
        # The boot line `EventScript_PC` opens with (M891) — one A press in.
        run_rom_script(work, rom_pc_boot_scene_lines(
            work / "states" / "viridian.ss1", png), f"rom_{scene}", mgba)
    elif scene == PC_SELECT_SCENE:
        # The selector `CreatePCMenu` puts up before either path (M890) — the
        # same walk and savestate, two A presses in.
        run_rom_script(work, rom_pc_selector_scene_lines(
            work / "states" / "viridian.ss1", png), f"rom_{scene}", mgba)
    elif scene == PC_MENU_SCENE:
        # The storage system's root menu over the field (M889) — the same
        # walk and the same `viridian.ss1`, five A presses instead of six.
        run_rom_script(work, rom_pc_storage_menu_scene_lines(
            work / "states" / "viridian.ss1", png), f"rom_{scene}", mgba)
    elif scene == PC_MENU_DEPOSIT_SCENE:
        # …and one DOWN further (the cursor and the message box both move).
        run_rom_script(work, rom_pc_storage_menu_scene_lines(
            work / "states" / "viridian.ss1", png, deposit=True),
            f"rom_{scene}", mgba)
    elif scene == "pokecenter":
        run_rom_script(work, rom_pokecenter_scene_lines(
            work / "states" / "viridian.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "option_menu_fade":
        # The same drive, stopped on the fade's y = 8 frame.
        run_rom_script(work, rom_option_menu_fade_scene_lines(
            work / "states" / "bedroom.ss1", png), f"rom_{scene}", mgba)
    elif scene == "field_dialogue":
        run_rom_script(work, rom_field_dialogue_scene_lines(
            work / "states" / "house_1f.ss1", png), f"rom_{scene}", mgba)
    elif scene == "field_typing":
        run_rom_script(work, rom_field_typing_scene_lines(
            work / "states" / "house_1f.ss1", png), f"rom_{scene}", mgba)
    elif scene == "field_box":
        run_rom_script(work, rom_field_box_scene_lines(
            work / "states" / "house_1f.ss1", shots), f"rom_{scene}", mgba)
        # The representative frame is the box's own arrival (shot 3 = the
        # fourth frame after the press); the comparison swaps in whichever
        # frame gated worst anyway.
        png = shots / "rom_field_box_f03.png"
    elif scene == "field_page":
        run_rom_script(work, rom_field_page_scene_lines(
            work / "states" / "house_1f.ss1", shots), f"rom_{scene}", mgba)
        # The representative frame is the one the turned page lands on (shot 4
        # = the fifth frame after the `\p` press); the comparison swaps in
        # whichever frame gated worst anyway.
        png = shots / "rom_field_page_f04.png"
    elif scene == "field_scroll":
        run_rom_script(work, rom_field_scroll_scene_lines(
            work / "states" / "house_1f.ss1", shots), f"rom_{scene}", mgba)
        # The representative frame is the one the scroll's first step lands on
        # (shot 1 = the second frame after the `\l` press); the comparison
        # swaps in whichever frame gated worst anyway.
        png = shots / "rom_field_scroll_f01.png"
    elif scene == "field_typing_nl":
        run_rom_script(work, rom_field_typing_nl_scene_lines(
            work / "states" / "house_1f.ss1", shots), f"rom_{scene}", mgba)
        # The representative frame is the one the second line's first glyph
        # lands on (shot 8 = the press frame + 96, the `\n`'s three frames
        # included); the comparison swaps in whichever frame gated worst
        # anyway.
        png = shots / "rom_field_typing_nl_f08.png"
    elif scene == "battle_turn":
        # M1009：第一场战斗的一个回合里逐帧对齐的那一段（招式动画的 20 帧），
        # 同一张 `battle_oaks_lab_rival.ss1`。
        run_rom_script(work, rom_battle_turn_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", shots),
            f"rom_{scene}", mgba)
        png = shots / "rom_battle_turn_f00.png"
    elif scene == "battle_oak_page":
        # M1014：第一场战斗的大木教程页（`gText_InflictingDamageIsKey`）的前
        # 40 帧，同一张 `battle_oaks_lab_rival.ss1`。
        run_rom_script(work, rom_battle_oak_page_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", shots),
            f"rom_{scene}", mgba)
        png = shots / "rom_battle_oak_page_f00.png"
    elif scene == "battle_transition":
        # The same savestate as `field_grass`: Route 1's grass at (12,7).
        run_rom_script(work, rom_battle_transition_scene_lines(
            work / "states" / "route1_grass.ss1", shots), f"rom_{scene}", mgba)
        # The representative frame is the window's first (the first gray blink);
        # the comparison swaps in whichever frame gated worst anyway.
        png = shots / "rom_battle_transition_f00.png"
    elif scene == "battle_transition_slice":
        # M1012: the same Route 1 walk, but the savestate carries a real party
        # (one Lv10 CHARMANDER), so the level rule picks the NORMAL row's first
        # body — `B_TRANSITION_SLICE`.
        run_rom_script(work, rom_battle_transition_slice_scene_lines(
            work / "states" / "route1_slice.ss1", shots), f"rom_{scene}", mgba)
        # The representative frame is the window's first (the first gray blink);
        # the comparison swaps in whichever frame gated worst anyway.
        png = shots / "rom_battle_transition_slice_f00.png"
    elif scene == "battle_transition_trainer":
        # The lab's own savestate (the starter chain's end, (10,5)).
        run_rom_script(work, rom_trainer_transition_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", shots),
            f"rom_{scene}", mgba)
        # The representative frame is the window's first (the first gray blink);
        # the comparison swaps in whichever frame gated worst anyway.
        png = shots / "rom_battle_transition_trainer_f00.png"
    elif scene == "field_grass":
        run_rom_script(work, rom_field_grass_scene_lines(
            work / "states" / "route1_grass.ss1", shots), f"rom_{scene}", mgba)
        # The representative frame is the window's first (content frame 1 = the
        # walk's second frame, the rustle's second); the comparison swaps in
        # whichever frame gated worst anyway.
        png = shots / "rom_field_grass_f00.png"
    elif scene == "field_bump":
        # The bedroom's own savestate (M999): the player at (6,7) facing south
        # with one free tile north and the NES sign behind it — the state M998
        # measured the bump's leg alternation on.
        run_rom_script(work, rom_field_bump_scene_lines(
            work / "states" / "bedroom.ss1", shots), f"rom_{scene}", mgba)
        # The representative frame is the window's first (content frame 1 = the
        # turn beat's second frame); the comparison swaps in whichever frame
        # gated worst anyway.
        png = shots / "rom_field_bump_f00.png"
    elif scene == "field_npc_rank":
        # M1004: the house 1F's own savestate (the player at (10,5) facing down,
        # the mom at (8,4) facing left — the room's only object event).
        run_rom_script(work, rom_field_npc_rank_scene_lines(
            work / "states" / "house_1f.ss1", shots), f"rom_{scene}", mgba)
        # The representative frame is the window's first; the comparison swaps
        # in whichever frame gated worst anyway.
        png = shots / "rom_field_npc_rank_f00.png"
    elif scene == "pokedex_toc":
        run_rom_script(work, rom_pokedex_toc_scene_lines(
            work / "states" / "pallet_outdoor.ss1", png), f"rom_{scene}", mgba)
    elif scene == "pokedex_list":
        run_rom_script(work, rom_pokedex_list_scene_lines(
            work / "states" / "pallet_outdoor.ss1", png), f"rom_{scene}", mgba)
    elif scene == "pokedex_mon":
        run_rom_script(work, rom_pokedex_mon_scene_lines(
            work / "states" / "pallet_outdoor.ss1", png), f"rom_{scene}", mgba)
    elif scene == "pokedex_area":
        run_rom_script(work, rom_pokedex_area_scene_lines(
            work / "states" / "pallet_outdoor.ss1", png), f"rom_{scene}", mgba)
    elif scene == "pokedex_atoz":
        run_rom_script(work, rom_pokedex_atoz_scene_lines(
            work / "states" / "pallet_outdoor.ss1", png), f"rom_{scene}", mgba)
    elif scene == "pokedex_habitat":
        run_rom_script(work, rom_pokedex_habitat_scene_lines(
            work / "states" / "pallet_outdoor.ss1", png), f"rom_{scene}", mgba)
    elif scene == "trainer_card":
        run_rom_script(work, rom_trainer_card_scene_lines(
            work / "states" / "pallet_outdoor.ss1", png), f"rom_{scene}", mgba)
    elif scene == "field_sign":
        run_rom_script(work, rom_field_sign_scene_lines(
            work / "states" / "pallet_outdoor.ss1", png), f"rom_{scene}", mgba)
    elif scene == "intro_oak":
        # The savestate is the parked Oak page itself: a plain load + settle.
        run_rom_script(work, [
            "load " + str(work / "states" / "intro_oak.ss1"),
            f"wait {SETTLE_FRAMES}",
            "shot " + str(png),
        ], f"rom_{scene}", mgba)
    elif scene == "intro_gender":
        # The savestate is the gender question with its BOY/GIRL window:
        # a plain load + settle (nothing on it moves).
        run_rom_script(work, [
            "load " + str(work / "states" / "intro_gender.ss1"),
            f"wait {SETTLE_FRAMES}",
            "shot " + str(png),
        ], f"rom_{scene}", mgba)
    elif scene == "intro_pikachu":
        # The savestate is the typed Pikachu page 1: a plain load + settle. The
        # three pieces' own animation and the cursor's bob ride the port's
        # capture window (ANIMATED_SCENES).
        run_rom_script(work, [
            "load " + str(work / "states" / "intro_pikachu.ss1"),
            f"wait {SETTLE_FRAMES}",
            "shot " + str(png),
        ], f"rom_{scene}", mgba)
    elif scene == "intro_typing":
        # The savestate is the frame before the Oak speech's first message
        # lands, so the window needs no settle or walk: shot i is the frame i
        # after the box's arrival (see rom_intro_typing_scene_lines).
        run_rom_script(work, rom_intro_typing_scene_lines(
            work / "states" / "intro_typing.ss1", shots), f"rom_{scene}", mgba)
        # The representative frame is the one the second line's first glyph
        # lands on (shot 55, `per - 1` frames into the `\n`); the comparison
        # swaps in whichever frame gated worst anyway.
        png = shots / "rom_intro_typing_f55.png"
    elif scene == "intro_pause":
        run_rom_script(work, rom_intro_pause_scene_lines(
            work / "states" / "intro_typing.ss1", shots), f"rom_{scene}", mgba)
        # The representative frame is the one the turned page lands on (shot 0
        # = the frame after the press); the comparison swaps in whichever frame
        # gated worst anyway.
        png = shots / "rom_intro_pause_f00.png"
    elif scene == "intro_nidoran":
        # The savestate is the frame before the ball appears, so the window
        # needs no settle or walk: shot i is the frame i of the release (see
        # rom_intro_nidoran_scene_lines).
        run_rom_script(work, rom_intro_nidoran_scene_lines(
            work / "states" / "intro_nidoran.ss1", shots), f"rom_{scene}", mgba)
        # The representative frame is the mon's landing (shot 66)
        png = shots / "rom_intro_nidoran_f66.png"
    elif scene == "intro_handoff":
        # The savestate is the frame before the press that leaves the third
        # Pikachu page, so the window needs no settle or walk: shot i is the
        # frame i after the press frame (see rom_intro_handoff_scene_lines).
        run_rom_script(work, rom_intro_handoff_scene_lines(
            work / "states" / "intro_handoff.ss1", shots), f"rom_{scene}", mgba)
        # The representative frame is the one the Oak speech's box lands on
        # (shot 288, the ROM's own f289); the comparison swaps in whichever
        # frame gated worst anyway.
        png = shots / "rom_intro_handoff_f288.png"
    elif scene == "intro_guide_handoff":
        # The savestate is the frame before the press that leaves the controls
        # guide's third page, so the window needs no settle or walk: shot i is
        # the frame i after the press frame (see
        # rom_intro_guide_handoff_scene_lines).
        run_rom_script(work, rom_intro_guide_handoff_scene_lines(
            work / "states" / "intro_guide_handoff.ss1", shots),
            f"rom_{scene}", mgba)
        # The representative frame is the last one (the Pikachu page fully up);
        # the comparison swaps in whichever frame gated worst anyway.
        png = shots / "rom_intro_guide_handoff_f119.png"
    elif scene == "intro_guide_turn":
        # The savestate is the frame before the press that turns the guide's
        # first page, so the window needs no settle or walk: shot i is the
        # frame i after the press frame (see rom_intro_guide_turn_scene_lines).
        run_rom_script(work, rom_intro_guide_turn_scene_lines(
            work / "states" / "intro_guide_turn.ss1", shots),
            f"rom_{scene}", mgba)
        # The representative frame is the one the new page's top bar lands on;
        # the comparison swaps in whichever frame gated worst anyway.
        png = shots / "rom_intro_guide_turn_f19.png"
    elif scene == "field_furniture":
        run_rom_script(work, rom_field_furniture_scene_lines(
            work / "states" / "house_1f.ss1", png), f"rom_{scene}", mgba)
    elif scene == "battle_intro":
        run_rom_script(work, rom_battle_intro_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "battle_typing":
        run_rom_script(work, rom_battle_typing_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", shots),
            f"rom_{scene}", mgba)
        # The representative frame is the one the line break lands on (shot 57
        # = the frame the second line's first glyph arrives on once the
        # break's `per - 1` frames are paid, the pre-m898 port's first early
        # frame); the comparison swaps in whichever frame gated worst anyway.
        png = shots / "rom_battle_typing_f57.png"
    elif scene == "battle_move_anim":
        run_rom_script(work, rom_move_anim_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            MOVE_ANIM_FRAME), f"rom_{scene}", mgba)
    elif scene == "battle_move_anim_growl":
        run_rom_script(work, rom_move_anim_growl_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            MOVE_ANIM2_FRAME), f"rom_{scene}", mgba)
    elif scene == "battle_move_anim_pound":
        run_rom_script(work, rom_move_anim_pound_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            MOVE_ANIM10_FRAME), f"rom_{scene}", mgba)
    elif scene == "battle_use_potion":
        run_rom_script(work, rom_use_potion_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png), f"rom_{scene}", mgba)
    elif scene == "battle_move_anim_watergun":
        run_rom_script(work, rom_move_anim_watergun_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            MOVE_ANIM4_FRAME), f"rom_{scene}", mgba)
    elif scene == "battle_move_anim_jumpkick":
        run_rom_script(work, rom_move_anim_jumpkick_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            MOVE_ANIM5_FRAME), f"rom_{scene}", mgba)
    elif scene == "battle_move_anim_stringshot":
        run_rom_script(work, rom_move_anim_stringshot_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            MOVE_ANIM6_FRAME), f"rom_{scene}", mgba)
    elif scene == "battle_move_anim_earthquake":
        run_rom_script(work, rom_move_anim_earthquake_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            MOVE_ANIM7_FRAME), f"rom_{scene}", mgba)
    elif scene == "battle_move_anim_earthquake_terrain":
        run_rom_script(work, rom_move_anim_earthquake_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            MOVE_ANIM8_FRAME, MOVE_ANIM8_PRESS_OFFSET), f"rom_{scene}", mgba)
    elif scene == "battle_move_anim_fissure":
        run_rom_script(work, rom_move_anim_fissure_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            MOVE_ANIM9_FRAME), f"rom_{scene}", mgba)
    elif scene == "battle_move_anim_sting":
        run_rom_script(work, rom_move_anim_sting_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            MOVE_ANIM3_FRAME), f"rom_{scene}", mgba)
    elif scene == "battle_throw":
        run_rom_script(work, rom_battle_throw_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", shots),
            f"rom_{scene}", mgba)
        png = shots / f"rom_battle_throw_f{(SCENE_THROW_FRAMES - 1) // 2:02d}.png"
    elif scene == "battle_sendout":
        run_rom_script(work, rom_sendout_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png,
            shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    elif scene == "double_battle":
        # The DOUBLE BATTLE scene's savestate is `states/double.ss1` (the
        # setup saves it under the battle's name, not the scene's): the action
        # menu is up over a settled board, so a plain load + settle is the
        # whole drive. Everything on this screen idles — the healthbox bounce
        # and Charmander's flame — which is why the scene docks the animation
        # phase instead of comparing one fixed frame (ANIMATED_SCENES).
        run_rom_script(work, [
            "load " + str(work / "states" / "double.ss1"),
            f"wait {SETTLE_FRAMES}",
            "shot " + str(png),
        ], f"rom_{scene}", mgba)
    elif scene == "save_prompt":
        # The save dialog (M629): START opens the menu on BAG, two DOWNs reach
        # SAVE, and the press brings up the stats window with "Would you like
        # to save the game?" and its YES/NO.
        run_rom_script(work, [
            "load " + str(work / "states" / "bedroom.ss1"),
            "wait 30",
            "tap start",
            "wait 90",
            "tap down",
            "wait 20",
            "tap down",
            "wait 20",
            "tap a",
            "wait 180",
            "shot " + str(png),
        ], f"rom_{scene}", mgba)
    elif scene == "evolution":
        run_rom_script(work, rom_evolution_scene_lines(
            work / "states" / "battle_oaks_lab_rival.ss1", png), f"rom_{scene}", mgba)
    elif scene == "battle_oaks_lab_rival":
        run_rom_script(work, rom_battle_scene_lines(
            state, png, shots / f"rom_{scene}_stability.png"), f"rom_{scene}", mgba)
    else:
        run_rom_script(work, [
            "load " + str(state),
            f"wait {SETTLE_FRAMES}",
            "shot " + str(png),
        ], f"rom_{scene}", mgba)
    require(png.exists(), f"rom scene {scene}: no screenshot")
    return png


# ── Rust side ───────────────────────────────────────────────────────────

# The party page's bouncing icon (M859).  The ROM's icon is a sprite whose
# `SpriteCB_BouncePartyMonIcon` reads `UpdateMonIconFrame`: the raised pose
# (`y2 = -3`, the sheet's first frame) holds 7 frames and the lowered one
# (`+1`, the second frame) 8, a 15-frame cycle starting on the page's *first*
# animated frame — the one where `CB2_UpdatePartyMenu` takes over, i.e. the
# fade-in's own first frame (tools/mgba/party_probe.lua: the icon's first
# bounce lands on frame 30790, and its flips run 30797/30805/30812/… — a
# rock-steady 8-7 lattice with no lost frames).  The port's `party_age` counts
# from that same frame, so the scene anchors its capture on the icon's clock:
# the savestate's shot is 200 frames past the first bounce (frame 30990), and
# 200 % 15 = 5 — five frames into the raised hold, which is where the ROM's own
# frame sits too.
#
# The action window's capture is 103 frames later (`party_age` 303, 303 % 15 =
# 3): the raised hold again, and its 7 frames are one still image, so the two
# captures cannot tell 3 from 5.  The ROM's *own* second press stalls its icon
# 5 frames — the probe with the press reaches frame 31084 on the lattice
# 31080 + 15k, the free-running one puts the same frame at 31080 + 9 (the
# lowered hold) — so the port, which keeps counting, is 5 frames ahead of the
# ROM on that screen.  Both sit inside the hold, which is why the scene is
# 0 px; the stall is recorded here rather than modelled, and a future milestone
# that wants the window's own animation should start from this measurement.
PARTY_ICON_CAPTURE_AGE = 200


def wait_party_icon_age(g, age=PARTY_ICON_CAPTURE_AGE, max_frames=400):
    """Step until the party page's own clock (`menu.party_age`) passes `age`.
    The two drives reach the page at different frame counts — the ROM's menu
    fade and party construction are its own — so a fixed `step` on this side
    lands on a different *icon phase*, which is 276 px of the sprite."""
    for _ in range(max_frames):
        menu = g.st().get("menu") or {}
        if menu.get("state") == "party" and menu.get("party_age", 0) >= age:
            return
        g.step(1)
    raise AssertionError(f"the party page never reached icon age {age}")


def rust_walk_into_rival_battle(g, moves=None, hp=None):
    """The Oak's-lab rival battle's own way in (M857, shared by M859): the
    savestate's story state as two var writes — the real starter scene's
    `VAR_STARTER_MON` (2 = CHARMANDER) and the lab's own
    `VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB = 3` — a warp to (6,7), then
    the map's walk-on trigger row.

    Talking to the rival is *not* how the battle starts: his script only
    branches on that map var ("Gramps isn't around" / "My POKéMON looks
    tougher"), and it is stepping onto (6,8) that runs
    `…_RivalBattleTriggerMid` → `…_RivalBattle` → `trainerbattle_earlyrival`
    (data/maps/PalletTown_ProfessorOaksLab/scripts.inc:270-333).  The port
    reads the same corpus scripts, so the injection stands in for the scene's
    two vars and walks the row like the ROM's own drive does.

    The savestate's starter is a Lv5 CHARMANDER with 20 max HP and a male
    gender — both rolled at gift time (ScriptGiveMon leaves the IVs at 0 but
    rolls the personality, so HP/IV and gender are RNG on the ROM side).
    Feeding IVs pins our side's observable state to the same values (HP IV >=
    24 → 20 HP; the derived personality's low byte >= Charmander's 31 gender
    ratio → male) so the frame diff measures rendering, not the two RNG
    rolls. If the ROM setup script ever changes, these freeze with it.

    The savestate's rival was named "AAAAAAA" (seven A's) when the harness
    recorded it, and the greeting prints that name rather than the roster
    row's own (battle_message.c:2074: the rival classes expand
    PLACEHOLDER_ID_RIVAL), so ours has to carry it too.

    `moves` overrides the starter's level-up moveset: the ROM-side twin of it
    is the `set_move` fixture, which rewrites the party slot's own attacks
    substruct (Poison Sting is not in a Lv5 CHARMANDER's learnset on either
    side)."""
    g.cmd(cmd="set_name", who="rival", value="AAAAAAA")
    g.cmd(cmd="set_var", name="VAR_STARTER_MON", value=2)
    g.cmd(cmd="set_var", name="VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", value=3)
    g.cmd(cmd="warp", map="PalletTown_ProfessorOaksLab", x=6, y=7)
    give = dict(
        cmd="give_pokemon",
        species="CHARMANDER",
        level=5,
        ivs=[31, 31, 31, 31, 31, 31],
    )
    if moves is not None:
        give["moves"] = moves
    if hp is not None:
        # M868's item scene: the starter is handed out hurt so a healing item
        # has something to heal (the ROM's twin is the `set_hp` fixture).
        give["hp"] = hp
    g.cmd(**give)
    g.cmd(cmd="set_flag", name="starter_chosen", value=True)
    g.step(30)
    # A debug warp keeps whatever facing the drive had, and the press that
    # turns is spent on `PlayerTurnInPlace`'s beat (M994) — face south first,
    # then the press is the walk it means to be.
    g.face("down")
    g.d.press("down")
    g.step(18)               # onto (6,8), the trigger row
    # The row's own boxes page with A (the rival's line, then the battle's
    # lead-in); the battle screen itself is what the caller drives.
    for _ in range(40):
        s = g.st()
        if s["mode"] in ("battle", "dbattle"):
            break
        if s["mode"] == "dialog":
            g.tap("a")
        else:
            g.step(10)
    g.wait("battle", 300)


def rust_enter_rival_battle(g, shots, pngs, capture_sendout, capture_throw=False,
                           moves=None, hp=None):
    """Drive a *fresh* battle to the rival's action menu (M583/M584):
    `rust_walk_into_rival_battle`'s injection and walk-on row, then real
    inputs paging the intro down to the menu.  Each move-animation scene gets
    its own battle so both start from the savestate's state (full HP);
    running them as consecutive turns of one battle would compare different
    HP bars."""
    rust_walk_into_rival_battle(g, moves=moves, hp=hp)
    # Indoor terrain (battle_bg.c: gym/lab interiors share the
    # indoor background) — pinned so a terrain regression is loud.
    require(g.st()["battle"]["terrain"] == BATTLE_TERRAIN_INDOOR,
            f"rust battle terrain {g.st()['battle']['terrain']}")
    g.step(30)
    g.tap("a")               # skip the intro's lead-in
    g.step(10)
    g.tap("a")               # fast-forward the typed greeting
    g.step(10)
    g.tap("a")               # page the greeting into the FOE's throw
    # The send-out (docs/regression-m420/421) runs twice: "RIVAL
    # AAAAAAA sent out SQUIRTLE!" types out and the rival throws, then
    # "Go! CHARMANDER!" types out and the player throws. Each line is
    # four frames a character plus the script's SEND_OUT_LEAD beat,
    # then its 147-frame timeline — presses are ignored throughout, so
    # the drive walks both out (a tap spends 13 frames).
    # That tap pages the greeting into the FOE's line ("RIVAL
    # AAAAAAA sent out SQUIRTLE!" — thirty-one characters at four
    # frames each) plus the script's SEND_OUT_LEAD beat, then the foe's
    # throw's 147 frames; the next tap puts "Go! CHARMANDER!" up (fifteen
    # characters plus the same beat, then our throw).
    g.step(130)
    g.step(160)
    g.tap("a")               # foe done -> "Go! CHARMANDER!"
    if capture_sendout or capture_throw:
        # The throw's own clock: t = 0 is 66 frames past the tap (the "Go!"
        # message's typing plus `SEND_OUT_LEAD`'s 18 — measured off the ROM's
        # own mapping in docs/regression-m420 and re-confirmed by M917's capture
        # at `walk_to(116)`, which lands 12 frames late if this is read as 78.
        # M921 re-derived it from the whole timeline and it stands: with 18 the
        # port's send-out *starts* on the ROM's own first moving frame
        # (docs/regression-m921 §2).
        clock = [-66]

        def walk_to(target):
            if target > clock[0]:
                g.step(target - clock[0])
                clock[0] = target

        if capture_throw:
            # The window (M1005) carries the whole send-out, so the send-out
            # scene's own frame is *inside* it: share that capture instead of
            # walking the clock back (which the throw's grid cannot do). The
            # frame is the same one the separate drive below takes — its clock
            # 123, the send-out's t=124 (M917's `walk_to(116)` + the M916
            # clock's 6, and the `capture_frame` reads the frame the clock
            # sites it on).
            walk_to(SCENE_THROW_FIRST)
            for i in range(SCENE_THROW_FRAMES):
                png = shots / f"ours_battle_throw_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs[f"battle_throw_f{i:02d}"] = png
                if capture_sendout and SCENE_THROW_FIRST + i == 123:
                    # …and give it the same evidence file name the separate
                    # drive would: the copy is of the very bytes captured
                    # above, not a second capture of a later frame.
                    sendout_png = shots / "ours_battle_sendout.png"
                    shutil.copyfile(png, sendout_png)
                    pngs["battle_sendout"] = sendout_png
                if i + 1 < SCENE_THROW_FRAMES:
                    walk_to(SCENE_THROW_FIRST + i + 1)
        if capture_sendout and "battle_sendout" not in pngs:
            # t=116 of the throw: the mon coloured, the boxes in, the fade
            # still to come (docs/regression-m420's window, +6 for the M916
            # clock).
            walk_to(123)
            png = shots / "ours_battle_sendout.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["battle_sendout"] = png
        walk_to(160)             # walk the rest of the timeline out
    else:
        g.step(66 + 160)
    g.tap("a")               # send-out -> menu (the ROM's settled frame)
    # The battle-start party tray fades out when the intro clears
    # (32 frames, battle_interface.c Task_HidePartyStatusSummary) and
    # the player's side starts bouncing (DoBounceEffect from the action
    # menu's input handler: the healthbox and mon ride a 256/7-frame
    # sine, indices 128 and 192, +7 a frame). The ROM's action-menu
    # frame carries index 88 (the box at its y2 = 1 rest place, the mon
    # at y2 = 0 one pixel up); our tap's bounce starts on its first
    # frame, so stepping 12 + 55 = 67 frames lands index 85 — the same
    # two phases (docs/regression-m418).
    g.step(55)
    st = g.st()
    require(st["battle"]["phase"] == "menu",
            f"rust battle not on the menu: {st['battle']['phase']}")


def rust_shake_anim_frame(shots, pngs, move, stop_frame, terrain_x):
    """M881/M882: one frame of a move whose animation shakes the terrain
    (`AnimTask_HorizontalShake`), on its own fresh battle like the other move
    scenes — the starter is handed the move in slot 1 (the ROM-side twin is the
    `set_move` fixture) and the A picks that slot.  The move scenes either side
    of these all stop on their own *content*; these stop on the animation's own
    frame number instead, because the frames they compare are a frame apart: the
    frame the terrain's write lands on (the battlers' own `x2` is still a frame
    behind, `MoveAnim::drawn_mon_sprite_offsets`) and the one after it.

    The A that picks the move is driven *without* the usual idle gap and every
    following frame is read, so the animation's first frames are all seen —
    with `Game.tap`'s thirteen frames the drive would open on frame 12."""
    label = "Move_" + move
    g = Game()
    try:
        rust_enter_rival_battle(g, shots, pngs, False, moves=[move, "GROWL"])
        g.tap("a")               # FIGHT
        g.step(81)               # the ROM's own 94-frame move-list gap
        g.d.drive(["a"], frames=1)   # pick the move, no idle gap after it
        for _ in range(600):
            st = g.st()
            anim = (st.get("battle") or {}).get("anim") or {}
            if anim.get("label") == label and anim.get("frame") == stop_frame:
                # The compared frames sit on the first write's stretch: a drive
                # that landed on the wrong phase must not compare.
                require(anim.get("terrain_x") == terrain_x,
                        f"{label} frame {stop_frame}: "
                        f"gBattle_BG3_X = {anim.get('terrain_x')}")
                return g
            g.step(1)
        raise AssertionError(
            f"{label}: never reached frame {stop_frame}")
    except BaseException:
        g.close()
        raise


def leave_pc_terminal(g):
    """B out of whatever the field terminal (`MB_PC`) is showing, as many
    times as the chain needs.

    The boxes ask `Task_OnBPressed`'s 「Continue BOX?」 first — and its default
    is YES, so B alone would just close the prompt again; `pc_leaving` says it
    is up and DOWN + A answers NO, which runs the CRT turn-off back to the
    storage root menu.  From there B is `MENU_B_PRESSED`, which ends the
    storage system and hands the frame back to M890's selector; the selector's
    own B is `SCR_MENU_CANCEL` = `EventScript_TurnOffPC`, the field again."""
    for _ in range(8):
        if g.st().get("mode") != "pc":
            break
        g.tap("b")
        g.step(30)
        if g.st().get("pc_leaving") is not None:
            g.tap("down")
            g.step(6)
            g.tap("a")
            g.step(120)
    require(g.st().get("mode") != "pc", "the field terminal never closed")


def rust_scenes(work, shots, scenes, save_name="ours.json"):
    """Construct the same logical states through the debug server with
    real inputs (m01 intro drive), capturing frames at the settled tiles."""
    pngs = {}
    g = Game(save_path=work / save_name)
    booted = False
    try:
        if "battle_intro" in scenes:
            # The intro scene needs the battle's first frames, so it runs
            # before the others; it leaves a battle running, so the game gets
            # a fresh boot for whatever follows.
            if not booted:
                m01_boot(g)
                booted = True
            # M859: the way in is `rust_walk_into_rival_battle` — the lab's own
            # two vars and its walk-on trigger row, the same injection the
            # other battle scenes use. It used to warp to (5,5) and talk to the
            # rival, which that map's script no longer answers with a battle
            # (the talk row only branches on `VAR_MAP_SCENE_…`; the battle is
            # the (6,8) trigger row, scripts.inc:270-333). The scene stopped
            # reaching its battle at M719 and the oracle was not run as a whole
            # between then and now, which is why it only showed up here.
            rust_walk_into_rival_battle(g)
            # Stopped at our frame 338 = the tray's age 218 — the ROM's own
            # age at its capture (docs/regression-m419: the drive's frame
            # numbering puts the tray's first draw at frame 737 and the shot at
            # 955; the greeting types from that same frame at four frames a
            # character, so 218 frames in it is long complete and the cursor is
            # up). Our battle screen appears without the ROM's lead-in, so our
            # clock is the ROM's tray clock + 120 (docs/regression-m415).
            g.step(338)
            st = g.st()
            require(st["battle"]["phase"] == "intro",
                    f"rust battle not on the intro: {st['battle']['phase']}")
            png = shots / "ours_battle_intro.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["battle_intro"] = png

        if "battle_typing" in scenes:
            # The battle box's printer mid-message (M898), on its own server
            # for the same reason `battle_intro` gets one (it leaves a battle
            # running). The way in is the same injection; the captures start
            # on our frame 119, the frame the ROM's drive's first `shot` lands
            # on — the message box's window and the tray with it (the same
            # clock mapping the `battle_intro` screenshot above uses: our
            # frame 120 is the ROM's tray frame, and every frame of this
            # window is one capture, no press in it at all, so the printer's
            # beat is the only thing moving).
            if not booted:
                m01_boot(g)
                booted = True
            rust_walk_into_rival_battle(g)
            # Our frame 119 = the ROM's window's first frame (the tray's own
            # frame, the clock the `battle_intro` mapping above is built on),
            # then one capture a frame with no input at all.
            g.step(BATTLE_TYPING_PORT_FRAME)
            for i in range(SCENE_BATTLE_TYPING_FRAMES):
                png = shots / f"ours_battle_typing_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs[f"battle_typing_f{i:02d}"] = png
                g.step(1)
            pngs["battle_typing"] = pngs["battle_typing_f00"]

        if "bedroom" in scenes:
            m01_boot(g)
            booted = True
            require(g.pos() == ("PalletTown_PlayersHouse_2F", 6, 6),
                    f"rust intro end {g.pos()}")
            # The intro leaves the player facing up; pay the turn beat first
            # (M994) so the press below is the step it means to be.
            g.face("down")
            g.d.press("down")
            g.step(18 + SETTLE_FRAMES)
            require(g.pos() == ("PalletTown_PlayersHouse_2F", 6, 7),
                    f"rust bedroom step {g.pos()}")
            png = shots / "ours_bedroom.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["bedroom"] = png
        if "house_1f" in scenes:
            g.nav_to(10, 7)
            g.nav_to(10, 3)
            g.d.press("up")          # onto the stair warp (door-style bump)
            g.step(180)
            g.wait("control_ready", 600)
            require(g.pos()[0] == "PalletTown_PlayersHouse_1F",
                    f"rust 1F descent {g.pos()}")
            g.nav_to(10, 5)
            png = shots / "ours_house_1f.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["house_1f"] = png
        if "pallet_outdoor" in scenes:
            if "house_1f" not in scenes:
                g.nav_to(10, 7)
                g.nav_to(10, 3)
                g.d.press("up")
                g.step(180)
                g.wait("control_ready", 600)
            # Walk onto the exit mat (4,8) from above (the same recipe the
            # playthrough uses) and out through the door cutscene.
            g.nav_to(4, 7)
            g.face("down")
            g.d.press("down")
            g.step(120)
            g.wait("control_ready", 600)
            require(g.pos() == ("PalletTown", 6, 7), f"rust door exit {g.pos()}")
            # The door cutscene leaves the player facing the doorway (up): the
            # turn's beat comes first (M994), then this press steps south.
            g.face("down")
            g.d.press("down")
            g.step(18 + SETTLE_FRAMES)
            require(g.pos() == ("PalletTown", 6, 8), f"rust outdoor settle {g.pos()}")
            # Let our map-name banner finish its popup too (the ROM side waits
            # out its own before the capture).
            g.step(240)
            # One capture per animation phase (16-frame cycles): the
            # comparison picks the frame whose phase matches the ROM's.
            for i in range(16):
                png = shots / f"ours_pallet_outdoor_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("pallet_outdoor", png)
                pngs[f"pallet_outdoor_f{i:02d}"] = png
                g.step(1)
        if "double_battle" in scenes:
            # Route 12's young couple, the game's only two-on-two trainer
            # battle. The ROM's savestate carries the lab starter (Lv6, 22/22
            # HP, male, 205 EXP) duplicated into party slot 1, because
            # `trainerbattle_double` refuses a one-mon party; ours is handed
            # the same pair with the parameters docs/regression-m454 pinned
            # for that starter, so the diff measures the battle screen and not
            # two different mons.
            # The ROM's player stands on the pier tile west of Gia (18,64);
            # ours lands on the same tile, so the battle's terrain comes from
            # the same metatile on both sides.
            g.cmd(cmd="warp", map="Route12", x=18, y=64)
            g.step(20)
            for _ in range(2):
                g.cmd(cmd="give_pokemon", species="CHARMANDER", level=6,
                      ivs=[22, 13, 14, 20, 6, 22], exp=205,
                      ot_name="AAAAAAA", met_place="PALLET TOWN", met_level=5,
                      ot_id=11291)
            g.step(6)
            g.tap("right")           # face Gia (19,64): the tile is hers, so
            g.tap("a")               # the tap only turns; trainerbattle_double
            g.wait("battle", 600)
            # The intro's pages: both parties' trays, the two throws and the
            # foes' line. The ROM drive spends ten presses on the same pages,
            # then one more that clears the line and opens the action menu.
            for _ in range(3):
                g.tap("a", gap=4)
                g.step(50)
            # The press that opens the action menu. The ROM's capture is 60
            # frames past its own such press; the phase window below starts 63
            # past ours, and the comparison docks the phase (ANIMATED_SCENES)
            # so the healthbox bounce and the flame line up.
            g.tap("a", gap=4)
            g.step(50)
            for i in range(16):
                png = shots / f"ours_double_battle_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("double_battle", png)
                pngs[f"double_battle_f{i:02d}"] = png
                g.step(1)
        if ("field_party" in scenes or "field_party_menu" in scenes
                or "summary_info" in scenes or "summary_skills" in scenes
                or "summary_moves" in scenes or "summary_moves_info" in scenes
                or "summary_flip" in scenes):
            # The field POKéMON page: the ROM's own party here is the starter
            # at level 6 with 22/22 HP (31 IVs, male, no status/item), so the
            # engine's side is given exactly that; the menu opens on POKéDEX
            # (ours has the entry) and one DOWN reaches POKéMON.
            # Scene isolation: the earlier scenes left mons (and a menu)
            # behind, so the party is emptied and the page rolled back before
            # the lab is warped in — and emptied again at the end, so the
            # battle scenes that follow hand out their own starter alone.
            for _ in range(4):
                g.tap("b")
            g.step(30)
            g.wait("control_ready", 300)
            g.cmd(cmd="reset_party")
            g.cmd(cmd="warp", map="PalletTown_ProfessorOaksLab", x=5, y=5)
            # The ROM's savestate mon is Lv6 with 22/22 HP and the stats the
            # SKILLS page prints (12/11/13/10/14 under RASH); the IVs below are
            # one of the many sets that produce exactly those numbers through
            # the engine's deterministic personality stand-in (RASH = 19,
            # non-shiny against OT 11291, male for Charmander's ratio), and its
            # own EXP is 205 — the level's band starts at 179, the rest is the
            # tutorial battle's (docs/regression-m454).
            g.cmd(cmd="give_pokemon", species="CHARMANDER", level=6,
                  ivs=[22, 13, 14, 20, 6, 22],
                  exp=205,
                  # The ROM's own mon carries its OT name, id and met data;
                  # the engine's own flows never set them, so the harness
                  # supplies what the summary's INFO page prints (it is the
                  # page under test, docs/regression-m453).
                  ot_name="AAAAAAA", met_place="PALLET TOWN", met_level=5,
                  ot_id=11291)
            g.step(20)
            g.wait("control_ready", 300)
            g.tap("start")
            g.step(90)
            g.tap("down")
            g.step(20)
            g.tap("a")
            wait_party_icon_age(g)
            png = shots / "ours_field_party.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["field_party"] = png
            if ("field_party_menu" in scenes or "summary_info" in scenes
                    or "summary_skills" in scenes or "summary_moves" in scenes
                    or "summary_moves_info" in scenes or "summary_flip" in scenes):
                # The mon's action window (`DisplaySelectionWindow`): A opens
                # it and the page's message becomes the window's own line.
                g.tap("a")
                g.step(90)
                if "field_party_menu" in scenes:
                    png = shots / "ours_field_party_menu.png"
                    g.cmd(cmd="capture_frame", path=str(png))
                    pngs["field_party_menu"] = png
            if ("summary_info" in scenes or "summary_skills" in scenes
                    or "summary_moves" in scenes or "summary_moves_info" in scenes
                    or "summary_flip" in scenes):
                # A on the window's first row (SUMMARY) opens the summary's
                # INFO page (docs/regression-m453).
                g.tap("a")
                g.step(100)
                if "summary_info" in scenes:
                    png = shots / "ours_summary_info.png"
                    g.cmd(cmd="capture_frame", path=str(png))
                    pngs["summary_info"] = png
                if "summary_flip" in scenes:
                    # The page flip (`PokeSum_FlipPages`): one held frame, then
                    # one capture per frame — the same frames the ROM's own
                    # script shots — first forwards (RIGHT) and then, from the
                    # settled SKILLS page, backwards (LEFT)
                    # (docs/regression-m465/466).
                    half = SEQUENCE_FRAMES // 2
                    for press, first in (("right", 0), ("left", half)):
                        if first:
                            g.step(60)
                        g.d.drive([press], frames=1)
                        for i in range(first, first + half):
                            png = shots / f"ours_summary_flip_f{i:02d}.png"
                            g.cmd(cmd="capture_frame", path=str(png))
                            pngs[f"summary_flip_f{i:02d}"] = png
                            g.d.step(1)
                    g.step(60)
                if ("summary_skills" in scenes or "summary_moves" in scenes
                        or "summary_moves_info" in scenes):
                    # RIGHT walks to the SKILLS page (docs/regression-m454) —
                    # the flip scene leaves the page back on INFO (its second
                    # half flips backwards), so the walk is always needed.
                    g.tap("right")
                    g.step(100)
                    if "summary_skills" in scenes:
                        png = shots / "ours_summary_skills.png"
                        g.cmd(cmd="capture_frame", path=str(png))
                        pngs["summary_skills"] = png
                if "summary_moves" in scenes or "summary_moves_info" in scenes:
                    # …and another to the KNOWN MOVES page (docs/regression-m455).
                    g.tap("right")
                    g.step(100)
                    if "summary_moves" in scenes:
                        png = shots / "ours_summary_moves.png"
                        g.cmd(cmd="capture_frame", path=str(png))
                        pngs["summary_moves"] = png
                if "summary_moves_info" in scenes:
                    # A opens the selected move's own page (docs/regression-m456).
                    g.tap("a")
                    g.step(100)
                    png = shots / "ours_summary_moves_info.png"
                    g.cmd(cmd="capture_frame", path=str(png))
                    pngs["summary_moves_info"] = png
                for _ in range(2):
                    g.tap("b")
                g.step(30)
            for _ in range(4):
                g.tap("b")          # close the menu again
            g.step(30)
            g.cmd(cmd="reset_party")

        if "menu_start" in scenes:
            # The ROM side reloads the bedroom savestate, so ours has to stand
            # on the same tile whatever the earlier scenes left behind (the
            # shared drive walks outside and into the rival battle).
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown_PlayersHouse_2F", x=6, y=7)
            g.step(30)
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            # The savestate's menu is scrolled to its bottom slice with the
            # cursor on BAG, and its drive ends on OPTION. Walk ours to the
            # bottom (EXIT scrolls the list) and back up one row, which lands
            # on the same row with the same scroll.
            for _ in range(8):
                g.d.press("down")
                g.step(6)
            g.d.press("up")
            g.step(6)
            png = shots / "ours_menu_start.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["menu_start"] = png
        if "option_menu" in scenes:
            # Like menu_start: self-sufficient from the bedroom tile whatever
            # the earlier scenes left. The START cursor starts on POKéDEX, so
            # walking to the top first then five rows down lands on OPTION
            # (row 5 of the seven).
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown_PlayersHouse_2F", x=6, y=7)
            g.step(30)
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            for _ in range(8):
                g.d.press("up")
                g.step(6)
            for _ in range(5):
                g.d.press("down")
                g.step(6)
            g.d.press("a")
            # OPTION's own entry (M655): the START menu's 16-frame fade-out, its
            # 34-frame load and a 16-frame fade-in — the screen is not up for
            # ~66 frames.
            g.step(120)
            png = shots / "ours_option_menu.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["option_menu"] = png
        if "pokedex_toc" in scenes:
            # The table of contents is the dex's entry, so the port only needs
            # the flag and the same ten seen/caught species the ROM's `set_dex`
            # writes (the scroll arrow bobs, so the capture is a window).
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown", x=6, y=8)
            g.step(30)
            g.cmd(cmd="set_flag", name="got_pokedex", value=True)
            g.cmd(cmd="set_dex", seen=ROM_DEX_NAMES, caught=ROM_DEX_NAMES)
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            g.d.press("a")
            g.step(180)
            for i in range(64):
                png = shots / f"ours_pokedex_toc_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("pokedex_toc", png)
                pngs[f"pokedex_toc_f{i:02d}"] = png
                g.step(1)
        if "pokedex_list" in scenes:
            # NUMERICAL MODE's list (M667): the table of contents' drive plus
            # one more A. The list fades in from white and its scroll arrow
            # bobs, so the capture is a window like the toc's.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown", x=6, y=8)
            g.step(30)
            g.cmd(cmd="set_flag", name="got_pokedex", value=True)
            g.cmd(cmd="set_dex", seen=ROM_DEX_NAMES, caught=ROM_DEX_NAMES)
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            g.d.press("a")
            g.step(180)
            g.d.press("a")
            g.step(180)
            for i in range(64):
                png = shots / f"ours_pokedex_list_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("pokedex_list", png)
                pngs[f"pokedex_list_f{i:02d}"] = png
                g.step(1)
        if "pokedex_mon" in scenes:
            # The mon page (M668): the list's drive plus one more A on its
            # first row. Static once the 16-frame fade in from white is done,
            # so one settled capture is enough.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown", x=6, y=8)
            g.step(30)
            g.cmd(cmd="set_flag", name="got_pokedex", value=True)
            g.cmd(cmd="set_dex", seen=ROM_DEX_NAMES, caught=ROM_DEX_NAMES)
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            g.d.press("a")
            g.step(180)
            g.d.press("a")
            g.step(180)
            g.d.press("a")
            g.step(180)
            png = shots / "ours_pokedex_mon.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["pokedex_mon"] = png
        if "pokedex_area" in scenes:
            # The habitat page (M669): the mon page's drive plus one more A.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown", x=6, y=8)
            g.step(30)
            g.cmd(cmd="set_flag", name="got_pokedex", value=True)
            g.cmd(cmd="set_dex", seen=ROM_DEX_NAMES, caught=ROM_DEX_NAMES)
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            g.d.press("a")
            g.step(180)
            g.d.press("a")
            g.step(180)
            g.d.press("a")
            g.step(180)
            g.d.press("a")
            g.step(180)
            png = shots / "ours_pokedex_area.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["pokedex_area"] = png
        if "pokedex_habitat" in scenes:
            # The first habitat page (M671): one DOWN on the table of
            # contents, then A. The plate's cursor colour and the flip arrows
            # both run 16-frame cycles, so the capture is a window.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown", x=6, y=8)
            g.step(30)
            g.cmd(cmd="set_flag", name="got_pokedex", value=True)
            g.cmd(cmd="set_dex", seen=ROM_DEX_NAMES, caught=ROM_DEX_NAMES)
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            g.d.press("a")
            g.step(180)
            g.d.press("down")
            g.step(10)
            g.d.press("a")
            g.step(180)
            for i in range(64):
                png = shots / f"ours_pokedex_habitat_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("pokedex_habitat", png)
                pngs[f"pokedex_habitat_f{i:02d}"] = png
                g.step(1)
        if "pokedex_atoz" in scenes:
            # A TO Z MODE (M670): the table of contents' ▶ walks eleven rows
            # down (it skips the headings) and A opens the list, whose scroll
            # arrow bobs like the numerical one's.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown", x=6, y=8)
            g.step(30)
            g.cmd(cmd="set_flag", name="got_pokedex", value=True)
            g.cmd(cmd="set_dex", seen=ROM_DEX_NAMES, caught=ROM_DEX_NAMES)
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            g.d.press("a")
            g.step(180)
            for _ in range(11):
                g.d.press("down")
                g.step(10)
            g.d.press("a")
            g.step(180)
            for i in range(64):
                png = shots / f"ours_pokedex_atoz_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("pokedex_atoz", png)
                pngs[f"pokedex_atoz_f{i:02d}"] = png
                g.step(1)
        if "trainer_card" in scenes:
            # The card replaces the field entirely, so the port only has to
            # stand somewhere the START menu opens; the ROM side walks its
            # Pallet Town savestate to the same row. The card's numbers are
            # the capture's own (`ROM_TRAINER_CARD_FIXTURE`).
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown", x=6, y=8)
            g.step(30)
            g.cmd(cmd="set_name", who="player", value=ROM_TRAINER_CARD_FIXTURE["name"])
            g.cmd(cmd="set_money", amount=ROM_TRAINER_CARD_FIXTURE["money"])
            # The card scene's ROM savestate has no Pokédex (its card leaves
            # the POKéDEX row blank, src/trainer_card.c:1264), while the
            # shared port drive has one by now — clear it so both sides show
            # the same card.
            g.cmd(cmd="set_flag", name="got_pokedex", value=False)
            g.cmd(
                cmd="set_trainer_card",
                trainer_id=ROM_TRAINER_CARD_FIXTURE["trainer_id"],
                play_frames=ROM_TRAINER_CARD_FIXTURE["play_frames"],
            )
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            for _ in range(12):
                g.d.press("up")
                g.step(6)
            for _ in range(3):
                g.d.press("down")
                g.step(6)
            g.d.press("a")
            # The card's own entry: the START menu's fade-out, its 28-frame
            # load and the flip-in, ~120 frames.
            g.step(180)
            # `BlinkTimeColon` toggles the TIME separator every 61 frames
            # (src/trainer_card.c:1611), so the capture window has to cover a
            # whole period for the phase docking to find the ROM's.
            for i in range(64):
                png = shots / f"ours_trainer_card_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("trainer_card", png)
                pngs[f"trainer_card_f{i:02d}"] = png
                g.step(1)
        if "pokecenter" in scenes:
            # The same counter, reached with the debug warp: the ROM side
            # walks there, the port stands where that walk ends.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="ViridianCity_PokemonCenter_1F", x=7, y=4)
            g.face("up")
            g.step(30)
            png = shots / "ours_pokecenter.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["pokecenter"] = png
        if "option_menu_fade" in scenes:
            # Same walk, stopped on the fade's y = 8 frame: the entry draws
            # y = 16 and `UpdateNormalPaletteFade`'s BG/OBJ alternation steps
            # it every *other* frame, so seven frames land on y = 8
            # (docs/regression-m642).
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown_PlayersHouse_2F", x=6, y=7)
            g.step(30)
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            for _ in range(8):
                g.d.press("up")
                g.step(6)
            for _ in range(5):
                g.d.press("down")
                g.step(6)
            g.d.press("a")
            # The ROM's frame of this scene is y = 8 of OPTION's own fade-in
            # (its drive waits 52 frames after the press). The port's entry
            # walks the same ladder now, so wait for the same y instead of
            # guessing: `menu.fade_y` is the state's own reading (M655).
            for _ in range(120):
                m = (g.st() or {}).get("menu") or {}
                if m.get("entry") == "fade-in" and m.get("fade_y") == 8:
                    break
                g.step(1)
            png = shots / "ours_option_menu_fade.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["option_menu_fade"] = png
        if "bag_open" in scenes:
            # Self-sufficient like menu_start: whatever the earlier scenes left
            # (an open menu, a closed one, a battle), stand in the bedroom and
            # walk the cursor from the top.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown_PlayersHouse_2F", x=6, y=7)
            g.step(30)
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            # The START cursor starts on POKéDEX; BAG is the third row.
            for _ in range(7):
                g.d.press("up")
                g.step(6)
            for _ in range(2):
                g.d.press("down")
                g.step(10)
            g.d.press("a")
            # The bag page shares the debug state's "menu" mode, so there is no
            # condition to wait on beyond letting it draw (like the ROM drive).
            g.step(60)
            png = shots / "ours_bag_open.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["bag_open"] = png
        if PC_ITEM_SCENE in scenes:
            # The bedroom terminal, reached with the debug warp and driven by
            # the port's own pages: the boot line, then the root page's ITEM
            # STORAGE row, then the item submenu's WITHDRAW row — the port's
            # pages 0 -> 2 -> 3 (`PcMenu::page`).  The ROM's screens between
            # them are its own menus; only the item screen is compared.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown_PlayersHouse_2F", x=1, y=2)
            g.step(20)
            g.face("up")
            g.step(6)
            g.tap("a")
            for _ in range(120):
                if g.st().get("mode") == "pc":
                    break
                g.tap("a")
            require(g.st().get("mode") == "pc",
                    f"{PC_ITEM_SCENE}: the terminal never opened")
            g.tap("down")            # page 0: POKéMON STORAGE -> ITEM STORAGE
            g.tap("a")               # …which opens the item submenu (page 2)
            require(g.st().get("pc_page") == 2,
                    f"{PC_ITEM_SCENE}: the item submenu is not up "
                    f"({g.st().get('pc_page')})")
            g.tap("a")               # WITHDRAW ITEM (the submenu's row 0)
            require(g.st().get("pc_page") == 3,
                    f"{PC_ITEM_SCENE}: the withdraw list is not up "
                    f"({g.st().get('pc_page')})")
            png = shots / f"ours_{PC_ITEM_SCENE}.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs[PC_ITEM_SCENE] = png
            # Leave the field the way this block found it: the PC swallows
            # every later scene's input (B on page 3 -> 2, on 2 -> 0, on 0
            # closes the terminal), so page back out and let the turn-off run.
            for _ in range(8):
                if g.st().get("mode") != "pc":
                    break
                g.tap("b")
            g.step(60)
        if (PC_BOOT_SCENE in scenes or PC_SELECT_SCENE in scenes
                or PC_MENU_SCENE in scenes or PC_MENU_DEPOSIT_SCENE in scenes):
            # The field terminal's own screens — M891's boot line, M890's
            # selector, M889's storage root menu — drawn over the world.  The
            # ROM side walks the Viridian City Center's own counter to (11, 2);
            # the port warps to the same map and square
            # (`ViridianCity_PokemonCenter_1F`, not
            # `Route4_PokemonCenter_1F`: the two Centers share the layout and
            # the PC tiles, but their NPCs differ — and these screens show the
            # field, corner boy included).
            #
            # The presses below are the script's own: `EventScript_PC`'s A
            # (#1) brings the boot line up, its `waitbuttonpress` takes the
            # next one (#2) and `EventScript_PCMainMenu` runs on to the
            # selector; a row (#3) starts `EventScript_AccessPokemonStorage`,
            # whose two `msgbox`es are #4 and #5; #6 is the root menu's
            # WITHDRAW row, which is where the storage scenes start.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="ViridianCity_PokemonCenter_1F", x=11, y=2)
            g.step(20)
            g.face("up")
            # Let the corner object take its own pose first: the ROM's
            # LOOK_AROUND delay (`gMovementDelaysMedium`, 32-128 frames) is what
            # the port's own spawn cooldown plus `cooldown` stand in for, and
            # the pose has to be settled *before* the A — `lockall` freezes it
            # there.  150 frames is past the longest COOLDOWN the port gives an
            # object (24 + 47) and past his first turn.  Which pose that is,
            # neither side can be asked: `MovementType_LookAround_Step4` draws
            # it with `directions[Random() & 3]` (src/event_object_movement.c:
            # 3054-3062) and the port draws its own — so the boy's cell is an
            # exclusion band in these scenes (see SCENE_EXCLUDE) and all this
            # drive can still check is that he is there.
            g.step(150)
            require(
                any(n.get("y") == 112
                    for n in (g.st().get("npcs") or [])),
                f"{PC_BOOT_SCENE}: the corner boy is not on the field")
            g.step(6)
            g.tap("a")               # `EventScript_PC`'s own A: the boot line
            require(g.st().get("mode") == "pc"
                    and "booted up the PC." in (g.st().get("pc_msg") or ""),
                    f"{PC_BOOT_SCENE}: the boot line is not up "
                    f"({g.st().get('mode')}, {g.st().get('pc_msg')!r})")
            if PC_BOOT_SCENE in scenes:
                # 60 frames, not 30: `AnimatePcTurnOn`'s flicker is five
                # six-frame states (the last leaves the machine lit), and the
                # ROM's frame is forty-odd frames past it — the other PC scenes
                # take the same wait before their captures.
                g.step(60)
                png = shots / f"ours_{PC_BOOT_SCENE}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs[PC_BOOT_SCENE] = png
            g.tap("a")               # the boot line's `waitbuttonpress`
            for _ in range(60):
                if g.st().get("pc_select"):
                    break
                g.step(2)
            require(g.st().get("pc_page") == 0 and g.st().get("pc_select")
                    and g.st().get("pc_msg") is None,
                    f"{PC_SELECT_SCENE}: the selector is not up "
                    f"({g.st().get('pc_page')}, {g.st().get('pc_select')}, "
                    f"{g.st().get('pc_msg')!r})")
            if PC_SELECT_SCENE in scenes:
                g.step(30)
                png = shots / f"ours_{PC_SELECT_SCENE}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs[PC_SELECT_SCENE] = png
            if PC_MENU_SCENE in scenes or PC_MENU_DEPOSIT_SCENE in scenes:
                g.tap("a")           # row 0 = SOMEONE'S PC
                require("Accessed Someone's PC." == (g.st().get("pc_msg") or ""),
                        f"{PC_MENU_SCENE}: `Accessed Someone's PC.` is not up "
                        f"({g.st().get('pc_msg')!r})")
                g.tap("a")           # …its own `waitbuttonpress`
                require("POKéMON Storage System opened."
                        == (g.st().get("pc_msg") or ""),
                        f"{PC_MENU_SCENE}: the opened line is not up "
                        f"({g.st().get('pc_msg')!r})")
                g.tap("a")           # …and then `ShowPokemonStorageSystemPC`
                for _ in range(60):
                    if g.st().get("mode") == "pc" and not g.st().get("pc_select") \
                            and g.st().get("pc_msg") is None:
                        break
                    g.step(2)
                require(g.st().get("pc_page") == 0 and not g.st().get("pc_select")
                        and g.st().get("pc_msg") is None,
                        f"{PC_MENU_SCENE}: the storage root menu is not up "
                        f"({g.st().get('pc_page')}, {g.st().get('pc_select')}, "
                        f"{g.st().get('pc_msg')!r})")
                g.step(30)
                png = shots / f"ours_{PC_MENU_SCENE}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs[PC_MENU_SCENE] = png
                if PC_MENU_DEPOSIT_SCENE in scenes:
                    g.tap("down")    # WITHDRAW POKéMON -> DEPOSIT POKéMON
                    g.step(30)
                    png = shots / f"ours_{PC_MENU_DEPOSIT_SCENE}.png"
                    g.cmd(cmd="capture_frame", path=str(png))
                    pngs[PC_MENU_DEPOSIT_SCENE] = png
                    g.tap("up")      # back to the row the ROM drive shot last
                    g.step(10)
            # Leave the field the way this block found it: B on the root page
            # is `MENU_B_PRESSED`, which hands the frame back to the selector —
            # and B there (`SCR_MENU_CANCEL`) is the terminal's own close.
            for _ in range(4):
                if g.st().get("mode") != "pc":
                    break
                g.tap("b")
                g.step(30)
            g.step(30)
        if PC_STORAGE_EMPTY_SCENE in scenes:
            # The same screen with the box still empty — M886's own state, now
            # its own scene (M888): the cursor opens on box slot 0, which holds
            # nothing, so the PKMN DATA panel keeps its 「no display mon」 half
            # and none of the display-mon pieces are drawn.  Only the plane and
            # the hand animate, hence the 96-frame window.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="Route4_PokemonCenter_1F", x=11, y=2)
            g.step(20)
            g.face("up")
            g.step(6)
            g.tap("a")
            for _ in range(60):
                if g.st().get("mode") == "pc":
                    break
                g.tap("a")
            require(g.st().get("mode") == "pc",
                    f"{PC_STORAGE_EMPTY_SCENE}: the terminal never opened")
            g.step(70)
            # The chain is the script's own (M891): #1 the boot line, #2 the
            # selector, #3 its row 0, #4 `Accessed Someone's PC.`, #5 `POKéMON
            # Storage System opened.`, #6 the root menu's WITHDRAW row — which
            # is where the boxes come up.
            # #1 is the tap that opened the terminal: the boot line.
            require((g.st().get("pc_msg") or "").endswith("booted up the PC."),
                    f"PC_STORAGE_EMPTY_SCENE: the boot line is not up "
                    f"({g.st().get('pc_msg')!r})")
            g.tap("a")               # #2 …its `waitbuttonpress` -> the selector
            for _ in range(60):
                if g.st().get("pc_select") and g.st().get("pc_msg") is None:
                    break
                g.step(2)
            require(g.st().get("pc_select") and g.st().get("pc_msg") is None,
                    f"PC_STORAGE_EMPTY_SCENE: the selector is not up "
                    f"({g.st().get('pc_select')}, {g.st().get('pc_msg')!r})")
            g.tap("a")               # #3 row 0 = SOMEONE'S PC
            for _ in range(60):
                if "Accessed" in (g.st().get("pc_msg") or ""):
                    break
                g.step(2)
            g.tap("a")               # #4 …its `waitbuttonpress`
            g.tap("a")               # #5 the opened line's
            for _ in range(200):
                if not g.st().get("pc_select") and g.st().get("pc_msg") is None:
                    break
                g.step(2)
            require(not g.st().get("pc_select") and g.st().get("pc_msg") is None,
                    f"PC_STORAGE_EMPTY_SCENE: the storage root menu is not up "
                    f"({g.st().get('pc_select')}, {g.st().get('pc_msg')!r})")
            g.tap("a")               # #6 WITHDRAW POKéMON -> the boxes
            for _ in range(200):
                if g.st().get("pc_page") == 1:
                    break
                g.step(2)
            require(g.st().get("pc_page") == 1,
                    f"{PC_STORAGE_EMPTY_SCENE}: the storage page is not up "
                    f"({g.st().get('pc_page')})")
            # The box is empty because this block runs *before* the storage
            # scene's `box_mon` (the port keeps one session for the scenes): if
            # that ever flips, the frame stops matching the ROM's empty box.
            require(len(g.st().get("party", [])) == 0,
                    f"{PC_STORAGE_EMPTY_SCENE}: the party should stay empty")
            g.step(20)
            for i in range(PC_STORAGE_EMPTY_FRAMES):
                png = shots / f"ours_{PC_STORAGE_EMPTY_SCENE}_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault(PC_STORAGE_EMPTY_SCENE, png)
                pngs[f"{PC_STORAGE_EMPTY_SCENE}_f{i:02d}"] = png
                g.step(1)
            # Leave the field the way this block found it (M890's chain: the
            # boxes' 「Continue BOX?」 -> the root menu -> the selector -> out).
            leave_pc_terminal(g)
        if PC_STORAGE_SCENE in scenes:
            # The Pokémon-Center terminal (M884's `MB_PC` chain): warp onto the
            # square the ROM's drive ends on, face the machine and open the
            # terminal, then take the root page's first row (POKéMON STORAGE).
            # The screen's two clocks — the drifting BG3 plane and the bouncing
            # hand — start with the page and keep running, so the capture is a
            # whole span of them and the comparison docks the phases
            # (ANIMATED_SCENES).
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="Route4_PokemonCenter_1F", x=11, y=2)
            g.step(20)
            g.face("up")
            g.step(6)
            g.tap("a")
            for _ in range(60):
                if g.st().get("mode") == "pc":
                    break
                g.tap("a")
            require(g.st().get("mode") == "pc",
                    f"{PC_STORAGE_SCENE}: the terminal never opened")
            # The box's own mon, the port-side twin of the ROM driver's
            # `grab_box_mon` / `put_box_mon` pair: a freshly minted CHARMANDER
            # (the species the ROM copied out of the lab battle) straight into
            # box 0 slot 0 — the party is left empty, which is what keeps the
            # port's own party block (its layout; the ROM shows none in
            # withdraw mode) out of the frame.
            boxed = g.cmd(cmd="box_mon", box=0, pos=0, species="CHARMANDER",
                          level=5)
            require(boxed.get("ok") is not False,
                    f"{PC_STORAGE_SCENE}: box_mon refused ({boxed})")
            require(len(g.st().get("party", [])) == 0,
                    f"{PC_STORAGE_SCENE}: the party should stay empty "
                    f"({len(g.st().get('party', []))} mons)")
            g.step(70)
            # The chain is the script's own (M891): #1 the boot line, #2 the
            # selector, #3 its row 0, #4 `Accessed Someone's PC.`, #5 `POKéMON
            # Storage System opened.`, #6 the root menu's WITHDRAW row — which
            # is where the boxes come up.
            # #1 is the tap that opened the terminal: the boot line.
            require((g.st().get("pc_msg") or "").endswith("booted up the PC."),
                    f"PC_STORAGE_SCENE: the boot line is not up "
                    f"({g.st().get('pc_msg')!r})")
            g.tap("a")               # #2 …its `waitbuttonpress` -> the selector
            for _ in range(60):
                if g.st().get("pc_select") and g.st().get("pc_msg") is None:
                    break
                g.step(2)
            require(g.st().get("pc_select") and g.st().get("pc_msg") is None,
                    f"PC_STORAGE_EMPTY_SCENE: the selector is not up "
                    f"({g.st().get('pc_select')}, {g.st().get('pc_msg')!r})")
            g.tap("a")               # #3 row 0 = SOMEONE'S PC
            for _ in range(60):
                if "Accessed" in (g.st().get("pc_msg") or ""):
                    break
                g.step(2)
            g.tap("a")               # #4 …its `waitbuttonpress`
            g.tap("a")               # #5 the opened line's
            for _ in range(200):
                if not g.st().get("pc_select") and g.st().get("pc_msg") is None:
                    break
                g.step(2)
            require(not g.st().get("pc_select") and g.st().get("pc_msg") is None,
                    f"PC_STORAGE_EMPTY_SCENE: the storage root menu is not up "
                    f"({g.st().get('pc_select')}, {g.st().get('pc_msg')!r})")
            g.tap("a")               # #6 WITHDRAW POKéMON -> the boxes
            for _ in range(200):
                if g.st().get("pc_page") == 1:
                    break
                g.step(2)
            require(g.st().get("pc_page") == 1,
                    f"{PC_STORAGE_SCENE}: the storage page is not up "
                    f"({g.st().get('pc_page')})")
            g.step(20)
            for i in range(PC_STORAGE_FRAMES):
                png = shots / f"ours_{PC_STORAGE_SCENE}_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault(PC_STORAGE_SCENE, png)
                pngs[f"{PC_STORAGE_SCENE}_f{i:02d}"] = png
                g.step(1)
            # Leave the field the way this block found it (M890's chain: the
            # boxes' 「Continue BOX?」 -> the root menu -> the selector -> out).
            leave_pc_terminal(g)
        if "mail_read" in scenes:
            # Self-sufficient like bag_open: whatever the earlier scenes left
            # behind, stand in the bedroom on the savestate's own tile, hand
            # out the mail the ROM's `mail.ss1` carries (`give_item` is the
            # debug server's twin of the setup's `bag_item` poke) and walk the
            # same path: START, its cursor to BAG (from the top: seven ups then
            # two downs, bag_open's own walk), A for the page, A for the row's
            # A menu, A for CHECK.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown_PlayersHouse_2F", x=6, y=7)
            g.step(30)
            g.cmd(cmd="give_item", item="ORANGE_MAIL", qty=1)
            g.step(6)
            items = [row["item"] for row in g.cmd(cmd="get_bag")]
            require(items[:1] == ["ORANGE_MAIL"],
                    f"rust mail_read: the bag's first row is {items[:3]}")
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            for _ in range(7):
                g.d.press("up")
                g.step(6)
            for _ in range(2):
                g.d.press("down")
                g.step(10)
            g.d.press("a")           # the bag page
            g.step(60)
            g.d.press("a")           # the A menu (CHECK / GIVE / TOSS / CANCEL)
            g.step(30)
            g.d.press("a")           # CHECK -> the mail view
            g.wait("screen=mail", 600)
            # Our own 16-frame fade, plus a margin: the ROM's frame is taken
            # once its fade is over and the screen waits for a press
            # (`ShowMailCB_WaitButton`), which is a settled state on both sides.
            g.step(40)
            png = shots / "ours_mail_read.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["mail_read"] = png
            for _ in range(3):
                g.tap("b")
            g.step(30)

        if "mail_read_text" in scenes:
            # The written mail, built on our side by the *same* flow the ROM's
            # setup drive ran: the starter takes the mail through the bag's
            # GIVE, our own EASY CHAT screen writes "BAG" (TRAINER's first
            # displayed word), and the party page's MAIL → READ shows it — with
            # the sender the ROM's savestate carries ("AAAAAAA").
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="set_name", who="player", value="AAAAAAA")
            g.cmd(cmd="warp", map="PalletTown_PlayersHouse_2F", x=6, y=7)
            g.step(30)
            g.cmd(cmd="give_pokemon", species="CHARMANDER", level=5)
            g.cmd(cmd="give_item", item="ORANGE_MAIL", qty=1)
            g.step(6)
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            for _ in range(7):
                g.d.press("up")
                g.step(6)
            for _ in range(2):
                g.d.press("down")
                g.step(10)
            g.d.press("a")           # the bag page
            g.step(60)
            g.d.press("a")           # the A menu
            g.step(30)
            g.d.press("down")        # GIVE
            g.step(12)
            g.d.press("a")           # the party chooser
            # `ChoosePartyMon` runs `ShowPartyMenu`'s own load first (28 black
            # frames + the page's 8-frame fade-in, M650/M651) — input is dead
            # until it lands, so wait it out before handing the mail over.
            g.step(60)
            g.d.press("a")           # hand it over -> EASY CHAT
            g.wait("screen=chat", 600)
            g.step(30)
            g.d.press("a")           # the group list
            g.step(20)
            # The ROM's savestate has a dex entry (its starter), so its group
            # list starts at POKéMON and one RIGHT reaches TRAINER; ours has no
            # dex entry unless something registered one, so the walk checks the
            # cursor's own group (`debug_state`'s chat.group) and takes the word
            # the ROM's drive took — TRAINER's first displayed word, "BAG".
            for _ in range(4):
                if g.st()["chat"]["group"] == "TRAINER":
                    break
                g.d.press("right")
                g.step(12)
            require(g.st()["chat"]["group"] == "TRAINER",
                    f"rust mail_read_text: group {g.st()['chat']['group']}")
            g.d.press("a")           # TRAINER's word list
            g.step(20)
            require(g.st()["chat"]["word"] == "BAG",
                    f"rust mail_read_text: word {g.st()['chat']['word']}")
            g.d.press("a")           # "BAG" into the first field
            g.step(20)
            g.d.press("start")       # "The MAIL message / is as shown. Okay?"
            g.step(20)
            g.d.press("a")           # YES -> committed
            g.wait("screen=menu", 600)
            g.step(60)
            # …then read it back from the party page. The write leaves our bag
            # page up, so one B reaches the START menu (the ROM lands on it the
            # same way); the cursor is walked to POKéMON from the top, like the
            # other menu scenes do.
            g.tap("b")
            g.step(60)
            for _ in range(8):
                g.d.press("up")
                g.step(6)
            g.d.press("down")
            g.step(10)
            g.d.press("a")
            g.step(120)
            g.d.press("a")           # the mon's action window
            g.step(60)
            g.d.press("down")        # SUMMARY -> MAIL
            g.step(12)
            g.d.press("a")           # the mail's READ / TAKE / CANCEL
            g.step(60)
            g.d.press("a")           # READ
            g.wait("screen=mail", 600)
            g.step(40)
            png = shots / "ours_mail_read_text.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["mail_read_text"] = png
            for _ in range(3):
                g.tap("b")
            g.step(30)

        if ("battle_oaks_lab_rival" in scenes or "battle_moves" in scenes
                or "battle_sendout" in scenes or "battle_throw" in scenes
                or "battle_move_anim" in scenes
                or "battle_move_anim_growl" in scenes):
            # A fresh battle up to the action menu (the injection + the
            # walk-in; see rust_enter_rival_battle).
            rust_enter_rival_battle(g, shots, pngs, "battle_sendout" in scenes,
                                    "battle_throw" in scenes)
            if "battle_oaks_lab_rival" in scenes:
                png = shots / "ours_battle_oaks_lab_rival.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs["battle_oaks_lab_rival"] = png
            if "battle_moves" in scenes or "battle_move_anim" in scenes:
                # One step further: A on FIGHT opens the move list (the ROM
                # drive is the same with one extra A). The 90 frames match the
                # ROM's own wait — the HP/EXP bars animate for a while after
                # the menu opens, so a shorter wait compares different phases.
                g.tap("a")
                # The ROM's move-list frame is 94 frames past its action-menu
                # one (hold A 4 + wait 90); our tap already spent 13, so the
                # remaining 81 make the gap the same 94 — that puts index 231 on
                # the box (up, one pixel above its rest) and 39 on the mon
                # (rest), exactly the ROM's phases (docs/regression-m418).
                g.step(81)
                if "battle_moves" in scenes:
                    png = shots / "ours_battle_moves.png"
                    g.cmd(cmd="capture_frame", path=str(png))
                    pngs["battle_moves"] = png
                if "battle_move_anim" in scenes:
                    # One more A picks the first move (SCRATCH) and the battle
                    # starts resolving. The anchor is the running script's
                    # *own* frame — the port reports it in its battle state —
                    # so the capture is the same animation frame the ROM's
                    # shot lands on (MOVE_ANIM_FRAME).
                    g.tap("a")
                    for _ in range(600):
                        st = g.st()
                        anim = (st.get("battle") or {}).get("anim")
                        if (anim and anim["label"] == MOVE_ANIM_LABEL
                                and anim["frame"] >= MOVE_ANIM_FRAME):
                            break
                        g.step(1)
                    else:
                        raise AssertionError(
                            "battle_move_anim: never reached "
                            f"{MOVE_ANIM_LABEL} frame {MOVE_ANIM_FRAME}")
                    png = shots / "ours_battle_move_anim.png"
                    g.cmd(cmd="capture_frame", path=str(png))
                    pngs["battle_move_anim"] = png
        if "intro_oak" in scenes:
            # The Oak speech's parked page, the state the ROM's savestate
            # holds: a fresh boot driven through the guide and Pikachu pages to
            # the speech's first message, fully typed. The waiting cursor's
            # phase rides the capture window (ANIMATED_SCENES docks it).
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="newgame")
            for _ in range(400):
                st = g.st()
                intro = st.get("intro") or {}
                if st.get("mode") != "intro":
                    break
                if intro.get("naming"):
                    g.d.press_sequence(["a"] * 7)
                    g.step(30)
                    g.d.press_sequence(["a"])
                    g.step(30)
                    continue
                page = intro.get("page")
                shown = intro.get("shown", 0)
                # The speech's first message ("Hello, there!" … "PROFESSOR."),
                # fully revealed: the counter is in characters, so the page's
                # own length is the total the drawn lines add up to.
                # The speech's first message, parked on its last paragraph:
                # the printer reads one `\p` paragraph at a time (M611), so the
                # drive stops when the sub-page index reaches the last one.
                subs = intro.get("subs", 0)
                if page == 6 and subs and intro.get("sub") == subs - 1:
                    break
                g.d.press("a")
                g.step(4)
            else:
                raise AssertionError("intro_oak: never reached the parked page")
            for i in range(ANIMATED_FRAMES):
                png = shots / f"ours_intro_oak_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("intro_oak", png)
                pngs[f"intro_oak_f{i:02d}"] = png
                g.step(1)
        if "intro_pikachu" in scenes:
            # The typed Pikachu page 1, the state the ROM's savestate holds: a
            # fresh boot driven through the guide to it. Only press A *behind*
            # the page — on page 7 a press mid-typewriter would be fine, but one
            # after it finished would turn the page — so the typewriter is
            # waited out (223 characters at four frames each).
            # Its own server's *first* new game: the naming screens hook in
            # only while the name is still empty, so `m01_boot` (which names
            # the player) must not run first.
            booted = True
            g.cmd(cmd="newgame")
            stable, last = 0, None
            for _ in range(2000):
                st = g.st()
                intro = st.get("intro") or {}
                if st.get("mode") != "intro":
                    break
                if intro.get("naming"):
                    g.d.press_sequence(["a"] * 7)
                    g.step(30)
                    g.d.press_sequence(["a"])
                    g.step(30)
                    continue
                if intro.get("page") != 3:
                    g.d.press("a")
                    g.step(4)
                    continue
                shown = intro.get("shown")
                stable = stable + 1 if shown == last else 0
                last = shown
                # The page prints instantly (`speed = 0`), so the text settles
                # at once — the section's own entry fade (32 frames) is what
                # the drive really waits on: the ROM's savestate was taken 40
                # frames after the page load, i.e. settled.
                if stable >= 8 and intro.get("pika_fade", 0) == 0:
                    break
                g.step(4)
            else:
                raise AssertionError("intro_pikachu: never reached the page")
            for i in range(ANIMATED_FRAMES):
                png = shots / f"ours_intro_pikachu_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("intro_pikachu", png)
                pngs[f"intro_pikachu_f{i:02d}"] = png
                g.step(1)
        if "intro_gender" in scenes:
            # The gender question, the state the ROM's savestate holds: a fresh
            # boot driven through the guide and the Pikachu pages to the Oak
            # speech's sixth message. Only press A *behind* that page — a press
            # on it answers the question — so the typewriter is waited out.
            # Its own server's *first* new game: the naming screens hook in
            # only while the name is still empty, so `m01_boot` (which names
            # the player) must not run first.
            booted = True
            g.cmd(cmd="newgame")
            stable, last = 0, None
            for _ in range(3000):
                st = g.st()
                intro = st.get("intro") or {}
                if st.get("mode") != "intro":
                    break
                if intro.get("naming"):
                    g.d.press_sequence(["a"] * 7)
                    g.step(30)
                    g.d.press_sequence(["a"])
                    g.step(30)
                    continue
                if (intro.get("page") or 0) < 11:
                    g.d.press("a")
                    g.step(4)
                    continue
                shown = intro.get("shown")
                stable = stable + 1 if shown == last else 0
                last = shown
                if stable >= 8:
                    break
                g.step(4)
            else:
                raise AssertionError("intro_gender: never reached the question")
            png = shots / "ours_intro_gender.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["intro_gender"] = png
        if "intro_typing" in scenes:
            # The intro's own printer caught mid-message (M900), on its own
            # server like the other `intro_*` drives: a fresh boot A'd through
            # the guide and the Pikachu pages, and the capture starts on the
            # frame the Oak speech's first message lands on — the box and its
            # first glyph together. Since M901 that frame is the last one of the
            # exit chain (`PikaExit`'s own print frame, the ROM's
            # `OakSpeechPrintMessage`), not the `Flip::PRINT` the pre-m901 port
            # reached at 18: the drive walks the chain's 289 frames with no
            # press at all and stops when the page's own reveal shows the first
            # glyph. That is the same frame the ROM's `shot 0` carries: the
            # window is anchored on the box's arrival on both sides, because the
            # two engines' ways into that page are not frame aligned at all
            # (docs/regression-m900).
            g13 = Game()
            try:
                g13.cmd(cmd="newgame")
                for _ in range(4000):
                    st = g13.st()
                    intro = st.get("intro") or {}
                    require(st.get("mode") == "intro",
                            "intro_typing: left the intro")
                    if intro.get("naming"):
                        g13.d.press_sequence(["a"] * 7)
                        g13.step(30)
                        g13.d.press_sequence(["a"])
                        g13.step(30)
                        continue
                    page = intro.get("page") or 0
                    # The speech's own page with its first message up: the exit
                    # chain prints it (`PikaExit`), so the anchor is the reveal
                    # rather than the page number — the page turns to 6 on the
                    # chain's *load* frame, 143 frames before the box.
                    if page >= 6 and intro.get("shown", 0) >= 1:
                        break
                    if intro.get("exit") is not None:
                        # The chain owns the clock and takes no input: step a
                        # frame at a time, or the anchor lands up to three
                        # frames past the box (the printer's beat is four).
                        g13.step(1)
                        continue
                    if intro.get("flip") is not None or intro.get("pika_fade", 0) != 0:
                        # A page turn's own flip owns the clock — a press during
                        # it is swallowed, and the entry fade hides the page —
                        # so the drive waits it out before the press that moves
                        # on. The last Pikachu page's press starts the exit
                        # chain, which takes no input at all: those frames are
                        # stepped through one at a time.
                        g13.step(1)
                        continue
                    g13.d.press("a")
                    g13.step(4)
                else:
                    raise AssertionError("intro_typing: never reached the Oak page")
                for i in range(SCENE_INTRO_TYPING_FRAMES):
                    png = shots / f"ours_intro_typing_f{i:02d}.png"
                    g13.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"intro_typing_f{i:02d}"] = png
                    g13.step(1)
            finally:
                g13.close()
        if "intro_pause" in scenes:
            # The intro's `\p` page turn (M908), on its own server like the
            # other `intro_*` drives: the same walk to the Oak speech's first
            # message (`intro_typing`'s own loop — the drive stops on the frame
            # the box and its first glyph land on), then
            # `SCENE_INTRO_PAUSE_PRESS - 1` frames of the parked printer, the
            # press (`drive(["a"], frames=1)`: the press frame plus the release
            # frame `debug_step` flushes, so its press lands on the ROM's grid
            # — the state before the drive is the press frame less one), and
            # one capture a frame for the turn's own twelve (capture 0 is the
            # frame after the press, the ROM's `shot 0`).
            g15 = Game()
            try:
                g15.cmd(cmd="newgame")
                for _ in range(4000):
                    st = g15.st()
                    intro = st.get("intro") or {}
                    require(st.get("mode") == "intro",
                            "intro_pause: left the intro")
                    if intro.get("naming"):
                        g15.d.press_sequence(["a"] * 7)
                        g15.step(30)
                        g15.d.press_sequence(["a"])
                        g15.step(30)
                        continue
                    page = intro.get("page") or 0
                    if page >= 6 and intro.get("shown", 0) >= 1:
                        break
                    if intro.get("exit") is not None:
                        g15.step(1)
                        continue
                    if intro.get("flip") is not None or intro.get("pika_fade", 0) != 0:
                        g15.step(1)
                        continue
                    g15.d.press("a")
                    g15.step(4)
                else:
                    raise AssertionError("intro_pause: never reached the Oak page")
                g15.step(SCENE_INTRO_PAUSE_PRESS - 1)
                g15.d.drive(["a"], frames=1)
                for i in range(SCENE_INTRO_PAUSE_FRAMES):
                    png = shots / f"ours_intro_pause_f{i:02d}.png"
                    g15.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"intro_pause_f{i:02d}"] = png
                    g15.step(1)
            finally:
                g15.close()
        if "intro_nidoran" in scenes:
            # The NidoranF release (M910), on its own server like the other
            # `intro_*` drives: a fresh boot A'd to the Oak speech, A through
            # page 6's four paragraphs, and then the release chain's own frame 0
            # — the frame the ball appears on, which the port's debug state
            # carries as `intro.nidoran == 0`. Capture 0 is that frame (the
            # ROM's `shot 0`: the savestate is the frame before it), then one
            # capture a frame for the whole 72-frame window.
            #
            # No press after that: the ROM's own scene holds the A key only for
            # the frames the release savestate was taken inside of, and the
            # window's beats (the ball's `sDelay`, the `tTimer == 32` print, the
            # white flash) are all the chain's own clock.
            g16 = Game()
            try:
                g16.cmd(cmd="newgame")
                for _ in range(6000):
                    st = g16.st()
                    intro = st.get("intro") or {}
                    require(st.get("mode") == "intro",
                            "intro_nidoran: left the intro")
                    if intro.get("naming"):
                        g16.d.press_sequence(["a"] * 7)
                        g16.step(30)
                        g16.d.press_sequence(["a"])
                        g16.step(30)
                        continue
                    if intro.get("nidoran") is not None:
                        break
                    if intro.get("exit") is not None:
                        # The exit chain owns the clock and takes no input.
                        g16.step(1)
                        continue
                    if intro.get("flip") is not None or intro.get("pika_fade", 0) != 0:
                        g16.step(1)
                        continue
                    if (intro.get("page") or 0) < 7:
                        g16.d.press("a")
                        g16.step(4)
                        continue
                    # Page 7 and beyond: the chain's own clock (the `\p` turns
                    # and the print), no presses.
                    g16.step(1)
                else:
                    raise AssertionError("intro_nidoran: never reached the release")
                require(intro.get("nidoran") == 0,
                        f"intro_nidoran: landed on chain frame {intro.get('nidoran')}")
                for i in range(SCENE_INTRO_NIDORAN_FRAMES):
                    png = shots / f"ours_intro_nidoran_f{i:02d}.png"
                    g16.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"intro_nidoran_f{i:02d}"] = png
                    g16.step(1)
            finally:
                g16.close()
        if "intro_handoff" in scenes:
            # The Pikachu section's exit chain (M901), on its own server like
            # the other `intro_*` drives: a fresh boot A'd to the third Pikachu
            # page, one press, then one capture a frame for the chain's whole
            # 305-frame window. Capture 0 is the state *before* the press — the
            # ROM's `shot 0` is the press frame's *next* frame — one capture
            # a frame from there, the same grid the ROM's own drive lands on
            # (docs/regression-m896's `field_box`).
            #
            # The window's first frames carry the Pikachu pieces' own animation
            # and the cursor's bob, and the two engines' clocks into that
            # section are not aligned (the ROM's savestate is its own drive's
            # phase, the port's drive presses at its own pace) — so the drive
            # waits on the third page until `pika_frames` shows the phase the
            # ROM's frames do (`INTRO_HANDOFF_PIKA_PHASE`): the pieces' 30-frame
            # half-cycle steps on capture 3 and the cursor's `y2` reads 0 on
            # capture 0, which is what the ROM's own frames show. Nothing else
            # moves while it waits.
            g14 = Game()
            try:
                g14.cmd(cmd="newgame")
                for _ in range(6000):
                    st = g14.st()
                    intro = st.get("intro") or {}
                    require(st.get("mode") == "intro",
                            "intro_handoff: left the intro")
                    if intro.get("naming"):
                        g14.d.press_sequence(["a"] * 7)
                        g14.step(30)
                        g14.d.press_sequence(["a"])
                        g14.step(30)
                        continue
                    page = intro.get("page") or 0
                    if intro.get("flip") is not None or intro.get("pika_fade", 0) != 0:
                        g14.step(1)
                        continue
                    if page < INTRO_HANDOFF_PAGE:
                        g14.d.press("a")
                        g14.step(4)
                        continue
                    # The third Pikachu page, settled: wait for the phase.
                    if ((intro.get("pika_frames") or 0) % INTRO_HANDOFF_PHASE_CYCLE
                            != INTRO_HANDOFF_PIKA_PHASE):
                        g14.step(1)
                        continue
                    break
                else:
                    raise AssertionError("intro_handoff: never reached the third Pikachu page")
                print(f"[intro_handoff] port phase at capture 0: "
                      f"pika_frames={intro.get('pika_frames')} "
                      f"body={intro.get('pika_body')} eyes={intro.get('pika_eyes')}",
                      flush=True)
                # The press, then one capture a frame. `drive(["a"], frames=1)`
                # is the press frame plus the release frame `debug_step`
                # flushes, so the first capture is the frame *after* the press —
                # the grid the ROM's own drive lands on (`wait 1` + a `shot`;
                # docs/regression-m896's `field_box`). The chain's own frame n
                # (0 = the press frame itself) is therefore capture n - 1.
                g14.d.drive(["a"], frames=1)
                for i in range(SCENE_INTRO_HANDOFF_FRAMES):
                    png = shots / f"ours_intro_handoff_f{i:02d}.png"
                    g14.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"intro_handoff_f{i:02d}"] = png
                    g14.step(1)
                require((g14.st().get("intro") or {}).get("page") == 6,
                        "intro_handoff: the chain never reached the Oak speech")
            finally:
                g14.close()
        if "intro_guide_handoff" in scenes:
            # The controls guide's exit chain (M902), on its own server like the
            # other `intro_*` drives: a fresh boot A'd to the *third guide page*
            # (page 2), one press, then one capture a frame for the whole
            # window. Capture 0 is the frame after the press frame, the grid the
            # ROM's own drive lands on (`wait 1` + a `shot`, docs/regression
            # -m896's field_box) — the chain's own frame n (0 = the press frame)
            # is capture n - 1.
            #
            # The guide's own page turns (12 frames each) and the section's
            # entry fade own the clock while they run, so the drive waits them
            # out before the press — the ROM's own drive wastes presses on them
            # instead (iteration 2's and 4's land while a blend is active and
            # are swallowed whole).
            g15 = Game()
            try:
                g15.cmd(cmd="newgame")
                for _ in range(6000):
                    st = g15.st()
                    intro = st.get("intro") or {}
                    require(st.get("mode") == "intro",
                            "intro_guide_handoff: left the intro")
                    if intro.get("naming"):
                        g15.d.press_sequence(["a"] * 7)
                        g15.step(30)
                        g15.d.press_sequence(["a"])
                        g15.step(30)
                        continue
                    if (intro.get("guide_flip") is not None
                            or intro.get("pika_fade", 0) != 0):
                        g15.step(1)
                        continue
                    if (intro.get("page") or 0) < GUIDE_PAGE_3_INDEX:
                        g15.d.press("a")
                        g15.step(4)
                        continue
                    # The Ⓐ cursor's own phase (see
                    # INTRO_GUIDE_HANDOFF_CURSOR_PHASE): the ROM's press frame
                    # carries it, so the port waits for the same one instead of
                    # pressing wherever its own arrival happens to land.
                    phase = (intro.get("cursor_frames", 0)
                             - INTRO_GUIDE_HANDOFF_CURSOR_PHASE)
                    if phase % INTRO_GUIDE_HANDOFF_CURSOR_CYCLE:
                        g15.step(1)
                        continue
                    break
                else:
                    raise AssertionError(
                        "intro_guide_handoff: never reached the third guide page")
                g15.d.drive(["a"], frames=1)
                for i in range(SCENE_INTRO_GUIDE_HANDOFF_FRAMES):
                    png = shots / f"ours_intro_guide_handoff_f{i:02d}.png"
                    g15.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"intro_guide_handoff_f{i:02d}"] = png
                    g15.step(1)
                require((g15.st().get("intro") or {}).get("page")
                        == INTRO_GUIDE_HANDOFF_PORT_PAGE,
                        "intro_guide_handoff: the chain never reached the "
                        "Pikachu page")
            finally:
                g15.close()
        if "intro_guide_turn" in scenes:
            # The controls guide's *own* page turn (M903), on its own server
            # like the other `intro_*` drives: a fresh boot left on the guide's
            # first page with its entry blend out of the way, one press, then
            # one capture a frame for the whole window. Capture 0 is the frame
            # after the press frame, the grid the ROM's own drive lands on
            # (`wait 1` + a `shot`, docs/regression-m901) — the chain's own
            # frame n (0 = the press frame) is capture n - 1.
            #
            # The press has to land *outside* the guide's own entry blend: a
            # press inside it is swallowed whole (`Task_ControlsGuide_
            # HandleInput` only looks once `gPaletteFade.active` is down — the
            # ROM's drive wastes iteration 0's press exactly there), and the
            # chain this scene walks has to *start* on the press.
            g16 = Game()
            try:
                g16.cmd(cmd="newgame")
                for _ in range(6000):
                    st = g16.st()
                    intro = st.get("intro")
                    if intro is None:
                        # `newgame`'s own 11-frame lead-in reports `mode`
                        # "intro" before the scene exists (M852).
                        g16.step(1)
                        continue
                    require(st.get("mode") == "intro",
                            "intro_guide_turn: left the intro")
                    if intro.get("naming"):
                        g16.d.press_sequence(["a"] * 7)
                        g16.step(30)
                        g16.d.press_sequence(["a"])
                        g16.step(30)
                        continue
                    if (intro.get("guide_flip") is not None
                            or intro.get("guide_entry", 0) != 0
                            or intro.get("pika_fade", 0) != 0):
                        g16.step(1)
                        continue
                    # The cursor's own phase (see INTRO_GUIDE_TURN_CURSOR_PHASE):
                    # the ROM's press frame carries it, so the port has to wait
                    # for the same one instead of pressing wherever its own
                    # arrival happens to land.
                    phase = (intro.get("guide_frames", 0) - INTRO_GUIDE_TURN_CURSOR_PHASE)
                    if phase % INTRO_GUIDE_TURN_CURSOR_CYCLE:
                        g16.step(1)
                        continue
                    break
                else:
                    raise AssertionError(
                        "intro_guide_turn: the guide's first page never settled")
                page = (g16.st().get("intro") or {}).get("page")
                require(page == GUIDE_PAGE_1_INDEX,
                        f"intro_guide_turn: the drive settled on guide page "
                        f"{page}, not {GUIDE_PAGE_1_INDEX}")
                g16.d.drive(["a"], frames=1)
                for i in range(SCENE_INTRO_GUIDE_TURN_FRAMES):
                    png = shots / f"ours_intro_guide_turn_f{i:02d}.png"
                    g16.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"intro_guide_turn_f{i:02d}"] = png
                    g16.step(1)
                require((g16.st().get("intro") or {}).get("page")
                        == INTRO_GUIDE_TURN_PORT_PAGE,
                        "intro_guide_turn: the chain never reached the second "
                        "guide page")
            finally:
                g16.close()
        if "field_furniture" in scenes:
            # The same 1F square the ROM's drive walks to (1,2) under the
            # kitchen counter; the port only has to stand there facing up.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown_PlayersHouse_1F", x=1, y=2)
            g.step(30)
            g.face("up")
            g.step(4)
            g.d.press("a")
            # The frame the ROM's own drive shoots: its `hold A 4` + `wait 20`
            # + `wait 200` + `shot` lands on the press frame + 224 (the shot
            # runs a frame and then captures). The port used to stop at 200 —
            # under the pre-M899 printer that was two frames past the box's own
            # last glyph (`It smells delicious!\nSomebody's been cooking
            # here.`: 49 glyphs, 20 of them before the `\n`), but the `\n`'s
            # own `per - 1` = 3 frames move it to 200, so the capture came back
            # one frame short of the full stop. M899 measured the same beat on
            # this box's printer with the `field_typing_nl` scene; this is the
            # scene's own margin, not the game's (docs/regression-m899 §5.4).
            g.step(225)
            png = shots / "ours_field_furniture.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["field_furniture"] = png
            for _ in range(3):
                g.tap("b")
            g.step(20)
        if "field_sign" in scenes:
            # The signpost plaque: the same outdoor tile the ROM's drive walks
            # to (4,8) under the player's house sign, facing north. The port
            # only has to be on the square and facing up — the wall bump that
            # turns the ROM's player is a no-op here. The band below the plaque
            # is map, and Pallet Town's flower tiles animate, so this captures
            # one frame per phase like `pallet_outdoor`.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown", x=4, y=8)
            g.step(30)
            g.face("up")
            g.step(4)
            g.d.press("a")
            g.step(300)
            # Sixteen consecutive frames dock the cursor's four phases, then
            # sixteen more a flower period apart (the General tileset's flower
            # steps every 16 frames, src/tileset_anims.c:208-211) dock the
            # flower's own phase — the band below the plaque is map.
            for i in range(32):
                if i >= 16:
                    g.step(15)
                png = shots / f"ours_field_sign_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("field_sign", png)
                pngs[f"field_sign_f{i:02d}"] = png
                g.step(1)
            for _ in range(3):
                g.tap("b")
            g.step(20)
        if "field_typing" in scenes:
            # The same box caught mid-page (M895), on its own server. The
            # drive is the field_dialogue one plus the OPTION walk, and the
            # capture is the printer's beat `SCENE_TYPING_FRAMES` frames in —
            # the frame the ROM's own drive stops on (see
            # rom_field_typing_scene_lines). Self-sufficient like
            # `battle_use_potion`: the earlier scenes leave battles and
            # cut-scenes running, and this one wants a plain field.
            g9 = Game()
            try:
                m01_boot(g9)
                g9.cmd(cmd="warp", map="PalletTown_PlayersHouse_1F", x=6, y=5)
                g9.step(30)
                g9.d.press("start")
                g9.wait("menu_open", 600)
                g9.step(30)
                # POKéDEX -> OPTION, the START menu's own cursor path (row 5 of
                # the seven, like the `option_menu` scene).
                for _ in range(5):
                    g9.d.press("down")
                    g9.step(6)
                g9.d.press("a")
                g9.step(120)
                require(g9.st().get("tspeed") == 1, "OPTION's TEXT SPEED opens on MID")
                g9.d.press("left")
                g9.step(20)
                require(g9.st().get("tspeed") == 0, "one LEFT takes it to SLOW")
                g9.d.press("b")
                g9.step(60)
                g9.d.press("b")
                g9.step(60)
                # The TV's tile, facing up — the state the ROM's walk ends on.
                g9.cmd(cmd="warp", map="PalletTown_PlayersHouse_1F", x=6, y=2)
                g9.step(20)
                g9.face("up")
                g9.step(4)
                g9.d.press("a")
                # `step` runs its frames and then flushes the press's release
                # frame: `SCENE_TYPING_FRAMES` of it is the same frame index the
                # ROM's drive shoots (docs/regression-m895).
                g9.step(SCENE_TYPING_FRAMES)
                png = shots / "ours_field_typing.png"
                g9.cmd(cmd="capture_frame", path=str(png))
                pngs["field_typing"] = png
            finally:
                g9.close()
        if "field_box" in scenes:
            # The box's own arrival (M896), on its own server like
            # `field_typing`: the same TV tile the ROM's walk ends on, one A,
            # and then one capture per frame. `drive(["a"], frames=1)` is the
            # press frame plus the release frame it flushes, so the first
            # capture is the content of the frame *after* the press — which is
            # what the ROM's `hold A 1` + first `shot` lands on too. The
            # savestate's text speed is the default MID (this scene does not
            # walk OPTION), so the glyph beats are the four-frame ones.
            g10 = Game()
            try:
                m01_boot(g10)
                g10.cmd(cmd="warp", map="PalletTown_PlayersHouse_1F", x=6, y=2)
                g10.step(30)
                g10.face("up")
                g10.step(4)
                g10.d.drive(["a"], frames=1)
                for i in range(SCENE_BOX_FRAMES):
                    png = shots / f"ours_field_box_f{i:02d}.png"
                    g10.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"field_box_f{i:02d}"] = png
                    g10.d.step(1)
                pngs["field_box"] = pngs["field_box_f02"]
            finally:
                g10.close()
        if "field_page" in scenes:
            # The page turn (M897), on its own server like `field_typing` and
            # `field_box`: the same TV tile, then the same three one-frame A
            # presses the ROM's drive makes, at the same frame indices — each
            # `drive(["a"], frames=1)` is the press frame plus the release
            # frame `debug_step` flushes (debug_srv.rs:197-206), so its own
            # press lands on the ROM's grid. The captures start on the frame
            # after the `\p` press, one per frame. The savestate's text speed
            # is the default MID, so the glyph beats are the four-frame ones.
            g11 = Game()
            try:
                m01_boot(g11)
                g11.cmd(cmd="warp", map="PalletTown_PlayersHouse_1F", x=6, y=2)
                g11.step(30)
                g11.face("up")
                g11.step(4)
                g11.d.drive(["a"], frames=1)          # the box opens (frame 0)
                g11.d.step(SCENE_PAGE_TURN_PRE - 2)   # frames 2..239
                g11.d.drive(["a"], frames=1)          # the `\l` scroll (240)
                g11.d.step(SCENE_PAGE_TURN_GAP - 2)   # 242..319
                g11.d.drive(["a"], frames=1)          # the `\p` (320+80)
                for i in range(SCENE_PAGE_FRAMES):
                    png = shots / f"ours_field_page_f{i:02d}.png"
                    g11.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"field_page_f{i:02d}"] = png
                    g11.d.step(1)
                pngs["field_page"] = pngs["field_page_f04"]
            finally:
                g11.close()
        if "field_scroll" in scenes:
            # The `\l` scroll (M905), on its own server like `field_typing`,
            # `field_box` and `field_page`: the same TV tile, the box's A at
            # frame 0 and the `\l` press at frame `SCENE_SCROLL_PRESS` — the
            # same grid the ROM's drive uses, since `drive(["a"], frames=1)`
            # is the press frame plus the release frame `debug_step` flushes
            # (debug_srv.rs:197-206). The captures start on the frame after
            # the `\l` press, one per frame. The savestate's text speed is the
            # default MID, so the scroll runs `sWindowVerticalScrollSpeeds[1]`
            # = 2 px a frame.
            g13 = Game()
            try:
                m01_boot(g13)
                g13.cmd(cmd="warp", map="PalletTown_PlayersHouse_1F", x=6, y=2)
                g13.step(30)
                g13.face("up")
                g13.step(4)
                g13.d.drive(["a"], frames=1)          # the box opens (frame 0)
                g13.d.step(SCENE_SCROLL_PRESS - 2)    # frames 2..239
                g13.d.drive(["a"], frames=1)          # the `\l` (240)
                for i in range(SCENE_SCROLL_FRAMES):
                    png = shots / f"ours_field_scroll_f{i:02d}.png"
                    g13.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"field_scroll_f{i:02d}"] = png
                    g13.d.step(1)
                pngs["field_scroll"] = pngs["field_scroll_f01"]
            finally:
                g13.close()
        if "field_typing_nl" in scenes:
            # The field box's own line break (M899), on its own server like
            # `field_typing`, `field_box` and `field_page`: the same TV tile,
            # one A, then `SCENE_NL_FIRST - 1` idle frames to the ROM's grid.
            # `drive(["a"], frames=1)` is the press frame plus the release
            # frame it flushes (debug_srv.rs:197-206), so the frame that
            # follows is the second one and `SCENE_NL_FIRST - 1` more is the
            # press frame + `SCENE_NL_FIRST` — the ROM's first `shot`. The
            # savestate's text speed is the default MID (this scene does not
            # walk OPTION), so the glyph beats are the four-frame ones.
            g12 = Game()
            try:
                m01_boot(g12)
                g12.cmd(cmd="warp", map="PalletTown_PlayersHouse_1F", x=6, y=2)
                g12.step(30)
                g12.face("up")
                g12.step(4)
                g12.d.drive(["a"], frames=1)              # the box opens
                g12.d.step(SCENE_NL_FIRST - 1)            # frames 2..88
                for i in range(SCENE_NL_FRAMES):
                    png = shots / f"ours_field_typing_nl_f{i:02d}.png"
                    g12.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"field_typing_nl_f{i:02d}"] = png
                    g12.d.step(1)
                pngs["field_typing_nl"] = pngs["field_typing_nl_f08"]
            finally:
                g12.close()
        if "field_grass" in scenes:
            # 走路 → 转向 → 走进高草（M996），自己的 server：`warp` 到 1 号道路
            # 草丛里的 (12,7)（布局坐标；ROM 那边的对象事件坐标多一个
            # `MAP_OFFSET` = 7，所以 ROM 的 (19,14) 就是这一格 —— 见
            # `rom_setup_route1_lines`），静置 `SCENE_GRASS_SETTLE` 帧把地图名条
            # 与花丛相位都对上，再按与 ROM 相同顺序的三个单帧 tap。
            #
            # 相位：端口的按下帧 = ROM `hold X 1` 那帧的**下一帧**（ROM 在 VBlank
            # 读键、下一帧才动；端口当帧读、当帧就动），而 `drive([X])` 的按下帧
            # 自己不入 capture（它后面那帧释放帧才是本次 capture）—— 于是每张
            # capture i 的内容帧与 ROM 的 `shot f{i}` 完全对上；两次 `drive` 插在
            # `SCENE_GRASS_LEFT_SHOTS` 的那两张 capture 之后（ROM 侧在同一索引的
            # shot 上按住 LEFT）。
            g14 = Game()
            try:
                m01_boot(g14)
                # 先在卧室把朝向转成 DOWN（`warp` 保留朝向，见 M994 的门控驱动
                # 改动）：这样 warp 之后不需要再转，帧数完全确定。
                g14.face("down")
                g14.cmd(cmd="warp", map="Route1", x=12, y=7)
                g14.step(SCENE_GRASS_SETTLE)
                st = g14.st()
                require(st["map"] == "Route1" and (st["x"], st["y"]) == (12, 7)
                        and st["dir"] == "down",
                        f"rust field_grass start {st['map']} ({st['x']},{st['y']}) "
                        f"{st['dir']}")
                g14.d.drive(["down"], frames=1)       # 同向基线 tap（内容帧 0）
                for i in range(SCENE_GRASS_FRAMES):
                    png = shots / f"ours_field_grass_f{i:02d}.png"
                    g14.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"field_grass_f{i:02d}"] = png
                    if i in SCENE_GRASS_LEFT_SHOTS:
                        # 垂向 / 同向的那个 tap：端口的按下帧是**下一帧**（ROM 在
                        # 这一帧读键、下一帧才动），所以 `drive` 排在这张 capture
                        # 之后，它自己吃掉两个帧（按下帧 + 释放帧），这一轮不再
                        # `step`。
                        g14.d.drive(["left"], frames=1)
                    else:
                        g14.d.step(1)
                # 窗口末尾的结构断言（像素门控之外的一条硬约束）：三个 tap 走完，
                # 玩家应该站在 (11,8)（先南下一步、再西下一步）面向 LEFT ——
                # 走相/beat 一旦错位，这里先响。
                st = g14.st()
                require(st["map"] == "Route1" and (st["x"], st["y"]) == (11, 8)
                        and st["dir"] == "left",
                        f"rust field_grass end {st['map']} ({st['x']},{st['y']}) "
                        f"{st['dir']}")
                pngs["field_grass"] = pngs["field_grass_f00"]
            finally:
                g14.close()
        if "battle_transition" in scenes:
            # 1 号道路那次遇敌的整条切换（M1006），自己的 server：与
            # `field_grass` 同一张图的等价注入（`warp` 到 Route1 的 (12,7)、
            # 朝下），给 party 一只**濒死**的 L5 CHARMANDER —— ROM 那张存盘的
            # party 是空的（`GetSumOfPlayerPartyLevel(1)` = 0），而端口"没有
            # POKéMON 就不掷表"，所以用一只 hp=0 的 lead 把 `lead_level` 也做成
            # 0：两边于是都走 `sBattleTransitionTable_Wild[NORMAL]` 的 row[1]
            #（`WhiteBarsFade`），body 一致。
            #
            # 走路：按住 RIGHT —— debug server 每按一帧必跟一帧全松，所以按
            # **actor 空闲的那些帧**（转向 beat 之后是第 8 帧，之后每 16 帧一次
            # 步边界）：每次 `press_sequence + step(1)` 花两帧（按下帧 + 释放
            # 帧），四次 step(14) 补足每个 16 帧的步子。第 72 帧落步、当帧遇敌
            #（`pending_encounter`），第 73 帧 `intro.frame == 1` —— 与 ROM 的
            # f76 是同一张画（相位对齐见 docs/regression-m1006 §1）。
            #
            # 窗口从 `intro.frame == 1` 那一帧起，逐帧 capture：capture i 对 ROM
            # 的 `shot f{i}`。每张 capture 之间 `step(1)`，全程队列是空的
            #（没有待按的键），所以一帧就是一帧。
            g18 = Game()
            try:
                m01_boot(g18)
                g18.cmd(cmd="give_pokemon", species="CHARMANDER", level=5,
                        ivs=[31] * 6, hp=0)
                g18.face("down")
                g18.cmd(cmd="warp", map="Route1", x=12, y=7)
                g18.step(SCENE_TRANS_SETTLE)

                def right():
                    g18.d.press_sequence(["right"])
                    g18.d.step(1)

                right()          # 转向 beat 的按下帧
                g18.step(6)      # …它的其余六帧
                for _ in range(4):
                    right()      # 步边界上的按下帧
                    g18.step(14)  # 这一帧的十六步
                st = g18.st()
                require(st["map"] == "Route1" and (st["x"], st["y"]) == (16, 7)
                        and st["mode"] == "overworld",
                        f"rust battle_transition walk {st['map']} "
                        f"({st['x']},{st['y']}) {st['mode']}")
                g18.d.step(1)    # 落步的下一帧 = `intro.frame` 1
                st = g18.st()
                require(st["mode"] == "encounter"
                        and (st.get("enc") or {}).get("frame") == 1,
                        f"rust battle_transition start {st['mode']} {st.get('enc')}")
                for i in range(SCENE_TRANS_FRAMES):
                    png = shots / f"ours_battle_transition_f{i:02d}.png"
                    g18.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"battle_transition_f{i:02d}"] = png
                    if i + 1 < SCENE_TRANS_FRAMES:
                        g18.d.step(1)
                # 窗口末尾：最后一张 capture 是 `FadeScreenBlack` 的全黑那一
                # 帧（`WhiteBarsFade_End` 的 `done` 帧），战斗在**下一帧**建起来
                # —— 所以退一步再断言。
                require((g18.st().get("enc") or {}).get("frame")
                        == SCENE_TRANS_FRAMES,
                        f"rust battle_transition end {g18.st().get('enc')}")
                g18.d.step(1)
                require(g18.st()["mode"] == "battle",
                        f"rust battle_transition handover {g18.st()['mode']}")
                pngs["battle_transition"] = pngs["battle_transition_f00"]
            finally:
                g18.close()
        if "battle_transition_slice" in scenes:
            # M1012：同一条遭遇的"正常练度"那一支 —— 与 `battle_transition`
            # 一模一样的注入（同一张图、同一个落点、同一条 RIGHT 走路），只把
            # 队伍从**濒死 L5** 换成**健康 L10**：端口 `lead_level` 于是是 10，
            # 1 号道路的野生怪（L2..5）一律 `enemy_level < lead_level`，走
            # `sBattleTransitionTable_Wild[NORMAL]` 的 row[0] = `Slice` —— 与
            # ROM 侧那张 `route1_slice.ss1`（研究所那只 L5 CHARMANDER 练到 L10）
            # 挑出来的 `data[1] = 8` 是同一支 body。窗口 72 帧，capture i 对 ROM
            # 的 `shot f{i}`（相位与 `battle_transition` 同一条：都是
            # `intro.frame == 1` 起、每帧一张）。
            g20 = Game()
            try:
                m01_boot(g20)
                g20.cmd(cmd="give_pokemon", species="CHARMANDER", level=10,
                        ivs=[31] * 6)
                g20.face("down")
                g20.cmd(cmd="warp", map="Route1", x=12, y=7)
                g20.step(SCENE_TRANS_SETTLE)

                def right_slice():
                    g20.d.press_sequence(["right"])
                    g20.d.step(1)

                right_slice()    # 转向 beat 的按下帧
                g20.step(6)
                for _ in range(4):
                    right_slice()
                    g20.step(14)
                st = g20.st()
                require(st["map"] == "Route1" and (st["x"], st["y"]) == (16, 7)
                        and st["mode"] == "overworld",
                        f"rust battle_transition_slice walk {st['map']} "
                        f"({st['x']},{st['y']}) {st['mode']}")
                g20.d.step(1)    # 落步的下一帧 = `intro.frame` 1
                st = g20.st()
                require(st["mode"] == "encounter"
                        and (st.get("enc") or {}).get("frame") == 1,
                        f"rust battle_transition_slice start {st['mode']} "
                        f"{st.get('enc')}")
                # 两只存盘的走路相同，但端口的野生怪由端口自己的 RNG 掷出来 ——
                # 等级 2..5 都 < 10，所以 row 一律是 Slice（`Transition::id()`
                # 的 0x12 是端口那份 `id()` 表给 Slice 的编号）。
                require((st.get("enc") or {}).get("id") == 0x12,
                        f"rust battle_transition_slice body {st.get('enc')}")
                for i in range(SCENE_TRANS_SLICE_FRAMES):
                    png = shots / f"ours_battle_transition_slice_f{i:02d}.png"
                    g20.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"battle_transition_slice_f{i:02d}"] = png
                    if i + 1 < SCENE_TRANS_SLICE_FRAMES:
                        g20.d.step(1)
                # 窗口末尾：最后一张 capture 是 `Slice_Main` #37 上屏的那一帧
                #（`tEffectX` = 240、所有窗口都空 = 整片黑），也是窗口里最后一个
                # 还带 `encounter_intro` 的帧 —— 链条在**下一帧**把它交给战斗
                #（与 `battle_transition` 同一条约定）。
                enc = g20.st().get("enc") or {}
                require(not enc or (enc.get("x") == 240 and enc.get("id") == 0x12),
                        f"rust battle_transition_slice end {g20.st().get('enc')}")
                g20.d.step(1)
                require(g20.st()["mode"] == "battle"
                        and g20.st().get("enc") is None,
                        f"rust battle_transition_slice handover "
                        f"{g20.st()['mode']} {g20.st().get('enc')}")
                pngs["battle_transition_slice"] = \
                    pngs["battle_transition_slice_f00"]
            finally:
                g20.close()
        if "battle_transition_trainer" in scenes:
            # 研究所对手战的整条训练家战开场（M1007），自己的 server。走的是
            # **真正的剧情链**：ROM 那张存盘就是这条链跑出来的，场地的对象状态
            # （对手站在 (9,5)、他的 SQUIRTLE 与玩家的 CHARMANDER 两颗球都已经被
            # 拿走、三个助手各自的朝向）与 `battle_intro` 那套注入差得不少 ——
            # 注入只给 vars/party/flags，不跑链，于是对手还站在地图给的 (5,4)、
            # 三颗球都还在（见 SCENE_EXCLUDE 里那两条对手带与球带）。这条链就是
            # `starter_yesno` 的（下楼、出门、Oak 拦路、进研究所、球那一排、
            # 拿 CHARMANDER、YES/NO 按 YES、昵称问按 NO、对手拿球）。
            g19 = Game(save_path=work / "ours-battle_transition_trainer.json")
            try:
                m01_boot(g19)
                g19.nav_to(10, 7)
                g19.nav_to(10, 3)
                g19.d.press("up")        # onto the stair warp (door-style bump)
                g19.step(180)
                g19.wait("control_ready", 600)
                g19.nav_to(4, 7)
                g19.face("down")
                g19.d.press("down")
                g19.step(120)
                g19.wait("control_ready", 600)
                g19.nav_to(12, 9)
                g19.nav_to(12, 2)
                g19.d.press("up")
                g19.wait("dialogue_open", 300)   # Oak's intercept at (12,1)
                g19.interact()                   # "Don't go out!" (and its pages)
                # The rest of the chain is movement + boxes: wait for the
                # settled ball row instead of counting frames.
                for _ in range(140):
                    s = g19.st()
                    if (s["map"] == "PalletTown_ProfessorOaksLab"
                            and (s["x"], s["y"]) == (6, 4)
                            and s["mode"] == "overworld" and not s.get("script")):
                        break
                    if s["mode"] == "dialog":
                        g19.tap("a")
                    else:
                        g19.step(12)
                require(g19.pos() == ("PalletTown_ProfessorOaksLab", 6, 4),
                        f"trainer transition: not on the ball row ({g19.pos()})")
                g19.nav_to(10, 5)
                g19.face("up")
                g19.d.press("a")         # the CHARMANDER ball at (10,4)
                for _ in range(60):
                    if g19.st().get("dchoice_live"):
                        break
                    g19.tap("a")
                require(g19.st().get("dchoice_live"),
                        "trainer transition: the confirm never asked")
                g19.tap("a")             # YES — the ball is the starter's
                for _ in range(60):
                    if g19.st().get("dchoice_live"):
                        break
                    g19.tap("a")
                require(g19.st().get("dchoice_live"),
                        "trainer transition: the nickname question never asked")
                g19.tap("b")             # NO nickname -> the rival picks his own
                # `…_RivalPicksStarter`: the rival walks to the SQUIRTLE ball,
                # takes it (`removeobject`) and leaves the map var at 3. The
                # walk and its two boxes are one `lock`ed script, so page the
                # boxes out *and* wait for the field to come back —
                # `settle_scene` alone stops after three quiet checks (18
                # frames) and the rival's walk is longer than that (M1007: the
                # walk phase holds the pad, so a direction pressed in it is
                # dropped by both engines).
                for _ in range(160):
                    s = g19.st()
                    if s["mode"] == "overworld" and not s.get("script"):
                        break
                    if s["mode"] == "dialog":
                        g19.tap("a")
                    else:
                        g19.step(6)
                require(g19.st()["mode"] == "overworld"
                        and not g19.st().get("script"),
                        f"trainer transition: the starter chain never ended "
                        f"({g19.st()['mode']}, script="
                        f"{g19.st().get('script')})")
                require(g19.pos() == ("PalletTown_ProfessorOaksLab", 10, 5),
                        f"trainer transition: the chain left the player at "
                        f"{g19.pos()}")
                # The ROM's own seven steps into the trigger row (its drive is
                # `hold DOWN 32 / LEFT 64 / DOWN 16`) — the same tile count, so
                # the walk legs line up too.
                for direction, tiles in SCENE_TRAINER_TRANS_WALK:
                    g19.face(direction)
                    for _ in range(tiles):
                        g19.d.press(direction)
                        g19.step(18)
                # 触发行 (6,8) 把这一帧交给脚本（`lockall` + 那几个 box）；逐帧
                # 走、每帧看一眼 `mode`，`trainer_intro` 一出现就停在它的**第一帧**
                # （`tintro.frame == 1`，与 ROM 的第一帧灰闪同一张画）。
                guard = 0
                while guard < 4000:
                    guard += 1
                    s = g19.st()
                    if s["mode"] == "trainer_intro":
                        break
                    if s["mode"] == "dialog":
                        g19.cmd(cmd="skip_dialogue")
                    else:
                        g19.d.step(1)
                s = g19.st()
                require(s["mode"] == "trainer_intro",
                        f"trainer transition: the intro never started ({s['mode']})")
                require((s.get("tintro") or {}).get("frame") == 1,
                        f"trainer transition: stopped late — {s.get('tintro')}")
                require((s.get("tintro") or {}).get("id") == 0x15,
                        f"trainer transition: the wrong body — {s.get('tintro')}")
                for i in range(SCENE_TRAINER_TRANS_FRAMES):
                    png = shots / f"ours_battle_transition_trainer_f{i:02d}.png"
                    g19.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"battle_transition_trainer_f{i:02d}"] = png
                    if i + 1 < SCENE_TRAINER_TRANS_FRAMES:
                        g19.d.step(1)
                # 窗口末尾：最后一张 capture 是 `FadeScreenBlack` 的全黑那一帧
                # （`AngledWipes_TryEnd` 的 `done` 帧），战斗在**下一帧**建起来
                # —— 所以退一步再断言（与 `battle_transition` 同一条约定）。
                require((g19.st().get("tintro") or {}).get("frame")
                        == SCENE_TRAINER_TRANS_FRAMES,
                        f"trainer transition end {g19.st().get('tintro')}")
                g19.d.step(1)
                require(g19.st()["mode"] == "battle",
                        f"trainer transition handover {g19.st()['mode']}")
                pngs["battle_transition_trainer"] = \
                    pngs["battle_transition_trainer_f00"]
            finally:
                g19.close()
        if "field_bump" in scenes:
            # 顶着墙连踏两个 beat（M999），自己的 server：`warp` 到卧室 (6,6)
            # （debug 的 `warp` 是地图加载，落地面朝南 —— `ResetInitialPlayerAvatar
            # State` 的默认，`debug_warp_to` 的注释写了这一条；parity 同时被
            # `enter_map` 收回 A 腿），再**同向**走一步到 (6,7)：这一步花掉 A 腿、
            # 把窗口的转向 beat 交给 B 腿 —— 正是 `bedroom.ss1` 载入时精灵停在
            # still 索引 1 上、`SetStepAnimHandleAlternation` 映射出的 B 腿
            #（M998 §1.2a/d）。
            #
            # 窗口里端口**不能按住**（debug server 每按一帧必跟一帧全松），所以
            # pad 只在交界帧上按：`SCENE_BUMP_PRESSES` 那几个内容帧。走一步与
            # beat 都是 held movement —— 松开 pad 也照走，只有交界那一帧要读它。
            # 按下帧自己不入 capture（`drive()` 先跑按下帧、再跑 release 帧），
            # ROM 侧在对应处 `wait 1` 跳过同一帧，于是两边逐帧一一对应。
            g17 = Game()
            try:
                m01_boot(g17)
                g17.cmd(cmd="warp", map="PalletTown_PlayersHouse_2F", x=6, y=6)
                g17.step(SCENE_BUMP_SETTLE)
                pre = g17.st()
                require(pre["map"] == "PalletTown_PlayersHouse_2F"
                        and (pre["x"], pre["y"]) == (6, 6)
                        and pre["dir"] == "down",
                        f"rust field_bump start {pre['map']} "
                        f"({pre['x']},{pre['y']}) {pre['dir']}")
                # 走一步 (6,6) -> (6,7)：按下帧 + release 帧 + 剩下的 14 帧。
                g17.d.drive(["down"], frames=1)
                g17.d.step(14)
                st = g17.st()
                require(st["map"] == "PalletTown_PlayersHouse_2F"
                        and (st["x"], st["y"]) == (6, 7) and st["dir"] == "down"
                        and st["mode"] == "overworld",
                        f"rust field_bump step {st['map']} ({st['x']},{st['y']}) "
                        f"{st['dir']} {st['mode']}")
                # 走完这一步之后要再等一拍：端口的**画面**比它的状态慢（小地图里
                # 相机追逐目标，约 1px/帧，见 notes §1.5），窗口第一帧就抓会抓到
                # 还在追的相机（整屏错位）。ROM 侧不受影响（它的相机是瞬时的），
                # 它在自己的 savestate 上等。
                g17.d.step(SCENE_BUMP_STEP_SETTLE)
                # 内容帧 0：转向 beat 的按下帧（不入 capture，ROM 侧 `wait 2` 里的
                # 第二帧），release 帧是端口的内容帧 1 = 窗口的第一张 capture。
                g17.d.drive(["up"], frames=1)
                frame = 1
                for i in range(SCENE_BUMP_FRAMES):
                    png = shots / f"ours_field_bump_f{i:02d}.png"
                    g17.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"field_bump_f{i:02d}"] = png
                    if frame + 1 in SCENE_BUMP_PRESSES:
                        g17.d.drive(["up"], frames=1)
                        frame += 2
                    else:
                        g17.d.step(1)
                        frame += 1
                # 窗口末尾的结构断言（像素门控之外的一条硬约束）：整套动作走完，
                # 玩家应该站在 (6,6)、朝北顶着 NES 那格，字段还在手上 —— 走相 /
                # beat 一旦错位，这里先响。
                st = g17.st()
                require(st["map"] == "PalletTown_PlayersHouse_2F"
                        and (st["x"], st["y"]) == (6, 6) and st["dir"] == "up"
                        and st["mode"] == "overworld",
                        f"rust field_bump end {st['map']} ({st['x']},{st['y']}) "
                        f"{st['dir']} {st['mode']}")
                pngs["field_bump"] = pngs["field_bump_f00"]
            finally:
                g17.close()
        if "field_npc_rank" in scenes:
            # 玩家与 NPC 同一屏里上下相邻的 136 帧（M1004），自己的 server：
            # `warp` 到玩家之家 1F 的 (10,5)（ROM savestate 自己的位置，落地面朝
            # 南），静置 30 帧，再用与 ROM 侧同样顺序的五个 tap 把玩家停在
            # (9,3) 朝左 —— 窗口的起点。窗口里的 tap 按 `SCENE_NPC_RANK_TAPS`：
            # 端口的按下帧（不入 capture）＋ 释放帧正好对上 ROM 的
            # `press`/`release`+`wait 1`（`field_grass` 的同一本账）。
            #
            # 窗口前的帧数两侧**不必相等**：这张场景没有 tileset 动画要凑相位
            # （房间静止，探针实测 21 帧逐字节相同），两边只要停在同一格、同一
            # 朝向即可。
            g18 = Game()
            try:
                m01_boot(g18)
                g18.cmd(cmd="warp", map="PalletTown_PlayersHouse_1F", x=10, y=5)
                g18.step(30)
                for key in ("up", "up", "up"):
                    g18.d.drive([key], frames=1)
                    g18.d.step(17)
                # 三条原地转向（`left`/`right`/`up`，每一步都与当前朝向垂直 ⇒ 只转
                # 不走）：把端口的**腿跨**（`walk_parity`）翻回 ROM 那一条 —— 原作的
                # 腿跨线索是精灵自己的 `animCmdIndex`
                # （`SetStepAnimHandleAlternation`，src/event_object_movement.c:
                # 4747-4764），它跟着 savestate 之前的整段走路历史走；端口换图会把
                # `walk_parity` 归零，所以这张场景靠"多转一次"把相位对齐（实测：少
                # 转这三下，每段动作的头七帧会在重叠处差 ~40px，差的正是两条腿）。
                for key in ("left", "right", "up"):
                    g18.d.drive([key], frames=1)
                    g18.d.step(10)
                # 转向 west，再走一格到 (9,3)：窗口的起点。
                for key in ("left", "left"):
                    g18.d.drive([key], frames=1)
                    g18.d.step(17)
                pre = g18.st()
                require(pre["map"] == "PalletTown_PlayersHouse_1F"
                        and (pre["x"], pre["y"]) == (9, 3) and pre["dir"] == "left",
                        f"rust field_npc_rank start {pre['map']} "
                        f"({pre['x']},{pre['y']}) {pre['dir']}")
                for i in range(SCENE_NPC_RANK_FRAMES):
                    png = shots / f"ours_field_npc_rank_f{i:02d}.png"
                    g18.cmd(cmd="capture_frame", path=str(png))
                    pngs[f"field_npc_rank_f{i:02d}"] = png
                    key = SCENE_NPC_RANK_TAPS.get(i)
                    if key:
                        g18.d.drive([key], frames=1)
                    else:
                        g18.d.step(1)
                # 窗口末尾的结构断言：走完一整圈，玩家应该站在她正下方 (8,5) 朝北。
                st = g18.st()
                require(st["map"] == "PalletTown_PlayersHouse_1F"
                        and (st["x"], st["y"]) == (8, 5) and st["dir"] == "up",
                        f"rust field_npc_rank end {st['map']} "
                        f"({st['x']},{st['y']}) {st['dir']}")
                pngs["field_npc_rank"] = pngs["field_npc_rank_f00"]
            finally:
                g18.close()
        if "field_dialogue" in scenes:
            # Self-sufficient like menu_start: whatever the earlier scenes
            # left behind, stand on the tile the ROM's drive reaches (6,2) —
            # the walk itself is the ROM savestate's own route around the
            # table, so the port only has to be on the square, facing up.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown_PlayersHouse_1F", x=6, y=2)
            g.step(30)
            g.face("up")
            g.step(4)
            g.d.press("a")
            g.step(400)
            # One capture per waiting-cursor phase (four 8-frame phases): the
            # comparison docks it (ANIMATED_SCENES) — the text is static once
            # the printer parks on the `\l`.
            for i in range(ANIMATED_FRAMES):
                png = shots / f"ours_field_dialogue_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("field_dialogue", png)
                pngs[f"field_dialogue_f{i:02d}"] = png
                g.step(1)
        if "naming_screen" in scenes:
            # The naming keyboard (M616-M625's screen, now a scene): a fresh
            # boot driven through the guide and the Pikachu pages to the gender
            # question, answered, so the keyboard comes up with the entry line
            # still empty — the state the ROM's savestate holds. The cursor
            # flashes on a 48-frame cycle (SpriteCB_Cursor's 2-per-3-frames
            # ramp), so the capture runs a whole cycle and the comparison docks
            # the phase.
            # Its own server's *first* new game: the naming screens hook in
            # only while the name is still empty, so `m01_boot` (which names
            # the player) must not run first.
            booted = True
            g.cmd(cmd="newgame")
            stable, last = 0, None
            for _ in range(3000):
                st = g.st()
                intro = st.get("intro") or {}
                if st.get("mode") != "intro":
                    break
                if intro.get("naming"):
                    break
                if (intro.get("page") or 0) < 11:
                    g.d.press("a")
                    g.step(4)
                    continue
                shown = intro.get("shown")
                stable = stable + 1 if shown == last else 0
                last = shown
                if stable >= 8:
                    break
                g.step(4)
            else:
                raise AssertionError("naming_screen: never reached the question")
            # The gender question is up: answer it (A on the default, BOY) and
            # wait for the keyboard.
            for _ in range(200):
                st = g.st()
                intro = st.get("intro") or {}
                if intro.get("naming"):
                    break
                g.d.press("a")
                g.step(6)
            require((g.st().get("intro") or {}).get("naming"),
                    "naming_screen: the keyboard never came up")
            g.step(20)
            for i in range(ANIMATED_FRAMES):
                png = shots / f"ours_naming_screen_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("naming_screen", png)
                pngs[f"naming_screen_f{i:02d}"] = png
                g.step(1)
        if "save_prompt" in scenes:
            # The save dialog (M629): the ROM's savestate is the bedroom, so
            # ours stands on the same tile; START opens the menu on BAG, two
            # DOWNs reach SAVE, and the press brings up the stats window with
            # "Would you like to save the game?" and its YES/NO. The write
            # itself waits for the answer, so the capture stops on the ask.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown_PlayersHouse_2F", x=6, y=7)
            g.step(30)
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            # The port's list opens on POKéDEX (`StartMenu::new`'s cursor 0):
            # four DOWNs land on SAVE. (The ROM's savestate menu sits lower
            # down its own list; the frame that matters is the dialog's.)
            for _ in range(4):
                g.tap("down")
                g.step(8)
            g.tap("a")
            for _ in range(60):
                if g.st().get("dchoice_live"):
                    break
                g.step(4)
            require(g.st().get("dchoice_live"), "save dialog: the ask never came up")
            g.step(20)
            png = shots / "ours_save_prompt.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["save_prompt"] = png
            for _ in range(4):
                g.tap("b")
            g.step(20)
        if "evolution" in scenes:
            # The evolution cutscene's closing page (M863), built the same way
            # the ROM's own drive builds it: the bag's RARE CANDY on a party
            # mon one level below its evolution. The mon is the ROM savestate's
            # own lab starter (`rust_walk_into_rival_battle`'s CHARMANDER, given
            # at level 15 with the MEDIUM_SLOW band's 2035 exp rather than 6),
            # and the bag is walked like the `bag_open` scene: START, seven ups
            # and two downs onto BAG, then the pocket's row, its context menu
            # and USE. The ROM shows a party chooser there ("Use on which
            # POKéMON?"); the port's does the same, and the press on slot 0
            # lands the candy and opens the scene. What the two sides differ
            # on is everything the ROM prints *before* the scene (the level-up
            # pages, which the port's bag use does not model): the scene's own
            # pages are the port's phase 0 pre-text, the spin, and the page
            # this scene captures.
            if not booted:
                m01_boot(g)
                booted = True
            g.cmd(cmd="warp", map="PalletTown_PlayersHouse_2F", x=6, y=7)
            g.step(30)
            g.cmd(cmd="give_pokemon", species="CHARMANDER", level=15, exp=2035,
                  ivs=[22, 5, 15, 20, 20, 17], ot_name="AAAAAAA",
                  met_place="PALLET TOWN", met_level=5, ot_id=11291)
            g.step(6)
            g.cmd(cmd="give_item", item="RARE_CANDY", qty=1)
            g.step(6)
            g.d.press("start")
            g.wait("menu_open", 600)
            g.step(30)
            for _ in range(7):
                g.d.press("up")
                g.step(6)
            for _ in range(2):
                g.d.press("down")
                g.step(10)
            g.d.press("a")           # BAG
            g.step(60)
            g.d.press("a")           # the row's context menu
            g.step(30)
            g.d.press("a")           # its first row: USE
            g.step(40)
            for _ in range(8):       # the chooser: slot 0 is the cursor
                st = g.st()
                if st["mode"] == "evolution":
                    break
                g.d.press("a")
                g.step(30)
            # The scene's own frames — from M864 it runs the ROM's whole
            # `EVOSTATE_*` chain (the fade-up, the intro line, the two cries,
            # the moving background with its sparkle tasks, the silhouette
            # cycle, the flash and the restore), and `phase` counts that chain:
            # 15 is `EVOSTATE_SET_MON_EVOLVED`, the closing page. Step to the
            # page's own waiting cursor rather than counting the frames.
            for _ in range(700):
                evo = g.st().get("evo") or {}
                if evo.get("phase") == 15 and evo.get("waiting"):
                    break
                g.step(6)
            evo = g.st().get("evo") or {}
            require(evo.get("phase") == 15, f"the closing page never came up: {evo}")
            require(evo.get("to") == "CHARMELEON", f"the wrong evolution: {evo}")
            # One capture per frame of the cursor's own bob (nine-frame
            # phases), so the comparison can dock it.
            for i in range(ANIMATED_FRAMES):
                png = shots / f"ours_evolution_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("evolution", png)
                pngs[f"evolution_f{i:02d}"] = png
                if i + 1 < ANIMATED_FRAMES:
                    g.step(2)
        if "map_banner" in scenes:
            # The map-name popup (M628): the ROM's savestate is the popup held
            # open over Pallet Town, the player on the doorstep tile the entry
            # left them on. Ours re-enters the same map through the debug
            # warp — the same banner, the same tile — and settles into the
            # hold before capturing (the box is static for 121 frames).
            if not booted:
                m01_boot(g)
                booted = True
            # (6, 8): the tile the ROM's savestate stands on (the doorstep
            # (6, 7) is one tile north, and no longer re-fires the door on a
            # warp, but it is a tile the scene does not want).
            # The ROM's savestate came out of its own door cutscene: the
            # player walked south off the doorstep and stands at (6, 8)
            # *facing down*. A debug warp keeps whatever facing the drive had
            # (after `m01_boot` that is the back of the player's head), and
            # `face()` presses the d-pad — which would walk another tile. So
            # the scene replays the cutscene's own last step: warped onto the
            # doorstep, one step south, which is exactly where the ROM's
            # savestate stands.
            g.cmd(cmd="warp", map="PalletTown", x=6, y=7)
            # The warp keeps the drive's facing (up): pay the turn beat (M994)
            # before the step south this scene replays.
            g.face("down")
            g.d.press("down")
            g.step(18)
            g.step(24)
            # Pallet Town's flower tiles step on a 16-frame cycle, so the
            # capture runs a whole cycle and the comparison docks the phase.
            for i in range(16):
                png = shots / f"ours_map_banner_f{i:02d}.png"
                g.cmd(cmd="capture_frame", path=str(png))
                pngs.setdefault("map_banner", png)
                pngs[f"map_banner_f{i:02d}"] = png
                g.step(1)
        if "starter_yesno" in scenes:
            # The game's first YES/NO (`PalletTown_ProfessorOaksLab_EventScript_
            # ConfirmCharmander`, scripts.inc:1085-1093): the ball's own
            # `showmonpic` box up, Oak's two-page question typed out, the 6x4
            # window waiting with the cursor on YES. The port walks the ROM's
            # own chain — downstairs, out the door, Oak's intercept, the
            # cutscene into the lab (the frlg m02 route, so the lab's objects
            # stand where the savestate left them) — then takes the ball.
            if not booted:
                m01_boot(g)
                booted = True
            g.nav_to(10, 7)
            g.nav_to(10, 3)
            g.d.press("up")          # onto the stair warp (door-style bump)
            g.step(180)
            g.wait("control_ready", 600)
            g.nav_to(4, 7)
            g.face("down")
            g.d.press("down")
            g.step(120)
            g.wait("control_ready", 600)
            g.nav_to(12, 9)
            g.nav_to(12, 2)
            g.d.press("up")
            # Oak's intercept (`…_EventScript_OakTrigger`: the trigger row at
            # (12,1), `textcolor`, `delay 30`, `playbgm`, `message`): a fixed
            # count cannot land on it — the box is up 30 frames after the
            # trigger fires, which is itself the end of the step, so the old
            # `step(20)` + require here died 28 frames early (M859; the scene
            # had not run since M683, when the oracle was last run whole).
            g.wait("dialogue_open", 300)
            g.interact()             # Oak's first box ("Don't go out!")
            # The rest of the scene is long and mostly movement: Oak walks in,
            # the two of them walk the length of Pallet Town into the lab, and
            # the lab's own entry scene (`ChooseStarterScene`, M627) walks the
            # player to the ball row while its boxes run in parts (M652). The
            # walk alone is ~500 frames — more than `interact()`'s own budget
            # (`step(30)` + one more `interact()` + `settle_scene()` covered
            # ~20 frames of it, M859), so the drive waits for the settled ball
            # row instead of counting frames: page a box while one is up, step
            # otherwise, and stop when the field is quiet on (6,4).
            for _ in range(140):
                s = g.st()
                if (s["map"] == "PalletTown_ProfessorOaksLab"
                        and (s["x"], s["y"]) == (6, 4)
                        and s["mode"] == "overworld" and not s.get("script")):
                    break
                if s["mode"] == "dialog":
                    g.tap("a")
                else:
                    g.step(12)
            require(g.pos() == ("PalletTown_ProfessorOaksLab", 6, 4),
                    f"starter scene: not on the ball row ({g.pos()})")
            g.nav_to(10, 5)
            g.face("up")
            g.d.press("a")           # the CHARMANDER ball at (10,4)
            # Page the question to its own YES/NO row. The ROM's capture is the
            # moment the box is up and nothing has been pressed yet.
            for _ in range(60):
                if g.st().get("dchoice_live"):
                    break
                g.tap("a")
            require(g.st().get("dchoice_live"),
                    "starter scene: the confirm never asked")
            png = shots / "ours_starter_yesno.png"
            g.cmd(cmd="capture_frame", path=str(png))
            pngs["starter_yesno"] = png
    finally:
        g.close()
    if "battle_turn" in scenes:
        # M1009：第一场战斗的一个回合里**逐帧对齐的那一段**（招式动画的 20 张可见
        # 画面）。自己的 server：一场新对战（与其它招式场景同一条注入 + walk-on
        # 行走），到行动菜单后 FIGHT → 第一招 SCRATCH，再从动画第一张画了东西的
        # 那一帧（`SCENE_TURN_ANIM_FRAME`）起 `SCENE_TURN_FRAMES` 张逐帧 capture。
        #
        # 选招那一拍**不能**用 `tap`（那是 13 帧，动画会一口气跑过去）：`drive(…,
        # frames=1)` 是"按下那一帧 + 一帧"，状态里 `anim.frame` 正好是 1，之后一帧
        # 一帧地走到 5 —— 与 ROM 的 `hold A 4`（4 帧）落点是同一个锚（动画自己的
        # 第 5 帧），所以两边的按压形状不同也不影响这一场（锚不在按压上）。
        g20 = Game(save_path=work / "ours-battle_turn.json")
        try:
            rust_enter_rival_battle(g20, shots, pngs, False)
            g20.tap("a")             # FIGHT
            g20.step(81)             # the ROM's own 94-frame list gap
            require(((g20.st() or {}).get("battle") or {}).get("phase") == "moves",
                    "battle_turn: the move list never opened")
            g20.d.drive(["a"], frames=1)     # pick SCRATCH
            for _ in range(600):
                anim = ((g20.st().get("battle") or {}).get("anim") or {})
                if (anim.get("label") == SCENE_TURN_LABEL
                        and anim.get("frame") == SCENE_TURN_ANIM_FRAME):
                    break
                g20.d.step(1)
            else:
                raise AssertionError(
                    "battle_turn: never reached "
                    f"{SCENE_TURN_LABEL} frame {SCENE_TURN_ANIM_FRAME}")
            for i in range(SCENE_TURN_FRAMES):
                png = shots / f"ours_battle_turn_f{i:02d}.png"
                g20.cmd(cmd="capture_frame", path=str(png))
                pngs[f"battle_turn_f{i:02d}"] = png
                if i + 1 < SCENE_TURN_FRAMES:
                    g20.d.step(1)
            # 窗口末尾的结构断言（像素门控之外的一条硬约束）：`SCENE_TURN_FRAMES` 帧
            # 走完，招式动画正停在**它自己最后一帧**上（SCRATCH 的动画 M1036 起是 29
            # 帧 = 真机自己的 29，第 5..28 帧正是这 24 张），再走一帧就结束 —— 驱动要是
            # 少走/多走一帧、或者 `Cmd_end` 的闸门又变了长度，这里先响（M1023 §10 就是
            # 它先响的；M1036 的补丁让它按真机的长度又响了一次，窗口跟着长一帧）。
            anim = ((g20.st().get("battle") or {}).get("anim")) or {}
            require(
                anim.get("label") == SCENE_TURN_LABEL
                and anim.get("frame") == SCENE_TURN_ANIM_FRAME + SCENE_TURN_FRAMES - 1,
                f"battle_turn end: the animation should end here, got {anim}",
            )
            g20.d.step(1)
            anim = ((g20.st().get("battle") or {}).get("anim")) or {}
            require(anim.get("label") != SCENE_TURN_LABEL,
                    f"battle_turn end: the animation outlived the window ({anim})")
            pngs["battle_turn"] = pngs["battle_turn_f00"]
        finally:
            g20.close()
    if "battle_oak_page" in scenes:
        # M1014：第一场战斗的**大木教程页**（`gText_InflictingDamageIsKey`）的前
        # 40 帧。自己的 server：一场新对战（与 `battle_turn` 同一条注入 + walk-on
        # 行走），到行动菜单后 FIGHT → 第一招 SCRATCH。锚是**这一页自己的第一张
        # 画**：端口的 `battle.oak_page.t == SCENE_OAK_PAGE_T`（35 = 换窗那一帧，
        # ROM 的第 224 帧）—— 那一帧上场地窗立起来、第一个字一起落，两侧的字数
        # 都必须正好是 1（下面那条 require 就是它）。窗口 40 帧就是这一页自己的
        # 打字机（每字 4 帧、换行多 3 帧），末尾那条结构断言钉住第 40 帧上的 10 个字。
        g21 = Game(save_path=work / "ours-battle_oak_page.json")
        try:
            rust_enter_rival_battle(g21, shots, pngs, False)
            g21.tap("a")             # FIGHT
            g21.step(81)             # the ROM's own 94-frame list gap
            require(((g21.st() or {}).get("battle") or {}).get("phase") == "moves",
                    "battle_oak_page: the move list never opened")
            g21.d.drive(["a"], frames=1)     # pick SCRATCH
            for _ in range(900):
                page = ((g21.st().get("battle") or {}).get("oak_page")) or {}
                if page.get("t") == SCENE_OAK_PAGE_T:
                    break
                g21.d.step(1)
            else:
                raise AssertionError("battle_oak_page: the page never swapped in")
            require(page.get("window") is True and page.get("revealed") == 1,
                    "battle_oak_page: the swap frame should carry the window and "
                    f"the page's first character, got {page}")
            for i in range(SCENE_OAK_FRAMES):
                png = shots / f"ours_battle_oak_page_f{i:02d}.png"
                g21.cmd(cmd="capture_frame", path=str(png))
                pngs[f"battle_oak_page_f{i:02d}"] = png
                if i + 1 < SCENE_OAK_FRAMES:
                    g21.d.step(1)
            page = ((g21.st().get("battle") or {}).get("oak_page")) or {}
            require(page.get("revealed") == 10,
                    "battle_oak_page end: ten characters should be up, got "
                    f"{page}")
            pngs["battle_oak_page"] = pngs["battle_oak_page_f00"]
        finally:
            g21.close()
    if "battle_move_anim_growl" in scenes:
        # Its own fresh battle: the ROM scene loads the savestate (the action
        # menu at full HP), so the port must start the same turn rather than
        # a later one with its HP already down.
        g2 = Game()
        try:
            rust_enter_rival_battle(g2, shots, pngs, False)
            g2.tap("a")          # FIGHT
            g2.step(81)          # the ROM's own 94-frame list gap
            g2.tap("right")      # the list's second entry (GROWL)
            g2.tap("a")
            for _ in range(600):
                st = g2.st()
                anim = (st.get("battle") or {}).get("anim")
                # GROWL's script is inside `call RoarEffect` for the frames the
                # noise lines are alive, so the label is not `Move_GROWL` there
                # (docs/regression-m677 §5) — anchor on the animation's own
                # frame, whatever label it is currently running.
                if anim and anim["frame"] >= MOVE_ANIM2_FRAME:
                    break
                g2.step(1)
            else:
                raise AssertionError(
                    "battle_move_anim_growl: never reached "
                    f"{MOVE_ANIM2_LABEL} frame {MOVE_ANIM2_FRAME}")
            png = shots / "ours_battle_move_anim_growl.png"
            g2.cmd(cmd="capture_frame", path=str(png))
            pngs["battle_move_anim_growl"] = png
        finally:
            g2.close()
    if "battle_move_anim_pound" in scenes:
        # M1017's POUND frame, on its own fresh battle like the other move
        # scenes: the starter is handed POUND in slot 1 (the ROM-side twin is
        # the `set_move` fixture) and the capture is the animation's own frame
        # 7, the shake's third write.
        g10 = Game()
        try:
            rust_enter_rival_battle(g10, shots, pngs, False, moves=MOVE_ANIM10_MOVES)
            g10.tap("a")         # FIGHT
            g10.step(81)         # the ROM's own 94-frame list gap
            g10.tap("a")         # the list's first entry (POUND)
            for _ in range(600):
                st = g10.st()
                anim = (st.get("battle") or {}).get("anim")
                if anim and anim["frame"] >= MOVE_ANIM10_FRAME:
                    break
                g10.step(1)
            else:
                raise AssertionError(
                    "battle_move_anim_pound: never reached "
                    f"{MOVE_ANIM10_LABEL} frame {MOVE_ANIM10_FRAME}")
            png = shots / "ours_battle_move_anim_pound.png"
            g10.cmd(cmd="capture_frame", path=str(png))
            pngs["battle_move_anim_pound"] = png
        finally:
            g10.close()
    if "battle_move_anim_sting" in scenes:
        # M857's Poison Sting frame, on its own fresh battle like GROWL's: the
        # starter is handed POISON STING in slot 1 (the ROM-side twin is the
        # `set_move` fixture), the A picks that slot, and the capture is the
        # animation's own frame — the needle is mid-flight there.
        g3 = Game()
        try:
            rust_enter_rival_battle(g3, shots, pngs, False, moves=MOVE_ANIM3_MOVES)
            g3.tap("a")          # FIGHT
            g3.step(81)          # the ROM's own 94-frame list gap
            g3.tap("a")          # the list's first entry (POISON STING)
            for _ in range(600):
                st = g3.st()
                anim = (st.get("battle") or {}).get("anim")
                if anim and anim["frame"] >= MOVE_ANIM3_FRAME:
                    break
                g3.step(1)
            else:
                raise AssertionError(
                    "battle_move_anim_sting: never reached "
                    f"{MOVE_ANIM3_LABEL} frame {MOVE_ANIM3_FRAME}")
            png = shots / "ours_battle_move_anim_sting.png"
            g3.cmd(cmd="capture_frame", path=str(png))
            pngs["battle_move_anim_sting"] = png
        finally:
            g3.close()
    if "battle_use_potion" in scenes:
        # M868's in-battle item chain on the port: the same battle, a SUPER
        # POTION in the bag (`give_item`, the twin of the ROM's `bag_item`) and
        # the Charmander hurt the same way (`give_pokemon`'s own `hp`).  The
        # drive walks BAG -> the row's A menu -> USE -> the party screen's
        # "Use on which POKéMON?" -> the mon; the shot waits the HP crawl out
        # (the party row is the debug state's own `party`) plus the port's beat
        # for the restored-HP line.
        g6 = Game()
        try:
            # The item has to be in the bag *before* the battle starts: the
            # battle carries its own bag copy (`Battle::new`), so a `give_item`
            # afterwards lands in the field's and the battle's stays empty.
            g6.cmd(cmd="give_item", item=MOVE_ITEM_LABEL, qty=5)
            rust_enter_rival_battle(g6, shots, pngs, False, hp=MOVE_ITEM_HP)
            # The harness's own item walk (`use_battle_item`'s two steps): the
            # action grid onto BAG, then the bag page's row menu and USE.
            g6.battle_action("BAG")
            g6.bag_use(MOVE_ITEM_LABEL)
            # The party screen is up now (`EnterPartyFromItemMenuInBattle`);
            # its band asks "Use on which POKéMON?" and the A picks the lead —
            # the port has no tutorial voiceover to page out first, so this is
            # the same press the ROM's `MOVE_ITEM_VOICEOVER_TAPS` + 1 reaches.
            for _ in range(200):
                b = (g6.st().get("battle") or {})
                if b.get("phase") == "bag":
                    break
                g6.step(1)
            g6.step(20)
            g6.tap("a")
            # Wait the crawl out: the lead's HP reaching its max is the cue the
            # restored-HP line follows.
            for _ in range(600):
                st = g6.st()
                lead = (st.get("party") or [{}])[0]
                if lead.get("hp") == lead.get("max") and lead.get("max"):
                    break
                g6.step(1)
            g6.step(MOVE_ITEM_SETTLE)
            png = shots / "ours_battle_use_potion.png"
            g6.cmd(cmd="capture_frame", path=str(png))
            pngs["battle_use_potion"] = png
        finally:
            g6.close()
    if "battle_move_anim_watergun" in scenes:
        # M866's Water Gun frame, on its own fresh battle like the other two
        # move scenes: the starter is handed WATER GUN in slot 1 (the ROM-side
        # twin is the `set_move` fixture) and the A picks that slot.  The
        # capture is MOVE_ANIM4_FRAME: the first droplet is mid flight and mid
        # wobble there, which is the frame the port's new affine runner has to
        # land exactly — and the last one the port's live animation reaches
        # before the foe's beat replaces it (the scene's own note above SCENES).
        # The label is checked too: a drive that reached the frame with someone
        # else's animation up (the stale `Move_STRUGGLE` fallback) must fail
        # rather than compare the wrong thing.
        g5 = Game()
        try:
            rust_enter_rival_battle(g5, shots, pngs, False, moves=MOVE_ANIM4_MOVES)
            g5.tap("a")          # FIGHT
            g5.step(81)          # the ROM's own 94-frame list gap
            g5.tap("a")          # the list's first entry (WATER GUN)
            for _ in range(900):
                st = g5.st()
                anim = (st.get("battle") or {}).get("anim")
                if (anim and anim["frame"] >= MOVE_ANIM4_FRAME
                        and anim.get("label") == MOVE_ANIM4_LABEL):
                    break
                g5.step(1)
            else:
                raise AssertionError(
                    "battle_move_anim_watergun: never reached "
                    f"{MOVE_ANIM4_LABEL} frame {MOVE_ANIM4_FRAME}")
            png = shots / "ours_battle_move_anim_watergun.png"
            g5.cmd(cmd="capture_frame", path=str(png))
            pngs["battle_move_anim_watergun"] = png
        finally:
            g5.close()
    if "battle_move_anim_jumpkick" in scenes:
        # M870's Jump Kick frame, on its own fresh battle like the other three
        # move scenes: the starter is handed JUMP KICK in slot 1 (the ROM-side
        # twin is the `set_move` fixture) and the A picks that slot.  The
        # capture is MOVE_ANIM5_FRAME, mid-flight between the target's own
        # origin and the target's anchor: `AnimTravelDiagonally` walks its 8.8
        # accumulator (3, -1) → (31, -15) over ten callbacks there.  The label
        # is checked too, so a drive that reached the frame with someone else's
        # animation up must fail rather than compare the wrong thing.
        g7 = Game()
        try:
            rust_enter_rival_battle(g7, shots, pngs, False, moves=MOVE_ANIM5_MOVES)
            g7.tap("a")          # FIGHT
            g7.step(81)          # the ROM's own 94-frame list gap
            g7.tap("a")          # the list's first entry (JUMP KICK)
            for _ in range(900):
                st = g7.st()
                anim = (st.get("battle") or {}).get("anim")
                if (anim and anim["frame"] >= MOVE_ANIM5_FRAME
                        and anim.get("label") == MOVE_ANIM5_LABEL):
                    break
                g7.step(1)
            else:
                raise AssertionError(
                    "battle_move_anim_jumpkick: never reached "
                    f"{MOVE_ANIM5_LABEL} frame {MOVE_ANIM5_FRAME}")
            png = shots / "ours_battle_move_anim_jumpkick.png"
            g7.cmd(cmd="capture_frame", path=str(png))
            pngs["battle_move_anim_jumpkick"] = png
        finally:
            g7.close()
    if "battle_move_anim_stringshot" in scenes:
        # M875's String Shot frame, on its own fresh battle like the other four
        # move scenes: the starter is handed STRING SHOT in slot 1 (the ROM-side
        # twin is the `set_move` fixture) and the A picks that slot.  The
        # capture is MOVE_ANIM6_FRAME: the field carries the script's own
        # palette fade (9/16 toward black) and the two strings that are up are
        # in their blink-off stretch, so the frame is the darkened background
        # under the mons, the boxes and the message box — nothing else is
        # drawn.  The label is checked too, so a drive that reached the frame
        # with someone else's animation up must fail rather than compare the
        # wrong thing.
        g8 = Game()
        try:
            rust_enter_rival_battle(g8, shots, pngs, False, moves=MOVE_ANIM6_MOVES)
            g8.tap("a")          # FIGHT
            g8.step(81)          # the ROM's own 94-frame list gap
            g8.tap("a")          # the list's first entry (STRING SHOT)
            for _ in range(900):
                st = g8.st()
                anim = (st.get("battle") or {}).get("anim")
                if (anim and anim["frame"] >= MOVE_ANIM6_FRAME
                        and anim.get("label") == MOVE_ANIM6_LABEL):
                    break
                g8.step(1)
            else:
                raise AssertionError(
                    "battle_move_anim_stringshot: never reached "
                    f"{MOVE_ANIM6_LABEL} frame {MOVE_ANIM6_FRAME}")
            png = shots / "ours_battle_move_anim_stringshot.png"
            g8.cmd(cmd="capture_frame", path=str(png))
            pngs["battle_move_anim_stringshot"] = png
        finally:
            g8.close()
    if "battle_move_anim_earthquake" in scenes:
        # M881's Earthquake frame: the move whose animation scrolls the
        # *terrain* itself, on the frame the shake's first write's stretch is
        # up with the battlers' half already showing (the ROM's own index 131).
        g9 = rust_shake_anim_frame(shots, pngs, "EARTHQUAKE", 4, MOVE_ANIM7_TERRAIN_X)
        try:
            png = shots / "ours_battle_move_anim_earthquake.png"
            g9.cmd(cmd="capture_frame", path=str(png))
            pngs["battle_move_anim_earthquake"] = png
        finally:
            g9.close()
    if "battle_move_anim_earthquake_terrain" in scenes:
        # …and the frame before it: the field at +13 with both mon sprites
        # still at rest (the ROM's index 130) — the screen the port can only
        # reach with the battlers' half lagging the terrain's write.
        g9 = rust_shake_anim_frame(shots, pngs, "EARTHQUAKE", 3, MOVE_ANIM7_TERRAIN_X)
        try:
            png = shots / "ours_battle_move_anim_earthquake_terrain.png"
            g9.cmd(cmd="capture_frame", path=str(png))
            pngs["battle_move_anim_earthquake_terrain"] = png
        finally:
            g9.close()
    if "battle_move_anim_fissure" in scenes:
        # M882's Fissure frame: the shake's first write with the *single*
        # battler half up — Fissure shakes only its target (`ANIM_TARGET`), so
        # the foe rides the write and the player stays put (the ROM's own
        # index 118).
        g9 = rust_shake_anim_frame(shots, pngs, "FISSURE", 7, MOVE_ANIM9_TERRAIN_X)
        try:
            png = shots / "ours_battle_move_anim_fissure.png"
            g9.cmd(cmd="capture_frame", path=str(png))
            pngs["battle_move_anim_fissure"] = png
        finally:
            g9.close()
    if "summary_moves_twoword" in scenes:
        # M858: the KNOWN MOVES page of a mon whose second slot holds a
        # two-word move.  Its own fresh session — the other summary scenes
        # share the SCRATCH/GROWL fixture — with the same mon the savestate
        # carries (Lv6, 22/22 HP, the SKILLS page's numbers, exp 205) and the
        # slot patched the way the ROM's `set_move` fixture patches it.
        g4 = Game()
        try:
            g4.cmd(cmd="reset_party")
            g4.cmd(cmd="warp", map="PalletTown_ProfessorOaksLab", x=5, y=5)
            g4.cmd(cmd="give_pokemon", species="CHARMANDER", level=6,
                   ivs=[22, 13, 14, 20, 6, 22], exp=205,
                   moves=list(MOVE_TWOWORD_MOVES),
                   ot_name="AAAAAAA", met_place="PALLET TOWN", met_level=5,
                   ot_id=11291)
            g4.step(20)
            g4.wait("control_ready", 300)
            g4.tap("start")
            g4.step(90)
            g4.tap("down")           # POKéMON below POKéDEX
            g4.step(20)
            g4.tap("a")
            g4.step(180)
            g4.tap("a")              # the action window
            g4.step(90)
            g4.tap("a")              # SUMMARY (the INFO page)
            g4.step(100)
            g4.tap("right")          # the SKILLS page
            g4.step(100)
            g4.tap("right")          # the KNOWN MOVES page
            g4.step(100)
            png = shots / "ours_summary_moves_twoword.png"
            g4.cmd(cmd="capture_frame", path=str(png))
            pngs["summary_moves_twoword"] = png
        finally:
            g4.close()
    return pngs


# ── calibration ─────────────────────────────────────────────────────────

def calibrate(work, shots, rom_bedroom_png, ours_bedroom_png, mgba):
    results = {}
    # 1. ROM self: replay the same savestate scene — deterministic emu => 0
    again = shots / "rom_bedroom_again.png"
    run_rom_script(work, [
        "load " + str(work / "states" / "bedroom.ss1"),
        f"wait {SETTLE_FRAMES}",
        "shot " + str(again),
    ], "rom_self", mgba)
    s = diff_stats(load(rom_bedroom_png), load(again))
    results["rom_self_zero"] = {"diff_pixels": s["diff_pixels"], "ok": s["diff_pixels"] == 0}
    # 2. Rust self: recapture via a second full intro drive
    pngs = rust_scenes(work, shots, ["bedroom"])
    s = diff_stats(load(ours_bedroom_png), load(pngs["bedroom"]))
    results["ours_self_zero"] = {"diff_pixels": s["diff_pixels"], "ok": s["diff_pixels"] == 0}
    # 3. Injection: an 8x8 gray patch must be detected exactly (64 px)
    a = load(rom_bedroom_png)
    patched = a.copy()
    for y in range(70, 78):
        for x in range(100, 108):
            patched.putpixel((x, y), (248, 248, 248))
    s = diff_stats(patched, load(rom_bedroom_png))
    results["injection_detected"] = {"diff_pixels": s["diff_pixels"],
                                     "ok": s["diff_pixels"] == 64,
                                     "bbox": s["bbox"]}
    return results


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--output", type=Path, help="new evidence directory (default under the checkout's tmp/)")
    ap.add_argument("--scenes", default=",".join(SCENES))
    ap.add_argument("--mgba", type=Path, default=MGBA_HEADLESS,
                    help=f"path to mgba-headless binary (build: clang "
                         f"tools/mgba/headless.c -o {MGBA_HEADLESS} "
                         f"-I/opt/homebrew/include -L/opt/homebrew/lib -lmgba)")
    ap.add_argument("--setup-only", action="store_true",
                    help="only (re)build the ROM savestates, no comparison")
    # Strict is the *default* now that every scene passes: a `needs_review`
    # scene means a real regression, and the old lax behaviour silently exited
    # 0 on one (review feedback, 2026-09-16). `--strict` stays accepted so the
    # commands in the regression docs keep working; `--lax` restores the old
    # behaviour for a work-in-progress scene sweep.
    ap.add_argument("--strict", action="store_true",
                    help="accepted for compatibility — strict is the default")
    ap.add_argument("--lax", action="store_true",
                    help="exit 0 even when a scene's verdict is not `pass` "
                         "(the pre-M681 behaviour)")
    args = ap.parse_args()

    mgba = ensure_mgba(args.mgba)
    require(ROM_SRC.exists(), f"missing ROM {ROM_SRC}")

    scenes = [s for s in args.scenes.split(",") if s]
    # The calibration replays the bedroom scene on both sides (ROM self-compare,
    # Rust self-compare, injected-patch detection), so its frame has to be in
    # the set — say so instead of dying with a KeyError later.
    require("bedroom" in scenes, "--scenes must include bedroom (calibration)")
    for s in scenes:
        require(s in SCENES, f"unknown scene {s}")

    output = args.output or new_run_dir("vo-run-")
    require(not output.exists() or not any(output.iterdir()),
            "use an empty output directory (evidence is never overwritten)")
    shots = output / "shots"
    states = output / "states"
    shots.mkdir(parents=True, exist_ok=True)
    states.mkdir(parents=True, exist_ok=True)

    # The setup's isolated ROM copy (no battery file next to it, so the drive
    # can never touch the real-progress .sav in assets/) is `build_rom_states`'
    # own job; scripts+logs live in the output dir, and cwd for the sidecar is
    # tools/mgba.
    work = output

    report = {"scenes": scenes, "started": time.strftime("%Y-%m-%d %H:%M:%S")}
    started = time.monotonic()

    if not (states / "bedroom.ss1").exists() or args.setup_only:
        log = build_rom_states(work, mgba)
        st = diff_stats(load(shots / "setup_bedroom.png"),
                        load(shots / "setup_bedroom_stability.png"))
        report["setup"] = {"stability_diff_pixels": st["diff_pixels"],
                           "log_tail": log.strip().splitlines()[-3:]}
        print(f"[setup] done, stability diff {st['diff_pixels']}px", flush=True)
        if args.setup_only:
            report["wall_seconds"] = round(time.monotonic() - started, 1)
            (output / "report.json").write_text(json.dumps(report, indent=2))
            print(f"Report: {output / 'report.json'}")
            return 0

    rom_pngs = {s: rom_scene(work, shots, s, mgba) for s in scenes}
    # Scenes the shared run cannot afford:
    #   battle_intro     leaves a battle running, which blocks the intro drive a
    #   battle_typing    later scene would need (m01_boot is not re-entrant);
    #   mail_read_text   spends thousands of frames writing a mail, and the
    #                    battle scenes' own RNG streams (the rival's starter is
    #                    rolled when its battle starts) are frame-count
    #                    sensitive — running it in the shared server moved the
    #                    three battle scenes by 74px (docs/regression-m509);
    #   field_dialogue   run *after* the battle block, so the shared server is
    #   field_sign       mid-battle when they start: the warp lands in the
    #                    overworld but the input goes to the battle menu
    #                    (measured: field_dialogue's first capture came back a
    #                    battle screen).
    #   evolution        spends a candy and evolves the party's lead, and the
    #                    shared server's party is what every earlier scene's
    #                    drive was built around (`give_pokemon` alone would
    #                    leave the extra mon behind for the scenes after it).
    # Each gets its own server/save.
    own_run = [sc for sc in ("battle_intro", "battle_typing", "battle_turn",
                         "battle_oak_page",
                             "battle_transition_trainer", "mail_read_text",
                             "double_battle",
                             "field_dialogue", "field_sign", "field_furniture",
                             "intro_oak", "starter_yesno", "map_banner",
                             "save_prompt", "naming_screen", "evolution")
               if sc in scenes]
    other = [sc for sc in scenes if sc not in own_run]
    ours_pngs = rust_scenes(work, shots, other) if other else {}
    for sc in own_run:
        ours_pngs.update(rust_scenes(work, shots, [sc], save_name=f"ours-{sc}.json"))

    report["comparisons"] = {}
    for s in scenes:
        if s in SEQUENCE_SCENES:
            # A per-frame sequence: the ROM's frame i against ours, in order.
            seq = []
            worst = None
            for i in range(SCENE_SEQ_FRAMES.get(s, SEQUENCE_FRAMES)):
                rom_p = shots / f"rom_{s}_f{i:02d}.png"
                our_p = ours_pngs.get(f"{s}_f{i:02d}")
                require(rom_p.exists() and our_p is not None,
                        f"{s}: frame {i} missing (rom={rom_p.exists()})")
                frame_st = diff_stats(load(rom_p), load(our_p),
                                      exclude=SCENE_EXCLUDE.get(s))
                seq.append({"frame": i, "diff_pixels": frame_st["diff_pixels"],
                            "diff_pct": frame_st["diff_pct"],
                            "bbox": frame_st["bbox"]})
                if worst is None or frame_st["diff_pixels"] > worst[1]["diff_pixels"]:
                    worst = (i, frame_st, rom_p, our_p)
            require(worst is not None, f"{s}: no frames captured")
            worst_i, st, rom_pngs[s], ours_pngs[s] = worst
            st["worst_frame"] = worst_i
            st["frames"] = seq
            if s in SEQUENCE_EXACT_SCENES:
                # Every frame byte-identical, not "under the verdict's 0.5 %":
                # this scene exists to pin a frame *count* (docs/regression-
                # m896), where one frame of slack is a whole box's worth of
                # pixels and a threshold would never see it.
                off = [(f["frame"], f["diff_pixels"]) for f in seq
                       if f["diff_pixels"]]
                require(not off,
                        f"{s}: frames must be 0 px, got "
                        + ", ".join(f"f{i}={n}px" for i, n in off))
        elif s in ANIMATED_SCENES:
            best = None
            for i in range(SCENE_ANIM_FRAMES.get(s, ANIMATED_FRAMES)):
                cand = ours_pngs.get(f"{s}_f{i:02d}")
                if cand is None:
                    continue
                st = diff_stats(load(rom_pngs[s]), load(cand),
                                exclude=SCENE_EXCLUDE.get(s))
                if best is None or st["diff_pixels"] < best[1]["diff_pixels"]:
                    best = (i, st, cand)
            require(best is not None, f"{s}: no phase frames captured")
            phase, st, cand = best
            st["phase_frame"] = phase
            ours_pngs[s] = cand
        else:
            st = diff_stats(load(rom_pngs[s]), load(ours_pngs[s]),
                            exclude=SCENE_EXCLUDE.get(s))
        if s == "battle_oaks_lab_rival":
            # The action menu waits for input: the ROM frame 30 frames later
            # must be identical, otherwise the drive desynced into an
            # animation and the comparison is measuring the wrong state.
            again = shots / f"rom_{s}_stability.png"
            require(again.exists(), f"{s}: no stability frame")
            st["rom_stability_diff_pixels"] = diff_stats(
                load(rom_pngs[s]), load(again))["diff_pixels"]
        composite(rom_pngs[s], ours_pngs[s], shots / f"cmp_{s}.png", st)
        st["verdict"] = "pass" if st["diff_pct"] <= 0.5 and st["best_offset"] == [0, 0] else "needs_review"
        # Record the raw difference next to the one the scene's exclusion band
        # produced: a scene whose band hides most of the delta must not read as
        # a clean sheet (review feedback, 2026-09-16).
        raw = diff_stats(load(rom_pngs[s]), load(ours_pngs[s]))
        st["diff_pixels_no_exclude"] = raw["diff_pixels"]
        st["diff_pct_no_exclude"] = raw["diff_pct"]
        report["comparisons"][s] = st
        print(f"[compare] {s}: {st['diff_pct']}% "
              f"({st['diff_pixels']}px) offset={st['best_offset']} "
              f"bbox={st['bbox']} -> {st['verdict']}", flush=True)

    print("[calibration] running...", flush=True)
    report["calibration"] = calibrate(work, shots, rom_pngs["bedroom"],
                                      ours_pngs["bedroom"], mgba)
    report["calibration_ok"] = all(v.get("ok") for v in report["calibration"].values())
    report["wall_seconds"] = round(time.monotonic() - started, 1)
    review = [s for s, st in report["comparisons"].items()
              if st["verdict"] != "pass"]
    report["strict"] = not args.lax
    report["needs_review"] = review
    report["strict_ok"] = not review
    (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"Report: {output / 'report.json'}")
    if not report["calibration_ok"]:
        return 1
    if not args.lax and review:
        print(f"[strict] {len(review)} scene(s) need review: "
              + ", ".join(f"{s} ({report['comparisons'][s]['diff_pct']}%)"
                          for s in review), flush=True)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
