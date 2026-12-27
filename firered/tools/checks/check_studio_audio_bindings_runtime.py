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
 #[test]fn bound_music_uses_native_id_and_authored_intro_loop(){
  assert_eq!(sfx::id_of("MUS_PALLET"),Some(300));let row=sfx::music_for(300).unwrap();assert_eq!(row.name,"MUS_PALLET");assert_eq!(row.rate,8000);assert_eq!(row.loop_start_frame,80);
  let out=AudioOut{mixer:Arc::new(Mutex::new(Mixer::default())),device_rate:8000,status:String::new(),_stream:None};assert!(out.play_music_id(300));let mut m=out.mixer.lock().unwrap();assert_eq!(&m.voices[0].samples[..2],&[1200,-800]);for _ in 0..805{m.next_frame();}assert_eq!(m.voices[0].pos,85.0);
 }
 #[test]fn bound_effect_keeps_native_player_priority_and_loop_semantics(){
  let original=sfx::songs().iter().find(|s|s.id==5).unwrap();let bound=sfx::lookup(5).unwrap();assert_eq!((bound.player,bound.priority,bound.volume),(original.player,original.priority,original.volume));assert_eq!(bound.frames,6);assert_eq!(bound.name,"SE_SELECT");assert!(sfx::loops(83));assert!(!sfx::loops(5));
  let out=AudioOut{mixer:Arc::new(Mutex::new(Mixer::default())),device_rate:8000,status:String::new(),_stream:None};assert!(out.play_id(5,127,0));{let mut m=out.mixer.lock().unwrap();assert_eq!(&m.voices[0].samples[..2],&[1200,-800]);for _ in 0..801{m.next_frame();}assert_eq!(m.active(),0);}
  assert!(out.play_loop_id(83,127,0));{let mut m=out.mixer.lock().unwrap();for _ in 0..1601{m.next_frame();}assert_eq!(m.active(),1);}assert_eq!(out.stop_id(83),1);
  assert!(out.play_id(256,127,0));let mut m=out.mixer.lock().unwrap();assert_eq!(&m.voices[0].samples[..2],&[1200,-800]);
 }
}
'''
GAME_TEST=r'''
#[cfg(test)] mod studio_imported_audio_runtime {
 use super::*;
 #[test]fn native_map_and_fanfare_consume_bindings_without_rewriting_references(){
  assert_eq!(GameMap::music("PalletTown"),"MUS_PALLET");let mut game=FireRedGame::new("PalletTown").unwrap();game.play_map_music();assert_eq!(game.sfx.current_bgm(),Some(300));
  let mut bus=crate::sfx::SfxBus::new();let event=bus.request(crate::sfx::SfxRequest::fanfare(256));assert!(event.started);assert_eq!(event.name,"MUS_HEAL");assert_eq!(bus.player_state(event.starting_player().unwrap() as usize),Some((256,6)));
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
            seed=dict(operations=[op('audio.import','MUS_STUDIO_RUNTIME',**args()),op('audio.import','SE_STUDIO_RUNTIME',**args('sfx')),op('audio.import','MUS_STUDIO_KEEP',**args())]);content.save_batch(content.preview(seed)['drafts'])
            assert a.edit_plan
            supplied=json.loads(a.edit_plan.read_text());draft=content.read_target('audio-bindings','overview');draft['value']['bindings']['MUS_OAK']='MUS_STUDIO_KEEP';content.save_batch(content.preview(supplied['plan'],dict(drafts=[draft]))['drafts'])
            for filename,test in [('audio.rs',MIXER_TEST),('game.rs',GAME_TEST)]:
                p=root/'crates/firered-app/src'/filename;p.write_text(p.read_text()+test)
            with (out/'test.log').open('w') as log:
                result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','studio_imported_audio_runtime','--','--nocapture'],env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-audio-runtime')),stdout=log,stderr=subprocess.STDOUT)
        finally:studio.ROOT=original
    unchanged=all(hashlib.sha256(p.read_bytes()).hexdigest()==before[str(p)] for p in tracked)
    report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,supplied_plan=str(a.edit_plan),scope='Unchanged actual Codex binding plan compiled into isolated game. Native music/effect IDs and player/priority/volume preserved; actual mixer uses authored PCM and loop, low-health repeats until stop, fanfare uses new sample duration, native Pallet map reference unchanged.')
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
