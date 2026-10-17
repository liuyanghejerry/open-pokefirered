//! Retail new-game identity arithmetic. The caller owns the timer and VBlank
//! timeline; these routines do not synthesize a timer value or advance VBlank.
use crate::EncounterRng;

/// Timer1 control used by startup (reload 0, CPU clock, no IRQ/cascade).
/// The caller supplies elapsed cycles; this does not infer ROM instruction
/// timing. Reads and stops are separate to allow a measured read/write phase.
#[derive(Clone, Debug, Default)]
pub struct StartupTimer {
    counter: u16,
    enabled: bool,
    generated_lower: u16,
}

impl StartupTimer {
    pub fn start(&mut self) {
        if !self.enabled { self.counter=0; }
        self.enabled=true;
    }
    pub fn advance_cycles(&mut self, cycles: u64) {
        if self.enabled { self.counter=self.counter.wrapping_add(cycles as u16); }
    }
    pub fn counter(&self) -> u16 { self.counter }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn generated_lower(&self) -> u16 { self.generated_lower }
    pub fn seed_rng(&mut self, rng: &mut EncounterRng) {
        self.generated_lower=self.counter;
        rng.seed_native(self.generated_lower);
    }
    pub fn stop(&mut self) { self.enabled=false; }
}

const MALE: [&str; 19] = ["RED", "FIRE", "ASH", "KENE", "GEKI", "JAK", "JANNE", "JONN", "KAMON", "KARL", "TAYLOR", "OSCAR", "HIRO", "MAX", "JON", "RALPH", "KAY", "TOSH", "ROAK"];
const FEMALE: [&str; 19] = ["RED", "FIRE", "OMI", "JODI", "AMANDA", "HILLARY", "MAKEY", "MICHI", "PAULA", "JUNE", "CASSIE", "REY", "SEDA", "KIKO", "MINA", "NORIE", "SAI", "MOMO", "SUZI"];

/// `GetDefaultName(FALSE, ...)`: one shared Random() draw, including retries.
pub fn default_player_name(female: bool, rng: &mut EncounterRng) -> &'static str {
    let names = if female { &FEMALE } else { &MALE };
    names[rng.next(names.len() as u32) as usize]
}

/// `InitPlayerTrainerId`: one shared Random() supplies the high half; the low
/// half is the value saved by `SeedRngAndSetTrainerId` at PLAYER naming exit.
pub fn init_player_trainer_id(rng: &mut EncounterRng, generated_lower: u16) -> u32 {
    (rng.next(0x1_0000) << 16) | u32::from(generated_lower)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_timer_enable_reentry_stop_restart_and_read_phase() {
        let mut timer=StartupTimer::default();
        timer.advance_cycles(1000);assert_eq!(timer.counter(),0);
        timer.start();timer.advance_cycles(65536+44390);
        timer.start();assert_eq!(timer.counter(),44390,"enabled write does not reload");
        let mut rng=EncounterRng::from_native_state(0xdeadbeef);
        rng.next(65536);
        timer.seed_rng(&mut rng);
        timer.advance_cycles(54);timer.stop();
        assert_eq!((timer.generated_lower(),rng.state(),rng.calls(),timer.counter()),(44390,44390,1,44444));
        timer.advance_cycles(3*280896);assert_eq!(timer.counter(),44444);
        timer.start();assert_eq!(timer.counter(),0,"disabled-to-enabled reloads");
        timer.advance_cycles(280896);assert_eq!(timer.counter(),18752);
        assert!(timer.enabled());
    }

    #[test]
    fn startup_rng_and_trainer_ids_match_all_retail_timer_values() {
        // Actual BPRE CPU routines 08000564/08054928, IO counter supplied
        // explicitly; this fixture does not assert a live timer timeline.
        let oracle = include_bytes!("../tests/fixtures/startup_rng.bin");
        assert_eq!(oracle.len(), 65536 * 8);
        for (seed, row) in oracle.chunks_exact(8).enumerate() {
            let mut rng = EncounterRng::from_native_state(0xdead_beef);
            rng.next(1); // Seeding retains the earlier draw history.
            rng.seed_native(seed as u16);
            assert_eq!(rng.state(), seed as u32);
            let id = init_player_trainer_id(&mut rng, seed as u16);
            assert_eq!(rng.state(), u32::from_le_bytes(row[..4].try_into().unwrap()), "seed {seed}");
            assert_eq!(id, u32::from_le_bytes(row[4..].try_into().unwrap()), "seed {seed}");
            assert_eq!(rng.calls(), 2);
        }
    }

    #[test]
    fn startup_default_names_match_every_retail_choice_and_draw() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("../tests/fixtures/startup_names.json")).unwrap();
        assert_eq!(rows.as_array().unwrap().len(), 38);
        for row in rows.as_array().unwrap() {
            let mut rng = EncounterRng::from_native_state(row["initial_rng"].as_u64().unwrap() as u32);
            let name = default_player_name(row["gender"] == 1, &mut rng);
            assert_eq!(name, row["name"].as_str().unwrap());
            assert_eq!(rng.state(), row["final_rng"].as_u64().unwrap() as u32);
            assert_eq!(rng.calls(), 1);
        }
    }
}
