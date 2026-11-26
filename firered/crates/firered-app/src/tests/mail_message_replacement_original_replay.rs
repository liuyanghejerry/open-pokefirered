//! Actual unchanged C expected bytes. This declared owner/window-service adapter
//! selects printer calls and map scheduling; it does not execute Game or a GPU.
use super::*;

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> &'a [u8] {
        let b = &self.data[self.at..self.at + n];
        self.at += n;
        b
    }
    fn u8(&mut self) -> u8 {
        self.bytes(1)[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.bytes(2).try_into().unwrap())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.bytes(4).try_into().unwrap())
    }
}
fn packed(w: Option<&TextWindow>, width: usize) -> Vec<u8> {
    let mut raw = vec![0; width * 16];
    if let Some(w) = w {
        for y in 0..32 {
            for x in 0..width {
                let at = ((y / 8) * (width / 8) + x / 8) * 32 + y % 8 * 4 + x % 8 / 2;
                raw[at] |= w.at(x, y) << ((x & 1) * 4);
            }
        }
    }
    raw
}
fn hash(raw: &[u8]) -> u32 {
    raw.iter().fold(2166136261u32, |h, b| {
        (h ^ u32::from(*b)).wrapping_mul(16777619)
    })
}
struct Pixels {
    previous: Option<TextWindow>,
    raw: Vec<u8>,
    hash: u32,
}
impl Pixels {
    fn new(width: usize) -> Self {
        let raw = packed(None, width);
        let hash = hash(&raw);
        Self {
            previous: None,
            raw,
            hash,
        }
    }
    fn update(&mut self, w: Option<&TextWindow>, width: usize) -> u32 {
        if self.previous.as_ref() != w {
            self.previous = w.cloned();
            self.raw = packed(w, width);
            self.hash = hash(&self.raw);
        }
        self.hash
    }
}
fn state(p: &MailMessage) -> u8 {
    match p.state {
        State::Glyph => 0,
        State::Wait => 1,
        State::WaitSe => 5,
        State::Pause => 6,
        State::Clear => 2,
        State::ScrollStart => 3,
        State::Scroll => 4,
    }
}
fn replacement(old: &MailMessage, raw: &[u8], mode: u8, option: u8) -> MailMessage {
    let mut p = if mode == 0 {
        MailMessage::new(raw.to_vec(), 2, option)
    } else {
        MailMessage::party(raw.to_vec(), option)
    }
    .unwrap();
    p.reuse_window(old).unwrap();
    p
}

