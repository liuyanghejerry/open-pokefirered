use std::{collections::BTreeMap,sync::OnceLock};
/// Source assembly metadata for ordinary successful move paths.
pub(crate) fn flags(effect:&str)->(bool,bool,bool) {
    static DATA:OnceLock<BTreeMap<String,(bool,bool,bool)>>=OnceLock::new();
    DATA.get_or_init(||serde_json::from_str(include_str!("../../../assets/single_effect_metadata.json")).expect("effect metadata"))
        .get(effect).copied().unwrap_or((false,false,false))
}

/// Cmd_seteffectwithchance: roll first, then effect/no-effect guards.
pub(crate) fn decision(percent:u32,certain:bool,has_effect:bool,no_effect:bool,mut random:impl FnMut()->u32)->(bool,bool) {
    if certain&&!no_effect {return (true,true);}
    let passed=random()%100<=percent;
    let apply=passed&&has_effect&&!no_effect;
    (apply,apply&&percent>=100)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_secondary_chance_dispatch_matches_original_c_all_boundaries_and_draws() {
        let mut count=0;
        for line in include_str!("../tests/fixtures/secondary_chance_original.csv").lines() {
            let r:Vec<u32>=line.split(',').map(|n|n.parse().unwrap()).collect();
            let mut draws=0;
            let result=decision(r[0]*if r[1]!=0 {2}else{1},r[2]!=0,r[4]!=0,r[3]!=0,||{draws+=1;r[5]});
            assert_eq!((result.0,result.1,draws),(r[6]!=0,r[7]!=0,r[8]),"{line}");
            assert_eq!((r[9],r[10]),(0,0));count+=1;
        }
        assert_eq!(count,6400);
        assert_eq!(flags("EFFECT_HIT"),(true,false,false));
        assert_eq!(flags("EFFECT_ABSORB"),(false,false,false));
        assert_eq!(flags("EFFECT_RECOIL"),(true,true,true));
    }
}
