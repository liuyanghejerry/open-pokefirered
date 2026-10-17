"""Compile/play newly authored content and registered graphics in a disposable copy, never user assets.

Run manually with python3 firered/tools/check_studio_authoring_runtime.py.
The shared Cargo target caches dependencies; source/data mutations stay isolated.
"""
import copy
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from unittest.mock import patch
import firered_studio as studio
import studio_authoring as authoring

TRAINER_RENAME_TEST = r'''
    #[test]
    fn studio_authored_trainer_rename_preserves_progress_and_script_battle() {
        let mut g=game_on("PalletTown",8,9);
        let mut saved=g.to_save();
        saved.defeated_trainers=vec!["STUDIO_LEGACY_COACH".into()];
        saved.rematch_wins=vec![("STUDIO_LEGACY_COACH".into(),3)];
        let before=saved.clone();g.load_save(&saved);assert_eq!(saved,before);
        let migrated=g.to_save();
        assert_eq!(migrated.defeated_trainers,vec!["STUDIO_FINAL_COACH"]);
        assert_eq!(migrated.rematch_wins,vec![("STUDIO_FINAL_COACH".into(),3)]);
        let mut resumed=game_on("PalletTown",8,9);
        resumed.load_save(&firered_data::SaveState::from_json(&migrated.to_json()).unwrap());
        assert_eq!(resumed.to_save().defeated_trainers,migrated.defeated_trainers);
        assert_eq!(resumed.to_save().rematch_wins,migrated.rematch_wins);
        let db=firered_data::trainers::TrainerDb::load();
        assert!(db.get("STUDIO_LEGACY_COACH").is_none());assert!(db.get("STUDIO_FINAL_COACH").is_some());
        // A fresh player still reaches the renamed roster through its saved script.
        let mut fresh=game_on("PalletTown",8,9);
        assert!(fresh.start_script("Studio_Runtime_Coach",None));
        for _ in 0..200 { if fresh.battle.is_some(){break;}press(&mut fresh,GbButton::A); }
        assert_eq!(fresh.battle.as_ref().expect("renamed trainer battle").trainer_id.as_deref(),Some("STUDIO_FINAL_COACH"));
    }
'''

