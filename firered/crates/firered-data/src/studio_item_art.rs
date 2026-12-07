//! Pixel-editor 24×24 single-frame sprites, packed for the existing bag renderer.
use std::{collections::HashMap, sync::OnceLock};
use serde_json::Value;
use crate::items::ItemIcon;

fn decode(library: &Value) -> HashMap<String, ItemIcon<'static>> {
    let mut result = HashMap::new();
    let Some(bundles) = library["tilesets"].as_array() else { return result };
    for bundle in bundles {
        let Some(id) = bundle["id"].as_str() else { continue };
        let Some(colors) = bundle["palette"].as_array() else { continue };
        if colors.len() != 16 { continue }
        let palette: Option<Vec<u8>> = colors.iter().enumerate().map(|(i, color)| {
            let hex = color.as_str()?.strip_prefix('#')?;
            if hex.len() != 6 || !hex.is_ascii() { return None }
            Some([u8::from_str_radix(&hex[0..2],16).ok()?,
                  u8::from_str_radix(&hex[2..4],16).ok()?,
                  u8::from_str_radix(&hex[4..6],16).ok()?,
                  if i == 0 { 0 } else { 255 }])
        }).collect::<Option<Vec<_>>>().map(|p|p.into_iter().flatten().collect());
        let Some(palette) = palette else { continue };
        let Some(sprites) = bundle["sprites"].as_array() else { continue };
        for sprite in sprites {
            if sprite["width"].as_u64() != Some(24) || sprite["height"].as_u64() != Some(24) { continue }
            let Some(name) = sprite["id"].as_str() else { continue };
            let Some(frames) = sprite["frames"].as_array() else { continue };
            if frames.len() != 1 { continue }
            let Some(pixels) = frames[0].as_array() else { continue };
            if pixels.len() != 576 { continue }
            let pixels: Option<Vec<u8>> = pixels.iter().map(|p|p.as_u64().filter(|v|*v<16).map(|v|v as u8)).collect();
            let Some(pixels) = pixels else { continue };
            let mut tiles = vec![0u8;288];
            for y in 0..24 { for x in 0..24 {
                let offset = ((y/8)*3+x/8)*32+(y%8)*4+(x%8)/2;
                tiles[offset] |= pixels[y*24+x] << if x%2 == 0 {4} else {0};
            }}
            let hex = |s:&str|s.as_bytes().iter().map(|b|format!("{b:02x}")).collect::<String>();
            result.insert(format!("studio_{}_{}",hex(id),hex(name)),ItemIcon {
                tiles: Box::leak(tiles.into_boxed_slice()),
                palette: Box::leak(palette.clone().into_boxed_slice()),
            });
        }
    }
    result
}

pub(crate) fn icon(key: &str) -> Option<ItemIcon<'static>> {
    #[cfg(target_os = "none")]
    { let _ = key; return None; }
    #[cfg(not(target_os = "none"))]
    {
        static ICONS: OnceLock<HashMap<String, ItemIcon<'static>>> = OnceLock::new();
        ICONS.get_or_init(||decode(&serde_json::from_str(crate::studio_preview_resources::pixel_library()).expect("Studio pixel library"))).get(key).copied()
    }
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn all_pixels_keep_tile_order_nibbles_and_transparency() {
        let colors:Vec<_>=(0..16).map(|i|format!("#{i:02x}1234")).collect();
        let pixels:Vec<_>=(0..576).map(|i|(i/24+i%24)%16).collect();
        let library=serde_json::json!({"tilesets":[{"id":"art","palette":colors,"sprites":[{"id":"item","width":24,"height":24,"frames":[pixels]}]}]});
        let icons=decode(&library);let icon=icons["studio_617274_6974656d"];
        for y in 0..24 { for x in 0..24 {
            let ink=((x+y)%16) as u8;
            assert_eq!(icon.pixel(x,y),if ink==0 {None} else {Some([ink,0x12,0x34,255])});
        }}
        assert_eq!(icon.pixel(24,0),None);
        let mut bad=library.clone();bad["tilesets"][0]["sprites"][0]["frames"][0][0]=serde_json::json!(16);
        assert!(decode(&bad).is_empty());
        bad=library.clone();bad["tilesets"][0]["sprites"][0]["frames"].as_array_mut().unwrap().push(serde_json::json!(vec![1;576]));
        assert!(decode(&bad).is_empty());
        assert!(crate::items::ItemDb::shared().icon("POTION").is_some());
    }
}
