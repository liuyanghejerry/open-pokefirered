//! Actual Center stairs, original OnTransition, deliveryman A and native RAM
//! window/printer/fanfare owners. WC3 receipt fixtures never seed a ticket.
use super::*;
use firered_data::{mystery_gift_native::{MysteryGiftSave876,Wc3Receipt},ram_script_native::RamScript1004};

const AURORA:&[u8]=include_bytes!("../../../assets/recreation-mystery-gift/native/aurora-eng-us.wc3");
const MYSTIC:&[u8]=include_bytes!("../../../assets/recreation-mystery-gift/native/mystic-eng-us.wc3");
const CASES:[(&[u8],&str,&str,&str);2]=[
    (AURORA,"AURORA_TICKET","FLAG_ENABLE_SHIP_BIRTH_ISLAND","FLAG_RECEIVED_AURORA_TICKET"),
    (MYSTIC,"MYSTIC_TICKET","FLAG_ENABLE_SHIP_NAVEL_ROCK","FLAG_RECEIVED_MYSTIC_TICKET")];

fn frame(g:&mut FireRedGame,button:Option<GbButton>) {
    let held=button.map_or(0,GbButton::bit_mask);let previous=current_raw_keys();
    g.update(&InputState::from_explicit_channels(held,previous,held&!previous));
}
fn idle(g:&mut FireRedGame,n:usize) {for _ in 0..n {frame(g,None);}}
fn key(g:&mut FireRedGame,b:GbButton) {frame(g,Some(b));frame(g,None);}
fn settled(g:&FireRedGame)->bool {
    g.script_run.is_none() && g.dialogue.is_none() && g.native_field_message.hidden()
        && !g.script_lock && !g.script_lock_all && !g.actor.is_moving() && g.warp_anim.is_none()
}
fn wait_field(g:&mut FireRedGame) {
    for _ in 0..2000 {if settled(g) {return;}frame(g,None);}
    panic!("actual field failed to release: {}",g.debug_server_state());
}
fn fresh()->FireRedGame {
    let mut g=FireRedGame::new("PalletTown").unwrap();
    g.story_flags.extend(["oak_intro_seen".into(),"pika_intro_seen".into(),"starter_chosen".into(),"unrelated_story_receipt".into()]);
    g.set_flag("FLAG_SYS_POKEMON_GET");g.set_flag("FLAG_SYS_POKEDEX_GET");
    g.player_name="LEAF".into();g.rival_name="BLUE".into();g.money=12345;g.text_speed=0;
    let mut s=g.to_save();
    s.party=vec![firered_data::Mon::new(&g.pokedex,"PIKACHU",12,&["THUNDERSHOCK"])];
    s.pc_boxes[13].name="MEADOW".into();s.pc_boxes[13].mons=vec![firered_data::Mon::new(&g.pokedex,"PIDGEY",8,&["TACKLE"])];
    s.pc_boxes[13].slot_positions=vec![29];s.pc_items.add("ESCAPE_ROPE",3);
    let mut mail=firered_data::native_mail::NativeMailBank::cleared();
    mail.slot_mut(8).unwrap().set_word(0,0x0209);
    mail.slot_mut(8).unwrap().0[33]=0x73; // preserve otherwise unused padding too
    s.native_mail=Some(mail);
    s.hall_of_fame=vec![vec![("PIKACHU".into(),12)]];
    s.hall_of_fame_records=vec![Some(firered_data::hall_of_fame::HallOfFameTeam::from_party(&s.party,&g.pokedex))];
    g.load_save(&s);idle(&mut g,120);g
}
fn receive(g:&mut FireRedGame,packet:&[u8]) {
    let mut gift=g.mystery_gift.take().unwrap_or_else(MysteryGiftSave876::cleared);
    let mut ram=g.ram_script.take().unwrap_or_else(RamScript1004::cleared);
    assert!(Wc3Receipt::parse(packet).unwrap().receive(&mut gift,&mut ram));
    assert!(gift.validate_saved_wonder_card(&ram));
    g.mystery_gift=Some(gift);g.ram_script=Some(ram);
}
fn man_visible(g:&FireRedGame)->bool {
    g.npcs.iter().any(|n|!n.hidden && n.script=="CableClub_EventScript_MysteryGiftMan")
}
fn move_once(g:&mut FireRedGame,b:GbButton) {
    // From standing, a new direction first owns the original eight-frame
    // PlayerTurnInPlace. Keep the physical direction held until the first
    // walking pixel, then release so precisely that one step can complete.
    let map=g.map.name().to_string();let tile=g.actor.tile();
    let pixels=(g.actor.px(),g.actor.py());let before=g.debug_server_state();
    let mut started=false;
    for _ in 0..120 {
        frame(g,Some(b));
        if g.map.name()!=map || (g.actor.px(),g.actor.py())!=pixels {
            started=true;break;
        }
    }
    frame(g,None);idle(g,40);wait_field(g);
    assert!(started,"real direction {b:?} never moved from {map}{tile:?}; before={before}, after={}",g.debug_server_state());
}
fn upstairs(g:&mut FireRedGame) {
    // Fixture placement only: approach the Center escalator at (1,6) from the
    // open east floor (3,6) -> (2,6) -> (1,6), triggering CableClub_OnTransition.
    g.enter_map("ViridianCity_PokemonCenter_1F",3,6);idle(g,120);
    for _ in 0..4 {if g.map.name().ends_with("_2F") {break;}move_once(g,GbButton::Left);}
    assert_eq!(g.map.name(),"ViridianCity_PokemonCenter_2F");idle(g,120);
    assert_eq!(man_visible(g),g.saved_wonder_card_valid(),"original OnTransition validates both received banks");
    let man=g.npcs.iter().find(|n|n.script=="CableClub_EventScript_MysteryGiftMan").unwrap();
    assert_eq!(man.tile(),(1,2),"the original deliveryman stays behind his counter");
    assert!(g.map.is_blocked(1,3));assert_eq!(g.map.behavior_at(1,3),MB_COUNTER);
    // The north side of the stair landing is not the field exit. Leave east
    // and approach the counter via the original floor, never enter its solid
    // (1,3) tile. Field-control's counter lookup reaches the man at(1,2).
    if g.actor.tile()==(1,6) {move_once(g,GbButton::Right);}
    assert_eq!(g.actor.tile(),(2,6));
    move_once(g,GbButton::Up);assert_eq!(g.actor.tile(),(2,5));
    move_once(g,GbButton::Up);assert_eq!(g.actor.tile(),(2,4));
    move_once(g,GbButton::Left);assert_eq!(g.actor.tile(),(1,4));
    key(g,GbButton::Up);idle(g,16);
    assert_eq!(g.actor.facing(),Direction::Up);
}
#[derive(Default,Debug)]
struct Trace {native:bool,visible:bool,fanfare:bool,raw:Vec<Vec<u8>>,standard:bool}
impl Trace {
    fn observe(&mut self,g:&FireRedGame) {
        if let Some(run)=&g.script_run {
            self.native|=run.engine==ScriptEngine::Native;
            self.standard|=run.frames.iter().any(|(label,_)|label=="Std_ObtainItem");
            self.standard|=run.ram_snapshot().and_then(|v|v["stack"].as_array().cloned())
                .is_some_and(|frames|frames.iter().any(|frame|frame["bank"]=="compiled" && frame["label"]=="Std_ObtainItem"));
        }
        self.fanfare|=g.sfx.fanfare_task_active();
        let d=g.native_field_message.debug();
        self.visible|=d["printer"]["visible"]==true && d["frame_visible"]=="Dialogue";
        if let Some(values)=d["printer"]["raw"].as_array() {
            let bytes=values.iter().map(|v|v.as_u64().unwrap() as u8).collect::<Vec<_>>();
            if !self.raw.contains(&bytes) {self.raw.push(bytes);}
        }
    }
    fn words(&self)->String {
        self.raw.iter().map(|bytes|bytes.iter().filter_map(|b|
            (32u8..=126).map(char::from).find(|c|firered_data::LatinFont::code_char(*c)==Some(u16::from(*b))))
            .collect::<String>()).collect::<Vec<_>>().join(" | ")
    }
}
fn talk(g:&mut FireRedGame,allow_error:bool)->Trace {
    let mut t=Trace::default();key(g,GbButton::A);
    for n in 0..20000 {
        t.observe(g);
        assert!(g.dialogue.is_none(),"delivery messages must use native field window0, not legacy Dialogue");
        if n>8 && settled(g) {
            if !allow_error {assert!(g.native_script.error.is_none(),"{:?}",g.native_script.error);}
            return t;
        }
        frame(g,if n%12==0 {Some(GbButton::A)}else{None});
    }
    panic!("delivery must finish naturally: {}",g.debug_server_state());
}
fn untouched(before:&SaveState,g:&FireRedGame) {
    let a=serde_json::to_value(before).unwrap();let b=serde_json::to_value(g.to_save()).unwrap();
    for name in ["party","pc_boxes","pc_items","native_mail","hall_of_fame","hall_of_fame_records","money","player_name","rival_name"] {
        assert!(!a[name].is_null(),"fixture has a real {name}");assert_eq!(a[name],b[name],"unrelated {name} survives gift delivery");
    }
    assert!(g.story_flags.contains(&"unrelated_story_receipt".into()));
}

