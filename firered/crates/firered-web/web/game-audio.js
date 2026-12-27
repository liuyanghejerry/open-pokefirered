// Merge concurrent requests (including aliased song IDs). Rust owns the
// validated bytes after loading, so do not retain another copy in JS.
const musicLoads = new Map();
export function loadMusicTail(name) {
  if (!musicLoads.has(name)) {
    const url = new URL('./snippets/bgm/' + name, import.meta.url);
    const fetchTail = async () => {
      const response = await fetch(url);
      if (!response.ok) throw Error(`Music download failed (${response.status}): ${url}`);
      return new Response(response.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
    };
    const retry = async () => {
      if (!navigator.onLine) {
        await new Promise(resolve => window.addEventListener('online', resolve, {once: true}));
      }
      return fetchTail();
    };
    musicLoads.set(name, fetchTail().catch(retry).finally(() => musicLoads.delete(name)));
  }
  return musicLoads.get(name);
}

// The timer tops up the queue. The audio clock determines the exact start
// and end of each PCM block, independently of the rendering frame rate.
export function installGameAudio(fill, rate, frames) {
  const button = document.getElementById('game-audio-toggle');
  const preference = 'firered.audio.muted';
  const events = new AbortController();
  const { signal } = events;
  let context, gain, timer;
  let nextFrame = 0, ready = false, pageHidden = false;
  let hostHidden = false, muted = false;
  try { hostHidden = window.frameElement?.closest('dialog')?.open === false; } catch {}
  try { muted = localStorage.getItem(preference) === 'true'; } catch {}

  const hidden = () => document.hidden || pageHidden || hostHidden;
  function label() {
    button.textContent = muted ? 'Sound Off' : context?.state === 'running' ? 'Sound On' : 'Enable Sound';
    button.setAttribute('aria-pressed', String(!muted));
  }

  function pump() {
    if (signal.aborted || hidden() || context.state !== 'running') return;
    // Keep four 20 ms blocks ahead to cover short main-thread stalls. After
    // a longer interruption restart near "now" instead of replaying a backlog.
    const horizon = Math.ceil(context.currentTime * rate) + 4 * frames;
    while (nextFrame < horizon) {
      const buffer = context.createBuffer(2, frames, rate);
      fill(buffer);
      const source = context.createBufferSource();
      source.buffer = buffer;
      source.connect(gain);
      source.addEventListener('ended', () => source.disconnect(), { once: true });
      // Filling a block can itself stall. Check the clock just before start.
      const now = Math.ceil(context.currentTime * rate);
      if (nextFrame <= now) nextFrame = now + frames;
      source.start(nextFrame / rate);
      nextFrame += frames;
      // Resampling (e.g. 48 kHz to 44.1 kHz) can extend a source by one
      // sample. Give adjacent blocks the same explicit boundary.
      if (context.sampleRate !== rate) source.stop(nextFrame / rate);
    }
  }

  function stopTimer() {
    clearInterval(timer);
    timer = undefined;
  }

  function failed(error) {
    stopTimer();
    button.title = 'Could not start audio. Click to retry. ' + error.message;
  }

  async function resume() {
    if (signal.aborted || hidden() || (timer !== undefined && context.state === 'running')) return;
    try {
      if (!context) {
        const Audio = window.AudioContext || window.webkitAudioContext;
        if (!Audio) throw Error('This browser does not support Web Audio.');
        try { context = new Audio({ sampleRate: rate, latencyHint: 'interactive' }); }
        catch { context = new Audio(); }
        gain = context.createGain();
        gain.gain.value = muted ? 0 : 1;
        gain.connect(context.destination);
        context.addEventListener('statechange', label, { signal });
      }
      await context.resume();
      if (signal.aborted) return;
      ready = true;
      if (hidden()) return suspend();
      button.title = 'Turn game sound on or off';
      label();
      if (timer === undefined) {
        pump();
        timer = setInterval(() => {
          try { pump(); } catch (error) { failed(error); }
        }, 12);
      }
    } catch (error) { failed(error); }
  }

  // Suspending freezes currentTime and the already scheduled samples together.
  function suspend() {
    stopTimer();
    if (context) context.suspend().catch(() => {});
  }

  function visibility() {
    if (hidden()) suspend();
    else if (ready) void resume();
  }

  function gesture(event) {
    if (!event.isTrusted || event.target === button) return;
    // Touch and pen activation is delivered on release.
    if (event.type === 'pointerdown' && event.pointerType !== 'mouse') return;
    if (event.type === 'pointerup' && event.pointerType === 'mouse') return;
    void resume();
  }

  button.addEventListener('click', () => {
    muted = context?.state === 'running' && !muted;
    try { localStorage.setItem(preference, String(muted)); } catch {}
    if (gain) gain.gain.value = muted ? 0 : 1;
    label();
    void resume();
  }, { signal });
  window.addEventListener('pointerdown', gesture, { capture: true, signal });
  window.addEventListener('pointerup', gesture, { capture: true, signal });
  window.addEventListener('keydown', gesture, { capture: true, signal });
  document.addEventListener('visibilitychange', visibility, { signal });
  window.addEventListener('pagehide', () => { pageHidden = true; suspend(); }, { signal });
  window.addEventListener('pageshow', () => { pageHidden = false; visibility(); }, { signal });
  window.addEventListener('message', event => {
    if (event.source !== window.parent || event.origin !== location.origin ||
        event.data?.type !== 'firered-audio-visibility' || typeof event.data.hidden !== 'boolean') return;
    hostHidden = event.data.hidden;
    visibility();
  }, { signal });
  label();
  button.hidden = false;
  return {
    advanceSilently: () => !ready && !hidden(),
    dispose() {
      events.abort();
      stopTimer();
      if (context) context.close().catch(() => {});
    }
  };
}
