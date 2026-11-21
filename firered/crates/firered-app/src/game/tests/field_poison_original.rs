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
#[test]
fn walking_poison_mosaics_backgrounds_and_waits_before_the_wild_transition() {
    use dotzuki_engine::render_config::RenderConfig;
    let mut g = game_on("PalletTown", 9, 10);
    g.party[0].hp = 8;
    g.party[0].status = Some(firered_data::StatusCondition::Poison);
    g.vars.set("VAR_POISON_STEP_COUNTER", 4);
    assert!(!g.try_start_step_count_event(false));
    assert_eq!(g.party[0].hp, 7);
    assert!(g.native_field_tasks.poison_active());
    g.pending_encounter = Some(("RATTATA".into(), 3));
    for amplitude in [1,2,3,4,5,4,3,2,1,0,0] {
        g.update(&InputState::new());
        assert!(g.encounter_intro.is_none());
        assert_eq!(g.native_field_tasks.bg_mosaic, amplitude);
        if amplitude != 5 { continue; }
        let config = RenderConfig::new(240,160);
        let (cx,cy) = (g.camera.position.x.round() as i32,g.camera.position.y.round() as i32);
        let bounds = (cx.div_euclid(MT)-1,cy.div_euclid(MT)-1,
            (cx+240).div_euclid(MT)+1,(cy+160).div_euclid(MT)+1);
        let mut base = FrameBuffer::new(config.clone(),Rgba::BLACK);
        let mut mosaic = FrameBuffer::new(config,Rgba::BLACK);
        let mut base_obj = vec![false;240*160];
        let mut mosaic_obj = base_obj.clone();
        g.native_field_tasks.bg_mosaic = 0;
        g.draw_native_field_banked(&mut base,cx,cy,bounds,&[],None,Some(&mut base_obj));
        g.native_field_tasks.bg_mosaic = amplitude;
        g.draw_native_field_banked(&mut mosaic,cx,cy,bounds,&[],None,Some(&mut mosaic_obj));
        let mut changed_bg = 0;
        let mut checked_obj = 0;
        for i in 0..base_obj.len() {
            let (x,y) = (i%240,i/240);
            let origin = (y-y%6)*240 + x-x%6;
            let pixels = &mosaic.data[i*4..i*4+4];
            if base_obj[i] && mosaic_obj[i] {
                assert_eq!(pixels,&base.data[i*4..i*4+4]); checked_obj+=1;
            } else if !mosaic_obj[i] && !base_obj[origin] {
                assert_eq!(pixels,&base.data[origin*4..origin*4+4]);
                changed_bg+=usize::from(pixels!=&base.data[i*4..i*4+4]);
            }
        }
        assert!(checked_obj>50 && changed_bg>1000);
    }
    assert!(!g.native_field_tasks.poison_active());
    g.update(&InputState::new());
    assert!(g.encounter_intro.is_some());
}
