//! Trainer-card resource overrides, preserving native packed tile numbering.
use crate::{studio_ui_tiles as ui,trainer_card_gen as native};
fn slot(stars:usize)->&'static str{["trainer_card_0","trainer_card_1","trainer_card_2","trainer_card_3","trainer_card_4"][stars.min(4)]}
pub fn tiles(stars:usize)->&'static [u8]{ui::packed(slot(stars)).map(|b|&b[..6144]).unwrap_or(native::CARD_TILES)}
pub fn badges(stars:usize)->&'static [u8]{ui::packed(slot(stars)).map(|b|&b[6144..]).unwrap_or(native::CARD_BADGES)}
pub fn front(stars:usize)->&'static [u8]{ui::layout(slot(stars),"front").unwrap_or(native::CARD_FRONT)}
pub fn background(stars:usize)->&'static [u8]{ui::layout(slot(stars),"bg").unwrap_or(native::CARD_BG)}
pub fn palette(stars:usize,female:bool)->[[u8;3];96]{
 let mut result=[[0;3];96];
 if let Some(pal)=ui::palette(slot(stars)){
  for (i,color) in result.iter_mut().enumerate(){let source=if female&&(16..32).contains(&i){80+i-16}else{i};color.copy_from_slice(&pal[source*4..source*4+3]);}
 }else{
  result[..48].copy_from_slice(&native::CARD_PALETTES[stars.min(4)*48..stars.min(4)*48+48]);
  result[80..96].copy_from_slice(&native::CARD_PALETTES[240..256]);
  if female{result[16..32].copy_from_slice(&native::CARD_PALETTES[240..256]);}
  for i in 0..16{result[48+i].copy_from_slice(&native::CARD_BADGES_PAL[i*3..i*3+3]);result[64+i].copy_from_slice(&native::CARD_STAR_PAL[i*3..i*3+3]);}
 }result
}
