//! Options regression tests.

use super::*;

/// M898：`sTextSpeedFrameDelays` 的 8/4/1 —— OPTION 的 TEXT SPEED 换档，
/// 打印机的节拍整条跟着换（原作 `BattlePutTextOnWindow` 每条消息都读一次
/// `GetTextSpeedSetting()`，src/battle_message.c）。收尾的空行只是端口的
/// 占位（"Go! <mon>!" 在原作里只有一行、没有 `\n`），不收费。
#[test]
fn the_battle_printer_follows_the_option_speed() {
    let mut b = test_battle(7);
    b.message = vec!["RIVAL AAAAAAA".into(), "would like to battle!".into()];
    b.typing = true;
    let first = b.message[0].chars().count() as u32;
    let second = b.message[1].chars().count() as u32;
    // SLOW：每字 8 帧，换行 7 帧。
    b.set_text_speed(0);
    assert_eq!(b.per_char(), 8);
    assert_eq!(b.typed_cost(), first * 8 + 7 + second * 8);
    b.typed_frames = first * 8;
    assert_eq!(b.typed_revealed(), first as usize, "SLOW: the first row at `13 * 8`");
    b.typed_frames = first * 8 + 8;
    assert_eq!(
        b.typed_revealed(),
        first as usize,
        "SLOW: the break's seven frames are still being paid"
    );
    b.typed_frames = first * 8 + 7 + 8;
    assert_eq!(b.typed_revealed(), first as usize + 1);
    // FAST：每字 1 帧，换行 0 帧（`textSpeed` 为 0 时 `delayCounter` 那条
    // 短路让 `CHAR_NEWLINE` 在同一帧里就被跨过去）。
    b.set_text_speed(2);
    assert_eq!(b.per_char(), 1);
    assert_eq!(b.typed_cost(), first + second);
    b.typed_frames = first;
    assert_eq!(b.typed_revealed(), first as usize);
    b.typed_frames = first + 1;
    assert_eq!(b.typed_revealed(), first as usize + 1, "FAST: the break is free");
    // 空行占位：不按换行收费。
    let mut b2 = test_battle(7);
    b2.typing = true;
    b2.message = vec!["Go! CHARMANDER!".into(), String::new()];
    assert_eq!(b2.typed_cost(), 15 * 4);
    // `message_typed()`（脚本的 `pause` / `waitmessage` 就卡在它后面）
    // 要等最后一个字，不是"字数的整倍"。
    let mut b3 = test_battle(7);
    b3.message = vec!["RIVAL AAAAAAA".into(), "would like to battle!".into()];
    b3.typing = true;
    b3.typed_frames = b3.typed_cost() - 1;
    assert!(!b3.message_typed(), "one frame short of the last glyph");
    assert_eq!(
        b3.typed_revealed(),
        b3.typed_total() - 1,
        "…and the last glyph really is the one missing"
    );
    b3.typed_frames = b3.typed_cost();
    assert!(b3.message_typed(), "the printer is done at `typed_cost()`");
}
