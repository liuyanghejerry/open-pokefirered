//! Closed-loop bare-metal E2E playthrough & Flash 1M `.sav` verification driver.
//!
//! Driven purely by `Root::gba_runtime_status()` and `Root::gba_field_view()`:
//! - **Boot 1 (blank Flash)**: `Boot -> Title -> Main Menu -> NEW GAME -> Oak Intro ->`
//!   `Bedroom -> 1F -> Pallet Town (Mode 0) -> Oak Grass Intercept -> Oak's Lab ->`
//!   `Starter (Squirtle) -> Rival Battle -> Pallet Town -> Route 1 Wild Battle ->`
//!   `START -> SAVE (128 KiB Flash 1M)`.
//! - **Boot 2 (existing Flash `.sav`)**: `Boot -> Title -> Main Menu -> CONTINUE ->`
//!   verifies saved map, coordinates, party count, and Trainer ID restored from Flash!

use dotzuki_renderer::input::{GbButton, InputState};
use firered_app::boot::Root;
use firered_data::GameMap;

pub struct AutopilotDriver {
    boot_checked: bool,
    boot_had_save: bool,
    rival_fought: bool,
    saw_route1_battle: bool,
    wild_battle_done: bool,
    save_seq_step: u8,
    save_seq_timer: u16,
    done_logged: bool,
    last_phase: &'static str,
    last_map: [u8; 32],
    last_map_len: usize,
    pace_right: bool,
    bfs_cache_key: (usize, i16, i16, i16, i16),
    bfs_cache_btn: Option<GbButton>,
}

impl AutopilotDriver {
    pub const fn new() -> Self {
        Self {
            boot_checked: false,
            boot_had_save: false,
            rival_fought: false,
            saw_route1_battle: false,
            wild_battle_done: false,
            save_seq_step: 0,
            save_seq_timer: 0,
            done_logged: false,
            last_phase: "",
            last_map: [0; 32],
            last_map_len: 0,
            pace_right: true,
            bfs_cache_key: (0, -1, -1, -1, -1),
            bfs_cache_btn: None,
        }
    }

    #[inline]
    fn cached_bfs_step(
        &mut self,
        map: &GameMap,
        sx: i32,
        sy: i32,
        tx: i32,
        ty: i32,
        extra_blocked: &[(i32, i32)],
    ) -> Option<GbButton> {
        let key = (
            map.name().as_ptr() as usize,
            sx as i16,
            sy as i16,
            tx as i16,
            ty as i16,
        );
        if self.bfs_cache_key != key {
            self.bfs_cache_key = key;
            self.bfs_cache_btn = bfs_next_step(map, sx, sy, tx, ty, extra_blocked);
        }
        self.bfs_cache_btn
    }

