//! Editor-authored PCM cries, exposed through the same WAV playback path as native cries.
use std::{collections::BTreeMap, sync::OnceLock};
use crate::cries::Cry;
#[derive(serde::Deserialize)]
struct Entry {
    kind: String, rate: u32, samples: Vec<i16>,
    #[serde(default = "mono")] channels: u16,
    #[serde(default)] loop_start: u32,
    #[serde(default)] loop_end: u32,
    #[serde(default = "full_volume")] volume: u8,
}
fn mono() -> u16 {1}
fn full_volume() -> u8 {127}
#[derive(serde::Deserialize)]
struct Document { audio: BTreeMap<String,Entry> }
fn wav(rate: u32, samples: &[i16]) -> Vec<u8> { wav_channels(rate,samples,1) }
fn wav_channels(rate: u32, samples: &[i16], channels: u16) -> Vec<u8> {
    let size=(samples.len()*2) as u32;
    let mut out=Vec::with_capacity(size as usize+44);
    out.extend_from_slice(b"RIFF");out.extend_from_slice(&(36+size).to_le_bytes());out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());out.extend_from_slice(&1u16.to_le_bytes());out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());out.extend_from_slice(&(rate*2*u32::from(channels)).to_le_bytes());out.extend_from_slice(&(2*channels).to_le_bytes());out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");out.extend_from_slice(&size.to_le_bytes());
    for sample in samples {out.extend_from_slice(&sample.to_le_bytes());}
    out
}
pub fn cries() -> &'static [Cry] {
    let raw = include_str!("../../../assets/editor/audio.json");
    if raw.trim() == "{\"version\":1,\"audio\":{},\"sounds\":[]}" {
        return &[];
    }
    static DATA: OnceLock<Vec<Cry>>=OnceLock::new();
    DATA.get_or_init(||{
        let doc:Document=serde_json::from_str(raw).expect("Studio audio metadata");
        assert!(doc.audio.len()<=32767,"Studio cry IDs exhausted");
        doc.audio.into_iter().filter(|(_,e)|e.kind=="cry").enumerate().map(|(i,(name,entry))|{
            let bytes=wav(entry.rate,&entry.samples);
            Cry{species:Box::leak(name.into_boxed_str()),cry_id:0x8000u16.checked_add(i as u16).expect("Studio cry IDs"),rate:entry.rate,frames:entry.samples.len() as u32,bytes:bytes.len() as u32,wav:Box::leak(bytes.into_boxed_slice())}
        }).collect()
    })
}
#[cfg(test)]
mod tests {
    #[test]
    fn pcm_wav_preserves_signed_samples_and_rate() {
        let data=super::wav(22050,&[-32768,0,32767]);
        assert_eq!(&data[..4],b"RIFF");assert_eq!(u32::from_le_bytes(data[24..28].try_into().unwrap()),22050);
        assert_eq!(&data[44..],&[0,128,0,0,255,127]);assert_eq!(data.len(),50);
    }
}

