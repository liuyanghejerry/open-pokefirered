//! Move rules regression tests.

use super::*;

#[test]
fn doubles_level_cap_discards_leftover_and_later_queued_awards() {
    let d=dex();let growth=firered_data::Growth::load();
    let mut recipient=Mon::new(&d,"SNORLAX",99,&["TACKLE"]);
    recipient.exp=growth.exp_for_level("SNORLAX",100)-1;
    let party=vec![recipient,Mon::new(&d,"PIDGEY",40,&["TACKLE"])];
    let mut b=DoubleBattle::new_trainer(&d,&party,"TEST","TEST",1,
        vec![Mon::new(&d,"RATTATA",5,&["TACKLE"]),Mon::new(&d,"PIDGEY",5,&["TACKLE"])],42);
    b.messages.clear();b.phase=DPhase::Resolve;b.sent_in.fill(false);b.sent_in[0]=true;
    b.grant_faint_exp(&d,"BLISSEY",100);b.grant_faint_exp(&d,"BLISSEY",100);
    assert_eq!(b.player_party[0].level,99);
    let mut boxes=0;let mut captions=0;
    for _ in 0..200 {
        if b.phase!=DPhase::Resolve {break;}
        if b.level_box.is_some_and(|box_|box_.page==1) {boxes+=1;}
        if b.messages.first().is_some_and(|text|text.contains("EXP. Points!")) {captions+=1;}
        b.page();
    }
    assert_eq!(b.phase,DPhase::Choose {slot:0});assert_eq!(boxes,1);assert_eq!(captions,1,"capped recipient gets no second reward caption");
    assert_eq!(b.player_party[0].level,100);
    assert_eq!(b.player_party[0].exp,growth.exp_for_level("SNORLAX",100));
    let mut evs=party[0].evs;
    firered_data::growth::gain_evs(&mut evs,&d.species("BLISSEY").unwrap().ev_yield,false);
    assert_eq!(b.player_party[0].evs,evs);
}

#[test]
fn healing_and_helping_hand_queue_only_successful_actual_recipients() {
    let d=dex(); let c=chart(); let mut b=setup(); b.messages.clear(); b.phase=DPhase::Resolve;
    let mut action=Action { side:Side::Enemy,slot:1,move_name:"RECOVER".into(),target:0,
        target_side:Side::Player,is_switch:false,is_item:false,item:None };
    b.enemy[1].mon.moves=vec![("RECOVER".into(),20),("HELPING_HAND".into(),20)];
    b.enemy[1].mon.hp=50;
    b.execute_action(&d,&c,&action);
    assert_eq!(b.animation_queue[0].positions,[3,3]);
    assert_eq!(b.animation_queue[0].actors.1[1].mon.hp,50);
    assert_eq!(b.enemy[1].mon.hp,150);
    b.animation_queue.clear(); b.enemy[1].mon.hp=b.enemy[1].mon.max_hp;
    b.execute_action(&d,&c,&action);
    assert!(b.animation_queue.is_empty());
    action.move_name="HELPING_HAND".into();
    b.execute_action(&d,&c,&action);
    assert_eq!(b.animation_queue[0].positions,[3,1]);
    assert!(!b.animation_queue[0].actors.1[0].helping_hand);
    assert!(b.enemy[0].helping_hand);
    b.animation_queue.clear(); b.enemy[0].mon.hp=0;
    b.execute_action(&d,&c,&action);
    assert!(b.animation_queue.is_empty());
}

#[test]
    fn palette_fade_separates_field_and_effect_background_from_ui() {
        use crate::move_anim::MoveAnim;
        use firered_data::move_anims::MoveAnimsDb;
        for (selector, background) in [(1, false), (32, true)] {
            let mut frames = Vec::new();
            for selected in [0, selector] {
                let bg = if background { "[\"changebg\",3]," } else { "" };
                let raw = format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[
                    {bg}["createsprite","gSimplePaletteBlendSpriteTemplate",0,5,{selected},0,0,16,31],
                    ["waitforvisualfinish"],["delay",60],["end"]]}}}}"#);
                let db: &'static MoveAnimsDb = Box::leak(Box::new(serde_json::from_str(&raw).unwrap()));
                let mut b = setup(); b.sendout = [None;2]; b.party_tray = None;
                let mut anim = MoveAnim::new(db,"TEST",true,false,0).unwrap();
                anim.configure_doubles(2,3,std::array::from_fn(|i| {
                    let (side,slot)=battler_at(i);b.battler(side,slot).mon.species.clone()
                })).unwrap();
                for _ in 0..50 {anim.tick();}
                let fade=anim.script_fade().unwrap();
                for position in 0..4 {assert_eq!(fade.battler_coeff(position),0);}
                if selected!=0 {assert_eq!(if background {fade.plates_coeff()}else{fade.field_coeff()},16);}
                b.active_animation=Some(Box::new(DoubleMoveAnimation{page:0,anim,positions:[2,3],actors:(b.player.clone(),b.enemy.clone())}));
                let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                b.draw(&mut fb);frames.push(fb);
            }
            assert_eq!(frames[1].get_pixel(0,0).unwrap(),Rgba::new(255,0,0,255));
            let changed=frames[0].data.chunks_exact(4).zip(frames[1].data.chunks_exact(4))
                .filter(|(old,new)|old!=new).map(|(_,new)| {assert_eq!(new,&[255,0,0,255]);1}).sum::<usize>();
            assert!(changed>1000);
            assert!(frames[0].data[112*240*4..]==frames[1].data[112*240*4..],"dialogue/menu pixels unchanged");
        }
    }

