use super::*;
#[test]
fn player_gender_back_and_bag_use_original_art_and_old_man_override() {
    let d=Pokedex::load();
    let base=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/recreation-player-gender/render");std::fs::create_dir_all(&base).unwrap();
    for female in [false,true] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"CHARMANDER",5,&["SCRATCH"])],"PIDGEY",3,3);
        b.player_female=female;b.player_name="RED".into();b.safari=true;b.phase=BattlePhase::Menu;b.frame=200;
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);
        let art=firered_data::battle_bg::trainer_back_pic(if female {"leaf"}else{"red"}).unwrap();let mut pixels=0;
        for y in 0..64usize {for x in 0..64usize {let i=(y*64+x)*4;if art[i+3]==0 {continue;}let at=((y+48)*240+x+48)*4;assert_eq!(&fb.data[at..at+3],&art[i..i+3]);pixels+=1;}}
        assert!(pixels>1000);fb.save_png(&base.join(if female {"leaf-back.png"}else{"red-back.png"})).unwrap();
        b.safari=false;b.phase=BattlePhase::BagMenu;*b.bag_state=BattleBag::new();b.draw(&mut fb);
        let bag=if female {firered_data::battle_bg::bag_female()}else{firered_data::battle_bg::bag_male()};
        for y in 0..64usize {for x in 0..64usize {let i=(y*64+x)*4;if bag[i+3]!=0 {let at=((y+36)*240+x+8)*4;assert_eq!(&fb.data[at..at+3],&bag[i..i+3]);}}}
        fb.save_png(&base.join(if female {"female-bag.png"}else{"male-bag.png"})).unwrap();
        b.enable_old_man_tutorial();b.phase=BattlePhase::BagMenu;b.draw(&mut fb);
        let male=firered_data::battle_bg::bag_male();
        for y in 0..64usize {for x in 0..64usize {let i=(y*64+x)*4;if male[i+3]!=0 {let at=((y+36)*240+x+8)*4;assert_eq!(&fb.data[at..at+3],&male[i..i+3]);}}}
    }
}
