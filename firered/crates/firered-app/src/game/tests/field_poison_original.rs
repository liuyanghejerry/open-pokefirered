fn poison_original_cases(name:&str)->Vec<u8> {
    use std::io::Read;
    let bytes:&[u8]=match name {
        "damage"=>include_bytes!("../../../../../assets/field_poison_native/damage.bin.gz"),
        "tasks"=>include_bytes!("../../../../../assets/field_poison_native/tasks.bin.gz"),
        _=>unreachable!(),
    };
    let mut out=Vec::new();flate2::read::GzDecoder::new(bytes).read_to_end(&mut out).unwrap();out
}

#[test]
fn field_poison_original_all_117649_party_damage_results_match_complete_original_c() {
    let mut g=game_on("PalletTown",8,9);
    let template=g.party[0].clone();
    for (case,row) in poison_original_cases("damage").chunks_exact(14).enumerate() {
        g.party=(0..6).map(|i|{
            let kind=row[i];let mut m=template.clone();
            if kind==0 {m.species="NONE".into();}
            m.is_egg=kind==5;
            m.hp=if kind==0||kind==4 {0}else if kind==1||kind==2 {2}else {1};
            m.status=if (2..=5).contains(&kind) {Some(firered_data::StatusCondition::Poison)}
                else if kind==6 {Some(firered_data::StatusCondition::Burn)}else {None};m
        }).collect();
        g.sfx.clear();
        let fainted=g.do_field_poison_effect();
        assert_eq!(g.party.iter().map(|m|m.hp as u8).collect::<Vec<_>>(),row[6..12],"case {case}");
        assert_eq!(fainted,row[12]==2,"case {case}");
        assert_eq!(g.sfx.recent().iter().filter(|e|e.id==firered_data::sfx::SE_FIELD_POISON).count(),usize::from(row[13]),"case {case}");
    }
}

#[test]
fn field_poison_original_all_8192_callback_traces_match_complete_original_c() {
    use crate::field_tasks::Function;
    use super::field_message_game::BoxType;
    let mut g=game_on("PalletTown",8,9);let template=g.party[0].clone();
    let friendships=[0,4,50,100,199,200,255];
    for (case,row) in poison_original_cases("tasks").chunks_exact(483).enumerate() {
        g.native_init_field_message_box();g.native_field_tasks.reset();
        g.party=(0..6).map(|i|{
            let mut m=template.clone();let invalid=row[1]>>i&1!=0;
            m.is_egg=invalid&&(i+usize::from(row[2]))%2==0;
            if invalid&&!m.is_egg {m.species="NONE".into();}
            m.hp=if row[0]>>i&1!=0 {0}else {2};
            m.status=if row[0]>>i&1!=0 {Some(firered_data::StatusCondition::Poison)}else {None};
            m.friendship=friendships[(usize::from(row[0])+i)%7];m
        }).collect();
        g.script_run=Some(ScriptRun {ram:Default::default(),engine:ScriptEngine::Legacy,
            label:"EventScript_FieldPoison".into(),owner:None,frames:vec![],last_trainer:None,
            text_pointer:None,wait:ScriptWait::FieldPoison,delay:0});
        g.vars.set("VAR_RESULT",0xbeef);
        let id=g.native_field_tasks.pool.create(Function::FieldPoisonWhiteOut,80);
        for (frame,want) in row[3..].chunks_exact(15).enumerate() {
            // Declared message-visibility I/O facade, identical to original C
            // runner. Actual printer/key ownership is checked separately below.
            g.native_field_message.box_type=if frame%3==2 {BoxType::Hidden}else {BoxType::Normal};
            if g.native_field_tasks.pool.slots[id as usize].active {g.run_field_poison_whiteout_task(id);}
            let t=&g.native_field_tasks.pool.slots[id as usize];
            assert_eq!([t.data[0],t.data[1]],[i16::from_le_bytes([want[0],want[1]]),i16::from_le_bytes([want[2],want[3]])],"case {case} frame {frame}");
            assert_eq!(t.active,want[4]!=0,"case {case} frame {frame}");
            assert_eq!(g.vars.get("VAR_RESULT"),u16::from_le_bytes([want[5],want[6]]),"case {case} frame {frame}");
            let mask=g.party.iter().enumerate().fold(0u8,|mask,(i,m)|mask|if m.status==Some(firered_data::StatusCondition::Poison){1<<i}else{0});
            assert_eq!(mask,want[7],"case {case} frame {frame}");
            assert_eq!(g.party.iter().map(|m|m.friendship).collect::<Vec<_>>(),want[8..14],"case {case} frame {frame}");
            assert_eq!(g.script_run.as_ref().unwrap().wait==ScriptWait::FieldPoison,want[14]!=0,"case {case} frame {frame}");
        }
    }
}

