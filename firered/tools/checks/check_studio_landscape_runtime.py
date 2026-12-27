"""Walk an unchanged Codex-authored maze using engine directional input."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
from check_studio_assistant_world import hashes
TEST=r'''
#[cfg(test)] mod studio_landscape_runtime {
 use super::*;
 #[test] fn walk_saved_ai_maze_and_render_building() {
  let out=std::path::PathBuf::from(std::env::var("STUDIO_LANDSCAPE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_AI_Landscape").unwrap();
  game.story_flags.extend(["oak_intro_seen".into(),"pika_intro_seen".into(),"starter_chosen".into()]);
  game.party.push(firered_data::Mon::new(&game.pokedex,"CHARMANDER",5,&["SCRATCH","GROWL"]));
  let route:Vec<(i32,i32)>=serde_json::from_str(include_str!("studio-maze-route.json")).unwrap();
  game.teleport(route[0].0,route[0].1);
  for target in route.iter().skip(1) {
   let (x,y)=game.actor.tile();let button=match (target.0-x,target.1-y) {(1,0)=>GbButton::Right,(-1,0)=>GbButton::Left,(0,1)=>GbButton::Down,(0,-1)=>GbButton::Up,_=>panic!("non adjacent route")};
   let mut input=InputState::new();
   for _ in 0..40 {input.begin_frame();input.press(button);game.update(&input);if game.actor.tile()==*target {break;}}
   crate::debug_proto::run_script(&mut game,"step 20\n").unwrap();
   assert_eq!(game.actor.tile(),*target,"input must traverse each maze cell");
   assert_eq!(game.map.name(),"Custom_AI_Landscape");assert!(game.dialogue.is_none());assert!(game.battle.is_none());
  }
  crate::debug_proto::run_script(&mut game,&format!("shot {}\n",out.join("maze-exit.png").display())).unwrap();
  assert!(!game.script_lock);
  // Separate viewpoint only: the route above uses no teleport between steps.
  game.teleport(6,10);
  crate::debug_proto::run_script(&mut game,&format!("step 20\nshot {}\n",out.join("building.png").display())).unwrap();
 }
}
'''
def main():
    p=argparse.ArgumentParser();p.add_argument('--plan',type=Path,required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args();plan=json.loads(a.plan.read_text());out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;before=hashes(original)
    with tempfile.TemporaryDirectory(prefix='studio-landscape-runtime-') as tmp:
        root=Path(tmp);(root/'assets').mkdir();(root/'crates').mkdir()
        for name in ('firered-data','firered-app'):shutil.copytree(original/'crates'/name,root/'crates'/name)
        manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-data","crates/firered-app"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
        for src in (original/'assets').iterdir():
            if src.name=='editor':shutil.copytree(src,root/'assets/editor')
            else:(root/'assets'/src.name).symlink_to(src)
        for name in ('tools','scripts','docs'):(root/name).symlink_to(original/name)
        studio.ROOT=root
        try:
            proposal=content.preview(plan);content.save_batch(proposal['drafts']);v=studio.read_map('Custom_AI_Landscape');start=(3,15);goal=(24,19);parents={start:None};queue=[start]
            for x,y in queue:
                for q in ((x-1,y),(x+1,y),(x,y-1),(x,y+1)):
                    xx,yy=q
                    if 3<=xx<=24 and 12<=yy<=24 and not(v['blocks'][yy*v['width']+xx]&0xc00) and q not in parents:parents[q]=(x,y);queue.append(q)
            assert goal in parents;route=[];q=goal
            while q is not None:route.append(q);q=parents[q]
            route.reverse();(out/'route.json').write_text(json.dumps(route)+'\n');source=root/'crates/firered-app/src';(source/'studio-maze-route.json').write_text(json.dumps(route));game=source/'game.rs';game.write_text(game.read_text()+TEST)
            with (out/'test.log').open('w') as log:r=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_landscape_runtime','--','--nocapture'],env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-dialogue-runtime'),STUDIO_LANDSCAPE_OUTPUT=str(out)),stdout=log,stderr=subprocess.STDOUT)
        finally:studio.ROOT=original
    unchanged=before==hashes(original);report=dict(passed=r.returncode==0 and unchanged,source_editor_resources_unchanged=unchanged,route_steps=len(route)-1,scope='Actual engine directional inputs traverse every route cell in saved real Codex maze; game screenshots include exit and separately positioned building viewpoint.')
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True);raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
