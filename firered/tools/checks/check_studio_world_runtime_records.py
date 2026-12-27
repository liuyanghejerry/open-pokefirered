"""Compile an unchanged real Codex atlas proposal and verify actual Town Map pixels."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse, copy, json, os, shutil, subprocess, tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
from check_studio_assistant_world import hashes

TEST = r'''
#[cfg(test)] mod studio_world_runtime {
 use super::*;
 #[test] fn saved_ai_location_and_manual_art_reach_town_map() {
  let world=firered_data::region_map::world("kanto").unwrap();
  assert_eq!(world.name,"Manual Kanto");assert_eq!(world.cells[0],4);
  let section=firered_data::region_map::section_of_map("Custom_AI_Haven").unwrap();
  assert_eq!(section.name,"AI Haven");assert_eq!((section.x,section.y),(2,3));
  assert!(section.fly.is_none());
  let mut g=FireRedGame::new("Custom_AI_Haven").unwrap();
  g.story_flags.extend(["oak_intro_seen".into(),"pika_intro_seen".into(),"starter_chosen".into()]);
  g.party.push(firered_data::Mon::new(&firered_data::Pokedex::load(),"CHARMANDER",5,&["SCRATCH","GROWL"]));
  g.bag.add("TOWN_MAP",1);g.menu=Some(crate::battle::StartMenu::new(1,true));
  let idx=g.bag.slots.iter().position(|(n,_)|n=="TOWN_MAP").unwrap();
  g.use_bag_item_on(idx,0);
  assert_eq!(g.menu.as_ref().unwrap().world_region,"kanto");
  assert!(matches!(g.menu.as_ref().unwrap().state,crate::battle::MenuState::TownMap));
  let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0));
  g.draw(&mut fb);
  let rgb=|x,y|fb.get_pixel(x,y).map(|c|(c.r,c.g,c.b));
  assert_eq!(rgb(6,18),Some((227,238,224)),"saved manual snow cell");
  assert_eq!(rgb(20,40),Some((88,88,88)),"player marker on new atlas location");
  let mut ppm=b"P6\n240 160\n255\n".to_vec();
  for y in 0..160 {for x in 0..240 {let c=fb.get_pixel(x,y).unwrap();ppm.extend_from_slice(&[c.r,c.g,c.b]);}}
  std::fs::write(std::env::var("STUDIO_WORLD_FRAME").unwrap(),ppm).unwrap();
 }
}
'''
def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);p.add_argument('--fly',action='store_true');p.add_argument('--plan',type=Path);a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;before=hashes(original)
    plan=json.loads((original/'examples/studio-ai-world-creation/plan.json').read_text())
    if a.plan:
        supplied=json.loads(a.plan.read_text());plan=supplied.get('plan',supplied)
    if a.fly and not a.plan:
        for operation in plan['operations']:
            if operation['tool']=='world.location':
                args=json.loads(operation['args_json']);args['value']['fly']=dict(map='Custom_AI_Haven',x=3,y=4);operation['args_json']=json.dumps(args)
    with tempfile.TemporaryDirectory(prefix='studio-world-runtime-') as tmp:
        root=Path(tmp);(root/'crates').mkdir();(root/'assets').mkdir()
        for name in ('firered-data','firered-app'):shutil.copytree(original/'crates'/name,root/'crates'/name)
        manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
        for src in (original/'assets').iterdir():
            if src.name=='editor':shutil.copytree(src,root/'assets'/src.name)
            else:(root/'assets'/src.name).symlink_to(src)
        for name in ('tools','docs','scripts'):(root/name).symlink_to(original/name)
        studio.ROOT=root
        try:
            context=content.read_target('world-maps','overview');k=next(r for r in context['value']['regions'] if r['id']=='kanto');k['name']='Manual Kanto';k['cells'][0]=4
            context['drafts']=[{key:copy.deepcopy(context[key]) for key in ('table','id','value','revision')}]
            proposal=content.preview(plan,context);content.save_batch(proposal['drafts'])
            test=TEST
            if a.fly:
                test=test.replace('assert!(section.fly.is_none());','assert_eq!(section.fly,Some(("Custom_AI_Haven",3,4)));')
                test=test.replace('  std::fs::write(std::env::var("STUDIO_WORLD_FRAME").unwrap(),ppm).unwrap();','  std::fs::write(std::env::var("STUDIO_WORLD_FRAME").unwrap(),ppm).unwrap();\n  g.menu.as_mut().unwrap().fly_cursor=firered_data::region_map::fly_sections_in("kanto").position(|s|s.id=="MAPSEC_STUDIO_AI_HAVEN").unwrap();\n  crate::debug_proto::run_script(&mut g,"step 40\\ntap A\\nstep 10\\n").unwrap();\n  assert_eq!(g.map.name(),"Custom_AI_Haven");assert_eq!(g.actor.tile(),(3,4));assert!(g.menu.is_none());')
            source=root/'crates/firered-app/src/game.rs';source.write_text(source.read_text()+test)
            with (out/'test.log').open('w') as log:
                result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_world_runtime','--','--nocapture'],env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-dialogue-runtime'),STUDIO_WORLD_FRAME=str(out/'town-map.ppm')),stdout=log,stderr=subprocess.STDOUT)
        finally:studio.ROOT=original
    unchanged=hashes(original)==before
    report=dict(passed=result.returncode==0 and unchanged,source_editor_resources_unchanged=unchanged,scope='Unchanged real Codex map.create/world.location proposal saved and compiled into engine. Town Map item opens authored region, preserves manual name and snow cell, binds new location and draws player marker; new location has no implicit flight permission.')
    if a.fly:report['scope']='Authored optional fly landing with same-batch new map, validated/saved/compiled. Town Map opens authored location and actual selection flies to configured map and tile; source assets unchanged. This modified fixture is not claimed as a real model fly proposal.'
    if a.fly and a.plan:report['scope']='Original supplied model plan saved unchanged and compiled: authored map and explicit fly destination; actual Town Map selection lands at Custom_AI_Haven (3,4), manual atlas draft preserved, source unchanged.'
    if report['passed']:
        from PIL import Image
        Image.open(out/'town-map.ppm').save(out/'town-map.png');(out/'town-map.ppm').unlink()
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True);raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