GAME_TEST = TRAINER_RENAME_TEST + r'''
    #[test]
    fn studio_authored_aquatic_encounter_tables_reach_runtime() {
        use firered_data::encounters::{EncounterTables,EncounterRng};
        let db=EncounterTables::load();let mut rng=EncounterRng::new(42);let map="Studio_Encounter_Kinds";
        assert!(db.land(map).unwrap().mons.is_empty());
        for _ in 0..100 {
            assert_eq!(db.roll_water(map,&mut rng),Some(("MAGIKARP".into(),7)));
            assert_eq!(db.roll_rock_smash(map,&mut rng),Some(("GEODUDE".into(),8)));
            for (rod,level) in [("OLD_ROD",9),("GOOD_ROD",10),("SUPER_ROD",11)] {
                assert_eq!(db.fishing_encounter(map,rod,&mut rng),Some(("MAGIKARP".into(),level)));
            }
        }
    }
    #[test]
    fn studio_authored_escape_fixed_destination_dig_rope_and_save() {
        let mut g=game_on("Studio_Escape_Cave",3,3);
        g.escape_warp=Some(("Route1".into(),10,6));g.flash_active=true;
        let saved=g.to_save();let mut loaded=game_on("PalletTown",8,9);loaded.load_save(&firered_data::SaveState::from_json(&saved.to_json()).unwrap());
        assert_eq!(loaded.escape_destination(),Some(("Studio_Escape_Exit".into(),3,3)));
        loaded.bag.add("ESCAPE_ROPE",1);let index=loaded.bag.slots.iter().position(|(n,_)|n=="ESCAPE_ROPE").unwrap();
        assert_eq!(loaded.use_bag_item_on(index,0),"");assert_eq!(loaded.current_map_name(),"Studio_Escape_Exit");assert_eq!(loaded.actor.tile(),(3,3));assert_eq!(loaded.bag.count("ESCAPE_ROPE"),0);assert!(!loaded.flash_active);
        let mut dig=game_on("Studio_Escape_Cave",3,3);assert!(dig.escape_warp.is_none());
        dig.party[0].moves.push(("DIG".into(),15));open_mon_menu(&mut dig);assert_eq!(pick_mon_row(&mut dig,"DIG"),None);
        until_choice(&mut dig);press(&mut dig,GbButton::A);wait_for_show_mon(&mut dig);
        assert_eq!(dig.current_map_name(),"Studio_Escape_Exit");assert_eq!(dig.actor.tile(),(3,3));
        let mut denied=game_on("Studio_Escape_Disabled",3,3);denied.escape_warp=Some(("Route1".into(),10,6));
        denied.bag.add("ESCAPE_ROPE",1);let index=denied.bag.slots.iter().position(|(n,_)|n=="ESCAPE_ROPE").unwrap();
        assert_eq!(denied.use_bag_item_on(index,0),"Can't use that here!");assert_eq!(denied.bag.count("ESCAPE_ROPE"),1);assert_eq!(denied.current_map_name(),"Studio_Escape_Disabled");
        denied.party[0].moves.push(("DIG".into(),15));open_mon_menu(&mut denied);assert_eq!(pick_mon_row(&mut denied,"DIG").as_deref(),Some("Can't use that here."));
    }

    #[test]
    fn studio_authored_flash_darkness_party_action_travel_and_save() {
        let mut g=game_on("Studio_Flash_Cave",3,3);
        assert!(g.map.instance_requires_flash());assert!(g.darkness_active());
        g.party[0].moves.push(("FLASH".into(),15));g.set_flag("FLAG_BADGE01_GET");
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        g.draw(&mut fb);fb.save_png(std::path::Path::new("/tmp/studio-flash-dark-game.png")).unwrap();
        let dark=fb.data.clone();
        open_mon_menu(&mut g);assert_eq!(pick_mon_row(&mut g,"FLASH"),None);
        assert!(g.flash_active);assert!(!g.darkness_active());
        g.draw(&mut fb);assert_ne!(fb.data,dark);fb.save_png(std::path::Path::new("/tmp/studio-flash-lit-game.png")).unwrap();
        let saved=g.to_save();let mut restored=game_on("PalletTown",8,9);restored.load_save(&firered_data::SaveState::from_json(&saved.to_json()).unwrap());
        assert_eq!(restored.current_map_name(),"Studio_Flash_Cave");assert!(restored.flash_active);assert!(!restored.darkness_active());
        restored.enter_map("PalletTown",8,9);assert!(!restored.flash_active);
        restored.enter_map("Studio_Flash_Cave",3,3);assert!(restored.darkness_active());
        let native=game_on("RockTunnel_1F",12,33);assert!(!native.darkness_active(),"saved explicit false overrides native darkness");
        let copy=game_on("Studio_Flash_Template",3,3);assert!(copy.darkness_active(),"null uses native template rule, not template override");
        let mut bright=game_on("Studio_Flash_Bright",3,3);assert!(!bright.darkness_active());
        bright.party[0].moves.push(("FLASH".into(),15));bright.set_flag("FLAG_BADGE01_GET");open_mon_menu(&mut bright);
        assert_eq!(pick_mon_row(&mut bright,"FLASH").as_deref(),Some("Can't use that here."));assert!(!bright.flash_active);
    }

    #[test]
    fn studio_authored_habitat_capture_registers_party_pc_and_reload() {
        const SPECIES: &str = "STUDIO_HABITAT_BIRD";
        for full_party in [false,true] {
            let mut g=game_on("Route1",10,6);
            g.story_flags.push("got_pokedex".into());
            if full_party { while g.party.len()<6 {g.party.push(firered_data::Mon::new(&g.pokedex,"PIDGEY",5,&["TACKLE"]));} }
            g.bag.add("STUDIO_BALL",2);
            let start_party=g.party.len();let start_boxes:usize=g.pc_boxes.iter().map(|b|b.mons.len()).sum();
            let lead_exp=g.party[0].exp;let captures=g.game_stats.get("GAME_STAT_POKEMON_CAPTURES");
            let (_,page,slot)=g.pokedex.habitats().locate(SPECIES).unwrap();
            for attempt in 0..2u32 {
                assert_eq!(g.dex_caught.iter().filter(|s|s.as_str()==SPECIES).count(),usize::from(attempt>0));
                // Controlled encounter input; capture outcome, registration and transfer use the real battle script.
                g.pending_encounter=Some((SPECIES.to_string(),2));
                g.update(&InputState::new());pump_encounter(&mut g);
                assert_eq!(g.battle.as_ref().unwrap().enemy.species,SPECIES);
                battle_bag_use(&mut g,"STUDIO_BALL");
                let mut registered=false;let mut asked=false;
                for _ in 0..4800 {
                    if g.battle.is_none(){break;}
                    if let Some(info)=g.battle.as_ref().and_then(|b|b.dex_info.as_ref()) {
                        registered=true;
                        assert_eq!((info.screen.category,info.screen.page,info.screen.slot),(3,page,slot));
                        assert_eq!(info.screen.species,SPECIES);
                        if info.close.is_none()&&info.screen.ready() {
                            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                            g.draw(&mut fb);fb.save_png(std::path::Path::new(if full_party {"/tmp/studio-habitat-capture-pc.png"}else{"/tmp/studio-habitat-capture-party.png"})).unwrap();
                            press(&mut g,GbButton::A);continue;
                        }
                    }
                    if g.battle.as_ref().map(|b|b.debug_ball_phase())==Some("nickname_ask") {
                        asked=true;press(&mut g,GbButton::Down);press(&mut g,GbButton::A);continue;
                    }
                    g.update(&InputState::new());
                }
                assert!(g.battle.is_none(),"capture must return to the field");
                assert_eq!(registered,attempt==0,"only the first catch opens registration");assert!(asked);
                assert!(!g.dex_entry_open);assert_eq!(g.script_overlay_kind(),None);
                assert_eq!(g.bag.count("STUDIO_BALL"),(1-attempt) as u16);
                assert_eq!(g.game_stats.get("GAME_STAT_POKEMON_CAPTURES"),captures+attempt+1);
                assert_eq!(g.party[0].exp,lead_exp);
                assert_eq!(g.dex_seen.iter().filter(|s|s.as_str()==SPECIES).count(),1);
                assert_eq!(g.dex_caught.iter().filter(|s|s.as_str()==SPECIES).count(),1);
                let caught:Vec<_>=g.party.iter().chain(g.pc_boxes.iter().flat_map(|b|b.mons.iter())).filter(|m|m.species==SPECIES).collect();
                assert_eq!(caught.len(),(attempt+1)as usize);
                assert!(caught.iter().all(|m|m.capture_ball=="STUDIO_BALL"&&m.nickname.is_empty()));
                assert_eq!(g.party.len(),start_party+if full_party{0}else{(attempt+1)as usize});
                assert_eq!(g.pc_boxes.iter().map(|b|b.mons.len()).sum::<usize>(),start_boxes+if full_party{(attempt+1)as usize}else{0});
                let saved=g.to_save();let json=saved.to_json();let mut resumed=game_on("PalletTown",8,9);
                resumed.load_save(&firered_data::SaveState::from_json(&json).unwrap());
                assert_eq!(resumed.party,g.party);assert_eq!(resumed.pc_boxes,g.pc_boxes);
                assert_eq!(resumed.dex_caught,g.dex_caught);assert_eq!(resumed.dex_seen,g.dex_seen);
                assert_eq!(resumed.current_map_name(),"Route1");assert_eq!(resumed.pokedex.habitats().locate(SPECIES).unwrap(),(3,page,slot));
                g=resumed;
            }
        }
    }


    #[test]
    fn studio_authored_habitat_saved_catalog_menu_registration_and_old_save() {
        use crate::battle::MenuState;
        let mut g=game_on("PalletTown",8,9);
        let mut old=g.to_save();old.story_flags.push("got_pokedex".into());
        old.dex_seen=vec!["PIDGEY".into()];old.dex_caught=old.dex_seen.clone();let original=old.clone();
        g.load_save(&old);assert_eq!(old,original);
        assert_eq!(g.pokedex.habitats().locate("PIDGEY").unwrap().0,8);
        let (category,page,_)=g.pokedex.habitats().locate("STUDIO_HABITAT_BIRD").unwrap();assert_eq!(category,3);
        assert!(!g.pokedex.habitats().is_unlocked(1,|s|g.dex_seen.iter().any(|v|v==s)),"old forest classification must no longer unlock");
        g.dex_catch("STUDIO_HABITAT_BIRD");
        press(&mut g,GbButton::Start);menu_cursor_to(&mut g,"POKéDEX");press(&mut g,GbButton::A);
        for _ in 0..4{press(&mut g,GbButton::Down);}press(&mut g,GbButton::A);
        assert_eq!(g.menu.as_ref().unwrap().state,MenuState::DexCategory);assert_eq!(g.menu.as_ref().unwrap().dex_category,3);assert_eq!(g.menu.as_ref().unwrap().dex_page,page);
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb);fb.save_png(std::path::Path::new("/tmp/studio-habitat-category-game.png")).unwrap();
        press(&mut g,GbButton::A);assert_eq!(g.menu.as_ref().unwrap().state,MenuState::DexDetail);assert_eq!(g.menu.as_ref().unwrap().detail_species.as_deref(),Some("STUDIO_HABITAT_BIRD"));g.draw(&mut fb);fb.save_png(std::path::Path::new("/tmp/studio-habitat-detail-game.png")).unwrap();
        g.menu=None;g.open_dex_entry("STUDIO_HABITAT_BIRD");let registration=g.menu.as_ref().unwrap().dex_registration.as_ref().unwrap();assert_eq!((registration.category,registration.page),(3,page));
        for _ in 0..120{g.update(&InputState::new());}g.draw(&mut fb);fb.save_png(std::path::Path::new("/tmp/studio-habitat-registration-game.png")).unwrap();
        let saved=g.to_save();let mut resumed=game_on("PalletTown",8,9);resumed.load_save(&firered_data::SaveState::from_json(&saved.to_json()).unwrap());assert_eq!(resumed.dex_seen,g.dex_seen);assert_eq!(resumed.dex_caught,g.dex_caught);assert_eq!(resumed.pokedex.habitats().locate("STUDIO_HABITAT_BIRD").unwrap().0,3);
    }

    #[test]
    fn studio_authored_shop_layout_buy_sell_scroll_and_reload() {
        assert!(crate::studio_ui::shop().is_some());
        assert_eq!(crate::studio_ui::shop_rows(false),4);assert_eq!(crate::studio_ui::shop_rows(true),3);
        let mut g=game_on("CeruleanCity_Mart",2,4);g.money=3000;
        press(&mut g,GbButton::Up);press(&mut g,GbButton::A);
        assert!(g.shop.is_some());
        let item=g.shop.as_ref().unwrap().stock[0].clone();let count=g.bag.count(&item);
        let price=g.shop.as_ref().unwrap().items.get(&item).unwrap().price as u32;
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        g.draw(&mut fb);
        assert_eq!(fb.get_pixel(13,13).unwrap(),Rgba::rgb(239,232,208),"money window at authored origin");
        fb.save_png(std::path::Path::new("/tmp/studio-shop-browse-game.png")).unwrap();
        press(&mut g,GbButton::A);press(&mut g,GbButton::Up);
        assert_eq!(g.shop.as_ref().unwrap().debug_prompt().unwrap().1,2);
        g.draw(&mut fb);fb.save_png(std::path::Path::new("/tmp/studio-shop-quantity-game.png")).unwrap();
        press(&mut g,GbButton::A);assert_eq!(g.money,3000);assert_eq!(g.bag.count(&item),count);
        g.draw(&mut fb);assert_eq!(fb.get_pixel(169,65).unwrap(),Rgba::rgb(239,232,208));
        fb.save_png(std::path::Path::new("/tmp/studio-shop-confirm-game.png")).unwrap();
        press(&mut g,GbButton::Down);press(&mut g,GbButton::A); // NO returns to quantity.
        assert_eq!(g.money,3000);assert!(!g.shop.as_ref().unwrap().prompt.as_ref().unwrap().confirm);
        press(&mut g,GbButton::B);assert!(g.shop.as_ref().unwrap().prompt.is_none());
        g.draw(&mut fb);
        let mut fresh=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(255,0,255));
        g.draw(&mut fresh);assert_eq!(fb.data,fresh.data,"returning to list repaints every pixel; no previous dialog survives");
        press(&mut g,GbButton::A);press(&mut g,GbButton::Up);press(&mut g,GbButton::A);press(&mut g,GbButton::A);
        assert_eq!(g.money,3000-2*price);assert_eq!(g.bag.count(&item),count+2);
        press(&mut g,GbButton::A);press(&mut g,GbButton::Right);
        assert!(g.shop.as_ref().unwrap().sell);
        let sell_item=ShopMenu::sellable(&g.bag,&g.shop.as_ref().unwrap().items)[0].0.clone();
        let sell_price=g.shop.as_ref().unwrap().items.get(&sell_item).unwrap().price as u32/2;
        let before=g.bag.count(&sell_item);let funds=g.money;
        press(&mut g,GbButton::A);press(&mut g,GbButton::A);press(&mut g,GbButton::A);
        assert_eq!(g.money,funds+sell_price);assert_eq!(g.bag.count(&sell_item),before-1);
        press(&mut g,GbButton::B);press(&mut g,GbButton::B);assert!(g.shop.is_none());
        let saved=g.to_save();let mut resumed=game_on("CeruleanCity_Mart",2,4);
        resumed.load_save(&firered_data::SaveState::from_json(&saved.to_json()).unwrap());
        assert_eq!(resumed.money,g.money);assert_eq!(resumed.bag.slots,g.bag.slots);
        for (y,rows,len) in [(9,4,9),(7,3,6)] {
            let mut store=game_on("CeladonCity_DepartmentStore_2F",1,y);
            press(&mut store,GbButton::Up);press(&mut store,GbButton::A);
            assert_eq!(store.shop.as_ref().unwrap().debug_scroll(len),(0,rows,len+1-rows));
            for _ in 0..len {press(&mut store,GbButton::Down);}
            assert_eq!(store.shop.as_ref().unwrap().debug_cursor(),len);
            assert_eq!(store.shop.as_ref().unwrap().debug_scroll(len),(len+1-rows,rows,len+1-rows));
            store.draw(&mut fb);fb.save_png(std::path::Path::new(if y==7{"/tmp/studio-shop-tm-game.png"}else{"/tmp/studio-shop-scroll-game.png"})).unwrap();
            press(&mut store,GbButton::A);assert!(store.shop.is_none());
        }
    }

    #[test]
    fn studio_authored_pc_layout_deposit_withdraw_and_reload() {
        let style=crate::studio_ui::pc_storage().expect("enabled PC style");
        assert!(!style.scroll_background);
        assert_eq!(crate::studio_ui::pc_slot(29),(198,120));
        let mut g=game_on("Route4_PokemonCenter_1F",11,2);
        let mut mon=firered_data::Mon::new(&g.pokedex,"CHARMANDER",12,&["SCRATCH","GROWL"]);
        mon.nickname="SPARK".into();mon.pp_ups=[1,0,0,0];mon.moves[0].1=7;
        g.party=vec![mon.clone(),firered_data::Mon::new(&g.pokedex,"PIDGEY",8,&["TACKLE"])];
        enter_pc_boxes(&mut g);
        press(&mut g,GbButton::A);
        assert_eq!(g.pc_boxes[0].mons,vec![mon.clone()]);
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        // Keep selection on the party so only a box icon changes between renders.
        g.pc_menu.as_mut().unwrap().cursor=0;
        g.draw(&mut fb);let occupied=fb.data.clone();
        g.pc_boxes[0].mons.clear();g.draw(&mut fb);
        let mut changed=0;
        for y in 0..160usize {for x in 0..240usize {
            let i=(y*240+x)*4;if occupied[i..i+4]!=fb.data[i..i+4] {
                assert!((88..120).contains(&x)&&(32..64).contains(&y),"icon outside authored cell: {x},{y}");changed+=1;
            }
        }}
        assert!(changed>20,"native icon moves into authored slot");
        assert!(fb.data.chunks_exact(4).any(|p|p[..3]==[18,52,86]),"authored background palette appears");
        // Background remains fixed even as the PC frame counter changes.
        let field=fb.data.clone();g.pc_menu.as_mut().unwrap().storage_frame+=6;g.draw(&mut fb);
        for y in 140..160usize {for x in 0..80usize {let i=(y*240+x)*4;assert_eq!(field[i..i+4],fb.data[i..i+4]);}}
        g.pc_boxes[0].mons=vec![mon.clone()];
        g.pc_menu.as_mut().unwrap().cursor=g.party.len();
        g.draw(&mut fb);fb.save_png(std::path::Path::new("/tmp/studio-pc-game.png")).unwrap();
        press(&mut g,GbButton::A);assert!(g.pc_boxes[0].mons.is_empty());assert_eq!(g.party.last(),Some(&mon));
        // Deposit into a different box via actual grid-edge navigation.
        g.pc_menu.as_mut().unwrap().cursor=g.party.len()+5;press(&mut g,GbButton::Right);
        assert_eq!(g.pc_box_cursor,1);
        g.pc_menu.as_mut().unwrap().cursor=g.party.len()-1;press(&mut g,GbButton::A);
        assert_eq!(g.pc_boxes[1].mons,vec![mon.clone()]);
        let saved=g.to_save();let mut resumed=game_on("Route4_PokemonCenter_1F",11,2);
        resumed.load_save(&firered_data::SaveState::from_json(&saved.to_json()).unwrap());
        assert_eq!(resumed.pc_boxes[1].mons,vec![mon]);assert_eq!(resumed.party,g.party);
    }

    #[test]
    fn studio_authored_summary_input_flip_swap_return_and_save() {
        use crate::battle::MenuState;
        assert!(crate::studio_ui::summary().is_some());
        let mut g=game_on("Route1",10,6);
        let mut mon=firered_data::Mon::new(&g.pokedex,"CHARMANDER",12,&["SCRATCH","GROWL","EMBER"]);
        mon.pp_ups=[1,0,2,0];mon.moves[0].1=7;mon.moves[1].1=9;let before=mon.clone();g.party=vec![mon];
        press(&mut g,GbButton::Start);menu_cursor_to(&mut g,"POKéMON");press(&mut g,GbButton::A);pump_menu_entry(&mut g);
        press(&mut g,GbButton::A);press(&mut g,GbButton::A);
        assert_eq!(g.menu.as_ref().unwrap().state,MenuState::Summary);
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        g.draw(&mut fb);fb.save_png(std::path::Path::new("/tmp/studio-summary-info-game.png")).unwrap();
        let info=fb.data.clone();
        press(&mut g,GbButton::Right);idle_frames(&mut g,8);g.draw(&mut fb);let during=fb.data.clone();
        idle_frames(&mut g,40);assert_eq!(g.menu.as_ref().unwrap().summary_page,crate::summary::Page::Skills);
        g.draw(&mut fb);assert_ne!(during,info);assert_ne!(during,fb.data);
        fb.save_png(std::path::Path::new("/tmp/studio-summary-skills-game.png")).unwrap();
        press(&mut g,GbButton::Right);idle_frames(&mut g,40);
        assert_eq!(g.menu.as_ref().unwrap().summary_page,crate::summary::Page::Moves);
        press(&mut g,GbButton::A);assert_eq!(g.menu.as_ref().unwrap().summary_page,crate::summary::Page::MovesInfo);
        press(&mut g,GbButton::A);assert_eq!(g.menu.as_ref().unwrap().summary_swap,Some(0));
        idle_frames(&mut g,60);press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
        assert_eq!(g.menu.as_ref().unwrap().summary_swap,None);
        let mut expected=before;expected.moves.swap(0,1);expected.pp_ups.swap(0,1);
        assert_eq!(g.party[0],expected,"only slots and their PP bonuses change");
        g.draw(&mut fb);fb.save_png(std::path::Path::new("/tmp/studio-summary-move-game.png")).unwrap();
        press(&mut g,GbButton::B);pump_menu_entry(&mut g);
        assert_eq!(g.menu.as_ref().unwrap().state,MenuState::Party);
        let saved=g.to_save();let mut resumed=game_on("Route1",10,6);
        resumed.load_save(&firered_data::SaveState::from_json(&saved.to_json()).unwrap());assert_eq!(resumed.party[0],expected);
        // The same enabled presentation preserves the egg-only page restriction.
        let mut egg=expected.clone();egg.is_egg=true;egg.egg_steps=3;resumed.party=vec![egg];
        press(&mut resumed,GbButton::Start);menu_cursor_to(&mut resumed,"POKéMON");press(&mut resumed,GbButton::A);pump_menu_entry(&mut resumed);
        press(&mut resumed,GbButton::A);press(&mut resumed,GbButton::A);press(&mut resumed,GbButton::Right);idle_frames(&mut resumed,40);
        assert_eq!(resumed.menu.as_ref().unwrap().summary_page,crate::summary::Page::Info);
        resumed.draw(&mut fb);fb.save_png(std::path::Path::new("/tmp/studio-summary-egg-game.png")).unwrap();
    }

    #[test]
    fn studio_authored_species_delete_preserves_saved_individuals_and_battle() {
        const OLD:&str="STUDIO_RUNTIME_DELETED_SPECIES";
        const ALIAS:&str="STUDIO_RUNTIME_SPECIES_BEFORE_DELETE";
        let mut g=game_on("PalletTown",8,9);let mut saved=g.to_save();
        assert!(g.pokedex.species(OLD).is_none());assert!(g.pokedex.species(ALIAS).is_none());
        assert!(!firered_data::studio_species::custom_names().iter().any(|n|n==OLD));
        let index=g.pokedex.national_no(OLD).unwrap();
        assert_eq!(g.pokedex.national_no("STUDIO_RUNTIME_AFTER_SPECIES_DELETE"),Some(index+1));
        let mut mon=firered_data::Mon::new_with_ivs(&g.pokedex,"PIDGEY",30,&["TACKLE","GROWL"],[1,2,3,4,5,6]);
        mon.species=ALIAS.into();mon.nickname="KEEP ME".into();mon.evs=[10,20,30,40,50,60];
        mon.nature=3;mon.personality=123456;mon.exp=22716;mon.hp=mon.max_hp/2;
        mon.pp_ups=[1,2,0,0];mon.moves[0].1=7;mon.held_item=Some("ORAN_BERRY".into());
        saved.party=vec![mon.clone()];saved.pc_boxes=vec![firered_data::save::PcBox{name:"KEEP BOX".into(),wallpaper:0,mons:vec![mon.clone()]}];
        saved.daycare=Some(firered_data::save::DaycareSlot{mon:mon.clone(),steps:37});
        saved.daycare2=Some(firered_data::save::DaycareSlot{mon:mon.clone(),steps:73});
        let mut egg=mon.clone();egg.is_egg=true;egg.egg_steps=13;saved.daycare_egg=Some(egg);
        saved.dex_seen=vec![ALIAS.into(),OLD.into(),"BULBASAUR".into()];saved.dex_caught=saved.dex_seen.clone();
        saved.hall_of_fame=vec![vec![(OLD.into(),30)]];let original=saved.clone();
        g.load_save(&saved);assert_eq!(saved,original);
        let migrated=g.to_save();
        for m in [&migrated.party[0],&migrated.pc_boxes[0].mons[0],&migrated.daycare.as_ref().unwrap().mon,
            &migrated.daycare2.as_ref().unwrap().mon,migrated.daycare_egg.as_ref().unwrap()] {
            assert_eq!(m.species,"BULBASAUR");assert_eq!(m.nickname,mon.nickname);assert_eq!(m.moves,mon.moves);
            assert_eq!(m.pp_ups,mon.pp_ups);assert_eq!(m.ivs,mon.ivs);assert_eq!(m.evs,mon.evs);
            assert_eq!(m.personality,mon.personality);assert_eq!(m.nature,mon.nature);assert_eq!(m.held_item,mon.held_item);
            assert_eq!(m.exp,23027);assert_eq!(m.level,30);
            assert_eq!(m.type_ids,vec![g.pokedex.type_id("TYPE_GRASS").unwrap(),g.pokedex.type_id("TYPE_POISON").unwrap()]);
            assert_eq!(m.hp,((mon.hp as u64*m.max_hp as u64)/mon.max_hp as u64).max(1) as u16);
        }
        assert_eq!(migrated.daycare.as_ref().unwrap().steps,37);assert_eq!(migrated.daycare2.as_ref().unwrap().steps,73);
        assert!(migrated.daycare_egg.as_ref().unwrap().is_egg);assert_eq!(migrated.daycare_egg.as_ref().unwrap().egg_steps,13);
        assert_eq!(migrated.dex_seen.iter().filter(|n|n.as_str()=="BULBASAUR").count(),1);
        assert!(!migrated.dex_seen.iter().chain(&migrated.dex_caught).any(|n|n==OLD||n==ALIAS));
        assert_eq!(migrated.hall_of_fame[0][0].0,"BULBASAUR");
        assert!(firered_data::IconDb::shared().front("BULBASAUR").is_some());
        let mut resumed=game_on("PalletTown",8,9);resumed.load_save(&firered_data::SaveState::from_json(&migrated.to_json()).unwrap());
        assert_eq!(resumed.party,g.party);assert_eq!(resumed.to_save().pc_boxes,migrated.pc_boxes);
        resumed.start_wild_battle("RATTATA",5);
        assert_eq!(resumed.battle.as_ref().unwrap().player.species,"BULBASAUR");
        let pp=resumed.battle.as_ref().unwrap().player.moves[0].1;
        for _ in 0..240 {press(&mut resumed,GbButton::A);if resumed.battle.as_ref().is_none_or(|b|b.player.moves[0].1<pp){break;}}
        assert!(resumed.battle.as_ref().is_none_or(|b|b.player.moves[0].1<pp),"migrated party must be able to use a move");
    }

    #[test]
    fn studio_authored_item_delete_discards_old_inventory_without_losing_mon() {
        const OLD:&str="STUDIO_RUNTIME_DELETED_ITEM";
        let mut g=game_on("PalletTown",8,9);let mut saved=g.to_save();
        saved.bag.slots=vec![(OLD.into(),7),("POTION".into(),3)];
        saved.pc_items.slots=vec![(OLD.into(),42),("ANTIDOTE".into(),2)];
        saved.party[0].held_item=Some(OLD.into());saved.party[0].capture_ball=OLD.into();
        let mut expected=saved.party[0].clone();expected.held_item=None;expected.capture_ball="GREAT_BALL".into();
        let before=saved.clone();g.load_save(&saved);assert_eq!(saved,before);
        assert_eq!(g.party[0],expected);assert_eq!(g.bag.count(OLD),0);assert_eq!(g.bag.count("POTION"),3);
        assert!(!g.bag.add(OLD,1));assert!(!g.bag.can_add(OLD,1));
        let db=firered_data::ItemDb::shared();assert!(db.get(OLD).is_none());
        let tombstone=db.iter().position(|r|r.name==OLD).unwrap();
        assert_eq!(db.iter().nth(tombstone+1).unwrap().name,"STUDIO_RUNTIME_AFTER_DELETE");
        let migrated=g.to_save();assert_eq!(migrated.pc_items.count(OLD),0);assert_eq!(migrated.pc_items.count("ANTIDOTE"),2);
        let mut resumed=game_on("PalletTown",8,9);resumed.load_save(&firered_data::SaveState::from_json(&migrated.to_json()).unwrap());
        assert_eq!(resumed.party[0],expected);assert_eq!(resumed.bag,g.bag);
    }

    #[test]
    fn studio_authored_deleted_ability_restores_native_replacement() {
        let mut g=game_on("Route1",10,6);let mut mon=firered_data::Mon::new(&g.pokedex,"STUDIO_RETIRED_AURA_BIRD",30,&["EMBER"]);
        assert_eq!(mon.ability.as_deref(),Some("BLAZE"));mon.ability=Some("STUDIO_RETIRED_AURA".into());mon.hp=7;mon.nickname="AURA".into();
        let mut saved=g.to_save();saved.party=vec![mon.clone()];mon.ability=Some("STUDIO_RETIRED_AURA_MIDDLE".into());saved.pc_boxes[0].mons=vec![mon.clone()];
        g.load_save(&firered_data::SaveState::from_json(&saved.to_json()).unwrap());mon.ability=Some("BLAZE".into());
        assert_eq!(g.party[0],mon);assert_eq!(g.to_save().pc_boxes[0].mons[0],mon);
        let mut resumed=game_on("PalletTown",8,9);resumed.load_save(&firered_data::SaveState::from_json(&g.to_save().to_json()).unwrap());assert_eq!(resumed.party[0],mon);
        resumed.start_wild_battle("RATTATA",5);assert_eq!(resumed.battle.as_ref().unwrap().player.ability.as_deref(),Some("BLAZE"));
        assert!(firered_data::studio_abilities::get("STUDIO_RETIRED_AURA").is_none());assert!(firered_data::studio_abilities::get("STUDIO_RETIRED_AURA_MIDDLE").is_none());
    }

    #[test]
    fn studio_authored_ability_rename_loads_all_storage_and_battles() {
        const OLD:&str="STUDIO_LEGACY_CLIMATE";const MIDDLE:&str="STUDIO_MIDDLE_CLIMATE";const NEW:&str="STUDIO_FINAL_CLIMATE";
        let mut g=game_on("Route1",10,6);
        let mut individual=firered_data::Mon::new(&g.pokedex,"STUDIO_CLIMATE_BIRD",30,&["TACKLE"]);
        assert_eq!(individual.ability.as_deref(),Some(NEW));
        individual.ability=Some(OLD.into());individual.nickname="MY BIRD".into();individual.hp=17;
        let mut saved=g.to_save();saved.party=vec![individual.clone()];
        saved.pc_boxes[0].mons=vec![individual.clone()];
        saved.daycare=Some(firered_data::save::DaycareSlot{mon:individual.clone(),steps:37});
        let mut middle=individual.clone();middle.ability=Some(MIDDLE.into());
        saved.daycare2=Some(firered_data::save::DaycareSlot{mon:middle.clone(),steps:73});
        middle.is_egg=true;middle.egg_steps=13;saved.daycare_egg=Some(middle.clone());
        let before=saved.clone();g.load_save(&firered_data::SaveState::from_json(&saved.to_json()).unwrap());assert_eq!(saved,before);
        let migrated=g.to_save();let mut expected=individual.clone();expected.ability=Some(NEW.into());
        assert_eq!(migrated.party[0],expected);assert_eq!(migrated.pc_boxes[0].mons[0],expected);
        assert_eq!(migrated.daycare.as_ref().unwrap().mon,expected);assert_eq!(migrated.daycare2.as_ref().unwrap().mon,expected);
        middle.ability=Some(NEW.into());assert_eq!(*migrated.daycare_egg.as_ref().unwrap(),middle);
        assert_eq!(migrated.daycare.as_ref().unwrap().steps,37);assert_eq!(migrated.daycare2.as_ref().unwrap().steps,73);
        let mut loaded=game_on("PalletTown",8,9);loaded.load_save(&firered_data::SaveState::from_json(&migrated.to_json()).unwrap());
        assert_eq!(loaded.party,migrated.party);assert_eq!(loaded.to_save().pc_boxes,migrated.pc_boxes);
        assert_eq!(firered_data::studio_abilities::display_name(NEW),"CLIMATE POWER");assert!(firered_data::studio_abilities::get(OLD).is_none());
        loaded.start_wild_battle("RATTATA",5);assert_eq!(loaded.battle.as_ref().unwrap().player.ability.as_deref(),Some(NEW));
        let pp=loaded.battle.as_ref().unwrap().player.moves[0].1;
        for _ in 0..240 {press(&mut loaded,GbButton::A);if loaded.battle.as_ref().is_none_or(|b|b.player.moves[0].1<pp){break;}}
        assert!(loaded.battle.as_ref().is_none_or(|b|b.player.moves[0].1<pp));
    }

    #[test]
    fn studio_authored_item_rename_restores_bag_held_and_script() {
        const OLD:&str="STUDIO_RUNTIME_ITEM_OLD";const NEW:&str="STUDIO_RUNTIME_ITEM_NEW";
        let mut g=game_on("PalletTown",8,9);let mut saved=g.to_save();
        saved.bag.slots=vec![(OLD.into(),7)];saved.pc_items.slots=vec![(OLD.into(),42)];
        saved.party[0].held_item=Some(OLD.into());saved.party[0].capture_ball=OLD.into();
        let before=saved.clone();g.load_save(&saved);assert_eq!(saved,before);
        assert_eq!(g.bag.count(NEW),7);assert_eq!(g.bag.count(OLD),0);
        let migrated=g.to_save();assert_eq!(migrated.pc_items.count(NEW),42);
        assert_eq!(migrated.party[0].held_item.as_deref(),Some(NEW));assert_eq!(migrated.party[0].capture_ball,NEW);
        let mut resumed=game_on("PalletTown",8,9);
        resumed.load_save(&firered_data::SaveState::from_json(&migrated.to_json()).unwrap());
        assert_eq!(resumed.party[0],g.party[0]);assert_eq!(resumed.bag.count(NEW),7);
        assert!(resumed.start_script("Studio_Runtime_RenamedItem",None));idle_frames(&mut resumed,20);
        assert_eq!(resumed.bag.count(NEW),9);assert_eq!(resumed.bag.count(OLD),0);
    }

    #[test]
    fn studio_authored_move_rename_restores_pp_script_and_animation() {
        const OLD:&str="STUDIO_RUNTIME_MOVE_OLD";
        const NEW:&str="STUDIO_RUNTIME_MOVE_NEW";
        let mut g=game_on("PalletTown",8,9);
        let mut mon=firered_data::Mon::new(&g.pokedex,"PIDGEY",8,&[NEW,"TACKLE"]);
        mon.moves[0].0=OLD.into();mon.moves[0].1=3;mon.pp_ups=[2,1,0,0];
        mon.known_moves=vec![OLD.into(),"TACKLE".into()];
        let mut saved=g.to_save();saved.party=vec![mon.clone()];
        saved.pc_boxes=vec![firered_data::save::PcBox{name:OLD.into(),wallpaper:0,mons:vec![mon.clone()]}];
        saved.daycare=Some(firered_data::save::DaycareSlot{mon:mon.clone(),steps:37});
        let before=saved.clone();g.load_save(&saved);assert_eq!(saved,before);
        let mut expected=mon;expected.moves[0].0=NEW.into();expected.known_moves[0]=NEW.into();
        let migrated=g.to_save();assert_eq!(migrated.party[0],expected);
        assert_eq!(migrated.pc_boxes[0].mons[0],expected);
        assert_eq!(migrated.daycare.as_ref().unwrap().mon,expected);
        let mut resumed=game_on("PalletTown",8,9);
        resumed.load_save(&firered_data::SaveState::from_json(&migrated.to_json()).unwrap());
        assert_eq!(resumed.party[0],expected);
        assert!(resumed.start_script("Studio_Runtime_RenamedMove",None));idle_frames(&mut resumed,20);
        assert_eq!(resumed.party[0].moves[1].0,NEW);
        let anims=firered_data::move_anims::MoveAnimsDb::shared();
        assert!(anims.script_for(OLD).is_none());assert!(anims.script_for(NEW).is_some());
        assert_eq!(anims.script_for(NEW),anims.script_for("EMBER"));
    }

    #[test]
    fn studio_authored_species_rename_restores_save_and_gift_script() {
        const OLD:&str="STUDIO_RUNTIME_RENAME_OLD";
        const NEW:&str="STUDIO_RUNTIME_RENAME_NEW";
        let mut g=game_on("PalletTown",8,9);
        assert!(g.pokedex.species(OLD).is_none());assert!(g.pokedex.species(NEW).is_some());
        let mut mon=firered_data::Mon::new(&g.pokedex,NEW,8,&["TACKLE"]);
        mon.species=OLD.into();mon.nickname=OLD.into();mon.hp=3;
        let mut saved=g.to_save();saved.party=vec![mon.clone()];
        saved.pc_boxes=vec![firered_data::save::PcBox{name:OLD.into(),wallpaper:0,mons:vec![mon.clone()]}];
        saved.daycare=Some(firered_data::save::DaycareSlot{mon:mon.clone(),steps:37});
        saved.daycare2=Some(firered_data::save::DaycareSlot{mon:mon.clone(),steps:73});
        let mut egg=mon.clone();egg.is_egg=true;egg.egg_steps=13;saved.daycare_egg=Some(egg);
        saved.dex_seen=vec![OLD.into()];saved.dex_caught=vec![OLD.into()];
        saved.hall_of_fame=vec![vec![(OLD.into(),8)]];let before=saved.clone();
        g.load_save(&saved);assert_eq!(saved,before);
        let migrated=g.to_save();assert_eq!(migrated.party[0].species,NEW);
        assert_eq!(migrated.party[0].hp,3);assert_eq!(migrated.party[0].nickname,OLD);
        assert_eq!(migrated.pc_boxes[0].mons[0].species,NEW);
        assert_eq!(migrated.daycare.as_ref().unwrap().mon.species,NEW);
        assert_eq!(migrated.daycare2.as_ref().unwrap().mon.species,NEW);
        assert_eq!(migrated.daycare_egg.as_ref().unwrap().species,NEW);
        assert_eq!(migrated.daycare_egg.as_ref().unwrap().egg_steps,13);
        assert_eq!(migrated.hall_of_fame[0][0].0,NEW);
        assert!(migrated.dex_seen.iter().any(|s|s==NEW));assert!(!migrated.dex_seen.iter().any(|s|s==OLD));
        let mut resumed=game_on("PalletTown",8,9);
        resumed.load_save(&firered_data::SaveState::from_json(&migrated.to_json()).unwrap());
        assert_eq!(resumed.party[0],g.party[0]);
        assert!(resumed.start_script("Studio_Runtime_RenamedGift",None));idle_frames(&mut resumed,20);
        assert_eq!(resumed.party.len(),2);assert_eq!(resumed.party[1].species,NEW);
        assert_eq!(resumed.party[1].level,5);
        let icons=firered_data::IconDb::shared();
        assert_eq!(&icons.front(NEW).unwrap()[..4],&[0,255,0,255]);
    }

    #[test]
    fn studio_authored_deleted_map_relocates_old_save_and_checkpoint() {
        const OLD: &str="Johto_Studio_Delete_Old";
        const MIDDLE: &str="Johto_Studio_Delete_Middle";
        const SAFE: &str="Johto_Studio_Delete_Safe";
        assert!(!firered_data::maps::GameMap::available().contains(&OLD));
        assert!(!firered_data::maps::GameMap::available().contains(&MIDDLE));
        assert_eq!(firered_data::maps::GameMap::load(OLD).unwrap().name(),SAFE);
        let mut g=game_on("PalletTown",8,9);let mut old=g.to_save();
        old.map=OLD.into();old.x=20;old.y=15;
        old.last_heal=Some((MIDDLE.into(),22,16));old.last_heal_id=Some("REMOVED_CAMP".into());
        old.dynamic_warp_origin=Some((OLD.into(),21,15));old.escape_warp=Some((MIDDLE.into(),23,17));
        old.boulder_moves=vec![firered_data::save::BoulderMove{map:OLD.into(),x:1,y:1,nx:2,ny:1},firered_data::save::BoulderMove{map:"MtMoon_1F".into(),x:1,y:1,nx:2,ny:1}];
        let original=old.clone();g.load_save(&old);
        assert_eq!(old,original);assert_eq!(g.map.name(),SAFE);assert_eq!(g.actor.tile(),(3,4));
        assert_eq!(g.last_heal,Some((SAFE.into(),3,4)));assert_eq!(g.last_heal_id,None);
        assert_eq!(g.dynamic_warp_origin,Some((SAFE.into(),3,4)));assert_eq!(g.escape_warp,Some((SAFE.into(),3,4)));
        assert_eq!(g.boulder_moves.len(),1);assert_eq!(g.boulder_moves[0].map,"MtMoon_1F");
        assert_eq!(g.party,old.party);assert_eq!(g.bag,old.bag);
        let saved=g.to_save();g.load_save(&firered_data::SaveState::from_json(&saved.to_json()).unwrap());
        assert_eq!(g.actor.tile(),(3,4));assert_eq!(g.map.name(),SAFE);
        let mut demo=crate::johto::JohtoDemo::new().unwrap();
        assert!(demo.restore_review_checkpoint(&serde_json::json!({"version":1,"map":OLD,"x":20,"y":15,"facing":"right","night":true}).to_string()));
        assert_eq!(demo.game.current_map_name(),SAFE);assert_eq!(demo.game.review_pose(),((3,4),Direction::Right));
        for _ in 0..24 {let mut input=InputState::new();input.press(GbButton::Right);g.update(&input);}
        assert!(g.actor.tile().0>3,"player can continue walking after migration");
    }

    #[test]
    fn studio_authored_map_rename_preserves_travel_save_and_review() {
        const OLD: &str="Johto_Studio_Rename_Old";
        const NEW: &str="Johto_Studio_Rename_Final";
        const PEER: &str="Johto_Studio_Rename_Peer";
        assert!(!firered_data::maps::GameMap::available().contains(&OLD));
        assert_eq!(firered_data::maps::GameMap::load(OLD).unwrap().name(),NEW);
        assert_eq!(firered_data::maps::GameMap::name_of_map_id(OLD),Some(NEW));
        let mut g=game_on(PEER,7,3);
        for _ in 0..32 {let mut input=InputState::new();input.press(GbButton::Right);g.update(&input);if g.map.name()==NEW{break;}}
        assert_eq!(g.map.name(),NEW,"incoming connection migrates");
        assert_eq!(g.events.warps[0].dest_map_name.as_deref(),Some(PEER));
        let mut old=g.to_save();old.map=OLD.into();old.x=3;old.y=3;
        old.last_heal=Some((OLD.into(),4,4));old.last_heal_id=Some("STUDIO_RENAMED_CAMP".into());
        old.escape_warp=Some((OLD.into(),5,5));old.dynamic_warp_origin=Some((OLD.into(),6,6));
        let original=old.clone();g.load_save(&old);
        assert_eq!(old,original,"loading must not modify the caller's old save");
        assert_eq!(g.map.name(),NEW);assert_eq!(g.actor.tile(),(3,3));
        assert_eq!(g.last_heal.as_ref().unwrap().0,NEW);
        assert_eq!(g.escape_warp.as_ref().unwrap().0,NEW);
        assert_eq!(g.dynamic_warp_origin.as_ref().unwrap().0,NEW);
        let current=g.to_save();g.load_save(&current);assert_eq!(g.map.name(),NEW);
        g.enter_map(PEER,3,3);assert!(g.start_script("Studio_MapRename_Warp",None));idle_frames(&mut g,10);
        assert_eq!(g.map.name(),NEW,"renamed custom script warp operand resolves");
        assert_eq!(g.actor.tile(),(3,3));
        let mut review=crate::johto::JohtoDemo::new().unwrap();
        assert!(review.restore_review_checkpoint(&serde_json::json!({"version":1,"map":OLD,"x":3,"y":3,"facing":"left","night":false}).to_string()));
        assert_eq!(review.game.current_map_name(),NEW);
        assert_eq!(review.game.review_pose(),((3,3),Direction::Left));
    }

    #[test]
    fn studio_authored_party_layout_preserves_selection_and_actions() {
        use crate::party_menu::{PartyScreen,ActionMenu};
        use firered_data::party_menu as pm;
        let style=crate::studio_ui::party_menu().expect("party schema has its own scene type");
        assert_eq!(style.origin(pm::Layout::Single,0),(16,40));
        assert_eq!(style.origin(pm::Layout::Double,0),(16,8));
        assert_eq!(style.origin(pm::Layout::Double,1),(16,64));
        let mut g=game_on("Route1",12,6);g.party.push(firered_data::Mon::new(&g.pokedex,"PIDGEY",8,&["TACKLE"]));
        g.party[1].hp=0;g.party[0].held_item=Some("ORAN_BERRY".into());
        let refs=g.party.iter().collect::<Vec<_>>();
        for layout in [pm::Layout::Single,pm::Layout::Double] {
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
            let mut screen=PartyScreen{party:&refs,slot_id:Some(0),on_field:&[0],age:0,message:"Choose a POKeMON.",action_menu:None,move_window:None,field_move_desc:None};
            crate::party_menu::draw(&mut fb,layout,&screen);let selected=fb.data.clone();
            assert!(fb.data.chunks_exact(4).filter(|p|p[..3]==[232,200,144]).count()>20,"native selected-card colours use the authored palette");
            fb.save_png(std::path::Path::new(if matches!(layout,pm::Layout::Single){"/tmp/studio-party-single-game.png"}else{"/tmp/studio-party-double-game.png"})).unwrap();
            // Animated icon follows the translated card and keeps native colours.
            screen.age=8;crate::party_menu::draw(&mut fb,layout,&screen);assert_ne!(fb.data,selected);
            screen.age=0;screen.slot_id=Some(1);crate::party_menu::draw(&mut fb,layout,&screen);assert_ne!(fb.data,selected);
            screen.action_menu=Some(ActionMenu::rows(&["SUMMARY","SWITCH","CANCEL"],1));crate::party_menu::draw(&mut fb,layout,&screen);
        }
        press(&mut g,GbButton::Start);menu_cursor_to(&mut g,"POKéMON");
        // The authored root order has PARTY at row 2.
        while g.menu.as_ref().unwrap().cursor>2{press(&mut g,GbButton::Up);}
        while g.menu.as_ref().unwrap().cursor<2{press(&mut g,GbButton::Down);}
        press(&mut g,GbButton::A);pump_menu_entry(&mut g);
        assert_eq!(g.menu.as_ref().unwrap().state,crate::battle::MenuState::Party);
        press(&mut g,GbButton::Down);assert_eq!(g.menu.as_ref().unwrap().party_cursor,1);
        press(&mut g,GbButton::A);assert_eq!(g.menu.as_ref().unwrap().state,crate::battle::MenuState::MonMenu);
        press(&mut g,GbButton::B);assert_eq!(g.menu.as_ref().unwrap().state,crate::battle::MenuState::Party);
        press(&mut g,GbButton::B);for _ in 0..400{idle_frames(&mut g,1);if g.menu.as_ref().is_some_and(|m|m.state==crate::battle::MenuState::Root&&!m.root_locked()){break;}}
        assert_eq!(g.menu.as_ref().unwrap().state,crate::battle::MenuState::Root);
        menu_cursor_to(&mut g,"POKéMON");press(&mut g,GbButton::A);pump_menu_entry(&mut g);
        press(&mut g,GbButton::Up);press(&mut g,GbButton::A);press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
        assert_eq!(g.menu.as_ref().unwrap().party_grab,Some(0),"SWITCH grabs the correct member");
        press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
        assert_eq!(g.party[0].species,"PIDGEY");assert_eq!(g.party[1].species,"CHARMANDER");
    }


    #[test]
    fn studio_authored_bag_scroll_use_and_battle_actions() {
        use crate::battle::{MenuState,BattleBag,BattleBagAction};
        assert!(crate::studio_ui::bag_menu().is_some(),"bag must deserialize as bag, not HUD");
        let mut g=game_on("Route1",12,6);g.bag=firered_data::Bag::default();
        for name in ["ANTIDOTE","PARLYZ_HEAL","AWAKENING","BURN_HEAL","ICE_HEAL","REPEL","ESCAPE_ROPE","POTION"] {g.bag.add(name,2);}
        g.party[0].hp=g.party[0].max_hp.saturating_sub(12);
        open_bag(&mut g);for _ in 0..7{press(&mut g,GbButton::Down);}
        assert_eq!(g.menu.as_ref().unwrap().cursor,7);
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        g.draw(&mut fb);assert_eq!(fb.get_pixel(82,2),Some(Rgba::rgb(24,48,64)));
        let mut expected=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        crate::battle::draw_bag_page(&mut expected,&g.bag,&g.items,0,7);
        for y in 0..112 {for x in 0..240 {assert_eq!(fb.get_pixel(x,y),expected.get_pixel(x,y),"no stale absolute cursor");}}
        let mut last_rows=firered_data::Bag::default();for name in ["REPEL","ESCAPE_ROPE","POTION"]{last_rows.add(name,2);}
        crate::battle::draw_bag_page(&mut expected,&last_rows,&g.items,0,2);
        for y in 0..56 {for x in 80..240 {assert_eq!(fb.get_pixel(x,y),expected.get_pixel(x,y),"scroll must show last three actual items");}}
        fb.save_png(std::path::Path::new("/tmp/studio-bag-game.png")).unwrap();
        press(&mut g,GbButton::A);press(&mut g,GbButton::B);assert_eq!(g.menu.as_ref().unwrap().cursor,7);
        press(&mut g,GbButton::A);press(&mut g,GbButton::A);assert_eq!(g.menu.as_ref().unwrap().state,MenuState::Party);
        press(&mut g,GbButton::A);idle_frames(&mut g,14);
        assert_eq!(g.bag.count("POTION"),1);assert_eq!(g.party[0].hp,g.party[0].max_hp);
        // The battle overlay keeps USE identity even when the label says APPLY.
        let mut battle=BattleBag::new();battle.cursor=7;
        let hit=|b:&mut BattleBag,button| {let mut i=InputState::new();i.press(button);b.update(&i,&g.bag,&g.items)};
        assert!(matches!(hit(&mut battle,GbButton::A),BattleBagAction::None));
        assert!(matches!(hit(&mut battle,GbButton::A),BattleBagAction::Use(ref n) if n=="POTION"));
        hit(&mut battle,GbButton::Down);assert_eq!(battle.cursor,8);
        assert!(matches!(hit(&mut battle,GbButton::A),BattleBagAction::Close));
        hit(&mut battle,GbButton::Right);assert_eq!(battle.cursor,0);assert_eq!(battle.pocket,1);
        assert!(matches!(hit(&mut battle,GbButton::B),BattleBagAction::Close));
    }


    #[test]
    fn studio_authored_start_menu_routes_reordered_actions_and_returns() {
        use crate::battle::MenuState;
        // Authored order: BAG, PLAYER, PARTY, SAVE, OPTIONS, EXIT, DEX.
        for (index,state) in [(0,MenuState::Bag),(1,MenuState::Player),(2,MenuState::Party),(4,MenuState::Option)] {
            let mut g=game_on("PalletTown",8,9);press(&mut g,GbButton::Start);
            for _ in 0..index {press(&mut g,GbButton::Down);}
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
            g.draw(&mut fb);
            assert_eq!(fb.get_pixel(10,8),Some(Rgba::rgb(64,64,64)));
            assert_eq!(fb.get_pixel(12,10),Some(Rgba::rgb(24,48,64)));
            if index==4 {assert_eq!(g.menu.as_ref().unwrap().root_first,2);}
            if index==0 {fb.save_png(std::path::Path::new("/tmp/studio-start-menu-game.png")).unwrap();}
            press(&mut g,GbButton::A);pump_menu_entry(&mut g);
            assert_eq!(g.menu.as_ref().unwrap().state,state,"action identity follows the row");
            press(&mut g,GbButton::B);
            for _ in 0..400 {idle_frames(&mut g,1);if g.menu.as_ref().is_some_and(|m|m.state==MenuState::Root&&!m.root_locked()){break;}}
            assert_eq!(g.menu.as_ref().unwrap().state,MenuState::Root);
            assert_eq!(g.menu.as_ref().unwrap().cursor,index,"return restores the authored row");
            press(&mut g,GbButton::Start);assert!(g.menu.is_none());
        }
        let mut g=game_on("PalletTown",8,9);press(&mut g,GbButton::Start);
        for _ in 0..20 {press(&mut g,GbButton::Down);}
        assert_eq!(g.menu.as_ref().unwrap().cursor,6,"authored DEX remains reachable after EXIT");
        press(&mut g,GbButton::Up);
        press(&mut g,GbButton::A);assert!(g.menu.is_none(),"EXIT closes");
        press(&mut g,GbButton::Start);for _ in 0..3 {press(&mut g,GbButton::Down);}
        press(&mut g,GbButton::A);assert!(g.save_dialog.is_some(),"SAVE uses the real save dialogue");
    }

    #[test]
    fn studio_authored_external_gotos_do_not_return_to_skipped_statements() {
        for initial in [0,1] {
            let mut g=game_on("Studio_Runtime_Cave",4,4);
            g.set_var("VAR_STUDIO_FLOW_COUNT",initial);
            assert!(g.start_object_script("Studio_Runtime_Jump",None));
            for _ in 0..100 {g.update(&InputState::new());}
            assert!(g.script_run.is_none());
            assert_eq!(g.var_value("VAR_STUDIO_FLOW_COUNT"),1);
            assert_eq!(g.var_value("VAR_STUDIO_SHARED_RETURN"),1);
            assert_eq!(g.var_value("VAR_STUDIO_WRONG_LOCAL"),0);
        }
    }

    #[test]
    fn studio_authored_external_calls_return_and_keep_local_scope() {
        let mut g=game_on("Studio_Runtime_Cave",4,4);
        g.configure_script_trace(true,vec!["VAR_STUDIO_FLOW_COUNT".into()]);
        let source=g.studio_script_debug(&serde_json::json!({"cmd":"get_script_source","entry":"Studio_Runtime_Flow"})).unwrap();
        assert!(source["stmts"]["Studio_Runtime_Shared::Flow_Reward"].is_array());
        g.configure_script_breakpoints(vec![("Studio_Runtime_Flow".into(),"Studio_Runtime_Shared::Flow_Reward".into(),0)]).unwrap();
        g.actor.set_facing(Direction::Up);press(&mut g,GbButton::A);
        assert!(g.script_debug_paused);
        assert_eq!(g.var_value("VAR_STUDIO_FLOW_COUNT"),0);
        g.control_script_debugger("step_out").unwrap();
        for _ in 0..100 {g.update(&InputState::new());if g.script_debug_paused{break;}}
        assert!(g.script_debug_paused);
        assert_eq!(g.var_value("VAR_STUDIO_FLOW_COUNT"),1);
        assert_eq!(g.var_value("VAR_STUDIO_FLOW_RETURNED"),0,"caller has not resumed yet");
        g.control_script_debugger("detach").unwrap();
        for _ in 0..100 {g.update(&InputState::new());}
        assert_eq!(g.var_value("VAR_STUDIO_FLOW_RETURNED"),7);
        assert_eq!(g.var_value("VAR_STUDIO_SHARED_RETURN"),1);
        assert_eq!(g.var_value("VAR_STUDIO_WRONG_LOCAL"),0);
        assert!(g.has_flag("FLAG_STUDIO_FLOW_DONE"));
        assert!(g.script_run.is_none());
    }

    #[test]
    fn studio_authored_reward_full_bag_preserves_pending_completion() {
        let mut g=game_on("Studio_Runtime_Neighbor",2,5);
        g.bag=firered_data::Bag::default();g.bag.add("STUDIO_TONIC",999);
        assert!(g.start_object_script("Studio_Runtime_QuestReward",None));
        for _ in 0..2000 {
            press(&mut g,GbButton::A);
            if g.script_run.is_none(){break;}
        }
        assert!(g.script_run.is_none());
        assert_eq!(g.bag.count("STUDIO_TONIC"),999);
        assert!(!g.has_flag("FLAG_STUDIO_CHAPTER_DONE"));
        assert_eq!(g.var_value("VAR_RESULT"),0);
    }

    #[test]
    fn studio_authored_connected_quest_battle_reward_and_reload() {
        let width=GameMap::load("PalletTown").unwrap().map_width();
        let mut g=game_on("PalletTown",width as i32-1,5);
        g.party=vec![Mon::new(&g.pokedex,"STUDIO_BIRD",50,&["STUDIO_FLAME"])];
        let before=g.bag.count("STUDIO_TONIC");
        let theme=firered_data::sfx::id_of("AUDIO_RUNTIME_THEME").unwrap();
        let chime=firered_data::sfx::id_of("AUDIO_RUNTIME_CHIME").unwrap();
        step(&mut g,GbButton::Right,STEP);
        assert_eq!(g.current_map_name(),"Studio_Runtime_NewMap");
        for _ in 0..8 {step(&mut g,GbButton::Right,STEP);}
        assert_eq!(g.current_map_name(),"Studio_Runtime_Neighbor");
        for _ in 0..2 {step(&mut g,GbButton::Right,STEP);}
        assert_eq!(g.actor.tile(),(2,5));
        idle_frames(&mut g,40);
        assert_eq!(g.sfx.current_bgm(),Some(theme),"connected map starts authored music");
        // Save and reload before interacting: the new map and authored party persist.
        let save=firered_data::save::SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut g=FireRedGame::new("PalletTown").unwrap();g.load_save(&save);
        assert_eq!(g.current_map_name(),"Studio_Runtime_Neighbor");
        idle_frames(&mut g,40);
        assert_eq!(g.sfx.current_bgm(),Some(theme),"loading chapter restores its music");
        g.actor.set_facing(Direction::Up);press(&mut g,GbButton::A);
        let mut fought=false;let mut heard_reward=false;let mut heard_battle=false;let mut heard_victory=false;
        for _ in 0..16000 {
            if let Some(b)=&g.battle {
                assert_eq!(b.trainer_id.as_deref(),Some("STUDIO_RUNTIME_TEST"));
                fought=true;
                heard_battle |= g.sfx.current_bgm().is_some_and(|id|id!=theme);
            }
            press(&mut g,GbButton::A);
            heard_victory |= g.sfx.recent().iter().any(|e|e.id==firered_data::sfx::MUS_VICTORY_TRAINER && e.started);
            heard_reward |= g.sfx.recent().iter().any(|e|e.id==chime && e.started);
            if g.has_flag("FLAG_STUDIO_CHAPTER_DONE") && g.script_run.is_none() {break;}
        }
        assert!(fought,"new NPC must launch an actual battle");
        assert!(heard_battle,"trainer encounter changes field music");
        assert!(heard_victory,"victory theme plays before returning to field");
        assert!(heard_reward,"successful reward plays authored sound");
        idle_frames(&mut g,40);
        assert_eq!(g.sfx.current_bgm(),Some(theme),"battle exit restores authored field music");
        assert!(g.battle.is_none(),"battle must finish through player input");
        assert!(g.has_flag("FLAG_STUDIO_CHAPTER_DONE"),"script={:?}, dialogue={:?}, evolution={}, party={:?}, defeated={:?}, map={}",g.script_run.as_ref().map(|r|(&r.label,&r.frames)),g.dialogue.as_ref().map(|d|d.text()),g.evolution_scene.is_some(),g.party.iter().map(|m|(&m.species,m.level,m.hp)).collect::<Vec<_>>(),g.defeated_trainers,g.current_map_name());
        assert!(g.defeated_trainers.iter().any(|id|id=="STUDIO_RUNTIME_TEST"));
        assert_eq!(g.bag.count("STUDIO_TONIC"),before+2);
        assert_eq!(g.party[0].species,"STUDIO_BIRD");
        assert!(g.party[0].moves[0].1<g.pokedex.move_("STUDIO_FLAME").unwrap().pp,
            "authored move was actually used");
        let save=firered_data::save::SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored=FireRedGame::new("PalletTown").unwrap();restored.load_save(&save);
        assert!(restored.has_flag("FLAG_STUDIO_CHAPTER_DONE"));
        assert_eq!(restored.actor.tile(),(2,5));
        idle_frames(&mut restored,40);
        assert_eq!(restored.sfx.current_bgm(),Some(theme),"completed quest reload restores music");
        restored.actor.set_facing(Direction::Up);press(&mut restored,GbButton::A);
        for _ in 0..2000 {
            assert!(restored.battle.is_none(),"completed quest must not battle again");
            if restored.dialogue.is_some(){press(&mut restored,GbButton::A);}else{restored.update(&InputState::new());}
            assert!(!restored.sfx.recent().iter().any(|e|e.id==chime && e.started),"revisit must not replay reward audio");
            if restored.script_run.is_none(){break;}
        }
        assert_eq!(restored.bag.count("STUDIO_TONIC"),before+2,"reward is not duplicated after reload");
        assert!(restored.script_run.is_none(),"script={:?}, dialogue={:?}",restored.script_run.as_ref().map(|r|(&r.label,&r.frames)),restored.dialogue.as_ref().map(|d|d.text()));
        // Walk back across both connections; finishing the quest releases movement.
        for _ in 0..11 {step(&mut restored,GbButton::Left,STEP);}
        assert_eq!(restored.current_map_name(),"PalletTown");
        idle_frames(&mut restored,40);
        assert_eq!(restored.sfx.current_bgm(),firered_data::sfx::id_of(GameMap::music("PalletTown")),"leaving chapter restores destination music");
    }

    #[test]
    fn studio_authored_consumed_held_double_finish_and_save() {
        let mut g=game_on("PalletTown",8,9);let d=firered_data::Pokedex::load();
        let mut mon=Mon::new(&d,"CHARMANDER",30,&["SPLASH"]);mon.ability=None;mon.held_item=Some("STUDIO_FRUIT".into());mon.max_hp=200;mon.hp=50;
        let mut other=Mon::new(&d,"PIDGEY",30,&["SPLASH"]);other.ability=None;
        g.party=vec![mon,other.clone()];
        let mut db=DoubleBattle::new_trainer(&d,&g.party,"YOUNG_COUPLE_GIA_JES","TEST",20,vec![other.clone(),other],71);
        let effect=firered_data::studio_items::held_turn_end(&mut db.player[0].mon).unwrap();assert_eq!(effect.consumed.as_deref(),Some("STUDIO_FRUIT"));
        g.finish_double(db);assert!(g.party[0].held_item.is_none());assert_eq!(g.party[0].hp,90);
        let save=g.to_save();let mut restored=FireRedGame::new("PalletTown").unwrap();restored.load_save(&save);assert!(restored.party[0].held_item.is_none());
    }

    #[test]
    fn studio_authored_dialogue_skin_keeps_printing_scroll_and_choices() {
        let mut g=game_on("PalletTown",8,9);
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(12,24,36));
        let mut d=Dialogue::new("AB{COLOR RED}C\\nSECOND LINE\\lTHIRD LINE\\pLAST PAGE");
        for _ in 0..300 {d.tick(1);}
        assert!(d.scroll_wait().is_some());
        g.draw_dialogue(&mut fb,&d);
        assert_eq!(fb.get_pixel(0,8),Some(Rgba::rgb(12,24,36)),"transparent custom corner preserves field");
        assert_eq!(fb.get_pixel(8,8),Some(Rgba::rgb(0,255,0)),"nine-slice top patch repeats");
        assert_eq!(fb.get_pixel(220,16),Some(Rgba::rgb(32,48,64)),"text buffer moved with frame and palette");
        let code=LatinFont::code(b'C').unwrap();let (gx,gy)=(0..16).flat_map(|y|(0..16).map(move|x|(x,y))).find(|(x,y)|LatinFont::shade(code,*x,*y)==1).unwrap();
        let advance=LatinFont::width(LatinFont::code(b'A').unwrap()) as u32+LatinFont::width(LatinFont::code(b'B').unwrap()) as u32;
        assert_eq!(fb.get_pixel(16+advance+gx as u32,17+gy as u32),Some(Rgba::rgb(255,128,128)),"COLOR control resolves authored palette");
        fb.save_png(std::path::Path::new("/tmp/studio-dialogue-game.png")).unwrap();
        assert!(d.advance());for _ in 0..300 {d.tick_scroll(4);d.tick(1);}
        assert_eq!(d.top_line(),1);assert!(d.finished_page());
        g.draw_dialogue(&mut fb,&d);
        assert!(d.advance());for _ in 0..100 {d.tick(1);}assert_eq!(d.page,1);assert!(d.printer_done());assert!(!d.advance());
        let mut question=Dialogue::with_choice("CONTINUE?",&["YES","NO"]);question.revealed=question.page_len;
        assert!(question.awaiting_choice());fb.clear(Rgba::rgb(12,24,36));g.draw_dialogue(&mut fb,&question);
        assert_eq!(crate::studio_ui::dialogue(false).unwrap().choice_y(),64);
        assert_eq!(fb.get_pixel(210,64),Some(Rgba::rgb(255,255,255)),"choice popup moved below top dialogue");
        fb.save_png(std::path::Path::new("/tmp/studio-dialogue-choice.png")).unwrap();
        g.msg_signpost=true;fb.clear(Rgba::rgb(12,24,36));g.draw_dialogue(&mut fb,&revealed_box("SIGN"));
        assert_eq!(fb.get_pixel(120,115),Some(Rgba::rgb(204,136,68)),"signpost uses its independent native-frame palette");
        assert_eq!(fb.get_pixel(0,8),Some(Rgba::rgb(12,24,36)),"signpost did not reuse the NPC position");
    }
    #[test]
    fn studio_authored_npc_dialogue_and_trainer_reach_runtime() {
        let mut g = game_on("PalletTown", 9, 10);
        let dex=firered_data::Pokedex::load();
        assert_eq!(dex.species("STUDIO_BIRD").unwrap().base_hp,80);
        assert_eq!(dex.national_no("STUDIO_BIRD"),Some(387));
        let growth=firered_data::growth::Growth::load();
        assert_eq!(growth.initial_moveset_at_level("STUDIO_BIRD",5),vec!["STUDIO_FLAME","GUST"]);
        let authored=dex.move_("STUDIO_FLAME").unwrap();
        assert_eq!(authored.power,65);
        assert!(matches!(firered_data::battle::move_effect(authored),firered_data::battle::MoveEffect::StatusHit {status:firered_data::battle::StatusCondition::Burn,chance:30}));
        let anims=firered_data::move_anims::MoveAnimsDb::shared();
        assert!(anims.script_for("STUDIO_FLAME").is_some());
        assert_eq!(anims.script_for("STUDIO_FLAME"),anims.script_for("EMBER"));
        assert!(growth.can_learn_machine("STUDIO_BIRD",58));
        assert!(dex.can_learn_tmhm("STUDIO_BIRD","DIVE"));
        assert_eq!(growth.evolve_at_level("STUDIO_BIRD",18).as_deref(),Some("PIDGEOTTO"));
        assert!(firered_data::pokedex_orders::DexOrder::Numerical.species(&[],&[]).contains(&"STUDIO_BIRD".into()));
        let cry=firered_data::cries::cry("STUDIO_BIRD").unwrap();
        assert_eq!(cry.rate,22050);assert_eq!(cry.frames,3);assert_eq!(&cry.wav[44..],&[0,128,0,0,255,127]);
        assert_eq!(firered_data::cries::cry_of_id(cry.cry_id),Some(cry));
        assert_eq!(firered_data::sfx::parse_wav(cry.wav).unwrap().i16_samples(),vec![-32768,0,32767]);
        assert_eq!(g.sfx.cry("STUDIO_BIRD",firered_data::cries::CryMode::Normal,0).id,cry.cry_id);
        assert_eq!(firered_data::pokedex_entries::DexEntries::load().get("STUDIO_BIRD").unwrap().desc,"An authored bird.");
        let mut mon=firered_data::pokedex::Mon::new(&dex,"PIDGEY",20,&["TACKLE"]);
        mon.max_hp=100;mon.hp=10;mon.status=Some(firered_data::battle::StatusCondition::Poison);
        let result=crate::bag_use::apply_item_to_pokemon("STUDIO_TONIC",&mut mon,&growth,&dex);
        assert!(matches!(result,crate::bag_use::ItemApplyOutcome::Used{consume:true,..}));
        assert_eq!(mon.hp,47);assert!(mon.status.is_none());
        mon.hp=100;mon.status=Some(firered_data::battle::StatusCondition::Burn);
        assert!(matches!(crate::bag_use::apply_item_to_pokemon("STUDIO_TONIC",&mut mon,&growth,&dex),crate::bag_use::ItemApplyOutcome::Used{..}));
        assert!(mon.status.is_none());
        assert!(matches!(crate::bag_use::apply_item_to_pokemon("STUDIO_TONIC",&mut mon,&growth,&dex),crate::bag_use::ItemApplyOutcome::NoEffect{..}));
        assert!(firered_data::items::ItemDb::shared().icon("STUDIO_TONIC").is_some());
        mon.hp=0;
        assert!(matches!(crate::bag_use::apply_item_to_pokemon("STUDIO_REVIVE",&mut mon,&growth,&dex),crate::bag_use::ItemApplyOutcome::Used{..}));
        assert_eq!(mon.hp,50);
        mon.status=Some(firered_data::battle::StatusCondition::Poison);
        crate::bag_use::apply_item_to_pokemon("STUDIO_CURE",&mut mon,&growth,&dex);assert!(mon.status.is_none());
        mon.moves[0].1=0;
        assert!(matches!(crate::bag_use::apply_item_to_pokemon("STUDIO_ETHER",&mut mon,&growth,&dex),crate::bag_use::ItemApplyOutcome::OpenMoveChoice{..}));
        crate::bag_use::finish_move_choice("STUDIO_ETHER",&mut mon,0,&dex);assert_eq!(mon.moves[0].1,7);
        mon.evs[1]=0;crate::bag_use::apply_item_to_pokemon("STUDIO_VITAMIN",&mut mon,&growth,&dex);assert_eq!(mon.evs[1],10);
        crate::bag_use::finish_move_choice("STUDIO_PP_UP",&mut mon,0,&dex);assert_eq!(mon.pp_ups[0],1);
        assert_eq!(crate::bag_use::x_stat_kind("STUDIO_X_ATTACK"),Some(firered_data::battle::StatKind::Attack));

        let mut learner=firered_data::pokedex::Mon::new(&dex,"STUDIO_BIRD",5,&["TACKLE"]);
        assert!(matches!(crate::bag_use::apply_item_to_pokemon("STUDIO_BOOK",&mut learner,&growth,&dex),crate::bag_use::ItemApplyOutcome::Used{consume:true,..}));
        assert!(learner.moves.iter().any(|(n,_)|n=="STUDIO_FLAME"));
        assert!(matches!(crate::bag_use::apply_item_to_pokemon("STUDIO_BOOK",&mut learner,&growth,&dex),crate::bag_use::ItemApplyOutcome::NoEffect{..}));
        let mut incompatible=firered_data::pokedex::Mon::new(&dex,"RATTATA",5,&["TACKLE"]);
        assert!(matches!(crate::bag_use::apply_item_to_pokemon("STUDIO_BOOK",&mut incompatible,&growth,&dex),crate::bag_use::ItemApplyOutcome::NoEffect{..}));
        learner.moves=vec![("TACKLE".into(),10),("GROWL".into(),10),("GUST".into(),10),("CUT".into(),10)];learner.pp_ups[0]=2;
        assert!(matches!(crate::bag_use::apply_item_to_pokemon("STUDIO_MANUAL",&mut learner,&growth,&dex),crate::bag_use::ItemApplyOutcome::NeedsMoveReplace{..}));
        assert!(matches!(crate::bag_use::finish_move_choice("STUDIO_MANUAL",&mut learner,3,&dex),crate::bag_use::ItemApplyOutcome::NoEffect{..}));
        assert!(matches!(crate::bag_use::finish_move_choice("STUDIO_MANUAL",&mut learner,0,&dex),crate::bag_use::ItemApplyOutcome::Used{consume:false,..}));
        assert_eq!(learner.moves[0].0,"STUDIO_FLAME");assert_eq!(learner.pp_ups[0],0);
        assert!(matches!(crate::bag_use::apply_item_to_pokemon("STUDIO_CATALYST",&mut learner,&growth,&dex),crate::bag_use::ItemApplyOutcome::EvolutionPending{force:true,consume:true,to,..} if to=="PIDGEOTTO"));
        assert_eq!(learner.species,"STUDIO_BIRD","evolution awaits the game's cutscene");
        let icons=firered_data::IconDb::shared();
        assert!(icons.front("STUDIO_BIRD").is_some());
        assert!(icons.back("STUDIO_BIRD").is_some());
        assert!(icons.icon("STUDIO_BIRD").is_some());
        assert_eq!(&icons.front("PIDGEY").unwrap()[..4],&[255,0,0,255]);
        assert_eq!(&icons.back("PIDGEY").unwrap()[..4],&[255,0,0,255]);
        assert_eq!(&icons.icon_frame("PIDGEY",1).unwrap()[..4],&[0,255,0,255]);
        assert_eq!(firered_data::items::ItemDb::shared().icon("POTION").unwrap().pixel(0,0),Some([255,0,0,255]));
        assert_eq!(&firered_data::battle_bg::trainer_pic("TRAINER_PIC_STUDIO_RUNTIME_GUARD").unwrap().pixels[..4],&[255,0,0,255]);
        let npc = g.npcs.iter().find(|n| n.sprite_name=="studio_runtime_guard").expect("custom graphics bound to NPC");
        let sheet = &g.sprites.iter().find(|(n,_)| *n==npc.sprite_name).unwrap().1;
        assert_eq!(sheet.frames(),9);
        assert_eq!(sheet.frame_size(),(16,32));
        assert_eq!(sheet.pixel(0,0,0),dotzuki_engine::render::Rgba::new(255,0,0,255));
        let movement_start=(npc.px,npc.py);
        g.actor.set_facing(Direction::Up);
        press(&mut g, GbButton::A);
        assert!(g.dialogue.is_none(),"waitmovement keeps dialogue behind the movement");
        for _ in 0..80 { if g.dialogue.is_some() {break;} g.update(&InputState::new()); }
        assert!(g.movements.is_empty(),"movement finishes before dialogue");
        let moved=g.npcs.iter().find(|n|n.sprite_name=="studio_runtime_guard").unwrap();
        assert_eq!((moved.px,moved.py),(movement_start.0+16.0,movement_start.1));
        assert_eq!(moved.facing,Direction::Left);
        let sequence=firered_data::movement::MovementSet::shared().sequence("PalletTown","Studio_Runtime_Movement").unwrap();
        assert_eq!(sequence.iter().map(|i|i.frames()).sum::<u32>(),24);
        let text = g.dialogue.as_ref().map(|d| d.text()).unwrap_or_default();
        assert!(text.contains("STUDIO authored greeting"), "new NPC says: {text:?}");
        for _ in 0..200 {
            if g.battle.is_some() { break; }
            press(&mut g, GbButton::A);
        }
        assert!(firered_data::object_scripts::get("Studio_Runtime_Script").is_none());
        assert!(firered_data::object_scripts::get("Studio_Runtime_Renamed_Script").is_some());
        let battle = g.battle.as_ref().expect("renamed script starts a new trainer battle");
        assert_eq!(battle.trainer_id.as_deref(), Some("STUDIO_RUNTIME_TEST"));
        let db = firered_data::trainers::TrainerDb::load();
        let trainer = db.get("STUDIO_RUNTIME_TEST").unwrap();
        assert_eq!(trainer.name, "STUDIO");
        assert_eq!(trainer.party.len(), 2);
        assert_eq!(trainer.party[0].species, "STUDIO_BIRD");
        assert_eq!(trainer.party[1].species, "RATTATA");
    }
'''

