// Controlled fixture. Independently executed upstream C produces the palette
// values and callback boundaries; actual Game::update supplies this side.
#[test]
fn shop_transition_matches_all_original_callback_frames_and_palette_publications() {
    use shop_menu::ShopPhase as P;
    let mut g=shop_log_open();let mut input_reads=0;let mut exit=false;
    let before=(g.money,g.bag.slots.clone(),g.native_script.status);
    let frames=g.script_run.as_ref().unwrap().frames.clone();
    let csv=include_str!("../../../../../assets/shop_transition_native/cases.csv");
    for line in csv.lines().skip(1) {
        let row:Vec<u32>=line.split(',').map(|v|v.parse().unwrap()).collect();
        // The C fixture executes complete callbacks and uses a synchronous
        // graphics host. Replay every intervening hardware refresh as well.
        while g.shop.as_ref().unwrap().video.load_vblanks != 0 {
            g.update(&InputState::new());
            assert_eq!(g.shop.as_ref().unwrap().video.visible, (16,16));
        }
        let was_ready=g.shop.as_ref().unwrap().buy_ready();
        let mut input=InputState::new();init_keys();input.begin_frame();
        if row[0]==0 {input.press(GbButton::A);}
        if exit {input.press(GbButton::B);}
        g.update(&input);
        if was_ready {input_reads+=1;exit=true;}
        let s=g.shop.as_ref().unwrap();
        let phase=match s.phase {P::EntryFade=>1,P::BuyInit=>2,P::List=>3,P::BuyExitFade=>4,P::ReturnMessage=>5,_=>0};
        let color=|coeff|u32::from(crate::fade::blend5(255,0,coeff)>>3);
        let cpu=s.video.fade.as_ref().map_or((16,16),|f|(f.bg_coeff(),f.obj_coeff()));
        assert_eq!((phase,s.video.active() as u32),(row[1],row[3]),"frame{} {line}",row[0]);
        assert_eq!((color(cpu.0),color(cpu.1),color(s.video.visible.0),color(s.video.visible.1)),
            (row[4],row[5],row[6],row[7]),"frame{} PLTT {line}",row[0]);
        assert_eq!(s.buy_list.debug()["resources_loaded"],row[8]!=0,"frame{} resource lifetime",row[0]);
        assert_eq!(input_reads,row[9],"frame{} old-active input gate",row[0]);
        if phase==2 {assert_eq!(u32::from(s.video.init_state),row[2]);}
        assert_eq!(g.script_run.as_ref().unwrap().frames,frames,"shop retains original script");
        assert_eq!((g.money,g.bag.slots.clone(),g.native_script.status),before);
    }
    assert!(g.shop.as_ref().unwrap().return_callback_pending);
}

#[test]
fn shop_buy_loader_retires_old_field_tasks_before_any_field_callback() {
    let mut g=shop_log_open();press(&mut g,GbButton::A);
    while g.shop.as_ref().unwrap().phase==shop_menu::ShopPhase::EntryFade {idle_frames(&mut g,1);}
    assert_eq!(g.shop.as_ref().unwrap().phase,shop_menu::ShopPhase::BuyInit);
    // Declared task at the CB2 switch boundary. It would emit a wing sound on
    // its next callback, but original CB2_InitBuyMenu runs ResetTasks first.
    g.vars.set("VAR_0x8004",2);g.vars.set("VAR_0x8005",1);
    g.native_field_tasks.pool.create(crate::field_tasks::Function::WingFlapSound,8);
    let before=g.sfx.recent().iter().filter(|s|s.id==150).count();
    idle_frames(&mut g,1);
    assert_eq!(g.sfx.recent().iter().filter(|s|s.id==150).count(),before,
        "BUY's own callback cannot run the retired field before ResetTasks");
    assert_eq!(g.native_field_tasks.active_count(),0);
    assert_eq!(g.shop.as_ref().unwrap().video.init_state,1);
}

