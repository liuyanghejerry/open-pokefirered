use super::*;

fn game() -> FireRedGame {
    let mut g = FireRedGame::new("CeladonCity_GameCorner").unwrap();
    g.button_mode = 1;
    g.set_flag("FLAG_SYS_POKEDEX_GET");
    g
}
fn frame(g: &mut FireRedGame, buttons: &[GbButton]) {
    let mut pad = InputState::new();
    for b in buttons { pad.press(*b); }
    g.update(&pad);
}
fn tap(g: &mut FireRedGame, b: GbButton) { frame(g, &[b]); frame(g, &[]); }
fn wait(g: &mut FireRedGame, condition: impl Fn(&FireRedGame)->bool) {
    for _ in 0..1200 { if condition(g) { return; } frame(g,&[]); }
    panic!("bounded Game callback wait: {}", g.debug_pokedex_screen());
}
fn open(g: &mut FireRedGame) {
    frame(g, &[]);
    tap(g, GbButton::Start);
    wait(g, |g| g.menu.as_ref().is_some_and(|m| !m.root_locked()));
    assert_eq!(g.menu.as_ref().unwrap().root_items()[0], "POKéDEX");
    tap(g, GbButton::A);
    wait(g, |g| g.pokedex_screen.as_ref().is_some_and(|s| s.input_ready()));
}

#[test]
fn independent_national_magic_controls_all_three_components_and_survives_json() {
    for magic in [0, 0xB9, 0xDA, 0xff] {
        for var in [0, 0x6258, 0xffff] { for flag in [false, true] {
            let mut g = game();
            g.national_dex_magic=magic; g.vars.set("VAR_NATIONAL_DEX",var);
            g.set_flag_value("FLAG_SYS_NATIONAL_DEX",flag);
            let want=magic==0xB9 && var==0x6258 && flag;
            assert_eq!(g.national_dex_enabled(), want);
            assert_eq!(g.value_special("IsNationalPokedexEnabled"),Some(u16::from(want)));
            let save=g.to_save(); assert_eq!(save.national_dex_magic,Some(magic));
            assert_eq!(save.national_dex_enabled(),want);
            let json=save.to_json();
            let parsed=SaveState::from_json(&json).unwrap();
            assert_eq!(parsed.national_dex_magic,Some(magic));
            let mut next=game(); next.load_save(&parsed);
            assert_eq!(next.national_dex_magic,magic);
            assert_eq!(next.national_dex_enabled(),want);
        }}
    }
}

#[test]
fn legacy_missing_magic_only_recovers_the_old_complete_upgrade() {
    for flag in [false,true] { for var in [0,0x6258] {
        let mut g=game();g.set_flag_value("FLAG_SYS_NATIONAL_DEX",flag);
        g.vars.set("VAR_NATIONAL_DEX",var);
        g.story_flags.push("national_dex_ready".into());
        let mut raw=serde_json::to_value(g.to_save()).unwrap();
        raw.as_object_mut().unwrap().remove("national_dex_magic");
        let old=SaveState::from_json(&raw.to_string()).unwrap();
        assert_eq!(old.national_dex_magic,None);
        let want=flag&&var==0x6258;
        assert_eq!(old.national_dex_enabled(),want);
        let mut next=game();next.load_save(&old);
        assert_eq!(next.national_dex_magic,if want{0xB9}else{0});
        let mut explicit=old;explicit.national_dex_magic=Some(0);next.load_save(&explicit);
        assert!(!next.national_dex_enabled());
        let reloaded=SaveState::from_json(&next.to_save().to_json()).unwrap();
        assert_eq!(reloaded.national_dex_magic,Some(0));assert!(!reloaded.national_dex_enabled());
    }}
}

#[test]
fn script_counts_use_distinct_valid_national_flags_and_seen_owned_consistency() {
    let mut g=game();
    g.dex_seen=["PIKACHU","PIKACHU","TREECKO","NONE","NOT_A_SPECIES"].map(str::to_string).to_vec();
    g.dex_caught=["PIKACHU","TREECKO","TREECKO","BULBASAUR","NONE"].map(str::to_string).to_vec();
    for (selector,expected) in [(0,1),(1,2)] {
        g.vars.set("VAR_0x8004",selector);
        assert_eq!(g.value_special("GetPokedexCount"),Some(0));
        assert_eq!(g.vars.get("VAR_0x8005"),expected);
        assert_eq!(g.vars.get("VAR_0x8006"),expected);
    }
    g.national_dex_magic=0xB9;g.set_flag("FLAG_SYS_NATIONAL_DEX");g.vars.set("VAR_NATIONAL_DEX",0x6258);
    assert_eq!(g.value_special("GetPokedexCount"),Some(1));
}