#[test]
fn mystery_gift_both_original_cards_use_native_delivery_message_fanfare_and_repeat_flags() {
    for (packet,item,ship,received) in CASES {
        let mut g=fresh();let before=g.to_save();receive(&mut g,packet);upstairs(&mut g);
        assert!(man_visible(&g));assert_eq!(g.bag.count(item),0);
        let t=talk(&mut g,false);
        assert!(t.native && t.visible && t.fanfare && t.standard,"all native owners observed: {t:?}");
        assert!(t.words().contains("LEAF") && t.words().to_ascii_uppercase().contains("TICKET"),"real player/item text: {}",t.words());
        assert_eq!(g.bag.count(item),1);assert!(g.has_flag(ship));assert!(g.has_flag(received));untouched(&before,&g);
        let ram=g.ram_script.clone();let t=talk(&mut g,false);
        assert_eq!(g.bag.count(item),1,"repeat cannot grant again");assert!(!t.fanfare);assert_eq!(g.ram_script,ram);
    }
}

#[test]
fn mystery_gift_full_key_pocket_original_refusal_then_retry_is_atomic() {
    for (packet,item,ship,received) in CASES {
        let mut g=fresh();let keys=g.items.iter().filter(|v|v.pocket.as_deref()==Some("KEY_ITEMS")
            && v.name!="AURORA_TICKET" && v.name!="MYSTIC_TICKET").map(|v|v.name.clone()).collect::<Vec<_>>();
        for name in keys.iter().take(firered_data::items::BAG_KEYITEMS_COUNT) {assert!(g.bag.add(name,1));}
        assert!(!g.bag.can_add(item,1));receive(&mut g,packet);upstairs(&mut g);
        let bank=g.ram_script.clone();let t=talk(&mut g,false);
        assert_eq!(g.bag.count(item),0);assert!(!g.has_flag(ship));assert!(!g.has_flag(received));
        assert_eq!(g.ram_script,bank,"no-space leaves the real script retryable");
        // Both original WC3 payloads say KEY ITEMS POCKET is full; the raw
        // text trace omits printer line controls, so compare words without
        // whitespace rather than inventing a different no-room message.
        let compact=t.words().chars().filter(|c|!c.is_whitespace()).collect::<String>();
        let original="Oh, I'm sorry, LEAF. Your BAG's KEY ITEMS POCKET is full. Please store something on your PC, then come back for this."
            .chars().filter(|c|!c.is_whitespace()).collect::<String>();
        assert!(compact.contains(&original),"original no-space text: {}",t.words());
        g.bag.take(&keys[0]);talk(&mut g,false);
        assert_eq!(g.bag.count(item),1);assert!(g.has_flag(ship));assert!(g.has_flag(received));
    }
}