struct Sound { song: crate::sfx::SongName, wav: &'static [u8], rate:u32, music: Option<crate::sfx::MusicLoop> }
fn sounds() -> &'static [Sound] {
    let raw = include_str!("../../../assets/editor/audio.json");
    if raw.trim() == "{\"version\":1,\"audio\":{},\"sounds\":[]}" {
        return &[];
    }
    static DATA:OnceLock<Vec<Sound>>=OnceLock::new();
    DATA.get_or_init(||{
        let doc:Document=serde_json::from_str(raw).expect("Studio audio metadata");
        doc.audio.into_iter().filter(|(_,e)|e.kind=="sfx" || e.kind=="bgm").enumerate().map(|(i,(name,e))|{
            let name:&'static str=Box::leak(name.into_boxed_str());
            let id=0x4000u16.checked_add(u16::try_from(i).expect("Studio sound IDs")).expect("Studio sound IDs");
            let is_music=e.kind=="bgm";
            let channels=if is_music {e.channels} else {1};
            let end=if is_music {e.loop_end as usize*channels as usize} else {e.samples.len()};
            assert!(end>0 && end<=e.samples.len(),"Studio audio loop end");
            let bytes=Box::leak(wav_channels(e.rate,&e.samples[..end],channels).into_boxed_slice());
            let frames=(end/channels as usize) as u32;
            let music=is_music.then(||crate::sfx::MusicLoop{
                label:name.into(),file:name.into(),name:name.into(),id,rate:e.rate,bits:16,channels,frames,
                seconds:frames as f32/e.rate as f32,loop_start_tick:0,loop_end_tick:0,
                loop_seconds:(frames-e.loop_start) as f32/e.rate as f32,loop_start_frame:e.loop_start,
                loop_frames:frames-e.loop_start,tracks:channels as u32,notes:0,voicegroup:0,
                volume:e.volume,bytes:bytes.len() as u32,
            });
            Sound{song:crate::sfx::SongName{id,name,label:name,rs_name:name,player:if is_music {0} else {1},priority:5,volume:if is_music {e.volume} else {127},reverb:0,voicegroup:0,frames:((frames as u64*60).div_ceil(e.rate as u64)).max(1) as u32},wav:bytes,rate:e.rate,music}
        }).collect()
    })
}
pub fn song(id:u16)->Option<&'static crate::sfx::SongName>{sounds().iter().find(|s|s.song.id==id).map(|s|&s.song)}
pub fn song_named(name:&str)->Option<&'static crate::sfx::SongName>{sounds().iter().find(|s|s.song.name==name).map(|s|&s.song)}
pub fn sound_wav(label:&str)->Option<&'static [u8]>{sounds().iter().find(|s|s.song.label==label).map(|s|s.wav)}
pub fn sound_rate(id:u16)->Option<u32>{sounds().iter().find(|s|s.song.id==id).map(|s|s.rate)}

pub fn music(id:u16)->Option<&'static crate::sfx::MusicLoop>{sounds().iter().find(|s|s.song.id==id).and_then(|s|s.music.as_ref())}
pub fn music_named(name:&str)->Option<&'static crate::sfx::MusicLoop>{sounds().iter().find(|s|s.song.label==name).and_then(|s|s.music.as_ref())}


/// PCM cries owned by one Studio preview. No leaked strings or sample buffers,
/// and no insertion into the process-wide compiled sound table.
#[derive(Debug)]
pub struct PreviewCry {
    name:String,
    id:u16,
    rate:u32,
    frames:u32,
    wav:Vec<u8>,
    cache_key:String,
}
impl PreviewCry {
    pub fn view(&self)->crate::cries::CryView<'_>{
        crate::cries::CryView{species:&self.name,cry_id:self.id,rate:self.rate,frames:self.frames,wav:&self.wav,cache_key:Some(&self.cache_key)}
    }
}
#[derive(Debug,Default)]
pub struct PreviewCries {
    entries:BTreeMap<String,PreviewCry>,
    ids:BTreeMap<u16,String>,
}
impl PreviewCries {
    pub fn from_json(raw:&str)->Result<Self,String>{
        if raw.len()>16*1024*1024{return Err("叫声草稿数据过大".into());}
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Draft {name:String,kind:String,rate:u32,samples:Vec<i16>}
        let values:BTreeMap<String,Draft>=serde_json::from_str(raw).map_err(|e|e.to_string())?;
        if values.len()>128{return Err("叫声草稿最多128项".into());}
        for(id,entry)in &values{
            let suffix=id.strip_prefix("AUDIO_").ok_or("叫声需要AUDIO_标识")?;
            if suffix.is_empty()||suffix.len()>64||!suffix.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()||b==b'_')||entry.kind!="cry"||entry.name.is_empty()||entry.name.chars().count()>120||!(8000..=48000).contains(&entry.rate)||entry.samples.is_empty()||entry.samples.len()>entry.rate as usize*10{
                return Err(format!("叫声草稿参数无效：{id}"));
            }
        }
        // Replaying two catalogs may allocate equal local numeric IDs, but the
        // output buffers must have different identities to prevent stale audio.
        static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
        let generation=NEXT.fetch_update(std::sync::atomic::Ordering::Relaxed,std::sync::atomic::Ordering::Relaxed,|n|n.checked_add(1)).map_err(|_|"叫声预览标识耗尽")?;
        let mut result=Self::default();let mut next=0xfffeu16;
        for(name,entry)in values{
            while crate::cries::cry_of_id(next).is_some(){next=next.checked_sub(1).ok_or("叫声预览编号耗尽")?;}
            let id=next;next=next.checked_sub(1).ok_or("叫声预览编号耗尽")?;
            let value=PreviewCry{name:name.clone(),id,rate:entry.rate,frames:entry.samples.len() as u32,wav:wav(entry.rate,&entry.samples),cache_key:format!("preview-cry:{generation}:{id}")};
            result.ids.insert(id,name.clone());result.entries.insert(name,value);
        }
        Ok(result)
    }
    pub fn get(&self,name:&str)->Option<&PreviewCry>{self.entries.get(name)}
    pub fn get_by_id(&self,id:u16)->Option<&PreviewCry>{self.ids.get(&id).and_then(|name|self.entries.get(name))}
    pub fn clip(&self,name:&str)->Option<crate::cries::CryView<'_>>{
        self.get(name).map(PreviewCry::view).or_else(||crate::cries::cry(name).map(Cry::view))
    }
    pub fn clip_by_id(&self,id:u16)->Option<crate::cries::CryView<'_>>{
        self.get_by_id(id).map(PreviewCry::view).or_else(||crate::cries::cry_of_id(id).map(Cry::view))
    }
    pub fn len(&self)->usize{self.entries.len()}
    pub fn is_empty(&self)->bool{self.entries.is_empty()}
}

