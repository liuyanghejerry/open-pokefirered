//! Register as a growth.rs test child; expected is an independent primary
//! FIRERED row dump qualified against all412 original ROM pointer records.
use super::*;
#[test]
fn all412_native_firered_learnsets_keep_exact_source_order_and_version_branches(){
    let expected:std::collections::BTreeMap<String,Vec<(u8,String)>>=serde_json::from_str(include_str!("../../../../../assets/recreation-battle-pp/drafts/move-end-owner-next-004/learnset-data-candidate-001/source-learnsets.json")).unwrap();
    assert_eq!(expected.len(),412);
    let growth=Growth::shared();
    for(species,rows)in expected{
        assert_eq!(growth.learnsets.get(&species),Some(&rows),"original FIRERED species {species}");
    }
}
#[test]
fn original_dugtrio_and_attack_deoxys_rows_reach_actual_initial_movesets(){
    let growth=Growth::shared();
    assert_eq!(growth.moves_at_level("DUGTRIO",1),vec!["TRI_ATTACK","SCRATCH","SAND_ATTACK","GROWL"]);
    // These come from FireRed's original Attack-forme branch. Source rows,
    // initial moveset construction and exact duplicate semantics stay active.
    assert_eq!(growth.initial_moveset_at_level("DEOXYS",20),vec!["NIGHT_SHADE","TELEPORT","TAUNT","PURSUIT"]);
    assert_eq!(growth.initial_moveset_at_level("DEOXYS",50),vec!["COSMIC_POWER","ZAP_CANNON","PSYCHO_BOOST","HYPER_BEAM"]);
}
