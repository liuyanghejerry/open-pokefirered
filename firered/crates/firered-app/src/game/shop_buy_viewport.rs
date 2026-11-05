//! shop.c BuyMenuDrawMapView: a snapshot of BG tilemaps and independently
//! created SpriteCallbackDummy objects, not the field camera/sprite renderer.
use super::*;
use firered_data::object_animation::{ObjectAnimation,ObjectAnimations};
use firered_data::object_graphics::ObjectGraphics;
use firered_data::object_subsprites::{ObjectSubsprites};
use firered_data::vars::VarStore;

struct ViewObject { slot:usize, graphics:u8, center:(i32,i32), animation:ObjectAnimation }
pub(super) struct BuyViewport {
    origin:(i32,i32), backgrounds:Vec<Rgba>, priorities:Vec<u8>, objects:Vec<ViewObject>,
    cpu:Vec<u8>, visible:Option<Vec<u8>>, generation:u64, published:u64,
    cpu_objects:Vec<bool>, visible_objects:Vec<bool>,
}
fn rgba_word(v:u16)->Rgba {
    let c=|v:u16|((v&31)<<3|((v&31)>>2)) as u8;
    Rgba::rgb(c(v),c(v>>5),c(v>>10))
}
fn palette(game:&FireRedGame,bank:u8,index:u8)->Rgba {
    if bank==6||bank==11 {
        let bytes=include_bytes!("../../../../assets/shop_buy_native/frame.gbapal");
        let at=usize::from(bank==6)*32+usize::from(index)*2;
        rgba_word(u16::from_le_bytes([bytes[at],bytes[at+1]]))
    } else {game.map.palette(bank)[usize::from(index)]}
}
fn animation_number(dir:Direction)->u8 {
    match dir {Direction::Down=>0,Direction::Up=>1,Direction::Left=>2,Direction::Right=>3}
}
/// BuyMenuDrawMapMetatile, which leaves BG3 empty for NORMAL. Unlike the
/// ordinary field renderer it must not insert the field's 0x3014 BG3 tile.
fn planes(kind:LayerType,entries:&[u16;8])->[Option<[u16;4]>;3] {
    let lo=[entries[0],entries[1],entries[2],entries[3]];
    let hi=[entries[4],entries[5],entries[6],entries[7]];
    match kind {LayerType::Normal=>[Some(hi),Some(lo),None],
        LayerType::Covered=>[None,Some(hi),Some(lo)],LayerType::Split=>[Some(hi),None,Some(lo)]}
}
fn object_center(x:i32,y:i32,height:u16)->(i32,i32) {(x*16-8,y*16+48-i32::from(height)/2)}
fn collect_positions(front:(i32,i32),elevation:u8,positions:&[Option<((i32,i32),u8)>;16])->Vec<(usize,i32,i32)> {
    let mut selected=Vec::new();
    for y in 0..5 {for x in 0..7 {
        let want=(front.0-3+x,front.1-2+y);
        if let Some(slot)=positions.iter().position(|p|p.is_some_and(|(p,z)|p==want&&(z==0||elevation==0||z==elevation))) {
            selected.push((slot,x,y));
        }
    }}
    selected
}
fn map_base(x:i32,y:i32)->usize {(x*2+y*64+64) as usize}
impl BuyViewport {
    pub(super) fn new(game:&FireRedGame)->Result<Self,String> {
        let player=game.object_slot_for(ObjectSlotOwner::Player)
            .map(|s|firered_data::object_coordinates::ObjectCoordinates::port(game.object_coordinates[s].current))
            .unwrap_or_else(||game.saved_player_position());
        let d=direction_delta(game.actor.facing());let front=(player.0+i32::from(d.0),player.1+i32::from(d.1));
        let origin=(front.0-2,front.1-3);
        let mut result=Self {origin,backgrounds:vec![Rgba::BLACK;240*160],priorities:vec![4;240*160],objects:vec![],
            cpu:vec![],visible:None,generation:0,published:0,cpu_objects:vec![false;240*160],visible_objects:vec![false;240*160]};
        for y in 0..10 {for x in 0..5 {
            let (map,mx,my)=game.tile_source(origin.0+x,origin.1+y);
            let Some(tile)=game.map.metatile(GameMap::block_metatile_id(map.block_at(mx,my))) else {continue;};
            for (bg,entries) in planes(tile.layer,&tile.entries).into_iter().enumerate() {
                let Some(entries)=entries else {continue;};
                for (q,entry) in entries.into_iter().enumerate() {
                    let e=TileEntry::decode(entry);let Some(pixels)=game.map.tile(e.tile) else {continue;};
                    for py in 0..8usize {for px in 0..8usize {
                        let base=map_base(x,y);
                        let sx=(base%32) as i32*8+(q%2) as i32*8+px as i32;
                        // Original offset y*64+64 is TWO tilemap rows (16px).
                        let sy=(base/32) as i32*8+(q/2) as i32*8+py as i32;
                        if !(0..160).contains(&sy) {continue;}
                        let ci=pixels[(if e.vflip {7-py}else{py})*8+if e.hflip {7-px}else{px}];
                        if ci==0 {continue;}
                        let at=(sy*240+sx) as usize;
                        if bg as u8+1<result.priorities[at] {
                            result.backgrounds[at]=palette(game,e.pal,ci);result.priorities[at]=bg as u8+1;
                        }
                    }}
                }
            }
        }}
        let elevation=game.object_elevation(ObjectSlotOwner::Player).map_or(0,|e|e.current);
        let graphics=ObjectGraphics::shared();
        let positions=std::array::from_fn(|slot| {
            let owner=game.object_slots[slot]?;
            if !game.object_slot_active(Some(owner)) {return None;}
            Some((firered_data::object_coordinates::ObjectCoordinates::port(game.object_coordinates[slot].current),
                game.object_elevation(owner).map_or(0,|e|e.current)))
        });
        for (slot,x,y) in collect_positions(front,elevation,&positions) {
            let owner=game.object_slots[slot].unwrap();
            let (id,dir)=match owner {
                ObjectSlotOwner::Player=>(game.player_graphics_id(),game.actor.facing()),
                ObjectSlotOwner::Npc(i)=>{
                    let n=&game.npcs[i];let id=n.graphics_id.or_else(||graphics.num(&format!("OBJ_EVENT_GFX_{}",n.sprite_name.to_uppercase())))
                        .ok_or_else(||format!("shop viewport unknown object graphics {}",n.sprite_name))?;
                    (id,n.facing)
                }
                ObjectSlotOwner::Camera(i)=>(graphics.num("OBJ_EVENT_GFX_YOUNGSTER").unwrap(),game.camera_events[i].facing),
            };
            let id=graphics.info_id(id,&game.vars);let (_,height)=graphics.dimensions(id,&game.vars);
            let mut animation=ObjectAnimation::default();animation.start(animation_number(dir));
            result.objects.push(ViewObject {slot,graphics:id,center:object_center(x,y,height),animation});
        }
        result.update()?;Ok(result)
    }
    pub(super) fn update(&mut self)->Result<(),String> {
        let vars=VarStore::new();let tables=ObjectAnimations::shared();
        for object in &mut self.objects {
            let program=tables.program(tables.table_for_graphics(object.graphics,&vars),object.animation.number)
                .map_err(|e|format!("shop viewport graphics{} animation{}: {e:?}",object.graphics,object.animation.number))?;
            object.animation.advance(program,false).map_err(|e|format!("shop viewport animation: {e:?}"))?;
        }
        self.compose(&vars)?;self.generation+=1;Ok(())
    }
    fn compose(&mut self,vars:&VarStore)->Result<(),String> {
        self.cpu=self.backgrounds.iter().flat_map(|c|[c.r,c.g,c.b,c.a]).collect();
        self.cpu_objects.fill(false);
        let subs=ObjectSubsprites::shared();let pictures=firered_data::object_pictures::ObjectPictures::shared();
        let mut order:Vec<_>=(0..self.objects.len()).collect();
        // All created objects have priority2/subpriority2. SortSprites puts
        // larger signed OAM Y first, retaining creation order on equal Y.
        order.sort_by_key(|&i|{
            let o=&self.objects[i];let p=subs.primary(o.graphics,vars);
            let y=(o.center.1-i32::from(p.height)/2)&255;let y=if y>=160 {y-256}else{y};
            (-y,i)
        });
        let mut occupied=vec![false;240*160];
        for i in order {
            let o=&self.objects[i];let a=o.animation;
            let picture=pictures.get(o.graphics,vars,a.image).ok_or_else(||format!("shop viewport graphics{} image{}",o.graphics,a.image))?;
            let mut primary=subs.primary(o.graphics,vars);
            // CreateSprite uses the template OAM size for centerToCorner;
            // it does not apply ObjectEvent's graphics-info corner override.
            primary.x=-(primary.width as i16/2);primary.y=-(primary.height as i16/2);
            let primary_parts=[primary];
            let parts=subs.parts(o.graphics,vars,0).unwrap_or(&primary_parts);
            for &part in parts {
                let (dx,dy)=part.offset(a.h_flip,a.v_flip);
                let x=(o.center.0+dx)&511;let x=if x>=256 {x-512}else{x};
                let y=(o.center.1+dy)&255;let y=if y>=160 {y-256}else{y};
                for py in 0..usize::from(part.height) {for px in 0..usize::from(part.width) {
                    let (sx,sy)=(x+px as i32,y+py as i32);
                    if !(0..240).contains(&sx)||!(0..160).contains(&sy) {continue;}
                    let c=part.pixel(picture,px,py,a.h_flip,a.v_flip);if c.a==0 {continue;}
                    let at=(sy*240+sx) as usize;if occupied[at] {continue;}occupied[at]=true;
                    if self.priorities[at]>=2 {
                        self.cpu[at*4..at*4+4].copy_from_slice(&[c.r,c.g,c.b,c.a]);
                        self.cpu_objects[at]=true;
                    }
                }}
            }
        }
        Ok(())
    }
    pub(super) fn vblank(&mut self) {
        self.visible=Some(self.cpu.clone());self.visible_objects.clone_from(&self.cpu_objects);self.published=self.generation;
    }
    pub(super) fn draw_faded(&self,fb:&mut FrameBuffer,coefficients:(u8,u8)) {
        self.draw(fb);
        if coefficients!=(0,0) {shop_video::fade_field(fb,&self.visible_objects,coefficients);}
    }
    pub(super) fn draw(&self,fb:&mut FrameBuffer) {
        if let Some(pixels)=&self.visible {fb.data.copy_from_slice(pixels);}else{fb.clear(Rgba::BLACK);}
    }
    pub(super) fn debug(&self)->serde_json::Value {
        serde_json::json!({"origin":self.origin,"generation":self.generation,"published":self.published,"visible":self.visible.is_some(),
            "objects":self.objects.iter().map(|o|serde_json::json!({"slot":o.slot,"graphics":o.graphics,"center":o.center,
                "animation":o.animation.number,"image":o.animation.image,"hflip":o.animation.h_flip})).collect::<Vec<_>>()})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shop_viewport_all_three_original_c_bg_tilemaps_and_object_creation_calls() {
        let maps=include_bytes!("../../../../assets/shop_viewport_native/maps.bin");
        let objects=include_bytes!("../../../../assets/shop_viewport_native/objects.bin");
        assert_eq!(maps.len(),32*3*1024*2);assert_eq!(objects.len(),32*(2+16*9));
        for n in 0..32i32 {
            let front=(10+n%4,15+n/4);let origin=(front.0-2,front.1-3);
            let mut actual=vec![0u16;3*1024];
            for y in 0..10 {for x in 0..5 {
                let id=((origin.0+x)+5*(origin.1+y))&1023;
                let entries=std::array::from_fn(|q|(id*8+q as i32+1) as u16);
                let kind=match id%3 {0=>LayerType::Normal,1=>LayerType::Covered,_=>LayerType::Split};
                for (bg,plane) in planes(kind,&entries).into_iter().enumerate() {
                    if let Some(p)=plane {
                        let base=bg*1024+map_base(x,y);
                        for (q,entry) in p.into_iter().enumerate(){actual[base+(q/2)*32+q%2]=entry;}
                    }
                }
            }}
            let expected=&maps[n as usize*3*1024*2..(n as usize+1)*3*1024*2];
            for (a,e) in actual.iter().zip(expected.chunks_exact(2)){assert_eq!(*a,u16::from_le_bytes([e[0],e[1]]),"map case {n}");}
            let samples=std::array::from_fn(|i|{
                if (i+n as usize)%5==0 {return None;}
                let slot=if i==15 {0}else{i} as i32;
                Some(((front.0-3+slot%7,front.1-2+slot/7),((i+n as usize)%3) as u8))
            });
            let selection=collect_positions(front,(n%3) as u8,&samples);
            let records=&objects[n as usize*(2+16*9)..(n as usize+1)*(2+16*9)];
            assert_eq!(records[0],n as u8);assert_eq!(selection.len(),usize::from(records[1]));
            for ((slot,x,y),row) in selection.into_iter().zip(records[2..].chunks_exact(9)) {
                assert_eq!(slot,usize::from(row[0]));assert_eq!(row[1],2,"all dummy objects use subpriority2");
                let dir=match (slot+n as usize)%5 {1=>Direction::Down,2=>Direction::Up,3=>Direction::Left,_=>Direction::Right};
                assert_eq!(animation_number(dir),row[2]);
                assert_eq!(object_center(x,y,(16+(slot%3)*16) as u16),
                    (i32::from(i16::from_le_bytes([row[3],row[4]])),i32::from(i16::from_le_bytes([row[5],row[6]]))));
            }
        }
    }
    #[test]
    fn shop_viewport_owns_map_and_facing_copies_and_publishes_only_on_vblank() {
        let mut game=FireRedGame::new("CeruleanCity_Mart").unwrap();
        game.teleport(2,5);game.set_player_facing(Direction::Up);
        let mut view=BuyViewport::new(&game).unwrap();
        assert_eq!(view.origin,(0,1));assert!(view.visible.is_none());
        let player_slot=game.object_slot_for(ObjectSlotOwner::Player).unwrap();
        let player=view.objects.iter().find(|o|o.slot==player_slot).unwrap();
        assert_eq!(player.center,(40,80));assert_eq!(player.animation.number,1);
        assert!(view.backgrounds.iter().enumerate().any(|(i,c)|i%240<80&&i/240>32&&*c!=Rgba::BLACK),"real map occupies the left strip");
        view.vblank();let old=view.visible.clone();
        game.teleport(4,7);game.set_player_facing(Direction::Down);
        for n in &mut game.npcs {n.active=false;}
        view.backgrounds[70*240+8]=Rgba::rgb(255,0,0);view.update().unwrap();
        assert_eq!(view.visible,old,"CPU redraw must not leak before VBlank");
        assert_eq!(view.objects.iter().find(|o|o.slot==player_slot).unwrap().center,(40,80));
        assert_eq!(view.objects.iter().find(|o|o.slot==player_slot).unwrap().animation.number,1);
        view.vblank();assert_ne!(view.visible,old);assert_eq!(view.published,view.generation);
    }
}
