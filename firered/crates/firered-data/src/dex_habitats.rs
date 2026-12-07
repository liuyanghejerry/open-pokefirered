//! Instance-owned habitat pages, retaining native page identities.
use std::sync::{Arc,OnceLock};
#[derive(Clone)]
pub struct DexHabitats { pages:Option<Vec<Vec<Vec<String>>>> }
impl DexHabitats {
    fn clone_native_pages()->Vec<Vec<Vec<String>>>{
        crate::dex_categories_gen::DEX_CATEGORY_PAGES.iter().map(|pages|pages.iter().map(|page|page.iter().map(|s|s.to_string()).collect()).collect()).collect()
    }
    pub fn native()->Arc<Self>{
        static DATA:OnceLock<Arc<DexHabitats>>=OnceLock::new();
        DATA.get_or_init(||Arc::new(Self{pages:None})).clone()
    }
    pub fn shared()->Arc<Self>{
        static DATA:OnceLock<Arc<DexHabitats>>=OnceLock::new();
        DATA.get_or_init(||Arc::new(Self::from_species_metadata(include_str!("../../../assets/editor/species.json")).expect("Studio habitats must be validated"))).clone()
    }
    pub fn from_species_metadata(raw:&str)->Result<Self,String>{
        if raw.trim() == r#"{"version":1,"species":{}}"# {
            return Ok(Self{pages:None});
        }
        #[derive(serde::Deserialize)] struct Metadata {#[serde(default)] species:std::collections::BTreeMap<String,Entry>}
        #[derive(serde::Deserialize)] struct Entry {#[serde(default)] studio_retired:bool,#[serde(default)] habitat:Option<usize>,#[serde(default)] graphics_source:Option<String>}
        let metadata:Metadata=serde_json::from_str(raw).map_err(|e|e.to_string())?;
        let mut result=(*Self::native()).clone();
        for(name,entry)in metadata.species{
            if entry.studio_retired{continue;}
            let category=entry.habitat.or_else(||Self::default_category(&name,entry.graphics_source.as_deref().unwrap_or(&name)));
            if let Some(category)=category{result.assign(&name,category)?;}
        }
        Ok(result)
    }
    pub fn default_category(species:&str,graphics_source:&str)->Option<usize>{
        let native=Self::native();native.locate(species).or_else(||native.locate(graphics_source)).map(|(c,_,_)|c)
    }
    pub fn locate(&self,species:&str)->Option<(usize,usize,usize)>{
        match &self.pages {
            Some(pages)=>pages.iter().enumerate().find_map(|(c,pages)|pages.iter().enumerate().find_map(|(p,mons)|mons.iter().position(|name|name==species).map(|slot|(c,p,slot)))),
            None=>crate::dex_categories_gen::DEX_CATEGORY_PAGES.iter().enumerate().find_map(|(c,pages)|pages.iter().enumerate().find_map(|(p,mons)|mons.iter().position(|name|*name==species).map(|slot|(c,p,slot)))),
        }
    }
    pub fn assign(&mut self,species:&str,category:usize)->Result<(),String>{
        let all_pages = self.pages.get_or_insert_with(Self::clone_native_pages);
        if category>=all_pages.len(){return Err("Unknown habitat".into());}
        if all_pages[category].iter().any(|page|page.iter().any(|s|s==species)){return Ok(());}
        for pages in &mut *all_pages{for page in pages{page.retain(|s|s!=species);}}
        // Do not renumber existing pages: active cursors and registration refer to them.
        let pages=&mut all_pages[category];
        if let Some(page)=pages.last_mut().filter(|page|page.len()<4){page.push(species.into());}
        else{pages.push(vec![species.into()]);}Ok(())
    }
    pub fn slots(&self,category:usize,page:usize,seen:&[String],caught:&[String])->Vec<(String,bool)>{
        match &self.pages {
            Some(pages)=>pages.get(category).and_then(|p|p.get(page)).into_iter().flatten().filter(|s|seen.contains(s)).map(|s|(s.clone(),caught.contains(s))).collect(),
            None=>crate::dex_categories_gen::DEX_CATEGORY_PAGES.get(category).and_then(|p|p.get(page)).into_iter().copied().flatten().filter(|s|seen.iter().any(|x|x==*s)).map(|s|((*s).to_string(),caught.iter().any(|x|x==*s))).collect(),
        }
    }
    pub fn page_unlocked(&self,category:usize,page:usize,seen:impl Fn(&str)->bool)->bool{
        match &self.pages {
            Some(pages)=>pages.get(category).and_then(|p|p.get(page)).is_some_and(|p|p.iter().any(|s|seen(s))),
            None=>crate::dex_categories_gen::DEX_CATEGORY_PAGES.get(category).and_then(|p|p.get(page)).is_some_and(|p|p.iter().any(|s|seen(s))),
        }
    }
    pub fn unlocked_pages(&self,category:usize,seen:impl Fn(&str)->bool)->Vec<usize>{
        let len = match &self.pages {
            Some(pages)=>pages.get(category).map(Vec::len).unwrap_or(0),
            None=>crate::dex_categories_gen::DEX_CATEGORY_PAGES.get(category).map(|p|p.len()).unwrap_or(0),
        };
        (0..len).filter(|p|self.page_unlocked(category,*p,&seen)).collect()
    }
    pub fn renderable_page(&self,category:usize,page:usize,seen:impl Fn(&str)->bool)->usize{
        self.unlocked_pages(category,seen).into_iter().filter(|p|*p<=page).count()
    }
    pub fn is_unlocked(&self,category:usize,seen:impl Fn(&str)->bool)->bool{!self.unlocked_pages(category,seen).is_empty()}
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn saved_metadata_categories_defaults_and_retirement(){
        let native=DexHabitats::native();let old=native.locate("PIDGEY").unwrap().0;
        let saved=DexHabitats::from_species_metadata(r#"{"species":{"PIDGEY":{"habitat":8},"STUDIO_TEST":{"habitat":3,"graphics_source":"PIDGEY"},"STUDIO_DEFAULT":{"habitat":null,"graphics_source":"PIDGEY"},"STUDIO_DELETED":{"habitat":0,"studio_retired":true}}}"#).unwrap();
        assert_eq!(saved.locate("PIDGEY").unwrap().0,8);assert_eq!(saved.locate("STUDIO_TEST").unwrap().0,3);assert_eq!(saved.locate("STUDIO_DEFAULT").unwrap().0,old);assert!(saved.locate("STUDIO_DELETED").is_none());assert_eq!(native.locate("PIDGEY").unwrap().0,old);
        let reset=DexHabitats::from_species_metadata(r#"{"species":{"PIDGEY":{"habitat":null,"graphics_source":"MAGIKARP"}}}"#).unwrap();assert_eq!(reset.locate("PIDGEY").unwrap().0,old);
        assert!(DexHabitats::from_species_metadata(r#"{"species":{"BAD":{"habitat":9}}}"#).is_err());
        assert!(DexHabitats::from_species_metadata(r#"{"species":{"BAD":{"habitat":true}}}"#).is_err());
    }
    #[test]fn native_pages_match_generated_unlocks(){
        let db=DexHabitats::native();
        for species in crate::Pokedex::shared().species_names(){let seen=|s:&str|s==species;
            for c in 0..9{assert_eq!(db.unlocked_pages(c,seen),crate::dex_categories_gen::unlocked_pages(c,seen));assert_eq!(db.is_unlocked(c,seen),crate::dex_categories_gen::is_unlocked(c,seen));}
        }
    }
    #[test]fn assignments_preserve_page_ids_discovery_and_snapshots(){
        let original=DexHabitats::shared();let mut draft=original.clone();let old=original.unlocked_pages(0,|s|s=="PIDGEY");
        Arc::make_mut(&mut draft).assign("STUDIO_BIRD",0).unwrap();let seen=vec!["STUDIO_BIRD".into()];let pages=draft.unlocked_pages(0,|s|seen.iter().any(|x|x==s));assert_eq!(pages.len(),1);
        assert_eq!(draft.slots(0,pages[0],&seen,&[]),vec![("STUDIO_BIRD".into(),false)]);
        assert!(original.unlocked_pages(0,|s|s=="STUDIO_BIRD").is_empty());assert_eq!(draft.unlocked_pages(0,|s|s=="PIDGEY"),old);
        Arc::make_mut(&mut draft).assign("STUDIO_BIRD",1).unwrap();assert!(draft.unlocked_pages(0,|s|s=="STUDIO_BIRD").is_empty());
        let p=draft.unlocked_pages(1,|s|s=="STUDIO_BIRD")[0];assert_eq!(draft.slots(1,p,&seen,&seen),vec![("STUDIO_BIRD".into(),true)]);
        assert!(Arc::make_mut(&mut draft).assign("STUDIO_BIRD",9).is_err());assert_eq!(draft.renderable_page(1,p,|s|s=="STUDIO_BIRD"),1);
    }
}
