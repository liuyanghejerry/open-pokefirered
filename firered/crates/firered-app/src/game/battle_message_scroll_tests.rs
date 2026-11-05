    use super::*;
    #[test]
    fn battle_script_scroll_prompts_for_fresh_key_moves_sixteen_pixels_and_waits_after_third_line() {
        for per in [8usize,4,1] {
            let idle=InputState::new();let mut se=0;
            let mut p=BattleLearnPage::new_script_wait(r"STATIC\nparalyzed TARGET!\lIt may be unable to move!",64,per);
            for _ in 0..1000 {if p.scroll_prompt(){break;}p.update(per,&idle,&mut se);}
            assert!(p.waiting());assert_eq!(p.visible_lines(),vec!["STATIC","paralyzed TARGET!"]);
            let revealed=p.revealed();for _ in 0..300 {assert!(!p.update(per,&idle,&mut se).0);}
            assert_eq!(p.revealed(),revealed);assert_eq!(p.wait,64);assert_eq!(p.scroll_view(),(0,0,false));
            let mut press=InputState::new();press.begin_frame();press.press(GbButton::B);
            let (_,audio)=p.update(per,&press,&mut se);assert_eq!(audio.len(),1);assert_eq!(p.scroll_view(),(0,0,true));
            p.update(per,&idle,&mut se);assert_eq!(p.scroll_view(),(0,0,true));assert!(!p.waiting());
            let speed=if per==8 {1} else if per==4 {2} else {4};
            let mut partial=false;
            for distance in (speed..=16).step_by(speed as usize) {
                assert!(!p.update(per,&press,&mut se).0);assert_eq!(p.revealed(),revealed);assert_eq!(p.wait,64);
                if distance<16 {partial=true;assert_eq!(p.scroll_view(),(0,distance,true));}
                else {assert_eq!(p.scroll_view(),(1,0,false));}
            }
            assert!(partial);assert_eq!(p.visible_lines(),vec!["paralyzed TARGET!","It may be unable to move!"]);
            for _ in 0..1000 {if p.typed(){break;}p.update(per,&idle,&mut se);}
            assert!(p.typed());assert!(!p.waiting());assert_eq!(p.wait,64);
            for _ in 0..65 {assert!(!p.update(per,&press,&mut se).0);}
            assert!(p.script_wait_finished());assert!(p.update(per,&idle,&mut se).0);
        }
    }

    #[test]
    fn battle_scroll_crops_glyphs_to_message_window_without_overwriting_frame() {
        let mut p=BattleLearnPage::new_script_wait(r"ABCDE\nFGHIJ\lKLMNO",64,1);let idle=InputState::new();let mut se=0;
        for _ in 0..100 {if p.scroll_prompt(){break;}p.update(1,&idle,&mut se);}
        let framebuffer=||FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        let mut before=framebuffer();p.draw_message(&mut before);
        let mut input=InputState::new();input.begin_frame();input.press(GbButton::A);p.update(1,&input,&mut se);
        p.update(1,&idle,&mut se);p.update(1,&idle,&mut se);p.update(1,&idle,&mut se);
        assert_eq!(p.scroll_view(),(0,8,true));let mut mid=framebuffer();p.draw_message(&mut mid);
        for y in 112..120 {for x in 0..240 {assert_eq!(mid.get_pixel(x,y),before.get_pixel(x,y),"frame {x},{y}");}}
        for y in 152..160 {for x in 0..240 {assert_eq!(mid.get_pixel(x,y),before.get_pixel(x,y),"frame {x},{y}");}}
    }
