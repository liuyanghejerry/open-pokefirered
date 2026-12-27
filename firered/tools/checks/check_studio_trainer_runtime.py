"""Focused real-build trainer migration check; writes only a disposable project."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from unittest.mock import patch
import firered_studio as studio
import studio_authoring as authoring
from check_studio_authoring_runtime import TRAINER_RENAME_TEST


DELETE_TEST = r'''
    #[test]
    fn studio_authored_trainer_delete_forgets_progress_and_keeps_roster() {
        let mut g=game_on("PalletTown",8,9);let mut saved=g.to_save();
        saved.defeated_trainers=vec!["STUDIO_ERASE_OLD".into(),"STUDIO_ERASE_FINAL".into(),"YOUNGSTER_BEN".into()];
        saved.rematch_wins=vec![("STUDIO_ERASE_OLD".into(),4),("YOUNGSTER_BEN".into(),2)];
        let before=saved.clone();g.load_save(&saved);assert_eq!(saved,before);
        let result=g.to_save();assert_eq!(result.defeated_trainers,vec!["YOUNGSTER_BEN"]);
        assert_eq!(result.rematch_wins,vec![("YOUNGSTER_BEN".into(),2)]);assert_eq!(result.party,saved.party);assert_eq!(result.bag,saved.bag);
        let mut resumed=game_on("PalletTown",8,9);resumed.load_save(&firered_data::SaveState::from_json(&result.to_json()).unwrap());
        assert_eq!(resumed.to_save().defeated_trainers,result.defeated_trainers);
        let db=firered_data::trainers::TrainerDb::load();
        assert!(db.get("STUDIO_ERASE_OLD").is_none());assert!(db.get("STUDIO_ERASE_FINAL").is_none());
        assert!(db.get("STUDIO_AFTER_ERASE").is_some());assert!(db.get("YOUNGSTER_BEN").is_some());
        assert!(db.build_party(&g.pokedex,"STUDIO_ERASE_FINAL").is_empty());
    }
'''


REMATCH_TEST = r"""
    #[test]
    fn studio_authored_trainer_rematch_uses_saved_chain_and_tracks_owner() {
        let mut g=game_on("Route3",29,11);
        g.party=vec![firered_data::Mon::new(&g.pokedex,"CHARIZARD",80,&["FLAMETHROWER"])];
        g.defeated_trainers.push("YOUNGSTER_CALVIN".into());
        g.rematch_wins=vec![("YOUNGSTER_CALVIN".into(),0),("YOUNGSTER_BEN".into(),7)];
        g.bag.add("VS_SEEKER",1);
        let table=firered_data::rematches::RematchTable::load();
        assert_eq!(table.next_stage("YOUNGSTER_CALVIN",0).as_deref(),Some("STUDIO_REMATCH_OPENING"));
        assert_eq!(table.next_stage("YOUNGSTER_CALVIN",1).as_deref(),Some("STUDIO_REMATCH_FINALE"));
        assert_eq!(table.next_stage("YOUNGSTER_CALVIN",99).as_deref(),Some("STUDIO_REMATCH_FINALE"));
        for (expected,wins) in [("STUDIO_REMATCH_OPENING",1),("STUDIO_REMATCH_FINALE",2),("STUDIO_REMATCH_FINALE",3)] {
            g.vs_seeker_steps=100;
            let index=g.bag.slots.iter().position(|(n,_)|n=="VS_SEEKER").unwrap();
            assert!(g.use_bag_item_on(index,0).contains("responding"));
            assert!(g.rematch_ready.iter().any(|n|n=="YOUNGSTER_CALVIN"));
            assert_eq!(g.vs_seeker_steps,0);
            press(&mut g,GbButton::Up);press(&mut g,GbButton::A);
            assert_eq!(g.battle.as_ref().expect("authored rematch entered").trainer_id.as_deref(),Some(expected));
            run_battle_to_completion(&mut g);
            assert!(g.rematch_wins.iter().any(|(n,w)|n=="YOUNGSTER_CALVIN"&&*w==wins));
            assert!(g.rematch_wins.iter().any(|(n,w)|n=="YOUNGSTER_BEN"&&*w==7));
            assert!(!g.rematch_wins.iter().any(|(n,_)|n.starts_with("STUDIO_REMATCH_")));
            let saved=g.to_save();let mut resumed=game_on("Route3",29,11);
            resumed.load_save(&firered_data::SaveState::from_json(&saved.to_json()).unwrap());
            assert_eq!(resumed.rematch_wins,g.rematch_wins);g=resumed;
        }
    }
