//! Original C fixture; the wrapper below is a declared parent scheduler adapter,
//! not a claim that these tests execute Game's field/party owners.
use super::*;

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> &'a [u8] {
        let bytes = &self.data[self.at..self.at + n];
        self.at += n;
        bytes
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
fn packed(window: Option<&TextWindow>, width: usize) -> Vec<u8> {
    let mut raw = vec![0; width * 32 / 2];
    if let Some(window) = window {
        assert_eq!((window.width(), window.height()), (width, 32));
        for y in 0..32 {
            for x in 0..width {
                let offset = ((y / 8) * (width / 8) + x / 8) * 32 + y % 8 * 4 + x % 8 / 2;
                raw[offset] |= window.at(x, y) << ((x & 1) * 4);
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
    fn update(&mut self, window: Option<&TextWindow>, width: usize) -> u32 {
        if self.previous.as_ref() != window {
            self.previous = window.cloned();
            self.raw = packed(window, width);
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

/// The C owner boundary is preserved here only to select the corresponding
/// printer calls: field starts printing on the following callback; newly
/// created party priority1 helper prints in the same scheduler callback.
/// Original-C helper lifetime/next-task order remains separately in its trace.
fn replay(bytes: &[u8], magic: &[u8; 4], expected_cases: u32, expected_frames: u32) {
    let mut r = Reader { data: bytes, at: 0 };
    assert_eq!(r.bytes(4), magic);
    assert_eq!(r.u32(), expected_cases);
    let mut total_frames = 0;
    let mut finals = Vec::new();
    for case in 0..expected_cases {
        let mode = r.u8();
        let option = r.u8();
        let _pattern = r.u8();
        let _message = r.u8();
        let width = usize::from(r.u16());
        let length = usize::from(r.u16());
        let text = r.bytes(length).to_vec();
        let frame_count = r.u16();
        let complete = r.u8();
        let mut p = if mode == 0 {
            MailMessage::new(text, 2, option)
        } else {
            MailMessage::party(text, option)
        }
        .unwrap();
        let mut helper = mode != 0;
        let mut owner_done = false;
        let mut follow_count = 0u8;
        let mut cpu_pixels = Pixels::new(width);
        let mut pending_pixels = Pixels::new(width);
        let mut visible_pixels = Pixels::new(width);
        for frame in 0..frame_count {
            let expected_frame = r.u16();
            let new = r.u16();
            let held = r.u16();
            assert_eq!(expected_frame, frame);
            let expected = r.bytes(12);
            let pending = r.u8();
            let copies = r.u16();
            let cpu = r.u32();
            let queued = r.u32();
            let visible = r.u32();
            let input = InputState::from_explicit_channels(held, held & !new, new);
            // In C frame0 VBlank occurs before the owner constructs this printer.
            if frame != 0 {
                p.vblank();
            }
            if mode != 0 && frame != 0 && !helper && !owner_done {
                owner_done = true;
                follow_count += 1;
            }
            let run = if mode == 0 {
                frame != 0 && !owner_done
            } else {
                helper
            };
            if run {
                let finished = p
                    .run(&input, frame < 12)
                    .unwrap_or_else(|e| panic!("case {case} frame {frame}: {e:?}"));
                if finished {
                    if mode == 0 {
                        owner_done = true;
                        follow_count += 1;
                    } else {
                        p.finish_party_helper(mode == 2).unwrap();
                        helper = false;
                    }
                }
            }
            let actual = [
                u8::from(p.active),
                state(&p),
                p.speed,
                p.delay,
                u8::from(p.sped_up),
                p.at as u8,
                p.pen.0,
                p.pen.1,
                u8::from(p.japanese),
                u8::from(helper),
                u8::from(owner_done),
                follow_count,
            ];
            assert_eq!(
                actual.as_slice(),
                expected,
                "case {case} frame {frame} printer/task adapter state"
            );
            assert_eq!(
                p.copies,
                u64::from(copies),
                "case {case} frame {frame} copies"
            );
            assert_eq!(
                cpu_pixels.update(Some(&p.buffer), width),
                cpu,
                "case {case} frame {frame} CPU"
            );
            assert_eq!(
                u8::from(p.pending_copy),
                pending,
                "case {case} frame {frame} outstanding live-source request"
            );
            assert_eq!(
                pending_pixels.update(p.pending_copy.then_some(&p.buffer), width),
                queued,
                "case {case} frame {frame} pending source CPU"
            );
            assert_eq!(
                visible_pixels.update(p.visible.as_ref(), width),
                visible,
                "case {case} frame {frame} visible"
            );
            total_frames += 1;
        }
        assert_eq!(
            u8::from(owner_done),
            complete,
            "case {case} complete at bounded trace end"
        );
        let ids = [r.u32(), r.u32(), r.u32()];
        finals.push((
            case,
            ids,
            [cpu_pixels.raw, pending_pixels.raw, visible_pixels.raw],
        ));
    }
    assert_eq!(total_frames, expected_frames);
    let count = r.u32();
    let mut windows = Vec::new();
    for _ in 0..count {
        let len = usize::from(r.u16());
        windows.push(r.bytes(len));
    }
    assert_eq!(r.at, r.data.len());
    for (case, ids, pixels) in finals {
        for i in 0..3 {
            assert_eq!(
                pixels[i].as_slice(),
                windows[ids[i] as usize],
                "case {case} complete final window kind {i}"
            );
        }
    }
}

#[test]
fn original_c_all1080_cases_92016_frames_speed_ab_controls_cpu_queue_visible() {
    replay(
        include_bytes!("../../../../../assets/recreation-mailbox/oracle/live-window-dma-original-001/field/replay.bin"),
        b"FML1",
        1080,
        92016,
    );
}

#[test]
fn original_c_all3360_controls_cases_82925_frames_literal_escape_dirty_pixels() {
    replay(
        include_bytes!("../../../../../assets/recreation-mailbox/oracle/live-window-dma-original-001/controls/replay.bin"),
        b"FMC1",
        3360,
        82925,
    );
}

#[test]
fn party_helper_clear_requires_real_eos_and_does_not_copy() {
    let mut p = MailMessage::party(vec![0xc0, 255], 2).unwrap();
    assert_eq!(p.copies, 0);
    assert!(!p.pending_copy);
    assert_eq!(p.finish_party_helper(false), Err(Error::PrinterStillActive));
    let input = InputState::new();
    assert!(!p.run(&input, false).unwrap());
    assert!(p.run(&input, false).unwrap());
    let pending = p.pending_copy;
    let visible = p.visible.clone();
    let copies = p.copies;
    p.finish_party_helper(false).unwrap();
    assert!(packed(Some(&p.buffer), 224).iter().all(|b| *b == 0));
    assert_eq!(p.pending_copy, pending);
    assert_eq!(p.visible, visible, "CPU clear cannot publish before VBlank");
    assert_eq!(p.copies, copies);
    assert!(
        pending,
        "the original glyph left a live source request pending"
    );
    p.vblank();
    assert!(packed(p.visible.as_ref(), 224).iter().all(|b| *b == 0));
    assert!(!p.pending_copy);
}
