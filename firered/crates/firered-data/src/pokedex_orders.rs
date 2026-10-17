//! The dex's own orders (M670): the table of contents' A TO Z / TYPE /
//! LIGHTEST / SMALLEST rows, which list the same rows as NUMERICAL MODE but
//! picked and sorted by a different key (`DexScreen_CountMonsInOrderedList` +
//! `DexScreen_InitListMenuForOrderedList`, src/pokedex_screen.c:1372-1470).

use crate::pokedex_orders_gen::{ORDER_ALPHABETICAL, ORDER_HEIGHT, ORDER_TYPE, ORDER_WEIGHT};

/// The four characteristic modes plus NUMERICAL MODE's own.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DexOrder {
    #[default]
    Numerical,
    AToZ,
    Type,
    Lightest,
    Smallest,
}

impl DexOrder {
    /// The header band's line: NUMERICAL MODE keeps `POKéMON LIST`
    /// (`gText_PokemonListNoColor`), the four characteristic lists print
    /// `gText_SearchNoColor` instead.
    pub fn header(&self) -> &'static str {
        match self {
            DexOrder::Numerical => "POKéMON LIST",
            _ => "SEARCH",
        }
    }

    /// Keep native ordering unchanged unless this scene overrides species data.
    pub fn species_with_catalog(&self,seen:&[String],caught:&[String],dex:&crate::Pokedex,entries:&crate::DexEntries)->Vec<String>{
        let mut list=self.species(seen,caught);let changed=dex.preview_species_names();
        if changed.is_empty()&&dex.preview_dex_entries().is_none(){return list;}
        let have=if *self==Self::AToZ{seen}else{caught};
        for name in changed{
            if crate::Pokedex::shared().species(&name).is_none()&&(*self==Self::Numerical||have.contains(&name))&&!list.contains(&name){list.push(name);}
        }
        list.retain(|name|dex.species(name).is_some());
        // A deterministic dex-number tie break avoids cursor drift across edits.
        list.sort_by_key(|name|dex.national_no(name));
        match self{
            Self::Numerical=>{},
            Self::AToZ=>list.sort_by(|a,b|dex.species_label(a).cmp(dex.species_label(b))),
            Self::Type=>list.sort_by_key(|name|dex.species(name).map(|s|s.types.clone()).unwrap_or_default()),
            Self::Lightest=>list.sort_by_key(|name|entries.get(name).map(|e|e.weight).unwrap_or(0)),
            Self::Smallest=>list.sort_by_key(|name|entries.get(name).map(|e|e.height).unwrap_or(0)),
        }list
    }

    /// The species a mode lists, in order.
    ///
    /// The lists differ in more than their order: A TO Z keeps every *seen*
    /// species (the numerical list shows all 151 whether seen or not), while
    /// TYPE, LIGHTEST and SMALLEST keep only the *caught* ones — the order
    /// tables themselves cover the whole national dex, so the Kanto limit
    /// (`max_n`) filters them first.
    pub fn species(&self, seen: &[String], caught: &[String]) -> Vec<String> {
        let mut list=match self {
            DexOrder::Numerical => kanto_species(),
            DexOrder::AToZ => filtered(&ORDER_ALPHABETICAL, seen),
            DexOrder::Type => filtered(&ORDER_TYPE, caught),
            DexOrder::Lightest => filtered(&ORDER_WEIGHT, caught),
            DexOrder::Smallest => filtered(&ORDER_HEIGHT, caught),
        };
        let custom=crate::studio_species::custom_names();
        if custom.is_empty() { return list; }
        let have=if *self==DexOrder::AToZ {seen} else {caught};
        list.extend(custom.into_iter().filter(|name| *self==DexOrder::Numerical || have.contains(name)));
        let dex=crate::Pokedex::shared();
        let entries=crate::pokedex_entries::DexEntries::load();
        match self {
            DexOrder::Numerical => list.sort_by_key(|n|dex.national_no(n)),
            DexOrder::AToZ => list.sort(),
            DexOrder::Type => list.sort_by_key(|n|dex.species(n).map(|s|s.types.clone()).unwrap_or_default()),
            DexOrder::Lightest => list.sort_by_key(|n|entries.get(n).map(|e|e.weight).unwrap_or(0)),
            DexOrder::Smallest => list.sort_by_key(|n|entries.get(n).map(|e|e.height).unwrap_or(0)),
        }
        list
    }
}

/// Kanto's 151 species names, in dex order (`species_names()`' own table,
/// whose first entry is the NONE dummy).
fn kanto_species() -> Vec<String> {
    crate::Pokedex::shared()
        .species_names()
        .iter()
        .skip(1)
        .take(151)
        .cloned()
        .collect()
}