GAME_TEST += r'''
    #[test]
    fn studio_authored_teaching_and_evolution_reach_game() {
        let mut g=game_on("Route1",10,6);
        g.party[0]=firered_data::Mon::new(&g.pokedex,"STUDIO_BIRD",5,&["TACKLE"]);
        g.bag.add("STUDIO_BOOK",1);g.use_bag_item_on_mon("STUDIO_BOOK",0);
        assert!(g.party[0].moves.iter().any(|(n,_)|n=="STUDIO_FLAME"));assert_eq!(g.bag.count("STUDIO_BOOK"),0);
        g.bag.add("STUDIO_CATALYST",1);g.use_bag_item_on_mon("STUDIO_CATALYST",0);
        assert!(g.evolution_scene.is_some());assert_eq!(g.party[0].species,"STUDIO_BIRD");
        finish_evolution(&mut g);
        assert_eq!(g.party[0].species,"PIDGEOTTO");assert_eq!(g.bag.count("STUDIO_CATALYST"),0);
        assert!(g.dex_caught.iter().any(|n|n=="PIDGEOTTO"));
    }
'''

GAME_TEST += r'''
    #[test]
    fn studio_authored_field_items_reach_game() {
        let mut g=game_on("Route1",10,6);
        g.party[0]=firered_data::Mon::new(&g.pokedex,"CHARMANDER",10,&["SCRATCH"]);
        g.bag.add("STUDIO_REPEL",2);g.use_bag_item_on_mon("STUDIO_REPEL",0);
        assert_eq!(g.repel_steps,137);assert_eq!(g.bag.count("STUDIO_REPEL"),1);
        g.use_bag_item_on_mon("STUDIO_REPEL",0);assert_eq!(g.bag.count("STUDIO_REPEL"),1);
        step(&mut g,GbButton::Right,STEP*7);assert!(g.repel_steps<137);assert!(g.pending_encounter.is_none());
        g.repel_steps=0;g.bag.add("STUDIO_REPEL_DEVICE",1);g.use_bag_item_on_mon("STUDIO_REPEL_DEVICE",0);
        assert_eq!(g.repel_steps,137);assert_eq!(g.bag.count("STUDIO_REPEL_DEVICE"),1);
        let mut cave=game_on("Route4",19,6);cave.bag.add("STUDIO_ESCAPE",1);cave.escape_warp=Some(("PalletTown".into(),8,9));
        cave.use_bag_item_on_mon("STUDIO_ESCAPE",0);assert_eq!(cave.map.name(),"Route4");assert_eq!(cave.bag.count("STUDIO_ESCAPE"),1);
        step(&mut cave,GbButton::Up,STEP);assert_eq!(cave.map.name(),"MtMoon_1F");
        cave.use_bag_item_on_mon("STUDIO_ESCAPE",0);assert_eq!(cave.map.name(),"Route4");assert_eq!(cave.bag.count("STUDIO_ESCAPE"),0);
        let mut level=game_on("Route1",10,6);level.party[0]=firered_data::Mon::new(&level.pokedex,"CHARMANDER",15,&["SCRATCH"]);
        level.bag.add("STUDIO_CANDY",2);level.use_bag_item_on_mon("STUDIO_CANDY",0);
        assert_eq!(level.party[0].level,16);assert!(level.evolution_scene.is_some());finish_evolution(&mut level);
        assert_eq!(level.party[0].species,"CHARMELEON");assert_eq!(level.bag.count("STUDIO_CANDY"),1);
        level.party[0]=firered_data::Mon::new(&level.pokedex,"CHARMANDER",100,&["SCRATCH"]);
        level.use_bag_item_on_mon("STUDIO_CANDY",0);assert_eq!(level.bag.count("STUDIO_CANDY"),1);assert_eq!(level.party[0].level,100);
    }
'''

