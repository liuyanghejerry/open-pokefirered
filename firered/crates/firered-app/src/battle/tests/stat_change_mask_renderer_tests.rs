use super::*;
use dotzuki_engine::render_config::RenderConfig;
#[test]
fn stat_change_mask_preserves_transparency_higher_priority_partner_and_field() {
    let db=firered_data::move_anims::MoveAnimsDb::shared();
    let mut anim=crate::move_anim::MoveAnim::from_label(db,"General_StatsChange",true,true,0).unwrap();
    anim.bind_battle_animation_arg(55);for _ in 0..16 {anim.tick();}
    let mask=*anim.drawn_stat_change().unwrap();assert!(mask.enabled && mask.alpha>0);
    let art=firered_data::IconDb::shared().back_for("CHARIZARD",0).unwrap();
    let under=Rgba::rgb(41,82,123);let red=Rgba::rgb(255,0,0);let cfg=RenderConfig::new(240,160);
    let window=anim.picture_window().unwrap();
    let mut plain=FrameBuffer::new(cfg,under);draw_picture_window(&mut plain,&anim,window,(48,48),art,None);
    let mut partner=vec![0u8;64*64*4];for y in 16..32 {for x in 16..32 {partner[(y*64+x)*4+3]=255;}}
    let mut fb=FrameBuffer::new(cfg,under);for y in 64..80 {for x in 64..80 {fb.set_pixel(x,y,red);}}
    draw_picture_window(&mut fb,&anim,window,(48,48),art,Some((48,48,&partner)));
    let mut changed=0;
    for y in 0..160 {for x in 0..240 {
        let c=fb.get_pixel(x,y).unwrap();
        if (64..80).contains(&x) && (64..80).contains(&y) {assert_eq!(c,red);continue;}
        assert_eq!(c,plain.get_pixel(x,y).unwrap());
        if c!=under {changed+=1;assert!((48..112).contains(&x) && (48..112).contains(&y));assert_ne!(art[(((y-48)*64+x-48)*4+3) as usize],0);}
    }}
    assert!(changed>100);
}
