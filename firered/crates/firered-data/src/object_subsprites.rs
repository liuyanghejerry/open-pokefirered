//! Original ObjectEvent subsprite layout, tile offsets and per-piece priority.
use serde::Deserialize;
use crate::{SpriteSheet,vars::VarStore,object_graphics::ObjectGraphics};
use dotzuki_engine::render::Rgba;

include!(concat!(env!("OUT_DIR"), "/static_object_subsprites.rs"));

#[derive(Debug,Clone,Copy,Deserialize,PartialEq,Eq)]
pub struct Part {pub x:i16,pub y:i16,pub width:u16,pub height:u16,pub tile_offset:u16,pub priority:u8}
impl Part {
    /// AddSubspritesToOamBuffer mirrors each OAM rectangle around its parent.
    pub fn offset(self,hflip:bool,vflip:bool)->(i32,i32) {
        (if hflip {-i32::from(self.x)-i32::from(self.width)}else{i32::from(self.x)},
         if vflip {-i32::from(self.y)-i32::from(self.height)}else{i32::from(self.y)})
    }
    /// Pictures preserve the original sequential tile stream. Large objects
    /// cannot be sampled as a single PNG rectangle (SS ANNE is four64x32 pieces).
    pub fn pixel(self,sheet:&SpriteSheet,x:usize,y:usize,hflip:bool,vflip:bool)->Rgba {
        let x=if hflip {usize::from(self.width)-1-x}else{x};
        let y=if vflip {usize::from(self.height)-1-y}else{y};
        let tile=usize::from(self.tile_offset)+(y/8)*(usize::from(self.width)/8)+x/8;
        let columns=sheet.frame_size().0/8;
        sheet.pixel(0,(tile%columns)*8+x%8,(tile/columns)*8+y%8)
    }
}
const fn str_eq_const(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut i = 0;
    while i < ab.len() {
        if ab[i] != bb[i] {
            return false;
        }
        i += 1;
    }
    true
}

const STATIC_SUBSPRITE_GFX_TABLE_IDX: [u8; 152] = {
    let mut out = [0xFFu8; 152];
    let mut i = 0;
    while i < 152 && i < STATIC_SUBSPRITE_GFX.len() {
        if let Some(name) = STATIC_SUBSPRITE_GFX[i] {
            let mut t = 0;
            while t < STATIC_SUBSPRITE_TABLES.len() {
                if str_eq_const(STATIC_SUBSPRITE_TABLES[t].0, name) {
                    out[i] = t as u8;
                    break;
                }
                t += 1;
            }
        }
        i += 1;
    }
    out
};