#[test]
fn empty_seen_sanity_check_keeps_start_menu_without_counting_a_visit() {
    let mut g=game();frame(&mut g,&[]);tap(&mut g,GbButton::Start);
    wait(&mut g,|g|g.menu.as_ref().is_some_and(|m|!m.root_locked()));
    tap(&mut g,GbButton::A);
    for _ in 0..80 {frame(&mut g,&[]);}
    assert!(g.pokedex_screen.is_none()&&g.pokedex_entry.is_none());
    assert_eq!(g.menu.as_ref().unwrap().state,crate::battle::MenuState::Root);
    assert_eq!(g.game_stats.get("GAME_STAT_CHECKED_POKEDEX"),0);
}

#[test]
fn only_hoenn_seen_passes_start_sanity_and_keeps_empty_kanto_list_safe() {
    let mut g=game();g.dex_seen=vec!["TREECKO".into()];
    open(&mut g);
    assert_eq!(g.game_stats.get("GAME_STAT_CHECKED_POKEDEX"),1);
    tap(&mut g,GbButton::A);
    wait(&mut g,|g|g.pokedex_screen.as_ref().is_some_and(|s|s.input_ready()));
    let d=g.pokedex_screen.as_ref().unwrap().debug_state();
    assert_eq!(d["main"],"Numerical");assert_eq!(d["ordered_count"],0);
    for key in [GbButton::A,GbButton::Down,GbButton::Up,GbButton::Right,GbButton::Left] {
        tap(&mut g,key);
        assert_eq!(g.pokedex_screen.as_ref().unwrap().debug_state()["ordered_count"],0);
    }
    tap(&mut g,GbButton::B);
    wait(&mut g,|g|g.pokedex_screen.as_ref().is_some_and(|s|s.input_ready()));
    assert_eq!(g.pokedex_screen.as_ref().unwrap().debug_state()["main"],"Top");
}

#[test]
fn dedicated_dex_freezes_field_callbacks_and_rebuilds_start_on_exit() {
    let mut g=game();g.dex_seen=vec!["PIKACHU".into()];g.dex_caught=g.dex_seen.clone();
    open(&mut g);
    assert_eq!(g.game_stats.get("GAME_STAT_CHECKED_POKEDEX"),1);
    assert_eq!(g.help.context,4);assert!(g.sfx.help_volume_reduction_disabled());
    assert_eq!(g.sfx.bgm_volume(),128);
    let actors:Vec<_>=g.npcs.iter().map(|n|(n.px,n.py)).collect();
    let tile=g.actor.tile();let clock=g.play_frames;
    for _ in 0..100 {frame(&mut g,&[]);}
    assert_eq!(g.actor.tile(),tile);assert_eq!(g.npcs.iter().map(|n|(n.px,n.py)).collect::<Vec<_>>(),actors);
    assert!(g.play_frames>clock);
    tap(&mut g,GbButton::Start);
    assert!(g.pokedex_screen.is_some(),"START is not the TOC close key");
    tap(&mut g,GbButton::B);
    wait(&mut g,|g|g.pokedex_screen.is_none()&&g.pokedex_return.is_none());
    assert_eq!(g.menu.as_ref().unwrap().state,crate::battle::MenuState::Root);
    assert!(!g.menu.as_ref().unwrap().root_locked());
    assert_eq!(g.actor.tile(),tile);assert_eq!(g.sfx.bgm_volume(),256);
    assert!(!g.sfx.help_volume_reduction_disabled());
    assert_eq!(g.game_stats.get("GAME_STAT_CHECKED_POKEDEX"),1);
    assert!(g.to_save().national_dex_magic.is_some());
}

#[test]
fn pokedex_field_fades_publish_on_vblank_and_keep_the_cpu_input_gate() {
    let mut g=game();
    g.pokedex_entry=Some(NativeFade::begin(0,0,16,FadeColor::Black,false));
    g.pokedex_entry_visible=(0,0);
    let mut saw_cpu_ahead=false;
    for _ in 0..40 {
        let prior=g.pokedex_field_coeffs().unwrap();
        g.tick_pokedex_field_fade();
        let f=g.pokedex_entry.as_ref().unwrap();let cpu=(f.bg_coeff(),f.obj_coeff());
        assert_eq!(g.pokedex_field_coeffs(),Some(prior),"field CB updates CPU palette only");
        if cpu!=prior {saw_cpu_ahead=true;}
        g.pokedex_vblank();
        assert_eq!(g.pokedex_field_coeffs(),Some(cpu),"next VBlank publishes both palette halves");
    }
    assert!(saw_cpu_ahead);
    assert!(!g.pokedex_entry.as_ref().unwrap().active(),"entry callback waits on the CPU fade");
}

#[test]
fn native_start_dex_stops_only_the_running_league_task_before_fading() {
    let mut g=game();g.dex_seen=vec!["PIKACHU".into()];
    frame(&mut g,&[]);tap(&mut g,GbButton::Start);
    wait(&mut g,|g|g.menu.as_ref().is_some_and(|m|!m.root_locked()));
    g.league_lighting=Some(LeagueLighting::Running{champion_room:false,timer:20,step:3});
    tap(&mut g,GbButton::A);
    assert!(g.pokedex_entry.is_some());assert!(g.league_lighting.is_none());
    assert!(g.pokedex_screen.is_none(),"entry has not run new CB2 yet");
}
