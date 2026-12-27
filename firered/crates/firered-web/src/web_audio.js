// Bundled by wasm-bindgen, including on the standalone Pages build.
let context, master, musicGain, button, music, pendingMusic, paused = false;
let muted = false, installed = false, audible = true;
let previewFrame = null;
export function set_preview_frame(frame) { if(frame===0 || (previewFrame!==null && frame<previewFrame)) ducking.clear(); previewFrame = frame; duck(); }
const buffers = new Map(), voices = new Set(), ducking = new Set();
let stereo = false;
export function set_se_pan(value) {
  for (const voice of voices) {
    if (voice.options.group === 'se' && (voice.options.player === 1 || voice.options.player === 2)) {
      voice.pan.pan.value = Math.max(-1, Math.min(1, value / 64));
    }
  }
}
export function set_stereo(value) {
  stereo = value;
  if (master) {
    master.channelCountMode = 'explicit';
    master.channelCount = stereo ? 2 : 1;
  }
}
const preference = 'firered.audio.muted';
function label() {
  if (!button) return;
  button.textContent = muted ? '声音：关闭' : context?.state === 'running' ? '声音：开启' : '启用声音';
  button.setAttribute('aria-pressed', String(!muted));
}
function init() {
  if (context) return true;
  const Audio = globalThis.AudioContext || globalThis.webkitAudioContext;
  if (!Audio) return false;
  context = new Audio();
  master = context.createGain(); master.gain.value = muted ? 0 : 0.55; master.connect(context.destination); set_stereo(stereo);
  musicGain = context.createGain(); musicGain.connect(master);
  context.addEventListener('statechange', label);
  return true;
}
export function install() {
  if (installed) return;
  installed = true;
  try { muted = localStorage.getItem(preference) === 'true'; } catch {}
  button = document.createElement('button'); button.id = 'game-audio-toggle';
  button.type = 'button'; button.title = '开启或关闭游戏声音';
  Object.assign(button.style, {position:'fixed',right:'12px',bottom:'12px',zIndex:'30',padding:'6px 10px',background:'#1b2731',color:'#e7eff3',border:'1px solid #647582',borderRadius:'6px',font:'13px sans-serif'});
  button.addEventListener('click', () => {
    if (!context || context.state !== 'running') muted = false; else muted = !muted;
    try { localStorage.setItem(preference, String(muted)); } catch {}
    if (master) master.gain.value = muted ? 0 : 0.55;
    unlock(); label();
  });
  document.body.append(button); label();
  document.addEventListener('pointerdown', event => { if (event.target !== button) unlock(); });
  document.addEventListener('visibilitychange', () => {
    if (!context) return;
    if (document.hidden) context.suspend().catch(() => {});
    else unlock();
  });
}
export function unlock() {
  try {
    if (!init() || document.hidden) return;
    context.resume().then(() => {
      if (audible && pendingMusic && !music && !paused) startMusic(pendingMusic);
      label();
    }).catch(label);
  } catch { label(); }
}
export function has_buffer(key) { return buffers.has(key); }
export function register(key, samples, channels, rate) {
  // Copy synchronously: wasm-bindgen frees this slice after the call.
  buffers.set(key, {samples: new Int16Array(samples), channels, rate});
}
function owned_buffer(key) { return /^(preview-cry|preview-sfx|preview-music):/.test(key); }
export function retain_buffer(key) {
  const entry=buffers.get(key);if(entry&&owned_buffer(key))entry.owners=(entry.owners||0)+1;
}
export function release_buffer(key) {
  const entry=buffers.get(key);if(!entry||!owned_buffer(key))return;
  entry.owners=Math.max(0,(entry.owners||0)-1);if(entry.owners)return;
  for(const voice of [...voices])if(voice.key===key)dispose(voice);
  if(pendingMusic?.key===key){pendingMusic=null;paused=false;}
  buffers.delete(key);
  for(const entry of ducking)if(entry.key===key)ducking.delete(entry);
  duck();
}
function buffer(key, reverse = false) {
  const entry = buffers.get(key); if (!entry) return null;
  const field = reverse ? 'reversed' : 'decoded';
  if (!entry[field]) {
    const frames = entry.samples.length / entry.channels;
    const out = context.createBuffer(entry.channels, frames, entry.rate);
    for (let c=0;c<entry.channels;c++) {
      const lane = out.getChannelData(c);
      for (let i=0;i<frames;i++) lane[i] = entry.samples[(reverse ? frames-1-i : i)*entry.channels+c]/32768;
    }
    entry[field] = out;
  }
  return entry[field];
}
function dispose(voice, preserveDucking = false) {
  if (!voices.delete(voice)) return;
  voice.source.onended = null;
  try { voice.source.stop(); } catch {}
  voice.source.disconnect(); voice.gain.disconnect(); voice.pan.disconnect();
  if (music === voice) music = null;
  if(!preserveDucking && ![...voices].some(v=>v.options===voice.options))for(const entry of ducking)if(entry.options===voice.options)ducking.delete(entry);
  duck();
}
const BGM_DUCK = 85 / 256;
function duck() {
  if (!musicGain) return;
  for(const entry of ducking)if(previewFrame===null || previewFrame>=entry.end)ducking.delete(entry);
  const now = context?.currentTime ?? 0;
  const active=[...voices,...ducking];
  const fanfare = active.some(v => v.options.group === 'fanfare');
  const cry = active.some(v => v.options.group === 'cry' && v.options.duck !== false && (v.duckUntil === undefined || now < v.duckUntil));
  musicGain.gain.value = fanfare ? 0 : cry ? BGM_DUCK : 1;
}
function start(key, options, offset = 0, pitch = options.pitch || 1) {
  const data = buffer(key, options.reverse); if (!data) return null;
  const source = context.createBufferSource(), gain = context.createGain(), pan = context.createStereoPanner();
  source.buffer = data; source.loop = !!options.loop; source.loopStart = options.loopStart || 0;
  source.playbackRate.value = pitch;
  const baseGain = (options.volume ?? 127)/127;
  gain.gain.value = baseGain;
  pan.pan.value = Math.max(-1, Math.min(1,(options.pan || 0)/64));
  source.connect(gain); gain.connect(pan); pan.connect(options.group === 'music' ? musicGain : master);
  const duckUntil = options.group === 'cry' && typeof options.duckFrames === 'number'
    ? context.currentTime + options.duckFrames / 60
    : undefined;
  const voice = {key, options, source, gain, pan, offset, started:context.currentTime, duckUntil};
  voices.add(voice); source.onended = () => dispose(voice);
  source.start(0, offset);
  if (typeof options.releaseByte === 'number') {
    const end = context.currentTime + (options.hold || 0);
    if (options.releaseByte === 0) {
      gain.gain.setValueAtTime(0, end);
      source.stop(end);
    } else {
      let vol = 255, step = 0;
      gain.gain.setValueAtTime(baseGain, end);
      while (vol > 0) {
        vol = (vol * options.releaseByte) >> 8;
        step += 1;
        gain.gain.setValueAtTime(baseGain * (vol / 255), end + step / 60);
      }
      source.stop(end + step / 60);
    }
  } else if (options.release > 0) {
    const end = context.currentTime + options.hold;
    gain.gain.setValueAtTime(gain.gain.value, end);
    gain.gain.linearRampToValueAtTime(0, end + options.release);
    source.stop(end + options.release);
  }
  if (duckUntil !== undefined && options.duck !== false && typeof setTimeout === 'function') {
    const timer = setTimeout(() => duck(), Math.max(0, Math.ceil(options.duckFrames * 1000 / 60)));
    if (timer && typeof timer.unref === 'function') timer.unref();
  }
  duck(); return voice;
}
function musicOffset(entry) {
  let offset = entry.offset || 0;
  if(previewFrame !== null && entry.frame !== undefined && !paused) offset += Math.max(0,previewFrame-entry.frame)/60;
  const data=buffers.get(entry.key), length=data ? data.samples.length/data.channels/data.rate : 0;
  const loopStart=entry.options.loopStart || 0;
  if(length>loopStart && offset>=length) offset=loopStart+(offset-loopStart)%(length-loopStart);
  return offset;
}
function musicTime() { return previewFrame === null ? context?.currentTime || 0 : previewFrame/60; }
function fadeState(entry) {
  const f=entry?.fade;if(!f)return null;
  const elapsed=paused ? 0 : Math.max(0,musicTime()-f.start);
  const remaining=Math.max(0,f.duration-elapsed);
  return {value:f.duration>0 ? f.from+(f.to-f.from)*Math.min(1,elapsed/f.duration) : f.to,remaining};
}
function applyMusicFade(entry) {
  const state=fadeState(entry);if(!music||!state)return;
  const param=music.gain.gain,now=context.currentTime;
  param.cancelScheduledValues(now);param.setValueAtTime(state.value,now);
  if(state.remaining>0&&!paused)param.linearRampToValueAtTime(entry.fade.to,now+state.remaining);
}
function startMusic(entry) { music = start(entry.key, entry.options, musicOffset(entry)); applyMusicFade(entry); }
function rememberDucking(key, options) {
  if(previewFrame===null || !['cry','fanfare'].includes(options.group))return;
  if(options.group==='cry' && options.duck===false)return;
  // Only retain ducking state, never the historical sound itself.
  for(const entry of ducking)if(entry.end<=previewFrame)ducking.delete(entry);
  if(options.group==='fanfare'){
    for(const entry of ducking)if(entry.options.group==='fanfare' && entry.options.player===options.player)ducking.delete(entry);
  }else{
    const cries=[...ducking].filter(e=>e.options.group==='cry');
    if(cries.length>=2)ducking.delete(cries[0]);
  }
  const data=buffers.get(key);if(!data)return;
  if(options.group==='cry' && typeof options.duckFrames==='number'){
    ducking.add({key,options,end:previewFrame+options.duckFrames});duck();
    return;
  }
  const pitch=options.pitch||1,chorus=options.chorus ? pitch*options.chorus : pitch;
  let duration=options.loop ? Infinity : data.samples.length/data.channels/data.rate/Math.min(pitch,chorus);
  if(options.release>0)duration=Math.min(duration,(options.hold||0)+options.release);
  ducking.add({key,options,end:previewFrame+duration*60});duck();
}
export function request(key, json) {
  const options = JSON.parse(json);
  if (options.group === 'music') {
    pendingMusic = {key, options, offset:0, ...(previewFrame===null?{}:{frame:previewFrame})}; paused = false;
    if (audible && context?.state === 'running') startMusic(pendingMusic);
    return;
  }
  rememberDucking(key,options);
  if (!audible) return;
  // Do not replay queued UI clicks or cries when the user unlocks audio later.
  if (context?.state !== 'running' || document.hidden) return;
  if (options.group === 'se' || options.group === 'fanfare') {
    for (const v of [...voices]) if (v.options.group === options.group && v.options.player === options.player) dispose(v);
  } else if (options.group === 'cry') {
    // A chorus is part of one cry; stop both voices when stealing its slot.
    const groups = [...new Set([...voices].filter(v=>v.options.group==='cry').map(v=>v.options))];
    if (groups.length >= 2) for (const v of [...voices]) if (v.options === groups[0]) dispose(v);
  }
  start(key, options);
  if (options.chorus) start(key, options, 0, options.pitch*options.chorus);
}
export function silence_music() {
  if (music) dispose(music);
  pendingMusic = null; paused = false;
}
export function stop(id) {
  for(const entry of ducking)if(entry.options.id===id && entry.options.group!=='cry')ducking.delete(entry);
  duck();
  for (const v of [...voices]) if (v.options.id === id && v.options.group !== 'cry') dispose(v);
  if (pendingMusic?.options.id === id) pendingMusic = null;
}
export function pause(value) {
  if(value && !paused && pendingMusic){
    const state=fadeState(pendingMusic);
    if(state)pendingMusic.fade={...pendingMusic.fade,from:state.value,duration:state.remaining,start:musicTime()};
    const offset=previewFrame!==null ? musicOffset(pendingMusic) : music ? music.offset+context.currentTime-music.started : pendingMusic.offset||0;
    pendingMusic={...pendingMusic,offset,...(previewFrame===null?{}:{frame:previewFrame})};
  }
  if(!value && paused && pendingMusic){
    if(previewFrame!==null)pendingMusic.frame=previewFrame;
    if(pendingMusic.fade)pendingMusic.fade.start=musicTime();
  }
  paused=value;
  if(value && music) dispose(music);
  else if(!value && audible && !music && pendingMusic && context?.state==='running') startMusic(pendingMusic);
}
export function fade(speed, up) {
  if (!pendingMusic) return;
  const state=fadeState(pendingMusic),volume=(pendingMusic.options.volume ?? 127)/127;
  pendingMusic.fade={from:state?.value ?? volume,to:up ? volume : 0,start:musicTime(),duration:Math.max(1,speed)*16/60};
  applyMusicFade(pendingMusic);
}

export function set_audible(value) {
  if(audible===value)return;
  if(!value && music && previewFrame===null) pendingMusic={...pendingMusic,key:music.key,options:music.options,offset:music.offset+context.currentTime-music.started};
  audible=value;
  if(!value){for(const voice of [...voices])dispose(voice,true);}
  else if(!paused && pendingMusic && !music && context?.state==='running') startMusic(pendingMusic);
}
