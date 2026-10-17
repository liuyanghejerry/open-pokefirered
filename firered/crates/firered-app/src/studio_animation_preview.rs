//! Read-only particle preview using the game interpreter and sprite renderer.
use dotzuki_engine::{render::{FrameBuffer,Rgba},render_config::RenderConfig};
use firered_data::move_anims::MoveAnimsDb;
use crate::move_anim::MoveAnim;

pub const PIXELS:usize=240*160*4;
pub(crate) fn prepare(commands:&str,assets:&str)->Result<(MoveAnimsDb,firered_data::studio_graphics::PreviewSprites),String>{
    let library=firered_data::studio_graphics::PreviewSprites::from_json(assets)?;
    if commands.len()>32768{return Err("预览超出长度或帧数限制".into());}
    let rows:Vec<Vec<serde_json::Value>>=serde_json::from_str(commands).map_err(|_|"动画指令格式无效")?;
    if rows.is_empty() || rows.len()>196{return Err("动画步骤数量无效".into());}
    let mut delay=0;
    for row in &rows {
        let valid=match row.first().and_then(|v|v.as_str()) {
            Some("delay") if row.len()==2=>row[1].as_u64().is_some_and(|n|{delay+=n;(1..=600).contains(&n)}),
            Some("waitforvisualfinish"|"end"|"restorebg"|"waitbgfadein")=>row.len()==1,
            Some("changebg"|"fadetobg") if row.len()==2=>row[1].as_u64().is_some_and(|n|n<=255 && firered_data::battle_bg::move_anim_bg(n as u8).is_some()),
            Some("createsprite") if row.len()>=4=>{
                if row[1].as_str()==Some("gSimplePaletteBlendSpriteTemplate") {
                    if row.len()!=9 || row[2].as_u64()!=Some(0) || row[3].as_u64()!=Some(5)
                        || !row[4].as_u64().is_some_and(|n|[1,2,4,8,16,96,127].contains(&n))
                        || !row[5].as_u64().is_some_and(|n|n<=30)
                        || !row[6].as_u64().is_some_and(|n|n<=16)
                        || !row[7].as_u64().is_some_and(|n|n<=16)
                        || !row[8].as_u64().is_some_and(|n|n<=32767) {return Err("变色预览参数无效".into());}
                    let (start,end,interval)=(row[6].as_u64().unwrap(),row[7].as_u64().unwrap(),row[5].as_u64().unwrap());
                    if !(row[4].as_u64()==Some(127)&&start==0&&end==0&&interval==0&&row[8].as_u64()==Some(0)) {
                        delay+=2*(start.abs_diff(end)+2)*(interval+1)+16;
                    }
                    continue;
                }
                if let Some(name)=row[1].as_str().filter(|n|n.starts_with("StudioSprite:")) {
                    let parts:Vec<_>=name.split(':').collect();
                    if parts.len()!=4 || !parts[3].parse::<u32>().ok().is_some_and(|n|(1..=60).contains(&n))
                        || library.particle_frame(parts[1],parts[2],0).is_none()
                        || row.len()!=7 || !row[6].as_u64().is_some_and(|n|(1..=600).contains(&n)) {
                        return Err("自制粒子素材或参数无效".into());
                    }
                }
                let count=match row[1].as_str(){Some("gBasicHitSplatSpriteTemplate")=>8,Some("gLargeFlameScatterSpriteTemplate")=>10,Some("gEyeSparkleSpriteTemplate")=>6,Some(name) if name.starts_with("StudioSprite:")=>7,_=>0};
                row.len()==count && row[2].as_u64().is_some_and(|n|n<=1) && row[3..].iter().all(|v|v.as_i64().is_some_and(|n|(-32768..=32767).contains(&n)))
            },
            _=>false,
        };
        if !valid{return Err("不支持的动画预览指令".into());}
    }
    if delay>3600{return Err("动画总延时过长".into());}
    let db:MoveAnimsDb=serde_json::from_value(serde_json::json!({"moves":{"PREVIEW":{"id":0,"entry":"E"}},"labels":{"E":rows}})).map_err(|_|"动画数据库无效")?;
    Ok((db,library))
}
/// RGBA followed by actual frame (little-endian u32) and completion byte.
/// Only Studio's bounded particle command vocabulary is accepted.
pub fn frame(commands:&str, requested:u32, player:bool)->Result<Vec<u8>,String>{
    frame_with_assets(commands,requested,player,r#"{"tilesets":[]}"#)
}
pub fn frame_with_assets(commands:&str, requested:u32, player:bool,assets:&str)->Result<Vec<u8>,String>{
    frame_in_scene(commands,requested,player,assets,None)
}
pub fn frame_in_scene(commands:&str, requested:u32, player:bool,assets:&str,double_roles:Option<[usize;2]>)->Result<Vec<u8>,String>{
    if double_roles.is_some_and(|roles|roles.iter().any(|&position|position>=4)) {return Err("双打预览位置无效".into());}
    if requested>6000{return Err("预览超出帧数限制".into());}
    let (db,library)=prepare(commands,assets)?;
    let mut anim=MoveAnim::new(&db,"PREVIEW",player,!player,0).ok_or("动画入口不存在")?;
    anim.species=["CHARMANDER".into(),"SQUIRTLE".into()];
    let species=["CHARMANDER","SQUIRTLE","BULBASAUR","PIKACHU"];
    if let Some([attacker,target])=double_roles {
        anim.configure_doubles(attacker,target,species.map(str::to_string)).map_err(str::to_string)?;
    }
    while anim.frame<requested && !anim.is_done(){anim.tick();}
    let palette=anim.script_fade();
    let field=Rgba::rgb(224,240,224);
    let field=palette.map_or(field,|f|crate::fade::blend_rgb_target(field,f.target5(),f.field_coeff()));
    let mut fb=FrameBuffer::new(RenderConfig::new(240,160),field);
    let (background,fade)=anim.bg_state();
    if let Some(bg)=background.filter(|id|*id!=0).and_then(firered_data::battle_bg::move_anim_bg){
        for y in 0..bg.height {for x in 0..bg.width{let i=(y*bg.width+x)*4;
            if bg.pixels[i+3]!=0{let c=Rgba::new(bg.pixels[i],bg.pixels[i+1],bg.pixels[i+2],255);
                fb.set_pixel(x as u32,y as u32,palette.map_or(c,|f|crate::fade::blend_rgb_target(c,f.target5(),f.plates_coeff())));}
        }}
    }
    if fade>0 {for y in 0..112 {for x in 0..240 {if let Some(c)=fb.get_pixel(x,y){
        let darken=|v:u8|(u32::from(v)*(16-fade)/16) as u8;
        fb.set_pixel(x,y,Rgba::new(darken(c.r),darken(c.g),darken(c.b),255));
    }}}}
    let icons=firered_data::IconDb::shared();
    // Doubles has four picture ranks. Merge the particles into the same
    // back-to-front order instead of splitting at the two singles ranks.
    let positions:&[usize]=if double_roles.is_some(){&[3,1,0,2]}else{&[1,0]};
    let ranks = if double_roles.is_some() {[30,40,20,50]} else {[30,40,30,40]};
    let mut sprites:Vec<_> = anim.sprites().iter().collect();
    sprites.sort_by_key(|sprite|std::cmp::Reverse(sprite.rank()));
    let mut particle = 0;
    for &position in positions {
        let picture_rank = ranks[position] | (crate::move_anim::ANIM_OAM_PRIORITY << 8);
        while particle < sprites.len() && sprites[particle].rank() > picture_rank {
            draw_particle(&mut fb,&anim,sprites[particle],&library)?;particle += 1;
        }
        let name=species[position];let own=position%2==0;
        let art=if own{icons.back(name)}else{icons.front(name)};
        let (x,y)=if double_roles.is_some(){
            if own {let (x,y)=firered_data::battle_bg::player_pic_origin_doubles(name,position==2);(x,y-1)}
            else {firered_data::battle_bg::enemy_pic_origin_doubles(name,position==3)}
        }else if own {firered_data::battle_bg::player_pic_origin(name)}else{firered_data::battle_bg::enemy_pic_origin(name)};
        if let Some(art)=art {for sy in 0..64 {for sx in 0..64 {let i=(sy*64+sx)*4;let px=x+sx as i32;let py=y+sy as i32;
            if art[i+3]!=0 && (0..240).contains(&px) && (0..160).contains(&py){let c=Rgba::new(art[i],art[i+1],art[i+2],art[i+3]);
                fb.set_pixel(px as u32,py as u32,palette.map_or(c,|f|crate::fade::blend_rgb_target(c,f.target5(),f.battler_coeff(position))));}
        }}}
    }
    for sprite in &sprites[particle..] {draw_particle(&mut fb,&anim,sprite,&library)?;}
    let mut bytes=fb.data;bytes.extend_from_slice(&anim.frame.to_le_bytes());bytes.push(u8::from(anim.is_done()));Ok(bytes)
}
fn draw_particle(fb:&mut FrameBuffer,anim:&MoveAnim<'_>,sprite:&crate::move_anim::AnimSprite,library:&firered_data::studio_graphics::PreviewSprites)->Result<(),String>{
    let gfx=firered_data::move_anim_gfx::MoveAnimGfx::shared();
        // This native callback owns palette timing, not an image sprite.
        if sprite.template=="gSimplePaletteBlendSpriteTemplate" {return Ok(());}
        if MoveAnim::sprite_hidden(sprite){return Ok(());}
        let side=sprite.anchor_override.unwrap_or(sprite.side);let (ox,oy)=MoveAnim::offset(sprite);
        let x=anim.anchor(side).coord_x()+sprite.x as i32+ox;
        let y=anim.pic_offset_y_side(side)+sprite.y as i32+oy;
        if !(if sprite.template.starts_with("StudioSprite:"){crate::battle::draw_studio_particle(fb,sprite,x,y,Some(library))}else{crate::battle::draw_anim_sprite(fb,gfx,sprite,x,y)}){return Err("粒子缺少实际图像".into());}
    Ok(())
}

#[cfg(test)]
mod tests{
 #[test]fn double_scene_palette_roles_select_only_the_expected_picture(){
  let species=["CHARMANDER","SQUIRTLE","BULBASAUR","PIKACHU"];
  for attacker in 0..4 {for target in 0..4 {
   for (mask,selected) in [(2,attacker),(4,target),(8,attacker^2),(16,target^2)] {
    let commands=serde_json::json!([["createsprite","gSimplePaletteBlendSpriteTemplate",0,5,mask,0,0,16,31],
      ["waitforvisualfinish"],["delay",60],["end"]]).to_string();
    let original=frame_in_scene(&commands,0,true,r#"{"tilesets":[]}"#,Some([attacker,target])).unwrap();
    let tinted=frame_in_scene(&commands,40,true,r#"{"tilesets":[]}"#,Some([attacker,target])).unwrap();
    let name=species[selected];let (x,y)=if selected%2==0 {
      let (x,y)=firered_data::battle_bg::player_pic_origin_doubles(name,selected==2);(x,y-1)
    }else{firered_data::battle_bg::enemy_pic_origin_doubles(name,selected==3)};
    let mut changed=0;
    for (i,(a,b)) in original[..PIXELS].chunks_exact(4).zip(tinted[..PIXELS].chunks_exact(4)).enumerate(){
     if a==b {continue;}changed+=1;
     assert_eq!(b,&[255,0,0,255]);
     assert!((x..x+64).contains(&((i%240)as i32))&&(y..y+64).contains(&((i/240)as i32)));
    }
    assert!(changed>100,"actor {attacker} target {target} mask {mask}");
   }
  }}
  assert!(frame_in_scene(r#"[["end"]]"#,0,true,r#"{"tilesets":[]}"#,Some([4,0])).is_err());
 }

 #[test]fn double_scene_custom_particles_follow_all_four_targets(){
  let assets=serde_json::json!({"tilesets":[{"id":"draft","palette":["#000000","#112233","#ffffff","#ffffff","#ffffff","#ffffff","#ffffff","#ffffff","#ffffff","#ffffff","#ffffff","#ffffff","#ffffff","#ffffff","#ffffff","#ffffff"],"sprites":[{"id":"spark","width":8,"height":8,"frames":[vec![1;64]]}]}]}).to_string();
  let commands=r#"[["createsprite","StudioSprite:draft:spark:4",1,2,0,0,24],["waitforvisualfinish"],["end"]]"#;
  for target in 0..4 {
   let pixels=frame_in_scene(commands,5,true,&assets,Some([3,target])).unwrap();
   assert_eq!(pixels[..PIXELS].chunks_exact(4).filter(|p|p[..3]==[17,34,51]).count(),64);
   let end=frame_in_scene(commands,6000,true,&assets,Some([3,target])).unwrap();assert_eq!(end[PIXELS+4],1);
   let baseline=frame_in_scene(commands,0,true,&assets,Some([3,target])).unwrap();assert!(baseline[..PIXELS]==end[..PIXELS]);
  }
 }
 #[test]fn palette_preview_colors_target_and_restores_both_directions(){
  let commands=r#"[["waitforvisualfinish"],["createsprite","gSimplePaletteBlendSpriteTemplate",0,5,4,0,0,16,31],["waitforvisualfinish"],["delay",24],["waitforvisualfinish"],["createsprite","gSimplePaletteBlendSpriteTemplate",0,5,127,0,0,0,0],["waitforvisualfinish"],["end"]]"#;
  for player in [true,false]{
   let baseline=frame(commands,0,player).unwrap();let mut colored=false;
   for tick in 1..80 {
    let bytes=frame(commands,tick,player).unwrap();
    colored|=bytes[..PIXELS].chunks_exact(4).filter(|p|p[..3]==[255,0,0]).count()>100;
   }
   assert!(colored);
   let end=frame(commands,6000,player).unwrap();assert_eq!(end[PIXELS+4],1);
   assert!(baseline[..PIXELS]==end[..PIXELS]);
  }
  let invalid=commands.replace(",0,0,16,31]",",0,0,17,31]");
  assert!(frame(&invalid,0,true).is_err());
  let repeated=serde_json::json!((0..4).map(|_|serde_json::json!(["createsprite","gSimplePaletteBlendSpriteTemplate",0,5,4,30,0,16,31])).collect::<Vec<_>>()).to_string();
  assert!(frame(&repeated,0,true).is_err());
 }
 use super::*;
 #[test]fn preview_is_deterministic_draws_and_finishes(){
  let commands=r#"[["createsprite","gBasicHitSplatSpriteTemplate",1,2,-8,0,1,2],["waitforvisualfinish"],["end"]]"#;
  let base=frame(commands,0,true).unwrap();let shown=frame(commands,4,true).unwrap();assert_ne!(&base[..PIXELS],&shown[..PIXELS]);assert_eq!(shown,frame(commands,4,true).unwrap());
  assert_ne!(shown,frame(commands,4,false).unwrap());let end=frame(commands,6000,true).unwrap();assert_eq!(end.len(),PIXELS+5);assert_eq!(end[PIXELS+4],1);assert_eq!(&end[..PIXELS],&base[..PIXELS]);
 }
 #[test]fn owned_species_animation_anchors_match_templates_in_singles_and_doubles(){
  use std::sync::Arc;
  let templates=["CHARMANDER","DIGLETT","WEEZING","SNORLAX"].map(str::to_string);
  let aliases=["STUDIO_ANCHOR_A","STUDIO_ANCHOR_B","STUDIO_ANCHOR_C","STUDIO_ANCHOR_D"].map(str::to_string);
  let images=Arc::new(firered_data::studio_graphics::PreviewSprites::from_json(r#"{"tilesets":[]}"#).unwrap());
  let icons=Arc::new(firered_data::IconDb::with_preview(&firered_data::Pokedex::load(),aliases.iter().cloned().zip(templates.iter().cloned()).collect(),images));
  let weak=Arc::downgrade(&icons);
  for doubles in [false,true]{for attacker in 0..if doubles{4}else{2}{for target in 0..if doubles{4}else{2}{
   for name in ["SCRATCH","EMBER","ABSORB"]{
    let player=attacker%2==0;let target_player=target%2==0;
    let mut native=MoveAnim::new(MoveAnimsDb::shared(),name,player,target_player,0).unwrap();
    let mut draft=MoveAnim::new(MoveAnimsDb::shared(),name,player,target_player,0).unwrap();
    draft.preview_icons=Some(icons.clone());
    if doubles{
     native.configure_doubles(attacker,target,templates.clone()).unwrap();
     draft.configure_doubles(attacker,target,aliases.clone()).unwrap();
    }else{native.species=[templates[0].clone(),templates[1].clone()];draft.species=[aliases[0].clone(),aliases[1].clone()];}
    for _ in 0..6000{
     for side in [0,1]{
      assert_eq!(draft.pic_offset_y_side(side),native.pic_offset_y_side(side),"{name} doubles={doubles} attacker={attacker} target={target}");
      assert_eq!(draft.mon_pic_size_side(side),native.mon_pic_size_side(side));
     }
     let signature=|anim:&MoveAnim<'_>|anim.sprites().iter().map(|s|(s.template.clone(),s.x,s.y,MoveAnim::offset(s))).collect::<Vec<_>>();
     assert_eq!(signature(&draft),signature(&native));assert_eq!(draft.is_done(),native.is_done());
     if native.is_done(){break;}native.tick();draft.tick();
    }
    assert!(native.is_done());assert!(draft.is_done());
    if !doubles{assert_eq!(draft.species,[aliases[0].clone(),aliases[1].clone()]);}
   }
  }}}
  drop(icons);assert!(weak.upgrade().is_none());
 }
 #[test]fn owned_database_preserves_native_calls_returns_and_fallthrough(){
  let native=MoveAnimsDb::shared();
  for name in ["EMBER","ABSORB","THUNDERBOLT"]{
   let owned=std::sync::Arc::new(serde_json::from_str::<MoveAnimsDb>(include_str!("../../../assets/move_anims.json")).unwrap());let weak=std::sync::Arc::downgrade(&owned);
   let mut a=MoveAnim::new(native,name,true,false,0).unwrap();let mut b=MoveAnim::from_owned(owned,name,true,false,0).unwrap();
   for _ in 0..6000{
    assert_eq!(a.is_done(),b.is_done());assert_eq!(a.frame,b.frame);assert_eq!(a.bg_state(),b.bg_state());
    let signature=|anim:&MoveAnim<'_>|anim.sprites().iter().map(|s|(s.template.clone(),s.x,s.y,MoveAnim::offset(s))).collect::<Vec<_>>();
    assert_eq!(signature(&a),signature(&b));if a.is_done(){break;}a.tick();b.tick();
   }
   assert!(a.is_done());assert!(b.is_done());drop(b);assert!(weak.upgrade().is_none());
  }
 }
 #[test]fn unsaved_custom_frames_loop_without_touching_registered_graphics(){
  let commands=r#"[["createsprite","StudioSprite:draft-only:spark:4",1,2,30,40,16],["waitforvisualfinish"],["end"]]"#;
  let mut palette=vec!["#000000";16];palette[1]="#112233";palette[2]="#abcdef";
  let mut first=vec![1;64];first[0]=0;let mut second=vec![2;64];second[0]=0;
  let assets=serde_json::json!({"tilesets":[{"id":"draft-only","palette":palette,"sprites":[{"id":"spark","width":8,"height":8,"frames":[first,second]}]}]}).to_string();
  let count=|image:&Vec<u8>,color:[u8;4]|image[..PIXELS].chunks_exact(4).filter(|p|*p==color).count();
  let a=frame_with_assets(commands,1,true,&assets).unwrap();assert_eq!(count(&a,[17,34,51,255]),63);
  let b=frame_with_assets(commands,5,true,&assets).unwrap();assert_eq!(count(&b,[171,205,239,255]),63);
  assert_eq!(frame_with_assets(commands,9,true,&assets).unwrap()[..PIXELS],a[..PIXELS]);
  let changed=assets.replace("#112233","#992244");assert_ne!(frame_with_assets(commands,1,true,&changed).unwrap(),a);
  assert!(frame(commands,0,true).is_err(),"missing draft must not silently use stale art");
  assert!(firered_data::studio_graphics::particle_frame("draft-only","spark",0).is_none());
  let end=frame_with_assets(commands,6000,true,&assets).unwrap();assert_eq!(end[PIXELS+4],1);assert_eq!(count(&end,[17,34,51,255]),0);
 }
 #[test]fn background_fade_and_restore_keep_the_example_scene(){
  let commands=r#"[["fadetobg",3],["waitbgfadein"],["delay",20],["waitforvisualfinish"],["changebg",0],["end"]]"#;
  let baseline=frame(commands,0,true).unwrap();let stable=frame(commands,40,true).unwrap();let dark=frame(commands,18,true).unwrap();
  assert_ne!(&baseline[..PIXELS],&stable[..PIXELS]);assert_ne!(&dark[..PIXELS],&stable[..PIXELS]);
  let bg=firered_data::battle_bg::move_anim_bg(3).unwrap();assert_eq!(&stable[..4],&bg.pixels[..4]);
  assert_eq!(&baseline[112*240*4..PIXELS],&stable[112*240*4..PIXELS]);
  let end=frame(commands,6000,true).unwrap();assert_eq!(end[PIXELS+4],1);assert_eq!(&end[..PIXELS],&baseline[..PIXELS]);
  assert!(frame(r#"[["changebg",255],["end"]]"#,1,true).is_err());
 }
 #[test]fn preview_rejects_unbounded_or_unknown_commands(){for commands in [r#"[["goto","E"]]"#,r#"[["delay",0]]"#,r#"[["createsprite","unknown",0,0]]"#,"[]"] {assert!(frame(commands,0,true).is_err());}assert!(frame(r#"[["end"]]"#,6001,true).is_err());}
}