GAME_TEST += r'''
    #[test]
    fn studio_authored_map_events_reach_game_and_save() {
        let mut wrong=game_on("PalletTown",7,10);
        wrong.actor.set_facing(Direction::Up);press(&mut wrong,GbButton::A);
        assert!(wrong.dialogue.is_none(),"sign rejects wrong player facing");
        let mut wrong=game_on("PalletTown",6,10);
        wrong.actor.set_facing(Direction::Right);press(&mut wrong,GbButton::A);
        assert!(wrong.dialogue.is_none(),"sign rejects different elevation");
        let mut wrong=game_on("PalletTown",9,12);
        wrong.actor.set_facing(Direction::Left);press(&mut wrong,GbButton::A);
        assert_eq!(wrong.bag.count("STUDIO_TONIC"),0,"hidden item rejects wrong facing");
        let mut underfoot=game_on("PalletTown",8,12);
        underfoot.actor.set_facing(Direction::Down);press(&mut underfoot,GbButton::A);
        assert_eq!(underfoot.bag.count("STUDIO_TONIC"),2,"underfoot pickup respects matching conditions");
        let mut g=game_on("PalletTown",8,9);
        step(&mut g,GbButton::Down,STEP);
        for _ in 0..10 {g.update(&InputState::new());}
        assert_eq!(g.vars.get("VAR_STUDIO_VISIT"),0,"trigger rejects different elevation");
        step(&mut g,GbButton::Up,STEP);
        for _ in 0..10 { g.update(&InputState::new()); }
        assert_eq!(g.vars.get("VAR_STUDIO_VISIT"),1,"walking starts an authored trigger");
        assert!(g.has_flag("FLAG_STUDIO_VISITED"));
        g.vars.set("VAR_STUDIO_VISIT",2);
        step(&mut g,GbButton::Down,STEP);step(&mut g,GbButton::Up,STEP);
        assert_eq!(g.vars.get("VAR_STUDIO_VISIT"),2,"condition prevents repeat execution");
        g.actor.set_facing(Direction::Left);press(&mut g,GbButton::A);
        let text=g.dialogue.as_ref().map(|d| d.text()).unwrap_or_default();
        assert!(text.contains("STUDIO authored greeting"),"investigation invokes authored dialogue: {text:?}");
        let mut hidden=game_on("PalletTown",8,10);
        hidden.actor.set_facing(Direction::Down);press(&mut hidden,GbButton::A);
        assert_eq!(hidden.bag.count("STUDIO_TONIC"),2);assert!(hidden.has_flag("FLAG_STUDIO_HIDDEN_TEST"));
        press(&mut hidden,GbButton::A);assert_eq!(hidden.bag.count("STUDIO_TONIC"),2);
        let save=hidden.to_save();let mut restored=FireRedGame::new("PalletTown").unwrap();restored.load_save(&save);
        assert!(restored.has_flag("FLAG_STUDIO_HIDDEN_TEST"));
        restored.actor.set_facing(Direction::Down);press(&mut restored,GbButton::A);
        assert_eq!(restored.bag.count("STUDIO_TONIC"),2,"collected item stays collected after loading");
        let save=g.to_save();restored.load_save(&save);
        assert_eq!(restored.vars.get("VAR_STUDIO_VISIT"),2);assert!(restored.has_flag("FLAG_STUDIO_VISITED"));
    }
'''

GAME_TEST += r'''
    #[test]
    fn studio_authored_shop_sells_new_items() {
        let mut g=game_on("PalletTown",10,10);g.money=500;
        g.actor.set_facing(Direction::Up);press(&mut g,GbButton::A);idle_frames(&mut g,8);
        assert_eq!(g.shop.as_ref().expect("authored clerk opens shop").debug_stock(),&["STUDIO_TONIC".to_string()]);
        press(&mut g,GbButton::A);press(&mut g,GbButton::A);press(&mut g,GbButton::A);
        assert_eq!(g.money,363);assert_eq!(g.bag.count("STUDIO_TONIC"),1);
        press(&mut g,GbButton::B);press(&mut g,GbButton::B);idle_frames(&mut g,8);
        assert!(g.shop.is_none());assert!(g.has_flag("FLAG_STUDIO_SHOP_CLOSED"),"script resumes after shopping");
        let mut poor=game_on("PalletTown",10,10);poor.money=136;
        poor.actor.set_facing(Direction::Up);press(&mut poor,GbButton::A);idle_frames(&mut poor,8);
        press(&mut poor,GbButton::A);press(&mut poor,GbButton::A);press(&mut poor,GbButton::A);
        assert_eq!(poor.money,136);assert_eq!(poor.bag.count("STUDIO_TONIC"),0);
    }
'''

GAME_TEST += r'''
    #[test]
    fn studio_authored_healing_and_respawn_survive_save() {
        let mut g=game_on("PalletTown",11,10);
        g.party[0].hp=1;g.party[0].status=Some(firered_data::battle::StatusCondition::Poison);
        g.party[0].pp_ups[0]=3;g.party[0].moves[0].1=0;
        g.actor.set_facing(Direction::Up);press(&mut g,GbButton::A);idle_frames(&mut g,8);
        assert_eq!(g.party[0].hp,g.party[0].max_hp);assert!(g.party[0].status.is_none());
        let base=g.pokedex.move_(&g.party[0].moves[0].0).unwrap().pp;
        assert_eq!(g.party[0].moves[0].1,crate::bag_use::max_pp_with_bonus(base,3));
        assert_eq!(g.last_heal_id.as_deref(),Some("STUDIO_CAMP"));
        assert_eq!(g.last_heal,Some(("PalletTown".into(),11,10)));
        let raw=serde_json::to_value(g.to_save()).unwrap();
        let save:firered_data::save::SaveState=serde_json::from_value(raw.clone()).unwrap();
        let mut restored=FireRedGame::new("Route1").unwrap();restored.load_save(&save);
        assert_eq!(restored.last_heal_id.as_deref(),Some("STUDIO_CAMP"));
        restored.party[0].hp=0;whiteout_now(&mut restored);
        assert_eq!(restored.map.name(),"PalletTown");assert_eq!(restored.actor.tile(),(11,10));
        assert!(restored.party.iter().all(|m| m.hp>0));
        let frames=restored.whiteout_text.as_ref().unwrap().1.chars().count() as u32 * WHITEOUT_TEXT_FRAMES_PER_CHAR + WHITEOUT_TEXT_HOLD + 8;idle_frames(&mut restored,frames);
        idle_frames(&mut restored,8);assert!(restored.has_flag("FLAG_STUDIO_RECOVERED"));assert!(!restored.script_lock);
        assert!(restored.start_script("Studio_Runtime_OtherCamp",None));idle_frames(&mut restored,8);
        whiteout_now(&mut restored);assert_eq!(restored.actor.tile(),(12,10),"second checkpoint on the same map keeps its own coordinates");
        let frames=restored.whiteout_text.as_ref().unwrap().1.chars().count() as u32 * WHITEOUT_TEXT_FRAMES_PER_CHAR + WHITEOUT_TEXT_HOLD + 8;idle_frames(&mut restored,frames);
        assert!(!restored.script_lock);assert!(restored.script_run.is_none(),"empty recovery script returns control");
        let mut legacy=raw;legacy.as_object_mut().unwrap().remove("last_heal_id");
        let old:firered_data::save::SaveState=serde_json::from_value(legacy).unwrap();assert!(old.last_heal_id.is_none());
    }
'''

GAME_TEST += r'''
    #[test]
    fn studio_authored_start_points_and_saved_positions() {
        let mut g=game_on("PalletTown_PlayersHouse_2F",6,6);
        g.player_name="RED".into();g.rival_name="BLUE".into();
        let mut intro=IntroScene::new();intro.page=IntroScene::page_texts().len()+3;intro.revealed=usize::MAX;
        g.intro=Some(intro);
        for _ in 0..240 {if g.intro.is_none(){break;}press(&mut g,GbButton::A);}
        assert!(g.intro.is_none(),"actual intro handoff completed");
        assert_eq!(g.map.name(),"PalletTown");assert_eq!(g.actor.tile(),(8,9));assert_eq!(g.actor.facing(),Direction::Left);
        assert_eq!(g.last_heal_id.as_deref(),Some("STUDIO_CAMP"));
        assert_eq!(g.money,12345);assert_eq!(g.bag.count("STUDIO_TONIC"),3);
        assert_eq!(g.party.len(),1);assert_eq!(g.party[0].held_item.as_deref(),Some("STUDIO_TONIC"));
        g.money=234;g.bag.slots.clear();g.party.clear();
        g.teleport(8,10);let save=g.to_save();let mut restored=FireRedGame::new("PalletTown").unwrap();restored.load_save(&save);
        assert_eq!(restored.actor.tile(),(8,10),"continue uses save location, not new-game start");
        assert_eq!(restored.money,234);assert_eq!(restored.bag.count("STUDIO_TONIC"),0);assert!(restored.party.is_empty());
        let mut demo=crate::johto::JohtoDemo::new().unwrap();
        assert_eq!(demo.game.current_map_name(),"Johto_CherrygroveCity");assert_eq!(demo.game.actor.tile(),(34,9));assert_eq!(demo.game.actor.facing(),Direction::Up);
        let review=r#"{"version":1,"map":"Johto_NewBarkTown","x":8,"y":10,"facing":"left","night":false}"#;
        assert!(demo.restore_review_checkpoint(review));assert_eq!(demo.game.current_map_name(),"Johto_NewBarkTown");
        assert_eq!(demo.game.actor.tile(),(8,10));assert_eq!(demo.game.actor.facing(),Direction::Left);
    }
'''

GAME_TEST += r'''
    #[test]
    fn studio_authored_expanded_map_npc_runs_new_script() {
        let mut g=game_on("PalletTown",8,10);
        let x=g.map.map_width() as i32-2;
        assert!(!g.map.is_blocked(x,10));
        g.teleport(x,10);g.actor.set_facing(Direction::Up);press(&mut g,GbButton::A);
        for _ in 0..30 {g.update(&InputState::new());}
        assert!(g.has_flag("FLAG_STUDIO_EXPANSION"),"new NPC in expanded geometry runs same-batch script");
        let saved=g.to_save();let mut restored=FireRedGame::new("PalletTown").unwrap();restored.load_save(&saved);
        assert_eq!(restored.actor.tile(),(x,10));assert!(restored.has_flag("FLAG_STUDIO_EXPANSION"));
    }
'''

GAME_TEST += r'''
    #[test]
    fn studio_authored_new_map_loads_npc_and_saves() {
        let mut g=game_on("Studio_Runtime_NewMap",3,4);
        let section=firered_data::region_map::section_of_map("Studio_Runtime_NewMap").unwrap();
        assert_eq!(section.id,"STUDIO_RUNTIME_VILLAGE");assert_eq!(section.name,"Studio Village");
        assert_eq!(section.fly,Some(("Studio_Runtime_NewMap",2,4)));
        assert!(!firered_data::region_map::fly_unlocked(section.id, |_| false));
        assert_eq!(g.map.map_width(),8);assert_eq!(g.map.map_height(),16);
        assert_eq!(g.map.block_at(0,0),0x33ff);assert!(g.map.metatile(1023).is_some());
        g.actor.set_facing(Direction::Up);press(&mut g,GbButton::A);
        for _ in 0..30 {g.update(&InputState::new());}
        assert!(g.has_flag("FLAG_STUDIO_EXPANSION"));
        let sound=firered_data::sfx::lookup_name("AUDIO_RUNTIME_CHIME").unwrap();
        assert!(firered_data::sfx::is_se(sound.id));assert_eq!(sound.frames,1);
        assert_eq!(firered_data::studio_audio::sound_rate(sound.id),Some(32000));
        assert_eq!(firered_data::sfx::parse_wav(firered_data::sfx::wav(sound.label).unwrap()).unwrap().i16_samples().len(),192);
        assert!(g.sfx.recent().iter().any(|event|event.id==sound.id&&event.started));
        let mut mixer=crate::audio::Mixer::default();
        mixer.play(firered_data::sfx::wav(sound.label).unwrap(),127,0,sound.player,32000,firered_data::studio_audio::sound_rate(sound.id).unwrap(),1);
        let mut energy=0.0f32;let mut frames=0;
        while mixer.active()>0 && frames<1000 {let (l,r)=mixer.next_frame();energy+=l.abs()+r.abs();frames+=1;}
        assert!(energy>1.0);assert!((192..=194).contains(&frames),"sample rate respected: {frames}");

        let theme=firered_data::sfx::lookup_name("AUDIO_RUNTIME_THEME").unwrap();
        assert_eq!(firered_data::maps::GameMap::music("Studio_Runtime_NewMap"),"AUDIO_RUNTIME_THEME");
        assert_eq!(firered_data::maps::GameMap::map_type("Studio_Runtime_NewMap"),"MAP_TYPE_UNDERGROUND");
        assert_eq!(firered_data::maps::GameMap::battle_scene("Studio_Runtime_NewMap"),"MAP_BATTLE_SCENE_GYM");
        assert!(!firered_data::maps::GameMap::allow_running("Studio_Runtime_NewMap"));
        assert!(firered_data::maps::GameMap::allow_cycling("Studio_Runtime_NewMap"));
        assert_eq!(firered_data::maps::GameMap::map_type("Johto_NewBarkTown"),"MAP_TYPE_TOWN");
        let mut movement=game_on("Studio_Runtime_NewMap",3,4);
        movement.set_flag("FLAG_SYS_B_DASH");
        let mut input=InputState::new();
        for _ in 0..4 {input.begin_frame();input.press(GbButton::B);input.press(GbButton::Down);movement.update(&input);}
        assert!(!movement.actor.is_running(),"custom map disallows running despite running shoes");
        let mut cycling=game_on("Studio_Runtime_NewMap",3,4);
        cycling.got_bike=true;cycling.bag.add("BICYCLE",1);
        let bike=cycling.bag.slots.iter().position(|(n,_)|n=="BICYCLE").unwrap();
        assert!(cycling.use_bag_item_on(bike,0).is_empty());assert!(cycling.bike_riding);
        let mut entrance=game_on("PalletTown",3,4);
        entrance.enter_map("Studio_Runtime_NewMap",3,4);
        for _ in 0..40 {entrance.update(&InputState::new());}
        assert_eq!(entrance.sfx.current_bgm(),Some(theme.id));
        assert_eq!(entrance.field_weather,3,"new map weather loads on entry");
        entrance.start_wild_battle("RATTATA",5);
        assert_eq!(entrance.battle.as_ref().unwrap().current_weather(),1,"map setting reaches actual wild battle");
        entrance.battle=None;
        assert_eq!(firered_data::maps::GameMap::battle_weather("Studio_Runtime_NewMap",12),2);
        assert_eq!(firered_data::maps::GameMap::battle_weather("Studio_Runtime_NewMap",4),4);
        assert_eq!(firered_data::maps::GameMap::battle_weather("Studio_Runtime_NewMap",6),0);
        assert_eq!(firered_data::maps::GameMap::battle_weather("Johto_NewBarkTown",4),0,"visual weather alone does not change battles");
        entrance.saved_weather=Some(11);
        entrance.field_weather=11;
        entrance.enter_map("Johto_NewBarkTown",10,8);
        for _ in 0..40 {entrance.update(&InputState::new());}
        assert_eq!(entrance.sfx.current_bgm(),firered_data::sfx::id_of("MUS_PALLET"));
        assert_eq!(entrance.field_weather,4,"destination weather replaces script override");
        assert_eq!(entrance.saved_weather,None);
        let mut weather_frame=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0));
        entrance.draw(&mut weather_frame);
        weather_frame.save_png(std::path::Path::new("/tmp/studio-weather-snow.png")).unwrap();
        entrance.field_weather=3;
        entrance.draw(&mut weather_frame);
        weather_frame.save_png(std::path::Path::new("/tmp/studio-weather-rain.png")).unwrap();
        entrance.field_weather=6;
        entrance.draw(&mut weather_frame);
        weather_frame.save_png(std::path::Path::new("/tmp/studio-weather-fog.png")).unwrap();
        entrance.enter_map("Johto_Azalea_SlowpokeWell_B1F",15,14);
        assert_eq!(entrance.field_weather,0,"weather does not leak into an unconfigured cave");
        for _ in 0..40 {entrance.update(&InputState::new());}
        assert_eq!(entrance.sfx.current_bgm(),Some(firered_data::sfx::MUS_DUMMY));

        assert!(!firered_data::sfx::is_se(theme.id));assert_eq!(theme.player,0);
        assert!(g.sfx.recent().iter().any(|e|e.id==theme.id&&e.started&&e.source==crate::sfx::SfxSource::PlayBgm));
        let track=firered_data::sfx::music_for(theme.id).unwrap();
        assert_eq!((track.channels,track.frames,track.loop_start_frame,track.volume),(2,240,80,90));
        let bytes=firered_data::sfx::music_wav(&track.label).unwrap();
        let wav=firered_data::sfx::parse_wav(bytes).unwrap();assert_eq!(wav.i16_samples().len(),480);
        let mut music=crate::audio::Mixer::default();
        music.play_music(bytes,track.volume,8000,track.rate,track.channels,track.loop_start_frame);
        let intro=music.next_frame();assert!(intro.0>0.0 && intro.1<0.0);
        for _ in 0..300 {music.next_frame();}
        let looped=music.next_frame();assert!(looped.0>0.0 && looped.1<0.0);
        assert!((looped.0/intro.0-0.4).abs()<0.001,"intro must not replay, tail must not play");
        assert!(music.music_playing());

        let saved=g.to_save();let mut restored=FireRedGame::new("PalletTown").unwrap();restored.load_save(&saved);
        assert_eq!(restored.current_map_name(),"Studio_Runtime_NewMap");assert_eq!(restored.actor.tile(),(3,4));
        assert!(restored.has_flag("FLAG_STUDIO_EXPANSION"));
    }
'''

GAME_TEST += r'''
    #[test]
    fn studio_authored_connections_walk_between_new_maps() {
        let mut g=game_on("Studio_Runtime_NewMap",7,5);
        step(&mut g,GbButton::Right,STEP);
        assert_eq!(g.current_map_name(),"Studio_Runtime_Neighbor");assert_eq!(g.actor.tile(),(0,5));
        step(&mut g,GbButton::Left,STEP);
        assert_eq!(g.current_map_name(),"Studio_Runtime_NewMap");assert_eq!(g.actor.tile(),(7,5));
        g.teleport(7,11);step(&mut g,GbButton::Right,STEP);
        assert_eq!(g.current_map_name(),"Studio_Runtime_SecondNeighbor");assert_eq!(g.actor.tile(),(0,1));
        step(&mut g,GbButton::Left,STEP);
        assert_eq!(g.current_map_name(),"Studio_Runtime_NewMap");assert_eq!(g.actor.tile(),(7,11));
        g.teleport(7,9);step(&mut g,GbButton::Right,STEP);
        assert_eq!(g.current_map_name(),"Studio_Runtime_NewMap");assert_eq!(g.actor.tile(),(7,9),"gap remains walled");
    }
'''

GAME_TEST += r'''
    #[test]
    fn studio_authored_flight_flag_menu_and_landing() {
        let mut g=game_on("CeruleanCity",10,10);
        g.party[0].moves.push(("FLY".into(),15));g.set_flag("FLAG_BADGE03_GET");
        open_mon_menu(&mut g);pick_mon_row(&mut g,"FLY");idle_frames(&mut g,12);
        assert!(!g.menu.as_ref().unwrap().fly_unlocked.iter().any(|s|s=="STUDIO_RUNTIME_VILLAGE"));
        g.set_flag("FLAG_STUDIO_FLY_UNLOCK");idle_frames(&mut g,1);
        assert!(g.menu.as_ref().unwrap().fly_unlocked.iter().any(|s|s=="STUDIO_RUNTIME_VILLAGE"));
        let index=firered_data::region_map::fly_sections_in("kanto").position(|s|s.id=="STUDIO_RUNTIME_VILLAGE").unwrap();
        g.menu.as_mut().unwrap().fly_cursor=index;press(&mut g,GbButton::A);
        assert!(g.menu.is_none());assert_eq!(g.current_map_name(),"Studio_Runtime_NewMap");assert_eq!(g.actor.tile(),(2,4));
        let save=g.to_save();let mut restored=FireRedGame::new("PalletTown").unwrap();restored.load_save(&save);
        assert!(restored.has_flag("FLAG_STUDIO_FLY_UNLOCK"));assert_eq!(restored.actor.tile(),(2,4));
    }
'''

BALL_TEST = r'''
    #[test]
    fn studio_authored_protect_family_matches_native_single() {
        let d=dex();let c=chart();
        for enemy in [false,true] {
            for seed in 0..24 {
                let run=|custom:bool| {
                    let shield=if custom {"STUDIO_SHIELD"} else {"PROTECT"};
                    let endure=if custom {"STUDIO_ENDURE"} else {"ENDURE"};
                    let party=vec![Mon::new(&d,"CHARMANDER",40,&[shield,endure,"SPLASH"])];
                    let mut b=Battle::new(&d,party,"RATTATA",5,seed);
                    b.player.speed=if enemy {10}else{200};b.enemy.speed=if enemy {200}else{10};
                    let mut result=Vec::new();
                    for name in [shield,endure,shield,"SPLASH",shield,endure] {
                        b.enemy.moves=vec![(if enemy {name}else{"SPLASH"}.into(),30)];
                        b.plan_turn(&d,&c,if enemy {"SPLASH"}else{name});
                        result.push(if enemy {(b.enemy_protect_uses,b.enemy_protect,b.enemy_endure)}
                            else {(b.player_protect_uses,b.player_protect,b.player_endure)});
                    }
                    result
                };
                assert_eq!(run(true),run(false),"custom/native player or enemy parity: {enemy}/{seed}");
            }
        }
    }


    #[test]
    fn studio_authored_deleted_move_loads_empty_party_and_struggles() {
        const OLD:&str="STUDIO_RUNTIME_DELETED_MOVE";
        let d=dex();let c=chart();let mut game=crate::game::FireRedGame::new("PalletTown").unwrap();
        let mut save=game.to_save();save.party=vec![Mon::new(&d,"CHARMANDER",40,&["TACKLE"])];
        save.party[0].moves=vec![(OLD.into(),7)];save.party[0].pp_ups=[3,0,0,0];save.party[0].known_moves=vec![OLD.into()];
        let before=save.clone();game.load_save(&save);assert_eq!(save,before);
        let migrated=game.to_save();assert!(migrated.party[0].moves.is_empty());assert_eq!(migrated.party[0].pp_ups,[0;4]);assert!(migrated.party[0].known_moves.is_empty());
        game.load_save(&firered_data::SaveState::from_json(&migrated.to_json()).unwrap());
        let mut b=Battle::new(&d,game.to_save().party,"RATTATA",5,3);let hp=b.player.hp;let mut input=InputState::new();
        for _ in 0..400 {input.begin_frame();input.press(GbButton::A);b.update(&d,&c,&input);input.release(GbButton::A);if b.player_last_move.as_deref()==Some("STRUGGLE"){break;}}
        assert_eq!(b.player_last_move.as_deref(),Some("STRUGGLE"));assert!(b.player.hp<hp);assert!(b.player.moves.is_empty());
        assert!(d.move_(OLD).is_none());let index=d.all_moves().position(|m|m.name==OLD).unwrap();assert!(d.move_by_id(index as u32).is_none());
        assert_eq!(d.move_by_id(index as u32+1).unwrap().name,"STUDIO_RUNTIME_AFTER_MOVE_DELETE");
    }
    #[test]
    fn studio_authored_ball_capture_and_save() {
        let d=dex();let c=chart();
        let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",10,&["SCRATCH"])],"MEWTWO",70,7);
        settle_intro(&mut b,&d,&c);
        b.bag.slots.clear();b.bag.add("STUDIO_BALL",2);
        b.is_trainer=true;b.use_item(&d,"STUDIO_BALL");assert_eq!(b.bag.count("STUDIO_BALL"),2);assert!(b.pending_ball.is_none());
        b.is_trainer=false;b.use_item(&d,"STUDIO_BALL");assert_eq!(b.bag.count("STUDIO_BALL"),1);
        assert!(matches!(b.pending_ball.as_ref().unwrap().outcome,firered_data::CatchOutcome::Caught));
        assert_eq!(crate::ball_anim::BallKind::from_item("STUDIO_BALL").art_name(),"great");
        let idle=InputState::new();for _ in 0..900 {if b.caught.is_some(){break;}b.update(&d,&c,&idle);}
        let caught=b.caught.as_ref().expect("custom ball animation completed with caught mon");
        assert_eq!(caught.capture_ball,"STUDIO_BALL");
        let json=serde_json::to_value(caught).unwrap();let restored:Mon=serde_json::from_value(json.clone()).unwrap();assert_eq!(restored.capture_ball,"STUDIO_BALL");
        let mut old=json;old.as_object_mut().unwrap().remove("capture_ball");let legacy:Mon=serde_json::from_value(old).unwrap();assert_eq!(legacy.capture_ball,"POKE_BALL");
        use firered_data::studio_items::ball_bonus;
        assert_eq!(ball_bonus("STUDIO_NET",10,true,false,1),Some(45));assert_eq!(ball_bonus("STUDIO_NET",10,false,false,1),Some(12));
        assert_eq!(ball_bonus("STUDIO_NEST",5,false,false,1),Some(35));assert_eq!(ball_bonus("STUDIO_NEST",70,false,false,1),Some(10));
        assert_eq!(ball_bonus("STUDIO_TIMER",10,false,false,1),Some(10));assert_eq!(ball_bonus("STUDIO_TIMER",10,false,false,u32::MAX),Some(40));
        assert_eq!(ball_bonus("STUDIO_REPEAT",10,false,true,1),Some(30));assert_eq!(ball_bonus("STUDIO_REPEAT",10,false,false,1),Some(10));
    }
'''

