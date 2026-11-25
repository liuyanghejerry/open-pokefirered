//! Independent expected: the complete eight original C image functions were
//! compiled and executed twice plain/twice ASan+UBSan. This compares real Slot
//! image/flip/copy state, not a second timing model. No whole CB1/OAM/pixel claim.
use super::*;

fn program(index:usize)->Vec<AnimCmd> {
    match index {
        0=>vec![AnimCmd::frame(0,1),AnimCmd::End],
        1=>vec![AnimCmd::frame(4,5),AnimCmd::frame(8,5),AnimCmd::End],
        2=>vec![AnimCmd::frame(1,20),AnimCmd::frame(2,6),AnimCmd::frame(3,6),AnimCmd::frame(4,24),AnimCmd::frame(0,1),AnimCmd::End],
        3=>vec![AnimCmd::frame(0,1),AnimCmd::frame(1,1),AnimCmd::frame(2,1),AnimCmd::frame(0,1),AnimCmd::frame(2,1),AnimCmd::frame(1,1),AnimCmd::jump(0)],
        4=>vec![AnimCmd::End],_=>unreachable!(),
    }
}
#[test]
fn sendout_real_slot_image_pause_restart_flip_and_copy_match_original_1700_rows() {
    let rows=include_str!("../../../../../assets/recreation-navel-rock/drafts/battle-sendout-host-next-002/image-original-001/expected.jsonl").lines().map(|line|serde_json::from_str::<serde_json::Value>(line).unwrap()).collect::<Vec<_>>();
    let mut offset=0;
    for p in 0..5 {for scenario in 0..4 {
        let mut pool=Pool::default();let mut slot=Slot::new(8,8,0,0,0);
        slot.using_sheet=scenario!=3;slot.sheet_start=120;slot.tile_num=124;
        slot.non_affine_matrix_low=5;slot.frame_bytes=32;
        slot.frames=(0..9).map(|i|vec![i as u8;32]).collect();
        // Initial C state carries delay9. One prior Frame(0,10) constructs it
        // through the real runner; StartSpriteAnim then preserves it until
        // BeginAnim, including the deliberate dummy-END-first table.
        slot.image.tick(&[AnimCmd::frame(0,10),AnimCmd::End]);slot.start_image(program(p));
        if p==3{slot.image_flips=vec![[false,false],[false,false],[false,false],[true,false],[false,false],[false,false],[false,false]];}
        // Original driver fixes initial tile124 even for !usingSheet. Bypass
        // allocation only as the initial fixture, not as an animation step.
        pool.slots[0]=slot;
        for f in 0..85 {
            let s=pool.slot_mut(0);
            if scenario==1{s.image_paused=f<7;}
            if scenario==2{s.image_paused=(3..12).contains(&f);if f==6{s.start_image(program(p));}}
            pool.animate_one(0);let s=pool.slot(0);
            let raw_matrix=s.non_affine_matrix_low|((u8::from(s.oam_hflip))<<3)|((u8::from(s.oam_vflip))<<4);
            let image=pool.copies.last().map_or(-1,|req|match &req.source{
                CopySource::ImmutableFrame(bytes)=>i32::from(bytes[0]),
                CopySource::ImageBank{frame,..}=>*frame as i32,
            });
            let actual=serde_json::json!({"program":p,"scenario":scenario,"frame":f,
                "beginning":u8::from(s.image.native_beginning()),"ended":u8::from(s.image.ended()),
                "cmd":s.image.cmd_index(),"delay":s.image.native_delay(),"paused":u8::from(s.image_paused),
                "tile":s.tile_num,"matrix":raw_matrix,"copies":pool.copies.len(),"copy_image":image});
            assert_eq!(actual,rows[offset],"original native image row {offset}");offset+=1;
            // Controlled main->VB boundary drains requests with the actual
            // owner; no draw/empty-delay substitutes for copying or completion.
            pool.build_oam_buffer();pool.vblank();
        }
    }}assert_eq!(offset,1700);assert_eq!(rows.len(),1700);
}