/// Every species of `order` that is in `have`, keeping the table's own order
/// and dropping the national-dex entries past Kanto.
fn filtered(order: &[&str], have: &[String]) -> Vec<String> {
    order
        .iter()
        .filter(|name| have.iter().any(|h| h == *name))
        .map(|name| name.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_catalog_orders_include_new_species_and_preserve_discovery_rules(){
        let mut dex=crate::Pokedex::load();let mut entries=crate::DexEntries::load();
        for (name,label,height,weight) in [("STUDIO_Z","AAA",2,900),("STUDIO_A","ZZZ",90,1)]{
            let mut species=dex.species("PIDGEY").unwrap().clone();species.name=name.into();
            dex.apply_species_overrides([(species,crate::growth::SpeciesGrowth{growth_rate:"GROWTH_FAST".into(),learnset:vec![],evolutions:vec![],machines:vec![]})]);
            dex.set_species_display_name(name,Some(label.into())).unwrap();
            let mut entry=entries.get("PIDGEY").unwrap().clone();entry.height=height;entry.weight=weight;entries.apply_overrides([(name.into(),entry)]);
        }
        let seen=names(&["STUDIO_A","STUDIO_Z"]);let caught=names(&["STUDIO_A"]);
        let numerical=DexOrder::Numerical.species_with_catalog(&[],&[],&dex,&entries);assert_eq!(&numerical[numerical.len()-2..],names(&["STUDIO_Z","STUDIO_A"]));
        assert_eq!(DexOrder::AToZ.species_with_catalog(&seen,&[],&dex,&entries),names(&["STUDIO_Z","STUDIO_A"]));
        assert_eq!(DexOrder::Lightest.species_with_catalog(&seen,&caught,&dex,&entries),caught);
        assert_eq!(DexOrder::Lightest.species_with_catalog(&seen,&seen,&dex,&entries),names(&["STUDIO_A","STUDIO_Z"]));
        assert_eq!(DexOrder::Smallest.species_with_catalog(&seen,&seen,&dex,&entries),names(&["STUDIO_Z","STUDIO_A"]));
        assert_eq!(DexOrder::Type.species_with_catalog(&seen,&seen,&dex,&entries),names(&["STUDIO_Z","STUDIO_A"]));
        for mode in [DexOrder::Numerical,DexOrder::AToZ,DexOrder::Type,DexOrder::Smallest,DexOrder::Lightest]{assert_eq!(mode.species_with_catalog(&fixture(),&fixture(),crate::Pokedex::shared(),&entries),mode.species(&fixture(),&fixture()));}
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    /// The reference fixture's ten species (1, 2, 3, 10, 13, 16, 19, 21, 29,
    /// 32), the same one the dex screens' own oracle scenes use.
    fn fixture() -> Vec<String> {
        names(&[
            "BULBASAUR",
            "IVYSAUR",
            "VENUSAUR",
            "CATERPIE",
            "WEEDLE",
            "PIDGEY",
            "RATTATA",
            "SPEAROW",
            "NIDORAN_F",
            "NIDORAN_M",
        ])
    }

    #[test]
    fn numerical_lists_every_kanto_species() {
        let rows = DexOrder::Numerical.species(&fixture(), &fixture());
        assert_eq!(rows.len(), 151);
        assert_eq!(rows[0], "BULBASAUR");
        assert_eq!(rows[150], "MEW");
    }

    #[test]
    fn a_to_z_keeps_the_seen_and_sorts_by_name() {
        let rows = DexOrder::AToZ.species(&fixture(), &fixture());
        assert_eq!(
            rows,
            names(&[
                "BULBASAUR", "CATERPIE", "IVYSAUR", "NIDORAN_F", "NIDORAN_M", "PIDGEY",
                "RATTATA", "SPEAROW", "VENUSAUR", "WEEDLE",
            ])
        );
        // Only the seen ones: an empty flag list has nothing to show.
        assert!(DexOrder::AToZ.species(&[], &[]).is_empty());
    }

    #[test]
    fn the_characteristic_orders_keep_only_the_caught() {
        // The tables' own order for the fixture (their ties are the ROM's
        // own, not a re-sort): by weight PIDGEY first, then SPEAROW; by
        // height WEEDLE, then CATERPIE.
        let light = DexOrder::Lightest.species(&fixture(), &fixture());
        assert_eq!(&light[..3], &names(&["PIDGEY", "SPEAROW", "CATERPIE"])[..]);
        let small = DexOrder::Smallest.species(&fixture(), &fixture());
        assert_eq!(&small[..3], &names(&["WEEDLE", "CATERPIE", "SPEAROW"])[..]);
        // Seen but not caught: nothing to list.
        assert!(DexOrder::Lightest.species(&fixture(), &[]).is_empty());
        // …while A TO Z still lists them.
        assert_eq!(DexOrder::AToZ.species(&fixture(), &[]).len(), 10);
    }

    #[test]
    fn the_header_differs_between_the_modes() {
        assert_eq!(DexOrder::Numerical.header(), "POKéMON LIST");
        for order in [
            DexOrder::AToZ,
            DexOrder::Type,
            DexOrder::Lightest,
            DexOrder::Smallest,
        ] {
            assert_eq!(order.header(), "SEARCH", "{order:?}");
        }
    }
}