pub struct ObjectSubsprites {
    graphics: &'static [Option<&'static str>],
    tables: &'static [(&'static str, &'static [&'static [Part]])],
}
impl ObjectSubsprites {
    pub fn shared()->&'static Self {
        static DATA: ObjectSubsprites = ObjectSubsprites {
            graphics: STATIC_SUBSPRITE_GFX,
            tables: STATIC_SUBSPRITE_TABLES,
        };
        &DATA
    }
    pub fn has_tables(&self,graphics:u8,vars:&VarStore)->bool {
        let id=ObjectGraphics::shared().info_id(graphics,vars);
        self.graphics[usize::from(id)].is_some()
    }
    pub fn child_priority(mode:u8,parent:u8,child:u8)->u8 {
        if mode==2 {parent}else{child}
    }
    pub fn parts(&self,graphics:u8,vars:&VarStore,number:u8)->Option<&[Part]> {
        let id=usize::from(ObjectGraphics::shared().info_id(graphics,vars));
        let idx = *STATIC_SUBSPRITE_GFX_TABLE_IDX.get(id)?;
        if idx == 0xFF {
            return None;
        }
        let parts=*self.tables.get(usize::from(idx))?.1.get(usize::from(number))?;
        if parts.is_empty(){None}else{Some(parts)}
    }
    /// Primary OAM geometry is independent of the pic-table storage rectangle.
    pub fn primary(&self,graphics:u8,vars:&VarStore)->Part {
        let graphics_info=ObjectGraphics::shared();let id=graphics_info.info_id(graphics,vars);
        let [width,height]=STATIC_BASE_OAM_DIMS[usize::from(id)];let (corner_w,corner_h)=graphics_info.dimensions(graphics,vars);
        Part {x:-(corner_w as i16/2),y:-(corner_h as i16/2),width,height,tile_offset:0,priority:2}
    }
    pub fn elevation_table(elevation:u8)->u8 {[1,1,1,1,2,1,2,1,2,1,2,1,2,0,0,1][usize::from(elevation&15)]}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_binding_and_table_matches_original_rom_storage() {
        let bank=ObjectSubsprites::shared();let vars=VarStore::new();let mut count=0;
        for row in include_str!("../../../docs/regression-object-subsprites/trace.csv").lines().skip(1) {
            let v:Vec<i32>=row.split(',').map(|s|s.parse().unwrap()).collect();
            let parts=bank.parts(v[0] as u8,&vars,v[1] as u8).unwrap_or(&[]);
            assert_eq!(parts.len(),v[3] as usize,"{row}");
            if v[2]>=0 {let p=parts[v[2] as usize];
                assert_eq!([i32::from(p.x),i32::from(p.y),i32::from(p.width),i32::from(p.height),i32::from(p.tile_offset),i32::from(p.priority)],v[4..],"{row}");
            }
            count+=1;
        }
        assert_eq!(count,1479);assert_eq!(bank.graphics.len(),152);assert_eq!(bank.tables.len(),9);
    }
    #[test]
    fn original_oam_emission_matches_modes_flips_geometry_and_child_priorities() {
        let bank=ObjectSubsprites::shared();let vars=VarStore::new();let mut rows=0;
        let shape_size=|w:u16,h:u16|match (w,h) {
            (8,8)=>(0,0),(16,16)=>(0,1),(32,32)=>(0,2),(64,64)=>(0,3),
            (16,8)=>(1,0),(32,8)=>(1,1),(32,16)=>(1,2),(64,32)=>(1,3),
            (8,16)=>(2,0),(8,32)=>(2,1),(16,32)=>(2,2),(32,64)=>(2,3),_=>panic!("bad OAM size")};
        for row in include_str!("../../../docs/regression-subsprite-mode/trace.csv").lines().skip(1) {
            let v:Vec<u16>=row.split(',').map(|s|s.parse().unwrap()).collect();let mode=v[1] as u8;
            let primary=bank.primary(v[0] as u8,&vars);
            let parts=if mode==0 {None}else{bank.parts(v[0] as u8,&vars,v[2] as u8)};
            assert_eq!(v[6] as usize,parts.map_or(1,|p|p.len()),"{row}");
            let (part,x,y,tile,priority)=if let Some(parts)=parts {
                let p=parts[v[5] as usize];let (dx,dy)=p.offset(v[4]&1!=0,v[4]&2!=0);
                (p,50-i32::from(primary.x)+dx,60-i32::from(primary.y)+dy,
                    123+p.tile_offset,u16::from(ObjectSubsprites::child_priority(mode,v[3] as u8,p.priority)))
            }else{(primary,50,60,123,v[3])};
            let (shape,size)=shape_size(part.width,part.height);
            let expected=[(y as u16&255)|(shape<<14),(x as u16&511)|((v[4]&1)<<12)|((v[4]>>1)<<13)|(size<<14),
                (tile&1023)|(priority<<10)|(7<<12)];
            assert_eq!(expected,v[7..],"{row}");rows+=1;
        }
        assert_eq!(rows,29616);
    }

    #[test]
    fn primary_oam_sizes_match_all_original_graphics_bindings() {
        let bank=ObjectSubsprites::shared();let vars=VarStore::new();let mut count=0;
        for row in include_str!("../../../docs/regression-subsprite-state/primary.csv").lines().skip(1) {
            let v:Vec<u16>=row.split(',').map(|s|s.parse().unwrap()).collect();
            let part=bank.primary(v[0] as u8,&vars);assert_eq!((part.width,part.height),(v[1],v[2]),"{row}");count+=1;
        }
        assert_eq!(count,152);
    }
    #[test]
    fn primary_oam_reconstructs_original_town_map_and_seagallop_pixels() {
        let vars=VarStore::new();let bank=ObjectSubsprites::shared();
        for (graphics,reference) in [(93,include_bytes!("../../../docs/regression-subsprite-state/town_map.rgba").as_slice()),
            (108,include_bytes!("../../../docs/regression-subsprite-state/seagallop.rgba").as_slice())] {
            let part=bank.primary(graphics,&vars);let sheet=crate::object_pictures::ObjectPictures::shared().get(graphics,&vars,0).unwrap();
            assert_ne!(sheet.frame_size(),(part.width as usize,part.height as usize));
            for hflip in [false,true] {for vflip in [false,true] {
                for y in 0..usize::from(part.height) {for x in 0..usize::from(part.width) {
                    let sx=if hflip {usize::from(part.width)-1-x}else{x};let sy=if vflip {usize::from(part.height)-1-y}else{y};
                    let at=(sy*usize::from(part.width)+sx)*4;
                    assert_eq!(part.pixel(sheet,x,y,hflip,vflip),Rgba::new(reference[at],reference[at+1],reference[at+2],reference[at+3]),"gfx={graphics} x={x} y={y} h={hflip} v={vflip}");
                }}
            }}
        }
    }

    #[test]
    fn original_ground_table_writes_preserve_fixed_state_and_mode_bits() {
        use crate::object_events::{ObjectEvent,Flag};
        let mut count=0;
        for row in include_str!("../../../docs/regression-subsprite-state/trace.csv").lines().skip(1) {
            let v:Vec<u8>=row.split(',').map(|s|s.parse().unwrap()).collect();
            let mut event=ObjectEvent::default();
            event.set_elevations((v[3]+5)&15,v[3]).unwrap();
            event.set_flag(Flag::FixedPriority,v[2]!=0);
            let mut table=v[4];let mut oam=v[5];
            if v[0]==0 {
                if let Some((priority,number))=event.update_elevation_and_priority(v[6],v[7]) {
                    assert_eq!(number,ObjectSubsprites::elevation_table(event.elevations().1));
                    table=(table&0xc0)|number;oam=(oam&0xf3)|(priority<<2);
                }
                let (cur,prev)=event.elevations();assert_eq!(cur|(prev<<4),v[8],"{row}");
            } else {
                // The original IsLongGrass was called for all256 behaviors;
                // it returns FALSE, so its table helper preserves all bits.
                assert_eq!(v[8],0x43,"{row}");
            }
            assert_eq!((table,oam),(v[9],v[10]),"{row}");count+=1;
        }
        assert_eq!(count,66048);
    }

    #[test]
    fn ship_tile_chunks_form_the_original_128_by_64_picture_with_all_flips() {
        let vars=VarStore::new();let parts=ObjectSubsprites::shared().parts(151,&vars,1).unwrap();
        let sheet=crate::object_pictures::ObjectPictures::shared().get(151,&vars,0).unwrap();
        assert_eq!(sheet.frame_size(),(64,128),"raw pic-table geometry differs from the compound sprite");
        let reference=include_bytes!("../../../docs/regression-object-subsprites/ss_anne_reference.rgba");
        for hflip in [false,true] {for vflip in [false,true] {
            let min_x=if hflip {-96}else{-32};let min_y=if vflip {-48}else{-16};
            for part in parts {let (dx,dy)=part.offset(hflip,vflip);
                for y in 0..usize::from(part.height) {for x in 0..usize::from(part.width) {
                    let gx=(dx-min_x) as usize+x;let gy=(dy-min_y) as usize+y;
                    let sx=if hflip {127-gx}else{gx};let sy=if vflip {63-gy}else{gy};let o=(sy*128+sx)*4;
                    assert_eq!(part.pixel(sheet,x,y,hflip,vflip),Rgba::new(reference[o],reference[o+1],reference[o+2],reference[o+3]));
                }}
            }
        }}
    }
}
