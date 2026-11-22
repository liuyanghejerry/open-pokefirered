// Controlled native-window integration fixtures. These are not mainline proof.
#[test]
fn shop_return_uses_same_native_window_zero_requested_font_and_saved_speed() {
    for font in [4,5] {for option in [0,1,2,255] {
        let mut g=shop_buy_open();g.text_speed=option;
        g.shop.as_mut().unwrap().mart_font=font;
        press(&mut g,GbButton::B);
        assert_eq!(g.shop.as_ref().unwrap().phase,shop_menu::ShopPhase::BuyExitFade);
        field029_wait_until(&mut g,"native return window0 registration",|g|g.shop.as_ref().unwrap().return_message_started);
        let field=g.native_field_message.debug();
        assert_eq!(field["registrations"],1,"InitOverworldBgs retired the old field printer");
        assert_eq!(field["printer"]["glyph_font"],font);
        assert_eq!(field["printer"]["raw"],serde_json::json!(firered_data::field_text_native::source("gText_AnythingElseICanHelp").unwrap()));
        assert_eq!(g.text_speed,if option>2 {1}else{option});
        assert_eq!(field["printer"]["speed"],match option {0=>7,2=>0,_=>3});
        assert_eq!(field["printer"]["copies"],2,"Draw(TRUE) plus COPYWIN_FULL");
        assert_eq!(field["script_owner"],serde_json::Value::Null,"item-message callback owns the printer");
        assert!(!g.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==crate::field_tasks::Function::DrawFieldMessage),
                "DisplayItemMessageOnField does not create Task80 after the real ResetTasks");
    }}
}
#[test]
fn shop_return_eos_new_keys_follow_original_live_task_traversal() {
    for button in [GbButton::A,GbButton::B] {
        let mut g=shop_buy_open();let before=(g.money,g.bag.slots.clone());
        press(&mut g,GbButton::B);
        field029_wait_until(&mut g,"return printer",|g|g.shop.as_ref().unwrap().return_message_started);
        let pc=g.script_run.as_ref().unwrap().frames.clone();
        for _ in 0..2000 {
            let mut input=InputState::new();init_keys();input.press(button);g.update(&input);
            if g.shop.as_ref().is_none_or(|s|s.phase!=shop_menu::ShopPhase::ReturnMessage) {break;}
        }
        // Independently executed shop.c/menu.c/task.c confirms that the new
        // task8 follows the destroyed printer task in this SAME RunTasks.
        // See shop_field's complete original-C NEW-key matrix.
        if button==GbButton::A {
            let shop=g.shop.as_ref().unwrap();
            assert_eq!(shop.phase,shop_menu::ShopPhase::EntryFade);
            assert_eq!(shop.entry_cursor,0);
            assert!(!g.script_input_context_enabled());
        } else {
            assert!(g.shop.is_none());
            assert!(g.script_input_context_enabled() && g.field_controls_locked());
        }
        assert_eq!(g.script_run.as_ref().unwrap().frames,pc,"task cannot execute farewell bytecode");
        assert_eq!((g.money,g.bag.slots.clone()),before);
        assert_eq!(g.native_field_message.debug()["printer"]["active"],false);
    }
}
#[test]
fn shop_return_eos_held_keys_are_not_new_menu_choices() {
    for button in [GbButton::A,GbButton::B] {
        let mut g=shop_buy_open();
        press(&mut g,GbButton::B);
        field029_wait_until(&mut g,"return printer",|g|g.shop.as_ref().unwrap().return_message_started);
        let mut input=InputState::new();init_keys();input.press(button);
        for _ in 0..2000 {
            g.update(&input);input.begin_frame();
            if g.shop.as_ref().unwrap().phase==shop_menu::ShopPhase::Entry {break;}
        }
        assert_eq!(g.shop.as_ref().unwrap().phase,shop_menu::ShopPhase::Entry);
        g.update(&input);
        assert_eq!(g.shop.as_ref().unwrap().phase,shop_menu::ShopPhase::Entry,"held A/B is not a new edge");
        idle_frames(&mut g,1);press(&mut g,button);
        if button==GbButton::A {
            assert_eq!(g.shop.as_ref().unwrap().phase,shop_menu::ShopPhase::EntryFade);
        } else {assert!(g.shop.is_none());}
    }
}
#[test]
fn shop_return_text_keeps_the_native_window_visible_until_the_real_farewell_replaces_it() {
    let mut g=shop_buy_open();press(&mut g,GbButton::B);
    field029_wait_until(&mut g,"return text callback",|g|g.shop.as_ref().unwrap().phase==shop_menu::ShopPhase::Entry);
    idle_frames(&mut g,1);
    let field=g.native_field_message.debug();
    assert_eq!(field["frame_visible"],"Dialogue");assert_eq!(field["printer"]["visible"],true);
    assert_eq!(field["printer"]["active"],false);
    press(&mut g,GbButton::B);assert!(g.shop.is_none());
    field029_wait_until(&mut g,"actual clerk farewell replaces return text",|g| {
        let d=g.native_field_message.debug();d["printer"]["raw"]!=field["printer"]["raw"]
    });
    assert_ne!(g.native_field_message.debug()["printer"]["raw"],field["printer"]["raw"]);
}
#[test]
fn shop_return_rebuilds_field_and_waits_for_old_weather_state_without_resuming_the_shop_vm() {
    // Callback counts from CB2_ReturnToField, ReturnToFieldLocal states0..4,
    // Task_WeatherInit/Main80, normal fade finishing tail, then task8's next
    // observation. Weather FOG_HORIZONTAL takes one extra weather pass.
    for (weather,callbacks) in [(0,30),(3,24),(6,25)] {
        let mut g=shop_buy_open();g.field_weather=weather;
        let frames=g.script_run.as_ref().unwrap().frames.clone();
        let status=g.native_script.status;
        press(&mut g,GbButton::B);
        field029_wait_until(&mut g,"BUY exit fade and callback handoff",|g|
            g.shop.as_ref().unwrap().phase==shop_menu::ShopPhase::ReturnMessage);
        let mut states=std::collections::BTreeSet::new();let mut started=None;
        for n in 1..=100 {
            let r=g.shop.as_ref().unwrap().returning.as_ref().unwrap();states.insert(r.state);
            assert!(!g.shop.as_ref().unwrap().return_message_started);
            idle_frames(&mut g,1);
            assert_eq!(g.script_run.as_ref().unwrap().frames,frames,"return loader must retain the shop caller");
            assert_eq!(g.native_script.status,status,"shop callback must not run ContinueScript");
            if g.shop.as_ref().unwrap().return_message_started {started=Some(n);break;}
            if g.shop.as_ref().unwrap().returning.as_ref().unwrap().state>=1 {
                assert_eq!(g.native_field_message.debug()["printer"],serde_json::Value::Null,
                           "no return text may run during loading/weather fade");
            }
        }
        assert_eq!(states.into_iter().collect::<Vec<_>>(),vec![0,1,2,3,4,5]);
        assert_eq!(started,Some(callbacks + 7),"weather{weather}: local field graphics reload crosses seven extra VBlanks");
        assert_eq!(g.shop.as_ref().unwrap().phase,shop_menu::ShopPhase::ReturnMessage);
        assert!(matches!(g.script_run.as_ref().unwrap().wait,ScriptWait::Shop));
    }
}
#[test]
fn shop_return_publishes_bg_and_obj_fade_banks_separately_on_the_reconstructed_field() {
    let mut g=shop_buy_open();g.field_weather=0;press(&mut g,GbButton::B);
    field029_wait_until(&mut g,"different published BG and OBJ fade passes",|g|
        g.shop.as_ref().unwrap().returning.as_ref().is_some_and(|r|r.state>=5&&r.visible.0!=r.visible.1));
    let returning=g.shop.as_mut().unwrap().returning.take().unwrap();
    let coefficients=returning.visible;assert_ne!(coefficients.0,coefficients.1);
    let config=dotzuki_engine::render_config::RenderConfig::new(240,160);
    let mut base=FrameBuffer::new(config,Rgba::BLACK);
    let cam_x=g.camera.position.x.round() as i32;let cam_y=g.camera.position.y.round() as i32;
    let bounds=(cam_x.div_euclid(MT)-1,cam_y.div_euclid(MT)-1,(cam_x+240).div_euclid(MT)+1,(cam_y+160).div_euclid(MT)+1);
    let mut banks=vec![false;240*160];
    g.draw_native_field_banked(&mut base,cam_x,cam_y,bounds,&[],None,Some(&mut banks));
    assert!(banks.iter().any(|b|*b));assert!(banks.iter().any(|b|!*b));
    g.shop.as_mut().unwrap().returning=Some(returning);
    let mut faded=FrameBuffer::new(config,Rgba::BLACK);g.draw(&mut faded);
    for ((p,b),actual) in base.data.chunks_exact(4).zip(banks).zip(faded.data.chunks_exact(4)) {
        let c=crate::fade::blend_rgb(Rgba::new(p[0],p[1],p[2],p[3]),crate::fade::FadeColor::Black,
            if b {coefficients.1}else{coefficients.0});
        assert_eq!(actual,&[c.r,c.g,c.b,c.a],"wrong field palette bank");
    }
}
