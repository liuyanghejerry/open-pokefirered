//! Summary regression tests.

use super::*;

#[test]
fn live_full_move_learning_pauses_doubles_and_updates_only_the_recipient() {
    let d=dex();let c=chart();let growth=firered_data::Growth::load();
    for (active,temporary) in [(Some(0),0),(Some(1),0),(Some(1),1),(Some(1),2),(None,0)] {
        let mut recipient=Mon::new(&d,"CHARMANDER",18,&["DIVE","GROWL","EMBER","METAL_CLAW"]);
        recipient.nickname="FLAME".into();recipient.exp=growth.exp_for_level("CHARMANDER",19)-1;
        recipient.pp_ups=[3,1,2,3];
        if active.is_none() {recipient.held_item=Some("EXP_SHARE".into());}
        let party=vec![Mon::new(&d,"SQUIRTLE",40,&["TACKLE"]),
            Mon::new(&d,"PIDGEY",40,&["TACKLE"]),recipient];
        let mut b=DoubleBattle::new_trainer(&d,&party,"TEST","TEST",1,
            vec![Mon::new(&d,"RATTATA",5,&["TACKLE"]),Mon::new(&d,"PIDGEY",5,&["TACKLE"])],42);
        b.messages.clear();b.phase=DPhase::Resolve;b.sent_in.fill(false);
        if let Some(slot)=active {
            b.player[slot]=DoubleBattler::new(party[2].clone());b.slot_party_index[slot]=2;b.sent_in[2]=true;
            if temporary==1 {b.player[slot].mon.moves[1]=("TWISTER".into(),5);}
            if temporary==2 {b.player[slot].transformed=true;b.player[slot].pre_transform=Some(party[2].clone());}
        }
        let before:Vec<_>=b.player.iter().map(|b|b.mon.moves.clone()).collect();
        b.grant_faint_exp(&d,"RATTATA",5);b.take_sfx_requests();
        let mut input=InputState::default();
        for _ in 0..100 {
            if b.move_learn.is_some() {break;}
            input.begin_frame();input.press(GbButton::A);b.update_ui(&d,&c,&input);input.release(GbButton::A);
        }
        assert_eq!(b.move_learn,Some((2,"SMOKESCREEN".into())));assert!(b.exp_learns.is_empty());
        let messages=b.messages.clone();let clock=b.box_entry_t;
        for _ in 0..120 {assert!(b.update_ui(&d,&c,&InputState::default()));}
        assert_eq!(b.messages,messages);assert_eq!(b.box_entry_t,clock);assert_eq!(b.phase,DPhase::Resolve);
        assert!(!b.finish_move_learning(Some(0),&d),"eight-HM guard rejects DIVE");
        assert_eq!(b.move_learn,Some((2,"SMOKESCREEN".into())));
        assert!(b.finish_move_learning(Some(1),&d));
        assert_eq!(b.player_party[2].moves[1],("SMOKESCREEN".into(),20));
        assert_eq!(b.player_party[2].pp_ups,[3,0,2,3]);
        for slot in 0..2 {
            if active==Some(slot) && temporary==0 {assert_eq!(b.player[slot].mon.moves[1],("SMOKESCREEN".into(),20));}
            else {assert_eq!(b.player[slot].mon.moves,before[slot]);}
        }
        if let Some(slot)=active {
            assert_eq!(b.player[slot].party_moves[1].0,"SMOKESCREEN");
            if temporary==2 {assert_eq!(b.player[slot].pre_transform.as_ref().unwrap().moves[1].0,"SMOKESCREEN");}
        }
        let mut seen=Vec::new();
        for _ in 0..2000 {
            if b.phase!=DPhase::Resolve {break;}
            seen.push(b.messages[0].clone());
            input.begin_frame();input.press(GbButton::A);b.update_ui(&d,&c,&input);input.release(GbButton::A);
        }
        assert_eq!(b.phase,DPhase::Choose {slot:0});
        for page in ["1, 2, and… … … Poof!","FLAME forgot\nGROWL.","And…","FLAME learned\nSMOKESCREEN!"] {
            assert!(seen.iter().any(|p|p==page),"missing success page {page}");
        }
    }
}

#[test]
fn summary_indicators_double_exp_uses_cured_pokerus_on_active_and_share_recipients() {
    let d=dex();
    for index in 0..3 {for (raw,macho,speed_ev) in [(0,false,1),(0x31,false,2),(0x10,false,2),(0x10,true,4)] {
        let mut party=vec![Mon::new(&d,"CHARMANDER",50,&["SCRATCH"]),
            Mon::new(&d,"SQUIRTLE",50,&["TACKLE"]),Mon::new(&d,"PIDGEY",50,&["TACKLE"])];
        party[index].pokerus=raw;party[index].markings=0xb7;
        if macho {party[index].held_item=Some("MACHO_BRACE".into());}
        // An EXP SHARE bench recipient uses the same EV route as an active slot.
        if index==2 {party[index].held_item=Some("EXP_SHARE".into());}
        let mut b=DoubleBattle::new_trainer(&d,&party,"TEST","TEST",1,
            vec![Mon::new(&d,"RATTATA",2,&["TACKLE"]),Mon::new(&d,"PIDGEY",2,&["TACKLE"])],42);
        b.messages.clear();b.phase=DPhase::Resolve;b.sent_in.fill(false);
        if index<2 {b.sent_in[index]=true;}
        b.grant_faint_exp(&d,"RATTATA",2);
        assert_eq!(b.player_party[index].evs,[0;6]);
        for _ in 0..200 {if b.phase!=DPhase::Resolve {break;}b.page();}
        let expected=if index==2 && macho {2} else {speed_ev};
        assert_eq!(b.player_party[index].evs,[0,0,0,expected,0,0]);
        assert_eq!((b.player_party[index].markings,b.player_party[index].pokerus),(0xb7,raw));
        if index<2 {b.store_battler(index);b.sync_party_row_from_live(index);}
        assert_eq!((b.player_party[index].markings,b.player_party[index].pokerus),(0xb7,raw));
    }}
}
