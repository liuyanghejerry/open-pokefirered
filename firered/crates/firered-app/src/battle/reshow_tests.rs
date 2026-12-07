//! Current single-battle data enters the real loader; no post-begin mutation.
use super::*;
use crate::battle_sendout::PictureKind;
use firered_data::castform::Form;

fn rebuild(b: &mut Battle) {
    let mut tasks = FieldTasks::default();
    let mut sfx = SfxBus::new();
    let mut owner = Reshow::default();
    let mut video = Video::default();
    assert!(b.native_reshow_supported());
    let rng = (b.rng.state(), b.rng.calls());
    b.native_reshow_begin(&mut owner, &mut video, &mut tasks, &mut sfx)
        .unwrap();
    let mut done = false;
    for _ in 0..64 {
        b.native_reshow_global_dma();
        if b.native_reshow_callback(&mut owner, &mut video, &mut tasks, &mut sfx)
            .unwrap()
        {
            done = true;
            break;
        }
    }
    assert!(done);
    assert_eq!(owner.main_state, 21);
    assert_eq!(
        (b.rng.state(), b.rng.calls()),
        rng,
        "video reconstruction consumes no gameplay RNG"
    );
    assert!(b.native_reshow_fade_active());
}

fn battle(name: &str) -> Battle {
    let dex = Pokedex::shared();
    let mut mon = Mon::new(dex, name, 50, &["SPLASH"]);
    mon.personality = 10000;
    mon.shiny = false;
    let mut b = Battle::new_with_ivs(dex, vec![mon], name, 50, 0, [0; 6]);
    b.phase = BattlePhase::Menu;
    b.is_trainer = true;
    b
}

#[test]
fn reshow_uses_live_hp_and_status_and_never_reuses_a_fainted_sprite_id() {
    for player_alive in [true, false] {
        let mut b = battle("PIKACHU");
        b.player.hp = if player_alive { 1 } else { 0 };
        b.enemy.hp = if player_alive { 0 } else { 1 };
        b.player_status = StatusCondition::Poison;
        b.enemy_status = StatusCondition::Burn;
        let before = b.party.clone();
        rebuild(&mut b);
        let n = &b.native_sendout.as_ref().unwrap().owner;
        for id in 0..2 {
            let alive = if id == 0 { player_alive } else { !player_alive };
            assert_eq!(n.state.mon_sprites[id] < 64, alive);
            let h = n.state.healthbox_sprites[id];
            assert_eq!(n.sprites.slot(h).invisible, !alive);
            if alive {
                assert_eq!(n.sprites.slot(n.state.mon_sprites[id]).data[0], id as i16);
            }
        }
        assert_eq!(
            b.party, before,
            "the video bridge must not rewrite party/save data"
        );
    }
}

#[test]
fn reshow_restores_all_castform_images_offsets_and_substitutes() {
    for (form, enemy_y) in [
        (Form::Normal, 44),
        (Form::Sun, 35),
        (Form::Rain, 36),
        (Form::Hail, 35),
    ] {
        for substitute in [false, true] {
            let mut b = battle("CASTFORM");
            b.set_single_form(0, form);
            b.set_single_form(1, form);
            if substitute {
                b.player_sub = 20;
                b.enemy_sub = 20;
            }
            rebuild(&mut b);
            let n = &b.native_sendout.as_ref().unwrap().owner;
            assert_eq!(&n.state.forms[..2], &[form as u8, form as u8]);
            for id in 0..2 {
                let sprite = n.sprites.slot(n.state.mon_sprites[id]);
                assert_eq!(n.sprites.image_banks[id].len(), 4);
                assert_eq!(n.state.behind_substitute[id], substitute);
                assert_eq!(
                    sprite.y,
                    if substitute {
                        if id == 0 {
                            97
                        } else {
                            56
                        }
                    } else if id == 0 {
                        80
                    } else {
                        enemy_y
                    }
                );
            }
        }
    }
}

#[test]
fn reshow_transformed_unown_uses_picture_personality_but_original_party_identity() {
    // Original Q front/back offsets are 21/15; A is 15/8. A transformed
    // Ditto keeps its own identity but uses the copied Q picture/coordinates.
    let mut b = battle("DITTO");
    b.player.personality = 0;
    b.party[0].personality = 0;
    b.enemy.personality = 0;
    b.enemy_transform_original = Some(Box::new(b.enemy.clone()));
    b.player.species = "UNOWN".into();
    b.enemy.species = "UNOWN".into();
    b.player_transformed = true;
    b.enemy_transformed = true;
    b.player_picture_personality = Some(0x10000);
    b.enemy_picture_personality = Some(0x10000);
    rebuild(&mut b);
    let n = &b.native_sendout.as_ref().unwrap().owner;
    let (_, elevation) = firered_data::battle_bg::mon_coords("UNOWN");
    for id in 0..2 {
        let sprite = n.sprites.slot(n.state.mon_sprites[id]);
        assert_eq!(
            sprite.y,
            if id == 0 {
                95
            } else {
                61 - i16::from(elevation)
            }
        );
        assert_eq!(
            sprite.data[2],
            Pokedex::shared().native_species_id("DITTO").unwrap() as i16
        );
        assert_eq!(n.state.pictures[id].as_ref().unwrap().personality, 0x10000);
        assert_eq!(n.state.pictures[id].as_ref().unwrap().species_name, "UNOWN");
    }
}

