use super::*;
use dotzuki_engine::render::Rgba;

const TRACE: &str = include_str!("../../../../../assets/recreation-photo-printer/oracle/host-001/trace.csv");
const PALETTES: &[u8] = include_bytes!("../../../../../assets/recreation-photo-printer/oracle/host-001/trace.palettes.bin");
const WHITE: &[u8] = include_bytes!("../../../../../assets/recreation-photo-printer/oracle/host-001/rgb.bin");

fn word(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn native_white(color: u16, coefficient: u8) -> u16 {
    word(WHITE, (usize::from(coefficient) * 32768 + usize::from(color)) * 2)
}

fn seed(index: usize) -> u16 {
    if index % 256 == 0 { 0 } else { (((index * 37) ^ (index << 7)) & 0x7fff) as u16 }
}

#[test]
fn photo_flash_matches_all_original_c_callbacks_and_full_palette_banks() {
    let mut flash = None;
    let mut count = 0;
    let mut last_case = usize::MAX;
    for (row_index, line) in TRACE.lines().skip(1).enumerate() {
        let row: Vec<u64> = line.split(',').map(|v| v.parse().unwrap()).collect();
        assert_eq!(row.len(), 24);
        let case = row[0] as usize;
        let event = row[1];
        let frame = row[2];
        if event == 0 {
            assert_ne!(case, last_case);
            last_case = case;
            flash = Some(PhotoFlash::new(case % 2 == 1));
        } else {
            let flash = flash.as_mut().unwrap();
            if row[3] != 0 { flash.vblank(); }
            if row[4] != 0 {
                flash.callback_task();
                flash.end_callback_palette_update();
            }
        }
        let flash = flash.as_ref().unwrap();
        let state = flash.debug_state();
        let at = format!("original C case {case}, callback {frame}, event {event}");
        assert_eq!(flash.fade.active(), row[5] != 0, "{at}");
        assert_eq!(flash.task_active, row[6] != 0, "{at}");
        assert_eq!(flash.task_active, row[7] != 0, "active-list {at}");
        assert_eq!(flash.fade.active() && !flash.fade.finishing(), row[8] != 0, "selected mask {at}");
        assert_eq!(flash.transfer_pending, row[9] != 0, "{at}");
        assert_eq!(u64::from(flash.fade.y()), row[10], "{at}");
        assert_eq!(!flash.fade.next_is_bg(), row[11] != 0, "{at}");
        // Native clears softwareFadeFinishing on its final call; the shared
        // fade retains an internal completed tail marker after active=false.
        assert_eq!(flash.fade.active() && flash.fade.finishing(), row[12] != 0, "{at}");
        assert_eq!(flash.cpu, [row[14] as u8, row[15] as u8], "{at}");
        assert_eq!(flash.visual_coeffs(), (row[16] as u8, row[17] as u8), "{at}");
        assert_eq!(flash.task_callbacks, row[22], "{at}");
        assert_eq!(flash.palette_calls, row[23], "{at}");
        assert_eq!(state["task_priority"], 90);
        let base = row_index * 2048;
        for index in 0..512 {
            let bank = index / 256;
            assert_eq!(native_white(seed(index), flash.cpu[bank]),
                       word(PALETTES, base + index * 2), "CPU palette {index}: {at}");
            assert_eq!(native_white(seed(index), flash.visible[bank]),
                       word(PALETTES, base + 1024 + index * 2), "PLTT {index}: {at}");
        }
        count += 1;
    }
    assert_eq!(count, 1448);
    assert_eq!(PALETTES.len(), count * 2048);
}

#[test]
fn photo_flash_white_blending_matches_original_c_for_every_rgb555_color_and_coefficient() {
    assert_eq!(WHITE.len(), 17 * 32768 * 2);
    let expand = |v: u16| ((v << 3) | (v >> 2)) as u8;
    for coefficient in 0..=16 {
        for color in 0..32768u16 {
            let source = Rgba::new(expand(color & 31), expand((color >> 5) & 31),
                                   expand((color >> 10) & 31), 157);
            let actual = crate::fade::blend_rgb(source, FadeColor::White, coefficient);
            let expected = native_white(color, coefficient);
            assert_eq!((actual.r, actual.g, actual.b, actual.a),
                       (expand(expected & 31), expand((expected >> 5) & 31),
                        expand((expected >> 10) & 31), 157),
                       "color {color:#06x}, coefficient {coefficient}");
        }
    }
}

#[test]
fn photo_flash_begin_transfer_pending_gate_and_task_stop_have_separate_owners() {
    for obj_first in [false, true] {
        let mut flash = PhotoFlash::new(obj_first);
        assert_eq!(flash.visual_coeffs(), if obj_first { (16, 15) } else { (15, 16) });
        assert!(flash.callback_task());
        flash.end_callback_palette_update();
        assert!(flash.transfer_pending);
        let cpu = flash.cpu;
        let y = flash.fade.y();
        let visible = flash.visible;
        for _ in 0..20 {
            flash.end_callback_palette_update();
            assert_eq!(flash.cpu, cpu);
            assert_eq!(flash.fade.y(), y);
            assert_eq!(flash.visible, visible);
        }
        flash.vblank();
        assert_eq!(flash.visible, cpu);
        let mut completed_with_task_alive = false;
        for _ in 0..50 {
            flash.vblank();
            let before_active = flash.fade.active();
            let task_alive = flash.callback_task();
            if !before_active {
                assert!(!task_alive);
                assert!(completed_with_task_alive);
                assert_eq!(flash.visual_coeffs(), (0, 0));
                break;
            }
            flash.end_callback_palette_update();
            if !flash.fade.active() {
                assert!(flash.task_active);
                completed_with_task_alive = true;
            }
        }
        assert!(!flash.task_active);
    }
}

#[test]
fn photo_flash_help_grants_no_task_or_palette_clock_and_restores_before_next_vblank() {
    let mut flash = PhotoFlash::new(false);
    flash.callback_task();
    flash.end_callback_palette_update();
    // Opening frame's original Field VBlank runs before Help SaveCallbacks.
    flash.vblank();
    let frozen = flash.debug_state();
    for _ in 0..300 {
        // No field VBlank or CB2 is granted while HELP owns video callbacks.
        assert_eq!(flash.debug_state(), frozen);
    }
    let visible = flash.visible;
    // RestoreCallbacks allows CB2 on the restore frame, whose earlier VBlank
    // was NULL. The pending flag was already cleared by the opening VBlank.
    flash.callback_task();
    flash.end_callback_palette_update();
    assert_eq!(flash.visible, visible);
    assert_ne!(flash.cpu, flash.visible);
    assert!(flash.transfer_pending);
    flash.vblank();
    assert_eq!(flash.visible, flash.cpu);
}
