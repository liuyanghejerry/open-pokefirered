//! Registered pixel-editor graphics shared by map, menu and battle rendering.
use std::collections::HashMap;
use std::sync::OnceLock;
use crate::SpriteSheet;

#[derive(serde::Deserialize)]
struct Library { tilesets: Vec<Bundle> }
#[derive(serde::Deserialize)]
struct Bundle {
    #[serde(default)]
    id: String,
    palette: Vec<String>,
    #[serde(default)]
    sprites: Vec<Sprite>,
}
#[derive(serde::Deserialize)]
struct Binding { kind: String, target: String }
#[derive(serde::Deserialize)]
struct Sprite {
    #[serde(default)]
    id: String,
    width: usize,
    height: usize,
    frames: Vec<Vec<u8>>,
    #[serde(default)]
    npc_graphics: Option<String>,
    #[serde(default)]
    resource: Option<Binding>,
}
#[derive(Clone)]
struct Registered {
    rgba: Vec<u8>, width: usize, height: usize,
    frames: Vec<Vec<u8>>, palette: Vec<u8>, item_tiles: Vec<u8>,
}

fn decode(raw: &str) -> Result<HashMap<String, Registered>, String> {
    let library: Library = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    let mut result = HashMap::new();
    for bundle in library.tilesets {
        for sprite in bundle.sprites {
            let generic_key=format!("sprite:{}:{}",bundle.id,sprite.id);
            let generic=!bundle.id.is_empty()&&!sprite.id.is_empty();
            let (key,kind) = if let Some(id)=sprite.npc_graphics {
                if sprite.resource.is_some() { return Err("Conflicting sprite bindings".into()) }
                (format!("npc:{}",id.strip_prefix("OBJ_EVENT_GFX_").ok_or("NPC graphics prefix")?.to_lowercase()),"npc".to_string())
            } else if let Some(binding)=sprite.resource {
                (format!("{}:{}",binding.kind,binding.target),binding.kind)
            } else if generic { (generic_key.clone(),"sprite".to_string()) } else { continue };
            let valid = match kind.as_str() {
                "sprite" => (8..=128).contains(&sprite.width) && (8..=128).contains(&sprite.height) && (1..=64).contains(&sprite.frames.len()),
                "npc" => [(16,16),(16,32),(32,32)].contains(&(sprite.width,sprite.height)) && [3,9].contains(&sprite.frames.len()),
                "battle_front"|"battle_back"|"trainer_pic" => sprite.width==64 && sprite.height==64 && sprite.frames.len()==1,
                "species_icon" => sprite.width==32 && sprite.height==32 && [1,2].contains(&sprite.frames.len()),
                "item_icon" => sprite.width==24 && sprite.height==24 && sprite.frames.len()==1,
                "trainer_card_tiles" => sprite.width==128 && sprite.height==96 && sprite.frames.len()==1 &&
                    (key=="trainer_card_tiles:FEMALE_1" || ["BLUE","GREEN","BRONZE","SILVER","GOLD"].iter().any(|variant|(0..3).any(|bank|key==format!("trainer_card_tiles:{variant}_{bank}")))),
                "trainer_card_sticker" => sprite.width==16 && sprite.height==16 && sprite.frames.len()==1 &&
                    ["HOF","EGG","LINK_WIN"].iter().any(|category|(1..=4).any(|tier|key==format!("trainer_card_sticker:{category}_{tier}"))),
                _ => false,
            };
            if !valid { return Err(format!("Invalid graphics dimensions/frames: {key}")) }
            if bundle.palette.len()!=16 { return Err(format!("Invalid palette: {key}")) }
            let colors: Vec<[u8;4]> = bundle.palette.iter().enumerate().map(|(i,color)| {
                let hex=color.strip_prefix('#').ok_or("Palette color prefix")?;
                if hex.len()!=6 || !hex.is_ascii() { return Err("Palette color length") }
                let n=u32::from_str_radix(hex,16).map_err(|_| "Palette color hex")?;
                Ok([(n>>16) as u8,(n>>8) as u8,n as u8,if i==0 {0} else {255}])
            }).collect::<Result<_,_>>()?;
            let width=sprite.width*sprite.frames.len();
            let mut rgba=vec![0;width*sprite.height*4];
            let mut frames=Vec::new();
            for (frame,pixels) in sprite.frames.iter().enumerate() {
                if pixels.len()!=sprite.width*sprite.height { return Err(format!("Invalid frame: {key}")) }
                let mut pixels_rgba=Vec::with_capacity(pixels.len()*4);
                for (i,&index) in pixels.iter().enumerate() {
                    let color=colors.get(index as usize).ok_or("Invalid palette index")?;
                    let dst=((i/sprite.width)*width+frame*sprite.width+i%sprite.width)*4;
                    rgba[dst..dst+4].copy_from_slice(color);
                    pixels_rgba.extend_from_slice(color);
                }
                frames.push(pixels_rgba);
            }
            // ItemIcon consumes 4bpp tiles with the left pixel in the high nibble.
            let mut item_tiles=Vec::new();
            if kind=="item_icon" {
                for ty in 0..3 { for tx in 0..3 { for y in 0..8 { for x in (0..8).step_by(2) {
                    let i=(ty*8+y)*24+tx*8+x;
                    item_tiles.push((sprite.frames[0][i]<<4)|sprite.frames[0][i+1]);
                }}}}
            }
            let registered=Registered{rgba,width,height:sprite.height,frames,palette:colors.into_iter().flatten().collect(),item_tiles};
            if generic && key!=generic_key && result.insert(generic_key.clone(),registered.clone()).is_some() { return Err(format!("Duplicate graphics: {generic_key}")) }
            if result.insert(key.clone(),registered).is_some() { return Err(format!("Duplicate graphics: {key}")) }
        }
    }
    Ok(result)
}

