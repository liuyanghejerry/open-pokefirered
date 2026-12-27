"""Compile saved footprint bindings and render the actual Pokédex detail screen."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
TEST=r"""
    #[test]
    fn studio_footprint_art_runtime() {
        use dotzuki_engine::render_config::RenderConfig;
        let out=std::path::PathBuf::from(std::env::var("STUDIO_RUNTIME_OUT").unwrap());
        let expected=std::fs::read(out.join("expected-footprint.bin")).unwrap();
        let original=std::fs::read(out.join("native-footprint.bin")).unwrap();
        let mut g=game_on("Route1",12,6);
        assert_eq!(g.footprints.get("CHARMANDER").unwrap(),expected.as_slice());
        assert_eq!(g.footprints.get("RATTATA").unwrap(),original.as_slice());
        g.story_flags.push("got_pokedex".into());g.dex_catch("CHARMANDER");g.battle=None;
        press(&mut g,GbButton::Start);menu_cursor_to(&mut g,"POKéDEX");press(&mut g,GbButton::A);
        press(&mut g,GbButton::A);for _ in 0..3 {press(&mut g,GbButton::Down);}press(&mut g,GbButton::A);
        assert!(matches!(g.menu.as_ref().unwrap().state,crate::battle::MenuState::DexDetail));
        let mut fb=FrameBuffer::new(RenderConfig::new(GBA_SCREEN_WIDTH,GBA_SCREEN_HEIGHT),Rgba::rgb(0,0,0));g.draw(&mut fb);
        for y in 0..16 {for x in 0..16 {
            let i=((64+y)*GBA_SCREEN_WIDTH as usize+104+x)*4;
            let ink=expected[y*2+x/8]&(128>>(x%8))!=0;
            assert_eq!(fb.data[i..i+4]==[0,0,0,255],ink,"footprint at {x},{y}");
        }}
        std::fs::write(out.join("footprint-detail.rgba"),&fb.data).unwrap();
    }
"""
from check_studio_assistant_script_catalog import hashes

def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--proposal',type=Path,required=True);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);original=studio.ROOT;before=hashes(original)
 with tempfile.TemporaryDirectory(prefix='studio-operands-runtime-') as tmp:
  root=Path(tmp);(root/'crates').mkdir();(root/'assets').mkdir()
  for crate in ('firered-data','firered-app'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
  manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
  for source in (original/'assets').iterdir():
   if source.name in ('editor','scripts','text','maps'):shutil.copytree(source,root/'assets'/source.name)
   elif source.name in (*studio.studio_species.FILES,'items.json','item_icons.json','move_anims.json','trainers.json'):shutil.copy2(source,root/'assets'/source.name)
   else:(root/'assets'/source.name).symlink_to(source)
  for name in ('tools','docs','scripts'):(root/name).symlink_to(original/name)
  studio.ROOT=root
  try:
   finals=json.loads(a.proposal.read_text());drafts=[]
   for table in ('assets','species'):
    for id,value in finals[table].items():
     record=content.read_target(table,id);drafts.append(dict(table=table,id=id,value=value,revision=record['revision']))
   native=json.loads((root/'assets/dex_footprints.json').read_text())['RATTATA'];(out/'native-footprint.bin').write_bytes(bytes(native))
   bundle=next(iter(finals['assets'].values()));frame=bundle['sprites'][0]['frames'][0];packed=bytearray(32)
   for i,ink in enumerate(frame):
    if ink:packed[i//8]|=128>>(i%8)
   (out/'expected-footprint.bin').write_bytes(packed)
   (out/'proposal.json').write_text(json.dumps(dict(drafts=drafts),indent=2));content.save_batch(drafts)
   file=root/'crates/firered-app/src/game.rs';file.write_text(file.read_text().replace('    /// The mon page draws the footprint',TEST+'\n    /// The mon page draws the footprint',1))
   with (out/'test.log').open('w') as log:result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','studio_footprint_art_runtime','--','--nocapture'],env={**os.environ,'STUDIO_RUNTIME_OUT':str(out),'CARGO_TARGET_DIR':str(original/'target/studio-audio-runtime')},stdout=log,stderr=subprocess.STDOUT)
  finally:studio.ROOT=original
 unchanged=before==hashes(original);report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,actual_codex=True,manual_refinement=True,scope='Exact browser footprint pixels compiled and rendered in caught CHARMANDER dex detail; restored RATTATA native footprint bytes preserved.');(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));
 if report['passed']:
  from PIL import Image
  Image.frombytes('RGBA',(240,160),(out/'footprint-detail.rgba').read_bytes()).resize((960,640),Image.Resampling.NEAREST).save(out/'footprint-detail.png')
 raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