#[test]
fn field_poison_original_two_faints_wait_for_each_actual_raw_box_before_result() {
    let mut g=game_on("PalletTown",8,9);
    g.party[0].hp=1;g.party[0].status=Some(firered_data::StatusCondition::Poison);
    g.party[0].friendship=200;
    let mut second=Mon::new(&g.pokedex,"PIDGEY",5,&["TACKLE"]);
    second.hp=1;second.status=Some(firered_data::StatusCondition::Poison);second.friendship=100;
    g.party.push(second);g.party.push(Mon::new(&g.pokedex,"RATTATA",5,&["TACKLE"]));
    g.vars.set("VAR_RESULT",0xbeef);g.vars.set("VAR_POISON_STEP_COUNTER",4);
    step(&mut g,GbButton::Right,STEP);
    assert_eq!(field082_read_text(&mut g,"EventScript_FieldPoison").trim(),"CHARMANDER fainted‥");
    assert_eq!(g.party[0].status,None);assert_eq!(g.party[0].friendship,190);
    assert_eq!(g.party[1].status,Some(firered_data::StatusCondition::Poison),"later mon is not cured early");
    assert_eq!(g.party[1].friendship,100);assert_eq!(g.vars.get("VAR_RESULT"),0xbeef);
    let mut saw_second=false;
    for _ in 0..2000 {
        if field082_text_now(&g).is_some_and(|t|t.contains("PIDGEY fainted")) {saw_second=true;break;}
        field082_text_step(&mut g);
    }
    assert!(saw_second,"second faint has its own published raw message");
    assert_eq!(g.party[1].status,None);assert_eq!(g.party[1].friendship,95);
    assert_eq!(g.vars.get("VAR_RESULT"),0xbeef,"task has not answered while second box is open");
    field082_finish(&mut g,"EventScript_FieldPoison");
    assert_eq!(g.vars.get("VAR_RESULT"),0);assert_eq!(g.whiteouts,0);
}

#[test]
fn field_poison_original_egg_does_not_prevent_whiteout_and_is_not_cured() {
    let mut g=game_on("PalletTown",8,9);
    g.party[0].hp=1;g.party[0].status=Some(firered_data::StatusCondition::Poison);
    let mut egg=Mon::new(&g.pokedex,"PIDGEY",5,&["TACKLE"]);egg.is_egg=true;
    let hp=egg.hp;g.party.push(egg);g.vars.set("VAR_POISON_STEP_COUNTER",4);
    step(&mut g,GbButton::Right,STEP);
    let mut faint_texts=Vec::new();let mut saw_loss=false;
    for _ in 0..8000 {
        if let Some(t)=field082_text_now(&g) {
            if t.contains(" fainted")&&!faint_texts.contains(&t){faint_texts.push(t.clone());}
            if t.contains("is out of usable") {saw_loss=true;}
        }
        if g.whiteouts>0 {break;}
        field082_text_step(&mut g);
    }
    assert_eq!(g.whiteouts,1,"a healthy egg is not a usable party member");
    assert_eq!(faint_texts.len(),1);assert!(faint_texts[0].contains("CHARMANDER"));
    assert!(saw_loss);assert!(g.party[1].is_egg);assert_eq!(g.party[1].hp,hp);
}
