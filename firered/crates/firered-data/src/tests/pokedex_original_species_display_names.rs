//! Independent expected names come from the original 412-row gSpeciesNames
//! table, fully matched (including padding) at one qualified ROM offset.
use super::*;
#[derive(serde::Deserialize)]
struct OriginalName {native_id:u16,species:String,display:String,encoded:Vec<u8>}
fn originals()->Vec<OriginalName> {serde_json::from_str(include_str!("../../../../../assets/recreation-navel-rock/drafts/species-display-names-next-001/normal-386.json")).unwrap()}

#[test]
fn all_386_normal_default_names_and_encoded_bytes_match_the_original_species_table() {
    let dex=Pokedex::shared();let original=originals();assert_eq!(original.len(),386);
    let expected:std::collections::BTreeSet<_>=original.iter().map(|r|r.species.clone()).collect();
    let actual:std::collections::BTreeSet<_>=dex.species_names().into_iter().filter(|name|name!="NONE").collect();
    assert_eq!(actual,expected,"original normal species domain; no alias changes canonical keys");
    for row in original {
        assert_eq!(dex.native_species_id(&row.species),Some(row.native_id),"{} canonical ID",row.species);
        assert_eq!(species_display_name(&row.species),row.display,"{} default display",row.species);
        let mon=Mon::new(dex,&row.species,10,&["TACKLE"]);
        assert!(mon.nickname.is_empty());assert_eq!(mon.species,row.species);
        let before=serde_json::to_value(&mon).unwrap();
        assert_eq!(mon.display_name(),row.display,"{} Mon nickname fallback",row.species);
        assert_eq!(crate::quest_log::text::encode_name(mon.display_name()),row.encoded,
            "{} original complete encoded name and EOS",row.species);
        assert_eq!(serde_json::to_value(&mon).unwrap(),before,"display cannot rewrite canonical save identity");
    }
}
#[test]
fn custom_nicknames_and_egg_bad_egg_priority_remain_exact() {
    for species in ["FARFETCHD","MR_MIME","HO_OH","NIDORAN_F","NIDORAN_M","PIKACHU"] {
        let mut mon=Mon::new(Pokedex::shared(),species,10,&["TACKLE"]);
        for nickname in ["Sparky","HO_OH","MR_MIME","FARFETCHD","é♂♀-'_"] {
            mon.nickname=nickname.into();mon.is_egg=false;mon.is_bad_egg=false;
            assert_eq!(mon.display_name(),nickname,"custom nicknames are never species-key aliases");
            mon.is_egg=true;assert_eq!(mon.display_name(),"EGG");
            mon.is_bad_egg=true;assert_eq!(mon.display_name(),"Bad EGG");
            mon.is_egg=false;assert_eq!(mon.display_name(),"Bad EGG");
            assert_eq!(mon.nickname,nickname,"display preserves raw stored nickname");
            assert_eq!(mon.species,species);
        }
    }
}
#[test]
fn nonnormal_and_unknown_keys_keep_the_existing_boundary_behavior() {
    for key in ["NONE","OLD_UNOWN_B","OLD_UNOWN_Z","EGG","UNOWN_B","not-a-species",""] {
        assert_eq!(species_display_name(key),key,"this normal-name repair does not expand nonnormal policy");
    }
}
