fn boulder_fall_original_fixture(case:usize)->FireRedGame {
    let (map,_,start,_,hide,reveal,_)=BOULDER_FALL_ORIGINAL_CASES[case];
    let mut g=game_on(map,start.0,start.1);g.text_speed=2;
    g.party=vec![Mon::new(&g.pokedex,"CHARIZARD",100,&["STRENGTH"])];
    g.clear_flag(hide);g.set_flag(reveal);g.enter_map(map,start.0,start.1);
    g.set_flag("FLAG_BADGE04_GET");g.set_flag("FLAG_SYS_USE_STRENGTH");g.repel_steps=250;g
}
fn boulder_fall_original_walk(g:&mut FireRedGame,path:&str) {
    for c in path.chars() {
        let b=match c{'U'=>GbButton::Up,'D'=>GbButton::Down,'L'=>GbButton::Left,'R'=>GbButton::Right,_=>panic!("direction")};
        let (dx,dy)=tanoby_original_delta(b);let (x,y)=g.actor.tile();let next=(x+dx,y+dy);
        let mut input=InputState::new();input.press(b);
        for _ in 0..80{g.update(&input);if g.actor.tile()==next{break;}}
        g.update(&InputState::new());for _ in 0..80{if !g.actor.is_moving(){break;}idle_frames(g,1);}
        assert_eq!(g.actor.tile(),next,"{} walk {path} from ({x},{y}) button {c}; locked {}",g.map.name(),g.script_lock);assert!(g.boulder_push.is_none());assert!(g.battle.is_none());
    }
}
fn boulder_fall_original_push(g:&mut FireRedGame,action:((i32,i32),GbButton,(i32,i32),(i32,i32),&str)) {
    let (stand,button,from,to,path)=action;boulder_fall_original_walk(g,path);assert_eq!(g.actor.tile(),stand);
    assert!(g.npcs.iter().any(|n|n.active&&n.tile()==from&&n.sprite_name=="pushable_boulder"));
    let mut input=InputState::new();input.press(button);
    for _ in 0..80{g.update(&input);if g.boulder_push.is_some(){break;}}
    assert!(g.boulder_push.is_some(),"actual Strength step {from:?}->{to:?}");
    g.update(&InputState::new());wait_for_the_push(g);assert_eq!(g.actor.tile(),stand);
}
fn boulder_fall_original_assert_result(g:&mut FireRedGame,case:usize,expected_reveal:&str) {
    let (map,id,_,_,hide,reveal,_)=BOULDER_FALL_ORIGINAL_CASES[case];
    assert!(g.has_flag(hide),"the falling object's own hide flag: {map} local{id}");
    assert!(!g.has_flag(expected_reveal),"the same object's lower-floor reveal flag");
    if reveal!=expected_reveal{assert!(g.has_flag(reveal),"an overridden template must not clear the old metadata flag");}
    assert!(!on_field(g).any(|n|n.local_id_num==id));
    assert_eq!(g.sfx.recent().iter().filter(|e|e.name=="SE_FALL").count(),1);
    let saved=g.to_save();let mut loaded=FireRedGame::new(map).unwrap();loaded.load_save(&saved);
    assert!(loaded.has_flag(hide));assert!(!loaded.has_flag(expected_reveal));
    loaded.enter_map(map,18,10);assert!(!on_field(&loaded).any(|n|n.local_id_num==id));
}
#[test]
fn boulder_fall_original_five_legal_return_to_spawn_routes_keep_the_right_identity_and_sound() {
    for case in 0..BOULDER_FALL_ORIGINAL_CASES.len() {
        let mut g=boulder_fall_original_fixture(case);let (_,_,_,_,_,reveal,plan)=BOULDER_FALL_ORIGINAL_CASES[case];
        for &step in plan{boulder_fall_original_push(&mut g,step);}
        boulder_fall_original_assert_result(&mut g,case,reveal);
    }
}
#[test]
fn boulder_fall_original_return_to_spawn_save_reload_does_not_change_reveal_identity() {
    let case=1;let mut g=boulder_fall_original_fixture(case);let (map,_,_,spawn,_,reveal,plan)=BOULDER_FALL_ORIGINAL_CASES[case];
    for &step in &plan[..2]{boulder_fall_original_push(&mut g,step);}
    assert!(g.npcs.iter().any(|n|n.tile()==spawn&&n.sprite_name=="pushable_boulder"));
    let saved=g.to_save();let mut loaded=FireRedGame::new(map).unwrap();loaded.load_save(&saved);
    for &step in &plan[2..]{boulder_fall_original_push(&mut loaded,step);}
    boulder_fall_original_assert_result(&mut loaded,case,reveal);
}
#[test]
fn boulder_fall_original_reads_the_saved_template_trainer_union_by_local_id() {
    let case=1;let mut g=boulder_fall_original_fixture(case);let (_,id,_,_,_,_,plan)=BOULDER_FALL_ORIGINAL_CASES[case];
    let alternate="FLAG_HIDE_SEAFOAM_B1F_BOULDER_1";g.set_flag(alternate);
    let template=g.object_templates.slots_mut().iter_mut().find(|t|u16::from(t.local_id())==id).unwrap();
    let mut bytes=template.bytes();bytes[12..14].copy_from_slice(&firered_data::flags::Flags::shared().num(alternate).unwrap().to_le_bytes());
    *template=firered_data::object_templates::Template::from_bytes(bytes);
    for &step in plan{boulder_fall_original_push(&mut g,step);}
    boulder_fall_original_assert_result(&mut g,case,alternate);
}

