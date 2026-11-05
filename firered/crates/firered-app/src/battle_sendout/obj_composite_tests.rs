use super::*;
use crate::battle_sendout::sprites::Slot;
use dotzuki_engine::render_config::RenderConfig;

fn scene() -> (Backgrounds, Palettes, Pool) {
    let mut bg = Backgrounds::default();
    for (id, char_base, priority, color) in [(0, 1, 0, 0x11), (3, 2, 3, 0x22)] {
        let plane = &mut bg.planes[id];
        plane.char_base = char_base;
        plane.priority = priority;
        plane.enabled = true;
        plane.sync_gpu_config();
        bg.vram[usize::from(char_base) * 0x4000..usize::from(char_base) * 0x4000 + 32].fill(color);
    }
    let mut palettes = Palettes::default();
    palettes.load(0, &[0, 31, 31 << 5]);
    palettes.load(257, &[31 << 10]);
    palettes.vblank_transfer();
    (bg, palettes, Pool::default())
}

fn pixel(bg: &Backgrounds, palettes: &Palettes, sprites: &Pool, x: usize, y: usize) -> [u8; 3] {
    let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    sprites.draw_composited(&mut fb, palettes, bg);
    fb.data[(y * 240 + x) * 4..(y * 240 + x) * 4 + 3]
        .try_into()
        .unwrap()
}

#[test]
fn gpu_changes_are_visible_only_after_the_global_vblank_tail() {
    let (mut bg, palettes, sprites) = scene();
    bg.global_dma_tail();
    assert_eq!(pixel(&bg, &palettes, &sprites, 0, 0), [255, 0, 0]);
    bg.bldcnt = 0x0842;
    bg.bldalpha = 0x0808;
    assert_eq!(pixel(&bg, &palettes, &sprites, 0, 0), [255, 0, 0]);
    bg.global_dma_tail();
    assert_eq!(pixel(&bg, &palettes, &sprites, 0, 0), [123, 123, 0]);
    bg.planes[0].enabled = false;
    assert_eq!(pixel(&bg, &palettes, &sprites, 0, 0), [123, 123, 0]);
    bg.global_dma_tail();
    assert_eq!(pixel(&bg, &palettes, &sprites, 0, 0), [0, 255, 0]);
}

#[test]
fn background_alpha_uses_immediate_visible_layer_and_obj_wins_equal_priority() {
    let (mut bg, palettes, mut sprites) = scene();
    bg.bldcnt = 0x0842; // BG1 -> BG3, alpha.
    bg.bldalpha = 0x0808;
    assert_eq!(pixel(&bg, &palettes, &sprites, 0, 0), [123, 123, 0]);
    let tile = sprites.load_sheet(&[0x11; 32]).unwrap();
    let mut obj = Slot::new(8, 8, 4, 4, 0);
    obj.tile_num = tile;
    obj.sheet_start = tile;
    obj.priority = 2;
    let id = sprites.create(obj);
    sprites.build_oam_buffer();
    sprites.vblank();
    // An opaque intervening OBJ blocks blending with a deeper BG3.
    assert_eq!(pixel(&bg, &palettes, &sprites, 0, 0), [255, 0, 0]);
    bg.bldcnt |= 0x1000;
    assert_eq!(pixel(&bg, &palettes, &sprites, 0, 0), [123, 0, 123]);
    sprites.slot_mut(id).priority = 0;
    sprites.build_oam_buffer();
    sprites.vblank();
    assert_eq!(pixel(&bg, &palettes, &sprites, 0, 0), [0, 0, 255]);
    sprites.slot_mut(id).semi_transparent = true;
    sprites.build_oam_buffer();
    sprites.vblank();
    bg.bldcnt = 0x0200; // Semi-transparent OBJ uses BG1 even without mode 1.
    assert_eq!(pixel(&bg, &palettes, &sprites, 0, 0), [123, 0, 123]);
}

#[test]
fn windows_gate_layers_and_effects_with_exclusive_wrapping_boundaries() {
    let (mut bg, palettes, sprites) = scene();
    bg.dispcnt |= 0x2000;
    bg.window_registers = [0x1428, 0x0a1e, 0, 0]; // x20..40, y10..30.
    bg.winin = 0x0a; // BG1 + BG3, effects disabled.
    bg.winout = 0x28; // BG3 + effects.
    bg.bldcnt = 0x0842;
    bg.bldalpha = 0x0808;
    assert_eq!(pixel(&bg, &palettes, &sprites, 20, 10), [255, 0, 0]);
    assert_eq!(pixel(&bg, &palettes, &sprites, 39, 29), [255, 0, 0]);
    assert_eq!(pixel(&bg, &palettes, &sprites, 40, 29), [0, 255, 0]);
    assert_eq!(pixel(&bg, &palettes, &sprites, 20, 30), [0, 255, 0]);
    bg.winin |= 32;
    assert_eq!(pixel(&bg, &palettes, &sprites, 20, 10), [123, 123, 0]);
    bg.window_registers[0] = 0xdc14; // Wrap x220..255 and 0..19.
    assert_eq!(pixel(&bg, &palettes, &sprites, 239, 10), [123, 123, 0]);
    assert_eq!(pixel(&bg, &palettes, &sprites, 0, 10), [123, 123, 0]);
    assert_eq!(pixel(&bg, &palettes, &sprites, 20, 10), [0, 255, 0]);
    bg.window_registers[0] = 0x1414;
    assert_eq!(pixel(&bg, &palettes, &sprites, 20, 10), [0, 255, 0]);
}
