// Observe real WASM PCM before and after the output gain, with hardware muted.
const {chromium} = require(process.env.PLAYWRIGHT_MODULE || 'playwright');
const assert = require('node:assert/strict');

(async () => {
  const browser = await chromium.launch({
    args: ['--mute-audio'],
    executablePath: process.env.CHROMIUM_EXECUTABLE,
  });
  const page = await browser.newPage({viewport: {width: 1200, height: 850}});
  const errors = [];
  const musicRequests = new Set();
  page.on('request', req => {
    if (new URL(req.url()).pathname.includes('/snippets/bgm/')) musicRequests.add(req.url());
  });
  page.on('pageerror', e => errors.push(e.message));
  try {
    await page.addInitScript(() => {
      const probe = window.audioProbe = {
        contexts: [], blocks: 0, audible: 0, peak: 0, invalid: 0, repeats: [], end: 0, gaps: [], maxLead: 0,
        outputPeak() {
          const samples = new Float32Array(this.analyser.fftSize);
          this.analyser.getFloatTimeDomainData(samples);
          return samples.reduce((peak, sample) => Math.max(peak, Math.abs(sample)), 0);
        },
      };
      const Native = window.AudioContext;
      window.AudioContext = class extends Native {
        constructor(options) {
          // Also exercise a browser that cannot honor the requested 48 kHz.
          super(sessionStorage.force44100 ? {...options, sampleRate: 44100} : options);
          probe.contexts.push(this);
        }
        createGain() {
          const gain = super.createGain();
          const connect = gain.connect.bind(gain);
          // Tap the actual destination path. A disconnected gain must fail.
          gain.connect = (target, ...args) => {
            if (target !== this.destination) return connect(target, ...args);
            probe.gain = gain;
            probe.analyser = this.createAnalyser();
            connect(probe.analyser);
            return probe.analyser.connect(target, ...args);
          };
          return gain;
        }
        createBufferSource() {
          const source = super.createBufferSource();
          const start = source.start.bind(source);
          source.start = when => {
            const buffer = source.buffer;
            if (buffer.numberOfChannels !== 2 || buffer.sampleRate !== 48000 || !Number.isFinite(when)) probe.invalid++;
            const pcm = [];
            let peak = 0;
            for (let ch = 0; ch < buffer.numberOfChannels; ch++) {
              const samples = buffer.getChannelData(ch);
              for (const sample of samples) {
                if (!Number.isFinite(sample) || Math.abs(sample) > 1) probe.invalid++;
                peak = Math.max(peak, Math.abs(sample));
              }
              // start() can detach the channel data.
              pcm.push(samples.slice());
              if (probe.constant) samples.fill(0.25);
            }
            probe.peak = Math.max(probe.peak, peak);
            if (peak > 0.0005 && !probe.constant) {
              probe.audible++;
              if (probe.previous && pcm.every((samples, ch) =>
                samples.length === probe.previous[ch]?.length &&
                samples.every((sample, i) => sample === probe.previous[ch][i]))) {
                probe.repeats.push(probe.blocks);
              }
            }
            probe.previous = pcm;
            if (probe.blocks && Math.abs(when - probe.end) * buffer.sampleRate > 0.5) {
              probe.gaps.push({
                block: probe.blocks,
                gapMs: (when - probe.end) * 1000,
                sinceLastEnqueueMs: (this.currentTime - probe.enqueuedAt) * 1000,
              });
            }
            probe.enqueuedAt = this.currentTime;
            probe.end = when + buffer.duration;
            probe.maxLead = Math.max(probe.maxLead, probe.end - this.currentTime);
            probe.blocks++;
            start(when);
          };
          return source;
        }
      };
    });
    await page.goto(process.env.FIRERED_WEB_URL || 'http://127.0.0.1:8080/');
    const ready = () => page.locator('#loading.hidden').waitFor({state: 'attached', timeout: 60000});
    const toggle = page.getByRole('button', {name: 'Game sound', exact: true});
    const checkContinuity = gaps => assert.equal(gaps.length, 0,
      `consecutive scheduled blocks must meet at a sample boundary, first gap ${JSON.stringify(gaps[0])}`);
    await ready();
    assert.equal(await toggle.textContent(), 'Enable Sound');
    assert.equal(musicRequests.size, 0, 'title must start without fetching the music library');
    assert.equal(await page.evaluate(() => audioProbe.contexts.length), 0);
    await toggle.click();
    await page.locator('canvas').click();
    await page.keyboard.press('Enter');
    await page.waitForFunction(() => audioProbe.blocks >= 20 || audioProbe.invalid);
    assert.equal(await toggle.textContent(), 'Sound On');
    const validPCM = 'expected finite stereo PCM within [-1, 1] at 48 kHz';
    assert.equal(await page.evaluate(() => audioProbe.invalid), 0, validPCM);
    assert(await page.evaluate(() => !!audioProbe.analyser), 'audio must be connected to the destination');
    await page.waitForFunction(() => {
      if (audioProbe.audible >= 8 && audioProbe.outputPeak() > 0.0005) return true;
      if (audioProbe.blocks >= 150) throw Error('expected at least eight audible PCM blocks and non-silent output');
      return false;
    });

    // Block the game thread for over two old 1024-frame callbacks. All samples
    // through the stall should already be scheduled on the browser audio clock.
    const before = await page.evaluate(() => {
      const {blocks, end, contexts} = audioProbe;
      const lead = end - contexts[0].currentTime;
      const until = performance.now() + 45;
      while (performance.now() < until) {}
      return {blocks, lead};
    });
    await page.waitForFunction(n => audioProbe.blocks >= n + 5, before.blocks);
    const evidence = await page.evaluate(() => {
      const {contexts, blocks, audible, peak, invalid, gaps, repeats, maxLead} = audioProbe;
      return {contexts: contexts.length, rate: contexts[0].sampleRate, blocks, audible, peak, invalid, gaps, repeats, maxLead};
    });
    assert.equal(evidence.contexts, 1, 'one output for button, pointer and keyboard');
    assert.equal(evidence.rate, 48000);
    assert(evidence.peak > 0.0005);
    assert.equal(evidence.invalid, 0, validPCM);
    assert.deepEqual(evidence.repeats, [], 'consecutive non-silent blocks must not replay the same PCM');
    assert(before.lead > 0.045, 'short stall is covered by queued PCM');
    assert(evidence.maxLead < 0.11, 'bounded playback latency');
    checkContinuity(evidence.gaps);

    await page.evaluate(() => window.dispatchEvent(new Event('pagehide')));
    await page.waitForFunction(() => audioProbe.contexts[0].state === 'suspended');
    const pausedAt = await page.evaluate(() => audioProbe.blocks);
    await page.evaluate(() => window.dispatchEvent(new Event('pageshow')));
    await page.waitForFunction(n => audioProbe.blocks > n + 8 && audioProbe.outputPeak() > 0.0005, pausedAt);
    await toggle.click();
    await page.waitForFunction(() => audioProbe.outputPeak() === 0);
    assert.equal(await page.evaluate(() => audioProbe.gain.gain.value), 0);
    await page.evaluate(() => { sessionStorage.force44100 = '1'; });
    await page.reload();
    await ready();
    assert.equal(await toggle.getAttribute('aria-pressed'), 'false');
    assert.equal(await toggle.textContent(), 'Sound Off');
    await page.locator('canvas').focus();
    await page.keyboard.press('ArrowDown');
    await page.waitForFunction(() => audioProbe.contexts[0]?.state === 'running' &&
      audioProbe.blocks > 4 && audioProbe.peak > 0.0005);
    assert.equal(await page.evaluate(() => audioProbe.gain.gain.value), 0);
    assert.equal(await page.evaluate(() => audioProbe.outputPeak()), 0, 'keyboard unlock respects mute');
    await toggle.click();
    await page.waitForFunction(() => audioProbe.outputPeak() > 0.0005);

    // A flat signal makes even one overlapping or missing resampled frame
    // apparent. Wait for the previous queue and analyser history to drain.
    const sampleAt = await page.evaluate(() => {
      audioProbe.constant = true;
      audioProbe.analyser.fftSize = 8192;
      return audioProbe.end + (audioProbe.analyser.fftSize + 256) / audioProbe.contexts[0].sampleRate;
    });
    await page.waitForFunction(t => audioProbe.contexts[0].currentTime >= t, sampleAt);
    const {range, gaps, invalid} = await page.evaluate(() => {
      const {contexts, analyser, gaps, invalid} = audioProbe;
      const data = new Float32Array(analyser.fftSize);
      analyser.getFloatTimeDomainData(data);
      return {range: [contexts[0].sampleRate, Math.min(...data), Math.max(...data)], gaps, invalid};
    });
    assert.equal(invalid, 0, validPCM);
    checkContinuity(gaps);
    assert.equal(range[0], 44100);
    assert(range.slice(1).every(sample => Math.abs(sample - 0.25) < 1e-5),
      `resampled blocks must meet without a spike or gap, got [${range.slice(1)}]`);
    // On the local package, check every continuation through the real
    // browser decoder and Rust file checksum, including rarely heard tracks.
    if (process.env.FIRERED_CHECK_MUSIC === '1') {
      await page.evaluate(async () => {
        const game = await import('./firered_web.js');
        await game.prepare_studio_music();
      });
    }
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({passed: true, evidence, range, musicFiles: musicRequests.size}));
  } finally {
    await browser.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