"""

def main():
    original=studio.ROOT
    with tempfile.TemporaryDirectory(prefix='.studio-trainer-runtime-',dir=original.parent.parent) as tmp:
        root=Path(tmp)/'firered';root.mkdir()
        for name in ('assets','crates','tools'):
            shutil.copytree(original/name,root/name,ignore=shutil.ignore_patterns('__pycache__','node_modules','target'))
        for name in ('Cargo.toml','Cargo.lock'):shutil.copy2(original/name,root/name)
        if (original/'third_party').exists():(root/'third_party').symlink_to(original/'third_party',target_is_directory=True)
        with patch.object(studio,'ROOT',root):
            old='TRAINER_STUDIO_LEGACY_COACH';new='TRAINER_STUDIO_FINAL_COACH'
            trainer=authoring.record_template('trainers','TRAINER_YOUNGSTER_BEN',old)
            script=dict(gap=None,runnable=True,stmts={'Studio_Runtime_Coach':[['trainerbattle_single',[old,'Studio_CoachGreeting','Studio_CoachGreeting']],['end',[]]]})
            authoring.save(dict(operations=[dict(action='create',table='trainers',id=old,value=trainer),dict(action='create',table='texts',id='Studio_CoachGreeting',value='A new challenge!$'),dict(action='create',table='scripts',id='Studio_Runtime_Coach',value=script)]),authoring.read()['revision'])
            authoring.save(dict(operations=[dict(action='rename',table='trainers',id=old,new_id=new)]),authoring.read()['revision'])
            authoring.save(dict(operations=[dict(action='clone',table='trainers',id='TRAINER_STUDIO_ERASE_OLD',template='TRAINER_YOUNGSTER_BEN'),dict(action='rename',table='trainers',id='TRAINER_STUDIO_ERASE_OLD',new_id='TRAINER_STUDIO_ERASE_FINAL'),dict(action='delete',table='trainers',id='TRAINER_STUDIO_ERASE_FINAL',save_policy='forget'),dict(action='clone',table='trainers',id='TRAINER_STUDIO_AFTER_ERASE',template='TRAINER_YOUNGSTER_BEN')]),authoring.read()['revision'])
            rematches=[dict(action='clone',table='trainers',id='TRAINER_'+name,template='TRAINER_YOUNGSTER_BEN') for name in ('STUDIO_REMATCH_OPENING','STUDIO_REMATCH_FINALE')]
            for base in ('YOUNGSTER_CALVIN','YOUNGSTER_BEN'):
                rematches.append(dict(action='put',table='rematches',id=base,value=dict(map='ROUTE3',stages=[base,'STUDIO_REMATCH_OPENING','STUDIO_REMATCH_FINALE'])))
            authoring.save(dict(operations=rematches),authoring.read()['revision'])
        source=root/'crates/firered-app/src/game/tests.rs'
        source.write_text(source.read_text()+'\n'+TRAINER_RENAME_TEST+DELETE_TEST+REMATCH_TEST)
        env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-authoring-runtime'))
        name='game::tests::studio_authored_trainer_rename_preserves_progress_and_script_battle'
        result=subprocess.run(['cargo','test','-p','firered-app','--lib','--no-default-features','--features','audio','game::tests::studio_authored_trainer_','--','--nocapture'],cwd=root,env=env,capture_output=True,text=True)
        print(result.stdout);print(result.stderr)
        if result.returncode or any(f'test {n} ... ok' not in result.stdout for n in (name,'game::tests::studio_authored_trainer_delete_forgets_progress_and_keeps_roster','game::tests::studio_authored_trainer_rematch_uses_saved_chain_and_tracks_owner')):raise SystemExit(result.returncode or 1)

if __name__=='__main__':main()
