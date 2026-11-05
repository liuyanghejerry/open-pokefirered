use super::*;

fn mix(hash:&mut u64,value:u64) {
    for byte in value.to_le_bytes() {*hash^=u64::from(byte);*hash=hash.wrapping_mul(1099511628211);}
}
#[test]
fn sacred_ash_callbacks_hp_and_effect_order_match_original_c_all_party_masks() {
    let cases:serde_json::Value=serde_json::from_str(include_str!("../../../assets/sacred_ash_native/cases.json")).unwrap();
    assert_eq!(cases.as_array().unwrap().len(),762);
    let mut total_frames=0;
    for (id,case) in cases.as_array().unwrap().iter().enumerate() {
        let input:Vec<usize>=serde_json::from_value(case["input"].clone()).unwrap();
        let [count,mask,pattern,waiting]:[usize;4]=input.try_into().unwrap();
        let maxes=[[1,2,3,4,5,6],[1,41,97,100,256,714],[0,1,1,0,1,1]][pattern];
        let mut party=std::array::from_fn(|i|Member{present:i<count,
            hp:if i<count&&mask&(1<<i)==0 {maxes[i]}else{0},max_hp:maxes[i],status:i%2!=0});
        let mut ash=Ash::from_members(&party);
        assert_eq!(u64::from(ash.slot),case["initial"].as_u64().unwrap(),"case {id}");
        let(mut wait,mut consumed,mut recorded)=(0u64,0u64,255u64);
        let mut hash=14695981039346656037u64;let mut frames=0;
        loop {
            let effects=ash.step(&party,waiting!=0&&frames<3,wait>0);
            let mut event_hash=14695981039346656037u64;
            for effect in effects {
                for value in effect.wire(){mix(&mut event_hash,value);}
                match effect {
                    Effect::Hp(slot,hp)=>party[usize::from(slot)].hp=hp,
                    Effect::Print(_,_)=>wait=if waiting!=0{3}else{0},
                    Effect::Consume=>consumed+=1,
                    Effect::Record(slot)=>recorded=slot.into(),_=>{},
                }
            }
            let values=[ash.phase as u64,ash.slot.into(),ash.used.into(),ash.had_effect.into(),
                ash.last.into(),ash.first.unwrap_or(255).into(),ash.visual.into(),ash.hp.into(),
                ash.max_hp.into(),ash.start_hp.into(),ash.left.into(),wait,consumed,recorded];
            for value in values {mix(&mut hash,value);}
            for member in party {mix(&mut hash,member.hp.into());}
            mix(&mut hash,event_hash);wait=wait.saturating_sub(1);frames+=1;
            if ash.phase==Phase::Done {break;}
            assert!(frames<10000,"case {id}");
        }
        assert_eq!(hash,case["hash"].as_u64().unwrap(),"case {id}: {}",case["input"]);
        assert_eq!(frames,case["frames"].as_u64().unwrap(),"case {id}");
        assert_eq!(consumed,case["consumed"].as_u64().unwrap(),"case {id}");
        assert_eq!(recorded,case["recorded"].as_u64().unwrap(),"case {id}");
        total_frames+=frames;
    }
    assert_eq!(total_frames,111057);
}

#[test]
fn sacred_ash_compatibility_effect_preserves_status_pp_friendship_and_healthy_members() {
    let dex=firered_data::Pokedex::shared();
    let mut fainted=firered_data::Mon::new(&dex,"RATTATA",15,&["TACKLE"]);
    fainted.hp=0;fainted.status=Some(firered_data::StatusCondition::Poison);
    fainted.moves[0].1=3;fainted.friendship=37;
    let mut healthy=fainted.clone();healthy.hp=1;
    let mut expected=fainted.clone();expected.hp=expected.max_hp;
    let mut party=vec![healthy.clone(),fainted];
    assert!(matches!(crate::bag_use::apply_sacred_ash(&mut party),ItemApplyOutcome::Used{consume:true,..}));
    assert_eq!(party,vec![healthy,expected]);
    let before=party.clone();
    assert!(matches!(crate::bag_use::apply_sacred_ash(&mut party),ItemApplyOutcome::NoEffect{..}));
    assert_eq!(party,before);
}
