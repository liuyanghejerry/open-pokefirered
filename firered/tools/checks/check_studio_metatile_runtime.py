"""Copy a native layered tile, save/mount/place it, then exercise the real map."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile,base64,io
from pathlib import Path
from PIL import Image
import firered_studio as studio
import studio_content_tools as content
from check_studio_assistant_world import hashes
TEST=r'''
#[cfg(test)] mod studio_copied_metatile_runtime {
 use super::*;
 #[test] fn copied_tree_blocks_and_map_remains_playable() {
  let out=std::path::PathBuf::from(std::env::var("STUDIO_COPY_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_Copied_Tile").unwrap();
  game.story_flags.extend(["oak_intro_seen".into(),"pika_intro_seen".into(),"starter_chosen".into()]);
  game.party.push(firered_data::Mon::new(&game.pokedex,"CHARMANDER",5,&["SCRATCH"]));
  crate::debug_proto::run_script(&mut game,"teleport 6,7\nhold UP 20\nstep 20\n").unwrap();
  assert_eq!(game.actor.tile(),(6,7),"copied block retains collision");
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",out.join("blocked.png").display())).unwrap();
  crate::debug_proto::run_script(&mut game,"hold RIGHT 16\nstep 20\nhold UP 16\nstep 20\n").unwrap();
  assert_eq!(game.actor.tile(),(7,6),"adjacent floor stays walkable");
  assert!(game.battle.is_none());assert!(!game.script_lock);
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",out.join("walked.png").display())).unwrap();
 }
}
'''
def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--house',action='store_true');args=p.parse_args();out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;before=hashes(original)
    with tempfile.TemporaryDirectory(prefix='studio-copy-runtime-') as tmp:
        root=Path(tmp);(root/'assets').mkdir();(root/'crates').mkdir()
        for name in ('firered-data','firered-app'):shutil.copytree(original/'crates'/name,root/'crates'/name)
        manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-data","crates/firered-app"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
        for src in (original/'assets').iterdir():
            if src.name=='editor':shutil.copytree(src,root/'assets/editor')
            else:(root/'assets'/src.name).symlink_to(src)
        for name in ('tools','scripts','docs'):(root/name).symlink_to(original/name)
        studio.ROOT=root
        try:
            def op(tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
            plan=dict(operations=[op('assets.copy-metatile','copied_tree',map='PalletTown',block=0x3c0e),op('map.create','Custom_Copied_Tile',template='PalletTown',width=20,height=18,fill=0x3001),op('map.mount','Custom_Copied_Tile',asset='copied_tree')])
            if args.house:
                pattern=next(p['pattern'] for p in studio.read_map('PalletTown')['prefabs']['items'] if p['name']=='真新镇住宅')
                plan['operations'][0]=op('assets.copy-pattern','copied_tree',map='PalletTown',width=pattern['width'],height=pattern['height'],blocks=pattern['cells'])
                plan['operations'].append(op('map.stamp','Custom_Copied_Tile',prefab='copied_tree:selection',x=2,y=2))
            else:
                initial=content.preview(plan);v=next(d['value'] for d in initial['drafts'] if d['table']=='maps');mounted=studio.read_map('PalletTown',v);tile=mounted['custom_packs'][0]['metatiles']['metatile']
                plan['operations'] += [op('record.patch','maps:Custom_Copied_Tile',path=['blocks',6*20+6],value=0x3c00|tile),op('record.patch','maps:Custom_Copied_Tile',path=['blocks',6*20+8],value=0x3c0e)]
            proposal=content.preview(plan);content.save_batch(proposal['drafts']);saved=studio.read_map('Custom_Copied_Tile')
            if args.house:
                pairs=[]
                for i,old in enumerate(pattern['cells']):
                    if old is None:continue
                    block=saved['blocks'][(2+i//pattern['width'])*20+2+i%pattern['width']]
                    assert block&0xfc00==old&0xfc00
                    pairs.append((block&1023,old&1023))
                assert len(saved['custom_tilesets'][0]['extra_palettes'])>0
            else:
                assert saved['blocks'][126]==0x3c00|tile;pairs=[(tile,14)]
            for key in ('atlas','foreground_atlas'):
                im=Image.open(io.BytesIO(base64.b64decode(saved[key].split(',')[1]))).convert('RGBA')
                crop=lambda n:im.crop((n%16*16,n//16*16,n%16*16+16,n//16*16+16)).tobytes()
                for new,old in pairs:assert crop(new)==crop(old),key
            (out/'plan.json').write_text(json.dumps(plan,indent=2));source=root/'crates/firered-app/src/game.rs';source.write_text(source.read_text()+TEST)
            with (out/'test.log').open('w') as log:r=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_copied_metatile_runtime','--','--nocapture'],env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-dialogue-runtime'),STUDIO_COPY_OUTPUT=str(out)),stdout=log,stderr=subprocess.STDOUT)
        finally:studio.ROOT=original
    report=dict(passed=r.returncode==0,house=args.house,source_unchanged=before==hashes(original),scope='Copied native tree metatile saved with new map; mounted composite/foreground pixels exact after reload; actual game blocks copied tile and allows adjacent movement. Screenshots require visual review.')
    if args.house:report['scope']='Copy complete multi-palette native house; save assets and stamped map, reload all 25 cell attributes and composite/foreground pixels exactly; real engine renders house, blocks wall and permits adjacent walking. No interior warp authored.'
    (out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report));return r.returncode
if __name__=='__main__':raise SystemExit(main())