fn library() -> &'static HashMap<String,Registered> {
    static LIBRARY: OnceLock<HashMap<String,Registered>>=OnceLock::new();
    LIBRARY.get_or_init(|| {
        let raw = include_str!("../../../assets/editor/tilesets.json");
        if raw.trim() == "{\"version\":1,\"tilesets\":[]}" {
            return HashMap::new();
        }
        decode(raw).expect("Studio graphics must pass asset validation")
    })
}
pub fn npc(name: &str) -> Option<SpriteSheet> {
    #[cfg(target_os = "none")]
    { let _ = name; return None; }
    #[cfg(not(target_os = "none"))]
    {
        let lib = library();
        if lib.is_empty() { return None; }
        let sprite=lib.get(&format!("npc:{name}"))?;
        Some(SpriteSheet::from_rgba(&sprite.rgba,sprite.width,sprite.height,sprite.width/sprite.frames.len(),sprite.height))
    }
}
pub fn has_npc(name: &str) -> bool {
    #[cfg(target_os = "none")]
    { let _ = name; return false; }
    #[cfg(not(target_os = "none"))]
    {
        let lib = library();
        !lib.is_empty() && lib.contains_key(&format!("npc:{name}"))
    }
}
pub fn image(kind: &str,target: &str,frame: usize) -> Option<&'static [u8]> {
    #[cfg(target_os = "none")]
    { let _ = (kind, target, frame); return None; }
    #[cfg(not(target_os = "none"))]
    {
        let lib = library();
        if lib.is_empty() { return None; }
        let sprite=lib.get(&format!("{kind}:{target}"))?;
        Some(&sprite.frames[frame.min(sprite.frames.len()-1)])
    }
}
/// A pixel-editor sprite frame; palette index zero remains transparent.
pub fn sprite_frame(asset:&str,sprite:&str,frame:usize)->Option<(usize,usize,&'static [u8])> {
    #[cfg(target_os = "none")]
    { let _ = (asset, sprite, frame); return None; }
    #[cfg(not(target_os = "none"))]
    {
        let lib = library();
        if lib.is_empty() { return None; }
        let s=lib.get(&format!("sprite:{asset}:{sprite}"))?;
        Some((s.width/s.frames.len(),s.height,s.frames.get(frame)?.as_slice()))
    }
}
/// Loop a generic pixel-editor sprite's frames for a particle.
pub fn particle_frame(asset:&str,sprite:&str,frame:usize)->Option<(usize,usize,&'static [u8])>{
    #[cfg(target_os = "none")]
    { let _ = (asset, sprite, frame); return None; }
    #[cfg(not(target_os = "none"))]
    {
        let lib = library();
        if lib.is_empty() { return None; }
        let s=lib.get(&format!("sprite:{asset}:{sprite}"))?;
        Some((s.width/s.frames.len(),s.height,s.frames.get(frame%s.frames.len())?.as_slice()))
    }
}