#[test]
    fn doubles_particles_honor_native_alpha_coefficients() {
        use crate::move_anim::{MoveAnim,AnimBand};
        use firered_data::move_anims::MoveAnimsDb;
        let render = |eva,evb| {
            let raw = format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":[
                ["loadspritegfx",10137],["setalpha",{eva},{evb}],
                ["createsprite","gScratchSpriteTemplate",0,2,0,0,1,0],
                ["waitforvisualfinish"],["end"]]}}}}"#);
            let db: &'static MoveAnimsDb = Box::leak(Box::new(serde_json::from_str(&raw).unwrap()));
            let mut b = setup(); let mut anim = MoveAnim::new(db,"TEST",true,false,0).unwrap();
            let species = std::array::from_fn(|i| { let (side,slot)=battler_at(i); b.battler(side,slot).mon.species.clone() });
            anim.configure_doubles(2,3,species).unwrap();
            for _ in 0..20 { anim.tick(); if !anim.sprites().is_empty() { break; } }
            assert!(!anim.sprites().is_empty());
            let band = AnimBand::of(anim.sprites()[0].rank());
            assert!(anim.sprites_in_band(band).is_empty());
            anim.tick();
            assert_eq!(anim.sprites_in_band(band).len(), 1);
            b.active_animation = Some(Box::new(DoubleMoveAnimation { page:0,anim,positions:[2,3],actors:(b.player.clone(),b.enemy.clone()) }));
            let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(16,24,41,255));
            for band in [AnimBand::BehindBoth,AnimBand::Between,AnimBand::InFront] { b.draw_move_particles(&mut fb,band); }
            fb.data
        };
        let transparent = render(0,16); let opaque = render(16,0); let half = render(8,8);
        let baseline = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(16,24,41,255)).data;
        assert_eq!(transparent,baseline);
        assert!(opaque != baseline, "the displayed scratch must cover the background");
        for (index,(&source,&background)) in opaque.iter().zip(&baseline).enumerate() {
            if index%4!=3 { assert_eq!(half[index],((u16::from(source)+u16::from(background))/2) as u8); }
        }
    }

#[test]
fn damaging_move_animates_the_actual_partner_and_holds_paging_without_reexecuting() {
    let d = dex(); let c = chart(); let mut b = setup();
    b.messages.clear(); b.phase = DPhase::Resolve;
    let action = Action { side: Side::Player, slot: 0, move_name: "SCRATCH".into(),
        target: 1, target_side: Side::Player, is_switch: false, is_item: false, item: None };
    b.execute_action(&d,&c,&action);
    assert_eq!(b.animation_queue.len(),1);
    assert_eq!(b.animation_queue[0].positions,[0,2]);
    let result_hp = [b.player[0].mon.hp,b.player[1].mon.hp,b.enemy[0].mon.hp,b.enemy[1].mon.hp];
    let pp = b.player[0].mon.moves[0].1;
    let pages = b.messages.clone();
    let mut saw_particles = false;
    let mut drew_particles = false;
    for _ in 0..2000 {
        let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
        b.update_ui(&d,&c,&input);
        assert_eq!(b.messages,pages,"input must wait for animation");
        if let Some(active) = &b.active_animation {
            let anchor = active.anim.anchor(crate::move_anim::ANIM_TARGET);
            assert_eq!((anchor.x,anchor.y),(90,88));
            if !active.anim.sprites().is_empty() {
                saw_particles = true;
                let mut frame = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                b.draw_field(&mut frame);
                let saved = b.active_animation.take();
                let mut plain = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                b.draw_field(&mut plain);
                b.active_animation = saved;
                drew_particles |= frame.data != plain.data;
            }
        }
        if b.active_animation.is_none() && b.animation_queue.is_empty() { break; }
    }
    assert!(saw_particles && drew_particles);
    assert!(b.active_animation.is_none() && b.animation_queue.is_empty());
    assert_eq!([b.player[0].mon.hp,b.player[1].mon.hp,b.enemy[0].mon.hp,b.enemy[1].mon.hp],result_hp);
    assert_eq!(b.player[0].mon.moves[0].1,pp);
    assert!(!b.tick_move_animation(),"finished animation must not restart");
    b.page();
    assert!(b.animation_queue.is_empty());
}