#[test]
fn mystery_gift_bad_saved_crc_hides_deliveryman_without_repair_or_awards() {
    for card_crc in [true,false] {
        let mut g=fresh();receive(&mut g,AURORA);
        if card_crc {g.mystery_gift.as_mut().unwrap().0[0x1c3]^=0x80;}
        else {g.ram_script.as_mut().unwrap().0[3]^=0x80;}
        let banks=(g.mystery_gift.clone(),g.ram_script.clone());upstairs(&mut g);
        assert!(!man_visible(&g));assert!(g.has_flag("FLAG_HIDE_MG_DELIVERYMEN"));
        key(&mut g,GbButton::A);idle(&mut g,120);
        assert_eq!(g.bag.count("AURORA_TICKET"),0);assert!(!g.has_flag("FLAG_ENABLE_SHIP_BIRTH_ISLAND"));
        assert_eq!((g.mystery_gift,g.ram_script),banks,"ordinary entry never repairs or deletes bad saved banks");
    }
}

#[test]
fn mystery_gift_debug_observation_does_not_advance_the_live_native_printer_or_ram() {
    let mut g=fresh();receive(&mut g,AURORA);upstairs(&mut g);key(&mut g,GbButton::A);
    let mut visible=false;
    for _ in 0..4000 {
        let field=g.native_field_message.debug();
        let ram=g.script_run.as_ref().and_then(|run|run.ram_snapshot());
        if field["frame_visible"]=="Dialogue" && field["printer"]["visible"]==true
            && field["printer"]["active"]==true && ram.is_some() {
            visible=true;break;
        }
        frame(&mut g,None);
    }
    assert!(visible,"the actual original WC3 delivery must own a visible live native printer and RAM");
    let printer_before=g.native_field_message.debug();
    let save_before=g.to_save().to_json();
    let play_frames_before=g.play_frames;
    let first=g.debug_server_state();let second=g.debug_server_state();
    assert_eq!(first,second,"read-only observation must not tick either owner");
    assert_eq!(g.play_frames,play_frames_before,"observation cannot advance a field frame");
    assert_eq!(g.native_field_message.debug(),printer_before,"observation cannot advance printing or visible windows");
    assert_eq!(g.to_save().to_json(),save_before,"observation cannot mutate any persisted owner");
    assert_eq!(first["native_field_message"],printer_before,"publish the actual original window/printer state");
    assert_eq!(first["native_field_message"]["printer"]["active"],true);
    assert_eq!(first["native_field_message"]["printer"]["visible"],true);
    assert!(first["native_field_message"]["printer"]["raw"].as_array().is_some_and(|raw|!raw.is_empty()));
    assert!(!first["native_script_ram"].is_null(),"publish the active typed RAM owner, not a synthesized label");
    assert_eq!(g.script_run.as_ref().unwrap().engine,ScriptEngine::Native);
}

