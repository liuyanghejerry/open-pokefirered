use super::*;

fn mv(id:u16,catalog:&serde_json::Value)->Move {
    let (_,v)=catalog["moves"].as_object().unwrap().iter().find(|(_,v)|v[0].as_u64()==Some(id as u64)).unwrap();
    Move {id,power:v[1].as_u64().unwrap()as u8,kind:v[2].as_u64().unwrap()as u8,
        effect:v[3].as_u64().unwrap()as u8,target:v[4].as_u64().unwrap()as u8}
}

#[test]
fn controller_typecalc_and_damage_match_executed_original_c() {
    let catalog:serde_json::Value=serde_json::from_str(include_str!("../../../assets/opponent_switch_native/catalog.json")).unwrap();
    let moves:Vec<Move>=(0..355).map(|i|mv(i,&catalog)).collect();
    let names:Vec<String>=serde_json::from_str(include_str!("../../../assets/opponent_switch_native/cases.json")).unwrap();
    let inputs=include_str!("../../../assets/opponent_switch_native/inputs.txt").lines().collect::<Vec<_>>();
    let outputs=include_str!("../../../assets/opponent_switch_native/trace.jsonl").lines().collect::<Vec<_>>();
    assert_eq!(inputs.len(),names.len());assert_eq!(outputs.len(),names.len());assert!(inputs.len()>3000);
    for (row,(input,output)) in inputs.into_iter().zip(outputs).enumerate() {
        let values:Vec<u32>=input.split_whitespace().map(|x|x.parse().unwrap()).collect();let mut it=values.into_iter();let mut read=||it.next().unwrap();
        let mode=read();let random=read()as u16;let mut s=State::default();
        s.active=read()as u8;s.absent=read()as u8;s.battlers_count=read()as u8;s.battle_type=read();s.target=read()as u8;
        s.weather=read()as u16;s.badges=read()as u8;s.current_move=moves[read()as usize];s.hitmarker=read();
        s.damage=read()as i32;s.move_power=read()as u16;s.dynamic_power=read()as u16;s.dynamic_type=read()as u8;
        s.damage_multiplier=read()as u8;s.critical_multiplier=read()as u8;s.result_flags=read()as u8;s.last_ability=read()as u8;
        for x in &mut s.positions {*x=read()as u8;}for x in &mut s.party_indexes {*x=read()as u8;}
        for x in &mut s.pending {*x=read()as u8;}for x in &mut s.ai_choice {*x=read()as u8;}for x in &mut s.side_status {*x=read()as u16;}
        for p in &mut s.party {p.species=read()as u16;p.hp=read()as u16;p.types=[read()as u8,read()as u8];for m in &mut p.moves {*m=moves[read()as usize];}}
        for b in &mut s.battlers {
            b.species=read()as u16;b.types=[read()as u8,read()as u8];b.ability=read()as u8;b.hold_effect=read()as u8;b.hold_param=read()as u8;
            b.level=read()as u8;b.hp=read()as u16;b.max_hp=read()as u16;
            for x in &mut b.stats {*x=read()as u16;}for x in &mut b.stages {*x=read()as u8;}
            b.status1=read();b.status2=read();b.status3=read();b.flash_fire=read()!=0;b.helping_hand=read()!=0;
        }
        let argument=read()as usize;let defender=read()as usize;assert!(it.next().is_none());
        let mut draws=0;let mut rng=||{draws+=1;random};
        let chosen=match mode {
            0=>i32::from(s.choose(&mut rng)),1=>i32::from(s.suitable(&mut rng)),
            2=>i32::from(s.type_calc(moves[argument],s.active as usize,defender)),
            3=>{s.damage=s.base_damage(s.active as usize,defender);-1},
            4=>{s.ai_damage(s.active as usize,defender);-1},_=>panic!("mode"),
        };
        let actual=serde_json::json!({"chosen":chosen,"completed":usize::from(mode==0),"draws":draws,
            "damage":s.damage,"move_power":s.move_power,"dynamic_power":s.dynamic_power,"dynamic_type":s.dynamic_type,
            "damage_multiplier":s.damage_multiplier,"critical_multiplier":s.critical_multiplier,"result_flags":s.result_flags,
            "last_ability":s.last_ability,"pending":s.pending,"ai_choice":s.ai_choice});
        let expected:serde_json::Value=serde_json::from_str(output).unwrap();
        assert_eq!(actual,expected,"original C row {row}: {}",names[row]);
    }
}
