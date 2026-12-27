"""Compile the unchanged actual Codex ferry destination proposal and play its crossing."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path
import firered_studio as studio
import studio_content_tools as content
import studio_audio_import
from test_studio_audio_import import args,op

from studio_ferry_removal_runtime_fixture import GAME
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--output',type=Path,required=True);parser.add_argument('--edit-plan',type=Path);a=parser.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT;tracked=[original/'assets/seagallop/ports.json',original/'assets/seagallop/routes.json',original/'assets/text/lines.json',original/'assets/scripts/objects.json',original/'assets/editor/map-layouts.json',original/'assets/scripts/map_scripts.json',original/'assets/editor/audio.json',original/'assets/editor/map-settings.json',*[original/'assets'/n for n in studio.studio_species.FILES]];before={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in tracked}
    with tempfile.TemporaryDirectory(prefix='studio-ferry-runtime-') as temporary:
        root=Path(temporary);(root/'crates').mkdir();(root/'assets').mkdir()
        for crate in ('firered-data','firered-app'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
        manifest=(original/'Cargo.toml').read_text();(root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1]);shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
        for source in (original/'assets').iterdir():
            if source.name=='editor':shutil.copytree(source,root/'assets'/source.name)
            elif source.name in (*studio.studio_species.FILES,'seagallop','scripts','text'):shutil.copytree(source,root/'assets'/source.name) if source.is_dir() else shutil.copy2(source,root/'assets'/source.name)
            else:(root/'assets'/source.name).symlink_to(source)
        for name in ('tools','docs','scripts'):(root/name).symlink_to(original/name)
        studio.ROOT=root
        try:
            assert a.edit_plan
            from test_studio_ferry_removal import seed_operations
            content.save_batch(content.preview(dict(operations=seed_operations()))['drafts'])
            supplied=json.loads(a.edit_plan.read_text());content.save_batch(content.preview(supplied['plan'])['drafts'])
            for filename,test in [('game.rs',GAME)]:
                p=root/'crates/firered-app/src'/filename;p.write_text(p.read_text()+test)
            with (out/'test.log').open('w') as log:
                result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','--features','audio','studio_ferry_removal_runtime','--','--nocapture'],env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-audio-runtime'),STUDIO_FERRY_PORT_OUTPUT=str(out)),stdout=log,stderr=subprocess.STDOUT)
        finally:studio.ROOT=original
    unchanged=all(hashlib.sha256(p.read_bytes()).hexdigest()==before[str(p)] for p in tracked)
    report=dict(passed=result.returncode==0 and unchanged,source_assets_unchanged=unchanged,supplied_plan=str(a.edit_plan),scope='Unchanged actual Codex11-operation migration compiled into isolated game after seeded network: retired11 has no dock or routes, preserved12 and new13 complete actual NPC roundtrip, old dynamic11 and unregistered12-to0 cancel with no scene/fade/music changes or retained lock. Native0 unchanged.')
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report));raise SystemExit(0 if report['passed'] else 1)
if __name__=='__main__':main()
