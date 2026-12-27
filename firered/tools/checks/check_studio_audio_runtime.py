"""Compile imported PCM into an isolated engine and exercise map music + mixer."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_audio_import
from test_studio_audio_import import args,op

MIXER_TEST=r'''
#[cfg(test)] mod studio_imported_audio_runtime {
 use super::*;
 #[test] fn imported_cry_reaches_native_species_and_mixer(){
  use firered_data::cries::{cry,CryMode};
  let native=cry("PIKACHU").unwrap();let custom=cry("CUSTOM_CRY_RUNTIME").unwrap();
  assert_eq!(native.cry_id,custom.cry_id);assert_eq!(native.rate,8000);
  assert_eq!(native.cry_id,sfx::id_of("SE_STUDIO_RUNTIME").unwrap());
  let out=AudioOut{mixer:Arc::new(Mutex::new(Mixer::default())),device_rate:8000,status:String::new(),_stream:None};
  assert!(out.play_cry_id(native.cry_id,CryMode::Normal,0));
  let mut m=out.mixer.lock().unwrap();assert_eq!(m.voices[0].channels,2);
  assert_eq!(&m.voices[0].samples[..2],&[1200,-800]);
  let(l,r)=m.next_frame();assert!(l>0.0&&r<0.0);
  for _ in 0..1600 {m.next_frame();}assert_eq!(m.active(),0);
 }
 #[test] fn imported_pcm_plays_at_its_rate_and_loops_after_intro(){
  let out=AudioOut{mixer:Arc::new(Mutex::new(Mixer::default())),device_rate:8000,status:String::new(),_stream:None};
  let effect=sfx::id_of("SE_STUDIO_RUNTIME").unwrap();
  assert!(out.play_id(effect,127,0));
  {let mut m=out.mixer.lock().unwrap();assert_eq!(m.voices[0].channels,2);assert_eq!(m.voices[0].step,1.0);assert_eq!(&m.voices[0].samples[..2],&[1200,-800]);
   let (l,r)=m.next_frame();assert!(l>0.0&&r<0.0);for _ in 0..801 {m.next_frame();}assert_eq!(m.active(),0);}
  let music=sfx::id_of("MUS_STUDIO_RUNTIME").unwrap();assert!(out.play_music_id(music));
  let mut m=out.mixer.lock().unwrap();assert_eq!(m.voices[0].loop_start,80);for _ in 0..805 {m.next_frame();}
  assert!(m.music_playing());assert!(m.voices[0].pos>=80.0&&m.voices[0].pos<100.0);
 }
}
'''
MIXER_EDIT_TEST=r'''
#[cfg(test)] mod studio_imported_audio_runtime {
 use super::*;
 #[test]fn replaced_effect_and_cry_use_new_pcm_rate_channels_and_stable_id(){
  let id=sfx::id_of("SE_STUDIO_RUNTIME").unwrap();assert_eq!(id,32769);let cry=firered_data::cries::cry("PIKACHU").unwrap();assert_eq!(cry.cry_id,id);assert_eq!(cry.rate,12000);assert_eq!(cry.frames,600);
  let out=AudioOut{mixer:Arc::new(Mutex::new(Mixer::default())),device_rate:12000,status:String::new(),_stream:None};assert!(out.play_id(id,127,0));
  {let mut m=out.mixer.lock().unwrap();assert_eq!(m.voices[0].channels,1);assert_eq!(m.voices[0].step,1.0);assert_eq!(m.voices[0].samples[0],-2400);let(l,r)=m.next_frame();assert!(l<0.0&&r<0.0);for _ in 0..601{m.next_frame();}assert_eq!(m.active(),0);}
  assert!(out.play_cry_id(id,firered_data::cries::CryMode::Normal,0));let mut m=out.mixer.lock().unwrap();assert_eq!(m.voices[0].channels,1);assert_eq!(m.voices[0].samples[0],-2400);let(l,r)=m.next_frame();assert!(l<0.0&&r<0.0);
 }
 #[test]fn cropped_music_preserves_stereo_pcm_and_new_intro_loop(){
  let id=sfx::id_of("MUS_STUDIO_RUNTIME").unwrap();assert_eq!(id,32768);let out=AudioOut{mixer:Arc::new(Mutex::new(Mixer::default())),device_rate:8000,status:String::new(),_stream:None};assert!(out.play_music_id(id));let mut m=out.mixer.lock().unwrap();assert_eq!(m.voices[0].channels,2);assert_eq!(m.voices[0].samples.len(),720);assert_eq!(&m.voices[0].samples[..2],&[1200,-800]);assert_eq!(m.voices[0].loop_start,80);for _ in 0..365{m.next_frame();}assert!(m.music_playing());assert_eq!(m.voices[0].pos,85.0);
 }
}
'''
GAME_TEST=r'''
#[cfg(test)] mod studio_imported_audio_runtime {
 use super::*;
 #[test] fn imported_map_music_reaches_the_game_bus(){
  let mut game=FireRedGame::new("PalletTown").unwrap();game.play_map_music();
  let id=firered_data::sfx::id_of("MUS_STUDIO_RUNTIME").unwrap();assert_eq!(game.sfx.current_bgm(),Some(id));
  assert_eq!(firered_data::sfx::name_of(id),"MUS_STUDIO_RUNTIME");
  let effect=firered_data::sfx::id_of("SE_STUDIO_RUNTIME").unwrap();let e=game.sfx.request(crate::sfx::SfxRequest::se(effect));assert!(e.started);assert_eq!(e.name,"SE_STUDIO_RUNTIME");
 }
}
'''
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--output',type=Path,required=True);parser.add_argument('--edit-plan',type=Path);a=parser.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;tracked=[original/'assets/editor/audio.json',original/'assets/editor/map-settings.json',*[original/'assets'/n for n in studio.studio_species.FILES]];before={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in tracked}
    with tempfile.TemporaryDirectory(prefix='studio-audio-runtime-') as temporary:
        root=Path(temporary);(root/'crates').mkdir();(root/'assets').mkdir()
        for crate in ('firered-data','firered-app'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
        manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
        for source in (original/'assets').iterdir():
            if source.name=='editor':shutil.copytree(source,root/'assets'/source.name)
            elif source.name in studio.studio_species.FILES:shutil.copy2(source,root/'assets'/source.name)
            else:(root/'assets'/source.name).symlink_to(source)
        for name in ('tools','docs','scripts'):(root/name).symlink_to(original/name)
        studio.ROOT=root
        try:
            plan=content.preview(dict(operations=[op('audio.import','MUS_STUDIO_RUNTIME',**args()),op('audio.import','SE_STUDIO_RUNTIME',**args('sfx')),op('map.settings','PalletTown',changes={'music':'MUS_STUDIO_RUNTIME'}),op('record.patch','species:PIKACHU',path=['cry'],value='SE_STUDIO_RUNTIME'),op('species.create','CUSTOM_CRY_RUNTIME',template='PIKACHU',changes={'cry':'SE_STUDIO_RUNTIME'})]));content.save_batch(plan['drafts'])
            if a.edit_plan:
                supplied=json.loads(a.edit_plan.read_text());draft=content.read_target('audio','MUS_STUDIO_RUNTIME');draft['value']['loop_start_frame']=120
                edits=content.preview(supplied.get('plan',supplied),dict(drafts=[draft]));content.save_batch(edits['drafts'])
                assert studio_audio_import.read(root,'MUS_STUDIO_RUNTIME')['value']['loop_start_frame']==80
            for filename,test in [('audio.rs',MIXER_EDIT_TEST if a.edit_plan else MIXER_TEST),('game.rs',GAME_TEST)]:
                p=root/'crates/firered-app/src'/filename;p.write_text(p.read_text()+test)
            with (out/'test.log').open('w') as log:
                result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','studio_imported_audio_runtime','--','--nocapture'],env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-audio-runtime')),stdout=log,stderr=subprocess.STDOUT)
        finally:studio.ROOT=original
    unchanged=all(hashlib.sha256(p.read_bytes()).hexdigest()==before[str(p)] for p in tracked)
    report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,scope='Actual saved imports compiled into engine: map music and sound bus identity; native mixer PCM channel samples, sample rate, one-shot completion and music intro loop; imported cry binding for native and new species and actual cry mixer playback. Browser game audio output is not covered.')
    if a.edit_plan:report.update(supplied_plan=str(a.edit_plan),scope='Unchanged actual Codex edit plan saved with the same unsaved loop120 context after imports: stable IDs, cropped stereo PCM/new loop80, replaced mono12kHz600-frame SFX and native cry sample playback; map music and game bus references preserved. No hardware output claim.')
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
