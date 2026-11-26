use super::*;

fn rows(name:&str)->Vec<Vec<u64>> {
    let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/recreation-teachy-tv/oracle/battle-001").join(name);
    std::fs::read_to_string(path).unwrap().lines().skip(1).map(|line|line.split(',').map(|n|n.parse::<i64>().unwrap() as u64).collect()).collect()
}

#[test]
fn teachy_pokedude_input_matches2442_native_c_callbacks() {
    let rows=rows("input.csv");assert_eq!(rows.len(),2442);
    let mut input=BattlerInput::default();let mut cursor=0;
    for row in rows {
        if row[3]==0 {input=BattlerInput::default();cursor=0;}
        let tick=input.tick(Course::from_id(row[0] as u8).unwrap(),row[1] as usize,row[2]!=0,cursor);
        cursor=tick.cursor;
        assert_eq!([input.action_idx as u64,input.move_idx as u64,input.timer as u64,u64::from(cursor),tick.answer.map_or(u64::MAX,u64::from),u64::from(tick.select_sound)],row[4..],"{row:?}");
    }
}

#[test]
fn teachy_pokedude_matchups_fourth_action_matches264_retail_backed_c_callbacks() {
    let rows=rows("action-boundary.csv");assert_eq!(rows.len(),264);
    let mut input=BattlerInput::default();let mut cursor=0;
    for row in rows {
        if row[3]==0 {input=BattlerInput::default();cursor=0;}
        let tick=input.tick(Course::Matchups,row[1] as usize,false,cursor);cursor=tick.cursor;
        assert_eq!([input.action_idx as u64,input.move_idx as u64,input.timer as u64,u64::from(cursor),tick.answer.map_or(u64::MAX,u64::from),u64::from(tick.select_sound)],row[4..],"{row:?}");
    }
    let native=include_bytes!("../../../../../assets/recreation-teachy-tv/oracle/battle-001/action-retail-rows.bin");
    assert_eq!(native.len(),ACTION_NATIVE.len()*8);
    for (i,row) in ACTION_NATIVE.iter().enumerate() {
        assert_eq!(&row.cursor[..],&native[i*8..i*8+2]);
        assert_eq!(&row.delay[..],&native[i*8+4..i*8+6]);
    }
}

fn command(native:u64,string:u64)->Option<Command> {
    Some(match native {18=>Command::ChooseAction,20=>Command::ChooseMove,21=>Command::OpenBag,22=>Command::ChoosePokemon,55=>Command::End,
        16=>match string {4=>Command::UsedMove,13=>Command::GainedExp,107=>Command::FastAsleep,_=>return None},_=>return None})
}

#[test]
fn teachy_pokedude88_native_c_ordered_voiceover_gate_cases() {
    let rows=rows("gate.csv");assert_eq!(rows.len(),88);
    for row in rows {
        let mut owner=Pokedude::new(Course::from_id(row[0] as u8).unwrap());owner.message_no=row[1] as usize;
        let voice=command(row[2],row[4]).and_then(|command|owner.gate(command,row[3] as usize));
        assert_eq!(voice.is_some(),row[5]!=0,"{row:?}");
        assert_eq!(owner.message_no as u64,row[6],"{row:?}");
        assert_eq!(voice.map_or(0,|(_,healthbox)|if healthbox {2}else{1}),row[7],"{row:?}");
    }
}

#[test]
fn teachy_pokedude36_native_c_fixed_party_rows_and_personality_rng() {
    let dex=Pokedex::shared();let rows=rows("party.csv");assert_eq!(rows.len(),36);
    for row in rows {
        let mut rng=EncounterRng::from_native_state(row[1] as u32);
        let (party,enemy)=parties(dex,Course::from_id(row[0] as u8).unwrap(),&mut rng,0x71ca8e4d);
        let mon=if row[2]==0 {&party[row[3] as usize]}else{&enemy};
        assert_eq!(dex.native_species_id(&mon.species),Some(row[4] as u16));
        assert_eq!(u64::from(mon.level),row[5]);assert_eq!(mon.ivs,[row[6] as u8;6]);
        assert_eq!(u64::from(mon.nature),row[7]);assert_eq!(mon.female,Some(false));assert_eq!(row[8],0);
        assert_eq!(u64::from(mon.personality),row[9]);assert_eq!(mon.ot_id,0x71ca8e4d);
        for slot in 0..4 {assert_eq!(mon.moves.get(slot).map(|m|m.0.as_str()),(row[10+slot]!=0).then(||dex.move_by_id(row[10+slot] as u32).unwrap().name.as_str()));}
        assert_eq!(u64::from(rng.state()),row[14]);assert_eq!(rng.calls(),row[15]);
        assert_eq!(mon.hp,mon.max_hp);assert_eq!(mon.evs,[0;6]);
    }
}

#[test]
fn teachy_pokedude_healthbox_fade_preserves_native_palette_classes() {
    let idle=InputState::new();let mut voice=Voiceover::new("UhOhRattataPoisoned",true,false,1);
    for _ in 0..300 {let _=voice.tick(1,&idle);if voice.state==4 {break;}}
    assert_eq!(voice.state,4);
    assert_eq!(voice.coeff(false,false),8);assert_eq!(voice.coeff(true,false),8);
    assert_eq!(voice.coeff(true,true),0,"only the player healthbox's temporary palettes restore");
    assert!(voice.page.lines().join(" ").contains("RATTATA"));
    // No player input means the voiceover remains at the source A wait.
    for _ in 0..300 {assert!(!voice.tick(1,&idle).0);}
    assert_eq!(voice.state,4);
}

#[test]
fn teachy_pokedude192_native_c_voiceover_callback_predicate_cases() {
    let text=include_str!("../../../../../assets/recreation-teachy-tv/oracle/battle-001/voice.csv");
    assert_eq!(text.lines().count()-1,192);
    for line in text.lines().skip(1) {
        let fields:Vec<_>=line.split(',').collect();let n=|i:usize|fields[i].parse::<u8>().unwrap();
        let mut state=n(1);
        let effects=voice_callback(n(0)!=0,&mut state,n(2)!=0,n(3)==0,n(4)!=0,n(5)!=0);
        assert_eq!(state,n(6),"{line}");
        let mut fade=(0,0,0);
        let actual:Vec<u8>=effects.into_iter().map(|effect|match effect {
            VoiceEffect::LoadHealthbox=>1,VoiceEffect::SaveBg0=>2,VoiceEffect::ZeroBg0=>3,
            VoiceEffect::DrawFrame=>4,VoiceEffect::Print=>5,VoiceEffect::Select=>6,
            VoiceEffect::Victory=>7,VoiceEffect::RestoreBg0=>8,VoiceEffect::RemoveFrame=>9,
            VoiceEffect::FreeHealthbox=>10,VoiceEffect::Return=>11,
            VoiceEffect::Fade(mask,from,to)=>{fade=(mask,from,to);12},
        }).collect();
        let expected:Vec<u8>=fields[7].split('|').filter(|s|!s.is_empty()).map(|n|n.parse().unwrap()).collect();
        assert_eq!(actual,expected,"{line}");assert_eq!(fade,(n(8),n(9),n(10)),"{line}");
    }
}