#[test]
fn move_presentation_keeps_four_slots_and_same_side_partner_distinct() {
    let d = dex();
    let c = chart();
    let mut b = setup();
    b.messages.clear();
    b.phase = DPhase::Resolve;
    let action = Action { side: Side::Player, slot: 0, move_name: "SCRATCH".into(),
        target: 1, target_side: Side::Player, is_switch: false, is_item: false, item: None };
    let original_hp = b.player[1].mon.hp;
    b.execute_action(&d, &c, &action);
    assert!(b.player[1].mon.hp < original_hp);
    let first = &b.move_presentations[0];
    assert_eq!(first.before.0[1].mon.hp, original_hp);
    assert_eq!(first.after.0[1].mon.hp, b.player[1].mon.hp);
    assert_eq!(first.after.0[0].mon.hp, first.before.0[0].mon.hp);
    for slot in 0..2 {
        assert_eq!(first.after.1[slot].mon.hp, first.before.1[slot].mon.hp);
    }
    let next_page = b.messages.len();
    b.execute_action(&d, &c, &action);
    assert_eq!(b.move_presentations[1].first_page, next_page);
    assert_eq!(b.move_presentations[1].before.0[1].mon.hp,
               b.move_presentations[0].after.0[1].mon.hp);
    while b.presented_pages < next_page { b.page(); }
    assert_eq!(b.presentation_battlers().0[1].mon.hp,
               b.move_presentations[0].before.0[1].mon.hp);
    assert_eq!(b.move_presentations.len(), 1);
}

/// EARTHQUAKE face semantics: the FOES_AND_ALLY class reaches both foes
/// *and* the ally (each at the full roll — the ROM's `/2` is written for
/// MOVE_TARGET_BOTH only, pokemon.c:2553/2604; the exact halving band is
/// pinned in `tests515`). A flying ally stays immune.
#[test]
fn earthquake_hits_both_foes_and_ally() {
    let d = dex();
    let c = chart();
    let mut b = setup();
    let foe0 = b.enemy[0].mon.hp;
    let foe1 = b.enemy[1].mon.hp;
    let ally = b.player[1].mon.hp;
    b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
    b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
    assert!(b.enemy[0].mon.hp < foe0, "the first foe takes the quake");
    assert!(b.enemy[1].mon.hp < foe1, "so does the second");
    assert!(b.player[1].mon.hp < ally, "and the ally");
}

/// EARLY_BIRD burns two sleep turns per round in the doubles engine
/// (battle_util.c:1281).
#[test]
fn early_bird_reaches_doubles() {
    let d = dex();
    let c = chart();
    let left = |ability: Option<&str>| -> u8 {
        let mut b = ability_setup(&d, &c, 42);
        b.player[0].mon.ability = ability.map(String::from);
        b.player[0].status = StatusCondition::Sleep(4);
        b.choose_action(&d, &c, 0, "SCRATCH", 0);
        b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
        match b.player[0].status {
            StatusCondition::Sleep(n) => n,
            _ => 0,
        }
    };
    assert_eq!(left(None), 3, "control: a plain sleeper loses one turn");
    assert_eq!(left(Some("EARLY_BIRD")), 2, "EARLY_BIRD loses two");
}

/// LIQUID_OOZE turns a doubles drain into damage on the drainer
/// (data/battle_scripts_1.s:347).
#[test]
fn liquid_ooze_reaches_doubles() {
    let d = dex();
    let c = chart();
    let drain = |ability: Option<&str>| -> u16 {
        let mut b = ability_setup(&d, &c, 42);
        b.player[1].mon.moves[0] = ("ABSORB".to_string(), 30);
        b.player[1].mon.hp = 100;
        b.enemy[0].mon.ability = ability.map(String::from);
        b.enemy[0].mon.max_hp = 900;
        b.enemy[0].mon.hp = 900;
        b.choose_action(&d, &c, 0, "GROWL", 0);
        b.choose_action(&d, &c, 1, "ABSORB", 0);
        b.player[1].mon.hp
    };
    let plain = drain(None);
    let ooze = drain(Some("LIQUID_OOZE"));
    assert!(plain > ooze, "the ooze hurts instead ({plain} vs {ooze})");
}
