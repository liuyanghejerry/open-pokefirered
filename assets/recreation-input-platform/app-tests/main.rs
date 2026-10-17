use super::*;

#[test]
fn input_platform_boot_schedule_preserves_all_ten_keys_and_empty_frames() {
    let schedule = parse_boot_input("1:A+B+SELECT+START+RIGHT+LEFT+UP+DOWN+R+L,3:R+L,4:LEFT+RIGHT");
    assert_eq!(schedule.at(0), 0);
    assert_eq!(schedule.at(1), 0x3ff);
    assert_eq!(schedule.at(2), 0);
    assert_eq!(schedule.at(3), 0x300);
    assert_eq!(schedule.at(4), 0x30);
    assert_eq!(schedule.at(5), 0);
}
