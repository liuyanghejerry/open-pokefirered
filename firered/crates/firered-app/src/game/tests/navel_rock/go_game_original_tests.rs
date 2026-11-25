// New Game::tests child, not a standalone component shortcut. Root registers.
use super::*;
use crate::{battle_sendout::TaskFunction,field_tasks::Function};
use serde_json::Value;
const VECTORS:&str=include_str!("../../../../../../../assets/recreation-navel-rock/drafts/battle-sendout-go-native-next-001/original-go-vectors.json");
fn step(g:&mut FireRedGame,keys:&[GbButton]) {
    let mut input=InputState::new();input.begin_frame();for &key in keys{input.press(key);}g.update(&input);
}
fn owner(g:&FireRedGame)->Value{g.battle.as_ref().unwrap().native_sendout_debug().unwrap()}
fn printer(g:&FireRedGame)->Value{g.battle.as_ref().unwrap().native_text_debug().unwrap()}
#[test]
fn intro_go_actual_game_raw_template_same_exec_bit_and_eos_director_boundaries() {
    let vectors:Vec<Value>=serde_json::from_str(VECTORS).unwrap();
    for legendary in [false,true] {for option in 0..=2 {
        let mut g=game_on("Route1",12,6);g.text_speed=option;
        // Initial precondition only; eleven-byte compatibility nickname is
        // deliberate: original StringGet_Nickname must bound it to ten.
        let vector=&vectors[7];assert_eq!(vector["nickname"],"ABCDEFGHIJK");
        g.party[0].nickname="ABCDEFGHIJK".into();
        g.pending_encounter=Some((if legendary{"HO_OH"}else{"RATTATA"}.into(),if legendary{70}else{2}));
        g.legendary_battle=legendary;
        let mut handoff=false;
        for cb in 0..2500 {
            // Actual initialization and wild greeting precede automatic Go.
            step(&mut g,if cb&1==0{&[GbButton::A]}else{&[]});
            if g.battle.as_ref().and_then(|b|b.single_opening_debug())
                .is_some_and(|o|o["stage"]=="PlayerThrow"){handoff=true;break;}
        }
        assert!(handoff,"no native post-greeting owner");
        let flags=(if legendary{0x42000}else{0})|4;let mut observed_eos=false;
        for _ in 0..2000 {
            step(&mut g,&[]);let state=owner(&g);assert_eq!(state["flags"],flags);
            if g.battle.as_ref().unwrap().single_opening_debug().unwrap()["stage"]!="PlayerThrow"{continue;}
            assert_eq!(state["exec"],1,"actual Go command owns the same native battler exec bit");
            assert_eq!(state["completed"],2);assert_eq!(state["controllers"][0],"WaitTextPrinter");
            let expected=vector["expanded_original"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as u8).collect::<Vec<_>>();
            assert_eq!(g.battle.as_ref().unwrap().debug_native_message_raw_for_name_test(),Some(expected));
            let text=printer(&g);assert_eq!(text["string_id"],1);assert_eq!(text["waiting_new_ab"],false);
            if text["active"]==false {
                assert_eq!(text["controller_pending"],true,"actual EOS callback has not run next CB1 controller");
                observed_eos=true;break;
            }
        }
        assert!(observed_eos,"automatic Go EOS not observed with actual empty updates");
        let old=(g.debug_server_state(),g.sfx.frame(),g.sfx.total());
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        g.draw(&mut fb);let pixels=fb.data.clone();g.draw(&mut fb);assert_eq!(fb.data,pixels);
        assert_eq!((g.debug_server_state(),g.sfx.frame(),g.sfx.total()),old,"draw cannot clear printer/exec or advance director");
        step(&mut g,&[]);let cleared=owner(&g);
        assert_eq!(g.battle.as_ref().unwrap().single_opening_debug().unwrap()["stage"],"PlayerThrow","director before controller must still wait this CB1");
        assert_eq!(cleared["exec"],0);assert_eq!(cleared["completed"],3);
        assert_eq!(cleared["controllers"][0],"RunCommand");assert_eq!(printer(&g)["controller_pending"],false);
        assert!(!g.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==Function::Battle(TaskFunction::StartPlayerSendout)));
        step(&mut g,&[]);let sent=owner(&g);
        assert_eq!(g.battle.as_ref().unwrap().single_opening_debug().unwrap()["stage"],"Finish");assert_eq!(sent["exec"],1);assert_eq!(sent["completed"],2);
        let task=g.native_field_tasks.pool.slots.iter().find(|t|t.active&&t.function==Function::Battle(TaskFunction::StartPlayerSendout)).unwrap();
        assert_eq!(task.data[1],1,"actual same-CB RunTasks begins real native task");
    }}
}