BALL_TEST += r"""

    #[test]
    fn studio_authored_action_menu_single_and_safari() {
        let d=dex();let c=chart();assert!(crate::studio_ui::battle_actions().is_some());
        let step=|b:&mut Battle,key|{let mut i=InputState::new();i.begin_frame();i.press(key);b.update(&d,&c,&i);};
        let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",20,&["SCRATCH"])],"PIDGEY",10,3);
        settle_intro(&mut b,&d,&c);
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        b.draw(&mut fb);assert_eq!(fb.get_pixel(119,111),Some(Rgba::rgb(239,232,208)),"new origin and fill");
        assert_eq!(fb.get_pixel(121,116),Some(Rgba::rgb(41,49,49)),"cursor follows new origin");
        fb.save_png(std::path::Path::new("/tmp/studio-actions-single.png")).unwrap();
        step(&mut b,GbButton::Right);assert_eq!(b.debug_action_cursor(),1);step(&mut b,GbButton::A);assert!(matches!(b.phase,BattlePhase::BagMenu));
        step(&mut b,GbButton::B);assert!(matches!(b.phase,BattlePhase::Menu));
        step(&mut b,GbButton::Left);step(&mut b,GbButton::Down);assert_eq!(b.debug_action_cursor(),2);step(&mut b,GbButton::A);assert!(matches!(b.phase,BattlePhase::SwitchMenu));
        let mut fight=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",20,&["SCRATCH"])],"PIDGEY",10,3);settle_intro(&mut fight,&d,&c);
        step(&mut fight,GbButton::A);assert!(matches!(fight.phase,BattlePhase::MoveSelect));step(&mut fight,GbButton::B);assert!(matches!(fight.phase,BattlePhase::Menu));
        let mut safari=Battle::new_safari(&d,vec![Mon::new(&d,"CHARMANDER",12,&["SCRATCH"])],"NIDORAN_F",22,3,[31;6]);
        settle_intro(&mut safari,&d,&c);safari.draw(&mut fb);
        assert_eq!(fb.get_pixel(119,111),Some(Rgba::rgb(239,232,208)));
        fb.save_png(std::path::Path::new("/tmp/studio-actions-safari.png")).unwrap();
        step(&mut safari,GbButton::Right);assert_eq!(safari.debug_action_cursor(),1);step(&mut safari,GbButton::A);
        assert!(safari.safari_bait>0,"BAIT remains bait, never BAG");assert!(!matches!(safari.phase,BattlePhase::BagMenu));
    }
    #[test]
    fn studio_authored_single_hud_moves_colors_hp_and_flash() {
        let d=dex();let c=chart();let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",20,&["SCRATCH"])],"PIDGEY",10,3);
        b.box_entry=None;b.foe_box_entry=None;
        assert_eq!(b.box_slide_dx(false),140);assert_eq!(b.box_slide_dx(true),-148);
        settle_intro(&mut b,&d,&c);b.box_entry=Some(23);b.foe_box_entry=Some(23);b.bounce_t=None;
        b.enemy_status=StatusCondition::Poison;
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        let count=|fb:&FrameBuffer,c:Rgba,r:(u32,u32,u32,u32)| (r.1..r.3).flat_map(|y|(r.0..r.2).map(move|x|(x,y))).filter(|&(x,y)|fb.get_pixel(x,y)==Some(c)).count();
        b.hp_anim=Some((false,b.player.max_hp as i32,0));b.draw(&mut fb);
        assert!(count(&fb,Rgba::rgb(24,48,64),(100,65,204,104))>100,"player fill moved and recolored");
        assert!(count(&fb,Rgba::rgb(248,216,120),(116,68,190,82))>20,"name/level text moves with panel");
        assert!(count(&fb,Rgba::rgb(204,102,238),(28,26,52,34))>0,"foe status badge moved and recolored");
        assert!(count(&fb,Rgba::rgb(128,221,255),(148,81,196,89))>0,"HP animation displays current fill, not final HP");
        fb.save_png(std::path::Path::new("/tmp/studio-hud-single.png")).unwrap();
        b.hp_anim=Some((false,0,0));b.draw(&mut fb);
        assert_eq!(count(&fb,Rgba::rgb(128,221,255),(148,81,196,89)),0,"empty HP has no high-health fill");
        b.level_flash=Some(LevelFlash{t:8});b.draw(&mut fb);let coeff=b.level_flash.unwrap().coeff();
        let base=[160,80,48];let target=LevelFlash::TARGET;let expected=Rgba::rgb(blend5(base[0],target[0],coeff),blend5(base[1],target[1],coeff),blend5(base[2],target[2],coeff));
        assert!(count(&fb,expected,(100,65,204,104))>0,"level-up flash blends from custom border");
        let mut safari=Battle::new_safari(&d,vec![Mon::new(&d,"CHARMANDER",12,&["SCRATCH"])],"NIDORAN_F",22,3,[31;6]);safari.bag=firered_data::Bag::starter();settle_intro(&mut safari,&d,&c);safari.box_entry=Some(23);safari.bounce_t=None;safari.draw(&mut fb);
        assert!(count(&fb,Rgba::rgb(24,48,64),(100,56,212,94))>100,"Safari ball panel uses its own position");
    }
"""

HUD_DOUBLE_TEST = r"""

    #[test]
    fn studio_authored_action_menu_double() {
        let mut b=at_menu();assert!(crate::studio_ui::battle_actions().is_some());
        let f=frame(&b);assert_eq!(f.get_pixel(119,111),Some(Rgba::rgb(239,232,208)));
        assert_eq!(f.get_pixel(121,116),Some(Rgba::rgb(41,49,49)));
        f.save_png(std::path::Path::new("/tmp/studio-actions-double.png")).unwrap();
        press(&mut b,GbButton::Right);assert_eq!(b.cursor,1);
        press(&mut b,GbButton::Down);assert_eq!(b.cursor,3);
        press(&mut b,GbButton::Left);assert_eq!(b.cursor,2);
        press(&mut b,GbButton::Up);assert_eq!(b.cursor,0);
        press(&mut b,GbButton::A);assert!(!b.action_list,"FIGHT enters move selection");
        press(&mut b,GbButton::B);assert!(b.action_list,"cancel returns to actions");
        press(&mut b,GbButton::Right);press(&mut b,GbButton::A);
        assert!(b.bag_state.is_some(),"BAG retains action routing");
    }
    #[test]
    fn studio_authored_double_hud_moves_all_four_boxes_and_slides() {
        let mut b=at_menu();b.bounce_t=None;b.enemy[0].status=StatusCondition::Poison;
        let f=frame(&b);let fill=Rgba::rgb(24,48,64);
        for (x,y) in [(110,56),(20,0),(130,84),(0,30)] {
            assert!(count_colors(&f,&[fill],(x,y,x+101,y+28))>100,"all four frames take authored origins");
        }
        assert!(count_colors(&f,&[Rgba::rgb(204,102,238)],(28,16,52,24))>0,"double status uses HUD palette");
        f.save_png(std::path::Path::new("/tmp/studio-hud-double.png")).unwrap();
        b.box_entry_t=0;
        for (slot,x) in [110,20,130,0].into_iter().enumerate(){let foe=slot%2==1;let dx=b.box_slide_dx(slot,foe);assert!(if foe{x+dx+128<=0}else{x+dx>=240},"entry hides each relocated box");}
        b.box_entry_t=43;for slot in 0..4 {assert_eq!(b.box_slide_dx(slot,slot%2==1),0);}
    }
"""

BALL_TEST += r"""
    #[test]
    fn studio_authored_held_reflected_and_future_single() {
        let d=dex();let c=chart();
        for (mv,reply) in [("TACKLE","COUNTER"),("EMBER","MIRROR_COAT")] {
            let run=|held:bool|{let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",30,&[mv])],"SNORLAX",30,71);b.player.ability=None;b.player.speed=1000;b.player.max_hp=200;b.player.hp=200;b.enemy.ability=None;b.enemy.max_hp=3000;b.enemy.hp=3000;b.enemy.moves=vec![(reply.into(),20)];if held {b.player.held_item=Some("STUDIO_HIT_FRUIT".into());}b.plan_turn(&d,&c,mv);b};
            let plain=run(false);let healed=run(true);assert!(plain.player.hp>0 && plain.player.hp<200);assert_eq!(healed.player.hp,(plain.player.hp+40).min(200));assert_eq!(healed.player_last_consumed.as_deref(),Some("STUDIO_HIT_FRUIT"));
        }
        let run=|held:bool,hp:u16|{let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",30,&["SPLASH"])],"PIDGEY",30,71);b.player.ability=None;b.player.max_hp=200;b.player.hp=hp;b.enemy.ability=None;b.enemy.moves=vec![("SPLASH".into(),40)];if held{b.player.held_item=Some("STUDIO_HIT_FRUIT".into());}b.future_shot=Some(FutureShot{attacker_is_player:false,turns:1,damage:30,move_name:"DOOM_DESIRE".into()});b.plan_turn(&d,&c,"SPLASH");b};
        let plain=run(false,80);let healed=run(true,80);assert!(plain.player.hp<80);assert_eq!(healed.player.hp,plain.player.hp+40);assert!(healed.player.held_item.is_none());
        let dead=run(true,1);assert_eq!(dead.player.hp,0);assert!(dead.player.held_item.is_some());
    }
    #[test]
    fn studio_authored_after_hit_item_single_before_next_action_and_guards() {
        let d=dex();let c=chart();let make=||{let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",30,&["TACKLE"])],"PIDGEY",30,71);b.player.ability=None;b.player.speed=1000;b.player.max_hp=2000;b.player.hp=2000;b.enemy.ability=None;b.enemy.max_hp=200;b.enemy.hp=80;b.enemy.speed=1;b.enemy.moves=vec![("TACKLE".into(),35)];b};
        let mut plain=make();plain.plan_turn(&d,&c,"TACKLE");let hp=plain.enemy.hp;assert!(hp>0 && hp<80);
        let mut b=make();b.enemy.held_item=Some("STUDIO_HIT_FRUIT".into());let steps=b.plan_turn(&d,&c,"TACKLE");assert_eq!(b.enemy.hp,(hp+40).min(200));assert!(b.enemy.held_item.is_none());assert_eq!(b.enemy_last_consumed.as_deref(),Some("STUDIO_HIT_FRUIT"));
        let heal=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t.contains("restored HP with"))).unwrap();let attack=steps.iter().position(|s|matches!(s,Step::Attack{attacker_is_player:false,..})).unwrap();assert!(heal<attack);
        let mut sub=make();sub.enemy.held_item=Some("STUDIO_HIT_FRUIT".into());sub.enemy_sub=2000;sub.plan_turn(&d,&c,"TACKLE");assert_eq!(sub.enemy.hp,80);assert!(sub.enemy.held_item.is_some());
        let mut lethal=make();lethal.enemy.hp=1;lethal.enemy.held_item=Some("STUDIO_HIT_FRUIT".into());lethal.plan_turn(&d,&c,"TACKLE");assert_eq!(lethal.enemy.hp,0);assert!(lethal.enemy.held_item.is_some());
        let mut blocked=make();blocked.enemy.moves=vec![("PROTECT".into(),10)];blocked.enemy.held_item=Some("STUDIO_HIT_FRUIT".into());blocked.plan_turn(&d,&c,"TACKLE");assert_eq!(blocked.enemy.hp,80);assert!(blocked.enemy.held_item.is_some());
        let mut saw_miss=false;
        for seed in 1..32 {
            let mut miss=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",30,&["FISSURE"])],"PIDGEY",30,seed);
            miss.player.ability=None;miss.enemy.ability=None;miss.enemy.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];miss.enemy.max_hp=200;miss.enemy.hp=80;miss.enemy.moves=vec![("SPLASH".into(),40)];miss.enemy.held_item=Some("STUDIO_HIT_FRUIT".into());
            let steps=miss.plan_turn(&d,&c,"FISSURE");
            if steps.iter().any(|s|matches!(s,Step::Attack{attacker_is_player:true,missed:true,..})) {
                assert_eq!(miss.enemy.hp,80);assert!(miss.enemy.held_item.is_some());saw_miss=true;break;
            }
        }
        assert!(saw_miss,"exercise a real accuracy miss");

    }
    #[test]
    fn studio_authored_consumable_held_single_recycle_and_finish() {
        let d=dex();let c=chart();let mut party=vec![Mon::new(&d,"CHARMANDER",30,&["SPLASH","RECYCLE"])];
        let mut b=Battle::new(&d,party.clone(),"PIDGEY",20,5);b.player.ability=None;b.player.max_hp=200;b.player.hp=101;b.player.held_item=Some("STUDIO_FRUIT".into());b.enemy.ability=None;b.enemy.moves=vec![("SPLASH".into(),40)];
        b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.held_item.as_deref(),Some("STUDIO_FRUIT"));assert_eq!(b.player.hp,101);
        b.player.hp=50;b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.hp,90);assert!(b.player.held_item.is_none());assert_eq!(b.player_last_consumed.as_deref(),Some("STUDIO_FRUIT"));
        b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.hp,90,"cannot consume twice");
        let mut bag=firered_data::Bag::default();b.finish(&mut party,&mut bag);assert!(party[0].held_item.is_none());
        let restored:Vec<Mon>=serde_json::from_value(serde_json::to_value(&party).unwrap()).unwrap();assert!(restored[0].held_item.is_none());
        b.player.hp=200;b.plan_turn(&d,&c,"RECYCLE");assert_eq!(b.player.held_item.as_deref(),Some("STUDIO_FRUIT"));assert!(b.player_last_consumed.is_none());
    }
    #[test]
    fn studio_authored_held_items_single_damage_heal_and_removal() {
        let d=dex();let c=chart();let damage=|held:Option<&str>,guard:Option<&str>,mv:&str|{
            let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",30,&[mv])],"SNORLAX",40,71);
            b.player.ability=None;b.player.held_item=held.map(str::to_string);b.player.max_hp=200;b.player.hp=50;
            b.enemy.ability=None;b.enemy.held_item=guard.map(str::to_string);b.enemy.max_hp=3000;b.enemy.hp=3000;b.enemy.moves=vec![("SPLASH".into(),40)];
            b.plan_turn(&d,&c,mv);(3000-b.enemy.hp,b.player.hp)
        };
        let plain=damage(None,None,"EMBER");let boosted=damage(Some("STUDIO_CHARM"),None,"EMBER");assert!(boosted.0>plain.0);assert_eq!(boosted.1,70);
        assert_eq!(damage(Some("STUDIO_CHARM"),Some("STUDIO_GUARD"),"EMBER").0,plain.0);
        assert_eq!(damage(Some("STUDIO_CHARM"),Some("STUDIO_GUARD"),"SEISMIC_TOSS").0,damage(None,None,"SEISMIC_TOSS").0);
        let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",30,&["SPLASH"])],"PIDGEY",20,5);
        b.player.ability=None;b.player.held_item=Some("STUDIO_CHARM".into());b.player.max_hp=200;b.player.hp=10;b.player_status=StatusCondition::Poison;
        b.enemy.ability=None;b.enemy.moves=vec![("SPLASH".into(),40)];b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.hp,5,"heal before poison");
        assert_eq!(b.player.held_item.as_deref(),Some("STUDIO_CHARM"));
        let saved=serde_json::to_value(&b.player).unwrap();let restored:Mon=serde_json::from_value(saved).unwrap();assert_eq!(restored.held_item,b.player.held_item);
        b.player_status=StatusCondition::None;b.player.hp=50;b.player.held_item=None;b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.hp,50,"removed item stops healing");
        b.player.held_item=Some("STUDIO_CHARM".into());b.player.hp=0;assert!(firered_data::studio_items::held_turn_end(&mut b.player).is_none());assert_eq!(b.player.hp,0);
    }
    #[test]
    fn studio_authored_stage_ability_single_damage_threshold_and_caps() {
        let d=dex();let c=chart();
        let make=||{let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",30,&["TACKLE","SPLASH"])],"SNORLAX",40,71);b.player.ability=None;b.player.max_hp=200;b.player.hp=100;b.enemy.ability=None;b.enemy.max_hp=60000;b.enemy.hp=60000;b.enemy.moves=vec![("SPLASH".into(),40)];b};
        let mut plain=make();plain.plan_turn(&d,&c,"TACKLE");let damage=60000-plain.enemy.hp;
        let mut b=make();b.player.ability=Some("STUDIO_FOCUS".into());let lines=b.switchin_lines(true);assert!(lines.iter().any(|t|t.contains("ATTACK rose")));assert_eq!(b.player_stages.attack,2);
        b.plan_turn(&d,&c,"TACKLE");assert!(60000-b.enemy.hp>damage);assert_eq!(b.player_stages.speed,1);assert_eq!(b.player_stages.defense,-1);
        for _ in 0..8 {b.plan_turn(&d,&c,"SPLASH");}assert_eq!(b.player_stages.speed,6);assert_eq!(b.player_stages.defense,-6);
        b.player_stages.speed=0;b.player.hp=101;b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player_stages.speed,0,"HP above threshold");
        b.player.hp=0;let stages=b.player_stages;assert!(b.switchin_lines(true).is_empty());assert_eq!(b.player_stages.attack,stages.attack);
    }
    #[test]
    fn studio_authored_weather_ability_single_damage_and_timer() {
        let d=dex();let c=chart();
        let make=|| {let mut b=Battle::new(&d,vec![Mon::new(&d,"BLASTOISE",30,&["SURF"])],"SNORLAX",40,5);b.player.ability=None;b.enemy.ability=None;b.enemy.max_hp=3000;b.enemy.hp=3000;b.enemy.moves=vec![("SPLASH".into(),40)];b};
        let mut dry=make();dry.plan_turn(&d,&c,"SURF");let base=3000-dry.enemy.hp;
        let mut b=make();b.player.ability=Some("STUDIO_RAIN_CALL".into());settle_intro(&mut b,&d,&c);
        assert_eq!((b.weather,b.weather_turns,b.weather_permanent),(1,3,false));
        b.plan_turn(&d,&c,"SURF");assert!(3000-b.enemy.hp>base);assert_eq!(b.weather_turns,2);
        assert!(b.entry_weather_for(true).is_some());assert_eq!(b.weather_turns,3,"same timed weather refreshes");
        for _ in 0..3 {b.ent_weather_timer(&mut vec![]);}assert_eq!(b.weather,0);
        b.player.ability=Some("STUDIO_HAIL_CALL".into());b.entry_weather_for(true);assert_eq!((b.weather,b.weather_permanent),(4,true));
        for _ in 0..9 {b.ent_weather_timer(&mut vec![]);}assert_eq!(b.weather,4);
        b.enemy.ability=Some("CLOUD_NINE".into());assert_eq!(b.eff_weather(),0);
        b.enemy.ability=Some("DROUGHT".into());b.entry_weather_for(false);assert_eq!(b.weather,2);
        b.set_map_weather(1);b.player.ability=Some("STUDIO_RAIN_CALL".into());assert!(b.entry_weather_for(true).is_none());assert!(b.weather_permanent);
        b.player.hp=0;b.weather=0;assert!(b.entry_weather_for(true).is_none());assert_eq!(b.weather,0);
    }
    #[test]
    fn studio_authored_healing_ability_single_entry_and_turn() {
        let d=dex();let c=chart();
        let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",30,&["SPLASH"])],"PIDGEY",30,71);
        b.player.ability=Some("STUDIO_RENEWAL".into());b.player.max_hp=200;b.player.hp=50;
        b.enemy.ability=None;b.enemy.moves=vec![("SPLASH".into(),40)];
        assert!(b.apply_switchin_abilities().iter().any(|t|t.contains("RENEWAL")));assert_eq!(b.player.hp,100);
        b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.hp,120,"turn end heals ten percent max HP");
        b.player.hp=101;assert!(b.switchin_lines(true).is_empty());assert_eq!(b.player.hp,101);
        b.player.hp=40;assert!(!b.switchin_lines(true).is_empty());assert_eq!(b.player.hp,90,"fresh switch-in invokes rule again");
        b.player.hp=0;assert!(b.switchin_lines(true).is_empty());assert_eq!(b.player.hp,0,"never revives");
        b.player.hp=199;b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.hp,200,"clamps to maximum");
        b.player.hp=10;b.player_status=firered_data::StatusCondition::Poison;
        let steps=b.plan_turn(&d,&c,"SPLASH");assert_eq!(b.player.hp,5,"heals 20 before poison takes 25");
        let heal=steps.iter().position(|s|matches!(s,Step::ShowText(t) if t.contains("RENEWAL"))).unwrap();
        let poison=steps.iter().position(|s|matches!(s,Step::Residual{is_player:true,..})).unwrap();assert!(heal<poison);

    }
    #[test]
    fn studio_authored_deleted_ability_native_effect_after_load() {
        let d=dex();let c=chart();let mut saved=crate::game::FireRedGame::new("PalletTown").unwrap().to_save();
        let mut mon=Mon::new(&d,"STUDIO_RETIRED_AURA_BIRD",30,&["EMBER"]);mon.ability=Some("STUDIO_RETIRED_AURA".into());saved.party=vec![mon];let migrated=saved.migrated_content();
        let run=|native:bool|{let mut b=Battle::new(&d,migrated.party.clone(),"PIDGEY",30,71);if !native{b.player.ability=None;}b.player.max_hp=200;b.player.hp=30;b.player.speed=1000;b.enemy.ability=None;b.enemy.max_hp=2000;b.enemy.hp=2000;b.enemy.moves=vec![("SPLASH".into(),40)];b.plan_turn(&d,&c,"EMBER");2000-b.enemy.hp};
        let plain=run(false);assert!(plain>0);assert!(run(true)>plain*13/10,"replacement BLAZE must trigger native pinch boost");
    }

    #[test]
    fn studio_authored_renamed_ability_weather_damage_after_save_migration() {
        let d=dex();let c=chart();
        let mut save=crate::game::FireRedGame::new("PalletTown").unwrap().to_save();
        let mut mon=Mon::new(&d,"STUDIO_CLIMATE_BIRD",30,&["TACKLE"]);mon.ability=Some("STUDIO_LEGACY_CLIMATE".into());save.party=vec![mon];
        let migrated=save.migrated_content();assert_eq!(migrated.party[0].ability.as_deref(),Some("STUDIO_FINAL_CLIMATE"));
        let run=|weather:u8,suppress:Option<&str>| {
            let mut b=Battle::new(&d,migrated.party.clone(),"PIDGEY",30,71);
            b.weather=weather;b.weather_turns=5;b.player.speed=1000;
            b.enemy.ability=suppress.map(str::to_string);b.enemy.max_hp=2000;b.enemy.hp=2000;b.enemy.moves=vec![("SPLASH".into(),40)];
            b.plan_turn(&d,&c,"TACKLE");2000-b.enemy.hp
        };
        let plain=run(0,None);assert!(plain>0);assert!(run(1,None)>plain*18/10);
        assert_eq!(run(2,None),plain);assert_eq!(run(1,Some("CLOUD_NINE")),plain);
    }

    #[test]
    fn studio_authored_ability_changes_real_single_damage_and_persists() {
        let d=dex();let c=chart();
        let mon=Mon::new(&d,"STUDIO_BIRD",20,&["EMBER"]);
        assert_eq!(mon.ability.as_deref(),Some("STUDIO_EMBER_HEART"));
        let saved=serde_json::to_value(&mon).unwrap();let restored:Mon=serde_json::from_value(saved).unwrap();
        assert_eq!(restored.ability,mon.ability);
        assert_eq!(firered_data::summary::ability_text("STUDIO_EMBER_HEART"),Some("Boosts FIRE below half HP."));
        assert_eq!(firered_data::studio_abilities::display_name("STUDIO_EMBER_HEART"),"EMBER HEART");
        let damage=|ability:Option<&str>,hp:u16,mv:&str,guard:Option<&str>| {
            let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",30,&[mv])],"PIDGEY",30,71);
            b.player.ability=ability.map(str::to_string);b.player.max_hp=200;b.player.hp=hp;b.player.speed=1000;
            b.enemy.ability=guard.map(str::to_string);b.enemy.max_hp=2000;b.enemy.hp=2000;b.enemy.moves=vec![("SPLASH".into(),40)];
            b.plan_turn(&d,&c,mv);2000-b.enemy.hp
        };
        let plain=damage(None,100,"EMBER",None);let boosted=damage(Some("STUDIO_EMBER_HEART"),100,"EMBER",None);
        assert!(plain>0 && boosted>plain*18/10,"custom rule affects actual planned HP damage");
        assert_eq!(damage(Some("STUDIO_EMBER_HEART"),101,"EMBER",None),damage(None,101,"EMBER",None));
        assert_eq!(damage(Some("STUDIO_EMBER_HEART"),100,"TACKLE",None),damage(None,100,"TACKLE",None));
        assert_eq!(damage(Some("STUDIO_EMBER_HEART"),100,"SEISMIC_TOSS",Some("STUDIO_MIRROR_WARD")),damage(None,100,"SEISMIC_TOSS",None));
        assert_eq!(damage(Some("STUDIO_EMBER_HEART"),100,"EMBER",Some("STUDIO_MIRROR_WARD")),plain);
        assert!(damage(None,100,"EMBER",Some("STUDIO_MIRROR_WARD")) < plain);
    }
"""
HUD_DOUBLE_TEST += r"""
    #[test]
    fn studio_authored_held_reflected_and_bide_double() {
        let d=dex();let c=chart();
        for (mv,reply) in [("TACKLE","COUNTER"),("EMBER","MIRROR_COAT")] {
            let run=|held:bool|{let mut b=at_menu();for m in b.player.iter_mut().chain(b.enemy.iter_mut()){m.mon.ability=None;m.mon.moves=vec![("SPLASH".into(),40)];m.mon.max_hp=3000;m.mon.hp=3000;}for m in &mut b.player {m.mon.max_hp=200;m.mon.hp=200;if held{m.mon.held_item=Some("STUDIO_HIT_FRUIT".into());}}b.player[0].mon.moves=vec![(mv.into(),20)];b.player[0].mon.speed=1000;b.enemy[0].mon.moves=vec![(reply.into(),20)];b.choose_action(&d,&c,0,mv,0);b.choose_action(&d,&c,1,"SPLASH",0);b};
            let plain=run(false);let healed=run(true);let sum=|b:&DoubleBattle|b.player.iter().map(|p|p.mon.hp as u32).sum::<u32>();assert!(sum(&plain)<400);assert!(sum(&healed)>sum(&plain));assert!(healed.player.iter().any(|p|p.last_consumed.as_deref()==Some("STUDIO_HIT_FRUIT")));
        }
        let mut b=at_menu();for m in b.player.iter_mut().chain(b.enemy.iter_mut()){m.mon.ability=None;m.mon.moves=vec![("SPLASH".into(),40)];}
        b.player[0].bide_phase=3;b.player[0].bide_stored=20;b.enemy[0].mon.max_hp=200;b.enemy[0].mon.hp=80;b.enemy[0].mon.held_item=Some("STUDIO_HIT_FRUIT".into());
        b.choose_action(&d,&c,0,"SPLASH",0);b.choose_action(&d,&c,1,"SPLASH",0);assert_eq!(b.enemy[0].mon.hp,80);assert!(b.enemy[0].mon.held_item.is_none());
    }
    #[test]
    fn studio_authored_after_hit_item_double_damage_and_substitute() {
        let d=dex();let c=chart();let run=|held:bool,sub:bool| {let mut b=at_menu();for m in b.player.iter_mut().chain(b.enemy.iter_mut()){m.mon.ability=None;m.mon.moves=vec![("SPLASH".into(),40)];}
            b.player[0].mon.moves=vec![("TACKLE".into(),35)];b.enemy[0].mon.max_hp=200;b.enemy[0].mon.hp=80;if held {b.enemy[0].mon.held_item=Some("STUDIO_HIT_FRUIT".into());}if sub {b.enemy[0].sub_hp=2000;}
            b.choose_action(&d,&c,0,"TACKLE",0);b.choose_action(&d,&c,1,"SPLASH",0);b};
        let plain=run(false,false);let hit=run(true,false);assert!(plain.enemy[0].mon.hp>0 && plain.enemy[0].mon.hp<80);assert_eq!(hit.enemy[0].mon.hp,(plain.enemy[0].mon.hp+40).min(200));assert!(hit.enemy[0].mon.held_item.is_none());assert_eq!(hit.enemy[0].last_consumed.as_deref(),Some("STUDIO_HIT_FRUIT"));
        let sub=run(true,true);assert_eq!(sub.enemy[0].mon.hp,80);assert!(sub.enemy[0].mon.held_item.is_some());
    }
    #[test]
    fn studio_authored_consumable_held_double_recycle() {
        let d=dex();let c=chart();let mut b=at_menu();for m in b.player.iter_mut().chain(b.enemy.iter_mut()){m.mon.ability=None;m.mon.moves=vec![("SPLASH".into(),40)];}
        b.player[0].mon.moves=vec![("RECYCLE".into(),10)];b.player[0].mon.max_hp=200;b.player[0].mon.hp=200;b.player[0].mon.held_item=Some("STUDIO_FRUIT".into());
        b.ent_battler_chain(Side::Player,0);assert_eq!(b.player[0].mon.held_item.as_deref(),Some("STUDIO_FRUIT"));
        b.player[0].mon.hp=0;b.ent_battler_chain(Side::Player,0);assert!(b.player[0].mon.held_item.is_some());
        b.player[0].mon.hp=50;b.ent_battler_chain(Side::Player,0);assert_eq!(b.player[0].mon.hp,90);assert!(b.player[0].mon.held_item.is_none());assert_eq!(b.player[0].last_consumed.as_deref(),Some("STUDIO_FRUIT"));
        b.ent_battler_chain(Side::Player,0);assert_eq!(b.player[0].mon.hp,90);
        b.player[0].mon.hp=200;b.choose_action(&d,&c,0,"RECYCLE",0);b.choose_action(&d,&c,1,"SPLASH",0);
        assert_eq!(b.player[0].mon.held_item.as_deref(),Some("STUDIO_FRUIT"));assert!(b.player[0].last_consumed.is_none());
    }
    #[test]
    fn studio_authored_held_items_double_damage_heal_and_removal() {
        let d=dex();let c=chart();let damage=|held:Option<&str>,guard:Option<&str>|{let mut b=at_menu();for m in b.player.iter_mut().chain(b.enemy.iter_mut()){m.mon.ability=None;m.mon.moves=vec![("SPLASH".into(),40)];m.mon.max_hp=3000;m.mon.hp=3000;}
            b.player[0].mon.max_hp=200;b.player[0].mon.hp=50;b.player[0].mon.held_item=held.map(str::to_string);b.player[0].mon.moves=vec![("EMBER".into(),25)];b.enemy[0].mon.held_item=guard.map(str::to_string);
            b.choose_action(&d,&c,0,"EMBER",0);b.choose_action(&d,&c,1,"SPLASH",0);(3000-b.enemy[0].mon.hp,b.player[0].mon.hp)};
        let plain=damage(None,None);let boosted=damage(Some("STUDIO_CHARM"),None);assert!(boosted.0>plain.0);assert_eq!(boosted.1,70);assert_eq!(damage(Some("STUDIO_CHARM"),Some("STUDIO_GUARD")).0,plain.0);
        let mut b=at_menu();b.player[0].mon.ability=None;b.player[0].mon.held_item=Some("STUDIO_CHARM".into());b.player[0].mon.max_hp=200;b.player[0].mon.hp=10;b.player[0].status=StatusCondition::Poison;
        b.ent_battler_chain(Side::Player,0);assert_eq!(b.player[0].mon.hp,5);
        b.player[0].status=StatusCondition::None;b.player[0].mon.hp=50;b.player[0].mon.held_item=None;b.ent_battler_chain(Side::Player,0);assert_eq!(b.player[0].mon.hp,50);
    }
    #[test]
    fn studio_authored_stage_ability_double_damage_threshold_and_caps() {
        let d=dex();let c=chart();
        let make=||{let mut b=at_menu();for m in b.player.iter_mut().chain(b.enemy.iter_mut()){m.mon.ability=None;m.mon.moves=vec![("SPLASH".into(),40)];m.mon.max_hp=60000;m.mon.hp=60000;}b.player[0].mon.max_hp=200;b.player[0].mon.hp=100;b.player[0].mon.moves=vec![("TACKLE".into(),35)];b};
        let attack=|b:&mut DoubleBattle|{b.choose_action(&d,&c,0,"TACKLE",0);b.choose_action(&d,&c,1,"SPLASH",0);60000-b.enemy[0].mon.hp};
        let mut plain=make();let damage=attack(&mut plain);let mut b=make();b.player[0].mon.ability=Some("STUDIO_FOCUS".into());b.entry_abilities(Side::Player,0);assert_eq!(b.player[0].stages.attack,2);assert!(attack(&mut b)>damage);
        assert_eq!((b.player[0].stages.speed,b.player[0].stages.defense),(1,-1));
        for _ in 0..8 {b.ent_battler_chain(Side::Player,0);}assert_eq!((b.player[0].stages.speed,b.player[0].stages.defense),(6,-6));
        b.player[0].mon.hp=101;b.player[0].stages.speed=0;b.ent_battler_chain(Side::Player,0);assert_eq!(b.player[0].stages.speed,0);
        b.player[0].mon.hp=0;b.entry_abilities(Side::Player,0);b.ent_battler_chain(Side::Player,0);assert_eq!(b.player[0].stages.attack,2);
    }
    #[test]
    fn studio_authored_weather_ability_double_entry_timer_and_suppression() {
        let d=dex();let c=chart();let mut p=Mon::new(&d,"SQUIRTLE",30,&["WATER_GUN"]);p.ability=Some("STUDIO_RAIN_CALL".into());
        let mut other=Mon::new(&d,"PIDGEY",30,&["SPLASH"]);other.ability=None;
        let b=DoubleBattle::new_trainer(&d,&[p,other.clone()],"YOUNG_COUPLE_GIA_JES","TEST",20,vec![other.clone(),other],71);
        assert_eq!((b.weather,b.weather_turns,b.weather_permanent),(1,3,false));
        let damage=|rain:bool| {let mut b=at_menu();for m in b.player.iter_mut().chain(b.enemy.iter_mut()){m.mon.ability=None;m.mon.moves=vec![("SPLASH".into(),40)];m.mon.max_hp=2000;m.mon.hp=2000;}
          b.player[0].mon.moves=vec![("WATER_GUN".into(),25)];if rain {b.player[0].mon.ability=Some("STUDIO_RAIN_CALL".into());b.entry_abilities(Side::Player,0);}
          b.choose_action(&d,&c,0,"WATER_GUN",0);b.choose_action(&d,&c,1,"SPLASH",0);2000-b.enemy[0].mon.hp};assert!(damage(true)>damage(false));
        let mut b=at_menu();b.player[0].mon.ability=Some("STUDIO_RAIN_CALL".into());b.entry_abilities(Side::Player,0);
        for _ in 0..3 {b.ent_weather(&d,&[]);}assert_eq!(b.weather,0);
        b.player[0].mon.ability=Some("STUDIO_HAIL_CALL".into());b.entry_abilities(Side::Player,0);
        for _ in 0..9 {b.ent_weather(&d,&[]);}assert_eq!((b.weather,b.weather_permanent),(4,true));
        b.enemy[0].mon.ability=Some("CLOUD_NINE".into());assert_eq!(b.eff_weather(),0);
        b.enemy[0].mon.ability=Some("DROUGHT".into());b.entry_abilities(Side::Enemy,0);assert_eq!(b.weather,2);
    }
    #[test]
    fn studio_authored_healing_ability_double_entry_and_turn() {
        let d=dex();let c=chart();let mut b=at_menu();
        for member in b.player.iter_mut().chain(b.enemy.iter_mut()) {member.mon.ability=None;member.mon.moves=vec![("SPLASH".into(),40)];}
        b.player[0].mon.ability=Some("STUDIO_RENEWAL".into());b.player[0].mon.max_hp=200;b.player[0].mon.hp=50;
        b.entry_abilities(Side::Player,0);assert_eq!(b.player[0].mon.hp,100);
        b.choose_action(&d,&c,0,"SPLASH",0);b.choose_action(&d,&c,1,"SPLASH",0);assert_eq!(b.player[0].mon.hp,120);
        b.player[0].mon.hp=0;b.entry_abilities(Side::Player,0);b.ent_battler_chain(Side::Player,0);assert_eq!(b.player[0].mon.hp,0);
        b.player[0].mon.hp=199;b.ent_battler_chain(Side::Player,0);assert_eq!(b.player[0].mon.hp,200);
        b.player[0].mon.hp=10;b.player[0].status=firered_data::StatusCondition::Poison;
        b.ent_battler_chain(Side::Player,0);assert_eq!(b.player[0].mon.hp,5,"heals before poison");

    }
    #[test]
    fn studio_authored_ability_changes_real_double_damage() {
        let damage=|ability:Option<&str>,guard:Option<&str>| {
            let d=dex();let c=chart();let mut b=at_menu();
            b.player[0].mon.ability=ability.map(str::to_string);b.player[0].mon.moves=vec![("EMBER".into(),25)];
            b.player[0].mon.max_hp=200;b.player[0].mon.hp=100;b.player[0].mon.sp_atk=100;b.player[0].mon.speed=1000;
            b.player[1].mon.moves=vec![("SPLASH".into(),40)];
            for foe in &mut b.enemy {foe.mon.ability=None;foe.mon.moves=vec![("SPLASH".into(),40)];foe.mon.max_hp=2000;foe.mon.hp=2000;}
            b.enemy[0].mon.ability=guard.map(str::to_string);
            b.choose_action(&d,&c,0,"EMBER",0);b.choose_action(&d,&c,1,"SPLASH",0);
            2000-b.enemy[0].mon.hp
        };
        let plain=damage(None,None);assert!(plain>0);assert!(damage(Some("STUDIO_EMBER_HEART"),None)>plain*18/10);
        assert_eq!(damage(Some("STUDIO_EMBER_HEART"),Some("STUDIO_MIRROR_WARD")),plain);
    }
"""