/// Owned unsaved sprite library for Studio previews; never replaces the game library.
pub struct PreviewSprites(HashMap<String,Registered>,std::collections::HashSet<String>,std::collections::HashSet<String>,std::collections::HashSet<String>);
impl PreviewSprites {
    /// Bound image lookup retains ownership in this preview, including indexed transparency.
    pub fn image(&self,kind:&str,target:&str,frame:usize)->Option<&[u8]>{
        if self.0.is_empty() { return None; }
        let sprite=self.0.get(&format!("{kind}:{target}"))?;
        Some(&sprite.frames[frame.min(sprite.frames.len()-1)])
    }
    pub fn owns_species(&self,species:&str)->bool{self.1.contains(species)}
    pub fn from_json(raw:&str)->Result<Self,String>{
        if raw.len()>16*1024*1024{return Err("Preview graphics too large".into());}
        #[derive(serde::Deserialize)]
        struct Scope {#[serde(default)] authoritative_npcs:std::collections::HashSet<String>,#[serde(default)] authoritative_species:std::collections::HashSet<String>,#[serde(default)] authoritative_items:std::collections::HashSet<String>}
        let scope:Scope=serde_json::from_str(raw).map_err(|e|e.to_string())?;
        if scope.authoritative_species.len()>128{return Err("Too many preview species".into());}
        if scope.authoritative_items.len()>128{return Err("Too many preview items".into());}
        if scope.authoritative_npcs.len()>1024||scope.authoritative_npcs.iter().any(|name|name.is_empty()||name.len()>128||!name.bytes().all(|c|c.is_ascii_lowercase()||c.is_ascii_digit()||c==b'_')){return Err("Invalid preview NPC scope".into());}
        Ok(Self(decode(raw)?,scope.authoritative_species,scope.authoritative_items,scope.authoritative_npcs))
    }
    pub fn npc(&self,name:&str)->Option<SpriteSheet>{
        if let Some(sprite)=self.0.get(&format!("npc:{name}")){return Some(SpriteSheet::from_rgba(&sprite.rgba,sprite.width,sprite.height,sprite.width/sprite.frames.len(),sprite.height));}
        if self.3.contains(name){SpriteSheet::native_npc(name)}else{SpriteSheet::npc(name)}
    }
    pub fn npc_targets(&self)->impl Iterator<Item=&str>{self.0.keys().filter_map(|key|key.strip_prefix("npc:")).chain(self.3.iter().map(String::as_str))}
    pub fn npc_is_custom(&self,name:&str)->bool {
        self.0.contains_key(&format!("npc:{name}")) || (!self.3.contains(name) && has_npc(name))
    }
    pub fn item_targets(&self)->impl Iterator<Item=&str>{self.0.keys().filter_map(|k|k.strip_prefix("item_icon:")).chain(self.2.iter().map(String::as_str))}
    pub fn manages_item(&self,name:&str)->bool{self.2.contains(name)}
    pub fn item_icon(&self,name:&str)->Option<crate::items::ItemIcon<'_>>{
        if self.0.is_empty() { return None; }
        let sprite=self.0.get(&format!("item_icon:{name}"))?;
        Some(crate::items::ItemIcon{tiles:&sprite.item_tiles,palette:&sprite.palette})
    }
    /// Exact frame lookup for authored interfaces; invalid indices never wrap.
    pub fn sprite_frame(&self,asset:&str,sprite:&str,frame:usize)->Option<(usize,usize,&[u8])>{
        if self.0.is_empty() { return None; }
        let s=self.0.get(&format!("sprite:{asset}:{sprite}"))?;
        Some((s.width/s.frames.len(),s.height,s.frames.get(frame)?.as_slice()))
    }
    pub fn particle_frame(&self,asset:&str,sprite:&str,frame:usize)->Option<(usize,usize,&[u8])>{
        if self.0.is_empty() { return None; }
        let s=self.0.get(&format!("sprite:{asset}:{sprite}"))?;
        Some((s.width/s.frames.len(),s.height,s.frames.get(frame%s.frames.len())?.as_slice()))
    }
}