const BOULDER_FALL_ORIGINAL_CASES: &[(&str,u16,(i32,i32),(i32,i32),&str,&str,&[((i32,i32),GbButton,(i32,i32),(i32,i32),&str)])] = &[
    ("SeafoamIslands_1F",1,(22,13),(22,12),"FLAG_HIDE_SEAFOAM_1F_BOULDER_1","FLAG_HIDE_SEAFOAM_B1F_BOULDER_1", &[
        ((22,11),GbButton::Down,(22,12),(22,13),"RUUL"),
        ((22,14),GbButton::Up,(22,13),(22,12),"DRDDL"),
        ((22,13),GbButton::Up,(22,12),(22,11),"U"),
        ((22,12),GbButton::Up,(22,11),(22,10),"U"),
        ((22,11),GbButton::Up,(22,10),(22,9),"U"),
        ((22,10),GbButton::Up,(22,9),(22,8),"U"),
        ((23,8),GbButton::Left,(22,8),(21,8),"URU"),
    ]),
    ("SeafoamIslands_1F",2,(32,10),(32,9),"FLAG_HIDE_SEAFOAM_1F_BOULDER_2","FLAG_HIDE_SEAFOAM_B1F_BOULDER_2", &[
        ((32,8),GbButton::Down,(32,9),(32,10),"RUUL"),
        ((32,11),GbButton::Up,(32,10),(32,9),"DRDDL"),
        ((32,10),GbButton::Up,(32,9),(32,8),"U"),
        ((33,8),GbButton::Left,(32,8),(31,8),"URU"),
        ((32,8),GbButton::Left,(31,8),(30,8),"L"),
    ]),
    ("SeafoamIslands_B1F",1,(22,9),(22,8),"FLAG_HIDE_SEAFOAM_B1F_BOULDER_1","FLAG_HIDE_SEAFOAM_B2F_BOULDER_1", &[
        ((22,7),GbButton::Down,(22,8),(22,9),"RRUULL"),
        ((22,10),GbButton::Up,(22,9),(22,8),"RRDDDLL"),
        ((22,7),GbButton::Down,(22,8),(22,9),"URRUULL"),
        ((21,9),GbButton::Right,(22,9),(23,9),"RRDDDLLLU"),
        ((23,10),GbButton::Up,(23,9),(23,8),"DRR"),
    ]),
    ("SeafoamIslands_B1F",2,(30,9),(30,8),"FLAG_HIDE_SEAFOAM_B1F_BOULDER_2","FLAG_HIDE_SEAFOAM_B2F_BOULDER_2", &[
        ((30,7),GbButton::Down,(30,8),(30,9),"RUUL"),
        ((30,10),GbButton::Up,(30,9),(30,8),"DRDDL"),
        ((30,7),GbButton::Down,(30,8),(30,9),"URUUL"),
        ((31,9),GbButton::Left,(30,9),(29,9),"DRD"),
        ((30,9),GbButton::Left,(29,9),(28,9),"L"),
        ((28,10),GbButton::Up,(28,9),(28,8),"DLL"),
    ]),
    ("SeafoamIslands_B2F",1,(22,9),(22,8),"FLAG_HIDE_SEAFOAM_B2F_BOULDER_1","FLAG_HIDE_SEAFOAM_B3F_BOULDER_1", &[
        ((22,9),GbButton::Up,(22,8),(22,7),""),
        ((22,6),GbButton::Down,(22,7),(22,8),"ULUUR"),
        ((21,8),GbButton::Right,(22,8),(23,8),"LDD"),
        ((22,8),GbButton::Right,(23,8),(24,8),"R"),
    ]),
];
