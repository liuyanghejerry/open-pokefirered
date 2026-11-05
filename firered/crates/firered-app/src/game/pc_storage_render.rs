//! Storage object composition and palette blending.
use super::*;

/// The storage OBJ and party-BG1 passes used by PcMenu::draw. SHIFT supplies
/// two physical sprite views so timer16 can exchange art before data commits.
#[cfg(test)]
pub(super) fn draw_pc_storage_objects(
    fb: &mut FrameBuffer,
    storage: &crate::storage_core::StorageRuntime,
    party: &[firered_data::Mon],
    boxes: &[firered_data::save::PcBox],
    boxidx: usize,
    icons: &firered_data::IconDb,
) {
    draw_pc_storage_objects_with_interface(fb, storage, party, boxes, boxidx, icons, false);
}

/// Shared OBJ compositor. The independent SHIFT actor-layer reference omits
/// the static interface/title/arrows; the live storage screen includes them.

/// Original ST_OAM_OBJ_BLEND with BLDALPHA(7,11), in RGB5 arithmetic.
pub(super) fn blit_pc_semitransparent_icon(fb: &mut FrameBuffer, art: &[u8], w: usize, h: usize,
                               x: i32, y: i32, underlay: &FrameBuffer) {
    for dy in 0..h { for dx in 0..w {
        let at=(dy*w+dx)*4;
        if art[at+3]==0 { continue; }
        let (px,py)=(x+dx as i32,y+dy as i32);
        if !(0..240).contains(&px) || !(0..160).contains(&py) { continue; }
        let bg=underlay.get_pixel(px as u32,py as u32).unwrap();
        let channel=|src:u8,dst:u8| {
            let c=((u16::from(src>>3)*7+u16::from(dst>>3)*11)>>4).min(31) as u8;
            (c<<3)|(c>>2)
        };
        fb.set_pixel(px as u32,py as u32,Rgba::rgb(channel(art[at],bg.r),
            channel(art[at+1],bg.g),channel(art[at+2],bg.b)));
    }}
}
pub(super) fn draw_pc_storage_objects_with_interface(
    fb: &mut FrameBuffer,
    storage: &crate::storage_core::StorageRuntime,
    party: &[firered_data::Mon],
    boxes: &[firered_data::save::PcBox],
    boxidx: usize,
    icons: &firered_data::IconDb,
    include_interface: bool,
) {
    use firered_data::mon_markings as pc_art;
    use crate::mon_markings::blit_flipped;
    let item_palette = storage.source_palette_active().then(|| {
        let (bg, obj) = storage.item_palette_coefficients();
        crate::storage_item_palette::StorageItemPalette { bg, obj }
    });
    let Some(current_box)=boxes.get(boxidx) else {return;};
    // Original OBJ ordering. Priority2 sits below the party
    // BG1 plane; party/hand priority1 and display priority0
    // sit above it. Equal priorities sort on physical y.
    let mut objects:Vec<(u8,u8,i32,&[u8],usize,usize,i32,i32,bool,Option<(i16,i16)>,bool,Option<&crate::storage_item_icons::ItemIcon>)>=Vec::new();
    use crate::storage_release::ReleaseOrigin;
    let affine_for = |origin| match storage.release_affine(origin) {
        Some((_,_,true)) => None,
        Some((pa,pd,false)) => Some(Some((pa,pd))),
        None => Some(None),
    };
    let cursor=storage.cursor();
    let (cx,cy)=cursor.coords();
    let cx=i32::from(cx);let cy=i32::from(cy);
    if !cursor.shadow_hidden() {
        objects.push((cursor.shadow_priority(),cursor.shadow_subpriority(),cy+12,
            // ToggleCursorMultiMoveMode changes only the cursor palette;
            // the shadow keeps PALTAG_MISC_2 through both cursor colors.
            pc_art::hand_shadow(false),16,16,cx-8,cy+12,false,None,false,None));
    }
    let mon_icon=|mon:&firered_data::Mon| {
        if mon.is_egg || mon.is_bad_egg {firered_data::IconDb::egg_icon()}
        else {icons.icon_for(&mon.species,mon.personality)}
    };
    // ShiftMons swaps physical Sprite pointers at timer16,
    // one task callback before the Mon owners are committed.
    // Its render views retain each icon's identity and OAM
    // order through that frame instead of reading held data.
    let shift=storage.shift_icons(party,boxes,boxidx);
    let scrolling_icons = storage.graphics().and_then(|graphics| graphics.box_icon_views(boxes));
    if let Some(views) = scrolling_icons {
        for view in views {
            if storage.group().is_some_and(|g|
                g.suppress_box_icon(usize::from(view.boxid), usize::from(view.slot))) {
                continue;
            }
            if let Some(art) = mon_icon(view.mon) {
                let Some(affine) = affine_for(ReleaseOrigin::Box(view.boxid,view.slot)) else {continue;};
                let (x,y)=(view.center.0-16,view.center.1-16);
                objects.push((view.priority,view.subpriority,y,art,32,32,x,y,false,affine,
                    storage.is_item_mode() && view.mon.held_item.is_none(),None));
            }
        }
    } else { for (slot,mon) in current_box.occupied_slots() {
        if storage.group().is_some_and(|g| g.suppress_box_icon(boxidx, slot)) {
            continue;
        }
        if shift.as_ref().is_some_and(|motion|
            motion.area==crate::storage_cursor::Area::Box && usize::from(motion.slot)==slot) {
            continue;
        }
        if let Some(art)=mon_icon(mon) {
            let Some(affine) = affine_for(ReleaseOrigin::Box(boxidx as u8,slot as u8)) else {continue;};
            let x=84+(slot%6) as i32*24;let y=28+(slot/6) as i32*24;
            objects.push((2,19-(slot%6) as u8,y,art,32,32,x,y,false,affine,
                storage.is_item_mode() && mon.held_item.is_none(),None));
        }
    }}
    if include_interface {
        if let Some(graphics) = storage.graphics() {
            for view in graphics.sprite_views() {
                objects.push((view.priority,view.subpriority,view.top,view.pixels,
                              view.w,view.h,view.left,view.top,view.yflip,None,false,None));
            }
        }
    }
    let party_offset=(20-i32::from(storage.party_steps()))*8;
    if storage.party_steps()!=0 {for slot in 0..6usize {
        if shift.as_ref().is_some_and(|motion|
            motion.area==crate::storage_cursor::Area::Party && usize::from(motion.slot)==slot) {
            continue;
        }
        if let Some(mon)=storage.party_mon(party,slot) {if let Some(art)=mon_icon(mon) {
            let Some(affine) = affine_for(ReleaseOrigin::Party(slot as u8)) else {continue;};
            let (center_x,center_y)=storage.party_icon_center(slot);
            let x=center_x-16;
            let moved_center=center_y-party_offset;
            // MovePartySprites uses an unsigned center check;
            // negative centers remain invisible.
            if (0..=192).contains(&moved_center) {
                let y=moved_center-16;
                objects.push((1,12,y,art,32,32,x,y,false,affine,
                    storage.is_item_mode() && mon.held_item.is_none(),None));
            }
        }}
    }}
    if let Some(motion)=shift.as_ref() {
        for view in [&motion.placed,&motion.held] {
            if let Some(art)=mon_icon(view.mon) {
                let (center_x,center_y)=view.center;
                let (x,y)=(center_x-16,center_y-16);
                objects.push((view.priority,view.subpriority,y,art,32,32,x,y,false,None,false,None));
            }
        }
    } else if let Some(held)=storage.held() {if let Some(art)=mon_icon(held) {
        if let Some(affine) = affine_for(ReleaseOrigin::Held) {
            let (center_x,center_y)=storage.held_icon_center();
            let (x,y)=(center_x-16,center_y-16);
            objects.push((storage.held_priority(),storage.held_subpriority(),y,art,32,32,x,y,false,affine,false,None));
        }
    }}
    let hand_y=cy+i32::from(storage.hand_y2())-16;
    objects.push((cursor.priority(),6,hand_y,pc_art::hand(storage.hand_frame(),storage.quick_mode()),
                  32,32,cx-16,hand_y,cursor.yflip(),None,false,None));
    if let Some(items) = storage.items() {
        for icon in items.icons().iter().filter(|i| i.active && !i.invisible) {
            let (x,y)=(i32::from(icon.x)+i32::from(icon.x2)-16,
                       i32::from(icon.y)+i32::from(icon.y2)-16);
            objects.push((icon.priority,icon.subpriority,y,&[],32,32,x,y,false,None,false,Some(icon)));
        }
    }
    // A semi-transparent OBJ blends with a lower BG/backdrop, never another
    // OBJ. Retain that BG plane instead of blending a previously drawn icon.
    if let Some(palette) = item_palette { palette.fade_bg_in_place(fb); }
    let underlay2 = storage.source_palette_active().then(|| fb.clone());
    let underlay1 = underlay2.as_ref().map(|base| {
        let mut bg=base.clone();
        let mut layer = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));
        layer.clear(Rgba::new(0,0,0,0));
        if include_interface { if let Some(graphics)=storage.graphics() { graphics.draw_base_bg1(&mut layer); } }
        crate::storage_action_menu::draw_party_overlay(&mut layer,storage.party_occupancy(party),storage.party_steps());
        item_palette.unwrap().paint_bg_layer(&mut bg, &layer);
        bg
    });
    objects.sort_by(|a,b|b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)));
    for &(priority,_,_,art,w,h,x,y,flip,affine,blend,item) in &objects {if priority>=2 {
        if let Some(palette) = item_palette {
            let lower = underlay2.as_ref().unwrap();
            if let Some(icon) = item {
                palette.blit_obj_sampled(fb,(x+16,y+16),|dx,dy| icon.sample(dx,dy),false,lower);
            } else { palette.blit_obj(fb,art,w,h,x,y,flip,blend,lower); }
        } else if let Some(icon) = item { icon.draw(fb); }
        else if blend { blit_pc_semitransparent_icon(fb,art,w,h,x,y,underlay2.as_ref().unwrap()); }
        else if let Some((pa,pd)) = affine {
            crate::storage_release_render::draw_affine_icon(fb,art,(x+16,y+16),pa,pd);
        } else { blit_flipped(fb,art,w,h,x,y,flip); }
    }}
    if let Some(palette) = item_palette {
        let mut layer = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));
        layer.clear(Rgba::new(0,0,0,0));
        if include_interface { if let Some(graphics) = storage.graphics() { graphics.draw_base_bg1(&mut layer); } }
        crate::storage_action_menu::draw_party_overlay(&mut layer,storage.party_occupancy(party),storage.party_steps());
        palette.paint_bg_layer(fb,&layer);
    } else {
    if include_interface {
        if let Some(graphics) = storage.graphics() {
            graphics.draw_base_bg1(fb);
        }
    }
    crate::storage_action_menu::draw_party_overlay(fb,storage.party_occupancy(party),storage.party_steps());
    }
    for &(priority,_,_,art,w,h,x,y,flip,affine,blend,item) in &objects {if priority==1 {
        if let Some(palette) = item_palette {
            let lower = underlay1.as_ref().unwrap();
            if let Some(icon) = item {
                palette.blit_obj_sampled(fb,(x+16,y+16),|dx,dy| icon.sample(dx,dy),false,lower);
            } else { palette.blit_obj(fb,art,w,h,x,y,flip,blend,lower); }
        } else if let Some(icon) = item { icon.draw(fb); }
        else if blend { blit_pc_semitransparent_icon(fb,art,w,h,x,y,underlay1.as_ref().unwrap()); }
        else if let Some((pa,pd)) = affine {
            crate::storage_release_render::draw_affine_icon(fb,art,(x+16,y+16),pa,pd);
        } else { blit_flipped(fb,art,w,h,x,y,flip); }
    }}
    if include_interface {
        if let Some(group) = storage.group() {
            group.draw_bg0(fb);
        }
    }
    for &(priority,_,_,art,w,h,x,y,flip,affine,blend,item) in &objects {if priority==0 {
        if let Some(palette) = item_palette {
            let lower = underlay1.as_ref().unwrap();
            if let Some(icon) = item {
                palette.blit_obj_sampled(fb,(x+16,y+16),|dx,dy| icon.sample(dx,dy),false,lower);
            } else { palette.blit_obj(fb,art,w,h,x,y,flip,blend,lower); }
        } else if let Some(icon) = item { icon.draw(fb); }
        else if blend { blit_pc_semitransparent_icon(fb,art,w,h,x,y,underlay1.as_ref().unwrap()); }
        else if let Some((pa,pd)) = affine {
            crate::storage_release_render::draw_affine_icon(fb,art,(x+16,y+16),pa,pd);
        } else { blit_flipped(fb,art,w,h,x,y,flip); }
    }}
}
