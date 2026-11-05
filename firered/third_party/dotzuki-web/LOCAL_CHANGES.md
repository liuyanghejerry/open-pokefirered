Based on dotzuki `c68c501ed8100b660ca40ce0ececa648897a36dc`, crate version 0.10.0.
The upstream MIT and Apache licenses are included. Cargo dependencies keep the
same revision; package metadata is made explicit for this local patch.

The browser game shell waits between requestAnimationFrame callbacks instead
of continuously polling the task scheduler. Fixed hardware ticks run before
each paint, catch up brief delays, and discard a suspended tab's backlog.
Displays above 60 Hz do not accelerate the game or redraw unchanged frames.
The FPS overlay counts successful renders rather than simulation updates.
Native pacing and buffered keyboard handling retain their existing paths.

Frame-clock tests cover 30/60/90/120/144/240 Hz displays, brief missed paints,
and resuming after a suspended tab. Run them from the FireRed workspace with
`cargo test -p firered-web -p dotzuki-web --lib frame_clock`.

Escape exits only the native fallback window. In a browser it remains unmapped
and must not terminate the event loop or strand an unresponsive canvas.
