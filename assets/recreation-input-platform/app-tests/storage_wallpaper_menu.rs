use super::*;

#[test]
fn input_platform_wallpaper_accepts_the_explicit_new_a_channel() {
    let mut menu = WallpaperMenu::new(0, false);
    menu.tick(&InputState::new(), false); // Add theme menu.
    menu.tick(&InputState::new(), false); // Original loading task.
    assert_eq!(menu.state, 2);
    let input = InputState::from_explicit_channels(0x201, 1, 0x201);
    assert_eq!(input.raw_current() & !input.raw_previous(), 0x200);
    let tick = menu.tick(&input, false);
    assert_eq!(menu.state, 3, "L=A's extra new A selects the theme");
    assert_eq!(tick.select_sounds, 1);
    // Both HandleMenuInput and the theme task remove the menu in the source.
    assert_eq!(tick.menu_remove_calls, 2);
}