#[test]
fn original_c_864_sequential_messages_230959_frames_keep_cpu_queue_visible_separate() {
    let mut r = Reader {
        data: include_bytes!("../../../../../assets/recreation-mailbox/oracle/live-window-dma-original-001/replacement/replay.bin"),
        at: 0,
    };
    assert_eq!(r.bytes(4), b"MRL1");
    assert_eq!(r.u32(), 864);
    let mut total_frames = 0;
    let mut finals = Vec::new();
    let mut complete_cases = 0;
    for case in 0..864 {
        let mode = r.u8();
        let style = r.u8();
        let _pair = r.u8();
        let option = r.u8();
        let _pattern = r.u8();
        let width = r.u16() as usize;
        let n = r.u16() as usize;
        let first = r.bytes(n).to_vec();
        let n = r.u16() as usize;
        let second = r.bytes(n).to_vec();
        let frame_count = r.u16();
        let complete = r.u8();
        let first_start = r.u16();
        let second_start = r.u16();
        let first_eos = r.u16();
        let second_eos = r.u16();
        let expected_parent_inputs = r.u16();
        // Valid same-window C seed: CPU=4, visible=6, and an outstanding
        // request whose source points at CPU. The old independent queued=5
        // snapshot was not an original same-window DMA source state.
        let mut p = if mode == 0 {
            MailMessage::new(vec![255], 2, option)
        } else {
            MailMessage::party(vec![255], option)
        }
        .unwrap();
        p.buffer.fill(4);
        p.pending_copy = true;
        p.visible = Some(TextWindow::new(width, 32, 6));
        p.copies = 0;
        let mut helper = false;
        let mut stage = 0u8;
        let mut gap = false;
        let mut done = false;
        let mut previous_copies = 0u64;
        let mut frame_copies = 0u64;
        let mut observed_second_start = 9999;
        let mut observed_first_eos = 9999;
        let mut observed_second_eos = 9999;
        let mut parent_inputs = 0u16;
        // Source-service map-content adapter. Full map payloads remain in the
        // fixture but this module owns glyph pixels, not BG tilemap rendering.
        let tile = if mode == 0 { 408 } else { 479 };
        let mut map_cpu = tile;
        let mut map_pending = false;
        let mut map_visible = tile;
        let mut map_copies = 0u16;
        let mut schedule = false;
        let mut pixels = [Pixels::new(width), Pixels::new(width), Pixels::new(width)];
        for frame in 0..frame_count {
            let new = r.u16();
            let held = r.u16();
            let expected = r.bytes(10);
            let expected_pending = r.u8();
            let expected_map_pending = r.u8();
            let copies = r.u16();
            let expected_map_copies = r.u16();
            let hashes = [r.u32(), r.u32(), r.u32()];
            let maps = [r.u16(), r.u16(), r.u16()];
            let input = InputState::from_explicit_channels(held, held & !new, new);
            p.vblank();
            if map_pending {
                map_visible = map_cpu;
                map_pending = false;
            }
            let mut start_second = false;
            let mut run = false;
            let mut started_now = false;
            if frame == 0 {
                assert_eq!(first_start, 0);
                p = replacement(&p, &first, mode, option);
                map_cpu = tile;
                if mode == 0 {
                    frame_copies += 1;
                    map_copies += 2;
                    map_pending = true;
                } else {
                    helper = true;
                    schedule = true;
                    run = true;
                }
                started_now = true;
            } else if mode == 0 {
                if stage == 0 && gap {
                    gap = false;
                    start_second = true;
                } else {
                    run = !done;
                }
            } else if stage == 2 {
                parent_inputs += 1;
            } else if !helper {
                if stage == 0 {
                    if observed_first_eos == 9999 {
                        observed_first_eos = frame - 1;
                    }
                    if style == 0 {
                        start_second = true;
                    } else {
                        gap = true;
                    }
                } else if stage == 1 {
                    if observed_second_eos == 9999 {
                        observed_second_eos = frame - 1;
                    }
                    stage = 2;
                    done = true;
                    p.finish_party_helper(false).unwrap();
                    map_cpu = 0;
                    schedule = true;
                }
            } else {
                run = true;
            }
            if start_second {
                previous_copies += p.copies;
                p = replacement(&p, &second, mode, option);
                stage = 1;
                observed_second_start = frame;
                map_cpu = tile;
                if mode == 0 {
                    frame_copies += 1;
                    map_copies += 2;
                    map_pending = true;
                    run = false;
                } else {
                    helper = true;
                    run = true;
                }
            }
            let old_helper = helper && !started_now && !start_second;
            if run {
                if p.run(&input, frame < 12)
                    .unwrap_or_else(|e| panic!("case {case} frame {frame}: {e:?}"))
                {
                    if mode == 0 {
                        if stage == 0 {
                            observed_first_eos = frame;
                            if style == 0 {
                                previous_copies += p.copies;
                                p = replacement(&p, &second, mode, option);
                                stage = 1;
                                observed_second_start = frame;
                                map_cpu = tile;
                                frame_copies += 1;
                                map_copies += 2;
                                map_pending = true;
                            } else {
                                gap = true;
                            }
                        } else {
                            observed_second_eos = frame;
                            stage = 3;
                            done = true;
                        }
                    } else {
                        p.finish_party_helper(stage == 0 && mode == 2).unwrap();
                        helper = false;
                        if !(stage == 0 && mode == 2) {
                            map_cpu = 0;
                        }
                        if old_helper {
                            if stage == 0 {
                                observed_first_eos = frame;
                            } else {
                                observed_second_eos = frame;
                            }
                        }
                    }
                }
            }
            // Diagnostic style starts the replacement AFTER RunTasks, so its
            // helper exists now but cannot render until the following callback.
            if mode != 0 && style == 1 && gap && stage == 0 {
                gap = false;
                previous_copies += p.copies;
                p = replacement(&p, &second, mode, option);
                stage = 1;
                observed_second_start = frame;
                map_cpu = tile;
                helper = true;
            }
            if schedule {
                map_pending = true;
                map_copies += 1;
                schedule = false;
            }
            let actual = [
                stage,
                u8::from(p.active),
                u8::from(helper),
                state(&p),
                p.delay,
                p.speed,
                u8::from(p.sped_up),
                p.at as u8,
                p.pen.0,
                p.pen.1,
            ];
            assert_eq!(
                actual.as_slice(),
                expected,
                "case {case} frame {frame} state"
            );
            // Original DrawDialogueFrame(TRUE) itself calls CopyFull. The
            // existing printer counter represents its explicit content copy;
            // this separately declared frame-service count supplies the other.
            assert_eq!(
                previous_copies + p.copies + frame_copies,
                u64::from(copies),
                "case {case} frame {frame} copies"
            );
            assert_eq!(
                map_copies, expected_map_copies,
                "case {case} frame {frame} map copies"
            );
            assert_eq!(
                u8::from(p.pending_copy),
                expected_pending,
                "case {case} frame {frame} outstanding window DMA"
            );
            assert_eq!(
                u8::from(map_pending),
                expected_map_pending,
                "case {case} frame {frame} outstanding map DMA"
            );
            assert_eq!(
                [map_cpu, if map_pending { map_cpu } else { 0 }, map_visible],
                maps,
                "case {case} frame {frame} map service boundary"
            );
            for (i, w) in [
                Some(&p.buffer),
                p.pending_copy.then_some(&p.buffer),
                p.visible.as_ref(),
            ]
            .into_iter()
            .enumerate()
            {
                assert_eq!(
                    pixels[i].update(w, width),
                    hashes[i],
                    "case {case} frame {frame} pixel kind {i}"
                );
            }
            total_frames += 1;
        }
        assert_eq!(u8::from(done), complete, "case {case} complete");
        complete_cases += usize::from(complete);
        assert_eq!(
            observed_second_start, second_start,
            "case {case} second start"
        );
        assert_eq!(observed_first_eos, first_eos, "case {case} first EOS");
        assert_eq!(observed_second_eos, second_eos, "case {case} second EOS");
        assert_eq!(
            parent_inputs, expected_parent_inputs,
            "case {case} parent input after handoff"
        );
        let ids = [r.u32(), r.u32(), r.u32(), r.u32(), r.u32(), r.u32()];
        finals.push((case, ids, pixels.map(|p| p.raw)));
    }
    assert_eq!(total_frames, 230959);
    assert_eq!(complete_cases, 426);
    let count = r.u32();
    let mut blobs = Vec::new();
    for _ in 0..count {
        let n = r.u16() as usize;
        blobs.push(r.bytes(n));
    }
    assert_eq!(r.at, r.data.len());
    for (case, ids, pixels) in finals {
        for i in 0..3 {
            assert_eq!(
                pixels[i].as_slice(),
                blobs[ids[i] as usize],
                "case {case} full final pixel kind {i}"
            );
        }
    }
}

#[test]
fn same_window_reuse_requires_matching_geometry_and_unstarted_printer() {
    let old = MailMessage::party(vec![255], 2).unwrap();
    let mut field = MailMessage::new(vec![255], 2, 2).unwrap();
    assert_eq!(field.reuse_window(&old), Err(Error::WindowGeometry));
    let mut next = MailMessage::party(vec![0xc0, 255], 2).unwrap();
    next.run(&InputState::new(), false).unwrap();
    assert_eq!(next.reuse_window(&old), Err(Error::PrinterAlreadyStarted));
}