#[cfg(test)]
mod preview_cry_tests {
    use super::*;
    fn draft(samples:Vec<i16>)->serde_json::Value{
        serde_json::json!({"AUDIO_PREVIEW_CALL":{"name":"Draft cry","kind":"cry","rate":8000,"samples":samples}})
    }
    #[test]
    fn owned_samples_preserve_pcm_and_do_not_replace_compiled_cries(){
        let native=crate::cries::cry("CHARMANDER").unwrap();let original=native.wav.to_vec();
        let a=PreviewCries::from_json(&draft(vec![-32768,0,32767]).to_string()).unwrap();
        let b=PreviewCries::from_json(&draft(vec![10;4000]).to_string()).unwrap();
        assert_eq!(a.len(),1);assert!(!a.is_empty());
        let av=a.clip("AUDIO_PREVIEW_CALL").unwrap();let bv=b.clip("AUDIO_PREVIEW_CALL").unwrap();
        assert_eq!(av.rate,8000);assert_eq!(av.frames,3);assert_eq!(&av.wav[44..],&[0,128,0,0,255,127]);
        assert_eq!(u32::from_le_bytes(av.wav[24..28].try_into().unwrap()),8000);
        assert_eq!(bv.seconds(),0.5);assert_eq!(av.cry_id,bv.cry_id);assert_ne!(av.cache_key,bv.cache_key);
        assert_eq!(a.clip_by_id(av.cry_id).unwrap().wav,av.wav);
        assert!(crate::cries::cry_of_id(av.cry_id).is_none());assert_ne!(av.cry_id,u16::MAX);
        assert_eq!(a.clip("CHARMANDER").unwrap().wav,original);assert_eq!(a.clip_by_id(native.cry_id).unwrap().wav,original);
        assert!(a.clip("UNKNOWN").is_none());assert!(a.clip_by_id(u16::MAX).is_none());
        assert!(crate::cries::cry("AUDIO_PREVIEW_CALL").is_none());
    }
    #[test]
    fn preview_catalog_rejects_invalid_audio_before_binding(){
        for (key,value) in [("kind",serde_json::json!("sfx")),("rate",serde_json::json!(7999)),("rate",serde_json::json!(48001)),("samples",serde_json::json!([])),("samples",serde_json::json!([32768])),("samples",serde_json::json!([true])),("name",serde_json::json!("")),("name",serde_json::json!("a".repeat(121))), ("unknown",serde_json::json!(1))]{
            let mut value0=draft(vec![0]);value0["AUDIO_PREVIEW_CALL"][key]=value;assert!(PreviewCries::from_json(&value0.to_string()).is_err(),"{key}");
        }
        assert!(PreviewCries::from_json(&draft(vec![0;80001]).to_string()).is_err());
        let entry=draft(vec![0])["AUDIO_PREVIEW_CALL"].clone();
        for id in ["AUDIO_","AUDIO_lower","AUDIO_BAD-KEY","NO_PREFIX"]{assert!(PreviewCries::from_json(&serde_json::json!({id:entry.clone()}).to_string()).is_err());}
        let too_many:BTreeMap<_,_>=(0..129).map(|n|(format!("AUDIO_{n}"),entry.clone())).collect();assert!(PreviewCries::from_json(&serde_json::to_string(&too_many).unwrap()).is_err());
        assert!(PreviewCries::from_json("{}").unwrap().is_empty());
    }
    #[test]
    fn dex_cry_bindings_own_snapshots_and_reject_dangling_replacements(){
        let mut dex=crate::Pokedex::load();let original=crate::cries::cry("CHARMANDER").unwrap().wav.to_vec();
        dex.set_preview_cries(&draft(vec![100;4000]).to_string()).unwrap();
        dex.set_species_cry_source("CHARMANDER","AUDIO_PREVIEW_CALL").unwrap();
        assert_eq!(dex.cry_clip("CHARMANDER").unwrap().frames,4000);
        let first=dex.preview_cries();let weak=std::sync::Arc::downgrade(&first);
        assert!(dex.set_preview_cries("{}").is_err());assert_eq!(dex.cry_clip("CHARMANDER").unwrap().frames,4000);
        dex.set_preview_cries(&draft(vec![-100;8000]).to_string()).unwrap();
        assert_eq!(dex.cry_clip("CHARMANDER").unwrap().frames,8000);assert_eq!(first.clip("AUDIO_PREVIEW_CALL").unwrap().frames,4000);
        assert_ne!(dex.cry_clip("CHARMANDER").unwrap().cache_key,first.clip("AUDIO_PREVIEW_CALL").unwrap().cache_key);
        assert_eq!(crate::Pokedex::shared().cry_clip("CHARMANDER").unwrap().wav,original);
        assert!(dex.set_species_cry_source("CHARMANDER","AUDIO_MISSING").is_err());
        drop(first);assert!(weak.upgrade().is_none());
    }
}

