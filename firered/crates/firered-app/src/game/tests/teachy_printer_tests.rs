//! Shared printer regression: Poke Dude voiceovers use `new`, while the TV
//! host and TM messages use `new_script_wait`. Both own intermediate prompts.
use super::*;

fn pad(new: bool) -> InputState {
    let mut input = InputState::new();
    input.press(GbButton::A);
    if !new {
        input.begin_frame();
    }
    input
}
fn tick(
    page: &mut BattleLearnPage,
    per: usize,
    input: &InputState,
    line_height: u8,
) -> (bool, Vec<crate::sfx::SfxRequest>) {
    let mut sound = 0;
    page.update_with_line_height(per, input, &mut sound, line_height)
}

#[test]
fn teachy_shared_printer_both_constructors_own_every_paragraph_and_held_a_cannot_skip_them() {
    for script in [false, true] {
        for per in [1, 4, 8] {
            let mut page = if script {
                BattleLearnPage::new_script_wait("A\\pB\\pC", 1, per)
            } else {
                BattleLearnPage::new("A\\pB\\pC", false, per)
            };
            let idle = InputState::new();
            let pressed = pad(true);
            let held = pad(false);
            for target in 0..2 {
                for n in 0..300 {
                    if page.dialogue.page == target && page.native_prompt_waiting() {
                        break;
                    }
                    let (done, _) = tick(&mut page, per, &idle, 15);
                    assert!(!done);
                    assert!(page.dialogue.page <= target, "one paragraph per new press");
                    assert!(
                        n < 299,
                        "paragraph{target} not reached: script{script} per{per}"
                    );
                }
                assert!(!page.typed());
                for _ in 0..32 {
                    let (done, audio) = tick(&mut page, per, &held, 15);
                    assert!(!done);
                    assert!(audio.is_empty());
                    assert_eq!(page.dialogue.page, target);
                    assert!(page.native_prompt_waiting());
                    assert!(!page.acknowledged);
                }
                let (done, audio) = tick(&mut page, per, &pressed, 15);
                assert!(!done);
                assert_eq!(audio.len(), 1);
                assert_eq!(audio[0].id, firered_data::sfx::SE_SELECT);
                // Continue holding the same physical press. It may accelerate the
                // next glyphs, but cannot release the NEXT paragraph's prompt.
                for _ in 0..100 {
                    tick(&mut page, per, &held, 15);
                    assert!(page.dialogue.page <= target + 1);
                }
                assert_eq!(page.dialogue.page, target + 1);
            }
            assert!(
                !page.native_prompt_waiting(),
                "EOS does not make a paragraph arrow"
            );
            assert!(page.typed());
            if script {
                assert!(page.script_wait_finished());
                assert!(!page.waiting());
                assert!(
                    !page.acknowledged,
                    "EOS/script completion needs no extra confirmation"
                );
            } else {
                assert!(
                    page.waiting(),
                    "plain voiceover caller retains its final confirmation"
                );
                assert!(!page.acknowledged);
                let (done, audio) = tick(&mut page, per, &pressed, 15);
                assert!(done);
                assert_eq!(audio.len(), 1);
                assert!(page.acknowledged);
            }
        }
    }
}

#[test]
fn teachy_shared_printer_font_male_scrolls_fifteen_pixels_and_battle_font_sixteen() {
    for per in [1, 4, 8] {
        for height in [15u8, 16] {
            let mut page = BattleLearnPage::new_script_wait("AB\\nCD\\lEF", 1, per);
            let idle = InputState::new();
            for n in 0..300 {
                if page.dialogue.scroll_wait().is_some() {
                    break;
                }
                tick(&mut page, per, &idle, height);
                assert!(n < 299, "scroll prompt not reached");
            }
            assert!(page.native_prompt_waiting());
            let (done, audio) = tick(&mut page, per, &pad(true), height);
            assert!(!done);
            assert_eq!(audio.len(), 1);
            assert!(page.dialogue.scroll_start);
            let speed = if per >= 8 {
                1
            } else if per >= 4 {
                2
            } else {
                4
            };
            let mut callbacks = 0;
            let mut offsets = Vec::new();
            while page.dialogue.scrolls_done == 0 {
                let (done, audio) = tick(&mut page, per, &pad(false), height);
                assert!(!done);
                assert!(audio.is_empty());
                callbacks += 1;
                offsets.push(page.dialogue.scroll_px);
                assert!(callbacks < 30);
            }
            // CLEAR/start callback, then native sWindowVerticalScrollSpeeds walks
            // maxLetterHeight14 + each window's lineSpacing (1 TV / 2 battle).
            assert_eq!(callbacks, 1 + (i32::from(height) + speed - 1) / speed);
            assert_eq!(offsets[0], 0);
            assert_eq!(offsets.last(), Some(&0));
            assert_eq!(page.scroll_view(), (1, 0, false));
            for _ in 0..200 {
                tick(&mut page, per, &idle, height);
            }
            assert!(page.typed());
            assert!(page.script_wait_finished());
            assert_eq!(page.visible_lines(), ["CD".to_string(), "EF".to_string()]);
        }
    }
}

#[test]
fn teachy_shared_printer_script_eos_finishes_without_final_a_and_plain_page_keeps_ack_contract() {
    for per in [1, 4, 8] {
        let idle = InputState::new();
        let held = pad(false);
        let mut ordinary = BattleLearnPage::new("AB", false, per);
        let mut script = BattleLearnPage::new_script_wait("AB", 1, per);
        let mut script_finished = false;
        for _ in 0..100 {
            let (done, audio) = tick(&mut ordinary, per, &held, 15);
            assert!(!done);
            assert!(audio.is_empty());
            let (done, audio) = tick(&mut script, per, &held, 15);
            script_finished |= done;
            assert!(audio.is_empty());
        }
        assert!(ordinary.typed() && script.typed());
        assert!(script_finished);
        assert!(!ordinary.acknowledged);
        assert!(!script.acknowledged);
        assert!(!ordinary.native_prompt_waiting() && !script.native_prompt_waiting());
        let (done, _) = tick(&mut ordinary, per, &idle, 15);
        assert!(!done);
        let (done, audio) = tick(&mut ordinary, per, &pad(true), 15);
        assert!(done);
        assert_eq!(audio.len(), 1);
    }
}
