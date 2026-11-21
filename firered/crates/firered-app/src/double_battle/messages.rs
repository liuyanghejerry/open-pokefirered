//! Messages for double battles.

use super::*;

// Layout uses the same expanded glyphs and advances as the battle printer.
// Keep visual subpages separate from logical message indices used by animations.
pub(super) fn battle_message_lines(text: &str) -> Vec<Vec<u16>> {
    use firered_data::font::LatinFont;
    const WIDTH: usize = 218;
    let space = LatinFont::code(b' ').unwrap();
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut pending = LatinFont::expand_codes(paragraph);
        while pending.iter().map(|&c| LatinFont::width(c)).sum::<usize>() > WIDTH {
            let mut width = 0;
            let count = pending.iter().take_while(|&&c| {width += LatinFont::width(c); width <= WIDTH}).count().max(1);
            let end = pending[..count].iter().rposition(|&c| c == space).filter(|&i| i > 0).unwrap_or(count);
            lines.push(pending[..end].to_vec());
            let skip = usize::from(pending.get(end) == Some(&space));
            pending.drain(..end + skip);
        }
        lines.push(pending);
    }
    lines
}

impl DoubleBattle {

    /// Advance one page of resolution messages; false when the phase
    /// changed (back to Choose, or Done when the battle is over).
    pub fn page(&mut self) -> bool {
        if !matches!(self.phase, DPhase::Resolve) {
            return false;
        }
        if self.live_strike.as_ref().is_some_and(|p|p.position==0) {return false;}
        if self.move_learn.is_some() || self.focus_page.is_some() || self.flute_script.is_some() {return false;}
        if let Some(up_box)=&mut self.level_box {
            self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
            if up_box.page==1 {up_box.page=2;return true;}
            self.level_box=None;
        }
        // Normal battle strings use CHAR_PROMPT_SCROLL after the second
        // line. Keep the message/event index while shifting its two-line window.
        if self.learn_page.is_none() && !self.learn_events.iter().any(|(p, _)| *p == 0) {
            if let Some(text) = self.messages.first_mut() {
                if text.split('\n').count() > 2 {
                    *text = text.split_once('\n').unwrap().1.to_string();
                    self.pending_sfx.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                    return true;
                }
            }
        }
        if !self.live_action_callbacks && self.advance_text_page() { return true; }
        self.remove_front_message();
        self.continue_messages()
    }

    pub(super) fn continue_messages(&mut self)->bool {
        if !self.messages.is_empty() {
            self.start_front_learn_event();
            return true;
        }
        if self.resume_pursuit_after_exp() {return true;}
        let dex=self.catalog.clone();
        if self.resume_replacement_script(&dex) { return true; }
        if !self.native_action_poll(&dex) {return true;}
        self.release_fainted_replacement();
        if let Some(turn)=self.pending_turn.take() {
            let dex=self.catalog.clone();let chart=TypeChart::load();
            self.continue_turn(&dex,&chart,turn.actions,turn.order,turn.next);
            if !self.messages.is_empty() {
                self.start_front_learn_event();return true;
            }
        }
        if self.end_turn.is_some() {
            if !self.resume_residual(&dex) { return true; }
            self.finish_residual_turn(&dex);
            if !self.messages.is_empty() { self.start_front_learn_event(); return true; }
        }
        if self.outcome.is_none() {
            self.check_teams_lost();
            if !self.messages.is_empty() {return true;}
        }
        if self.outcome.is_none() && self.pending_replacements.iter().any(|p|*p) {
            let dex=self.catalog.clone();self.advance_required_replacements(&dex);
            if self.forced_replacement_slot.is_some() || !self.messages.is_empty() {return true;}
        }
        // Residual KOs can enter mandatory replacement without an action
        // ticket; they reach the same delayed-ability boundary here.
        if self.outcome.is_none() && !self.poll_deferred_entry_effects() {return true;}
        if self.outcome.is_some() {
            if self.outcome == Some(BattleOutcome::Won) && self.finish_victory_rewards() { return true; }
            self.phase = DPhase::Done;
        } else {
            self.phase = DPhase::Choose { slot: 0 };
        }
        false
    }

    pub(super) fn remove_front_message(&mut self) {
        if !self.live_action_callbacks && !self.messages.is_empty() {
            self.presented_pages += 1;
            self.active_animation = None;
            self.animation_queue.retain(|a| a.page >= self.presented_pages);
            self.move_presentations.retain(|p| p.end_page > self.presented_pages);
        }
        self.focus_page = None;
        if let Some(printer) = self.learn_page.take() { self.retain_replacement_caption(printer); }
        self.level_box=None;
        if self.messages.is_empty() {return;}
        self.messages.remove(0);
        if let Some(page)=&mut self.live_strike {page.position=page.position.saturating_sub(1);}
        self.focus_events.retain(|(position, _, _)| *position != 0);
        for (position, _, _) in &mut self.focus_events { *position -= 1; }
        self.learn_events.retain(|(position,_)|*position!=0);
        for (position,_) in &mut self.learn_events {*position-=1;}
    }

    /// A text's pages as the doubles' box shows them: one entry a box, its two
    /// rows joined with `\n` — the same pairing the singles' `text_pages` does
    /// (`GameText` has already cut the ROM's `\p` / `\n` / `\l` breaks).
    pub(super) fn text_boxes(text: &str) -> Vec<String> {
        let mut out = Vec::new();
        for page in firered_data::font::GameText::new(text).pages() {
            let mut i = 0;
            while i < page.lines.len() {
                let first = page.lines[i].clone();
                let second = page.lines.get(i + 1).cloned().unwrap_or_default();
                out.push(if second.is_empty() {
                    first
                } else {
                    format!("{first}\n{second}")
                });
                i += 2;
            }
        }
        out
    }

    pub(super) fn advance_text_page(&mut self) -> bool {
        let count = self.box_text().map(|text| battle_message_lines(&text).len().div_ceil(2)).unwrap_or(1);
        if self.text_page + 1 < count { self.text_page += 1; true }
        else { self.text_page = 0; false }
    }
}
