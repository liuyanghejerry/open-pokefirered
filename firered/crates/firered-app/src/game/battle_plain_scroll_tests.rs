    use super::*;
    #[test]
    fn battle_plain_scroll_reads_final_line_before_final_acknowledgement() {
        let mut page=BattleLearnPage::new(r"SOURCE\nTARGET\lFINAL",false,1);let mut se=0;let idle=InputState::new();
        for _ in 0..100 {if page.scroll_prompt(){break;}page.update(1,&idle,&mut se);}
        assert!(page.waiting());assert!(!page.typed());
        let mut key=InputState::new();key.begin_frame();key.press(GbButton::A);
        page.update(1,&key,&mut se);
        for _ in 0..100 {if page.typed(){break;}assert!(!page.update(1,&idle,&mut se).0);}
        assert_eq!(page.visible_lines(),vec!["TARGET","FINAL"]);assert!(page.typed() && page.waiting());
        assert!(!page.update(1,&idle,&mut se).0);assert!(page.update(1,&key,&mut se).0);
    }