/// An instance-owned sound effect. Playback borrows the WAV or clones its PCM
/// owner; no draft is registered in the compiled global song directory.
#[derive(Debug)]
pub struct PreviewSound {
    pub name:String,
    pub id:u16,
    pub rate:u32,
    pub ticks:u32,
    pub wav:Vec<u8>,
    pub samples:std::sync::Arc<[i16]>,
    pub cache_key:String,
}
#[derive(Debug,Default)]
pub struct PreviewSounds {entries:BTreeMap<String,PreviewSound>,ids:BTreeMap<u16,String>}
impl PreviewSounds {
    pub fn from_json(raw:&str)->Result<Self,String>{
        if raw.len()>16*1024*1024{return Err("音效草稿数据过大".into());}
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Draft {name:String,kind:String,rate:u32,samples:Vec<i16>}
        let values:BTreeMap<String,Draft>=serde_json::from_str(raw).map_err(|e|e.to_string())?;
        if values.len()>128{return Err("音效草稿最多128项".into());}
        for(id,e)in &values{
            let suffix=id.strip_prefix("AUDIO_").ok_or("音效需要AUDIO_标识")?;
            if suffix.is_empty()||suffix.len()>64||!suffix.bytes().all(|c|c.is_ascii_uppercase()||c.is_ascii_digit()||c==b'_')||e.kind!="sfx"||e.name.is_empty()||e.name.chars().count()>120||!(8000..=48000).contains(&e.rate)||e.samples.is_empty()||e.samples.len()>e.rate as usize*10{return Err(format!("音效草稿参数无效：{id}"));}
        }
        static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
        let generation=NEXT.fetch_update(std::sync::atomic::Ordering::Relaxed,std::sync::atomic::Ordering::Relaxed,|n|n.checked_add(1)).map_err(|_|"音效预览标识耗尽")?;
        let mut result=Self::default();let mut next=0x7fffu16;
        for(name,e)in values{
            while next>=0x7000 && crate::sfx::lookup(next).is_some(){next-=1;}
            if next<0x7000{return Err("音效预览编号耗尽".into());}
            let id=next;next=next.checked_sub(1).ok_or("音效预览编号耗尽")?;
            let sound=PreviewSound{name:name.clone(),id,rate:e.rate,ticks:(e.samples.len() as u64*60).div_ceil(e.rate as u64) as u32,wav:wav(e.rate,&e.samples),samples:e.samples.into(),cache_key:format!("preview-sfx:{generation}:{id}")};
            result.ids.insert(id,name.clone());result.entries.insert(name,sound);
        }
        Ok(result)
    }
    pub fn get(&self,name:&str)->Option<&PreviewSound>{self.entries.get(name)}
    pub fn get_by_id(&self,id:u16)->Option<&PreviewSound>{self.ids.get(&id).and_then(|name|self.entries.get(name))}
}

