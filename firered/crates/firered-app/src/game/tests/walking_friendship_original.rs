fn walking_original_rows(name:&str)->Vec<u8> {
    use std::io::Read;
    let (gz,bytes):(&[u8],usize)=match name {
        "counters"=>(include_bytes!("../../../../../assets/walking_friendship_native/counters.bin.gz"),65536*10),
        "individual"=>(include_bytes!("../../../../../assets/walking_friendship_native/individual.bin.gz"),65536*15),
        "parties"=>(include_bytes!("../../../../../assets/walking_friendship_native/parties.bin.gz"),49152*21),
        _=>unreachable!(),
    };
    let mut out=Vec::new();flate2::read::GzDecoder::new(gz).read_to_end(&mut out).unwrap();
    assert_eq!(out.len(),bytes);out
}
fn walking_u16(row:&[u8],i:usize)->u16 {u16::from_le_bytes(row[i..i+2].try_into().unwrap())}
fn walking_u32(row:&[u8],i:usize)->u32 {u32::from_le_bytes(row[i..i+4].try_into().unwrap())}

#[test]
fn walking_friendship_original_all_65536_saved_counter_values_match_original_c() {
    let mut g=game_on("PalletTown",8,9);
    g.party[0].pokeball=4;g.party[0].met_location=Some(255);
    for (case,row) in walking_original_rows("counters").chunks_exact(10).enumerate() {
        g.vars.set("VAR_HAPPINESS_STEP_COUNTER",walking_u16(row,0));
        g.party[0].friendship=50;g.rng=EncounterRng::from_native_state(0);
        g.update_happiness_step_counter();
        assert_eq!(g.vars.get("0x4021"),walking_u16(row,2),"case {case}");
        assert_eq!(g.party[0].friendship,row[4],"case {case}");
        assert_eq!((g.rng.state(),g.rng.calls()),(walking_u32(row,5),u64::from(row[9])),"case {case}");
    }
}

#[test]
fn walking_friendship_original_all_65536_validity_bonus_and_rng_cases_match_original_c() {
    let mut g=game_on("PalletTown",8,9);
    for (case,row) in walking_original_rows("individual").chunks_exact(15).enumerate() {
        let mon=&mut g.party[0];mon.species=if row[0]==3 {"NONE"}else {"CHARMANDER"}.into();
        mon.is_egg=row[0]==1;mon.is_bad_egg=row[0]==2;mon.friendship=row[1];
        mon.held_item=match row[2] {0=>None,1=>Some("SOOTHE_BELL".into()),_=>Some("ENIGMA_BERRY".into())};
        // Enigma's dynamic hold effect cannot change floor(1 * 1.5): both
        // original Enigma variants are represented by this same walking path.
        mon.pokeball=if row[3]!=0 {11}else {4};
        mon.met_location=Some(if row[4]!=0 {88}else {255});
        mon.met_place=if row[4]!=0 {"wrong region"}else {"PALLET TOWN"}.into();
        g.rng=EncounterRng::from_native_state(walking_u32(row,5));
        g.adjust_friendship(0,FriendshipEvent::Walking);
        assert_eq!(g.party[0].friendship,row[9],"case {case}");
        assert_eq!((g.rng.state(),g.rng.calls()),(walking_u32(row,10),u64::from(row[14])),"case {case}");
    }
}

#[test]
fn walking_friendship_original_all_49152_party_order_and_wrap_cases_match_original_c() {
    let mut g=game_on("PalletTown",8,9);let template=g.party[0].clone();let values=[0,99,100,199,200,254];
    for (case,row) in walking_original_rows("parties").chunks_exact(21).enumerate() {
        let code=walking_u16(row,0);
        g.party=(0..6).map(|i|{
            let kind=(code>>(i*2))&3;let mut m=template.clone();
            m.species=if kind==3 {"NONE"}else {"CHARMANDER"}.into();m.hp=if kind==1 {0}else {1};
            m.is_egg=kind==2;m.is_bad_egg=false;m.friendship=values[i];
            m.held_item=(i%3==0).then(||"SOOTHE_BELL".into());m.pokeball=if i%2==1 {11}else {4};
            m.met_location=Some(if i%3==0 {88}else {255});m
        }).collect();
        g.rng=EncounterRng::from_native_state(walking_u32(row,2));
        g.vars.set("VAR_HAPPINESS_STEP_COUNTER",walking_u16(row,6));
        g.update_happiness_step_counter();
        assert_eq!(g.vars.get("VAR_HAPPINESS_STEP_COUNTER"),walking_u16(row,8),"case {case}");
        assert_eq!(g.party.iter().map(|m|m.friendship).collect::<Vec<_>>(),row[10..16],"case {case}");
        assert_eq!((g.rng.state(),g.rng.calls()),(walking_u32(row,16),u64::from(row[20])),"case {case}");
    }
}

#[test]
fn walking_friendship_original_counter_survives_continue_and_next_physical_step_wraps() {
    let mut g=game_on("PalletTown_PlayersHouse_2F",5,6);g.vars.set("VAR_HAPPINESS_STEP_COUNTER",126);
    step(&mut g,GbButton::Right,STEP);assert_eq!(g.actor.tile(),(6,6));
    assert_eq!(g.vars.get("VAR_HAPPINESS_STEP_COUNTER"),127);
    let save=g.to_save();let mut restored=game_on("PalletTown_PlayersHouse_2F",5,6);restored.load_save(&save);
    idle_frames(&mut restored,40);
    assert_eq!(restored.vars.get("VAR_HAPPINESS_STEP_COUNTER"),127,"Continue is not a step");
    let before=restored.party[0].friendship;restored.party[0].met_location=Some(255);
    restored.rng=EncounterRng::from_native_state(0); // controlled even retail draw
    step(&mut restored,GbButton::Right,STEP);
    assert_eq!(restored.actor.tile(),(7,6));assert_eq!(restored.vars.get("VAR_HAPPINESS_STEP_COUNTER"),0);
    assert_eq!(restored.party[0].friendship,before+1);
}

#[test]
fn walking_friendship_original_legacy_location_fallback_keeps_raw_id_authoritative() {
    let mut g=game_on("PalletTown",8,9);g.party[0].pokeball=11;
    for (raw,place,expected) in [(Some(88),"elsewhere",3),(Some(255),"PALLET TOWN",2),(None,"PALLET TOWN",3),(None,"elsewhere",2)] {
        g.party[0].friendship=100;g.party[0].met_location=raw;g.party[0].met_place=place.into();
        g.rng=EncounterRng::from_native_state(0);g.adjust_friendship(0,FriendshipEvent::Walking);
        assert_eq!(g.party[0].friendship,100+expected);
    }
}
