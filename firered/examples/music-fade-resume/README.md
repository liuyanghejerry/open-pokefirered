# Music fade restoration in scene previews

WebAudio now retains the active BGM volume envelope alongside the music request.
Silent reconstruction updates the envelope even without a live source. Resuming
uses the simulated frame to compute current volume and schedules only the remaining
ramp; script pause freezes it and resume reanchors it. A replacement song starts
with its own normal volume and does not inherit the previous envelope.

- fade-tests.log: silent fade-out/in, midpoint, completed fade, script pause/resume and replacement song.
- resume-tests.log: loop offset, muted unlock, no historical SE replay, release lifecycle.
- cache-tests.log: reference counts for cry/sfx/music and native cache retention.
- wasm-build.log: local debug WASM build.
- browser.log: actual draft script `fadeoutbgm 6` (384 frames) through WASM;
  seek222 resumes approximately half the configured 63/127 gain, seek450 resumes
  at zero. IndexedDB project and localStorage unchanged. scene.png inspected.

Browser test fixture now uses project-draft.js instead of an obsolete localStorage
key. An initial test assumed the JS speed unit equalled the script argument; the
native command multiplies it by four. Expected midpoint corrected to222 without
changing runtime script timing. This covers fade restoration, not fanfare/cry duck
state after silent history reconstruction or every audio behavior.

Original stereo BGM browser regression also passed (music-browser.log): analyser output, loop/volume, default map restoration, mute/seek/rebuild, pause/continue and storage preservation.