#[cfg(test)]mod preview_sound_tests {
    use super::*;
    #[test]fn owned_pcm_timing_cache_and_validation(){
        let value=serde_json::json!({"AUDIO_DRAFT_SE":{"name":"Effect","kind":"sfx","rate":8000,"samples":[-32768,0,32767]}});
        let first=PreviewSounds::from_json(&value.to_string()).unwrap();let s=first.get("AUDIO_DRAFT_SE").unwrap();
        assert_eq!(s.ticks,1);assert_eq!(&s.wav[44..],&[0,128,0,0,255,127]);assert_eq!(s.samples.as_ref(),&[-32768,0,32767]);assert_eq!(first.get_by_id(s.id).unwrap().name,s.name);assert!(crate::sfx::lookup(s.id).is_none());
        let second=PreviewSounds::from_json(&value.to_string()).unwrap();assert_ne!(s.cache_key,second.get("AUDIO_DRAFT_SE").unwrap().cache_key);
        let pcm=s.samples.clone();let weak=std::sync::Arc::downgrade(&pcm);drop(first);assert!(weak.upgrade().is_some());drop(pcm);assert!(weak.upgrade().is_none());
        for (key,v) in [("kind",serde_json::json!("bgm")),("rate",serde_json::json!(7999)),("samples",serde_json::json!([])),("samples",serde_json::json!([32768])),("extra",serde_json::json!(true))]{let mut invalid=value.clone();invalid["AUDIO_DRAFT_SE"][key]=v;assert!(PreviewSounds::from_json(&invalid.to_string()).is_err());}
        let mut full=value.clone();full["AUDIO_DRAFT_SE"]["samples"]=serde_json::json!(vec![100;80000]);assert_eq!(PreviewSounds::from_json(&full.to_string()).unwrap().get("AUDIO_DRAFT_SE").unwrap().ticks,600);
        full["AUDIO_DRAFT_SE"]["samples"]=serde_json::json!(vec![100;80001]);assert!(PreviewSounds::from_json(&full.to_string()).is_err());
    }
}

