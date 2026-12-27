"""Fixed trusted assertions for the ai-rematch example, never model-provided code."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
PROBE=r'''
    #[test]
    fn studio_proposal_rematch_stages_win_and_persist() {
        let mut g=game_on("Route3",29,11);
        g.party=vec![firered_data::Mon::new(&g.pokedex,"CHARIZARD",80,&["FLAMETHROWER"])];
        g.defeated_trainers.push("STUDIO_AI_REMATCH_BASE".into());
        g.rematch_wins=vec![("STUDIO_AI_REMATCH_BASE".into(),0),("YOUNGSTER_BEN".into(),7)];
        // Place the authored chain on the nearby test NPC; its original
        // trainer is deliberately not used to qualify this custom chain.
        let npc=g.npcs.iter_mut().find(|n|n.trainer_id.as_deref()==Some("YOUNGSTER_CALVIN")).unwrap();
        npc.trainer_id=Some("STUDIO_AI_REMATCH_BASE".into());
        npc.script="Studio_AI_Rematch_Entry".into();
        g.bag.add("VS_SEEKER",1);
        let db=firered_data::TrainerDb::load();
        for (id,level) in [("STUDIO_AI_REMATCH_BASE",3),("STUDIO_AI_REMATCH_FIRST",5),("STUDIO_AI_REMATCH_FINAL",8)] {
            let row=db.get(id).unwrap();assert_eq!(row.party.len(),1);assert_eq!(row.party[0].species,"PIDGEY");assert_eq!(row.party[0].level,level);assert_eq!(row.party[0].moves,vec!["TACKLE"]);assert!(row.party[0].held_item.is_none());
        }
        for (stage,level,wins) in [("STUDIO_AI_REMATCH_FIRST",5,1),("STUDIO_AI_REMATCH_FINAL",8,2),("STUDIO_AI_REMATCH_FINAL",8,3)] {
            assert!(g.rematch_ready.is_empty());
            assert_eq!(g.vs_seeker_steps,0);
            let index=g.bag.slots.iter().position(|(n,_)|n=="VS_SEEKER").unwrap();
            assert!(g.use_bag_item_on(index,0).contains("isn't charged"));
            for step in 0..100 {
                let (button,x)=if step%2==0 {(GbButton::Left,28)} else {(GbButton::Right,29)};
                let mut input=InputState::new();input.press(button);
                for _ in 0..64 {input.begin_frame();g.update(&input);if g.vs_seeker_steps==step+1 {break;}}
                input.release(button);input.begin_frame();g.update(&input);
                assert_eq!(g.actor.tile(),(x,11),"charge walk step {step}");
                assert_eq!(g.vs_seeker_steps,step+1,"completed movement charges once");
            }
            assert!(g.use_bag_item_on(index,0).contains("responding"));
            assert_eq!(g.vs_seeker_steps,0);
            assert!(g.rematch_ready.contains(&"STUDIO_AI_REMATCH_BASE".into()));
            assert!(g.start_script("Studio_AI_Rematch_Entry",None));
            for _ in 0..100 {if g.battle.is_some(){break;}press(&mut g,GbButton::A);}
            let b=g.battle.as_ref().expect("AI-authored rematch starts");assert_eq!(b.trainer_id.as_deref(),Some(stage));assert_eq!(b.enemy.level,level);assert!(b.trainer_defeat_text.as_ref().unwrap().contains("WELL PLAYED"));
            run_battle_to_completion(&mut g);
            assert!(g.rematch_wins.iter().any(|(n,w)|n=="STUDIO_AI_REMATCH_BASE"&&*w==wins));
            assert!(g.rematch_wins.iter().any(|(n,w)|n=="YOUNGSTER_BEN"&&*w==7));assert!(!g.rematch_wins.iter().any(|(n,_)|n==stage));
            let saved=g.to_save();let mut resumed=game_on("Route3",29,11);resumed.load_save(&firered_data::SaveState::from_json(&saved.to_json()).unwrap());assert_eq!(resumed.rematch_wins,g.rematch_wins);assert_eq!(resumed.to_save().party,saved.party);g=resumed;
            let npc=g.npcs.iter_mut().find(|n|n.trainer_id.as_deref()==Some("YOUNGSTER_CALVIN")).unwrap();
            npc.trainer_id=Some("STUDIO_AI_REMATCH_BASE".into());npc.script="Studio_AI_Rematch_Entry".into();
        }
    }
'''
# Saved NPC binding and first encounter: no runtime identity/defeat injection.
FULL_PROBE=r'''
    #[test]
    fn studio_proposal_rematch_encounter_and_reloads() {
        let mut g=game_on("Route3",29,11);
        g.party=vec![firered_data::Mon::new(&g.pokedex,"CHARIZARD",80,&["FLAMETHROWER"])];
        assert!(!g.defeated_trainers.contains(&"STUDIO_AI_REMATCH_BASE".into()));
        assert!(g.npcs.iter().any(|n|n.trainer_id.as_deref()==Some("STUDIO_AI_REMATCH_BASE")&&n.script=="Studio_AI_Rematch_Encounter"));
        press(&mut g,GbButton::Up);press(&mut g,GbButton::A);
        for _ in 0..100 {if g.battle.is_some(){break;}press(&mut g,GbButton::A);}
        assert_eq!(g.battle.as_ref().expect("persisted NPC initial encounter").trainer_id.as_deref(),Some("STUDIO_AI_REMATCH_BASE"));
        assert!(g.battle.as_ref().unwrap().trainer_defeat_text.as_ref().unwrap().contains("WELL PLAYED"));
        run_battle_to_completion(&mut g);
        for _ in 0..100 {if g.script_run.is_none()&&g.dialogue.is_none(){break;}press(&mut g,GbButton::A);}
        assert!(g.script_run.is_none()&&g.dialogue.is_none(),"NPC exchange finishes normally");
        assert!(g.defeated_trainers.contains(&"STUDIO_AI_REMATCH_BASE".into()));
        assert_eq!(g.rematch_wins.iter().find(|(n,_)|n=="STUDIO_AI_REMATCH_BASE").map(|(_,w)|*w),Some(0));
        g.rematch_wins.push(("YOUNGSTER_BEN".into(),7));
        g.bag.add("VS_SEEKER",1);
        let db=firered_data::TrainerDb::load();
        for (id,level) in [("STUDIO_AI_REMATCH_BASE",3),("STUDIO_AI_REMATCH_FIRST",5),("STUDIO_AI_REMATCH_FINAL",8)] {
            let row=db.get(id).unwrap();assert_eq!(row.party.len(),1);assert_eq!(row.party[0].species,"PIDGEY");assert_eq!(row.party[0].level,level);assert_eq!(row.party[0].moves,vec!["TACKLE"]);assert!(row.party[0].held_item.is_none());
        }
        for (stage,level,wins) in [("STUDIO_AI_REMATCH_FIRST",5,1),("STUDIO_AI_REMATCH_FINAL",8,2),("STUDIO_AI_REMATCH_FINAL",8,3)] {
            assert!(g.rematch_ready.is_empty());
            assert_eq!(g.vs_seeker_steps,0);
            let index=g.bag.slots.iter().position(|(n,_)|n=="VS_SEEKER").unwrap();
            assert!(g.use_bag_item_on(index,0).contains("isn't charged"));
            for step in 0..100 {
                let (button,x)=if step%2==0 {(GbButton::Left,28)} else {(GbButton::Right,29)};
                let mut input=InputState::new();input.press(button);
                for _ in 0..64 {input.begin_frame();g.update(&input);if g.vs_seeker_steps==step+1 {break;}}
                input.release(button);input.begin_frame();g.update(&input);
                assert_eq!(g.actor.tile(),(x,11),"charge walk step {step}");
                assert_eq!(g.vs_seeker_steps,step+1,"completed movement charges once");
            }
            assert!(g.use_bag_item_on(index,0).contains("responding"));
            assert_eq!(g.vs_seeker_steps,0);
            assert!(g.rematch_ready.contains(&"STUDIO_AI_REMATCH_BASE".into()));
            press(&mut g,GbButton::Up);press(&mut g,GbButton::A);
            for _ in 0..100 {if g.battle.is_some(){break;}press(&mut g,GbButton::A);}
            let b=g.battle.as_ref().expect("AI-authored rematch starts");assert_eq!(b.trainer_id.as_deref(),Some(stage));assert_eq!(b.enemy.level,level);assert!(b.trainer_defeat_text.as_ref().unwrap().contains("WELL PLAYED"));
            run_battle_to_completion(&mut g);
        for _ in 0..100 {if g.script_run.is_none()&&g.dialogue.is_none(){break;}press(&mut g,GbButton::A);}
        assert!(g.script_run.is_none()&&g.dialogue.is_none(),"NPC exchange finishes normally");
            assert!(g.rematch_wins.iter().any(|(n,w)|n=="STUDIO_AI_REMATCH_BASE"&&*w==wins));
            assert!(g.rematch_wins.iter().any(|(n,w)|n=="YOUNGSTER_BEN"&&*w==7));assert!(!g.rematch_wins.iter().any(|(n,_)|n==stage));
            let saved=g.to_save();let mut resumed=game_on("Route3",29,11);resumed.load_save(&firered_data::SaveState::from_json(&saved.to_json()).unwrap());assert_eq!(resumed.rematch_wins,g.rematch_wins);assert_eq!(resumed.to_save().party,saved.party);g=resumed;
            assert!(g.npcs.iter().any(|n|n.trainer_id.as_deref()==Some("STUDIO_AI_REMATCH_BASE")&&n.script=="Studio_AI_Rematch_Encounter"));
        }
        // A saved replacement script may deliberately remove all battles.
        assert!(firered_data::object_scripts::is_authored("Studio_AI_Peaceful_Trainer"));
        g.teleport(17,5);g.rematch_ready=vec!["YOUNGSTER_BEN".into()];
        assert!(g.npcs.iter().any(|n|n.trainer_id.as_deref()==Some("YOUNGSTER_BEN")&&n.script=="Studio_AI_Peaceful_Trainer"));
        let before=g.vars.get("VAR_0x8000");
        let mut input=InputState::new();
        for _ in 0..600 {input.begin_frame();g.update(&input);}
        assert!(g.has_flag("FLAG_STUDIO_PEACEFUL_TRAINER"));assert!(g.battle.is_none());
        assert_eq!(g.vars.get("VAR_0x8000"),before.wrapping_add(1));
        assert!(g.sight_anim.is_none()&&g.script_run.is_none());
        assert_eq!(g.rematch_ready,vec!["YOUNGSTER_BEN"]);
        g.enter_map("PewterCity_Mart",2,5);
        press(&mut g,GbButton::Up);press(&mut g,GbButton::A);
        assert!(g.has_flag("FLAG_STUDIO_CUSTOM_CLERK"));assert!(g.shop.is_none());
    }
'''

def install(root):
    full='Studio_AI_Rematch_Encounter' in (root/'assets/scripts/objects.json').read_text()
    probe=FULL_PROBE if full else PROBE
    path=root/'crates/firered-app/src/game/tests.rs'
    path.write_text(path.read_text()+'\n'+probe)
    return ['game::tests::'+('studio_proposal_rematch_encounter_and_reloads' if full else 'studio_proposal_rematch_stages_win_and_persist')]