fn synthetic(g:&mut FireRedGame,code:&[u8]) {
    // Focused VM fixtures keep a valid real card but supply explicitly marked
    // native bytecode. Production ticket route tests above use untouched WC3.
    receive(g,AURORA);g.ram_script.as_mut().unwrap().init_no_object_event(code);
}
fn setvar(code:&mut Vec<u8>,var:u16,value:u16) {code.push(0x1a);code.extend(var.to_le_bytes());code.extend(value.to_le_bytes());}

#[test]
fn mystery_gift_comparison_result_is_separate_from_var_result_and_flags_are_native() {
    let mut g=fresh();let origin=0x08128000u32;let mut code=vec![0xb8];code.extend(origin.to_le_bytes());
    setvar(&mut code,0x800d,0x55aa);code.extend([0x29,0xf0,2,0x2b,0xf0,2]); // set/check FLAG_SHOWN_MYSTIC_TICKET
    let branch=code.len();code.extend([0xbb,1,0,0,0,0]);
    setvar(&mut code,0x8007,0);code.push(2);let target=code.len();setvar(&mut code,0x8007,1);code.push(2);
    code[branch+2..branch+6].copy_from_slice(&(origin+target as u32).to_le_bytes());
    synthetic(&mut g,&code);upstairs(&mut g);talk(&mut g,false);
    assert!(g.has_flag("FLAG_SHOWN_MYSTIC_TICKET"));assert_eq!(g.vars.get("VAR_0x8007"),1);
    assert_eq!(g.vars.get("VAR_RESULT"),0x55aa,"checkflag changes comparisonResult, not gSpecialVar_Result");
}

