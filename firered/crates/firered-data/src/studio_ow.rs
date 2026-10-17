//! Saved pixel-editor art used by ordinary NPCs, with the engine's nine-frame order.
use std::sync::OnceLock;
use serde_json::Value;

fn hex(value: &str) -> String {
    value.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn sprite(name: &str) -> Option<(Vec<u8>, usize, usize, usize)> {
    if !name.starts_with("studio_") { return None; }
    static LIBRARY: OnceLock<Value> = OnceLock::new();
    let library=LIBRARY.get_or_init(||serde_json::from_str(crate::studio_preview_resources::pixel_library()).expect("Studio tileset library"));
    decode(library,name)
}

fn decode(library: &Value,name: &str) -> Option<(Vec<u8>, usize, usize, usize)> {
    for bundle in library.get("tilesets")?.as_array()? {
        for art in bundle.get("sprites")?.as_array()? {
            let key=format!("studio_{}_{}",hex(bundle.get("id")?.as_str()?),hex(art.get("id")?.as_str()?));
            if key!=name { continue; }
            let frames=art.get("frames")?.as_array()?;
            let height=art.get("height")?.as_u64()? as usize;
            let width=art.get("width")?.as_u64()? as usize;
            if !(8..=128).contains(&width) || !(8..=128).contains(&height) || ![1,9].contains(&frames.len()) { return None; }
            let palette=bundle.get("palette")?.as_array()?;
            if palette.len()!=16 { return None; }
            let mut colors=Vec::new();
            for (i,color) in palette.iter().enumerate() {
                let c=color.as_str()?.strip_prefix('#')?;
                if c.len()!=6 || !c.is_ascii() { return None; }
                colors.push([u8::from_str_radix(&c[0..2],16).ok()?,u8::from_str_radix(&c[2..4],16).ok()?,u8::from_str_radix(&c[4..6],16).ok()?,if i==0 {0} else {255}]);
            }
            let mut raw=Vec::with_capacity(width*frames.len()*height*4);
            for y in 0..height { for frame in frames { for x in 0..width {
                let pixels=frame.as_array()?;
                if pixels.len()!=width*height { return None; }
                raw.extend_from_slice(colors.get(pixels[y*width+x].as_u64()? as usize)?);
            }}}
            return Some((raw,width*frames.len(),height,width));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_frames_keep_order_and_transparency() {
        let mut palette=vec!["#000000";16];palette[1]="#123456";
        let frames:Vec<Vec<u8>>=(0..9).map(|i|vec![if i==1 {1} else {0};512]).collect();
        let library=serde_json::json!({"tilesets":[{"id":"Art-A","palette":palette,"sprites":[{"id":"npc","width":16,"height":32,"frames":frames}]}]});
        let (raw,width,height,fw)=decode(&library,"studio_4172742d41_6e7063").unwrap();
        assert_eq!((width,height,fw),(144,32,16));
        assert_eq!(raw.len(),144*32*4);
        assert_eq!(&raw[0..4],&[0,0,0,0]);
        assert_eq!(&raw[16*4..16*4+4],&[0x12,0x34,0x56,255]);
        assert!(decode(&library,"studio_missing").is_none());
    }
    #[test]
    fn custom_dimensions_keep_geometry_and_anchor() {
        for (frame_width,height) in [(16,16),(16,32),(32,32),(64,64),(17,33),(128,128),(8,8)] { for count in [1,9] {
            let palette=vec!["#123456";16];
            let frames=vec![vec![1u8;frame_width*height];count];
            let library=serde_json::json!({"tilesets":[{"id":"a","palette":palette,"sprites":[{"id":"b","width":frame_width,"height":height,"frames":frames}]}]});
            let (raw,width,h,fw)=decode(&library,"studio_61_62").unwrap();
            let sheet=crate::SpriteSheet::from_rgba(&raw,width,h,fw,h);
            assert_eq!(sheet.frame_size(),(frame_width,height));
            assert_eq!(sheet.frames(),count);
            assert_eq!(sheet.lift(),height as i32-16);
            assert_eq!(raw.len(),frame_width*height*count*4);
            assert_eq!(&raw[..4],&[0x12,0x34,0x56,255]);
        }}
    }

}
