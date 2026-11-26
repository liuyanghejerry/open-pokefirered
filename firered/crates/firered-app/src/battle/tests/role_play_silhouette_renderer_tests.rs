use super::*;
use dotzuki_engine::render_config::RenderConfig;
#[test]
fn native_role_play_white_mask_and_direct_affine_sample_the_background_under_objs() {
    let cfg=RenderConfig::new(240,160);
    let background=Rgba::rgb(40,80,136);
    let under=FrameBuffer::new(cfg,background).data;
    let other_obj=Rgba::rgb(248,0,0);
    for back in [false,true] { for (sx,sy,double) in [(256,256,false),(240,384,true),(128,1280,true)] {
        let p=crate::move_anim::RolePlaySilhouette {species:"SEAKING".into(),back,x:120,y:70,priority:2,alpha:10,x_scale:sx,y_scale:sy,double_size:double,white_only:true};
        let mut fb=FrameBuffer::new(cfg,other_obj);
        draw_role_play_silhouette(&mut fb,None,&p,&under);
        let icons=firered_data::IconDb::shared();
        let art=if back {std::borrow::Cow::Borrowed(icons.back_for("SEAKING",0).unwrap())} else {icons.front_for("SEAKING",0).unwrap()};
        let half=if double {64} else {32};let mut count=0;
        for y in 0..160i32 {for x in 0..240i32 {
            let (dx,dy)=(x-p.x,y-p.y);let rx=32+((dx*sx)>>8);let ry=32+((dy*sy)>>8);
            let mask=(-half..half).contains(&dx)&&(-half..half).contains(&dy)&&(0..64).contains(&rx)&&(0..64).contains(&ry)
                &&art[(ry as usize*64+rx as usize)*4+3]!=0;
            let got=fb.get_pixel(x as u32,y as u32).unwrap();
            if mask {count+=1;assert_eq!((got.r,got.g,got.b),(174,190,211),"white 10/16 + original BG 6/16, never red OBJ");}
            else {assert_eq!((got.r,got.g,got.b),(other_obj.r,other_obj.g,other_obj.b));}
        }}
        assert!(count>20);
    } }
}
