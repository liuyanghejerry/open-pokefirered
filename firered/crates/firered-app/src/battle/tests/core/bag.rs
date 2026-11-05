//! Bag regression tests.

use super::*;

#[test]
fn bag_scroll_keeps_native_cursor_and_selected_rows_inside_list() {
    let items=firered_data::ItemDb::load();let mut bag=firered_data::Bag::default();
    let names=["ANTIDOTE","PARLYZ_HEAL","AWAKENING","BURN_HEAL","ICE_HEAL","REPEL","ESCAPE_ROPE","POTION"];
    for name in names{bag.add(name,2);}
    let mut tail=firered_data::Bag::default();for name in &names[2..]{tail.add(name,2);}
    let config=dotzuki_engine::render_config::RenderConfig::new(240,160);
    let mut full=FrameBuffer::new(config.clone(),Rgba::BLACK);let mut short=FrameBuffer::new(config,Rgba::BLACK);
    draw_bag_page(&mut full,&bag,&items,0,7,false);draw_bag_page(&mut short,&tail,&items,0,5,false);
    for y in 0..112{for x in 80..240{assert_eq!(full.get_pixel(x,y),short.get_pixel(x,y));}}
    // CANCEL is also scrollable and keeps its native icon/description.
    draw_bag_page(&mut full,&bag,&items,0,8,false);draw_bag_page(&mut short,&tail,&items,0,6,false);
    for y in 0..160{for x in 0..240{assert_eq!(full.get_pixel(x,y),short.get_pixel(x,y));}}
}

/// LEPPA_BERRY: restores 10 PP to the first exhausted move, then is
/// consumed.
#[test]
fn leppa_restores_pp() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(3);
    b.player.moves = vec![("TACKLE".into(), 0)];
    b.player.held_item = Some("LEPPA_BERRY".into());
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t.contains("LEPPA_BERRY"))), "ate leppa");
    assert_eq!(b.player.moves[0].1, 10, "pp restored");
    assert!(b.player.held_item.is_none(), "consumed");
}

#[test]
fn enemy_transform_restores_party_identity_on_switch_and_reentry() {
    let d = dex(); let c = chart();
    let mut player = Mon::new(&d,"NIDORAN_M",40,&["SPLASH"]);
    player.speed = 1; player.ivs = [31;6]; player.ability = Some("POISON_POINT".into());
    let mut ditto = Mon::new(&d,"DITTO",40,&["TRANSFORM"]);
    ditto.moves.push(("TACKLE".into(),0));
    ditto.speed = 250; ditto.ivs = [3;6]; ditto.pp_ups[0] = 2;
    ditto.nickname = "COPY".into();
    let original = ditto.clone();
    let backup = Mon::new(&d,"MAGIKARP",40,&["TACKLE"]);
    let mut b = Battle::new_trainer(&d,vec![player],vec![ditto,backup],"TRAINER".into(),0);
    b.plan_turn(&d,&c,"SPLASH");
    assert!(b.enemy_transformed); assert_eq!(b.enemy.species,"NIDORAN_M");
    assert_eq!(b.enemy.moves[0],("SPLASH".into(),5));
    b.enemy.hp -= 7; let hp = b.enemy.hp;
    b.enemy_status = StatusCondition::Burn;
    b.enemy.held_item = Some("LEFTOVERS".into());
    b.enemy.moves[0].1 = 1; b.enemy_perish = 1;
    assert!(b.try_enemy_switch(&d,&c).is_some());
    let saved = &b.enemy_queue[0];
    assert_eq!(saved.species,original.species);
    assert_eq!(saved.nickname,original.nickname);
    assert_eq!(saved.ivs,original.ivs);
    assert_eq!(saved.ability,original.ability);
    assert_eq!(saved.personality,original.personality);
    assert_eq!(saved.pp_ups,original.pp_ups);
    assert_eq!(saved.moves,vec![("TRANSFORM".into(),9),("TACKLE".into(),0)]);
    assert_eq!(saved.hp,hp); assert_eq!(saved.status,Some(StatusCondition::Burn));
    assert_eq!(saved.held_item.as_deref(),Some("LEFTOVERS"));
    assert!(!b.enemy_transformed); assert!(b.enemy_transform_original.is_none());
    b.enemy_perish = 1; assert!(b.try_enemy_switch(&d,&c).is_some());
    assert_eq!(b.enemy.species,"DITTO"); assert_eq!(b.enemy.ivs,[3;6]);
    assert_eq!(b.enemy.moves,vec![("TRANSFORM".into(),9),("TACKLE".into(),0)]);
    assert_eq!(b.enemy_status,StatusCondition::Burn);
    assert_eq!(b.enemy.hp,hp); assert_eq!(b.enemy_picture_personality,None);
}

// ---- Item-use fidelity (PR #79 mechanism: semantics + message
// alignment) ----------------------------------------------------------

/// A full-HP lead gets "It won't have any effect." and the potion
/// stays in the bag (gText_WontHaveEffect; no-effect never consumes).
#[test]
fn potion_on_full_hp_is_kept() {
    let d = dex();
    let c = chart();
    let party = vec![Mon::new(&d, "CHARMANDER", 10, &["SCRATCH", "GROWL", "EMBER", "LEER"])];
    let mut b = Battle::new(&d, party, "RATTATA", 5, 2);
    b.bag.add("POTION", 1); // starter bag already holds 3
    b.use_item(&dex(), "POTION");
    // M868: the battle bag now hands over to the party menu (the mon is
    // picked there) and the refusal lands in *its* band.
    assert!(b.item_party.is_some(), "the party screen opens first");
    b.item_party_line = None;
    b.apply_medicine(&d, "POTION", 0);
    assert_eq!(b.bag.count("POTION"), 4, "no-effect keeps the item");
    assert_eq!(
        b.item_party_line.as_deref(),
        Some("It won't have any effect.")
    );
}