#[test]
fn reshow_ghost_keeps_the_concealed_picture_and_restores_real_art_after_reveal() {
    for concealed in [true, false] {
        let mut b = battle("MAROWAK");
        b.is_trainer = false;
        b.ghost_battle = true;
        b.ghost_concealed = concealed;
        rebuild(&mut b);
        let n = &b.native_sendout.as_ref().unwrap().owner;
        assert_eq!(
            n.state.pictures[1].as_ref().unwrap().kind,
            if concealed {
                PictureKind::Ghost
            } else {
                PictureKind::RealMon
            }
        );
        if concealed {
            assert_eq!(n.sprites.slot(n.state.mon_sprites[1]).y, 40);
        }
    }
}

#[test]
fn reshow_deoxys_back_duplicates_the_firered_form_except_for_transform() {
    let catalog: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../assets/battle_sendout_native/catalog.json"
    ))
    .unwrap();
    let chunk = &catalog["back/deoxys"];
    let offset = chunk["offset"].as_u64().unwrap() as usize;
    assert_eq!(chunk["bytes"], 0x1000);
    let original = &include_bytes!("../../../../assets/battle_sendout_native/graphics.4bpp")
        [offset..offset + 0x1000];
    for transformed in [false, true] {
        let mut b = battle(if transformed { "DITTO" } else { "DEOXYS" });
        if transformed {
            b.player.species = "DEOXYS".into();
            b.player_transformed = true;
        }
        rebuild(&mut b);
        let n = &b.native_sendout.as_ref().unwrap().owner;
        let start = if transformed { 0 } else { 0x800 };
        assert_eq!(n.sprites.image_banks[0][0], original[start..start + 0x800]);
        assert_eq!(n.sprites.image_banks[0][1], original[0x800..0x1000]);
    }
}

#[test]
fn reshow_keeps_physical_party_indexes_after_repeated_switches_and_faints() {
    let dex = Pokedex::shared();
    let make = |name| Mon::new(dex, name, 30, &["SPLASH"]);
    let mut b = Battle::new_trainer(
        dex,
        ["PIKACHU", "UNOWN", "SNORLAX"].map(make).to_vec(),
        ["RATTATA", "PIDGEY", "GEODUDE"].map(make).to_vec(),
        "TRAINER".into(),
        3,
    );
    b.phase = BattlePhase::Menu;
    rebuild(&mut b);
    let initial_party = b.party.clone();

    // Ordinary recalls retain all source rows, even when the active mon is
    // no longer physical row zero. Rebuilding must not reinterpret the
    // active-first battle Vec or remaining opponent queue as native slots.
    for slot in [2, 1, 2] {
        b.try_switch_with(slot, false).unwrap();
        b.install_enemy_from_queue(0, true);
        b.switch_in_clear(false, false);
        let native = &b.native_sendout.as_ref().unwrap().owner;
        assert_eq!(native.state.party_indexes[0], b.origin[0] as u8);
        assert_eq!(native.state.party_indexes[1], b.enemy_slot);
        rebuild(&mut b);
        assert_native_party_rows(&mut b, &initial_party);
    }

    // A defeated enemy leaves the replacement queue but its physical row
    // must still exist for GetMonData and the party-summary controllers.
    for _ in 0..2 {
        b.enemy.hp = 0;
        b.install_enemy_from_queue(0, false);
        b.switch_in_clear(false, false);
        rebuild(&mut b);
        assert_native_party_rows(&mut b, &initial_party);
    }
    assert!(b.enemy_queue.is_empty());
    assert_eq!(b.enemy_retired.len(), 2);
}

fn assert_native_party_rows(b: &mut Battle, initial_party: &[Mon]) {
    let party = b.party.clone();
    let player = b.player.clone();
    let enemy = b.enemy.clone();
    let mut tasks = FieldTasks::default();
    let mut sfx = SfxBus::new();
    let mut video = Video::default();
    let mut resources = ReshowResources {
        b,
        tasks: &mut tasks,
        sfx: &mut sfx,
        video: &mut video,
    };
    let host = resources.reshow_source_party_host().unwrap();
    assert_eq!(host.mons.player.len(), 3);
    assert_eq!(host.mons.enemy.len(), 3);
    assert_eq!(
        host.mons.player[usize::from(host.state.party_indexes[0])],
        &player
    );
    assert_eq!(
        host.mons.enemy[usize::from(host.state.party_indexes[1])],
        &enemy
    );
    for (physical, original) in initial_party.iter().enumerate() {
        assert_eq!(host.mons.player[physical].species, original.species);
    }
    for (physical, name) in ["RATTATA", "PIDGEY", "GEODUDE"].into_iter().enumerate() {
        assert_eq!(host.mons.enemy[physical].species, name);
    }
    assert_eq!(
        resources.b.party, party,
        "controller reads cannot rewrite party state"
    );
}
