"""Save AI region tools in an isolated tree, build and exercise the real Town Map."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

TEST=r'''
    #[test]
    fn studio_world_incremental_tools_reach_town_map_and_reload() {
        let mut g=game_on("Studio_World_Runtime_Map",3,3);
        let section=firered_data::region_map::section_of_map(g.current_map_name()).unwrap();
        assert_eq!(section.id,"STUDIO_WORLD_GARDEN");
        assert_eq!(section.name,"REFINED GARDEN");
        assert_eq!(section.fly,None);
        assert_eq!(firered_data::region_map::region_of_map(g.current_map_name()),"johto");
        let world=firered_data::region_map::world("johto").unwrap();
        assert_eq!(world.cells.len(),300);assert_eq!(world.cells[0],4);assert_eq!(world.cells[299],2);
        g.bag.add("TOWN_MAP",1);g.menu=Some(crate::battle::StartMenu::new(1,true));
        let idx=g.bag.slots.iter().position(|(n,_)| n=="TOWN_MAP").unwrap();g.use_bag_item_on(idx,0);
        assert!(matches!(g.menu.as_ref().unwrap().state,crate::battle::MenuState::TownMap));
        assert_eq!(g.menu.as_ref().unwrap().world_region,"johto");
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0));g.draw(&mut fb);
        assert_eq!(fb.get_pixel(6,18).map(|c|(c.r,c.g,c.b)),Some((227,238,224)),"saved snow cell renders through actual Town Map");
        press(&mut g,GbButton::A);assert_eq!(g.current_map_name(),"Studio_World_Runtime_Map");assert_eq!(g.bag.count("TOWN_MAP"),1);
        let saved=g.to_save();let json=saved.to_json();let mut restored=FireRedGame::new("PalletTown").unwrap();restored.load_save(&firered_data::SaveState::from_json(&json).unwrap());
        assert_eq!(restored.current_map_name(),"Studio_World_Runtime_Map");assert_eq!(restored.actor.tile(),(3,3));
        assert_eq!(firered_data::region_map::section_of_map(restored.current_map_name()).unwrap().name,"REFINED GARDEN");
    }
'''

def main():
    original=studio.ROOT
    with tempfile.TemporaryDirectory(prefix='.studio-world-runtime-',dir=original.parent.parent) as tmp:
        root=Path(tmp)/'firered';root.mkdir()
        for name in ('assets','crates','tools'):
            shutil.copytree(original/name,root/name,ignore=shutil.ignore_patterns('__pycache__','node_modules','target'))
        for name in ('Cargo.toml','Cargo.lock'):shutil.copy2(original/name,root/name)
        if (original/'third_party').exists():(root/'third_party').symlink_to(original/'third_party',target_is_directory=True)
        with patch.object(studio,'ROOT',root):
            def op(tool,args):return dict(tool=tool,target='project' if tool=='content.batch' else 'atlas',args_json=json.dumps(args))
            plan={'operations':[
                op('content.batch',{'operations':[dict(action='create',table='maps',id='Studio_World_Runtime_Map',value=dict(template_map='PalletTown',width=8,height=8,fill=0x3001))]}),
                op('world.location.create',dict(region='johto',location=dict(id='STUDIO_WORLD_GARDEN',name='NEW GARDEN',x=2,y=2,width=1,height=1,kind='landmark',maps=['Studio_World_Runtime_Map']))),
                op('world.location.patch',dict(region='johto',location='STUDIO_WORLD_GARDEN',changes={'name':'REFINED GARDEN'})),
                op('world.paint',dict(region='johto',cells=[[0,0,'snow'],[19,14,'sand']]))]}
            preview=content.preview(plan);content.save_batch(preview['drafts'])
        source=root/'crates/firered-app/src/game/tests.rs';source.write_text(source.read_text()+'\n'+TEST)
        env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-authoring-runtime'))
        result=subprocess.run(['cargo','test','-p','firered-app','--lib','--no-default-features','--features','audio','studio_world_incremental_tools_reach_town_map_and_reload','--','--nocapture'],cwd=root,env=env,capture_output=True,text=True)
        print(result.stdout);print(result.stderr[-12000:])
        if result.returncode or '1 passed' not in result.stdout:raise RuntimeError('World runtime acceptance did not pass')

if __name__=='__main__':main()
