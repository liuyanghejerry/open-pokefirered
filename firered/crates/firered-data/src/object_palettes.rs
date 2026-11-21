//! Native sprite tag allocation and fixed object/reflection palette writes.
//! Palette RAM and its actual VBlank publication remain in the caller's
//! shared 512-colour owner. The allocator does not own a palette copy.
use std::sync::OnceLock;

pub const TAG_NONE:u16=0xffff;
pub const OBJECT_TAG_NONE:u16=0x11ff;
pub const NOT_FOUND:u8=0xff;

#[derive(serde::Deserialize)]
struct Palette {tag:u16,offset:usize}
#[derive(serde::Deserialize)]
struct Tables {
    palettes:Vec<Palette>,field_effect_palettes:Vec<Palette>,tag_sets:[[u16;10];4],reflection_map:[u8;16],
    player_pairs:Vec<(u16,[u16;4])>,special_pairs:Vec<(u16,[u16;4])>,graphics_tags:Vec<u16>,
}
fn tables()->&'static Tables {
    static TABLES:OnceLock<Tables>=OnceLock::new();
    TABLES.get_or_init(||serde_json::from_str(include_str!("../../../assets/object_palettes.json"))
        .expect("original object palette tags and pairs"))
}
pub fn raw_palette(tag:u16)->Option<[u16;16]> {
    let row=tables().palettes.iter().find(|p|p.tag==tag)?;
    Some(palette_words(row))
}
/// The two general effects use the generic sprite-tag allocator, not the
/// fixed ObjectEvent table used by FindObjectEventPaletteIndexByTag.
pub fn field_effect_palette(tag:u16)->Option<[u16;16]> {
    Some(palette_words(tables().field_effect_palettes.iter().find(|p|p.tag==tag)?))
}
fn palette_words(row:&Palette)->[u16;16] {
    let raw=include_bytes!("../../../assets/object_palettes.bin");
    std::array::from_fn(|i|u16::from_le_bytes([raw[row.offset+i*2],raw[row.offset+i*2+1]]))
}
/// `resolved` is GetObjectEventGraphicsInfo's already-resolved 0..151 ID.
pub fn graphics_tag(resolved:u8)->Option<u16> {tables().graphics_tags.get(usize::from(resolved)).copied()}

/// Fixed OBJ banks used by UpdateObjectReflectionSprite on the FireRed field.
pub fn reflection_slot(slot:u8)->u8 { tables().reflection_map[usize::from(slot)] }

pub fn reflection_palette(tag:u16,slot:u8)->Option<[u16;16]> {
    let t=tables();
    let paired=match slot {0=>Some(&t.player_pairs),10=>Some(&t.special_pairs),_=>None};
    let tag=if let Some(pairs)=paired {
        pairs.iter().find(|(base,_)|*base==tag)?.1[0]
    } else { *t.tag_sets[0].get(usize::from(reflection_slot(slot)))? };
    raw_palette(tag)
}

