# Ball open-shell correction (2026-10-20)

The previous converter applied the Poké Ball shell **and palette** to all 12
kinds. Running the original `LoadBallGfx` proves that nine kinds share only
indices and retain their own palette; Dive, Luxury and Premier keep their
own third-frame art. The corrected converter matches all 36 expected frames.
The first two frames of every kind and particle bytes are unchanged.

The replacement Rust test failed against the old assets before the converter
was changed (`data-red.json`). The corrected data suite passed 753 tests,
with one existing ignored test (`data-full-green.json`). That full-suite
binary also includes pending field-text changes in the workspace; it is not
an assertion that those changes have passed application or runtime QA.

The self-contained original-C fixture and its explicit host limitations are
in `../../assets/recreation-battle-pp/ball-open-native/README.md`. Original
checkout and portable execution both passed 24 cold/warm cases at O0/O2.
The comparison image was actually viewed: corrected and C-reference rows
agree, including the three exception patterns. This is asset verification,
not proof of the complete ball animation or capture controller.

Re-run the data tests from `firered/`:

```sh
cargo test -p firered-data --lib battle_balls::
```

The application printer migration is still undergoing regression diagnosis.
No browser deployment or change to the user's save was made for this fix.