pub fn item_icon(name: &str) -> Option<crate::items::ItemIcon<'static>> {
    #[cfg(target_os = "none")]
    { let _ = name; return None; }
    #[cfg(not(target_os = "none"))]
    {
        let lib = library();
        if lib.is_empty() { return None; }
        let sprite=lib.get(&format!("item_icon:{name}"))?;
        Some(crate::items::ItemIcon{tiles:&sprite.item_tiles,palette:&sprite.palette})
    }
}
pub fn trainer_pic(name: &str) -> Option<&'static crate::battle_gen::TrainerPicImage> {
    #[cfg(target_os = "none")]
    { let _ = name; return None; }
    #[cfg(not(target_os = "none"))]
    {
        static PICS: OnceLock<HashMap<&'static str,crate::battle_gen::TrainerPicImage>>=OnceLock::new();
        PICS.get_or_init(||library().iter().filter_map(|(key,sprite)| {
            let name=key.strip_prefix("trainer_pic:")?;
            Some((name,crate::battle_gen::TrainerPicImage{name,width:64,height:64,pixels:&sprite.frames[0]}))
        }).collect()).get(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn indexed_frames_keep_order_and_transparency() {
        let raw=serde_json::json!({"tilesets":[{"palette":vec!["#123456";16],"sprites":[{
            "width":16,"height":32,"npc_graphics":"OBJ_EVENT_GFX_STUDIO_TEST",
            "frames":[vec![0;512],vec![1;512],vec![2;512]]}]}]});
        let data=decode(&raw.to_string()).unwrap();
        let s=&data["npc:studio_test"];
        assert_eq!((s.width,s.height),(48,32));
        assert_eq!(&s.rgba[0..4],&[0x12,0x34,0x56,0]);
        assert_eq!(&s.rgba[16*4..16*4+4],&[0x12,0x34,0x56,255]);
        let mut bad=raw.clone();bad["tilesets"][0]["sprites"][0]["frames"][1][0]=17.into();
        assert!(decode(&bad.to_string()).is_err());
    }
    #[test]
    fn wide_npc_preview_uses_registered_frame_width() {
        for count in [3,9] {
            let frames:Vec<Vec<u8>>=(0..count).map(|frame|(0..1024).map(|i|if i%32<16 {0} else {frame+1}).collect()).collect();
            let raw=serde_json::json!({"tilesets":[{"palette":vec!["#123456";16],"sprites":[{
                "width":32,"height":32,"npc_graphics":"OBJ_EVENT_GFX_STUDIO_WIDE","frames":frames}]}]});
            let graphics=PreviewSprites::from_json(&raw.to_string()).unwrap();
            let sheet=graphics.npc("studio_wide").unwrap();
            assert_eq!(sheet.frame_size(),(32,32));assert_eq!(sheet.frames(),count as usize);
            for frame in 0..count as usize {
                assert_eq!(sheet.pixel(frame,0,10).a,0);
                assert_eq!(sheet.pixel(frame,31,10).a,255);
            }
        }
    }

    #[test]
    fn item_registration_keeps_native_tile_nibble_order() {
        let pixels:Vec<u8>=(0..576).map(|i|(i%16) as u8).collect();
        let raw=serde_json::json!({"tilesets":[{"palette":vec!["#abcdef";16],"sprites":[{
            "width":24,"height":24,"resource":{"kind":"item_icon","target":"POTION"},"frames":[pixels]}]}]});
        let data=decode(&raw.to_string()).unwrap();let s=&data["item_icon:POTION"];
        assert_eq!(s.item_tiles.len(),288);
        assert_eq!(s.item_tiles[0],0x01);assert_eq!(s.item_tiles[32],0x89);
        assert_eq!(&s.frames[0][4..8],&[0xab,0xcd,0xef,255]);
    }
}
