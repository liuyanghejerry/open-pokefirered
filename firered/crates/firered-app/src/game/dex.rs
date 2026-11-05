use super::*;

impl FireRedGame {
    /// Record a species as seen (wild encounters and trainer opponents).
    pub(super) fn dex_see(&mut self, species: &str) {
        if !self.dex_seen.iter().any(|s| s == species) {
            self.dex_seen.push(species.to_string());
        }
    }

    pub(super) fn dex_see_with_personality(&mut self, species: &str, personality: u32) {
        if !self.dex_seen.iter().any(|s| s == species) {
            self.dex_personalities.set(species, personality);
        }
        self.dex_see(species);
    }

    pub(super) fn dex_catch_with_personality(&mut self, species: &str, personality: u32) {
        if !self.dex_caught.iter().any(|s| s == species) {
            self.dex_personalities.set(species, personality);
        }
        self.dex_catch(species);
    }

    /// CreateMon for a gift/purchased mon (pokemon.c:1759): roll the
    /// personality word (full 32 bits — two 16-bit draws, like Random32),
    /// re-derive nature/ability/gender from it, and set the player's
    /// trainer id as the OT word (OT_ID_PLAYER_ID — the shiny check is
    /// live). Unlike wild mons there is no nature targeting.
    pub(super) fn roll_gift_personality(&mut self, mon: &mut firered_data::Mon) {
        let personality = (self.rng.next(0x1_0000) << 16) | self.rng.next(0x1_0000);
        mon.apply_personality(personality, &self.pokedex);
        mon.ot_id = self.trainer_id;
        mon.shiny = mon.shiny_value() < 8;
        self.stamp_mon_origin(mon);
    }

    /// The bookkeeping `CreateBoxMon` does for every mon the game builds
    /// (pokemon.c:1770): the OT word, name and gender come from the save, and the met
    /// fields from where it was made — the current map's own region-map
    /// section (`GetCurrentRegionMapSectionId`) and the mon's level. The
    /// summary screen prints all four.
    pub(super) fn stamp_mon_origin(&self, mon: &mut firered_data::Mon) {
        mon.ot_name = self.player_name.clone();
        mon.ot_id = self.trainer_id;
        mon.ot_female = Some(self.player_female);
        mon.met_place = firered_data::region_map::native_section_name(self.map.name())
            .map(str::to_string)
            .unwrap_or_default();
        mon.met_level = mon.level;
        mon.met_game = firered_data::summary_egg::VERSION_FIRE_RED;
        mon.met_location = firered_data::quest_log::native_map_section(self.map.name()).and_then(|id| u8::try_from(id).ok());
    }

    /// Record a species as caught (captures and hatches).
    pub(super) fn dex_catch(&mut self, species: &str) {
        self.dex_see(species);
        if !self.dex_caught.iter().any(|s| s == species) {
            self.dex_caught.push(species.to_string());
        }
    }

}
