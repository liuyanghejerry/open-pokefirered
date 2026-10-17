//! All actual source-art palette entries against unchanged original
//! BlendPalette/BlendPalettes followed by unchanged original ReadGbaPalette.
//! Control/fade timing remains independently tested by wallpaper oracle.
use super::*;

#[test]
fn storage_scroll_wallpaper_and_title_rgb_matches_original_palette_buffers() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-storage-scroll/render-oracle/palette-proof");
    let inputs = std::fs::read(directory.join("actual-art-palettes.bin")).unwrap();
    let expected = std::fs::read(directory.join("original-faded-rgb.bin")).unwrap();
    let rows = std::fs::read_to_string(directory.join("original-palette-cases.csv")).unwrap();
    assert_eq!(inputs.len(), 16 * 1024);
    assert_eq!(expected.len(), 4896 * 1536);
    let mut records = 0;
    for line in rows.lines().skip(1) {
        let columns: Vec<u32> = line.split(',').map(|x| x.parse().unwrap()).collect();
        let wallpaper = columns[0] as usize;
        let view = StoragePaletteView {
            mask: columns[1],
            bg_coeff: columns[2] as u8,
            obj_coeff: columns[3] as u8,
            target_rgb555: columns[4] as u16,
        };
        let offset = columns[5] as usize / 1024 * 1536;
        for index in 0..512 {
            let at = wallpaper * 1024 + index * 2;
            let source = u16::from_le_bytes(inputs[at..at + 2].try_into().unwrap());
            let actual = rgb5(source, ((index / 16) % 16) as u8, view, index >= 256);
            assert_eq!(&actual,&expected[offset+index*3..offset+index*3+3],
                "source wallpaper {wallpaper}, palette index{index}, mask{:#x}, BG{},OBJ{}, target{:#x}",view.mask,view.bg_coeff,view.obj_coeff,view.target_rgb555);
        }
        records += 1;
    }
    assert_eq!(records, 4896); // 2,506,752 original palette-entry conversions.
}
