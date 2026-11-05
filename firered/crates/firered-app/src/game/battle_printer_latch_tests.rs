    use super::*;

    fn pad(button: GbButton, new: bool) -> InputState {
        let mut input=InputState::new();input.press(button);
        if !new {input.begin_frame();}
        input
    }

    #[test]
    fn script_message_waits_for_eos_controller_and_fixed_wait_without_confirmation() {
        for per in [1, 4, 8] {
            let idle = InputState::new(); let press = pad(GbButton::A, true); let mut se = 0;
            let mut p = BattleLearnPage::new_script_wait("AB", 64, per);
            assert_eq!(p.revealed(), 1); assert!(!p.typed()); assert!(!p.waiting());
            for _ in 0..per { let (done, audio) = p.update(per, &idle, &mut se); assert!(!done); assert!(audio.is_empty()); }
            assert_eq!(p.revealed(), 2); assert!(!p.typed(), "last glyph precedes EOS");
            for _ in 1..per { p.update(per, &idle, &mut se); assert!(!p.typed()); }
            let (done, audio) = p.update(per, &press, &mut se);
            assert!(!done); assert!(audio.is_empty()); assert!(p.typed()); assert!(!p.waiting());
            // EOS, then controller ack, 64 waitmessage callbacks, then the
            // next script instruction. NEW every frame cannot shorten this.
            for callback in 1..=66 {
                let (done, audio) = p.update(per, &press, &mut se);
                assert_eq!(done, callback == 66); assert!(audio.is_empty()); assert!(!p.waiting());
            }
            let mut empty = BattleLearnPage::new_script_wait("", 1, per);
            assert!(empty.typed());
            for callback in 1..=3 {
                let (done, audio) = empty.update(per, &press, &mut se);
                assert_eq!(done, callback == 3); assert!(audio.is_empty());
            }
        }
    }

    #[test]
    fn selection_terminal_reads_prompt_after_delay_and_returns_after_eos_controller_and_script() {
        for per in [1,4,8] {for button in [GbButton::A,GbButton::B] {for arrow_callbacks in [0,1,9] {
            let idle=InputState::new();let pressed=pad(button,true);let mut se=0;
            let mut p=BattleLearnPage::new_selection("AB",per);
            assert_eq!(p.revealed(),1);assert!(!p.waiting());
            for _ in 0..per {let (done,audio)=p.update(per,&idle,&mut se);assert!(!done);assert!(audio.is_empty());}
            assert_eq!(p.revealed(),2);assert!(!p.waiting(),"last glyph is not the prompt token");
            for _ in 1..per {p.update(per,&idle,&mut se);assert!(!p.waiting());}
            let (done,audio)=p.update(per,&pressed,&mut se);
            assert!(!done);assert!(audio.is_empty());assert!(p.waiting());assert!(!p.selection_arrow_visible);
            for _ in 0..arrow_callbacks {p.update(per,&idle,&mut se);}
            let (done,audio)=p.update(per,&pressed,&mut se);
            assert!(!done);assert!(!p.waiting());assert_eq!(audio.len(),1);assert_eq!(audio[0].id,firered_data::sfx::SE_SELECT);
            assert_eq!(p.selection_cleared_visible,arrow_callbacks%9==0);
            let framebuffer=||FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
            let mut after_confirm=framebuffer();p.draw_message(&mut after_confirm);
            let mut blank=framebuffer();crate::battle::blit_rgba(&mut blank,firered_data::battle_bg::textbox_frame(),240,160,0,0);
            if arrow_callbacks%9==0 {assert_eq!(after_confirm.data,blank.data,"pending DMA sees the cleared live buffer");}
            else {assert_ne!(after_confirm.data,blank.data,"no new DMA retains the previous displayed text");}
            for frame in 1..=per+3 {
                let (done,audio)=p.update(per,&idle,&mut se);assert_eq!(done,frame==per+3,"per {per}, callback {frame}");assert!(audio.is_empty());
                let mut shown=framebuffer();p.draw_message(&mut shown);assert_eq!(shown.data,after_confirm.data,"post-confirm VRAM remains fixed");
            }
        }}}
    }

    #[test]
    fn selection_terminal_latched_hold_accelerates_eos_without_reconfirming_or_skipping_controller() {
        for per in [4,8] {for button in [GbButton::A,GbButton::B] {
            let idle=InputState::new();let pressed=pad(button,true);let held=pad(button,false);let mut se=0;
            let mut p=BattleLearnPage::new_selection("ABC",per);
            p.update(per,&pressed,&mut se);assert_eq!(p.revealed(),1);
            p.update(per,&held,&mut se);p.update(per,&held,&mut se);assert_eq!(p.revealed(),3);assert!(!p.waiting());
            let (done,audio)=p.update(per,&pressed,&mut se);assert!(!done);assert!(audio.is_empty());assert!(p.waiting());
            let (done,audio)=p.update(per,&pressed,&mut se);assert!(!done);assert_eq!(audio.len(),1);
            for frame in 1..=4 {let (done,audio)=p.update(per,&held,&mut se);assert_eq!(done,frame==4);assert!(audio.is_empty());}
            // Ordinary script-wait messages retain their separate existing path.
            let mut plain=BattleLearnPage::new("AB",false,per);
            for _ in 0..per {plain.update(per,&idle,&mut se);}
            assert!(plain.waiting());assert!(plain.selection_terminal.is_none());
        }}
    }

    #[test]
    fn battle_printer_speedup_requires_new_during_delay_and_persists_until_next_printer() {
        for per in [1,4,8] {for button in [GbButton::A,GbButton::B] {
            let mut se=0;let idle=InputState::new();let held=pad(button,false);let pressed=pad(button,true);
            let mut p=BattleLearnPage::new("ABCDEFGH",false,per);
            assert_eq!(p.revealed(),1);assert!(!p.sped_up);
            for _ in 1..per {p.update(per,&held,&mut se);assert_eq!(p.revealed(),1);assert!(!p.sped_up);}
            p.update(per,&held,&mut se);assert_eq!(p.revealed(),2);assert!(!p.sped_up);
            let mut p=BattleLearnPage::new("ABCDEFGH",false,per);
            p.update(per,&pressed,&mut se);
            if per==1 {assert_eq!(p.revealed(),2);assert!(!p.sped_up);continue;}
            assert_eq!(p.revealed(),1);assert!(p.sped_up);assert_eq!(p.delay_counter,0);
            p.update(per,&held,&mut se);assert_eq!(p.revealed(),2);
            for _ in 1..per {p.update(per,&idle,&mut se);assert_eq!(p.revealed(),2);}
            p.update(per,&idle,&mut se);assert_eq!(p.revealed(),3);
            p.update(per,&held,&mut se);assert_eq!(p.revealed(),4,"latched HELD resumes without NEW");
            let mut fresh=BattleLearnPage::new("ABCDEFGH",false,per);
            fresh.update(per,&held,&mut se);assert_eq!(fresh.revealed(),1);assert!(!fresh.sped_up);
            // NEW on an already ready glyph prints normally and does not latch.
            let mut p=BattleLearnPage::new("ABCDEFGH",false,per);
            for _ in 1..per {p.update(per,&idle,&mut se);}
            assert_eq!(p.delay_counter,0);p.update(per,&pressed,&mut se);
            assert_eq!(p.revealed(),2);assert!(!p.sped_up);
            p.update(per,&held,&mut se);assert_eq!(p.revealed(),2);assert!(!p.sped_up);
        }}
    }

    #[test]
    fn battle_printer_newline_repeat_keeps_original_speed_and_controls_ignore_speedup() {
        for per in [4,8] {for button in [GbButton::A,GbButton::B] {
            let mut se=0;let idle=InputState::new();let held=pad(button,false);let pressed=pad(button,true);
            let mut p=BattleLearnPage::new("AB\\nCD",false,per);
            p.update(per,&pressed,&mut se);assert_eq!(p.revealed(),1);
            p.update(per,&held,&mut se);assert_eq!(p.revealed(),2);
            // Release just after the fast last glyph of line one: the newline
            // still has native textSpeed and adds per-1 to the next glyph gap.
            for _ in 1..(2*per-1) {p.update(per,&idle,&mut se);assert_eq!(p.revealed(),2);}
            p.update(per,&idle,&mut se);assert_eq!(p.revealed(),3);
            let mut p=BattleLearnPage::new("AB\\nCD",false,per);
            for _ in 0..per {p.update(per,&idle,&mut se);}
            assert_eq!(p.revealed(),2);
            for _ in 1..per {p.update(per,&idle,&mut se);}
            assert_eq!(p.delay_counter,0);p.update(per,&pressed,&mut se);
            assert_eq!(p.revealed(),2,"NEW starts on the newline's repeat, no tail glyph yet");assert!(p.sped_up);
            p.update(per,&held,&mut se);assert_eq!(p.revealed(),3);
            // NEW in a PAUSE callback does not arm acceleration.
            let mut p=BattleLearnPage::new("{PAUSE 3}ABC",false,per);
            for _ in 0..3 {p.update(per,&pressed,&mut se);assert_eq!(p.revealed(),0);assert!(!p.sped_up);}
            p.update(per,&held,&mut se);assert_eq!(p.revealed(),1);assert!(!p.sped_up);
            p.update(per,&held,&mut se);assert_eq!(p.revealed(),1);
            // The same rule applies to the WAIT_SE callback in a real string.
            let mut p=BattleLearnPage::new("AB{WAIT_SE}CD",false,per);se=10;
            for _ in 0..per {p.update(per,&idle,&mut se);}
            assert_eq!(p.revealed(),2);assert!(p.dialogue.se_wait>0);
            while p.dialogue.se_wait>0 {p.update(per,&pressed,&mut se);assert_eq!(p.revealed(),2);assert!(!p.sped_up);}
            p.update(per,&held,&mut se);assert_eq!(p.revealed(),2);assert!(!p.sped_up);
        }}
    }
