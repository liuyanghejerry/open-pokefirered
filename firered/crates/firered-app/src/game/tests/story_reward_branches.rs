// Original Route25/FanClub branch behavior, driven through actual raw text owners.
#[test]
fn bill_original_gender_and_no_response_still_enter_the_teleporter() {
    for female in [false,true] {for agree in [false,true] {
        let mut g=game_on("Route25_SeaCottage",10,7);g.player_female=female;
        field029_tap(&mut g,GbButton::Up);field029_tap(&mut g,GbButton::A);
        let asked=field029_drive_until(&mut g,"Bill original gender ask",field082_choice_ready).join(" ");
        assert!(asked.contains(if female {"lady"}else{"pal"}),"{asked}");
        field029_tap(&mut g,if agree {GbButton::A}else{GbButton::B});
        // The original refusal only returns from its subroutine. It prints
        // the plea and continues into the separator agreement without asking
        // a second YES/NO question. This reader rejects any extra choice.
        let said=field082_finish(&mut g,"Bill original agreement/refusal branch").join(" ");
        if !agree {assert!(said.contains(if female {"beautiful"}else{"chief"}),"{said}");}
        assert!(g.has_flag("FLAG_TEMP_2"),"Bill enters the machine for either answer");
        assert!(!g.has_flag("FLAG_HELPED_BILL_IN_SEA_COTTAGE"));
        assert!(!g.has_flag("FLAG_GOT_SS_TICKET"));
        assert_eq!(g.bag.count("SS_TICKET"),0,"help agreement is not the ticket reward");
    }}
}

#[test]
fn bicycle_chairman_refusal_and_repeat_story_keep_original_reward_flags() {
    let mut g=game_on("VermilionCity_PokemonFanClub",4,4);
    field029_tap(&mut g,GbButton::Right);field029_tap(&mut g,GbButton::A);
    field029_choice(&mut g,"chairman asks before his story");
    field029_tap(&mut g,GbButton::B);
    field082_finish(&mut g,"chairman NO releases without voucher");
    assert!(!g.has_flag("FLAG_GOT_BIKE_VOUCHER"));assert_eq!(g.bag.count("BIKE_VOUCHER"),0);
    field029_tap(&mut g,GbButton::A);field029_choice(&mut g,"chairman can be asked again");
    field029_tap(&mut g,GbButton::A);
    field082_finish(&mut g,"chairman full original story and receipt");
    assert!(g.has_flag("FLAG_GOT_BIKE_VOUCHER"));assert_eq!(g.bag.count("BIKE_VOUCHER"),1);
    field029_tap(&mut g,GbButton::A);
    field082_finish(&mut g,"chairman already-heard branch has no second choice or gift");
    assert!(g.has_flag("FLAG_GOT_BIKE_VOUCHER"));assert_eq!(g.bag.count("BIKE_VOUCHER"),1);
}