GAME_TEST += r'''
    #[test]
    fn studio_authored_cave_source_reaches_game() {
        let well=firered_data::maps::GameMap::load("Johto_Azalea_SlowpokeWell_B1F").unwrap();
        assert_eq!(well.behavior_at(17,15),0x61);assert!(well.is_blocked(7,11));
        assert!(!well.is_blocked(14,7));assert!(well.metatile(well.block_at(14,7)&1023).is_some());
        let mut g=game_on("Studio_Runtime_Cave",3,4);
        assert_eq!((g.map.map_width(),g.map.map_height()),(12,10));
        assert!(g.map.is_blocked(0,0));assert!(!g.map.is_blocked(3,4));
        assert_eq!(g.map.behavior_at(0,2),0x61);
        let mt=g.map.metatile(g.map.block_at(3,4)&1023).unwrap();
        assert!(mt.entries.iter().any(|e|g.map.tile(e&1023).unwrap().iter().any(|v|*v!=0)));
        g.actor.set_facing(Direction::Up);press(&mut g,GbButton::A);
        for _ in 0..30 {g.update(&InputState::new());}
        assert!(g.has_flag("FLAG_STUDIO_EXPANSION"));
    }
'''

GAME_TEST += r'''
    #[test]
    fn studio_authored_flow_branches_and_returns() {
        let mut g=game_on("Studio_Runtime_Cave",4,4);
        g.actor.set_facing(Direction::Up);press(&mut g,GbButton::A);
        for _ in 0..40 {g.update(&InputState::new());}
        assert!(g.has_flag("FLAG_STUDIO_FLOW_DONE"));
        assert_eq!(g.var_value("VAR_STUDIO_FLOW_COUNT"),1);
        assert_eq!(g.var_value("VAR_STUDIO_FLOW_RETURNED"),7);
        press(&mut g,GbButton::A);for _ in 0..40 {g.update(&InputState::new());}
        assert_eq!(g.var_value("VAR_STUDIO_FLOW_COUNT"),1);
        assert_eq!(g.var_value("VAR_STUDIO_FLOW_REVISIT"),1);
    }
'''

GAME_TEST += r'''
    #[test]
    fn studio_authored_state_rename_restores_legacy_progress() {
        let g=FireRedGame::new("PalletTown").unwrap();
        let mut old=g.to_save();
        old.story_flags.push("FLAG_STUDIO_MIGRATION_OLD".into());
        old.vars.push(("VAR_STUDIO_MIGRATION_OLD".into(), 42));
        let mut restored=FireRedGame::new("Route1").unwrap();
        restored.load_save(&old);
        assert!(restored.has_flag("FLAG_STUDIO_MIGRATION_NEW"));
        assert!(!restored.has_flag("FLAG_STUDIO_MIGRATION_OLD"));
        assert_eq!(restored.var_value("VAR_STUDIO_MIGRATION_NEW"),42);
        assert_eq!(restored.var_value("VAR_STUDIO_MIGRATION_OLD"),0);
        restored.clear_flag("FLAG_STUDIO_MIGRATION_NEW");
        restored.set_var("VAR_STUDIO_MIGRATION_NEW",0);
        let saved=restored.to_save();restored.load_save(&saved);
        assert!(!restored.has_flag("FLAG_STUDIO_MIGRATION_NEW"));
        assert_eq!(restored.var_value("VAR_STUDIO_MIGRATION_NEW"),0);
        assert!(old.story_flags.iter().any(|f|f=="FLAG_STUDIO_MIGRATION_OLD"));
    }
'''

GAME_TEST += r'''
    #[test]
    fn studio_authored_parallel_choreography_restores_camera_and_control() {
        let mut g=game_on("PalletTown",9,10);
        let owner=g.npcs.iter().position(|n|n.sprite_name=="studio_runtime_guard").unwrap();
        let npc_start=(g.npcs[owner].px,g.npcs[owner].py);
        let player_start=(g.actor.px(),g.actor.py());
        assert!(g.start_script("Studio_Runtime_Choreography",Some(owner)));
        assert_eq!(g.movements.len(),3);
        assert!(g.camera_locked && g.camera_object.is_some() && g.script_lock);
        idle_frames(&mut g,8);
        assert!(g.npcs[owner].px>npc_start.0);
        assert!(g.actor.px()<player_start.0);
        assert!(g.camera_object.unwrap().1<player_start.1);
        let mut frame=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0));
        g.draw(&mut frame);frame.save_png(std::path::Path::new("/tmp/studio-choreography-running.png")).unwrap();
        idle_frames(&mut g,24);
        assert!(!g.has_flag("FLAG_STUDIO_CHOREOGRAPHY_DONE"),"waits for the longest camera track");
        assert!(g.camera_locked);
        idle_frames(&mut g,48);
        assert!(!g.has_flag("FLAG_STUDIO_CHOREOGRAPHY_DONE"));
        assert!(g.camera_locked && g.script_lock);
        assert!(g.camera_object.unwrap().1 < player_start.1-16.0,"second camera track continues from first endpoint");
        idle_frames(&mut g,100);
        assert!(g.has_flag("FLAG_STUDIO_CHOREOGRAPHY_DONE"));
        assert_eq!((g.npcs[owner].px,g.npcs[owner].py),(npc_start.0+32.0,npc_start.1));
        assert_eq!((g.actor.px(),g.actor.py()),(player_start.0-32.0,player_start.1));
        assert!(g.movements.is_empty() && g.camera_object.is_none() && !g.camera_locked);
        assert!(!g.script_lock && g.script_run.is_none());
        g.draw(&mut frame);frame.save_png(std::path::Path::new("/tmp/studio-choreography-restored.png")).unwrap();
        let before=g.actor.tile();step(&mut g,GbButton::Right,STEP*2);idle_frames(&mut g,24);
        assert_ne!(g.actor.tile(),before,"player can walk after the scene");
    }
'''

TITLE_TEST = r'''
    #[test]
    fn studio_authored_title_layout_blinks_fades_and_enters_menu() {
        let mut t=TitleScreen::new(FireRedGame::new("PalletTown").unwrap());
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        t.startup.skip_to_run();t.frame=0;t.draw(&mut fb);
        assert_eq!(fb.get_pixel(0,0),Some(Rgba::rgb(18,52,86)));
        assert_eq!(fb.get_pixel(4,4),Some(Rgba::rgb(64,96,128)));
        assert_eq!(fb.get_pixel(60,40),Some(Rgba::rgb(64,96,128)),"font background shade stays transparent");
        assert_eq!(fb.get_pixel(101,81),Some(Rgba::rgb(18,52,86)),"image palette zero stays transparent");
        assert_eq!(fb.get_pixel(116,81),Some(Rgba::rgb(0,255,0)),"selected image frame is scaled");
        for (time,want) in [(2,[1,1,1]),(3,[0,0,0]),(5,[1,1,1]),(7,[0,0,0]),(9,[0,0,1]),(11,[1,0,0])] {
            t.frame=time;t.draw(&mut fb);
            for (i,x) in [160,180,200].into_iter().enumerate() {
                assert_eq!(fb.get_pixel(x+1,81),Some(if want[i]==0{Rgba::rgb(255,0,0)}else{Rgba::rgb(18,52,86)}),"animation transparency at {time}");
                assert_eq!(fb.get_pixel(x+9,81),Some(if want[i]==0{Rgba::rgb(255,0,0)}else{Rgba::rgb(0,255,0)}),"animation mode {i} at {time}");
            }
        }
        t.frame=9;t.draw(&mut fb);fb.save_png(std::path::Path::new("/tmp/studio-ui-title-animation.png")).unwrap();
        t.frame=0;t.draw(&mut fb);
        fb.save_png(std::path::Path::new("/tmp/studio-ui-title.png")).unwrap();
        let glyph=firered_data::font::LatinFont::code(b'P').unwrap();
        let (gx,gy)=(0..16).flat_map(|y|(0..16).map(move|x|(x,y))).find(|(x,y)|firered_data::font::LatinFont::shade(glyph,*x,*y)==1).unwrap();
        assert_eq!(fb.get_pixel(76+gx as u32,120+gy as u32),Some(Rgba::rgb(255,255,255)));
        t.frame=31;t.draw(&mut fb);
        assert_eq!(fb.get_pixel(76+gx as u32,120+gy as u32),Some(Rgba::rgb(18,52,86)),"press-start layer blinks");
        t.startup.visible.cry_y=Some(8);t.draw(&mut fb);
        assert_eq!(fb.get_pixel(0,0),Some(Rgba::rgb(136,153,170)));
        assert_eq!(fb.get_pixel(116,81),Some(Rgba::rgb(127,255,127)),"image follows native fade");
        t.startup.visible.cry_y=None;
        let mut input=InputState::new();input.press(GbButton::A);t.update(&input);input.release(GbButton::A);
        assert!(t.cry.is_some());
        for _ in 0..1000 {t.update(&input);if t.menu.is_some(){break;}}
        assert!(t.menu.is_some(),"custom title preserves the native menu transition");
    }
'''

