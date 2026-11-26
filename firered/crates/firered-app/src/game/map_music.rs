use super::*;

impl FireRedGame {
    /// Restart the map's own song (`Overworld_ChangeMusicToDefault`,
    /// `src/overworld.c` — what `fadedefaultbgm` asks for, M577).
    pub(super) fn play_map_music(&mut self) {
        if self.quest_log_field.music_disabled { return; }
        let name = match self.studio_map_music.get(self.map.name()) {
            Some(Some(name)) => name.as_str(),
            Some(None) => self.map.instance_default_music(),
            None => self.map.instance_music(),
        };
        if let Some(id) = self.sfx.music_id(name) {
            self.sfx.bgm(id);
        }
    }

    /// `Overworld_PlaySpecialMapMusic` (src/overworld.c:1014-1046): the song
    /// the *field* comes back to — the `savebgm` slot when one is set, else
    /// the map's own song, else the surfer's (`GetCurrLocationDefaultMusic`
    /// hands `MUS_SURF` to anyone riding the water, :1041-1042). Every battle's
    /// end hands the field back through
    /// `CB2_ReturnToFieldContinueScriptPlayMapMusic`, which is where the ROM
    /// calls this (src/battle_setup.c:422/:444/:922), and the ferry scenes
    /// save a song (`savebgm MUS_FOLLOW_ME`) exactly so it keeps playing
    /// across the walk (M587).
    pub(super) fn play_special_map_music(&mut self) {
        if self.quest_log_field.music_disabled { return; }
        if let Some(id)=self.special_map_music_id() {
            if self.sfx.current_bgm()!=Some(id) {self.sfx.play_new_map_music(id);}
        }
    }

    pub(super) fn special_map_music_id(&self)->Option<u16> {
        match self.saved_bgm {
            Some(id)=>Some(id),
            None if self.surfing && self.music_can_override(firered_data::sfx::MUS_SURF)=>Some(firered_data::sfx::MUS_SURF),
            None => {
                let name = match self.studio_map_music.get(self.map.name()) {
                    Some(Some(name)) => name.as_str(),
                    Some(None) => self.map.instance_default_music(),
                    None => self.map.instance_music(),
                };
                self.sfx.music_id(name)
            },
        }
    }

    /// `Overworld_TryMapConnectionMusicTransition` (`src/overworld.c:1058-1087`).
    pub(super) fn transition_connected_map_music(&mut self, destination: &str) {
        if self.quest_log_field.music_disabled || self.has_flag("FLAG_DONT_TRANSITION_MUSIC") {
            return;
        }
        let current = self.sfx.current_bgm().unwrap_or(0);
        if current == firered_data::sfx::MUS_SURF {
            return;
        }
        let target_map = self.registry.get(destination);
        let name = match self.studio_map_music.get(target_map.name()) {
            Some(Some(name)) => name.as_str(),
            Some(None) => target_map.instance_default_music(),
            None => target_map.instance_music(),
        };
        let Some(mut new_music) = self.sfx.music_id(name) else {
            return;
        };
        let can_surf_override = !matches!(
            target_map.name(),
            "VictoryRoad_1F"
                | "VictoryRoad_2F"
                | "VictoryRoad_3F"
                | "Route23"
                | "Route23_UnusedHouse"
                | "IndigoPlateau_Exterior"
                | "IndigoPlateau_PokemonCenter_1F"
                | "IndigoPlateau_PokemonCenter_2F"
        );
        if self.surfing && can_surf_override {
            new_music = firered_data::sfx::MUS_SURF;
        }
        if new_music != current {
            if self.bike_riding {
                self.sfx.fade_out_and_fade_in_new_map_music(new_music, 4, 4);
            } else {
                self.sfx.fade_out_and_play_new_map_music(new_music, 8);
            }
        }
    }

    /// `Overworld_MusicCanOverrideMapMusic` (src/overworld.c:1193-1200): the
    /// bike's and surf's songs are held back over the three sections around
    /// Indigo Plateau — Victory Road, Route 23 and the plateau itself
    /// (`MAPSEC_KANTO_VICTORY_ROAD` / `MAPSEC_ROUTE_23` /
    /// `MAPSEC_INDIGO_PLATEAU`, data/maps/*/map.json).
    pub(super) fn music_can_override(&self, music: u16) -> bool {
        if music != firered_data::sfx::MUS_CYCLING && music != firered_data::sfx::MUS_SURF {
            return true;
        }
        !matches!(
            self.map.name(),
            "VictoryRoad_1F"
                | "VictoryRoad_2F"
                | "VictoryRoad_3F"
                | "Route23"
                | "Route23_UnusedHouse"
                | "IndigoPlateau_Exterior"
                | "IndigoPlateau_PokemonCenter_1F"
                | "IndigoPlateau_PokemonCenter_2F"
        )
    }

    /// `GetOnOffBike` (src/bike.c:314-332): mounting hands the music to
    /// `MUS_CYCLING` — saved in the very slot the field comes back to
    /// (`savebgm`, `Overworld_SetSavedMusic` + `Overworld_ChangeMusicTo`) —
    /// and dismounting clears that slot and gives the map's own song back
    /// (`Overworld_ClearSavedMusic` + `Overworld_PlaySpecialMapMusic`).
    pub(super) fn toggle_bike(&mut self) {
        if self.bike_riding {
            self.bike_riding = false;
            // The dismounted walker starts the dispatch over (`BIKE_STATE_NORMAL`'s
            // no-direction arm parks at NOT_MOVING, src/bike.c:83): a turn on
            // foot pays its beat again (M994).
            self.walk_moving = false;
            self.saved_bgm = None;
            self.play_special_map_music();
        } else {
            self.bike_riding = true;
            // `Overworld_ChangeMusicTo` skips a song that is already playing;
            // the port's sound bus is an event log without a current song, so
            // the request always goes out (`play_map_music`'s own habit).
            if self.music_can_override(firered_data::sfx::MUS_CYCLING) {
                self.saved_bgm = Some(firered_data::sfx::MUS_CYCLING);
                self.sfx.bgm(firered_data::sfx::MUS_CYCLING);
            }
        }
    }

}