#[test]
fn mystery_gift_native_std_return_resumes_ram_and_virtual_calls_relocate() {
    for origin in [0x08000000u32,0x09fedc10] {
        let mut g=fresh();let mut code=vec![0xb8];code.extend(origin.to_le_bytes());
        setvar(&mut code,0x8000,item_id_of(&g.items,"POTION"));setvar(&mut code,0x8001,1);
        code.extend([9,0]);let call=code.len();code.extend([0xba,0,0,0,0]);
        setvar(&mut code,0x8007,0xbeef);code.push(2);let sub=code.len();setvar(&mut code,0x8006,0x1234);code.push(3);
        code[call+1..call+5].copy_from_slice(&(origin+sub as u32).to_le_bytes());
        synthetic(&mut g,&code);upstairs(&mut g);let t=talk(&mut g,false);
        assert!(t.standard && t.fanfare);assert_eq!(g.bag.count("POTION"),1);
        assert_eq!(g.vars.get("VAR_0x8006"),0x1234);assert_eq!(g.vars.get("VAR_0x8007"),0xbeef);
        assert!(g.ram_script.as_ref().unwrap().validate(),"ordinary end preserves the bank");
    }
}

#[test]
fn mystery_gift_returnram_and_endram_have_independent_lifetimes() {
    for terminal in [0x0c,0x0d] {
        let mut g=fresh();let mut code=Vec::new();setvar(&mut code,0x8007,123);code.push(terminal);
        setvar(&mut code,0x8007,999);code.push(2);synthetic(&mut g,&code);upstairs(&mut g);
        let bank=g.ram_script.clone();let t=talk(&mut g,false);
        assert_eq!(g.vars.get("VAR_0x8007"),123,"neither terminal executes stale trailing data");
        if terminal==0x0c {
            assert_eq!(g.ram_script,bank);assert!(t.words().contains("Thank you for accessing"),"returnram resumes the actual static caller");
        } else {assert_eq!(g.ram_script,Some(RamScript1004::cleared()));}
    }
}

#[test]
fn mystery_gift_unsupported_reachable_opcode_rejects_before_any_partial_effect() {
    let mut g=fresh();let mut code=vec![0x29,0xf0,2];setvar(&mut code,0x8000,item_id_of(&g.items,"AURORA_TICKET"));
    setvar(&mut code,0x8001,1);code.extend([9,0,0xff]);synthetic(&mut g,&code);upstairs(&mut g);
    let before=g.to_save();talk(&mut g,true);
    assert_eq!(g.bag.count("AURORA_TICKET"),0);assert!(!g.has_flag("FLAG_SHOWN_MYSTIC_TICKET"));
    assert!(!g.has_flag("FLAG_ENABLE_SHIP_BIRTH_ISLAND"));
    assert!(g.native_script.error.as_deref().is_some_and(|s|s.contains("unsupported")),"{:?}",g.native_script.error);
    assert_eq!(before.ram_script,g.ram_script);untouched(&before,&g);
}