def main():
    original = studio.ROOT
    # Use the workspace filesystem instead of a potentially small /tmp tmpfs.
    with tempfile.TemporaryDirectory(prefix='.studio-runtime-', dir=original.parent.parent) as tmp:
        root = Path(tmp) / 'firered'
        root.mkdir()
        for name in ('assets', 'crates', 'tools'):
            shutil.copytree(original / name, root / name, ignore=shutil.ignore_patterns('__pycache__', 'node_modules', 'target'))
        for name in ('Cargo.toml', 'Cargo.lock'):
            shutil.copy2(original / name, root / name)
        if (original / 'third_party').exists():
            (root / 'third_party').symlink_to(original / 'third_party', target_is_directory=True)
        with patch.object(studio, 'ROOT', root):
            trainer = authoring.record_template('trainers', 'TRAINER_YOUNGSTER_BEN', 'TRAINER_STUDIO_RUNTIME_TEST')
            trainer.update(name='STUDIO', pic='TRAINER_PIC_STUDIO_RUNTIME_GUARD', party=[dict(level=5,species='STUDIO_BIRD',iv=0,moves=['TACKLE']),dict(level=7,species='RATTATA',iv=0,moves=[])])
            events = copy.deepcopy(authoring.snapshot()['events']['PalletTown'])
            events['objects'].append(dict(local_id='STUDIO_RUNTIME_NPC',graphics_id='OBJ_EVENT_GFX_STUDIO_RUNTIME_GUARD',x=9,y=9,elevation=3,movement_type='MOVEMENT_TYPE_FACE_DOWN',movement_range_x=0,movement_range_y=0,script='Studio_Runtime_Script',flag='0',trainer_type='TRAINER_TYPE_NONE',trainer_sight_or_berry_tree_id='0'))
            events.setdefault('coord_events',[]).append(dict(type='trigger',x=8,y=9,elevation=3,var='VAR_STUDIO_VISIT',var_value='0',script='Studio_Runtime_Coord'))
            events['coord_events'].append(dict(type='trigger',x=8,y=10,elevation=5,var='VAR_STUDIO_VISIT',var_value='0',script='Studio_Runtime_Coord'))
            events.setdefault('bg_events',[]).extend([
                dict(type='sign',x=8,y=12,elevation=3,script='Studio_Runtime_Sign',text=None),
                dict(type='sign',x=7,y=10,elevation=5,script='Studio_Runtime_Sign',text=None),
                dict(type='sign',x=7,y=9,elevation=3,player_facing_dir='BG_EVENT_PLAYER_FACING_WEST',script='Studio_Runtime_Sign',text=None),
                dict(type='hidden_item',x=8,y=11,elevation=3,player_facing_dir='BG_EVENT_PLAYER_FACING_SOUTH',script='0',item='ITEM_STUDIO_TONIC',flag='FLAG_STUDIO_HIDDEN_TEST',quantity=2,underfoot=True),
                dict(type='hidden_item',x=8,y=12,elevation=3,player_facing_dir='BG_EVENT_PLAYER_FACING_SOUTH',script='0',item='ITEM_STUDIO_TONIC',flag='FLAG_STUDIO_UNDERFOOT_TEST',quantity=2,underfoot=True),
            ])
            clerk=copy.deepcopy(events['objects'][-1]);clerk.update(local_id='STUDIO_SHOP_CLERK',x=10,y=9,script='Studio_Runtime_Shop');events['objects'].append(clerk)
            events.setdefault('marts',{})['Studio_Runtime_Stock']=['STUDIO_TONIC']
            healer=copy.deepcopy(events['objects'][-1]);healer.update(local_id='STUDIO_HEALER',x=11,y=9,script='Studio_Runtime_Heal');events['objects'].append(healer)
            map_info=studio.map_info('PalletTown');layout=studio.studio_layouts.effective(studio.ROOT,'PalletTown',map_info)
            width,height=layout['width'],layout['height'];fill=layout['blocks'][9*width+8]
            expanded=dict(layout,width=width+3,blocks=[cell for y in range(height) for cell in layout['blocks'][y*width:(y+1)*width]+[fill]*3])
            visitor=copy.deepcopy(healer);visitor.update(local_id='STUDIO_EXPANSION_NPC',x=width+1,y=9,script='Studio_Expansion_Script');events['objects'].append(visitor)
            events.setdefault('connections',[]).append(dict(direction='right',offset=0,map_name='Studio_Runtime_NewMap'))
            new_npc=copy.deepcopy(visitor);new_npc.update(x=3,y=3)
            quest_npc=copy.deepcopy(new_npc);quest_npc.update(local_id='STUDIO_QUEST_NPC',x=2,y=4,script='Studio_Runtime_Quest')
            new_events=dict(objects=[new_npc],warps=[],coord_events=[],bg_events=[],connections=[dict(direction='left',offset=0,map_name='PalletTown'),dict(direction='right',offset=0,map_name='Studio_Runtime_Neighbor'),dict(direction='right',offset=10,map_name='Studio_Runtime_SecondNeighbor')])
            atlas=json.loads((studio.ROOT/'assets/editor/world-maps.json').read_text())
            atlas['regions'][0]['locations'].append(dict(id='STUDIO_RUNTIME_VILLAGE',name='Studio Village',x=1,y=1,width=1,height=1,kind='city',maps=['Studio_Runtime_NewMap'],fly=dict(enabled=True,map='Studio_Runtime_NewMap',x=2,y=4,flag='FLAG_STUDIO_FLY_UNLOCK')))
            floor_bundle=dict(version=1,id='studio-runtime-floor',name='Runtime floor',palette=['#000000','#ff0000']+['#ffffff']*14,tiles=[dict(id='floor',name='Floor',pixels=[1]*64)],metatiles=[dict(id='floor',name='Floor',tiles=[dict(tile='floor')]*4+[None]*4)],prefabs=[],sprites=[])
            import johto_editor_model
            cave=johto_editor_model.new_cave_document('Studio_Runtime_Cave',12,10);cave['terrain'][0]='#'*12;cave['terrain'][2]='L'+'.'*11
            flow_npc=copy.deepcopy(new_npc);flow_npc.update(local_id='STUDIO_FLOW_NPC',x=4,y=3,script='Studio_Runtime_Flow')
            legacy_cave=johto_editor_model.default_cave_document();legacy_cave['terrain'][7]=legacy_cave['terrain'][7][:14]+','+legacy_cave['terrain'][7][15:]
            operations = [
                dict(action='create',table='scripts',id='Studio_Runtime_Jump',value=dict(gap=None,runnable=True,stmts={
                    'Studio_Runtime_Jump':[['goto_if_eq',['VAR_STUDIO_FLOW_COUNT','0','Studio_Runtime_Shared']],['goto',['Studio_Runtime_Shared']],['setvar',['VAR_STUDIO_WRONG_LOCAL','55']],['end',[]]]})),
                dict(action='create',table='scripts',id='Studio_Runtime_Shared',value=dict(gap=None,runnable=True,stmts={
                    'Studio_Runtime_Shared':[['call_if_eq',['VAR_STUDIO_FLOW_COUNT','0','Flow_Reward']],['setvar',['VAR_STUDIO_SHARED_RETURN','1']],['return',[]]],
                    'Flow_Reward':[['addvar',['VAR_STUDIO_FLOW_COUNT','1']],['return',[]]]})),
                dict(action='create',table='scripts',id='Studio_Runtime_Quest',value=dict(gap=None,runnable=True,stmts={
                    'Studio_Runtime_Quest':[['lock',[]],['goto_if_set',['FLAG_STUDIO_CHAPTER_DONE','Quest_Done']],['trainerbattle_single',['TRAINER_STUDIO_RUNTIME_TEST','Studio_Runtime_Text','Studio_Runtime_Text','Studio_Runtime_QuestReward']],['giveitem',['ITEM_STUDIO_TONIC','2']],['goto_if_eq',['VAR_RESULT','FALSE','Quest_NoRoom']],['playse',['AUDIO_RUNTIME_CHIME']],['waitse',[]],['setflag',['FLAG_STUDIO_CHAPTER_DONE']],['release',[]],['end',[]]],
                    'Quest_NoRoom':[['release',[]],['end',[]]],
                    'Quest_Done':[['msgbox',['Studio_Runtime_Text']],['release',[]],['end',[]]]})),
                dict(action='create',table='scripts',id='Studio_Runtime_QuestReward',value=dict(gap=None,runnable=True,stmts={
                    'Studio_Runtime_QuestReward':[['giveitem',['ITEM_STUDIO_TONIC','2']],['goto_if_eq',['VAR_RESULT','FALSE','Quest_NoRoom']],['playse',['AUDIO_RUNTIME_CHIME']],['waitse',[]],['setflag',['FLAG_STUDIO_CHAPTER_DONE']],['release',[]],['end',[]]],
                    'Quest_NoRoom':[['release',[]],['end',[]]]})),
                dict(action='create',table='scripts',id='Studio_Runtime_Flow',value=dict(gap=None,runnable=True,stmts={
                    'Studio_Runtime_Flow':[['goto_if_set',['FLAG_STUDIO_FLOW_DONE','Flow_Done']],['call',['Studio_Runtime_Shared']],['setvar',['VAR_STUDIO_FLOW_RETURNED','7']],['setflag',['FLAG_STUDIO_FLOW_DONE']],['end',[]]],
                    'Flow_Reward':[['setvar',['VAR_STUDIO_WRONG_LOCAL','99']],['return',[]]],
                    'Flow_Done':[['setvar',['VAR_STUDIO_FLOW_REVISIT','1']],['end',[]]]})),
                dict(action='put',table='maps',id='Johto_Azalea_SlowpokeWell_B1F',value=dict(width=20,height=18,source_document=legacy_cave)),
                dict(action='create',table='maps',id='Studio_Runtime_Cave',value=dict(template_map='MtMoon_1F',width=12,height=10,fill=12289,source_document=cave)),
                dict(action='put',table='events',id='Studio_Runtime_Cave',value=dict(objects=[new_npc,flow_npc],warps=[],coord_events=[],bg_events=[],connections=[])),
                dict(action='put',table='map_settings',id='Studio_Runtime_NewMap',value=dict(music='AUDIO_RUNTIME_THEME',map_type='MAP_TYPE_UNDERGROUND',battle_scene='MAP_BATTLE_SCENE_GYM',allow_running=False,allow_cycling=True,weather='WEATHER_RAIN',battle_weather='field')),
                dict(action='put',table='map_settings',id='Studio_Runtime_Neighbor',value=dict(music='AUDIO_RUNTIME_THEME')),
                dict(action='put',table='map_settings',id='Johto_NewBarkTown',value=dict(music='MUS_PALLET',weather='WEATHER_SNOW')),
                dict(action='put',table='map_settings',id='Johto_Azalea_SlowpokeWell_B1F',value=dict(music='MUS_NONE')),
                dict(action='create',table='audio',id='AUDIO_RUNTIME_THEME',value=dict(name='Runtime theme',kind='bgm',rate=8000,channels=2,samples=[10000,-10000]*80+[4000,-4000]*160+[20000,-20000]*80,loop_start=80,loop_end=240,volume=90)),
                dict(action='create',table='audio',id='AUDIO_RUNTIME_CHIME',value=dict(name='Runtime chime',kind='sfx',rate=32000,samples=[-10000,0,10000]*64)),
                dict(action='put',table='world_maps',id='atlas',value=atlas),
                dict(action='create',table='maps',id='Studio_Runtime_SecondNeighbor',value=dict(template_map='PalletTown',width=8,height=4,fill=fill)),
                dict(action='put',table='events',id='Studio_Runtime_SecondNeighbor',value=dict(objects=[],warps=[],coord_events=[],bg_events=[],connections=[dict(direction='left',offset=-10,map_name='Studio_Runtime_NewMap')])),
                dict(action='create',table='maps',id='Studio_Runtime_Neighbor',value=dict(template_map='PalletTown',width=8,height=8,fill=fill)),
                dict(action='put',table='events',id='Studio_Runtime_Neighbor',value=dict(objects=[quest_npc],warps=[],coord_events=[],bg_events=[],connections=[dict(direction='left',offset=0,map_name='Studio_Runtime_NewMap')])),
                dict(action='put',table='events',id='Studio_Runtime_NewMap',value=new_events),
                dict(action='create',table='maps',id='Studio_Runtime_NewMap',value=dict(template_map='PalletTown',width=8,height=16,fill=fill,blocks=[0x33ff]+[fill]*127,custom_tilesets=[dict(asset='studio-runtime-floor')])),
                dict(action='create',table='assets',id=floor_bundle['id'],value=floor_bundle),
                dict(action='put',table='maps',id='PalletTown',value=expanded),
                dict(action='create',table='scripts',id='Studio_Expansion_Script',value=dict(gap=None,runnable=True,stmts={'Studio_Expansion_Script':[['playbgm',['AUDIO_RUNTIME_THEME','0']],['playse',['AUDIO_RUNTIME_CHIME']],['waitse',[]],['setflag',['FLAG_STUDIO_EXPANSION']],['end',[]]]})),
                dict(action='put',table='starts',id='firered',value=dict(enabled=True,map='PalletTown',x=8,y=9,facing='left',heal_location='STUDIO_CAMP',money=12345,party=[dict(species='STUDIO_BIRD',level=5,moves=None,held_item='STUDIO_TONIC')],bag=[dict(item='STUDIO_TONIC',quantity=3)])),
                dict(action='put',table='starts',id='johto',value=dict(enabled=True,map='Johto_CherrygroveCity',x=34,y=9,facing='up',heal_location=None)),
                dict(action='create',table='heal_locations',id='STUDIO_CAMP',value=dict(map='PalletTown',x=8,y=9,center='PalletTown',respawn=[11,10],healer='STUDIO_HEALER',recovery_script='Studio_Runtime_Recovery')),
                dict(action='create',table='heal_locations',id='STUDIO_OTHER_CAMP',value=dict(map='PalletTown',x=8,y=9,center='PalletTown',respawn=[12,10],healer='STUDIO_HEALER',recovery_script='')),
                dict(action='create',table='states',id='VAR_STUDIO_VISIT',value=dict(kind='variable',label='访问阶段',description='踩格触发后改变，保存后保持')),
                dict(action='create',table='states',id='FLAG_STUDIO_VISITED',value=dict(kind='flag',label='已访问',description='用于检查自定义剧情开关持久化')),
                dict(action='create',table='texts',id='Studio_Runtime_Text',value='STUDIO authored greeting!$'),
                dict(action='create',table='trainers',id='TRAINER_STUDIO_RUNTIME_TEST',value=trainer),
                dict(action='create',table='scripts',id='Studio_Runtime_Script',value=dict(gap=None,runnable=True,stmts={'Studio_Runtime_Script':[['lock',[]],['msgbox',['Studio_Runtime_Text']],['trainerbattle_single',['TRAINER_STUDIO_RUNTIME_TEST','Studio_Runtime_Text','Studio_Runtime_Text']],['release',[]],['end',[]]]})),
                dict(action='put',table='events',id='PalletTown',value=events),
                dict(action='create',table='assets',id='studio-runtime-guard',value=dict(version=1,id='studio-runtime-guard',name='Runtime guard',palette=['#000000','#ff0000','#00ff00']+['#ffffff']*13,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='guard',name='Guard',width=16,height=32,fps=6,frames=[[1]*512 for _ in range(9)],npc_graphics='OBJ_EVENT_GFX_STUDIO_RUNTIME_GUARD')])),
            ]
            for label,stmts in [
                ('Studio_Runtime_OtherCamp',[['setrespawn',['HEAL_LOCATION_STUDIO_OTHER_CAMP']],['end',[]]]),
                ('Studio_Runtime_Heal',[['lock',[]],['special',['HealPlayerParty']],['setrespawn',['HEAL_LOCATION_STUDIO_CAMP']],['release',[]],['end',[]]]),
                ('Studio_Runtime_Recovery',[['setflag',['FLAG_STUDIO_RECOVERED']],['releaseall',[]],['end',[]]]),
                ('Studio_Runtime_Shop',[['lock',[]],['pokemart',['Studio_Runtime_Stock']],['setflag',['FLAG_STUDIO_SHOP_CLOSED']],['release',[]],['end',[]]]),
                ('Studio_Runtime_Coord',[['setvar',['VAR_STUDIO_VISIT','1']],['setflag',['FLAG_STUDIO_VISITED']],['end',[]]]),
                ('Studio_Runtime_Sign',[['msgbox',['Studio_Runtime_Text']],['end',[]]]),
            ]:
                operations.append(dict(action='create',table='scripts',id=label,value=dict(gap=None,runnable=True,stmts={label:stmts})))
            for kind,target,w,h,frames in [('battle_front','PIDGEY',64,64,1),('battle_back','PIDGEY',64,64,1),('species_icon','PIDGEY',32,32,2),('item_icon','POTION',24,24,1),('trainer_pic','TRAINER_PIC_STUDIO_RUNTIME_GUARD',64,64,1)]:
                next(op for op in operations if op['table']=='assets' and op['id']=='studio-runtime-guard')['value']['sprites'].append(dict(id=kind,name=kind,width=w,height=h,frames=[[i+1]*(w*h) for i in range(frames)],fps=6,resource=dict(kind=kind,target=target)))
            species=authoring.record_template('pokemon','PIDGEY','STUDIO_BIRD')
            species['cry_source']='AUDIO_RUNTIME_BIRD'
            operations.append(dict(action='create',table='audio',id='AUDIO_RUNTIME_BIRD',value=dict(name='Runtime cry',kind='cry',rate=22050,samples=[-32768,0,32767])))
            species['species']['base_hp']=80;species['dex']['desc']='An authored bird.'
            species['species']['abilities']=['STUDIO_EMBER_HEART','NONE']
            operations.append(dict(action='create',table='abilities',id='STUDIO_FOCUS',value=dict(name='FOCUS',description='Attack up and speed builds.',rules=[dict(kind='entry_stat',stat='attack',stages=2,hp_at_most=100),dict(kind='turn_end_stat',stat='speed',stages=1,hp_at_most=50),dict(kind='turn_end_stat',stat='defense',stages=-1,hp_at_most=100)])))
            for id,weather,turns in [('STUDIO_RAIN_CALL','rain',3),('STUDIO_HAIL_CALL','hail',0)]:
                operations.append(dict(action='create',table='abilities',id=id,value=dict(name='WEATHER CALL',description='Changes weather on entry.',rules=[dict(kind='entry_weather',weather=weather,turns=turns)])))
            operations.append(dict(action='create',table='abilities',id='STUDIO_RENEWAL',value=dict(name='RENEWAL',description='Restores HP on entry and turn end.',rules=[dict(kind='entry_heal',hp_at_most=50,percent=25),dict(kind='turn_end_heal',hp_at_most=100,percent=10)])))
            operations.append(dict(action='create',table='abilities',id='STUDIO_MIRROR_WARD',value=dict(name='MIRROR WARD',description='Halves calculated damage.',rules=[dict(kind='damage_taken',move_type=None,category='any',hp_at_most=100,percent=50)])))
            operations.append(dict(action='create',table='abilities',id='STUDIO_EMBER_HEART',value=dict(name='EMBER HEART',description='Boosts FIRE below half HP.',rules=[dict(kind='damage_dealt',move_type='TYPE_FIRE',category='special',hp_at_most=50,percent=200)])))
            species['learnset']=[[1,'STUDIO_FLAME'],[5,'GUST']];species['machines']=[58]
            species['evolutions'].append(dict(kind='EVO_ITEM',param='ITEM_STUDIO_CATALYST',to='PIDGEOTTO'))
            operations.append(dict(action='create',table='pokemon',id='STUDIO_BIRD',value=species))
            habitat_bird=authoring.record_template('pokemon','PIDGEY','STUDIO_HABITAT_BIRD');habitat_bird.update(habitat=3,display_name='MARSHLING')
            moved_native=authoring.record_template('pokemon','PIDGEY','PIDGEY');moved_native['habitat']=8
            habitat_operations=[dict(action='create',table='pokemon',id='STUDIO_HABITAT_BIRD',value=habitat_bird),dict(action='put',table='pokemon',id='PIDGEY',value=moved_native)]
            move=authoring.record_template('moves','EMBER','STUDIO_FLAME');move.update(power=65,secondary_effect_chance=30)
            operations.append(dict(action='create',table='moves',id='STUDIO_FLAME',value=move))
            particle_bundle=dict(version=1,id='runtime-particle',name='Runtime particle',palette=['#000000','#ff0000','#00ff00']+['#ffffff']*13,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='spark',name='Spark',width=8,height=8,frames=[[0]+[1]*63,[0]+[2]*63])])
            custom_particle=authoring.record_template('moves','EMBER','STUDIO_PIXEL_PARTICLE')
            custom_particle['animation_steps']=[dict(kind='custom_particle',asset='runtime-particle',sprite='spark',side='target',x=5,y=-3,duration=24,frame_ticks=4)]
            operations.extend([dict(action='create',table='moves',id=custom_particle['name'],value=custom_particle),dict(action='create',table='assets',id=particle_bundle['id'],value=particle_bundle)])
            self_particle=authoring.record_template('moves','SWORDS_DANCE','STUDIO_PIXEL_BOOST')
            self_particle['animation_steps']=copy.deepcopy(custom_particle['animation_steps'])
            status_particle=authoring.record_template('moves','THUNDER_WAVE','STUDIO_PIXEL_STATUS')
            status_particle['animation_steps']=copy.deepcopy(custom_particle['animation_steps'])
            drop_particle=authoring.record_template('moves','SAND_ATTACK','STUDIO_PIXEL_DROP')
            drop_particle['animation_steps']=copy.deepcopy(custom_particle['animation_steps'])
            field_particles=[]
            for source,name in [('REFLECT','STUDIO_PIXEL_SCREEN'),('RAIN_DANCE','STUDIO_PIXEL_WEATHER'),('PROTECT','STUDIO_SHIELD'),('ENDURE','STUDIO_ENDURE'),('TRANSFORM','STUDIO_PIXEL_TRANSFORM')]:
                field_particle=authoring.record_template('moves',source,name)
                field_particle['animation_steps']=copy.deepcopy(custom_particle['animation_steps'])
                field_particles.append(field_particle)
            palette_move=authoring.record_template('moves','EMBER','STUDIO_PALETTE_STEP')
            palette_move['animation_steps']=[dict(kind='palette',scope='target',color='#ff0000',start=0,end=16,delay=0),dict(kind='delay',frames=24)]
            field_particles.append(palette_move)
            background_move=authoring.record_template('moves','EMBER','STUDIO_BACKGROUND_SEQUENCE')
            background_move['animation_steps']=[dict(kind='background',id=3,fade=True),dict(kind='delay',frames=20),dict(kind='particle',preset='hit',side='target'),dict(kind='wait')]
            operations.append(dict(action='create',table='moves',id=background_move['name'],value=background_move))
            for preset in ('hit','ember','sparkle'):
                sequence=authoring.record_template('moves','EMBER','STUDIO_SEQUENCE_'+preset.upper())
                sequence['animation_steps']=[dict(kind='particle',preset=preset,side='attacker'),dict(kind='delay',frames=12),dict(kind='wait'),dict(kind='particle',preset=preset,side='target')]
                operations.append(dict(action='create',table='moves',id=sequence['name'],value=sequence))
            hit_fruit=authoring.record_template('items','POTION','STUDIO_HIT_FRUIT');hit_fruit['studio_effect']=dict(kind='none');hit_fruit['studio_held']=[dict(kind='after_hit_heal',hp_at_most=100,percent=20)];hit_fruit['studio_held_consume']=True
            operations.append(dict(action='create',table='items',id='STUDIO_HIT_FRUIT',value=hit_fruit))
            fruit=authoring.record_template('items','POTION','STUDIO_FRUIT');fruit['studio_effect']=dict(kind='none');fruit['studio_held']=[dict(kind='turn_end_heal',hp_at_most=50,percent=20)];fruit['studio_held_consume']=True
            operations.append(dict(action='create',table='items',id='STUDIO_FRUIT',value=fruit))
            for id,rules in [('STUDIO_CHARM',[dict(kind='damage_dealt',move_type='TYPE_FIRE',category='special',hp_at_most=50,percent=200),dict(kind='turn_end_heal',hp_at_most=100,percent=10)]),('STUDIO_GUARD',[dict(kind='damage_taken',move_type=None,category='any',hp_at_most=100,percent=50)])]:
                held=authoring.record_template('items','POTION',id);held['display']=id.replace('_',' ');held['studio_effect']=dict(kind='none');held['studio_held']=rules
                operations.append(dict(action='create',table='items',id=id,value=held))
            item=authoring.record_template('items','POTION','STUDIO_TONIC');item['price']=137;item['studio_effect']=dict(kind='heal',amount=37,full=False,cure_all=True)
            operations.append(dict(action='create',table='items',id='STUDIO_TONIC',value=item))
            for id,rule in [('STUDIO_REVIVE',dict(kind='revive',full=False)),('STUDIO_CURE',dict(kind='cure',status='POISON')),('STUDIO_ETHER',dict(kind='pp',amount=7,full=False,all=False)),('STUDIO_VITAMIN',dict(kind='vitamin',stat=1)),('STUDIO_PP_UP',dict(kind='pp_up',max=False)),('STUDIO_X_ATTACK',dict(kind='x_stat',stat='attack'))]:
                extra=authoring.record_template('items','POTION',id);extra['studio_effect']=rule
                operations.append(dict(action='create',table='items',id=id,value=extra))
            for source,id in [('MASTER_BALL','STUDIO_BALL'),('NET_BALL','STUDIO_NET'),('NEST_BALL','STUDIO_NEST'),('TIMER_BALL','STUDIO_TIMER'),('REPEAT_BALL','STUDIO_REPEAT')]:
                ball=authoring.record_template('items',source,id)
                if id=='STUDIO_BALL':ball['studio_effect']['art_source']='GREAT_BALL'
                if id=='STUDIO_NET':ball['studio_effect'].update(base=12,bonus=45)
                operations.append(dict(action='create',table='items',id=id,value=ball))
            for id,rule in [('STUDIO_BOOK',dict(kind='teach',move_name='STUDIO_FLAME',all_species=False,species=['STUDIO_BIRD'],consume=True)),('STUDIO_MANUAL',dict(kind='teach',move_name='STUDIO_FLAME',all_species=False,species=['STUDIO_BIRD'],consume=False)),('STUDIO_CATALYST',dict(kind='evolution',force=True,consume=True))]:
                item=authoring.record_template('items','POTION',id);item['studio_effect']=rule
                operations.append(dict(action='create',table='items',id=id,value=item))
            for id,rule in [('STUDIO_REPEL',dict(kind='repel',steps=137,consume=True)),('STUDIO_REPEL_DEVICE',dict(kind='repel',steps=137,consume=False)),('STUDIO_ESCAPE',dict(kind='escape',all_maps=False,maps=['MtMoon_1F'],consume=True)),('STUDIO_CANDY',dict(kind='level_up',consume=True))]:
                item=authoring.record_template('items','POTION',id);item['studio_effect']=rule
                operations.append(dict(action='create',table='items',id=id,value=item))
            for prefix,kind in [('FLAG','flag'),('VAR','variable')]:
                old=prefix+'_STUDIO_MIGRATION_OLD';new=prefix+'_STUDIO_MIGRATION_NEW'
                operations.extend([dict(action='create',table='states',id=old,value=dict(kind=kind,label='Migration test',description='')),dict(action='rename',table='states',id=old,new_id=new)])
            operations.append(dict(action='create',table='movements',id='Studio_Runtime_Movement',value=['walk_right','delay_8','face_left','step_end']))
            next(op for op in operations if op['table']=='scripts' and op['id']=='Studio_Runtime_Script')['value']['stmts']['Studio_Runtime_Script'][1:1]=[['applymovement',['VAR_LAST_TALKED','Studio_Runtime_Movement']],['waitmovement',['0']]]
            operations.extend([dict(action='rename',table='texts',id='Studio_Runtime_Text',new_id='Studio_Runtime_Renamed_Text'),dict(action='rename',table='scripts',id='Studio_Runtime_Script',new_id='Studio_Runtime_Renamed_Script')])
            operations.extend([dict(action='create',table='movements',id='Studio_Runtime_Player_Move',value=['walk_left','step_end']),dict(action='create',table='movements',id='Studio_Runtime_Camera_Move',value=['walk_up','delay_32','step_end'])])
            tracks=[dict(target='VAR_LAST_TALKED',movement='Studio_Runtime_Movement'),dict(target='LOCALID_PLAYER',movement='Studio_Runtime_Player_Move'),dict(target='LOCALID_CAMERA',movement='Studio_Runtime_Camera_Move')]
            compiler="const fs=require('node:fs');import('data:text/javascript;base64,'+fs.readFileSync(process.argv[1]).toString('base64')).then(m=>process.stdout.write(JSON.stringify(m.choreographySequence(JSON.parse(process.argv[2])))));"
            steps=json.loads(subprocess.run(['node','-e',compiler,str(root/'crates/firered-web/web/studio/script-flow.js'),json.dumps([dict(tracks=tracks,sound='SE_SELECT',waitSound=True,delay=12),dict(tracks=tracks)])],capture_output=True,text=True,check=True).stdout)
            steps += [['setflag',['FLAG_STUDIO_CHOREOGRAPHY_DONE']],['end',[]]]
            operations.append(dict(action='create',table='scripts',id='Studio_Runtime_Choreography',value=dict(gap=None,runnable=True,stmts={'Studio_Runtime_Choreography':steps})))
            import studio_party_menu
            party_style=studio_party_menu.default(root);party_style['enabled']=True;party_style['colors']['#ACEEFF']='#E8C890';party_style['layouts']['single'][0].update(x=16,y=40)
            party_style['layouts']['double'][0]['x']=16;party_style['layouts']['double'][1]['x']=16
            operations.append(dict(action='put',table='ui_scenes',id='party_menu',value=party_style))
            import studio_battle_actions
            action_style=studio_battle_actions.default();action_style['enabled']=True;action_style['action_origin']=dict(x=112,y=104)
            action_style['labels']['fight']='ATTACK';action_style['colors']['#FFFFFF']='#EFE8D0'
            operations.append(dict(action='put',table='ui_scenes',id='battle_actions',value=action_style))
            import studio_shop
            shop_style=studio_shop.default();shop_style['enabled']=True;shop_style['rows']=dict(normal=4,tm=3)
            shop_style['shop_positions'].update(money=dict(x=12,y=12),list=dict(x=96,y=16),tm_list=dict(x=96,y=16),confirm=dict(x=168,y=64),quantity=dict(x=136,y=64))
            shop_style['colors']['panel']='#EFE8D0'
            operations.append(dict(action='put',table='ui_scenes',id='shop',value=shop_style))
            import studio_pc
            pc_style=studio_pc.default(root);pc_style.update(enabled=True,scroll_background=False,box_grid=dict(x=88,y=32,dx=22,dy=22),portrait=dict(x=12,y=20))
            pc_style['colors']['#9CCE63']='#123456'
            operations.append(dict(action='put',table='ui_scenes',id='pc_storage',value=pc_style))
            import studio_summary
            summary_style=studio_summary.default(root);summary_style['enabled']=True;summary_style['portrait']=dict(x=12,y=20);summary_style['page_titles']['info']='MON INFO';summary_style['colors']['#FFFFFF']='#123456'
            operations.append(dict(action='put',table='ui_scenes',id='summary',value=summary_style))
            import studio_bag_menu
            bag_style=studio_bag_menu.default();bag_style.update(enabled=True,rows=3);bag_style['colors']['panel']='#183040';bag_style['actions']['USE']='APPLY'
            operations.append(dict(action='put',table='ui_scenes',id='bag_menu',value=bag_style))
            import studio_start_menu
            menu=studio_start_menu.default();menu.update(enabled=True,x=10,y=8,rows=3);menu['colors']['background']='#183040'
            items={e['action']:e for e in menu['entries']};items['bag']['label']='PACK';items['pokedex']['visible']=True
            menu['entries']=[items[k] for k in ['bag','player','party','save','options','exit','pokedex']]
            operations.append(dict(action='put',table='ui_scenes',id='start_menu',value=menu))
            import studio_ui
            scene=studio_ui.default();scene['enabled']=True;scene['background']='#123456';scene['layers'].insert(0,dict(kind='rect',x=4,y=4,width=232,height=60,color='#406080'))
            logo=dict(id='logo',name='Title logo',width=16,height=16,fps=6,frames=[[1]*256,[0 if i%16<8 else 2 for i in range(256)]])
            next(op for op in operations if op['table']=='assets' and op['id']=='studio-runtime-guard')['value']['sprites'].append(logo)
            scene['layers'].append(dict(kind='image',x=100,y=80,asset='studio-runtime-guard',sprite='logo',frame=1,scale=2))
            for x,mode in [(160,'loop'),(180,'once'),(200,'ping_pong')]:scene['layers'].append(dict(kind='image',x=x,y=80,asset='studio-runtime-guard',sprite='logo',frame=1,scale=1,animation=dict(frames=[0,1,0],ticks=2,delay=3,mode=mode)))
            operations.append(dict(action='put',table='ui_scenes',id='title',value=scene))
            frame=dict(id='dialog-frame',name='Dialogue frame',width=24,height=24,fps=6,frames=[[0 if i==0 else 2 for i in range(576)]])
            next(op for op in operations if op['table']=='assets' and op['id']=='studio-runtime-guard')['value']['sprites'].append(frame)
            style=studio_ui.window_default();style.update(enabled=True,y=8,frame=dict(asset='studio-runtime-guard',sprite='dialog-frame',frame=0));style['palette'][1]='#203040';style['palette'][2]='#FFEEAA';style['palette'][3]='#101820';style['palette'][4]='#FF8080'
            operations.append(dict(action='put',table='ui_scenes',id='dialogue',value=style))
            sign=studio_ui.window_default(True);sign['enabled']=True;sign['palette'][15]='#CC8844'
            operations.append(dict(action='put',table='ui_scenes',id='signpost',value=sign))
            import studio_hud
            hud=studio_hud.default(root);hud['enabled']=True
            for id,x,y in [('single_player',100,65),('single_opponent',20,10),('double_player_left',110,56),('double_opponent_left',20,0),('double_player_right',130,84),('double_opponent_right',0,30),('safari',100,56)]:hud['positions'][id]=dict(x=x,y=y)
            hud['colors'].update({'#FFFFDE':'#183040','#414141':'#F8D878','#526A62':'#A05030','#73FFAC':'#80DDFF','#5AD583':'#3CAACC','#C563C5':'#CC66EE'})
            operations.append(dict(action='put',table='ui_scenes',id='battle_hud',value=hud))
            import studio_packages
            package=studio_packages.export(operations,authoring.read()['revision'],'Runtime chapter')
            imported=studio_packages.preview(json.loads(json.dumps(package)))
            assert imported['ok'] and imported['operations']==operations
            authoring.save({'operations':imported['operations']}, imported['revision'])
            aquatic=dict(rate=0,mons=[],water=dict(rate=100,mons=[dict(species='MAGIKARP',min_level=7,max_level=7)]*5),rock_smash=dict(rate=100,mons=[dict(species='GEODUDE',min_level=8,max_level=8)]*5),fishing=dict(rate=0,mons=[dict(species='MAGIKARP',min_level=level,max_level=level) for level in [9,9,10,10,10,11,11,11,11,11]]))
            authoring.save(dict(operations=[dict(action='create',table='maps',id='Studio_Encounter_Kinds',value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001)),dict(action='create',table='encounters',id='Studio_Encounter_Kinds',value=aquatic)]),authoring.read()['revision'])
            escape_operations=[dict(action='create',table='maps',id=name,value=dict(template_map=template,width=8,height=8,fill=0x3001)) for name,template in [('Studio_Escape_Cave','MtMoon_1F'),('Studio_Escape_Disabled','MtMoon_1F'),('Studio_Escape_Exit','PalletTown')]]
            escape_operations.extend(dict(action='put',table='map_settings',id=name,value=dict(allow_escaping=enabled,escape_target=dict(map='Studio_Escape_Exit',x=3,y=3))) for name,enabled in [('Studio_Escape_Cave',True),('Studio_Escape_Disabled',False)])
            authoring.save(dict(operations=escape_operations),authoring.read()['revision'])
            flash_operations=[dict(action='create',table='maps',id=name,value=dict(template_map=template,width=8,height=8,fill=0x3001)) for name,template in [('Studio_Flash_Cave','MtMoon_1F'),('Studio_Flash_Template','RockTunnel_1F'),('Studio_Flash_Bright','RockTunnel_1F')]]
            flash_operations.extend(dict(action='put',table='map_settings',id=name,value=dict(requires_flash=value)) for name,value in [('Studio_Flash_Cave',True),('Studio_Flash_Template',None),('Studio_Flash_Bright',False),('RockTunnel_1F',False)])
            authoring.save(dict(operations=flash_operations),authoring.read()['revision'])
            authoring.save(dict(operations=habitat_operations),authoring.read()['revision'])
            # The main package already contains the supported 100 operations.
            authoring.save(dict(operations=[dict(action='create',table='moves',id=value['name'],value=value) for value in (self_particle,status_particle,drop_particle,*field_particles)]),authoring.read()['revision'])
            # Separate transaction exercises saved-map rename, not just in-memory projection.
            old='Johto_Studio_Rename_Old';peer='Johto_Studio_Rename_Peer';new='Johto_Studio_Rename_Final'
            migration=[]
            for name,target,direction in [(old,peer,'left'),(peer,old,'right')]:
                migration.append(dict(action='create',table='maps',id=name,value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001)))
                migration.append(dict(action='put',table='events',id=name,value=dict(objects=[],warps=[dict(x=1,y=1,elevation=0,dest_map_name=target,dest_warp_id=0)],coord_events=[],bg_events=[],connections=[dict(direction=direction,offset=0,map_name=target)])))
            migration.append(dict(action='create',table='scripts',id='Studio_MapRename_Warp',value=dict(runnable=True,gap=None,stmts={'Studio_MapRename_Warp':[['warp',[old,'3','3']],['end',[]]]})))
            migration.append(dict(action='create',table='heal_locations',id='STUDIO_RENAMED_CAMP',value=dict(map=old,x=4,y=4,center=old,respawn=[4,4],healer=None,recovery_script='')))
            authoring.save(dict(operations=migration),authoring.read()['revision'])
            authoring.save(dict(operations=[dict(action='rename',table='maps',id=old,new_id='Johto_Studio_Rename_Middle'),dict(action='rename',table='maps',id='Johto_Studio_Rename_Middle',new_id=new)]),authoring.read()['revision'])
            old='Johto_Studio_Delete_Old';safe='Johto_Studio_Delete_Safe'
            authoring.save(dict(operations=[dict(action='create',table='maps',id=old,value=dict(template_map='PalletTown',width=30,height=20,fill=0x3001)),dict(action='create',table='maps',id=safe,value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001))]),authoring.read()['revision'])
            authoring.save(dict(operations=[dict(action='rename',table='maps',id=old,new_id='Johto_Studio_Delete_Middle'),dict(action='delete',table='maps',id='Johto_Studio_Delete_Middle',fallback=dict(map=safe,x=3,y=4))]),authoring.read()['revision'])


            old='STUDIO_RUNTIME_RENAME_OLD';new='STUDIO_RUNTIME_RENAME_NEW'
            mon=authoring.record_template('pokemon','PIDGEY',old)
            art=dict(version=1,id='runtime-renamed-species',name='Renamed species',palette=['#000000','#00ff00']+['#ffffff']*14,sprites=[dict(id='front',name='Front',width=64,height=64,frames=[[1]*4096],resource=dict(kind='battle_front',target=old))])
            gift='Studio_Runtime_RenamedGift'
            authoring.save(dict(operations=[dict(action='create',table='pokemon',id=old,value=mon),dict(action='create',table='assets',id=art['id'],value=art),dict(action='create',table='scripts',id=gift,value=dict(runnable=True,gap=None,stmts={gift:[['givemon',['SPECIES_'+old,'5','ITEM_NONE']],['end',[]]]}))]),authoring.read()['revision'])
            authoring.save(dict(operations=[dict(action='rename',table='pokemon',id=old,new_id=new)]),authoring.read()['revision'])


            old='STUDIO_RUNTIME_MOVE_OLD';new='STUDIO_RUNTIME_MOVE_NEW'
            move=authoring.record_template('moves','EMBER',old)
            script='Studio_Runtime_RenamedMove'
            authoring.save(dict(operations=[dict(action='create',table='moves',id=old,value=move),dict(action='create',table='scripts',id=script,value=dict(runnable=True,gap=None,stmts={script:[['setmonmove',['0','1','MOVE_'+old]],['end',[]]]}))]),authoring.read()['revision'])
            authoring.save(dict(operations=[dict(action='rename',table='moves',id=old,new_id=new)]),authoring.read()['revision'])

            old='STUDIO_RUNTIME_ITEM_OLD';new='STUDIO_RUNTIME_ITEM_NEW'
            item=authoring.record_template('items','POTION',old);script='Studio_Runtime_RenamedItem'
            authoring.save(dict(operations=[dict(action='create',table='items',id=old,value=item),dict(action='create',table='scripts',id=script,value=dict(runnable=True,gap=None,stmts={script:[['additem',['ITEM_'+old,'2']],['end',[]]]}))]),authoring.read()['revision'])
            authoring.save(dict(operations=[dict(action='rename',table='items',id=old,new_id=new)]),authoring.read()['revision'])

            deleted='STUDIO_RUNTIME_DELETED_ITEM';later='STUDIO_RUNTIME_AFTER_DELETE'
            authoring.save(dict(operations=[dict(action='create',table='items',id=n,value=authoring.record_template('items','POTION',n)) for n in (deleted,later)]),authoring.read()['revision'])
            authoring.save(dict(operations=[dict(action='delete',table='items',id=deleted,save_policy=dict(save_policy='discard',capture_ball='GREAT_BALL'))]),authoring.read()['revision'])

            deleted='STUDIO_RUNTIME_DELETED_MOVE';later='STUDIO_RUNTIME_AFTER_MOVE_DELETE'
            authoring.save(dict(operations=[dict(action='create',table='moves',id=n,value=authoring.record_template('moves','EMBER',n)) for n in (deleted,later)]),authoring.read()['revision'])
            authoring.save(dict(operations=[dict(action='delete',table='moves',id=deleted,save_policy='forget')]),authoring.read()['revision'])

            old='STUDIO_RUNTIME_SPECIES_BEFORE_DELETE';deleted='STUDIO_RUNTIME_DELETED_SPECIES';later='STUDIO_RUNTIME_AFTER_SPECIES_DELETE'
            mon=authoring.record_template('pokemon','PIDGEY',old);mon['growth_rate']='GROWTH_FAST'
            authoring.save(dict(operations=[dict(action='create',table='pokemon',id=old,value=mon),dict(action='rename',table='pokemon',id=old,new_id=deleted),dict(action='create',table='pokemon',id=later,value=authoring.record_template('pokemon','PIDGEY',later))]),authoring.read()['revision'])
            authoring.save(dict(operations=[dict(action='delete',table='pokemon',id=deleted,save_policy=dict(replacement='BULBASAUR'))]),authoring.read()['revision'])

            old='TRAINER_STUDIO_LEGACY_COACH';new='TRAINER_STUDIO_FINAL_COACH'
            trainer=authoring.record_template('trainers','TRAINER_YOUNGSTER_BEN',old)
            coach_script=dict(gap=None,runnable=True,stmts={'Studio_Runtime_Coach':[['trainerbattle_single',[old,'Studio_CoachGreeting','Studio_CoachGreeting']],['end',[]]]})
            authoring.save(dict(operations=[dict(action='create',table='trainers',id=old,value=trainer),dict(action='create',table='texts',id='Studio_CoachGreeting',value='A new challenge!$'),dict(action='create',table='scripts',id='Studio_Runtime_Coach',value=coach_script)]),authoring.read()['revision'])
            authoring.save(dict(operations=[dict(action='rename',table='trainers',id=old,new_id=new)]),authoring.read()['revision'])

            old='STUDIO_LEGACY_CLIMATE';middle='STUDIO_MIDDLE_CLIMATE';new='STUDIO_FINAL_CLIMATE'
            mon=authoring.record_template('pokemon','PIDGEY','STUDIO_CLIMATE_BIRD');mon['species']['abilities']=[old,old]
            ability=dict(name='CLIMATE POWER',description='Rain powers damage.',rules=[dict(kind='damage_dealt',weather='rain',move_type=None,category='any',hp_at_most=100,percent=200)])
            authoring.save(dict(operations=[dict(action='create',table='abilities',id=old,value=ability),dict(action='create',table='pokemon',id='STUDIO_CLIMATE_BIRD',value=mon)]),authoring.read()['revision'])
            authoring.save(dict(operations=[dict(action='rename',table='abilities',id=old,new_id=middle),dict(action='rename',table='abilities',id=middle,new_id=new)]),authoring.read()['revision'])

            old='STUDIO_RETIRED_AURA';middle='STUDIO_RETIRED_AURA_MIDDLE'
            mon=authoring.record_template('pokemon','PIDGEY','STUDIO_RETIRED_AURA_BIRD');mon['species']['abilities']=[old,old]
            authoring.save(dict(operations=[dict(action='create',table='abilities',id=old,value=ability),dict(action='create',table='pokemon',id='STUDIO_RETIRED_AURA_BIRD',value=mon),dict(action='rename',table='abilities',id=old,new_id=middle),dict(action='delete',table='abilities',id=middle,replacement='BLAZE')]),authoring.read()['revision'])

        source = root / 'crates/firered-app/src/game.rs'
        raw = source.read_text()
        marker = 'mod tests {\n    use super::*;'
        assert raw.count(marker) == 1
        source.write_text(raw.replace(marker, marker + '\n' + GAME_TEST))
        summary_source=root/'crates/firered-app/src/summary.rs'
        raw=summary_source.read_text()
        test=r'''
    #[test]
    fn studio_authored_summary_background_portrait_and_titles() {
        let style=crate::studio_ui::summary().expect("enabled summary");
        assert_eq!(style.page_titles["info"],"MON INFO");
        let mut fb=render(Page::Info);
        put_ui(&mut fb,0,0,[255,255,255]);assert_eq!(&fb.data[..3],&[0x12,0x34,0x56]);
        fb.clear(Rgba::BLACK);draw_mon_pic(firered_data::IconDb::shared(),&mut fb,"CHARMANDER",0);
        let art=firered_data::IconDb::shared().front_for("CHARMANDER",0).unwrap();let mut count=0;
        for y in 0..64usize {for x in 0..64usize {let i=(y*64+63-x)*4;if art[i+3]!=0 {
            let o=((y+20)*240+x+12)*4;assert_eq!(&fb.data[o..o+4],&art[i..i+4]);count+=1;
        }}}
        assert!(count>100,"portrait was actually rendered in its configured position");
        for page in [Page::Info,Page::Skills,Page::Moves,Page::MovesInfo] {
            let frame=render(page);assert!(frame.data.chunks_exact(4).any(|c|c[..3]==[0x12,0x34,0x56]));
        }
    }
'''
        raw=raw.replace('    fn render(page: Page) -> FrameBuffer {',test+'\n    fn render(page: Page) -> FrameBuffer {')
        summary_source.write_text(raw)
        title_source=root/'crates/firered-app/src/title.rs'
        raw=title_source.read_text();title_source.write_text(raw.replace('mod tests {','mod tests {\n'+TITLE_TEST,1))
        battle_source=root/'crates/firered-app/src/battle.rs'
        raw=battle_source.read_text();battle_source.write_text(raw.replace('mod tests {','mod tests {\n'+BALL_TEST,1))
        double_source=root/'crates/firered-app/src/double_battle.rs'
        raw=double_source.read_text();double_source.write_text(raw.replace('mod tests537 {','mod tests537 {\n'+HUD_DOUBLE_TEST,1))
        double_animation_test=r'''
    #[test]
    fn studio_authored_palette_step_reaches_double_renderer() {
        let d=dex();let c=chart();
        for (actor,target) in [(0,3),(0,2),(3,0),(3,1)] {
            let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;
            b.sendout=[None;2];b.party_tray=None;
            let (side,slot)=battler_at(actor);let (target_side,target_slot)=battler_at(target);
            b.battler_mut(side,slot).mon.moves=vec![("STUDIO_PALETTE_STEP".into(),20)];
            let action=Action{side,slot,move_name:"STUDIO_PALETTE_STEP".into(),target:target_slot,target_side,is_switch:false,is_item:false,item:None};
            b.execute_action(&d,&c,&action);assert_eq!(b.animation_queue.len(),1);
            let mut colored=false;let mut cleared=false;
            let pp=b.battler(side,slot).mon.moves[0].1;
            let hp=b.battler(target_side,target_slot).mon.hp;
            for _ in 0..600 {
                if !b.tick_move_animation(){break;}
                if let Some(f)=b.active_animation.as_ref().and_then(|a|a.anim.script_fade()) {
                    if f.battler_coeff(target)==16 {
                        assert_eq!(f.target5(),[31,0,0]);
                        for other in 0..4 {if other!=target {assert_eq!(f.battler_coeff(other),0);}}
                        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                        b.draw(&mut fb);
                        assert!(fb.data.chunks_exact(4).filter(|p|p[..3]==[255,0,0]).count()>100);
                        colored=true;
                    } else if colored&&f.battler_coeff(target)==0 {cleared=true;}
                }
            }
            assert!(colored&&cleared,"authored palette visibly applies and its compiled cleanup clears it");
            assert!(b.active_animation.is_none()&&b.animation_queue.is_empty());
            assert_eq!(b.battler(side,slot).mon.moves[0].1,pp);
            assert_eq!(b.battler(target_side,target_slot).mon.hp,hp);
        }
    }

    #[test]
    fn studio_authored_protect_family_matches_native_double() {
        let d=dex();let c=chart();
        for position in 0..4 {
            for seed in 0..24 {
                let run=|custom:bool| {
                    let shield=if custom {"STUDIO_SHIELD"}else{"PROTECT"};
                    let endure=if custom {"STUDIO_ENDURE"}else{"ENDURE"};
                    let mut b=setup();b.rng=EncounterRng::new(seed);
                    let (side,slot)=battler_at(position);
                    b.battler_mut(side,slot).mon.moves=vec![(shield.into(),30),(endure.into(),30),("SPLASH".into(),30)];
                    let mut result=Vec::new();
                    for name in [shield,endure,shield,"SPLASH",shield,endure] {
                        b.battler_mut(side,slot).protected=false;b.battler_mut(side,slot).endured=false;
                        let action=Action{side,slot,move_name:name.into(),target:0,target_side:side.other(),
                            is_switch:false,is_item:false,item:None};
                        b.execute_action(&d,&c,&action);
                        let actor=b.battler(side,slot);
                        result.push((actor.protect_uses,actor.protected,actor.endured));
                    }
                    result
                };
                assert_eq!(run(true),run(false),"custom/native position/seed: {position}/{seed}");
            }
        }
    }

    #[test]
    fn studio_authored_double_particles_background_and_self_boost_play() {
        use crate::move_anim::AnimBand;
        let d=dex(); let c=chart();
        for name in ["STUDIO_PIXEL_PARTICLE","STUDIO_BACKGROUND_SEQUENCE","STUDIO_PIXEL_BOOST","STUDIO_PIXEL_STATUS","STUDIO_PIXEL_DROP","STUDIO_PIXEL_SCREEN","STUDIO_PIXEL_WEATHER","STUDIO_PIXEL_TRANSFORM"] {
            for (actor,target) in [(0,3),(0,2),(3,0),(3,1)] {
                let mut b=setup(); b.messages.clear(); b.phase=DPhase::Resolve;
                let (side,slot)=battler_at(actor); let (target_side,target_slot)=battler_at(target);
                b.battler_mut(side,slot).mon.moves=vec![(name.into(),20)];
                let action=Action {side,slot,move_name:name.into(),target:target_slot,target_side,
                    is_switch:false,is_item:false,item:None};
                b.execute_action(&d,&c,&action);
                assert_eq!(b.animation_queue.len(),1,"{name}");
                if name=="STUDIO_PIXEL_TRANSFORM" {
                    assert!(b.battler(side,slot).transformed);
                    assert_eq!(b.battler(side,slot).mon.species,b.battler(target_side,target_slot).mon.species);
                    assert_eq!(b.battler(side,slot).mon.attack,b.battler(target_side,target_slot).mon.attack);
                }
                let actual_target=if matches!(name,"STUDIO_PIXEL_BOOST"|"STUDIO_PIXEL_SCREEN"|"STUDIO_PIXEL_WEATHER") {actor} else {target};
                assert_eq!(b.animation_queue[0].positions,[actor,actual_target]);
                let hp=[b.player[0].mon.hp,b.enemy[0].mon.hp,b.player[1].mon.hp,b.enemy[1].mon.hp];
                let stages=b.battler(side,slot).stages;
                let status=b.battler(target_side,target_slot).status.clone();
                let target_stages=b.battler(target_side,target_slot).stages;
                if name=="STUDIO_PIXEL_DROP" {assert_eq!(target_stages.accuracy,-1);}
                if name=="STUDIO_PIXEL_STATUS" {assert_eq!(status,StatusCondition::Paralysis);}
                let field=(b.reflect,b.weather,b.weather_turns);
                if name=="STUDIO_PIXEL_SCREEN" {assert_eq!(b.reflect[side_index(side)],5);}
                if name=="STUDIO_PIXEL_WEATHER" {assert_eq!((b.weather,b.weather_turns),(1,5));}
                let pp=b.battler(side,slot).mon.moves[0].1;
                let pages=b.messages.clone();
                let mut red=false;let mut green=false;let mut background=false;let mut fade=false;
                for _ in 0..600 {
                    let mut input=InputState::new();input.begin_frame();input.press(GbButton::A);
                    b.update_ui(&d,&c,&input);
                    assert_eq!(b.messages,pages,"animation must hold confirmation");
                    if let Some(active)=&b.active_animation {
                        let (bg,level)=active.anim.bg_state();fade|=level>0;
                        if bg==Some(3) && level==0 {
                            let mut frame=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                            b.draw_field(&mut frame);
                            let art=firered_data::battle_bg::move_anim_bg(3).unwrap();
                            assert_eq!(&frame.data[..4],&art.pixels[..4]);background=true;
                        }
                        if name!="STUDIO_BACKGROUND_SEQUENCE" && !active.anim.sprites().is_empty() {
                            let mut frame=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,255));
                            for band in [AnimBand::BehindBoth,AnimBand::Between,AnimBand::InFront] {b.draw_move_particles(&mut frame,band);}
                            let reds=frame.data.chunks_exact(4).filter(|px|px[..3]==[255,0,0]).count();
                            let greens=frame.data.chunks_exact(4).filter(|px|px[..3]==[0,255,0]).count();
                            assert_eq!(reds+greens,63,"transparent pixel and authored bitmap must survive");
                            red|=reds==63;green|=greens==63;
                            let sprite=&active.anim.sprites()[0];
                            let anchor=active.anim.anchor(sprite.side);
                            let x=anchor.x+5-4;let y=active.anim.pic_offset_y_side(sprite.side)-3-4;
                            assert_eq!(frame.get_pixel(x as u32,y as u32).unwrap(),Rgba::rgb(0,0,255));
                            assert!(active.anim.spawn_log.iter().all(|entry|!entry.default_lifetime));
                        }
                    }
                    if b.active_animation.is_none() && b.animation_queue.is_empty() {break;}
                }
                assert!(b.active_animation.is_none() && b.animation_queue.is_empty(),"{name}");
                if name=="STUDIO_BACKGROUND_SEQUENCE" {assert!(background&&fade);}else{assert!(red&&green);}
                assert_eq!([b.player[0].mon.hp,b.enemy[0].mon.hp,b.player[1].mon.hp,b.enemy[1].mon.hp],hp);
                assert_eq!(b.battler(side,slot).stages,stages);
                assert_eq!(b.battler(target_side,target_slot).status,status);
                assert_eq!(b.battler(target_side,target_slot).stages,target_stages);
                assert_eq!(b.battler(side,slot).mon.moves[0].1,pp);
                assert_eq!((b.reflect,b.weather,b.weather_turns),field);
                assert!(!b.tick_move_animation());
            }
        }
    }
'''
        raw=double_source.read_text()
        assert 'mod tests {' in raw
        double_source.write_text(raw.replace('mod tests {','mod tests {\n'+double_animation_test,1))
        animation_source=root/'crates/firered-app/src/move_anim.rs'
        raw=animation_source.read_text()
        animation_test=r'''
    #[test]
    fn studio_authored_background_sequence_restores_native_state() {
        for player in [true,false] {
            let mut a=MoveAnim::new(MoveAnimsDb::shared(),"STUDIO_BACKGROUND_SEQUENCE",player,!player,0).unwrap();let mut saw_bg=false;let mut saw_fade=false;let mut saw_particle=false;
            for _ in 0..240 {a.tick();let (bg,fade)=a.bg_state();saw_bg|=bg==Some(3);saw_fade|=fade>0;saw_particle|=!a.sprites().is_empty();if a.is_done(){break;}}
            assert!(saw_bg&&saw_fade&&saw_particle);assert!(a.is_done());assert_eq!(a.bg_state(),(Some(0),0));assert!(a.sprites().is_empty());
        }
    }

    #[test]
    fn studio_authored_custom_particle_pixels_frames_and_lifetime() {
        let db=MoveAnimsDb::shared();let gfx=firered_data::move_anim_gfx::MoveAnimGfx::shared();
        for player in [true,false] {
            let mut a=MoveAnim::new(db,"STUDIO_PIXEL_PARTICLE",player,!player,0).unwrap();a.tick();
            let sprite=&a.sprites()[0];assert_eq!((sprite.x,sprite.y),(5,-3));assert_eq!(sprite.side,ANIM_TARGET);
            let mut fb=dotzuki_engine::render::FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),dotzuki_engine::render::Rgba::rgb(0,0,255));
            assert!(crate::battle::draw_anim_sprite(&mut fb,gfx,sprite,100,100));
            assert_eq!(fb.get_pixel(96,96).unwrap(),dotzuki_engine::render::Rgba::rgb(0,0,255));
            assert_eq!(fb.get_pixel(97,96).unwrap(),dotzuki_engine::render::Rgba::rgb(255,0,0));
            for _ in 0..4 {a.tick();}
            assert!(crate::battle::draw_anim_sprite(&mut fb,gfx,&a.sprites()[0],100,100));
            assert_eq!(fb.get_pixel(97,96).unwrap(),dotzuki_engine::render::Rgba::rgb(0,255,0));
            for _ in 0..4 {a.tick();}
            assert!(crate::battle::draw_anim_sprite(&mut fb,gfx,&a.sprites()[0],100,100));
            assert_eq!(fb.get_pixel(97,96).unwrap(),dotzuki_engine::render::Rgba::rgb(255,0,0));
            for _ in 0..100 {if a.is_done(){break;}a.tick();}
            assert!(a.is_done());assert!(a.sprites().is_empty());assert!(a.spawn_log.iter().all(|s|!s.default_lifetime));
        }
    }

    #[test]
    fn studio_authored_particle_sequences_finish_for_both_sides() {
        let db=MoveAnimsDb::shared();
        for name in ["STUDIO_SEQUENCE_HIT","STUDIO_SEQUENCE_EMBER","STUDIO_SEQUENCE_SPARKLE"] {
            for player in [true,false] {
                let mut a=MoveAnim::new(db,name,player,!player,0).unwrap();
                let mut visible=0;let mut waves=0;let mut was_visible=false;
                for _ in 0..600 {
                    a.tick();let now=!a.sprites().is_empty();
                    if now {visible+=1;if !was_visible{waves+=1;}
                        for sprite in a.sprites() {
                            assert_eq!(sprite.anchor_override.unwrap_or(sprite.side),if waves==1 {ANIM_ATTACKER}else{ANIM_TARGET},"{name} anchor");
                        }
                    }
                    was_visible=now;
                    if a.is_done(){break;}
                }
                assert!(visible>1,"{name} must produce particles");
                assert_eq!(waves,2,"{name}: wait separates attacker and target particles");
                assert!(a.is_done(),"{name} must release battle animation control");
                assert!(a.sprites().is_empty(),"{name} must clear all particles");
                assert!(a.spawn_log.iter().all(|s|!s.default_lifetime),"{name} requires implemented callback, not fallback");
            }
        }
    }
'''
        assert raw.count('mod tests {')==1
        animation_source.write_text(raw.replace('mod tests {','mod tests {\n'+animation_test,1))
        env = dict(os.environ, CARGO_TARGET_DIR=str(original / 'target/studio-authoring-runtime'))
        result=subprocess.run(['cargo','test','-p','firered-app','--lib','--no-default-features','--features','audio','studio_authored_','--','--nocapture'],cwd=root,env=env,capture_output=True,text=True)
        print(result.stdout);print(result.stderr);result.check_returncode()
        if any(f'test {name} ... ok' not in result.stdout for name in ('game::tests::studio_authored_trainer_rename_preserves_progress_and_script_battle','game::tests::studio_authored_deleted_ability_restores_native_replacement','battle::tests::studio_authored_deleted_ability_native_effect_after_load','game::tests::studio_authored_ability_rename_loads_all_storage_and_battles','battle::tests::studio_authored_renamed_ability_weather_damage_after_save_migration','game::tests::studio_authored_aquatic_encounter_tables_reach_runtime','game::tests::studio_authored_escape_fixed_destination_dig_rope_and_save','game::tests::studio_authored_flash_darkness_party_action_travel_and_save','game::tests::studio_authored_habitat_capture_registers_party_pc_and_reload','game::tests::studio_authored_habitat_saved_catalog_menu_registration_and_old_save','double_battle::tests::studio_authored_palette_step_reaches_double_renderer','battle::tests::studio_authored_protect_family_matches_native_single','double_battle::tests::studio_authored_protect_family_matches_native_double','double_battle::tests::studio_authored_double_particles_background_and_self_boost_play','battle::tests::studio_authored_action_menu_single_and_safari','double_battle::tests537::studio_authored_action_menu_double','game::tests::studio_authored_shop_layout_buy_sell_scroll_and_reload','game::tests::studio_authored_pc_layout_deposit_withdraw_and_reload','game::tests::studio_authored_summary_input_flip_swap_return_and_save','summary::tests::studio_authored_summary_background_portrait_and_titles','game::tests::studio_authored_species_delete_preserves_saved_individuals_and_battle','battle::tests::studio_authored_deleted_move_loads_empty_party_and_struggles','game::tests::studio_authored_item_delete_discards_old_inventory_without_losing_mon','game::tests::studio_authored_item_rename_restores_bag_held_and_script','game::tests::studio_authored_move_rename_restores_pp_script_and_animation','game::tests::studio_authored_species_rename_restores_save_and_gift_script','game::tests::studio_authored_deleted_map_relocates_old_save_and_checkpoint','game::tests::studio_authored_map_rename_preserves_travel_save_and_review','game::tests::studio_authored_party_layout_preserves_selection_and_actions','game::tests::studio_authored_bag_scroll_use_and_battle_actions','game::tests::studio_authored_start_menu_routes_reordered_actions_and_returns','game::tests::studio_authored_external_gotos_do_not_return_to_skipped_statements','game::tests::studio_authored_external_calls_return_and_keep_local_scope','game::tests::studio_authored_reward_full_bag_preserves_pending_completion','game::tests::studio_authored_connected_quest_battle_reward_and_reload','battle::tests::studio_authored_held_reflected_and_future_single','double_battle::tests537::studio_authored_held_reflected_and_bide_double','battle::tests::studio_authored_after_hit_item_single_before_next_action_and_guards','double_battle::tests537::studio_authored_after_hit_item_double_damage_and_substitute','game::tests::studio_authored_consumed_held_double_finish_and_save','battle::tests::studio_authored_consumable_held_single_recycle_and_finish','double_battle::tests537::studio_authored_consumable_held_double_recycle','battle::tests::studio_authored_held_items_single_damage_heal_and_removal','double_battle::tests537::studio_authored_held_items_double_damage_heal_and_removal','battle::tests::studio_authored_stage_ability_single_damage_threshold_and_caps','double_battle::tests537::studio_authored_stage_ability_double_damage_threshold_and_caps','battle::tests::studio_authored_weather_ability_single_damage_and_timer','double_battle::tests537::studio_authored_weather_ability_double_entry_timer_and_suppression','battle::tests::studio_authored_healing_ability_single_entry_and_turn','double_battle::tests537::studio_authored_healing_ability_double_entry_and_turn','battle::tests::studio_authored_ability_changes_real_single_damage_and_persists','double_battle::tests537::studio_authored_ability_changes_real_double_damage','battle::tests::studio_authored_single_hud_moves_colors_hp_and_flash','double_battle::tests537::studio_authored_double_hud_moves_all_four_boxes_and_slides','game::tests::studio_authored_dialogue_skin_keeps_printing_scroll_and_choices','title::tests::studio_authored_title_layout_blinks_fades_and_enters_menu','game::tests::studio_authored_parallel_choreography_restores_camera_and_control','game::tests::studio_authored_state_rename_restores_legacy_progress','game::tests::studio_authored_flow_branches_and_returns','game::tests::studio_authored_cave_source_reaches_game','game::tests::studio_authored_flight_flag_menu_and_landing','game::tests::studio_authored_connections_walk_between_new_maps','game::tests::studio_authored_new_map_loads_npc_and_saves','game::tests::studio_authored_expanded_map_npc_runs_new_script','game::tests::studio_authored_npc_dialogue_and_trainer_reach_runtime','battle::tests::studio_authored_ball_capture_and_save','game::tests::studio_authored_teaching_and_evolution_reach_game','game::tests::studio_authored_field_items_reach_game','game::tests::studio_authored_map_events_reach_game_and_save','game::tests::studio_authored_shop_sells_new_items','game::tests::studio_authored_healing_and_respawn_survive_save','game::tests::studio_authored_start_points_and_saved_positions')):
            raise RuntimeError('Authored-content runtime test was not executed')

if __name__ == '__main__':
    main()
