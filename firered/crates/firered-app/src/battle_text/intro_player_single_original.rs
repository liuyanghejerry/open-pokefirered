// Register as battle_text child; independent source/ROM expected, not current output.
use super::*;
use serde_json::Value;
const VECTORS:&str=include_str!("../../../../../assets/recreation-navel-rock/drafts/battle-sendout-go-native-next-001/original-go-vectors.json");
fn bytes(value:&Value)->Vec<u8>{value.as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect()}
#[test]
fn intro_go_native_template_and_fd05_nickname_match_source_rom_vectors() {
    let vectors:Vec<Value>=serde_json::from_str(VECTORS).unwrap();
    assert_eq!(vectors.len(),12);
    for vector in vectors {
        let expected=bytes(&vector["expanded_original"]);
        let encoded=bytes(&vector["encoded_nickname"]);
        assert_eq!(intro_player_single_raw(&encoded),expected,"native source vector {vector}");
        if let Some(nickname)=vector["nickname"].as_str() {
            for flags in [0,0x42000] {
                assert_eq!(intro_player_single(flags,nickname).raw,expected,"actual name codec + special player-single dispatch {flags:#x} {nickname}");
            }
        }
    }
    assert!(std::panic::catch_unwind(||intro_player_single(1,"ABC")).is_err(),"double cannot silently fall back to single template");
}
#[test]
fn intro_go_plain_original_eos_completes_automatically_without_any_ab() {
    let expected:Vec<Value>=serde_json::from_str(VECTORS).unwrap();
    for option in 0..=2 {
        let original=intro_player_single(0x42000,"BULBASAUR");
        assert_eq!(original.raw,bytes(&expected[0]["expanded_original"]));
        let mut message=Message::from_raw(1,original.raw,Policy{text_speed:option,..Policy::default()});
        let mut eos=false;
        for _ in 0..1000 {
            // Real CB1 director samples before the controller, then CB2 printer.
            assert!(!message.complete());message.controller();
            let sounds=message.printer(&InputState::new(),false);assert!(sounds.is_empty());
            let view=message.projection();assert_eq!(view["string_id"],1);assert_eq!(view["waiting_new_ab"],false);
            assert_eq!(view["error"],Value::Null);message.vblank();
            if view["active"]==false {
                assert_eq!(view["controller_pending"],true,"EOS CB2 still owns command");
                assert!(!message.complete(),"director cannot see current CB2 completion");eos=true;break;
            }
        }
        assert!(eos,"ordinary Go did not reach original plain EOS with empty input");
        assert!(!message.complete(),"next CB1 director still sees old pending controller");
        message.controller();assert!(message.complete(),"that CB1 controller samples prior EOS");
        message.printer(&InputState::new(),false);
        assert!(message.complete(),"following director may now send the actual trainer-throw command");
    }
}
