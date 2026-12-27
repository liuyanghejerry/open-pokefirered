"""Compile the unchanged actual Codex machine/species/move proposal in isolated assets."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content

from studio_machine_compatibility_runtime_fixture import GAME
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--output',type=Path,required=True);parser.add_argument('--edit-plan',type=Path);parser.add_argument('--mode',choices=['list','template','empty'],default='list');a=parser.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;tracked=[original/'assets/scripts/objects.json',original/'assets/text/lines.json',original/'assets/prizes.json',original/'assets/items.json',original/'assets/trainers.json',original/'assets/item_icons.json',original/'assets/move_anims.json',original/'assets/editor/abilities.json',original/'assets/editor/audio.json',original/'assets/editor/map-settings.json',*[original/'assets'/n for n in studio.studio_species.FILES]];before={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in tracked}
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
            if a.mode!='list':
                record=studio.read_record('items','AI_TIDE_MANUAL');record['value']['machine_compatibility']=dict(mode='template' if a.mode=='template' else 'list',species=[]);studio.save_record('items','AI_TIDE_MANUAL',record['value'],record['revision'])
            for filename,test in [('game.rs',GAME)]:
                p=root/'crates/firered-app/src'/filename;p.write_text(p.read_text()+test)
            with (out/'test.log').open('w') as log:
                result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','studio_machine_compatibility_runtime','--','--nocapture'],env=dict(os.environ,STUDIO_RUNTIME_OUT=str(out),STUDIO_MACHINE_MODE=a.mode,CARGO_TARGET_DIR=str(original/'target/studio-audio-runtime')),stdout=log,stderr=subprocess.STDOUT)
        finally:studio.ROOT=original
    unchanged=all(hashlib.sha256(p.read_bytes()).hexdigest()==before[str(p)] for p in tracked)
    report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,supplied_plan=str(a.edit_plan),mode=a.mode,scope='Actual saved machine compatibility through independent native/new species lists, empty/reset modes, normal visible bag use, consumption and full-moveset replacement guard.')
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
