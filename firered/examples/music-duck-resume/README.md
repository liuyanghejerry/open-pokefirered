# Restoring BGM ducking after silent scene reconstruction

The browser audio backend retains only preview cry/fanfare timing and priority,
not their sound requests. BGM resumes at the corresponding duck gain; simulated
frames expire the state. Pitch/chorus and release duration are accounted for.
Rewind/zero-frame reset, explicit stop, last-owner resource release and a natural
live source end clear the matching state. Native non-preview playback continues
to use its actual voices.

- duck-tests.log: silent restoration, priority, pitched duration, explicit release,
  natural end, stop, buffer release and rewind; no historical sound starts.
- fade-tests.log, resume-tests.log, cache-tests.log: existing envelope, loop and cache regressions.
- wasm-build.log: local debug build passed.
- browser.log: actual WASM draft script with custom cry and native MUS_OBTAIN_ITEM;
  seek45→gain .25, seek105→1, seek135→0, seek500→1. All created sources looped
  BGM, so the historical cry and fanfare were not replayed. Project IndexedDB and
  localStorage were unchanged. scene.png visually inspected.
- fade-browser.log: actual fadeout script silent-seek regression passed.

This verifies scene audio reconstruction; it does not certify every original sound
asset, every simultaneous cry configuration, or whole-game editing completion.
