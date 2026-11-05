//! BufferStringBattle RETURNMON / SWITCHINMON, with the original single-side
//! HP thresholds. Names are literal values passed to the native printer.
use super::Battle;

fn name(mon: &firered_data::Mon) -> String {
    mon.display_name().chars().take(10).collect()
}
impl Battle {
    pub(in crate::battle) fn single_recall_caption(&self, player: bool) -> String {
        if !player {
            return format!("{}\nwithdrew {}!", self.trainer_name, name(&self.enemy));
        }
        // Cmd_hpthresholds2 reads the OPPOSING side's HP, and truncates the
        // saved u16 to u8 before comparing. hp >= 0 selects scale0 when the
        // truncated value is zero, so no host division by zero is needed.
        let before = u16::from(self.single_replacement.hp_on_switchout[1] as u8);
        let hp = self.enemy.hp;
        let who = name(&self.player);
        if hp >= before {
            format!("{who}, that's enough!\nCome back!")
        } else {
            match (u32::from(before - hp) * 100 / u32::from(before)) as u8 {
                0..=29 => format!("{who}, come back!"),
                30..=69 => format!("{who}, OK!\nCome back!"),
                _ => format!("{who}, good!\nCome back!"),
            }
        }
    }
    pub(in crate::battle) fn single_incoming_caption(&self, player: bool) -> String {
        if !player {
            return format!("{} sent\nout {}!", self.trainer_name, name(&self.enemy));
        }
        let who = name(&self.player);
        let percent = u32::from(self.enemy.hp) * 100 / u32::from(self.enemy.max_hp);
        if self.enemy.hp == 0 || percent > 69 {
            format!("Go! {who}!")
        } else if percent > 39 {
            format!("Do it! {who}!")
        } else if percent > 9 {
            format!("Go for it, {who}!")
        } else {
            format!("Your foe's weak!\nGet 'em, {who}!")
        }
    }
}
