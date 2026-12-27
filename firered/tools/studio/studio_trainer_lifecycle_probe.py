"""Trusted assertions for the unchanged ai-trainer-lifecycle proposal."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
PROBE = r'''
    #[test]
    fn studio_proposal_trainer_lifecycle() {
        let mut g=game_on("PalletTown",8,9);
        let mut saved=g.to_save();
        saved.defeated_trainers=vec!["STUDIO_AI_COACH_OLD".into(),"STUDIO_AI_COACH_SPARE".into(),"YOUNGSTER_BEN".into()];
        saved.rematch_wins=vec![("STUDIO_AI_COACH_OLD".into(),3),("STUDIO_AI_COACH_SPARE".into(),2),("YOUNGSTER_BEN".into(),1)];
        let before=saved.clone();g.load_save(&saved);assert_eq!(saved,before);
        let migrated=g.to_save();
        assert_eq!(migrated.defeated_trainers,vec!["STUDIO_AI_COACH_FINAL","YOUNGSTER_BEN"]);
        assert_eq!(migrated.rematch_wins,vec![("STUDIO_AI_COACH_FINAL".into(),3),("YOUNGSTER_BEN".into(),1)]);
        assert_eq!(migrated.party,saved.party);assert_eq!(migrated.bag,saved.bag);
        let mut resumed=game_on("PalletTown",8,9);resumed.load_save(&firered_data::SaveState::from_json(&migrated.to_json()).unwrap());
        assert_eq!(resumed.to_save().defeated_trainers,migrated.defeated_trainers);assert_eq!(resumed.to_save().rematch_wins,migrated.rematch_wins);
        let db=firered_data::trainers::TrainerDb::load();let trainer=db.get("STUDIO_AI_COACH_FINAL").unwrap();let source=db.get("YOUNGSTER_BEN").unwrap();
        assert_eq!(trainer.party.len(),source.party.len());
        for (actual,expected) in trainer.party.iter().zip(&source.party) { assert_eq!(actual.species,expected.species);assert_eq!(actual.level,expected.level); }
        assert!(db.get("STUDIO_AI_COACH_OLD").is_none());assert!(db.get("STUDIO_AI_COACH_SPARE").is_none());
        let mut fresh=game_on("PalletTown",8,9);assert!(fresh.start_script("Studio_AI_Coach_Battle",None));
        for _ in 0..200 {if fresh.battle.is_some(){break;}press(&mut fresh,GbButton::A);}
        assert_eq!(fresh.battle.as_ref().expect("AI script starts renamed trainer battle").trainer_id.as_deref(),Some("STUDIO_AI_COACH_FINAL"));
    }
'''

def install(root):
    path=root/'crates/firered-app/src/game/tests.rs'
    path.write_text(path.read_text()+'\n'+PROBE)
    return ['game::tests::studio_proposal_trainer_lifecycle']
