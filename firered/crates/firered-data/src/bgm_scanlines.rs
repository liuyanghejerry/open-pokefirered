//! Compact m4a BGM sequence and DirectSound/CGB3 voice load model for VBlank scanline budgeting.
//! Derived from FireRed USA BPRE v1.0 song headers, MIDI sequences and voicegroups.

const BLOB: &[u8] = include_bytes!("../../../assets/sfx/bgm_notes.bin");
const SONG_HEADER_LEN: usize = 20;
const NOTE_LEN: usize = 8;

#[derive(Clone, Copy)]
struct SongHeader {
    tempo_i: u16,
    loop_start: u16,
    loop_end: u16,
    tracks: u8,
    note_offset: usize,
    note_count: usize,
}

#[derive(Clone, Copy)]
struct NoteEvent {
    tick: u16,
    length: u16,
    track_kind: u8,
    vel: u8,
    release: u8,
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn lookup_song(song_id: u16) -> Option<(SongHeader, usize)> {
    let count = usize::from(u16_at(BLOB, 0));
    let notes_base = 2 + count * SONG_HEADER_LEN;
    for i in 0..count {
        let base = 2 + i * SONG_HEADER_LEN;
        let id = u16_at(BLOB, base);
        if id == song_id {
            return Some((
                SongHeader {
                    tempo_i: u16_at(BLOB, base + 2),
                    loop_start: u16_at(BLOB, base + 4),
                    loop_end: u16_at(BLOB, base + 6),
                    tracks: BLOB[base + 8],
                    note_offset: u32_at(BLOB, base + 12) as usize,
                    note_count: u32_at(BLOB, base + 16) as usize,
                },
                notes_base,
            ));
        }
    }
    None
}

fn note_at(notes_base: usize, index: usize) -> NoteEvent {
    let base = notes_base + index * NOTE_LEN;
    NoteEvent {
        tick: u16_at(BLOB, base),
        length: u16_at(BLOB, base + 2),
        track_kind: BLOB[base + 4],
        vel: BLOB[base + 5],
        release: BLOB[base + 6],
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ActiveChannel {
    gate: u16,
    env: u16,
    release: u8,
    track: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BgmRasterClock {
    song_id: u16,
    latch: u8,
    first_tick: bool,
    tempo_c: u16,
    tick: u32,
    channels: Vec<ActiveChannel>,
    last_scanlines: u16,
}

impl Default for BgmRasterClock {
    fn default() -> Self {
        Self {
            song_id: 0,
            latch: 0,
            first_tick: false,
            tempo_c: 0,
            tick: 0,
            channels: Vec::new(),
            last_scanlines: 20,
        }
    }
}

impl BgmRasterClock {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn start_song(&mut self, song_id: u16) {
        self.song_id = song_id;
        self.latch = 1;
        self.first_tick = true;
        self.tempo_c = 0;
        self.tick = 0;
        self.channels.clear();
        self.last_scanlines = 28;
    }

    pub fn last_scanlines(&self) -> u16 {
        self.last_scanlines
    }

    pub fn step_vblank(&mut self, paused: bool) -> u16 {
        if self.song_id == 0 || paused {
            self.last_scanlines = 20;
            return self.last_scanlines;
        }
        let Some((profile, notes_base)) = lookup_song(self.song_id) else {
            self.last_scanlines = 34;
            return self.last_scanlines;
        };
        if self.latch > 0 {
            self.latch -= 1;
            self.last_scanlines = 28;
            return self.last_scanlines;
        }
        self.channels.retain_mut(|ch| {
            if ch.gate == 0 {
                ch.env = (ch.env * u16::from(ch.release)) >> 8;
                ch.env > 0
            } else {
                true
            }
        });
        let mut ticks_run = [0u16; 4];
        let mut n_ticks = 0usize;
        if self.first_tick {
            self.first_tick = false;
            ticks_run[n_ticks] = 0;
            n_ticks += 1;
            self.tick = 1;
        }
        self.tempo_c = self.tempo_c.saturating_add(profile.tempo_i);
        let loop_span = u32::from(profile.loop_end.saturating_sub(profile.loop_start)).max(1);
        while self.tempo_c >= 150 {
            self.tempo_c -= 150;
            let eff = if self.tick < u32::from(profile.loop_end) {
                self.tick as u16
            } else {
                profile.loop_start
                    + ((self.tick - u32::from(profile.loop_start)) % loop_span) as u16
            };
            if n_ticks < ticks_run.len() {
                ticks_run[n_ticks] = eff;
                n_ticks += 1;
            }
            self.tick = self.tick.wrapping_add(1);
        }
        let mut note_ons = 0u16;
        let mut ds_ons = 0u16;
        let mut wave_ons = 0u16;
        for &eff in &ticks_run[..n_ticks] {
            for ch in &mut self.channels {
                if ch.gate > 0 {
                    ch.gate -= 1;
                }
            }
            let mut lo = 0usize;
            let mut hi = profile.note_count;
            while lo < hi {
                let mid = (lo + hi) / 2;
                if note_at(notes_base, profile.note_offset + mid).tick < eff {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            for idx in lo..profile.note_count {
                let ev = note_at(notes_base, profile.note_offset + idx);
                if ev.tick != eff {
                    break;
                }
                note_ons += 1;
                let kind = ev.track_kind >> 4;
                let tr = ev.track_kind & 0x0F;
                if kind == 1 {
                    ds_ons += 1;
                    for ch in &mut self.channels {
                        if ch.track == tr && ch.gate > 0 {
                            ch.gate = 0;
                        }
                    }
                    if self.channels.len() >= 12 {
                        self.channels.remove(0);
                    }
                    self.channels.push(ActiveChannel {
                        gate: ev.length,
                        env: (u16::from(ev.vel) * 2).max(1),
                        release: ev.release,
                        track: tr,
                    });
                } else if kind == 2 {
                    wave_ons += 1;
                }
            }
        }
        let ch = self.channels.len() as u16;
        let scanlines =
            28 + u16::from(profile.tracks) / 2 + ch / 2 + ds_ons * 2 + note_ons + wave_ons * 6;
        self.last_scanlines = scanlines;
        scanlines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route1_and_pewter_chords_hit_measured_scanline_peaks() {
        let mut route1 = BgmRasterClock::default();
        route1.start_song(291);
        assert_eq!(route1.step_vblank(false), 28);
        let mut lines = Vec::new();
        for _ in 0..145 {
            lines.push(route1.step_vblank(false));
        }
        assert!(lines[15] >= 47, "Route 1 tick-12 wave chord: {}", lines[15]);
        assert!(lines[139] >= 50, "Route 1 tick-108 wave chord: {}", lines[139]);
        assert!(lines[140] <= 42, "Route 1 non-chord follow-up: {}", lines[140]);
    }
}
