"""Compile the unchanged actual Codex NEW GAME proposal in isolated assets."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content

from studio_new_game_runtime_fixture import GAME, SKIP, TITLE, FEMALE, native_intro_fixture
from studio_new_game_story_fixture import STORY
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--output',type=Path,required=True);parser.add_argument('--edit-plan',type=Path);parser.add_argument('--story',action='store_true');parser.add_argument('--mode',choices=['skip','native'],default='skip');a=parser.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;tracked=[original/'assets/scripts/objects.json',original/'assets/scripts/map_scripts.json',original/'assets/text/lines.json',original/'assets/prizes.json',original/'assets/items.json',original/'assets/trainers.json',original/'assets/item_icons.json',original/'assets/move_anims.json',original/'assets/editor/new-game.json',original/'assets/editor/map-layouts.json',original/'assets/editor/abilities.json',original/'assets/editor/audio.json',original/'assets/editor/map-settings.json',*[original/'assets'/n for n in studio.studio_species.FILES]];before={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in tracked}
    with tempfile.TemporaryDirectory(prefix='studio-audio-runtime-') as temporary:
        root=Path(temporary);(root/'crates').mkdir();(root/'assets').mkdir()
        for crate in ('firered-data','firered-app'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
        manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
        for source in (original/'assets').iterdir():
            if source.name in ('editor','scripts','text'):shutil.copytree(source,root/'assets'/source.name)
            elif source.name in (*studio.studio_species.FILES,'move_anims.json','items.json','trainers.json','item_icons.json','prizes.json'):shutil.copy2(source,root/'assets'/source.name)
            else:(root/'assets'/source.name).symlink_to(source)
        for name in ('tools','docs','scripts'):(root/name).symlink_to(original/name)
        studio.ROOT=root
        try:
            assert a.edit_plan
            supplied=json.loads(a.edit_plan.read_text());content.save_batch(content.preview(supplied['plan'])['drafts'])
            if a.story:
                hook=dict(stmts={'AI_Story_Entry':[['copyvar',['VAR_STUDIO_OBSERVED','VAR_STUDIO_CHAPTER']],['end',[]]]})
                content.save_batch(content.preview(dict(operations=[dict(tool='script.program',target='map-scripts:AI_Story_Entry',args_json=json.dumps(hook)),dict(tool='map.bind-script',target='Custom_AI_Start',args_json=json.dumps(dict(tag='on_resume',script='AI_Story_Entry')))]))['drafts'])
            if a.mode=='native':
                extra=dict(operations=[dict(tool='script.program',target='map-scripts:AI_Start_OnResume',args_json=json.dumps(dict(stmts={'AI_Start_OnResume':[['setvar',['VAR_0x8004','23']],['turnobject',['LOCALID_PLAYER','DIR_EAST']],['end',[]]]}))),dict(tool='map.bind-script',target='Custom_AI_Start',args_json=json.dumps(dict(tag='on_resume',script='AI_Start_OnResume')))])
                content.save_batch(content.preview(extra)['drafts'])
                placeholder=dict(operations=[dict(tool='script.program',target='map-scripts:AI_Placeholder_Hook',args_json=json.dumps(dict(stmts={'AI_Placeholder_Hook':[['setvar',['VAR_0x8005','99']],['end',[]]]}))),dict(tool='map.bind-script',target='PalletTown',args_json=json.dumps(dict(tag='on_resume',script='AI_Placeholder_Hook')))])
                content.save_batch(content.preview(placeholder)['drafts'])
                r=studio.read_record('new-game','overview');r['value']['intro']='native';r['value']['party'][0]['moves']=[];studio.save_record('new-game','overview',r['value'],r['revision']);p=root/'crates/firered-app/src/game.rs';p.write_text(native_intro_fixture(p.read_text()))
            for filename,test in [('game.rs',GAME+FEMALE+(SKIP if a.mode=='skip' else '')+(STORY if a.story else '')),('title.rs',TITLE)]:
                p=root/'crates/firered-app/src'/filename;p.write_text(p.read_text()+test)
            with (out/'test.log').open('w') as log:
                result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','studio_new_game_runtime','--','--nocapture'],env=dict(os.environ,STUDIO_RUNTIME_OUT=str(out),CARGO_TARGET_DIR=str(original/'target/studio-audio-runtime')),stdout=log,stderr=subprocess.STDOUT)
        finally:studio.ROOT=original
    unchanged=all(hashlib.sha256(p.read_bytes()).hexdigest()==before[str(p)] for p in tracked)
    report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,supplied_plan=str(a.edit_plan),mode=a.mode,story=a.story,scope='Actual NEW GAME/CONTINUE menu dispatch, authored spawn/resources/identity, native naming or skip, isolated save-file preservation and explicit map preview isolation.')
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