#[cfg(not(target_arch="wasm32"))]
fn ordinary_save(g:&mut FireRedGame,path:&std::path::Path)->SaveState {
    let previous=std::fs::read(path).unwrap_or_default();key(g,GbButton::Start);idle(g,120);
    let d=g.debug_server_state();let rows=d["menu"]["root_items"].as_array().expect("real Start menu root");
    let target=rows.iter().position(|v|v=="SAVE").unwrap() as u64;
    for _ in 0..20 {
        let state=g.debug_server_state();let cursor=state["menu"]["cursor"].as_u64().unwrap();
        if cursor==target {break;}key(g,if cursor>target {GbButton::Up}else{GbButton::Down});idle(g,2);
    }
    assert_eq!(g.debug_server_state()["menu"]["cursor"],target);key(g,GbButton::A);
    let mut wrote=false;
    for n in 0..4000 {
        if std::fs::read(path).unwrap_or_default()!=previous {wrote=true;break;}
        frame(g,if n%12==0 {Some(GbButton::A)}else{None});
    }
    assert!(wrote,"the actual field SAVE must reach its private fixed slot");idle(g,600);
    assert_eq!(g.debug_server_state()["mode"],"overworld");
    SaveState::from_json(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[cfg(not(target_arch="wasm32"))]
#[test]
fn mystery_gift_replacement_and_actual_ordinary_save_reload_keep_both_receipts_and_unrelated_state() {
    // Persistence backend selection is thread-local: a dedicated worker owns
    // this private slot and cannot affect the user's slot or another test.
    std::thread::spawn(|| {
        let id=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let directory=std::env::temp_dir().join(format!("firered-gift-field-{}-{id}",std::process::id()));
        crate::storage::set_save_directory(&directory).unwrap();let path=directory.join("save.json");
        let mut g=fresh();let baseline=g.to_save();
        crate::storage::write_save(&baseline.to_json()).unwrap();
        receive(&mut g,AURORA);upstairs(&mut g);talk(&mut g,false);
        assert_eq!(g.bag.count("AURORA_TICKET"),1);let saved=ordinary_save(&mut g,&path);
        let bytes=std::fs::read(&path).unwrap();let mut loaded=FireRedGame::new("PalletTown").unwrap();loaded.load_save(&saved);idle(&mut loaded,120);
        assert_eq!(std::fs::read(&path).unwrap(),bytes,"Continue/load never rewrites the private slot");
        assert_eq!(loaded.bag.count("AURORA_TICKET"),1);assert!(loaded.has_flag("FLAG_RECEIVED_AURORA_TICKET"));
        assert!(loaded.has_flag("FLAG_ENABLE_SHIP_BIRTH_ISLAND"));untouched(&baseline,&loaded);
        upstairs(&mut loaded);talk(&mut loaded,false);assert_eq!(loaded.bag.count("AURORA_TICKET"),1);
        receive(&mut loaded,MYSTIC);upstairs(&mut loaded);talk(&mut loaded,false);
        assert_eq!(loaded.bag.count("AURORA_TICKET"),1);assert_eq!(loaded.bag.count("MYSTIC_TICKET"),1);
        for flag in ["FLAG_RECEIVED_AURORA_TICKET","FLAG_ENABLE_SHIP_BIRTH_ISLAND","FLAG_RECEIVED_MYSTIC_TICKET","FLAG_ENABLE_SHIP_NAVEL_ROCK"] {assert!(loaded.has_flag(flag),"{flag}");}
        let saved=ordinary_save(&mut loaded,&path);let bytes=std::fs::read(&path).unwrap();
        let mut reloaded=FireRedGame::new("PalletTown").unwrap();reloaded.load_save(&saved);idle(&mut reloaded,120);
        assert_eq!(std::fs::read(&path).unwrap(),bytes);untouched(&baseline,&reloaded);
        assert_eq!(reloaded.bag.count("AURORA_TICKET"),1);assert_eq!(reloaded.bag.count("MYSTIC_TICKET"),1);
        assert_eq!(reloaded.mystery_gift,loaded.mystery_gift);assert_eq!(reloaded.ram_script,loaded.ram_script);
        std::fs::remove_dir_all(directory).unwrap();
    }).join().unwrap();
}
