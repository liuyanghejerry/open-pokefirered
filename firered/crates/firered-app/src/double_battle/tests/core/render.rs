//! Render regression tests.

use super::*;

#[test]
fn long_messages_wrap_by_glyph_width_and_keep_all_content() {
    use firered_data::font::LatinFont;
    let text="SNORLAX took the STUDIOFUTURETEST attack!";
    let lines=battle_message_lines(text);
    assert_eq!(lines.len(),2);
    let space=LatinFont::code(b' ').unwrap();
    assert_eq!(lines.join(&space),LatinFont::expand_codes(text));
    let word="W".repeat(180);
    let lines=battle_message_lines(&word);
    assert!(lines.len()>2);
    assert_eq!(lines.concat(),LatinFont::expand_codes(&word));
    assert!(lines.iter().all(|l|l.iter().map(|&c|LatinFont::width(c)).sum::<usize>()<=218));
    assert_eq!(battle_message_lines("Go!\n{PKMN} é!"),vec![LatinFont::expand_codes("Go!"),LatinFont::expand_codes("{PKMN} é!")]);
}

#[test]
fn animation_visibility_and_rotation_render_each_of_the_four_positions() {
    use crate::move_anim::MoveAnim;
    use firered_data::move_anims::MoveAnimsDb;
    let scripts = [
        r#"[["invisible",1],["delay",3],["visible",1],["delay",3],["end"]]"#,
        r#"[["createvisualtask","AnimTask_RotateMonToSideAndRestore",2,3,-768,1,2],["waitforvisualfinish"],["end"]]"#,
    ];
    let render = |battle: &DoubleBattle| {
        let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        battle.draw_field(&mut fb); fb.data
    };
    for (effect,commands) in scripts.iter().enumerate() {
        let raw = format!(r#"{{"moves":{{"TEST":{{"id":1,"entry":"E"}}}},"labels":{{"E":{commands}}}}}"#);
        let db: &'static MoveAnimsDb = Box::leak(Box::new(serde_json::from_str(&raw).unwrap()));
        for position in 0..4 {
            let mut b = setup(); b.phase = DPhase::Resolve;
            b.sendout = [Some(500),Some(500)]; b.party_tray = None; b.bounce_t = None;
            let baseline = render(&b);
            let mut anim = MoveAnim::new(db,"TEST",true,position%2==0,0).unwrap();
            let species = std::array::from_fn(|i| { let (side,slot)=battler_at(i); b.battler(side,slot).mon.species.clone() });
            anim.configure_doubles(0,position,species).unwrap();
            b.active_animation = Some(Box::new(DoubleMoveAnimation { page:0,anim,positions:[0,position],actors:(b.player.clone(),b.enemy.clone()) }));
            let mut saw_effect = false;
            let mut saw_pixels = false;
            for _ in 0..100 {
                assert!(b.tick_move_animation());
                if let Some(active) = &b.active_animation {
                    for other in 0..4 {
                        if other != position {
                            assert!(!active.anim.battler_hidden(other));
                            assert_eq!(active.anim.drawn_battler_rotation(other),None);
                        }
                    }
                    let effective = if effect==0 { active.anim.battler_hidden(position) }
                        else { active.anim.drawn_battler_rotation(position).is_some_and(|r| r!=0) };
                    if effective { saw_effect=true; saw_pixels |= render(&b)!=baseline; }
                } else { break; }
            }
            assert!(saw_effect && saw_pixels,"effect {effect} position {position}");
            assert!(b.active_animation.is_none());
            assert_eq!(render(&b),baseline,"effect must not leak beyond animation");
        }
    }
}