#[test]
fn shop_transition_blocks_a_b_and_directions_during_entry_and_buy_fade() {
    for button in [GbButton::A,GbButton::B,GbButton::Down,GbButton::Up] {
        let mut g=shop_log_open();press(&mut g,GbButton::A);
        let before=(g.money,g.bag.slots.clone());
        let mut locked=0;
        while !g.shop.as_ref().unwrap().buy_ready() {
            let mut input=InputState::new();init_keys();input.begin_frame();input.press(button);g.update(&input);
            let s=g.shop.as_ref().unwrap();assert_eq!(s.cursor,0);assert!(s.prompt.is_none());
            assert!(s.inventory.is_none());assert!(!s.return_message_started);
            locked+=1;assert!(locked<100);
        }
        assert!(locked>40);assert_eq!((g.money,g.bag.slots.clone()),before);
    }
}

#[test]
fn shop_transition_sell_allocates_only_after_field_fade_and_uses_native_bag_loader() {
    let mut g=shop_log_open();press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
    assert_eq!(g.shop.as_ref().unwrap().phase,shop_menu::ShopPhase::EntryFade);
    while g.shop.as_ref().unwrap().phase==shop_menu::ShopPhase::EntryFade {
        assert!(g.shop.as_ref().unwrap().inventory.is_none());idle_frames(&mut g,1);
    }
    assert_eq!(g.shop.as_ref().unwrap().phase,shop_menu::ShopPhase::SellInit);
    assert!(g.shop.as_ref().unwrap().inventory.is_none());
    idle_frames(&mut g,1);
    assert!(g.shop.as_ref().unwrap().inventory.is_some());
    assert!(!g.shop.as_ref().unwrap().inventory.as_ref().unwrap().ready());
    shop_sale_wait_ready(&mut g);
    assert!(g.shop.as_ref().unwrap().sell);
}

#[test]
fn shop_transition_exit_keeps_published_buy_scene_then_releases_it_at_black() {
    let mut g=shop_buy_open();idle_frames(&mut g,1);
    let config=dotzuki_engine::render_config::RenderConfig::new(240,160);
    let mut before=FrameBuffer::new(config,Rgba::BLACK);g.draw(&mut before);
    press(&mut g,GbButton::B);
    assert_eq!(g.shop.as_ref().unwrap().phase,shop_menu::ShopPhase::BuyExitFade);
    let mut after=FrameBuffer::new(config,Rgba::BLACK);g.draw(&mut after);
    assert_eq!(before.data,after.data,"B cannot release published BUY pixels before the fade");
    field029_wait_until(&mut g,"published unequal BUY palette groups",|g| {
        let v=&g.shop.as_ref().unwrap().video;v.visible.0>0&&v.visible.0!=v.visible.1
    });
    let mut faded=FrameBuffer::new(config,Rgba::BLACK);g.draw(&mut faded);
    let s=g.shop.as_ref().unwrap();let (bg,obj)=s.video.visible;
    // Original shop BG1 frame and OBJ item icon occupy disjoint pixels. Pick
    // a native icon opaque pixel, not a color-difference inference of its bank.
    let icon=s.items.icon(&s.stock[0]).unwrap();
    let p=(0..24).flat_map(|y|(0..24).map(move|x|(x,y))).find(|&(x,y)| {
        icon.pixel(x,y).is_some_and(|c|c[3]!=0&&c[0]>32)
    }).unwrap();
    let source=before.get_pixel(8+p.0 as u32,124+p.1 as u32).unwrap();
    assert_eq!(faded.get_pixel(8+p.0 as u32,124+p.1 as u32),Some(crate::fade::blend_rgb(source,crate::fade::FadeColor::Black,obj)));
    let source=before.get_pixel(232,120).unwrap();
    assert_eq!(faded.get_pixel(232,120),Some(crate::fade::blend_rgb(source,crate::fade::FadeColor::Black,bg)));
    field029_wait_until(&mut g,"release at black",|g|g.shop.as_ref().unwrap().returning.is_some());
    let s=g.shop.as_ref().unwrap();assert_eq!(s.video.visible,(16,16));assert!(s.buy_viewport.is_none());
    assert_eq!(s.buy_list.debug()["resources_loaded"],false);
    field029_wait_until(&mut g,"return inquiry to entry",|g|g.shop.as_ref().unwrap().phase==shop_menu::ShopPhase::Entry);
    press(&mut g,GbButton::A);
    assert_eq!(g.shop.as_ref().unwrap().video.visible,(0,0),
        "BeginNormalPaletteFade forced copy replaces the prior BUY exit's black PLTT");
}
