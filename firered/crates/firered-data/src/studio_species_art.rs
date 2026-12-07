//! Species art bound to saved pixel-editor sprites; palette index zero is transparent.
use std::{collections::HashMap,sync::OnceLock};
use serde_json::Value;

struct Sprite { size:usize, frames:Vec<Vec<u8>> }
fn decode(library:&Value)->HashMap<String,Sprite> {
    let mut result=HashMap::new();
    let Some(bundles)=library["tilesets"].as_array() else {return result};
    for bundle in bundles {
        let Some(id)=bundle["id"].as_str() else {continue};
        let Some(colors)=bundle["palette"].as_array() else {continue};
        let palette:Option<Vec<[u8;4]>>=colors.iter().enumerate().map(|(i,c)|{
            let hex=c.as_str()?.strip_prefix('#')?;
            if hex.len()!=6 || !hex.is_ascii(){return None}
            Some([u8::from_str_radix(&hex[0..2],16).ok()?,u8::from_str_radix(&hex[2..4],16).ok()?,u8::from_str_radix(&hex[4..6],16).ok()?,if i==0 {0} else {255}])
        }).collect();
        let Some(palette)=palette else {continue};
        let Some(sprites)=bundle["sprites"].as_array() else {continue};
        for art in sprites {
            let Some(name)=art["id"].as_str() else {continue};
            let size=art["width"].as_u64().unwrap_or(0) as usize;
            let Some(frames)=art["frames"].as_array() else {continue};
            if art["height"].as_u64()!=Some(size as u64) ||
               !(((size==16 || size==64) && frames.len()==1)||(size==32 && (1..=2).contains(&frames.len()))){continue}
            let decoded:Option<Vec<Vec<u8>>>=frames.iter().map(|frame|{
                let pixels=frame.as_array()?;
                if pixels.len()!=size*size {return None}
                let rgba:Option<Vec<[u8;4]>>=pixels.iter().map(|p|palette.get(p.as_u64()? as usize).copied()).collect();
                Some(rgba?.into_iter().flatten().collect())
            }).collect();
            let Some(frames)=decoded else {continue};
            let hex=|s:&str|s.as_bytes().iter().map(|b|format!("{b:02x}")).collect::<String>();
            result.insert(format!("studio_{}_{}",hex(id),hex(name)),Sprite{size,frames});
        }
    }
    result
}
pub(crate) fn frame(key:&str,size:usize,index:usize)->Option<&'static [u8]> {
    #[cfg(target_os = "none")]
    { let _ = (key, size, index); return None; }
    #[cfg(not(target_os = "none"))]
    {
        static ART:OnceLock<HashMap<String,Sprite>>=OnceLock::new();
        let art=ART.get_or_init(||decode(&serde_json::from_str(crate::studio_preview_resources::pixel_library()).expect("Studio pixel library")));
        let sprite=art.get(key)?;
        if sprite.size!=size {return None}
        Some(sprite.frames.get(index.min(sprite.frames.len()-1))?.as_slice())
    }
}

#[cfg(test)] mod tests {
 use super::*;
 #[test] fn palette_transparency_and_icon_frames() {
  let data=serde_json::json!({"tilesets":[{"id":"art","palette":["#123456","#abcdef"],"sprites":[{"id":"icon","width":32,"height":32,"frames":[vec![0;1024],vec![1;1024]]}]}]});
  let decoded=decode(&data);let sprite=&decoded["studio_617274_69636f6e"];
  assert_eq!(&sprite.frames[0][0..4],&[0x12,0x34,0x56,0]);
  assert_eq!(&sprite.frames[1][0..4],&[0xab,0xcd,0xef,255]);
  assert_eq!(sprite.frames[0].len(),4096);
 }
}

/// The same indexed sprite library supplies custom trainer portraits.
pub(crate) fn trainer_pic(key:&str)->Option<&'static crate::battle_gen::TrainerPicImage> {
    #[cfg(target_os = "none")]
    { let _ = key; return None; }
    #[cfg(not(target_os = "none"))]
    {
        static PICS:OnceLock<HashMap<String,crate::battle_gen::TrainerPicImage>>=OnceLock::new();
        let pics=PICS.get_or_init(|| portraits(&serde_json::from_str(crate::studio_preview_resources::pixel_library()).expect("Studio pixel library")));
        pics.get(key)
    }
}
fn portraits(library:&Value)->HashMap<String,crate::battle_gen::TrainerPicImage> {
        decode(library).into_iter().filter(|(_,s)|s.size==64).map(|(key,s)|{
            let name=Box::leak(key.clone().into_boxed_str());
            let pixels=Box::leak(s.frames.into_iter().next().unwrap().into_boxed_slice());
            (key,crate::battle_gen::TrainerPicImage{name,width:64,height:64,pixels})
        }).collect()
}
#[cfg(test)] mod portrait_tests {
 use super::*;
 #[test] fn trainer_portrait_keeps_pixels_size_and_transparency() {
  let data=serde_json::json!({"tilesets":[{"id":"art","palette":["#123456","#abcdef"],"sprites":[{"id":"trainer","width":64,"height":64,"frames":[(0..4096).map(|i|if i==0 {0} else {1}).collect::<Vec<_>>()]},{"id":"icon","width":32,"height":32,"frames":[vec![1;1024]]}]}]});
  let pics=portraits(&data);assert_eq!(pics.len(),1);
  let pic=&pics["studio_617274_747261696e6572"];
  assert_eq!((pic.width,pic.height),(64,64));assert_eq!(pic.pixels.len(),16384);
  assert_eq!(&pic.pixels[..8],&[0x12,0x34,0x56,0,0xab,0xcd,0xef,255]);
  assert!(crate::battle_bg::trainer_pic("TRAINER_PIC_HIKER").is_some());
 }
}
