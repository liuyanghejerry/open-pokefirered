use super::*;

#[test]
fn input_platform_script_names_distinguish_shoulders_from_directions() {
    for (name, button) in [("L", GbButton::L), ("r", GbButton::R),
        ("LEFT", GbButton::Left), ("right", GbButton::Right)] {
        assert_eq!(parse_line(&format!("tap {name}")), Ok(Some(Cmd::Tap(button))));
        assert_eq!(parse_line(&format!("hold {name} 41")), Ok(Some(Cmd::Hold(button, 41))));
        assert_eq!(parse_line(&format!("release {name}")), Ok(Some(Cmd::Release(button))));
    }
}
