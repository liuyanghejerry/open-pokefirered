//! BattleScript_UsePokeFlute's printer and fanfare, shared by both layouts.
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::InputState;
use crate::{game::BattleLearnPage, sfx::SfxRequest};

enum Phase { Played, Music(u32), Awake, Catchy, Finish }

pub(crate) struct PokeFluteScript {
    phase: Phase,
    printer: BattleLearnPage,
    se_left: u32,
    text: String,
}

impl PokeFluteScript {
    pub(crate) fn new(player: &str, woke: bool, speed: u8) -> Self {
        let text = if woke { format!("{player} played the\nPOKé FLUTE.") }
            else { format!("{player} played the POKé FLUTE.\\pNow, that's a catchy tune!") };
        let printer = BattleLearnPage::new_script_wait(&text.replace('\n', "\\n"), 64,
            crate::game::text_speed_per_char(speed) as usize);
        Self { phase: if woke { Phase::Played } else { Phase::Catchy }, printer, se_left: 0, text }
    }
    pub(crate) fn text(&self) -> &str { &self.text }
    pub(crate) fn draw(&self, fb: &mut FrameBuffer) { self.printer.draw_message(fb); }
    pub(crate) fn update(&mut self, speed: u8, input: &InputState) -> (bool, Vec<SfxRequest>) {
        let per = crate::game::text_speed_per_char(speed) as usize;
        let mut audio = Vec::new();
        match self.phase {
            Phase::Music(ref mut left) => {
                *left = left.saturating_sub(1);
                if *left == 0 {
                    self.text = "The POKéMON hearing the FLUTE\nawoke!".into();
                    self.printer = BattleLearnPage::new_script_wait(&self.text.replace('\n', "\\n"), 64, per);
                    self.phase = Phase::Awake;
                }
            }
            Phase::Finish => return (true, audio),
            _ => {
                let (done, cues) = self.printer.update(per, input, &mut self.se_left);
                audio.extend(cues);
                if done {
                    self.phase = match self.phase {
                        Phase::Played => {
                            let song = firered_data::sfx::MUS_POKE_FLUTE;
                            let frames = firered_data::sfx::fanfares().iter().find(|f| f.song_id == song)
                                .expect("native flute fanfare duration").frames as u32;
                            audio.push(SfxRequest::fanfare(song));
                            Phase::Music(frames)
                        }
                        _ => Phase::Finish,
                    };
                }
            }
        }
        (false, audio)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dotzuki_renderer::input::GbButton;
    #[test]
    fn flute_script_native_fanfare_and_unskippable_wait_all_text_speeds() {
        for speed in 0..3 {
            let mut script = PokeFluteScript::new("RED", true, speed);
            let mut audio = Vec::new(); let mut fired = false;
            for _ in 0..2000 {
                let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
                let (done, cues) = script.update(speed, &input); assert!(!done);
                audio.extend(cues);
                if matches!(script.phase, Phase::Music(_)) { fired = true; break; }
            }
            assert!(fired); assert_eq!(audio.iter().filter(|s|s.id == firered_data::sfx::MUS_POKE_FLUTE).count(),1);
            assert_eq!(script.text(), "RED played the\nPOKé FLUTE.");
            for frame in 1..=450 {
                let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::B);
                let (done, cues) = script.update(speed, &input); assert!(!done); assert!(cues.is_empty());
                assert_eq!(matches!(script.phase, Phase::Music(_)), frame < 450);
            }
            assert_eq!(script.text(), "The POKéMON hearing the FLUTE\nawoke!");
            let mut done = false;
            for _ in 0..2000 {
                let (finished, cues) = script.update(speed, &InputState::new()); assert!(cues.is_empty());
                if finished { done = true; break; }
            }
            assert!(done);
        }
    }
    #[test]
    fn flute_script_catchy_paragraph_waits_for_press_and_never_plays_music() {
        let mut script = PokeFluteScript::new("LEAF", false, 2);
        for _ in 0..1000 {
            let (done, audio) = script.update(2, &InputState::new()); assert!(!done); assert!(audio.is_empty());
        }
        assert!(script.printer.waiting());
        assert_eq!(script.printer.lines(), vec!["LEAF played the POKé FLUTE."]);
        let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
        let (done, audio) = script.update(2, &input); assert!(!done);
        assert_eq!(audio.len(),1); assert_eq!(audio[0].id, firered_data::sfx::SE_SELECT);
        let mut done = false;
        for _ in 0..1000 {
            let (finished, audio) = script.update(2, &InputState::new()); assert!(audio.is_empty());
            if finished {done = true;break;}
        }
        assert!(done); assert_eq!(script.printer.lines(), vec!["Now, that's a catchy tune!"]);
    }
}