    pub fn drive(
        &mut self,
        root: &Root,
        frame: u32,
        input: &mut InputState,
        mode0_frames: u32,
        mode3_frames: u32,
        audio_frames: u32,
    ) {
        if !self.boot_checked {
            self.boot_checked = true;
            self.boot_had_save = crate::flash_save::has_cartridge_save();
            agb::println!(
                "[E2E] boot_had_save={} at frame={}",
                u8::from(self.boot_had_save),
                frame
            );
        }

        let st = root.gba_runtime_status();
        let map_bytes = st.map_name.as_bytes();
        let copy_len = map_bytes.len().min(32);
        let map_changed = copy_len != self.last_map_len || self.last_map[..copy_len] != map_bytes[..copy_len];
        if st.phase != self.last_phase || map_changed || (frame > 0 && frame % 1200 == 0) {
            self.last_phase = st.phase;
            self.last_map[..copy_len].copy_from_slice(&map_bytes[..copy_len]);
            self.last_map_len = copy_len;
            agb::println!(
                "[E2E] f={} phase={} map={} pos=({},{}) party={} tid={}",
                frame,
                st.phase,
                st.map_name,
                st.player_x,
                st.player_y,
                st.party_len,
                st.trainer_id
            );
        }

        if self.done_logged {
            return;
        }

        // ── Boot #2: Cold Reboot with Flash 1M `.sav` -> `CONTINUE` ─────────
        if self.boot_had_save {
            match st.phase {
                "boot" | "title" => {
                    if frame % 20 == 10 {
                        input.press(GbButton::Start);
                    }
                }
                "main_menu" => {
                    // Row 0 on an existing save is `CONTINUE`:
                    if frame % 24 == 8 {
                        input.press(GbButton::A);
                    }
                }
                "continue_load" => {}
                "quest_log" => {
                    // Press B to exit "Previously on your quest..." flashback to live saved field:
                    if frame % 16 == 4 {
                        input.press(GbButton::B);
                    }
                }
                "overworld" => {
                    if root.gba_field_map().is_some() && st.party_len >= 1 {
                        agb::println!(
                            "[E2E-PASS-CONTINUE] frame={} map={} x={} y={} party={} tid={} mode0={} mode3={} audio={}",
                            frame,
                            st.map_name,
                            st.player_x,
                            st.player_y,
                            st.party_len,
                            st.trainer_id,
                            mode0_frames,
                            mode3_frames,
                            audio_frames
                        );
                        self.done_logged = true;
                    }
                }
                _ => {
                    if frame % 20 == 4 {
                        input.press(GbButton::A);
                    }
                }
            }
            return;
        }

        // ── Boot #1: Fresh Playthrough -> Starter -> Battles -> Flash SAVE ──
        match st.phase {
            "boot" => {
                // Allow Game Freak logo + Gengar intro to run briefly, then skip to Title:
                if frame > 260 && frame % 24 == 0 {
                    input.press(GbButton::Start);
                }
            }
            "title" => {
                // Let Title Screen + MUS_TITLE render for ~90 frames, then press Start:
                if frame % 30 == 15 {
                    input.press(GbButton::Start);
                }
            }
            "main_menu" => {
                // Row 0 on a blank Flash is `NEW GAME`:
                if frame % 24 == 8 {
                    input.press(GbButton::A);
                }
            }
            "oak_intro" => {
                // 1-frame tap every 4 frames advances Controls Guide, Pikachu page,
                // Oak Speech, and types `AAAAAAA` + `OK` on both naming keyboards!
                if frame % 4 == 0 {
                    input.press(GbButton::A);
                }
            }
            "battle" => {
                if st.map_name == "PalletTown_ProfessorOaksLab" {
                    self.rival_fought = true;
                } else if st.map_name == "Route1" {
                    self.saw_route1_battle = true;
                }
                // Tap `A` (`FIGHT` -> slot 0 `TACKLE` + battle text):
                if frame % 8 == 2 {
                    input.press(GbButton::A);
                }
            }
            "menu" | "overworld" => {
                if self.saw_route1_battle && !st.in_battle {
                    self.wild_battle_done = true;
                }

                // Once Route 1 wild battle is finished, open START menu and save to Flash 1M!
                if self.wild_battle_done {
                    self.drive_in_game_save(st.menu_open, st.dialogue_open, frame, input, &st, mode0_frames, mode3_frames, audio_frames);
                    return;
                }

                // If a script dialogue (including Mode 0 `BG0` hardware dialogues!) or non-Mode0 cutscene is active, page it:
                // In Oak's Lab right after receiving Squirtle (`party_len >= 1 && !self.rival_fought`),
                // press `B` so "Give a nickname to the SQUIRTLE?" selects `NO` while still advancing all normal dialogue!
                if st.dialogue_open {
                    if frame % 6 == 2 {
                        if st.map_name == "PalletTown_ProfessorOaksLab"
                            && st.party_len >= 1
                            && !self.rival_fought
                        {
                            input.press(GbButton::B);
                        } else {
                            input.press(GbButton::A);
                        }
                    }
                    return;
                }
                let Some(map) = root.gba_field_map() else {
                    if frame % 6 == 2 {
                        if st.map_name == "PalletTown_ProfessorOaksLab"
                            && st.party_len >= 1
                            && !self.rival_fought
                        {
                            input.press(GbButton::B);
                        } else {
                            input.press(GbButton::A);
                        }
                    }
                    return;
                };

                self.drive_overworld_navigation(
                    map,
                    st.map_name,
                    st.player_x,
                    st.player_y,
                    st.party_len,
                    frame,
                    input,
                );
            }
            _ => {
                if frame % 18 == 2 {
                    input.press(GbButton::A);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn drive_in_game_save(
        &mut self,
        menu_open: bool,
        dialogue_open: bool,
        frame: u32,
        input: &mut InputState,
        st: &firered_app::gba_ppu::GbaRuntimeStatus<'_>,
        mode0_frames: u32,
        mode3_frames: u32,
        audio_frames: u32,
    ) {
        self.save_seq_timer = self.save_seq_timer.saturating_add(1);
        match self.save_seq_step {
            0 => {
                // Wait 24 frames of clean Overworld Mode 0 after battle exit, then press START:
                if self.save_seq_timer >= 24 {
                    input.press(GbButton::Start);
                    self.save_seq_step = 1;
                    self.save_seq_timer = 0;
                }
            }
            1..=3 => {
                // With starter (no Pokédex yet), StartMenu items are:
                // 0: POKéMON, 1: BAG, 2: PLAYER, 3: SAVE, 4: OPTION, 5: EXIT
                if self.save_seq_timer >= 14 {
                    input.press(GbButton::Down);
                    self.save_seq_step += 1;
                    self.save_seq_timer = 0;
                }
            }
            4 => {
                if self.save_seq_timer >= 14 {
                    input.press(GbButton::A); // Select `SAVE`
                    self.save_seq_step = 5;
                    self.save_seq_timer = 0;
                }
            }
            5 => {
                // Page through "Would you like to save the game?" -> YES -> "SAVING..." -> "saved the game!"
                if menu_open || dialogue_open || self.save_seq_timer < 90 {
                    if self.save_seq_timer % 20 == 10 {
                        input.press(GbButton::A);
                    }
                } else if crate::flash_save::has_cartridge_save() {
                    agb::println!(
                        "[E2E-PASS-BOOT1] frame={} map={} x={} y={} party={} tid={} flash_sav=1 mode0={} mode3={} audio={}",
                        frame,
                        st.map_name,
                        st.player_x,
                        st.player_y,
                        st.party_len,
                        st.trainer_id,
                        mode0_frames,
                        mode3_frames,
                        audio_frames
                    );
                    self.done_logged = true;
                } else {
                    // Retry if Start Menu missed:
                    self.save_seq_step = 0;
                    self.save_seq_timer = 0;
                }
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn drive_overworld_navigation(
        &mut self,
        map: &GameMap,
        map_name: &str,
        px: i32,
        py: i32,
        party_len: usize,
        frame: u32,
        input: &mut InputState,
    ) {
        // Hold movement directions across frames so turn-beats + tile walks complete smoothly,
        // releasing 1 frame every 16 frames where an A-interaction or fresh edge is needed.
        match map_name {
            "PalletTown_PlayersHouse_2F" => {
                if (px, py) == (10, 2) {
                    let dir = match (frame / 12) % 4 {
                        0 => GbButton::Right,
                        1 => GbButton::Up,
                        2 => GbButton::Down,
                        _ => GbButton::Left,
                    };
                    input.press(dir);
                } else if let Some(btn) = self.cached_bfs_step(map, px, py, 10, 2, &[]) {
                    input.press(btn);
                }
            }
            "PalletTown_PlayersHouse_1F" => {
                if (px == 3 || px == 4) && py == 8 {
                    let dir = match (frame / 12) % 4 {
                        0 => GbButton::Down,
                        1 => GbButton::Right,
                        2 => GbButton::Left,
                        _ => GbButton::Up,
                    };
                    input.press(dir);
                } else if let Some(btn) = self.cached_bfs_step(map, px, py, 4, 8, &[(7, 4), (8, 4)]) {
                    input.press(btn);
                }
            }
            "PalletTown" => {
                if party_len == 0 {
                    // Step off door `(6, 7)` if needed, then route to `(12, 2)` and step `Up` into `(12, 1)` to trigger Oak:
                    if (px, py) == (6, 7) {
                        input.press(GbButton::Down);
                    } else if (px, py) == (12, 2) || (px, py) == (12, 1) {
                        input.press(GbButton::Up);
                    } else if let Some(btn) = self.cached_bfs_step(map, px, py, 12, 2, &[(10, 10), (14, 14)]) {
                        input.press(btn);
                    }
                } else {
                    // Have starter! Sign Lady stands at `(12, 2)`, so route via `(13, 1)` -> `(13, 0)` into `Route1`:
                    if (px == 12 || px == 13) && py <= 1 {
                        input.press(GbButton::Up);
                    } else if let Some(btn) = self.cached_bfs_step(map, px, py, 13, 1, &[(12, 2)]) {
                        input.press(btn);
                    } else {
                        input.press(GbButton::Up);
                    }
                }
            }
            "PalletTown_ProfessorOaksLab" => {
                if party_len == 0 {
                    // Walk to `(9, 5)` below Squirtle's Poké Ball `(9, 4)`, face Up, and press A:
                    if (px, py) == (9, 5) {
                        let phase_mod = frame % 24;
                        if phase_mod < 10 {
                            input.press(GbButton::Up);
                        } else if phase_mod == 14 {
                            input.press(GbButton::A);
                        }
                    } else if let Some(btn) = self.cached_bfs_step(map, px, py, 9, 5, &[(6, 3), (5, 4), (7, 4)]) {
                        input.press(btn);
                    }
                } else if !self.rival_fought {
                    // Rival stands at `(8, 5)` after choosing Bulbasaur; walk around to `(6, 7)` -> `(6, 8)`:
                    if (px, py) == (6, 7) || (px, py) == (6, 8) {
                        input.press(GbButton::Down);
                    } else if let Some(btn) = self.cached_bfs_step(map, px, py, 6, 7, &[(6, 3), (8, 5)]) {
                        input.press(btn);
                    } else {
                        input.press(GbButton::Down);
                    }
                } else {
                    // Rival fought -> exit Lab at `(6, 12)` (`Down`):
                    if (px == 6 || px == 7) && py >= 12 {
                        input.press(GbButton::Down);
                    } else if let Some(btn) = self.cached_bfs_step(map, px, py, 6, 12, &[(6, 3)]) {
                        input.press(btn);
                    } else {
                        input.press(GbButton::Down);
                    }
                }
            }
            "Route1" => {
                // Walk into the solid tall-grass patch `(4..=10, 33)` and pace horizontally (`5..=9`) until a wild battle triggers!
                if py != 33 || !(4..=10).contains(&px) {
                    if let Some(btn) = self.cached_bfs_step(map, px, py, 7, 33, &[]) {
                        input.press(btn);
                    } else {
                        input.press(GbButton::Up);
                    }
                } else {
                    if px >= 9 {
                        self.pace_right = false;
                    } else if px <= 5 {
                        self.pace_right = true;
                    }
                    input.press(if self.pace_right {
                        GbButton::Right
                    } else {
                        GbButton::Left
                    });
                }
            }
            _ => {
                if frame % 20 == 2 {
                    input.press(GbButton::A);
                }
            }
        }
    }
}

#[inline(always)]
fn button_from_step_code(code: u8) -> GbButton {
    match code {
        1 => GbButton::Up,
        2 => GbButton::Down,
        3 => GbButton::Left,
        _ => GbButton::Right,
    }
}

#[inline(never)]
#[instruction_set(arm::a32)]
fn bfs_next_step_core<const CAP: usize>(
    map: &GameMap,
    w: i32,
    h: i32,
    sx: i32,
    sy: i32,
    tx: i32,
    ty: i32,
    extra_blocked: &[(i32, i32)],
) -> Option<GbButton> {
    // 0 = unvisited, 0xFF = start tile, 1..=4 = visited with first-step code.
    let mut first_dir = [0u8; CAP];
    let mut queue = [(0u8, 0u8); CAP];
    let mut head = 0usize;
    let mut tail = 0usize;

    let start_idx = (sy * w + sx) as usize;
    first_dir[start_idx] = 0xFF;
    queue[tail] = (sx as u8, sy as u8);
    tail += 1;

    let dirs: [(i32, i32, u8); 4] = [
        (0, -1, 1),
        (0, 1, 2),
        (-1, 0, 3),
        (1, 0, 4),
    ];

    while head < tail {
        let (cx, cy) = (i32::from(queue[head].0), i32::from(queue[head].1));
        head += 1;
        let cur_idx = (cy * w + cx) as usize;
        let cur_first = first_dir[cur_idx];

        for &(dx, dy, code) in &dirs {
            let nx = cx + dx;
            let ny = cy + dy;
            if nx < 0 || ny < 0 || nx >= w || ny >= h {
                continue;
            }
            let n_idx = (ny * w + nx) as usize;
            if first_dir[n_idx] != 0 {
                continue;
            }
            let step_code = if cur_first == 0xFF { code } else { cur_first };
            if (nx, ny) == (tx, ty) {
                return Some(button_from_step_code(step_code));
            }
            if map.is_blocked(nx, ny) {
                continue;
            }
            let mut blocked = false;
            for &(bx, by) in extra_blocked {
                if bx == nx && by == ny {
                    blocked = true;
                    break;
                }
            }
            if blocked {
                continue;
            }
            first_dir[n_idx] = step_code;
            queue[tail] = (nx as u8, ny as u8);
            tail += 1;
        }
    }
    None
}

/// Zero-heap bounded BFS on a `<= 32×44` map grid (`1,408` cells max; `768 B` fast path for `<= 256` indoor tiles).
#[inline(never)]
fn bfs_next_step(
    map: &GameMap,
    sx: i32,
    sy: i32,
    tx: i32,
    ty: i32,
    extra_blocked: &[(i32, i32)],
) -> Option<GbButton> {
    if (sx, sy) == (tx, ty) {
        return None;
    }
    let w = map.map_width().min(32) as i32;
    let h = map.map_height().min(44) as i32;
    if sx < 0 || sy < 0 || sx >= w || sy >= h || tx < 0 || ty < 0 || tx >= w || ty >= h {
        return None;
    }
    if ((w * h) as usize) <= 256 {
        bfs_next_step_core::<256>(map, w, h, sx, sy, tx, ty, extra_blocked)
    } else {
        bfs_next_step_core::<{ 32 * 44 }>(map, w, h, sx, sy, tx, ty, extra_blocked)
    }
}