/// A preview music loop uses sample-frame offsets (not interleaved indices).
#[derive(Debug)]
pub struct PreviewMusic {
    pub name:String,
    pub id:u16,
    pub rate:u32,
    pub channels:u16,
    pub volume:u8,
    pub loop_start:u32,
    pub frames:u32,
    pub samples:std::sync::Arc<[i16]>,
    pub wav:Vec<u8>,
    pub cache_key:String,
}
#[derive(Debug,Default)]
pub struct PreviewMusicCatalog {entries:BTreeMap<String,PreviewMusic>,ids:BTreeMap<u16,String>}
impl PreviewMusicCatalog {
    pub fn from_json(raw:&str)->Result<Self,String>{
        if raw.len()>128*1024*1024{return Err("音乐草稿数据过大".into());}
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Draft {name:String,kind:String,rate:u32,samples:Vec<i16>,channels:u16,loop_start:u32,loop_end:u32,volume:u8}
        let values:BTreeMap<String,Draft>=serde_json::from_str(raw).map_err(|e|e.to_string())?;
        if values.len()>128{return Err("音乐草稿最多128项".into());}
        for(id,e)in &values{
            let suffix=id.strip_prefix("AUDIO_").ok_or("音乐需要AUDIO_标识")?;
            if suffix.is_empty()||suffix.len()>64||!suffix.bytes().all(|c|c.is_ascii_uppercase()||c.is_ascii_digit()||c==b'_')||e.kind!="bgm"||e.name.is_empty()||e.name.chars().count()>120||!(8000..=48000).contains(&e.rate)||!matches!(e.channels,1|2)||e.volume>127{return Err(format!("音乐草稿参数无效：{id}"));}
            let channels=e.channels as usize;
            if e.samples.is_empty()||e.samples.len()%channels!=0||e.samples.len()>e.rate as usize*channels*120||e.loop_start>=e.loop_end||e.loop_end as usize>e.samples.len()/channels{return Err(format!("音乐草稿循环或采样无效：{id}"));}
        }
        static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
        let generation=NEXT.fetch_update(std::sync::atomic::Ordering::Relaxed,std::sync::atomic::Ordering::Relaxed,|n|n.checked_add(1)).map_err(|_|"音乐预览标识耗尽")?;
        let mut result=Self::default();let mut next=0x6fffu16;
        for(name,mut e)in values{
            while next>=0x6000 && crate::sfx::lookup(next).is_some(){next-=1;}
            if next<0x6000{return Err("音乐预览编号耗尽".into());}
            let id=next;next=next.checked_sub(1).ok_or("音乐预览编号耗尽")?;
            // Audio after loop_end is intentionally excluded, matching built BGM.
            e.samples.truncate(e.loop_end as usize*e.channels as usize);
            let value=PreviewMusic{name:name.clone(),id,rate:e.rate,channels:e.channels,volume:e.volume,loop_start:e.loop_start,frames:e.loop_end,wav:wav_channels(e.rate,&e.samples,e.channels),samples:e.samples.into(),cache_key:format!("preview-music:{generation}:{id}")};
            result.ids.insert(id,name.clone());result.entries.insert(name,value);
        }
        Ok(result)
    }
    pub fn get(&self,name:&str)->Option<&PreviewMusic>{self.entries.get(name)}
    pub fn get_by_id(&self,id:u16)->Option<&PreviewMusic>{self.ids.get(&id).and_then(|name|self.entries.get(name))}
}
#[cfg(test)]mod preview_music_tests {
    use super::*;
    fn draft()->serde_json::Value{serde_json::json!({"AUDIO_PREVIEW_MUSIC":{"name":"Theme","kind":"bgm","rate":8000,"channels":2,"volume":63,"loop_start":1,"loop_end":3,"samples":[100,-100,200,-200,300,-300,400,-400]}})}
    #[test]fn stereo_loop_owns_clipped_samples_and_unique_cache(){
        let a=PreviewMusicCatalog::from_json(&draft().to_string()).unwrap();let m=a.get("AUDIO_PREVIEW_MUSIC").unwrap();
        assert_eq!(m.samples.as_ref(),&[100,-100,200,-200,300,-300]);assert_eq!((m.channels,m.frames,m.loop_start,m.volume),(2,3,1,63));
        let wav=crate::sfx::parse_wav(&m.wav).unwrap();assert_eq!(wav.channels,2);assert_eq!(wav.sample_rate,8000);assert_eq!(wav.i16_samples(),m.samples.as_ref());
        assert_eq!(a.get_by_id(m.id).unwrap().name,m.name);assert!(crate::sfx::lookup(m.id).is_none());
        let b=PreviewMusicCatalog::from_json(&draft().to_string()).unwrap();assert_ne!(m.cache_key,b.get("AUDIO_PREVIEW_MUSIC").unwrap().cache_key);
        let pcm=m.samples.clone();let weak=std::sync::Arc::downgrade(&pcm);drop(a);assert_eq!(pcm[1],-100);drop(pcm);assert!(weak.upgrade().is_none());
    }
    #[test]fn invalid_music_rejects_before_catalog_construction(){
        for(key,value)in [("kind",serde_json::json!("sfx")),("channels",serde_json::json!(0)),("channels",serde_json::json!(3)),("rate",serde_json::json!(7999)),("rate",serde_json::json!(48001)),("volume",serde_json::json!(128)),("loop_start",serde_json::json!(3)),("loop_end",serde_json::json!(5)),("samples",serde_json::json!([1,2,3])),("samples",serde_json::json!([])),("samples",serde_json::json!([32768,0])),("extra",serde_json::json!(1))]{let mut value0=draft();value0["AUDIO_PREVIEW_MUSIC"][key]=value;assert!(PreviewMusicCatalog::from_json(&value0.to_string()).is_err(),"{key}");}
        let mut value=draft();value["AUDIO_PREVIEW_MUSIC"].as_object_mut().unwrap().remove("loop_start");assert!(PreviewMusicCatalog::from_json(&value.to_string()).is_err());
        let entry=draft()["AUDIO_PREVIEW_MUSIC"].clone();let excessive:BTreeMap<_,_>=(0..129).map(|n|(format!("AUDIO_{n}"),entry.clone())).collect();assert!(PreviewMusicCatalog::from_json(&serde_json::to_string(&excessive).unwrap()).is_err());
        assert!(PreviewMusicCatalog::from_json("{}").unwrap().get("AUDIO_PREVIEW_MUSIC").is_none());
    }
}
