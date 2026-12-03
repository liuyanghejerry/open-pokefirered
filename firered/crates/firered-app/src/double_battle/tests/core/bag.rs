//! Bag regression tests.

use super::*;

#[test]
    fn palette_fade_tints_only_selected_battler_pixels_and_restores() {
        use crate::move_anim::MoveAnim;
        use firered_data::move_anims::MoveAnimsDb;
        let raw = r#"{"moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":[
            ["createsprite","gSimplePaletteBlendSpriteTemplate",0,5,4,0,0,16,31],
            ["waitforvisualfinish"],["delay",60],["end"]]}}"#;
        let db: &'static MoveAnimsDb = Box::leak(Box::new(serde_json::from_str(raw).unwrap()));
        for position in 0..4 {
            let mut b = setup();
            b.sendout = [None; 2];
            b.party_tray = None;
            let render = |b: &DoubleBattle| {
                let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                b.draw(&mut fb); fb
            };
            let baseline = render(&b);
            let mut anim = MoveAnim::new(db,"TEST",true,false,0).unwrap();
            let species = std::array::from_fn(|i| {let (side,slot)=battler_at(i);b.battler(side,slot).mon.species.clone()});
            anim.configure_doubles((position+1)%4,position,species).unwrap();
            for _ in 0..200 {
                anim.tick();
                if anim.script_fade().is_some_and(|f| f.battler_coeff(position)==16) {break;}
            }
            assert_eq!(anim.script_fade().unwrap().battler_coeff(position),16);
            b.active_animation = Some(Box::new(DoubleMoveAnimation {page:0,anim,positions:[(position+1)%4,position],
                actors:(b.player.clone(),b.enemy.clone())}));
            let tinted = render(&b);
            let (side,slot)=battler_at(position);
            let species=&b.battler(side,slot).mon.species;
            let (ox,oy)=if side==Side::Player {
                let (x,y)=firered_data::battle_bg::player_pic_origin_doubles(species,slot==1);
                (x,y+if b.bouncing_slot()==Some(slot){b.bounce_off(true)}else{-1})
            } else {firered_data::battle_bg::enemy_pic_origin_doubles(species,slot==1)};
            let mut changed=0;
            for (i,(old,new)) in baseline.data.chunks_exact(4).zip(tinted.data.chunks_exact(4)).enumerate() {
                if old==new {continue;}
                changed+=1;
                let (x,y)=((i%240) as i32,(i/240) as i32);
                assert!((ox..ox+64).contains(&x)&&(oy..oy+64).contains(&y));
                assert_eq!(new,&[255,0,0,255],"only selected sprite palette turns red");
            }
            assert!(changed>100,"position {position} actually renders its palette");
            assert!(baseline.data[112*240*4..]==tinted.data[112*240*4..],"dialogue remains unchanged");
            b.active_animation=None;
            assert_eq!(render(&b).data,baseline.data);
        }
    }

#[test]
    fn terrain_animation_scrolls_real_margins_and_restores_without_moving_dialogue() {
        use crate::move_anim::MoveAnim;
        use firered_data::move_anims::MoveAnimsDb;
        let db: &'static MoveAnimsDb = Box::leak(Box::new(serde_json::from_str(r#"{
            "moves":{"TEST":{"id":1,"entry":"E"}},"labels":{"E":[
            ["createvisualtask","AnimTask_ShakeBattleTerrain",2,2,2,8,1],
            ["waitforvisualfinish"],["end"]]}}"#).unwrap()));
        let mut b = setup(); b.phase = DPhase::Resolve;
        b.messages = vec!["The ground is shaking!".into()];
        b.sendout = [Some(500),Some(500)]; b.party_tray = None; b.bounce_t = None;
        let render = |battle: &DoubleBattle| {
            let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
            battle.draw(&mut fb); fb.data
        };
        let baseline = render(&b);
        let mut anim = MoveAnim::new(db,"TEST",true,false,0).unwrap();
        let species = std::array::from_fn(|i| { let (side,slot)=battler_at(i); b.battler(side,slot).mon.species.clone() });
        anim.configure_doubles(0,3,species).unwrap();
        b.active_animation = Some(Box::new(DoubleMoveAnimation { page:0,anim,positions:[0,3],actors:(b.player.clone(),b.enemy.clone()) }));
        let img = firered_data::BattleTerrain::from_id(b.terrain).image().unwrap();
        let mut shifted = false;
        let mut changed = false;
        for _ in 0..100 {
            assert!(b.tick_move_animation());
            let Some(active) = &b.active_animation else { break };
            let (dx,dy) = (active.anim.terrain_x(),active.anim.terrain_y());
            if dx!=0 && dy!=0 {
                shifted=true;
                let frame = render(&b);
                changed |= frame[..112*240*4] != baseline[..112*240*4];
                assert_eq!(&frame[112*240*4..],&baseline[112*240*4..],"dialogue must stay fixed");
                // Unobstructed top-left view reads the source margin, not wraparound.
                for y in 0..8 { for x in 0..8 {
                    let row=(img.vmargin() as i32+y+dy).clamp(0,img.height as i32-1) as usize;
                    let col=(img.margin() as i32+x+dx).clamp(0,img.width as i32-1) as usize;
                    let source=(row*img.width+col)*4;
                    let dest=(y as usize*240+x as usize)*4;
                    if img.pixels[source+3]!=0 { assert_eq!(&frame[dest..dest+4],&img.pixels[source..source+4]); }
                }}
            }
        }
        assert!(shifted && changed);
        assert!(b.active_animation.is_none());
        assert_eq!(render(&b),baseline);
    }
