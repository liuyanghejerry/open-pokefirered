//! Dump the embedded retail backgrounds for independent PNG comparison.
use std::{fs, path::PathBuf};
fn main() {
    let out = PathBuf::from(std::env::args_os().nth(1).expect("output directory"));
    let names = std::env::args().any(|arg| arg == "--names");
    fs::create_dir_all(&out).unwrap();
    for screen in firered_data::map_preview::screens() {
        let mut pixels = Vec::with_capacity(240 * 160 * 4);
        for rgb in screen.image_rgb555(names) {
            for shift in [0, 5, 10] {
                let v = ((rgb >> shift) & 31) as u8;
                pixels.push((v << 3) | (v >> 2));
            }
            pixels.push(255);
        }
        fs::write(out.join(format!("{}.rgba", screen.map_section)), pixels).unwrap();
    }
}