pub trait Services {
    fn load_palette(&mut self,offset:usize,colors:&[u16])->Result<(),String>;
    fn apply_global_tint(&mut self,offset:usize,count:usize)->Result<(),String>;
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct State {
    pub tags:[u16;16],pub reserved:u8,pub reflection_type:u8,pub special_tag:u16,
}
impl Default for State {
    fn default()->Self {
        // The original EWRAM/static storage starts at zero. FreeAll, rather
        // than ResetSpriteData, changes these tags to TAG_NONE.
        Self{tags:[0;16],reserved:0,reflection_type:0,special_tag:0}
    }
}
impl State {
    pub fn free_all(&mut self) {self.reserved=0;self.tags=[TAG_NONE;16];}
    pub fn index(&self,tag:u16)->u8 {
        (usize::from(self.reserved)..16).find(|&i|self.tags[i]==tag).map_or(NOT_FOUND,|i|i as u8)
    }
    /// AllocSpritePalette does not check whether this tag is already loaded.
    pub fn alloc(&mut self,tag:u16)->u8 {
        let i=self.index(TAG_NONE);if i!=NOT_FOUND {self.tags[usize::from(i)]=tag;}i
    }
    pub fn tag(&self,slot:u8)->Result<u16,String> {
        self.tags.get(usize::from(slot)).copied().ok_or_else(||"palette slot outside native 16-slot array".into())
    }
    pub fn free(&mut self,tag:u16) {
        let i=self.index(tag);if i!=NOT_FOUND {self.tags[usize::from(i)]=TAG_NONE;}
    }
    pub fn load_sprite_palette(&mut self,tag:u16,colors:&[u16;16],s:&mut impl Services)->Result<u8,String> {
        let existing=self.index(tag);if existing!=NOT_FOUND {return Ok(existing);}
        let i=self.index(TAG_NONE);if i==NOT_FOUND {return Ok(NOT_FOUND);}
        self.tags[usize::from(i)]=tag;
        s.load_palette(256+usize::from(i)*16,colors)?;Ok(i)
    }
    pub fn try_load_object(&mut self,tag:u16,s:&mut impl Services)->Result<u8,String> {
        if self.index(tag)!=NOT_FOUND {return Ok(NOT_FOUND);}
        let colors=raw_palette(tag).ok_or_else(||format!("object palette tag {tag:#06x} has no native palette row"))?;
        self.load_sprite_palette(tag,&colors,s)
    }
    pub fn load_object(&mut self,tag:u16,s:&mut impl Services)->Result<(),String> {
        // Original missing tags index outside the source table (the retail
        // !BUGFIX branch compares an 8-bit index with 0x11ff). It is not a
        // supported safe input domain and is never mapped to an invented row.
        if raw_palette(tag).is_none() {return Err(format!("object palette tag {tag:#06x} has no native palette row"));}
        self.try_load_object(tag,s)?;Ok(())
    }
    pub fn free_and_reserve_objects(&mut self) {self.free_all();self.reserved=12;}
    pub fn patch(&mut self,tag:u16,slot:u8,s:&mut impl Services)->Result<(),String> {
        if slot>=16 {return Err("object palette slot exceeds native OBJ RAM".into());}
        let colors=raw_palette(tag).ok_or_else(||format!("object palette tag {tag:#06x} has no native palette row"))?;
        let offset=256+usize::from(slot)*16;
        s.load_palette(offset,&colors)?;s.apply_global_tint(offset,16)
    }
    pub fn init_objects(&mut self,reflection_type:u8,s:&mut impl Services)->Result<(),String> {
        let tags=*tables().tag_sets.get(usize::from(reflection_type))
            .ok_or("reflection type outside native 4-row table")?;
        self.free_and_reserve_objects();self.special_tag=OBJECT_TAG_NONE;self.reflection_type=reflection_type;
        let count=if reflection_type==1 {6}else {10};
        for (i,tag) in tags.into_iter().take(count).enumerate() {self.patch(tag,i as u8,s)?;}
        if reflection_type==1 {self.reserved=8;}Ok(())
    }
    pub fn player_reflection(&mut self,tag:u16,slot:u8,s:&mut impl Services)->Result<(),String> {
        self.patch(tag,slot,s)?;
        if let Some((_,pair))=tables().player_pairs.iter().find(|(base,_)|*base==tag) {
            let mirror=*tables().reflection_map.get(usize::from(slot)).ok_or("invalid reflection slot")?;
            let reflection=*pair.get(usize::from(self.reflection_type)).ok_or("invalid reflection type")?;
            self.patch(reflection,mirror,s)?;
        }Ok(())
    }
    pub fn special_reflection(&mut self,tag:u16,slot:u8,s:&mut impl Services)->Result<(),String> {
        self.special_tag=tag;self.patch(tag,slot,s)?;
        if let Some((_,pair))=tables().special_pairs.iter().find(|(base,_)|*base==tag) {
            let mirror=*tables().reflection_map.get(usize::from(slot)).ok_or("invalid reflection slot")?;
            let reflection=*pair.get(usize::from(self.reflection_type)).ok_or("invalid reflection type")?;
            self.patch(reflection,mirror,s)?;
        }Ok(())
    }
    pub fn object_tag(&self,slot:u8)->Result<u16,String> {
        let r=usize::from(self.reflection_type);
        if slot<10 {return tables().tag_sets.get(r).map(|row|row[usize::from(slot)]).ok_or_else(||"invalid reflection type".into());}
        match tables().special_pairs.iter().find(|(tag,_)|*tag==self.special_tag) {
            Some((_,pair))=>pair.get(r).copied().ok_or_else(||"invalid reflection type".into()),
            None=>Ok(OBJECT_TAG_NONE),
        }
    }
}

/// Original raw RGB555 TintPalette_GrayScale / TintPalette_SepiaTone.
/// Mode3 requires the actual QuestLog_BackUpPalette owner and is rejected
/// before touching RAM. Unknown modes, like the source default, do nothing.
pub fn apply_global_tint(unfaded:&mut [u16;512],faded:&mut [u16;512],offset:usize,count:usize,mode:u8)->Result<(),String> {
    if mode==3 {return Err("QuestLog_BackUpPalette native RAM owner is not connected".into());}
    if !matches!(mode,1|2) {return Ok(());}
    let end=offset.checked_add(count).filter(|&e|e<=512).ok_or("palette tint outside native 512 colours")?;
    for color in &mut unfaded[offset..end] {
        let r=u32::from(*color&31);let g=u32::from((*color>>5)&31);let b=u32::from((*color>>10)&31);
        // Original Q_8_8 casts truncate: .3=>76, .59=>151, .1133=>29;
        // 1.2=>307, 1.0=>256 and .94=>240 (primary-header binding).
        let gray=(r*76+g*151+b*29)>>8;
        let [r,g,b]=if mode==1 {[gray;3]} else {[(gray*307>>8).min(31),gray,gray*240>>8]};
        *color=(r|g<<5|b<<10) as u16;
    }
    faded[offset..end].copy_from_slice(&unfaded[offset..end]);Ok(())
}

#[cfg(test)]
#[path="../../../../assets/recreation-navel-rock/tests/field_object_palettes_original_001.rs"]
mod original_tests;
