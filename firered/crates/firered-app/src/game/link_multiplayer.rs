//! `FireRedGame` integration for Cable Link, GBA Wireless Adapter, Direct Corner,
//! Union Room, Trade Center, Colosseum (2P Single/Double & 4P Multi), Pokémon Jump,
//! Dodrio Berry-Picking, and Berry Crush.

use super::*;
use crate::link_session::{
    draw_link_screen, is_poke_jump_species, poke_jump_type, BattleTurnAction, BattleUiStage,
    BerryCrushGame, BerryCrushStage, DodrioBerryPickingGame, HandshakeKind, HandshakeState,
    LinkBattleMode, LinkColosseumBattle, LinkScreen, LinkSubsystem, LinkTradeRoom, PeerRecord,
    PokemonJumpGame, RoomRecord, TradeUiStage, UnionBoardOffer, UnionBoardStage,
    UnionRoomBoardScreen, WirelessPartyPicker, WirelessPickKind,
};
use crate::union_room_chat::{
    ChatEvent, ChatHubState, ChatUiStage, UnionRoomChatScreen, WirelessStatusScreen,
    KB_SWAP_OPTIONS,
};
use firered_data::sfx as songs;

impl FireRedGame {
    pub(crate) fn configure_link(
        &mut self,
        hub_dir: Option<String>,
        wireless_adapter: bool,
        player_slot: Option<u8>,
    ) {
        self.link.configure(hub_dir, wireless_adapter, player_slot);
    }

    pub(super) fn base_peer_record(&self) -> PeerRecord {
        let (x, y) = self.actor.tile();
        let pt = crate::trainer_card_data::PlayTime::from_frames(self.play_frames);
        PeerRecord {
            slot: self.link.player_slot,
            name: if self.player_name.is_empty() {
                "RED".into()
            } else {
                self.player_name.clone()
            },
            trainer_id: self.trainer_id,
            female: self.player_female,
            stars: self.generated_trainer_card().stars,
            game_version: self.link.game_version,
            has_national_dex: self.national_dex_enabled(),
            can_link_with_rs: self.has_flag("FLAG_SYS_CAN_LINK_WITH_RS"),
            play_time_hours: pt.hours,
            play_time_minutes: pt.minutes as u8,
            pokedex_caught: self.dex_caught.len() as u16,
            wireless: self.link.wireless_adapter,
            union_board_offer: self.link.union_board_offer.as_deref().cloned(),
            map: self.map.name().to_string(),
            x,
            y,
            greeting: self
                .easy_chat_profile
                .first()
                .filter(|s| !s.is_empty())
                .cloned()
                .unwrap_or_else(|| "HELLO! NICE TO MEET YOU!".into()),
            party: self.party.clone(),
            ..PeerRecord::default()
        }
    }

    /// `CanTradeSelectedMon` (`src/trade.c:2743-2806`): validates whether `slot`
    /// in `self.party` can be traded to `partner`.
    pub(super) fn can_trade_selected_mon(
        &self,
        slot: usize,
        partner: Option<&PeerRecord>,
    ) -> Result<(), &'static str> {
        let Some(mon) = self.party.get(slot) else {
            return Err("That POKéMON can't be traded now.");
        };
        if mon.is_bad_egg {
            return Err("That POKéMON can't be traded now.");
        }
        if matches!(mon.species.as_str(), "MEW" | "DEOXYS") && !mon.modern_fateful_encounter {
            return Err("That POKéMON can't be traded now.");
        }
        let nat_no = self.pokedex.national_no(&mon.species).unwrap_or(0);
        if !self.national_dex_enabled() {
            if mon.is_egg {
                return Err("An EGG can't be traded now.");
            }
            if nat_no > 151 {
                return Err("That POKéMON can't be traded now.");
            }
        }
        if let Some(p) = partner {
            let partner_is_rs = matches!(p.game_version, 1 | 2);
            if !partner_is_rs && !p.has_national_dex {
                if mon.is_egg {
                    return Err("An EGG can't be traded now.");
                }
                if nat_no > 151 {
                    return Err("That POKéMON can't be traded now.");
                }
            }
        }
        if !mon.is_egg && mon.hp > 0 {
            let other_alive = self
                .party
                .iter()
                .enumerate()
                .any(|(i, m)| i != slot && !m.is_egg && !m.is_bad_egg && m.hp > 0);
            if !other_alive {
                return Err("That's your only POKéMON for battle.");
            }
        }
        Ok(())
    }

    /// `SetCableClubWarp` (`src/field_specials.c` / `src/overworld.c`):
    /// Direct Corner stands at `x >= 8` (barrier at `(9, 3)`, inside tile `(9, 2)`),
    /// while Union Room and Joyful Game Corner stand at `x < 8` (barrier at `(5, 3)`,
    /// inside tile `(5, 2)`). `CableClub_OnFrame` walks the player 2 tiles south
    /// from `(9, 2)` / `(5, 2)` and closes the barrier at `y = 3`.
    pub(super) fn set_cable_club_warp(&mut self) {
        let (px, _) = self.actor.tile();
        let rx = if px >= 8 { 9 } else { 5 };
        self.dynamic_warp_dest = Some((self.map.name().to_string(), rx, 2));
        self.dynamic_warp_dest_id = Some(-1);
    }

    /// `DoCableClubWarp`: warps to `self.warp_destination` when `setwarp` armed one
    /// (`TradeCenter`), or no-ops if a preceding `warp` command already loaded the
    /// Colosseum map.
    pub(super) fn do_cable_club_warp(&mut self) {
        if let Some(target_map) = self.warp_destination.map() {
            let target = target_map.to_string();
            if self.map.name() != target {
                let (x, y) = self.warp_destination.coords();
                let id = self.warp_destination.warp_id();
                self.enter_map_at_warp(&target, i32::from(x), i32::from(y), id);
            }
        }
    }

    pub(super) fn has_at_least_one_berry(&self) -> u16 {
        u16::from(self.bag.slots.iter().any(|(id, qty)| {
            *qty > 0
                && matches!(
                    self.items.get(id).and_then(|d| d.pocket.as_deref()),
                    Some("BERRY_POUCH" | "BERRIES")
                )
        }))
    }

    pub(super) fn is_pokemon_jump_species_in_party(&self) -> u16 {
        u16::from(
            self.party
                .iter()
                .any(|m| !m.is_egg && is_poke_jump_species(&m.species)),
        )
    }

    pub(super) fn begin_choose_mon_for_wireless_minigame(&mut self, caller: ScriptEngine) {
        let kind = if self.vars.get("VAR_0x8005") == 0 {
            WirelessPickKind::PokemonJump
        } else {
            WirelessPickKind::DodrioBerryPicking
        };
        self.link.screen = Some(LinkScreen::WirelessPartyPick(WirelessPartyPicker {
            kind,
            cursor: 0,
            notice: None,
        }));
        self.link.handshake = Some(HandshakeState {
            kind: HandshakeKind::WirelessLead(u16::MAX),
            frames: 0,
            prompted_ready: true,
            confirm_stage: false,
            min_players: 1,
            max_players: 1,
            caller_native: caller == ScriptEngine::Native,
            wait_taken: false,
        });
    }

    pub(super) fn start_linkup_special(&mut self, kind: HandshakeKind, caller: ScriptEngine) {
        if !self.link.has_hub()
            && matches!(kind, HandshakeKind::CableTrade | HandshakeKind::CableBattle(_))
        {
            self.start_cable_linkup(caller);
            return;
        }
        let (min_players, max_players) = match kind {
            HandshakeKind::CableTrade => (2, 2),
            HandshakeKind::CableBattle(svc) => {
                if svc == 5 {
                    (4, 4)
                } else {
                    (2, 2)
                }
            }
            HandshakeKind::WirelessLead(g) | HandshakeKind::WirelessJoin(g) => {
                LinkSubsystem::group_bounds(g)
            }
            HandshakeKind::TradeSeat(_) => (2, 2),
            HandshakeKind::ColosseumSpot(_) => {
                if self.vars.get("VAR_0x8004") == 5
                    || self.vars.get("VAR_CABLE_CLUB_STATE") == 5
                    || self.map.name() == "BattleColosseum_4P"
                {
                    (4, 4)
                } else {
                    (2, 2)
                }
            }
            HandshakeKind::UnionRoomDialog => (1, 1),
        };

        if let HandshakeKind::ColosseumSpot(_) = kind {
            if min_players == 4 {
                if self.saved_player_party.is_empty() {
                    self.save_player_party_to_bank();
                }
                if self.selected_party_order.can_confirm() {
                    let _ = self.reduce_player_party_to_three();
                } else if self.party.len() > 3 {
                    self.party.truncate(3);
                }
            }
        }

        let mut rec = self.base_peer_record();
        match kind {
            HandshakeKind::CableTrade => {
                if !self
                    .link
                    .read_peers()
                    .iter()
                    .any(|p| p.slot != self.link.player_slot && p.awaiting_linkup && !p.canceled)
                {
                    let prev = self.link.read_room().map_or(0, |r| r.session_id);
                    self.link.write_room(&RoomRecord {
                        session_id: prev.wrapping_add(1),
                        ..RoomRecord::default()
                    });
                }
                rec.cable_service = 3;
                rec.awaiting_linkup = true;
            }
            HandshakeKind::CableBattle(svc) => {
                if !self
                    .link
                    .read_peers()
                    .iter()
                    .any(|p| p.slot != self.link.player_slot && p.awaiting_linkup && !p.canceled)
                {
                    let prev = self.link.read_room().map_or(0, |r| r.session_id);
                    self.link.write_room(&RoomRecord {
                        session_id: prev.wrapping_add(1),
                        ..RoomRecord::default()
                    });
                }
                rec.cable_service = svc;
                rec.awaiting_linkup = true;
            }
            HandshakeKind::WirelessLead(group) => {
                rec.wireless = true;
                rec.wireless_group = group;
                rec.is_leader = true;
                rec.awaiting_linkup = true;
                let prev_session = self.link.read_room().map_or(0, |r| r.session_id);
                self.link.write_room(&RoomRecord {
                    session_id: prev_session.wrapping_add(1),
                    wireless: true,
                    service_or_group: group,
                    leader_slot: self.link.player_slot,
                    result_code: 0,
                    participants: vec![self.link.player_slot],
                    seat_started: false,
                    rng_seed: 0x5150_2026 ^ self.trainer_id,
                    trade_epoch: 0,
                });
            }
            HandshakeKind::WirelessJoin(group) => {
                rec.wireless = true;
                rec.wireless_group = group;
                rec.is_leader = false;
                rec.awaiting_linkup = true;
            }
            HandshakeKind::TradeSeat(seat) | HandshakeKind::ColosseumSpot(seat) => {
                rec.in_seat = true;
                rec.seat_id = seat;
                let _ = self.show_script_field_message(
                    firered_data::field_text_native::authored_source(
                        "Please wait.\n… … B Button: Cancel",
                    )
                    .unwrap_or_else(|_| vec![255]),
                    true,
                    caller,
                    None,
                );
            }
            HandshakeKind::UnionRoomDialog => {}
        }
        self.link.write_peer(rec);
        self.link.handshake = Some(HandshakeState {
            kind,
            frames: 0,
            prompted_ready: false,
            confirm_stage: false,
            min_players,
            max_players,
            caller_native: caller == ScriptEngine::Native,
            wait_taken: false,
        });
    }

    pub(super) fn take_link_handshake_wait(&mut self, caller: ScriptEngine) -> bool {
        if let Some(h) = self.link.handshake.as_mut() {
            if !h.wait_taken && h.caller_native == (caller == ScriptEngine::Native) {
                h.wait_taken = true;
                return true;
            }
        }
        if matches!(
            self.link.screen,
            Some(LinkScreen::WirelessStatus(_) | LinkScreen::UnionRoomChat(_))
        ) {
            return true;
        }
        // Check wireless post-door entry (`CableClub_EventScript_EnterWirelessLinkRoom`
        // / `CableClub_EventScript_EnterMinigame` end with `release -> waitstate -> end`!).
        if let Some(group) = self.link.active_wireless_group.take() {
            return self.launch_wireless_group_destination(group, caller);
        }
        // Check Union Room peer/attendant interaction (`UnionRoom_EventScript_Player1..8` / `Attendant`).
        if self.map.name() == "UnionRoom" {
            let code = self.vars.get("VAR_RESULT");
            if (1..=9).contains(&code) {
                return self.handle_union_room_waitstate(code, caller);
            }
        }
        false
    }

    fn launch_wireless_group_destination(&mut self, group: u16, caller: ScriptEngine) -> bool {
        let peers = self.link.read_peers();
        let room_count = self
            .link
            .read_room()
            .map(|r| r.participants.len())
            .unwrap_or_else(|| peers.len())
            .max(2);
        match group {
            0 => {
                // LINK_GROUP_SINGLE_BATTLE
                self.heal_party();
                self.save_player_party_to_bank();
                self.vars.set("VAR_0x8004", 1);
                self.vars.set("VAR_CABLE_CLUB_STATE", 1);
                self.set_cable_club_warp();
                self.enter_map_at_warp("BattleColosseum_2P", 6, 8, -1);
                false
            }
            1 => {
                // LINK_GROUP_DOUBLE_BATTLE
                self.heal_party();
                self.save_player_party_to_bank();
                self.vars.set("VAR_0x8004", 2);
                self.vars.set("VAR_CABLE_CLUB_STATE", 2);
                self.set_cable_club_warp();
                self.enter_map_at_warp("BattleColosseum_2P", 6, 8, -1);
                false
            }
            2 => {
                // LINK_GROUP_MULTI_BATTLE
                self.heal_party();
                self.save_player_party_to_bank();
                self.vars.set("VAR_0x8004", 5);
                self.vars.set("VAR_CABLE_CLUB_STATE", 5);
                self.set_cable_club_warp();
                self.enter_map_at_warp("BattleColosseum_4P", 5, 8, -1);
                false
            }
            3 => {
                // LINK_GROUP_TRADE
                self.vars.set("VAR_0x8004", 3);
                self.vars.set("VAR_CABLE_CLUB_STATE", 3);
                self.set_cable_club_warp();
                self.enter_map_at_warp("TradeCenter", 5, 8, -1);
                false
            }
            4 => {
                // LINK_GROUP_POKEMON_JUMP
                self.vars.set("VAR_CABLE_CLUB_STATE", 8);
                self.set_cable_club_warp();
                let slot = self
                    .link
                    .chosen_minigame_slot
                    .unwrap_or_else(|| self.vars.get("VAR_0x8004") as usize);
                let species = self
                    .party
                    .get(slot)
                    .map(|m| m.species.clone())
                    .unwrap_or_else(|| "PIKACHU".into());
                let jtype = poke_jump_type(&species);
                let mut rec = self.base_peer_record();
                rec.wireless = true;
                rec.wireless_group = 4;
                rec.minigame_mon_species = species.clone();
                rec.minigame_ready = true;
                self.link.write_peer(rec);
                self.link.screen = Some(LinkScreen::PokemonJump(PokemonJumpGame {
                    mon_species: species,
                    jump_type: jtype,
                    players: room_count,
                    frame: 0,
                    rope_phase: 0,
                    jump_air_frames: 0,
                    jumps_in_row: 0,
                    excellents_in_row: 0,
                    current_excellent_streak: 0,
                    score: 0,
                    sync_bonuses: 0,
                    finished: false,
                    finish_timer: 0,
                    message: "Press A to jump the VINE WHIP! (B: Finish)".into(),
                }));
                let _ = caller;
                false
            }
            5 => {
                // LINK_GROUP_BERRY_CRUSH
                self.vars.set("VAR_0x8004", 7);
                self.vars.set("VAR_CABLE_CLUB_STATE", 7);
                self.set_cable_club_warp();
                let berries: Vec<(String, u16)> = self
                    .bag
                    .slots
                    .iter()
                    .filter(|(id, qty)| {
                        *qty > 0
                            && matches!(
                                self.items.get(id).and_then(|d| d.pocket.as_deref()),
                                Some("BERRY_POUCH" | "BERRIES")
                            )
                    })
                    .cloned()
                    .collect();
                let mut rec = self.base_peer_record();
                rec.wireless = true;
                rec.wireless_group = 5;
                rec.minigame_ready = false;
                self.link.write_peer(rec);
                self.link.screen = Some(LinkScreen::BerryCrush(BerryCrushGame {
                    players: room_count,
                    stage: BerryCrushStage::SelectBerry,
                    available_berries: berries,
                    cursor: 0,
                    chosen_berry: None,
                    berry_consumed: false,
                    frames_left: 120,
                    local_presses: 0,
                    powder_gained: 0,
                    speed_hundredths: 0,
                    message: "Select a BERRY to put in the crusher.".into(),
                }));
                let _ = caller;
                false
            }
            6 => {
                // LINK_GROUP_BERRY_PICKING
                self.vars.set("VAR_CABLE_CLUB_STATE", 8);
                self.set_cable_club_warp();
                let mut rec = self.base_peer_record();
                rec.wireless = true;
                rec.wireless_group = 6;
                rec.minigame_mon_species = "DODRIO".into();
                rec.minigame_ready = true;
                self.link.write_peer(rec);
                self.link.screen = Some(LinkScreen::BerryPicking(DodrioBerryPickingGame {
                    mon_species: "DODRIO".into(),
                    players: room_count.max(3),
                    frame: 0,
                    head_dir: 1,
                    falling: vec![(1, 30, 0)],
                    berries_picked: 0,
                    streak: 0,
                    best_five_streak: 0,
                    misses: 0,
                    score: 0,
                    reward_berry: None,
                    finished: false,
                    finish_timer: 0,
                    message: "Left/Up/Right: Move heads! (B: Finish)".into(),
                }));
                let _ = caller;
                false
            }
            _ => false,
        }
    }

    fn resume_script_from_link(&mut self, native: bool) {
        self.native_hide_field_message();
        self.dialogue = None;
        if let Some(run) = self.script_run.as_mut() {
            if run.wait == ScriptWait::CableLinkup {
                run.wait = ScriptWait::None;
                if native {
                    self.native_script_enable();
                }
            }
        }
    }

    pub(super) fn tick_link_handshake(&mut self, input: &InputState) {
        // Check if a partner exited the link room while we are standing in TradeCenter/Colosseum.
        if self.link.screen.is_none()
            && self.script_run.is_none()
            && self.warp_anim.is_none()
            && matches!(
                self.map.name(),
                "TradeCenter" | "BattleColosseum_2P" | "BattleColosseum_4P"
            )
            && (self.link.read_peers().iter().any(|p| p.exit_room)
                || self.link.read_room().is_some_and(|r| r.result_code == 99))
        {
            self.cleanup_link_room_state();
            self.return_from_link_room();
            return;
        }

        if self.map.name() == "UnionRoom" {
            self.tick_union_room();
        }

        let Some(mut h) = self.link.handshake.take() else { return };
        if self.link.screen.is_some() {
            // Picker owns handshake until closed.
            self.link.handshake = Some(h);
            return;
        }
        h.frames = h.frames.saturating_add(1);
        let keys = self.native_field_message_keys();
        let b_pressed = keys.is_just_pressed(GbButton::B) || input.is_just_pressed(GbButton::B);
        let a_pressed = keys.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::A);

        if h.kind == HandshakeKind::UnionRoomDialog {
            let start_pressed =
                keys.is_just_pressed(GbButton::Start) || input.is_just_pressed(GbButton::Start);
            let select_pressed =
                keys.is_just_pressed(GbButton::Select) || input.is_just_pressed(GbButton::Select);
            let chat_pressed = keys.is_just_pressed(GbButton::R)
                || input.is_just_pressed(GbButton::R)
                || keys.is_just_pressed(GbButton::L)
                || input.is_just_pressed(GbButton::L);
            if h.frames >= 8 && start_pressed {
                if let Some(peer) = self.link.union_dialog_peer.clone() {
                    self.sfx.play(songs::SE_SELECT);
                    self.resume_script_from_link(h.caller_native);
                    self.script_lock = false;
                    self.script_lock_all = false;
                    self.open_peer_trainer_card(&peer);
                    return;
                }
            } else if h.frames >= 8 && select_pressed {
                if let Some(peer) = self.link.union_dialog_peer.clone() {
                    let caller = if h.caller_native {
                        ScriptEngine::Native
                    } else {
                        ScriptEngine::Legacy
                    };
                    if self.try_start_union_room_battle(&peer, h.caller_native, caller) {
                        return;
                    }
                    self.link.handshake = Some(h);
                    return;
                }
            } else if h.frames >= 8 && chat_pressed {
                let peer = self.link.union_dialog_peer.clone();
                self.sfx.play(songs::SE_SELECT);
                self.resume_script_from_link(h.caller_native);
                self.script_lock = false;
                self.script_lock_all = false;
                self.start_or_join_union_room_chat(peer.as_deref());
                return;
            } else if h.frames >= 8 && (a_pressed || b_pressed) {
                self.sfx.play(songs::SE_SELECT);
                self.resume_script_from_link(h.caller_native);
            } else {
                // Auto-accept incoming Union Room battle or chat invite if partner initiated!
                if let Some(peer) = self.link.union_dialog_peer.clone() {
                    let peers_now = self.link.read_peers();
                    if let Some(p_chat) = peers_now.iter().find(|p| {
                        p.slot == peer.slot
                            && p.union_chat_room.is_some()
                            && p.union_chat_room != self.link.last_left_union_chat_room
                            && p.union_chat_invited_slot == Some(self.link.player_slot)
                    }) {
                        self.resume_script_from_link(h.caller_native);
                        self.script_lock = false;
                        self.script_lock_all = false;
                        self.start_or_join_union_room_chat(Some(p_chat));
                        return;
                    }
                    let live_partner = peers_now
                        .into_iter()
                        .find(|p| p.slot == peer.slot && p.union_battle_ready);
                    if let Some(p_ready) = live_partner {
                        let eligible: Vec<Mon> = self
                            .party
                            .iter()
                            .filter(|m| !m.is_egg && !m.is_bad_egg && m.level <= 30)
                            .take(2)
                            .cloned()
                            .collect();
                        if eligible.len() >= 2 {
                            self.launch_union_room_battle_with(&p_ready, eligible, h.caller_native);
                            return;
                        }
                    }
                }
                self.link.handshake = Some(h);
            }
            return;
        }

        if b_pressed {
            if matches!(h.kind, HandshakeKind::ColosseumSpot(_))
                && h.min_players == 4
                && !self.saved_player_party.is_empty()
            {
                self.load_player_party_from_bank();
            }
            let mut rec = self.base_peer_record();
            rec.canceled = true;
            self.link.write_peer(rec);
            if !matches!(
                h.kind,
                HandshakeKind::TradeSeat(_) | HandshakeKind::ColosseumSpot(_)
            ) {
                self.vars.set("VAR_RESULT", 5); // LINKUP_FAILED
            }
            self.sfx.play(songs::SE_SELECT);
            self.resume_script_from_link(h.caller_native);
            return;
        }

        match h.kind {
            HandshakeKind::CableTrade | HandshakeKind::CableBattle(_) => {
                let my_svc = match h.kind {
                    HandshakeKind::CableTrade => 3,
                    HandshakeKind::CableBattle(svc) => svc,
                    _ => 0,
                };
                // Check if the master already committed a result for our slot in `room.json`!
                if let Some(room) = self.link.read_room() {
                    if !room.wireless
                        && room.result_code != 0
                        && room.participants.contains(&self.link.player_slot)
                    {
                        self.script_strings[0] = room.participants.len().to_string();
                        let mut rec = self.base_peer_record();
                        rec.cable_service = my_svc;
                        rec.awaiting_linkup = false;
                        self.link.write_peer(rec);
                        self.vars.set("VAR_RESULT", room.result_code);
                        self.resume_script_from_link(h.caller_native);
                        return;
                    }
                }
                let peers: Vec<PeerRecord> = self
                    .link
                    .read_peers()
                    .into_iter()
                    .filter(|p| p.awaiting_linkup && !p.canceled && p.cable_service != 0)
                    .collect();
                if peers.len() >= 2 {
                    let is_master = peers[0].slot == self.link.player_slot;
                    if !h.prompted_ready && h.frames >= 4 {
                        h.prompted_ready = true;
                        let msg = if is_master {
                            self.sfx.play(songs::SE_PIN);
                            "When all players are ready…\nA Button: Confirm\nB Button: Cancel"
                        } else {
                            self.sfx.play(songs::SE_BOO);
                            "Awaiting linkup…\n… … B Button: Cancel"
                        };
                        let caller = if h.caller_native {
                            ScriptEngine::Native
                        } else {
                            ScriptEngine::Legacy
                        };
                        if let Ok(raw) = firered_data::field_text_native::authored_source(msg) {
                            let _ = self.show_script_field_message(raw, true, caller, None);
                        }
                    }
                    if is_master && h.prompted_ready && a_pressed {
                        let result_code = if peers.iter().any(|p| p.cable_service != my_svc) {
                            3 // LINKUP_DIFF_SELECTIONS
                        } else if peers.len() < h.min_players || peers.len() > h.max_players {
                            4 // LINKUP_WRONG_NUM_PLAYERS
                        } else if h.kind == HandshakeKind::CableTrade && peers.len() == 2 {
                            // `GetGameProgressForLinkTrade` (`src/trade.c:2808-2860`):
                            // FRLG (4/5) <-> RS (1/2) or Emerald (3) requires `FLAG_SYS_CAN_LINK_WITH_RS`!
                            Self::cable_trade_progress_result(&peers[0], &peers[1])
                        } else {
                            1 // LINKUP_SUCCESS
                        };
                        self.script_strings[0] = peers.len().to_string();
                        let prev = self.link.read_room().map_or(0, |r| r.session_id);
                        self.link.write_room(&RoomRecord {
                            session_id: prev.wrapping_add(1),
                            wireless: false,
                            service_or_group: my_svc,
                            leader_slot: self.link.player_slot,
                            result_code,
                            participants: peers.iter().map(|p| p.slot).collect(),
                            seat_started: false,
                            rng_seed: 0x1357_9BDF ^ self.trainer_id,
                            trade_epoch: 0,
                        });
                        let mut rec = self.base_peer_record();
                        rec.cable_service = my_svc;
                        rec.awaiting_linkup = false;
                        self.link.write_peer(rec);
                        self.sfx.play(songs::SE_SELECT);
                        self.vars.set("VAR_RESULT", result_code);
                        self.resume_script_from_link(h.caller_native);
                        return;
                    }
                }
            }
            HandshakeKind::WirelessLead(group) => {
                if !h.prompted_ready && h.frames >= 2 {
                    h.prompted_ready = true;
                    let caller = if h.caller_native {
                        ScriptEngine::Native
                    } else {
                        ScriptEngine::Legacy
                    };
                    if let Ok(raw) = firered_data::field_text_native::authored_source(
                        "When all players are ready…\nA Button: Confirm\nB Button: Cancel",
                    ) {
                        let _ = self.show_script_field_message(raw, true, caller, None);
                    }
                }
                if h.prompted_ready && a_pressed && self.link.has_hub() {
                    let group_peers: Vec<PeerRecord> = self
                        .link
                        .read_peers()
                        .into_iter()
                        .filter(|p| {
                            p.wireless
                                && p.wireless_group == group
                                && p.awaiting_linkup
                                && !p.canceled
                        })
                        .collect();
                    if group_peers.len() < h.min_players || group_peers.len() > h.max_players {
                        self.sfx.play(songs::SE_BOO);
                        let caller = if h.caller_native {
                            ScriptEngine::Native
                        } else {
                            ScriptEngine::Legacy
                        };
                        let msg = format!(
                            "Need {} players to start!\n(Currently: {} — B: Cancel)",
                            h.min_players,
                            group_peers.len()
                        );
                        if let Ok(raw) = firered_data::field_text_native::authored_source(&msg) {
                            let _ = self.show_script_field_message(raw, true, caller, None);
                        }
                    } else {
                        let prev = self.link.read_room().map_or(0, |r| r.session_id);
                        self.link.write_room(&RoomRecord {
                            session_id: prev.wrapping_add(1),
                            wireless: true,
                            service_or_group: group,
                            leader_slot: self.link.player_slot,
                            result_code: 1,
                            participants: group_peers.iter().map(|p| p.slot).collect(),
                            seat_started: false,
                            rng_seed: 0x2468_ACE1 ^ self.trainer_id,
                            trade_epoch: 0,
                        });
                        let mut rec = self.base_peer_record();
                        rec.wireless = true;
                        rec.wireless_group = group;
                        rec.awaiting_linkup = false;
                        self.link.write_peer(rec);
                        self.link.active_wireless_group = Some(group);
                        self.sfx.play(songs::SE_SELECT);
                        self.vars.set("VAR_RESULT", 1);
                        self.resume_script_from_link(h.caller_native);
                        return;
                    }
                }
            }
            HandshakeKind::WirelessJoin(group) => {
                if !h.prompted_ready && h.frames >= 2 {
                    h.prompted_ready = true;
                    let caller = if h.caller_native {
                        ScriptEngine::Native
                    } else {
                        ScriptEngine::Legacy
                    };
                    if let Ok(raw) = firered_data::field_text_native::authored_source(
                        "Awaiting linkup…\n… … B Button: Cancel",
                    ) {
                        let _ = self.show_script_field_message(raw, true, caller, None);
                    }
                }
                if self.link.has_hub() {
                    if let Some(room) = self.link.read_room() {
                        if room.wireless
                            && room.service_or_group == group
                            && room.result_code == 1
                            && room.participants.contains(&self.link.player_slot)
                        {
                            let mut rec = self.base_peer_record();
                            rec.wireless = true;
                            rec.wireless_group = group;
                            rec.awaiting_linkup = false;
                            self.link.write_peer(rec);
                            self.link.active_wireless_group = Some(group);
                            self.vars.set("VAR_RESULT", 1);
                            self.resume_script_from_link(h.caller_native);
                            return;
                        }
                    }
                }
            }
            HandshakeKind::TradeSeat(_seat) => {
                let seated: Vec<PeerRecord> = self
                    .link
                    .read_peers()
                    .into_iter()
                    .filter(|p| p.in_seat && !p.canceled && p.map == "TradeCenter")
                    .collect();
                if seated.len() >= 2 {
                    if let Some(partner) = seated.into_iter().find(|p| p.slot != self.link.player_slot)
                    {
                        self.resume_script_from_link(h.caller_native);
                        self.script_lock = false;
                        self.script_lock_all = false;
                        self.link.screen = Some(LinkScreen::TradeRoom(LinkTradeRoom {
                            partner_slot: partner.slot,
                            partner_name: partner.name,
                            partner_party: partner.party,
                            cursor: 0,
                            action_cursor: 0,
                            stage: TradeUiStage::Browse,
                            local_offer: None,
                            trade_epoch: 0,
                            notice: None,
                        }));
                        return;
                    }
                }
            }
            HandshakeKind::ColosseumSpot(spot) => {
                let target_map = self.map.name().to_string();
                let mut seated: Vec<PeerRecord> = self
                    .link
                    .read_peers()
                    .into_iter()
                    .filter(|p| p.in_seat && !p.canceled && p.map == target_map)
                    .collect();
                seated.sort_by_key(|p| p.seat_id);
                seated.dedup_by_key(|p| p.seat_id);
                if seated.len() >= h.min_players {
                    let mode = if h.min_players == 4 {
                        LinkBattleMode::Multi4P
                    } else if self.vars.get("VAR_0x8004") == 2
                        || self.vars.get("VAR_CABLE_CLUB_STATE") == 2
                    {
                        LinkBattleMode::Double2P
                    } else {
                        LinkBattleMode::Single2P
                    };
                    let names: Vec<String> = seated
                        .iter()
                        .take(h.min_players)
                        .map(|p| p.name.clone())
                        .collect();
                    let tids: Vec<u16> = seated
                        .iter()
                        .take(h.min_players)
                        .map(|p| (p.trainer_id & 0xFFFF) as u16)
                        .collect();
                    let langs: Vec<u8> = seated
                        .iter()
                        .take(h.min_players)
                        .map(|p| if p.language == 0 { 2 } else { p.language })
                        .collect();
                    let parties: Vec<Vec<Mon>> = seated
                        .iter()
                        .take(h.min_players)
                        .map(|p| p.party.clone())
                        .collect();
                    let seed = self.link.read_room().map_or(0x5A5A_1234, |r| r.rng_seed);
                    self.resume_script_from_link(h.caller_native);
                    self.script_lock = false;
                    self.script_lock_all = false;
                    self.link.screen = Some(LinkScreen::ColosseumBattle(
                        LinkColosseumBattle::new(mode, spot, names, parties, seed)
                            .with_trainer_meta(tids, langs),
                    ));
                    return;
                }
            }
            HandshakeKind::UnionRoomDialog => {}
        }
        self.link.handshake = Some(h);
    }

    pub(super) fn tick_link_screen(&mut self, input: &InputState) {
        let Some(mut screen) = self.link.screen.take() else { return };
        match &mut screen {
            LinkScreen::WirelessPartyPick(w) => {
                if input.is_just_pressed(GbButton::Up) && w.cursor > 0 {
                    w.cursor -= 1;
                    w.notice = None;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::Down)
                    && w.cursor + 1 < self.party.len()
                {
                    w.cursor += 1;
                    w.notice = None;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::B) {
                    self.sfx.play(songs::SE_SELECT);
                    self.vars.set("VAR_0x8004", 6); // PARTY_SIZE = cancel
                    let native = self
                        .link
                        .handshake
                        .take()
                        .is_some_and(|h| h.caller_native);
                    self.resume_script_from_link(native);
                    return;
                } else if input.is_just_pressed(GbButton::A) {
                    let eligible = self.party.get(w.cursor).is_some_and(|mon| {
                        !mon.is_egg
                            && match w.kind {
                                WirelessPickKind::PokemonJump => is_poke_jump_species(&mon.species),
                                WirelessPickKind::DodrioBerryPicking => mon.species == "DODRIO",
                            }
                    });
                    if eligible {
                        self.sfx.play(songs::SE_SELECT);
                        self.vars.set("VAR_0x8004", w.cursor as u16);
                        self.link.chosen_minigame_slot = Some(w.cursor);
                        let native = self
                            .link
                            .handshake
                            .take()
                            .is_some_and(|h| h.caller_native);
                        self.resume_script_from_link(native);
                        return;
                    } else {
                        self.sfx.play(songs::SE_BOO);
                        w.notice = Some("This POKéMON can't participate!".into());
                    }
                }
                self.link.screen = Some(screen);
            }
            LinkScreen::TradeRoom(t) => {
                // Keep partner snapshot fresh.
                if let Some(partner) = self
                    .link
                    .read_peers()
                    .into_iter()
                    .find(|p| p.slot == t.partner_slot)
                {
                    if partner.trade_epoch == t.trade_epoch {
                        t.partner_party = partner.party.clone();
                    }
                    if partner.trade_exit {
                        let mut rec = self.base_peer_record();
                        rec.in_seat = false;
                        rec.trade_exit = true;
                        self.link.write_peer(rec);
                        return;
                    }
                }

                match t.stage {
                    TradeUiStage::Browse => {
                        if input.is_just_pressed(GbButton::Up) {
                            t.cursor = match t.cursor {
                                0 | 6 => 12,
                                12 => 5,
                                c => c - 1,
                            };
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::Down) {
                            t.cursor = match t.cursor {
                                5 | 11 => 12,
                                12 => 0,
                                c => c + 1,
                            };
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::Left)
                            || input.is_just_pressed(GbButton::Right)
                        {
                            if t.cursor < 6 {
                                t.cursor += 6;
                            } else if t.cursor < 12 {
                                t.cursor -= 6;
                            }
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::B) {
                            t.cursor = 12;
                            t.stage = TradeUiStage::ConfirmExit { yes: true };
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::A) {
                            if t.cursor == 12 {
                                t.stage = TradeUiStage::ConfirmExit { yes: true };
                                self.sfx.play(songs::SE_SELECT);
                            } else if t.cursor < 6 {
                                if t.cursor < self.party.len() {
                                    t.action_cursor = 0;
                                    t.stage = TradeUiStage::ActionMenu;
                                    self.sfx.play(songs::SE_SELECT);
                                }
                            } else {
                                let pslot = t.cursor - 6;
                                if pslot < t.partner_party.len() {
                                    t.stage = TradeUiStage::Summary {
                                        partner: true,
                                        slot: pslot,
                                    };
                                    self.sfx.play(songs::SE_SELECT);
                                }
                            }
                        }
                    }
                    TradeUiStage::ActionMenu => {
                        if input.is_just_pressed(GbButton::Left)
                            || input.is_just_pressed(GbButton::Right)
                        {
                            t.action_cursor ^= 1;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::B) {
                            t.stage = TradeUiStage::Browse;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::A) {
                            self.sfx.play(songs::SE_SELECT);
                            if t.action_cursor == 0 {
                                t.stage = TradeUiStage::Summary {
                                    partner: false,
                                    slot: t.cursor,
                                };
                            } else {
                                let partner_rec = self
                                    .link
                                    .read_peers()
                                    .into_iter()
                                    .find(|p| p.slot == t.partner_slot);
                                if let Err(msg) =
                                    self.can_trade_selected_mon(t.cursor, partner_rec.as_ref())
                                {
                                    t.stage = TradeUiStage::Browse;
                                    t.notice = Some(msg.to_string());
                                } else {
                                    t.notice = None;
                                    t.local_offer = Some(t.cursor);
                                    t.stage = TradeUiStage::WaitingPartnerPick;
                                    let mut rec = self.base_peer_record();
                                    rec.in_seat = true;
                                    rec.trade_epoch = t.trade_epoch;
                                    rec.trade_offer = Some(t.cursor);
                                    rec.trade_confirm = None;
                                    self.link.write_peer(rec);
                                }
                            }
                        }
                    }
                    TradeUiStage::Summary { .. } => {
                        if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B)
                        {
                            t.stage = TradeUiStage::Browse;
                            self.sfx.play(songs::SE_SELECT);
                        }
                    }
                    TradeUiStage::WaitingPartnerPick => {
                        if input.is_just_pressed(GbButton::B) {
                            t.local_offer = None;
                            t.stage = TradeUiStage::Browse;
                            let mut rec = self.base_peer_record();
                            rec.in_seat = true;
                            rec.trade_epoch = t.trade_epoch;
                            self.link.write_peer(rec);
                        } else if let Some(partner) = self
                            .link
                            .read_peers()
                            .into_iter()
                            .find(|p| p.slot == t.partner_slot && p.trade_epoch == t.trade_epoch)
                        {
                            if partner.trade_offer.is_some() {
                                t.partner_party = partner.party;
                                t.stage = TradeUiStage::ConfirmTrade { yes: true };
                            }
                        }
                    }
                    TradeUiStage::ConfirmTrade { mut yes } => {
                        if input.is_just_pressed(GbButton::Left)
                            || input.is_just_pressed(GbButton::Right)
                        {
                            yes = !yes;
                            t.stage = TradeUiStage::ConfirmTrade { yes };
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::B) {
                            let mut rec = self.base_peer_record();
                            rec.in_seat = true;
                            rec.trade_epoch = t.trade_epoch;
                            rec.trade_offer = t.local_offer;
                            rec.trade_confirm = Some(false);
                            self.link.write_peer(rec);
                            t.stage = TradeUiStage::WaitingPartnerConfirm;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::A) {
                            let mut rec = self.base_peer_record();
                            rec.in_seat = true;
                            rec.trade_epoch = t.trade_epoch;
                            rec.trade_offer = t.local_offer;
                            rec.trade_confirm = Some(yes);
                            self.link.write_peer(rec);
                            t.stage = TradeUiStage::WaitingPartnerConfirm;
                            self.sfx.play(songs::SE_SELECT);
                        }
                    }
                    TradeUiStage::WaitingPartnerConfirm => {
                        let peers = self.link.read_peers();
                        let me = peers.iter().find(|p| p.slot == self.link.player_slot);
                        let partner_any = peers.iter().find(|p| p.slot == t.partner_slot);
                        if let Some(p_ahead) = partner_any.filter(|p| p.trade_epoch > t.trade_epoch)
                        {
                            t.local_offer = None;
                            t.stage = TradeUiStage::Browse;
                            t.trade_epoch = p_ahead.trade_epoch;
                            t.notice = Some("The trade was canceled.".into());
                            let mut rec = self.base_peer_record();
                            rec.in_seat = true;
                            rec.trade_epoch = t.trade_epoch;
                            self.link.write_peer(rec);
                        } else if let (Some(me), Some(partner)) = (
                            me,
                            partner_any.filter(|p| p.trade_epoch == t.trade_epoch),
                        ) {
                            if let (Some(my_ok), Some(their_ok)) =
                                (me.trade_confirm, partner.trade_confirm)
                            {
                                if my_ok && their_ok {
                                    let my_slot = t.local_offer.unwrap_or(0);
                                    let their_slot = partner.trade_offer.unwrap_or(0);
                                    if let Some(incoming_mon) =
                                        partner.party.get(their_slot).cloned()
                                    {
                                        let partner_mon_illegal = (matches!(
                                            incoming_mon.species.as_str(),
                                            "MEW" | "DEOXYS"
                                        ) && !incoming_mon.modern_fateful_encounter)
                                            || (!self.national_dex_enabled()
                                                && (incoming_mon.is_egg
                                                    || self
                                                        .pokedex
                                                        .national_no(&incoming_mon.species)
                                                        .unwrap_or(0)
                                                        > 151));
                                        if partner_mon_illegal {
                                            t.local_offer = None;
                                            t.stage = TradeUiStage::Browse;
                                            t.trade_epoch = t.trade_epoch.wrapping_add(1);
                                            t.notice = Some(
                                                "Your friend's POKéMON can't be traded now.".into(),
                                            );
                                            let mut rec = self.base_peer_record();
                                            rec.in_seat = true;
                                            rec.trade_epoch = t.trade_epoch;
                                            self.link.write_peer(rec);
                                        } else {
                                            let partner_name = partner.name.clone();
                                            let mut resumed = t.clone();
                                            resumed.local_offer = None;
                                            resumed.stage = TradeUiStage::Browse;
                                            resumed.trade_epoch = t.trade_epoch.wrapping_add(1);
                                            resumed.notice = Some("Trade completed!".into());
                                            self.link.pending_trade_return_slot = Some(my_slot);
                                            self.link.pending_trade_resume = Some(Box::new(resumed));
                                            self.begin_link_trade_scene(
                                                my_slot,
                                                incoming_mon,
                                                partner_name,
                                            );
                                            return;
                                        }
                                    }
                                } else {
                                    t.local_offer = None;
                                    t.stage = TradeUiStage::Browse;
                                    t.trade_epoch = t.trade_epoch.wrapping_add(1);
                                    t.notice = Some("The trade was canceled.".into());
                                    let mut rec = self.base_peer_record();
                                    rec.in_seat = true;
                                    rec.trade_epoch = t.trade_epoch;
                                    self.link.write_peer(rec);
                                }
                            }
                        }
                    }
                    TradeUiStage::ConfirmExit { mut yes } => {
                        if input.is_just_pressed(GbButton::Left)
                            || input.is_just_pressed(GbButton::Right)
                        {
                            yes = !yes;
                            t.stage = TradeUiStage::ConfirmExit { yes };
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::B) {
                            t.stage = TradeUiStage::Browse;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::A) {
                            self.sfx.play(songs::SE_SELECT);
                            if yes {
                                let mut rec = self.base_peer_record();
                                rec.in_seat = false;
                                rec.trade_exit = true;
                                self.link.write_peer(rec);
                                return;
                            } else {
                                t.stage = TradeUiStage::Browse;
                            }
                        }
                    }
                    TradeUiStage::WaitingPartnerExit => {
                        return;
                    }
                }
                self.link.screen = Some(screen);
            }
            LinkScreen::ColosseumBattle(b) => {
                let positions = b.local_battler_positions();
                match b.stage {
                    BattleUiStage::RootMenu { mut cursor } => {
                        if positions.is_empty() {
                            // 4P Multi 1v2 lockstep: local partner has 0 alive mons left while
                            // teammate fights on! Publish empty actions and wait in lockstep.
                            let mut rec = self.base_peer_record();
                            rec.in_seat = true;
                            rec.seat_id = b.local_spot;
                            rec.battle_turn = b.turn_number;
                            rec.battle_actions = Vec::new();
                            self.link.write_peer(rec);
                            b.stage = BattleUiStage::WaitingPeers;
                            self.link.screen = Some(screen);
                            return;
                        }
                        if input.is_just_pressed(GbButton::Right) && cursor % 2 == 0 {
                            cursor += 1;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::Left) && cursor % 2 == 1 {
                            cursor -= 1;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::Down) && cursor < 2 {
                            cursor += 2;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::Up) && cursor >= 2 {
                            cursor -= 2;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::A) {
                            self.sfx.play(songs::SE_SELECT);
                            match cursor {
                                0 => {
                                    b.queued_local.clear();
                                    b.stage = BattleUiStage::FightMenu {
                                        sub_slot: 0,
                                        move_cursor: 0,
                                        target_cursor: None,
                                    };
                                }
                                1 => {
                                    // Link battles prohibit Bag items!
                                    self.sfx.play(songs::SE_BOO);
                                    b.banner = "Items can't be used here.".into();
                                }
                                2 => {
                                    b.stage = BattleUiStage::PartyMenu {
                                        sub_slot: b.queued_local.len(),
                                        cursor: 0,
                                        forced: false,
                                    };
                                }
                                _ => {
                                    b.stage = BattleUiStage::ConfirmForfeit { yes: true };
                                }
                            }
                            self.link.screen = Some(screen);
                            return;
                        }
                        b.stage = BattleUiStage::RootMenu { cursor };
                    }
                    BattleUiStage::FightMenu {
                        sub_slot,
                        mut move_cursor,
                        target_cursor,
                    } => {
                        let Some(&attacker) = positions.get(sub_slot) else {
                            b.stage = BattleUiStage::WaitingPeers;
                            self.link.screen = Some(screen);
                            return;
                        };
                        let move_count = b
                            .battler_mon(attacker)
                            .map_or(1, |m| m.moves.len().max(1));
                        if input.is_just_pressed(GbButton::Right)
                            && move_cursor % 2 == 0
                            && move_cursor + 1 < move_count
                        {
                            move_cursor += 1;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::Left) && move_cursor % 2 == 1 {
                            move_cursor -= 1;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::Down)
                            && move_cursor + 2 < move_count
                        {
                            move_cursor += 2;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::Up) && move_cursor >= 2 {
                            move_cursor -= 2;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::B) {
                            self.sfx.play(songs::SE_SELECT);
                            if sub_slot > 0 {
                                b.queued_local.pop();
                                b.stage = BattleUiStage::FightMenu {
                                    sub_slot: sub_slot - 1,
                                    move_cursor: 0,
                                    target_cursor: None,
                                };
                            } else {
                                b.stage = BattleUiStage::RootMenu { cursor: 0 };
                            }
                            self.link.screen = Some(screen);
                            return;
                        } else if input.is_just_pressed(GbButton::A) {
                            self.sfx.play(songs::SE_SELECT);
                            let tgt = target_cursor.unwrap_or_else(|| b.default_foe_for(attacker));
                            b.queued_local.push(BattleTurnAction::Move {
                                move_slot: move_cursor,
                                target: tgt,
                            });
                            if sub_slot + 1 < positions.len() {
                                b.stage = BattleUiStage::FightMenu {
                                    sub_slot: sub_slot + 1,
                                    move_cursor: 0,
                                    target_cursor: None,
                                };
                            } else {
                                let mut rec = self.base_peer_record();
                                rec.in_seat = true;
                                rec.seat_id = b.local_spot;
                                rec.battle_turn = b.turn_number;
                                rec.battle_actions = b.queued_local.clone();
                                self.link.write_peer(rec);
                                b.stage = BattleUiStage::WaitingPeers;
                            }
                            self.link.screen = Some(screen);
                            return;
                        }
                        b.stage = BattleUiStage::FightMenu {
                            sub_slot,
                            move_cursor,
                            target_cursor,
                        };
                    }
                    BattleUiStage::PartyMenu {
                        sub_slot,
                        mut cursor,
                        forced,
                    } => {
                        let team_len = b
                            .parties
                            .get(usize::from(b.local_spot))
                            .map_or(0, Vec::len);
                        if input.is_just_pressed(GbButton::Right) && cursor + 1 < team_len {
                            cursor += 1;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::Left) && cursor > 0 {
                            cursor -= 1;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::Down) && cursor + 3 < team_len {
                            cursor += 3;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::Up) && cursor >= 3 {
                            cursor -= 3;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::B) && !forced {
                            self.sfx.play(songs::SE_SELECT);
                            b.stage = BattleUiStage::RootMenu { cursor: 2 };
                            self.link.screen = Some(screen);
                            return;
                        } else if input.is_just_pressed(GbButton::A) {
                            let owner = usize::from(b.local_spot);
                            let already_out = b
                                .active_mon_idx
                                .iter()
                                .enumerate()
                                .any(|(pos, &idx)| {
                                    b.owner_spot_of_battler(pos) == owner && idx == Some(cursor)
                                });
                            let valid = !already_out
                                && b.parties
                                    .get(owner)
                                    .and_then(|p| p.get(cursor))
                                    .is_some_and(|m| !m.is_egg && m.hp > 0);
                            if valid {
                                self.sfx.play(songs::SE_SELECT);
                                b.queued_local
                                    .push(BattleTurnAction::Switch { party_slot: cursor });
                                if sub_slot + 1 < positions.len() {
                                    b.stage = BattleUiStage::FightMenu {
                                        sub_slot: sub_slot + 1,
                                        move_cursor: 0,
                                        target_cursor: None,
                                    };
                                } else {
                                    let mut rec = self.base_peer_record();
                                    rec.in_seat = true;
                                    rec.seat_id = b.local_spot;
                                    rec.battle_turn = b.turn_number;
                                    rec.battle_actions = b.queued_local.clone();
                                    self.link.write_peer(rec);
                                    b.stage = BattleUiStage::WaitingPeers;
                                }
                                self.link.screen = Some(screen);
                                return;
                            } else {
                                self.sfx.play(songs::SE_BOO);
                            }
                        }
                        b.stage = BattleUiStage::PartyMenu {
                            sub_slot,
                            cursor,
                            forced,
                        };
                    }
                    BattleUiStage::ConfirmForfeit { mut yes } => {
                        if input.is_just_pressed(GbButton::Left)
                            || input.is_just_pressed(GbButton::Right)
                        {
                            yes = !yes;
                            b.stage = BattleUiStage::ConfirmForfeit { yes };
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::B) {
                            b.stage = BattleUiStage::RootMenu { cursor: 3 };
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::A) {
                            self.sfx.play(songs::SE_SELECT);
                            if yes {
                                b.queued_local = vec![BattleTurnAction::Forfeit];
                                let mut rec = self.base_peer_record();
                                rec.in_seat = true;
                                rec.seat_id = b.local_spot;
                                rec.battle_turn = b.turn_number;
                                rec.battle_actions = b.queued_local.clone();
                                self.link.write_peer(rec);
                                b.stage = BattleUiStage::WaitingPeers;
                            } else {
                                b.stage = BattleUiStage::RootMenu { cursor: 3 };
                            }
                        }
                    }
                    BattleUiStage::WaitingPeers => {
                        let expected_spots = b.parties.len();
                        let peers = self.link.read_peers();
                        let mut spot_actions: Vec<Option<Vec<BattleTurnAction>>> = (0
                            ..expected_spots)
                            .map(|s| {
                                if b.spot_has_alive_battler(s) {
                                    None
                                } else {
                                    Some(Vec::new())
                                }
                            })
                            .collect();
                        for p in peers {
                            let s = usize::from(p.seat_id);
                            if p.in_seat
                                && s < expected_spots
                                && p.battle_turn == b.turn_number
                                && (!p.battle_actions.is_empty() || !b.spot_has_alive_battler(s))
                            {
                                spot_actions[s] = Some(p.battle_actions);
                            }
                        }
                        if spot_actions.iter().all(Option::is_some) {
                            let unwrapped: Vec<Vec<BattleTurnAction>> =
                                spot_actions.into_iter().map(|o| o.unwrap()).collect();
                            b.resolve_turn(&self.pokedex, &unwrapped);
                        }
                    }
                    BattleUiStage::AnimatingTurn { idx, mut timer } => {
                        if timer > 1 && !input.is_just_pressed(GbButton::A) {
                            timer -= 1;
                            b.stage = BattleUiStage::AnimatingTurn { idx, timer };
                        } else if idx + 1 < b.log_lines.len() {
                            let next = idx + 1;
                            b.banner = b.log_lines[next].clone();
                            b.stage = BattleUiStage::AnimatingTurn {
                                idx: next,
                                timer: 12,
                            };
                        } else if b.local_battler_positions().is_empty() {
                            let mut rec = self.base_peer_record();
                            rec.in_seat = true;
                            rec.seat_id = b.local_spot;
                            rec.battle_turn = b.turn_number;
                            rec.battle_actions = Vec::new();
                            self.link.write_peer(rec);
                            b.banner = "Communication standby…".into();
                            b.stage = BattleUiStage::WaitingPeers;
                        } else {
                            b.banner = format!("Turn {} — What will you do?", b.turn_number);
                            b.stage = BattleUiStage::RootMenu { cursor: 0 };
                        }
                    }
                    BattleUiStage::Finished { outcome, mut timer } => {
                        if timer > 1 && !input.is_just_pressed(GbButton::A) {
                            timer -= 1;
                            b.stage = BattleUiStage::Finished { outcome, timer };
                        } else {
                            let mode = b.mode;
                            let opp_spot = usize::from(b.local_spot) ^ 1;
                            let opp_info = if mode != LinkBattleMode::Multi4P {
                                b.trainer_names.get(opp_spot).cloned().map(|name| {
                                    let tid = b.trainer_ids.get(opp_spot).copied().unwrap_or(0);
                                    let lang =
                                        b.trainer_languages.get(opp_spot).copied().unwrap_or(2);
                                    (name, tid, lang)
                                })
                            } else {
                                None
                            };
                            self.finish_colosseum_battle(mode, outcome, opp_info);
                            return;
                        }
                    }
                }
                self.link.screen = Some(screen);
            }
            LinkScreen::PokemonJump(j) => {
                j.frame = j.frame.saturating_add(1);
                if j.finished {
                    if j.finish_timer > 0 && !input.is_just_pressed(GbButton::A) {
                        j.finish_timer -= 1;
                        self.link.screen = Some(screen);
                        return;
                    }
                    let best = j.jumps_in_row;
                    let score = j.score;
                    let exc = j.excellents_in_row;
                    self.finish_pokemon_jump(best, score, exc);
                    return;
                }
                if input.is_just_pressed(GbButton::B) {
                    j.finished = true;
                    j.finish_timer = 30;
                    j.message = format!(
                        "GAME OVER! Jumps: {}  Score: {}",
                        j.jumps_in_row, j.score
                    );
                    let mut rec = self.base_peer_record();
                    rec.wireless = true;
                    rec.wireless_group = 4;
                    rec.minigame_done = true;
                    rec.minigame_jumps = j.jumps_in_row;
                    rec.minigame_excellents = j.excellents_in_row;
                    rec.minigame_score = j.score;
                    self.link.write_peer(rec);
                    self.link.screen = Some(screen);
                    return;
                }
                if j.jump_air_frames > 0 {
                    j.jump_air_frames -= 1;
                } else if input.is_just_pressed(GbButton::A) {
                    j.jump_air_frames = match j.jump_type {
                        1 => 10, // FAST
                        2 => 16, // SLOW
                        _ => 13, // NORMAL
                    };
                    self.sfx.play(songs::SE_LEDGE);
                }
                // Advance vine whip rope (0..100).
                j.rope_phase = (j.rope_phase + 5) % 100;
                if j.rope_phase == 95 {
                    if j.jump_air_frames > 0 || input.is_held(GbButton::A) {
                        j.jumps_in_row = j.jumps_in_row.saturating_add(1);
                        j.current_excellent_streak = j.current_excellent_streak.saturating_add(1);
                        j.excellents_in_row = j.excellents_in_row.max(j.current_excellent_streak);
                        let sync_mult = j.players as u32;
                        j.sync_bonuses = j.sync_bonuses.saturating_add(1);
                        j.score = (j.score + 10 * sync_mult).min(99_990);
                        j.message = format!(
                            "GREAT! Synchronized {}P jump #{}!",
                            j.players, j.jumps_in_row
                        );
                        let mut rec = self.base_peer_record();
                        rec.wireless = true;
                        rec.wireless_group = 4;
                        rec.minigame_ready = true;
                        rec.minigame_jumps = j.jumps_in_row;
                        rec.minigame_excellents = j.excellents_in_row;
                        rec.minigame_score = j.score;
                        self.link.write_peer(rec);
                    }
                }
                // Sync highest synchronized jump tally across peers if partner finished.
                let peers = self.link.read_peers();
                for p in &peers {
                    if p.wireless && p.wireless_group == 4 {
                        j.jumps_in_row = j.jumps_in_row.max(p.minigame_jumps);
                        j.excellents_in_row = j.excellents_in_row.max(p.minigame_excellents);
                        j.score = j.score.max(p.minigame_score);
                        if p.minigame_done && !j.finished {
                            j.finished = true;
                            j.finish_timer = 20;
                            j.message = format!(
                                "FINISH! Jumps: {}  Score: {}",
                                j.jumps_in_row, j.score
                            );
                        }
                    }
                }
                self.link.screen = Some(screen);
            }
            LinkScreen::BerryPicking(d) => {
                d.frame = d.frame.saturating_add(1);
                if d.finished {
                    if d.finish_timer > 0 && !input.is_just_pressed(GbButton::A) {
                        d.finish_timer -= 1;
                        self.link.screen = Some(screen);
                        return;
                    }
                    let picked = d.berries_picked;
                    let score = d.score;
                    let five_streak = d.best_five_streak;
                    let reward = d.reward_berry;
                    self.finish_berry_picking(picked, score, five_streak, reward);
                    return;
                }
                if input.is_just_pressed(GbButton::Left) || input.is_held(GbButton::Left) {
                    d.head_dir = 0;
                } else if input.is_just_pressed(GbButton::Up) || input.is_held(GbButton::Up) {
                    d.head_dir = 1;
                } else if input.is_just_pressed(GbButton::Right) || input.is_held(GbButton::Right) {
                    d.head_dir = 2;
                }
                if input.is_just_pressed(GbButton::B) {
                    d.finished = true;
                    d.finish_timer = 25;
                    if d.berries_picked >= 200 {
                        d.reward_berry = Some("SITRUS_BERRY");
                    } else if d.berries_picked >= 10 {
                        d.reward_berry = Some("ORAN_BERRY");
                    }
                    d.message = format!(
                        "FINISH! Picked: {}  Score: {}",
                        d.berries_picked, d.score
                    );
                    let mut rec = self.base_peer_record();
                    rec.wireless = true;
                    rec.wireless_group = 6;
                    rec.minigame_done = true;
                    rec.minigame_berries = d.berries_picked;
                    rec.minigame_score = d.score;
                    self.link.write_peer(rec);
                    self.link.screen = Some(screen);
                    return;
                }
                if d.frame % 12 == 0 {
                    let lane = ((d.frame / 12) % 3) as u8;
                    d.falling.push((lane, 28, 0));
                }
                let head = d.head_dir;
                let players = d.players;
                let mut caught_now = 0u16;
                d.falling.retain_mut(|(lane, y, _)| {
                    *y += 6;
                    if *y >= 68 && *y <= 82 && *lane == head {
                        caught_now += 1;
                        false
                    } else {
                        *y < 120
                    }
                });
                if caught_now > 0 {
                    self.sfx.play(songs::SE_SELECT);
                    d.berries_picked = d.berries_picked.saturating_add(caught_now);
                    d.streak = d.streak.saturating_add(caught_now);
                    if players >= 5 {
                        d.best_five_streak = d.best_five_streak.max(d.streak);
                    }
                    d.score = (d.score + u32::from(caught_now) * 100 * players as u32)
                        .min(9_999_990);
                    d.message = format!("Caught BERRY! Total: {}", d.berries_picked);
                    let mut rec = self.base_peer_record();
                    rec.wireless = true;
                    rec.wireless_group = 6;
                    rec.minigame_berries = d.berries_picked;
                    rec.minigame_score = d.score;
                    self.link.write_peer(rec);
                }
                for p in self.link.read_peers() {
                    if p.wireless && p.wireless_group == 6 {
                        d.berries_picked = d.berries_picked.max(p.minigame_berries);
                        d.score = d.score.max(p.minigame_score);
                        if p.minigame_done && !d.finished {
                            d.finished = true;
                            d.finish_timer = 20;
                            if d.berries_picked >= 200 {
                                d.reward_berry = Some("SITRUS_BERRY");
                            } else if d.berries_picked >= 10 {
                                d.reward_berry = Some("ORAN_BERRY");
                            }
                        }
                    }
                }
                self.link.screen = Some(screen);
            }
            LinkScreen::BerryCrush(c) => {
                if matches!(c.stage, BerryCrushStage::SelectBerry | BerryCrushStage::WaitingBerries)
                    && self.link.read_room().is_some_and(|r| r.result_code == 98)
                {
                    self.return_from_link_room_immediate();
                    return;
                }
                match c.stage {
                    BerryCrushStage::SelectBerry => {
                        if input.is_just_pressed(GbButton::Up) && c.cursor > 0 {
                            c.cursor -= 1;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::Down)
                            && c.cursor + 1 < c.available_berries.len()
                        {
                            c.cursor += 1;
                            self.sfx.play(songs::SE_SELECT);
                        } else if input.is_just_pressed(GbButton::B) {
                            // Abort BEFORE crushing starts: 0 berries consumed, 0 powder gained!
                            self.sfx.play(songs::SE_SELECT);
                            let mut room = self.link.read_room().unwrap_or_default();
                            room.result_code = 98;
                            self.link.write_room(&room);
                            self.return_from_link_room_immediate();
                            return;
                        } else if input.is_just_pressed(GbButton::A) {
                            if let Some((berry, _)) = c.available_berries.get(c.cursor).cloned() {
                                self.sfx.play(songs::SE_SELECT);
                                c.chosen_berry = Some(berry.clone());
                                c.stage = BerryCrushStage::WaitingBerries;
                                c.message = "Waiting for partners' BERRIES…".into();
                                let mut rec = self.base_peer_record();
                                rec.wireless = true;
                                rec.wireless_group = 5;
                                rec.crush_berry = Some(berry);
                                rec.minigame_ready = true;
                                self.link.write_peer(rec);
                            }
                        }
                    }
                    BerryCrushStage::WaitingBerries => {
                        let peers: Vec<PeerRecord> = self
                            .link
                            .read_peers()
                            .into_iter()
                            .filter(|p| p.wireless && p.wireless_group == 5)
                            .collect();
                        if peers.iter().any(|p| p.minigame_aborted) {
                            // Partner aborted before start: keep our berry untouched!
                            self.return_from_link_room_immediate();
                            return;
                        }
                        if peers.len() >= c.players && peers.iter().all(|p| p.crush_berry.is_some())
                        {
                            // Consume 1 chosen berry now that crushing actually starts!
                            if !c.berry_consumed {
                                if let Some(berry) = &c.chosen_berry {
                                    self.bag.take(berry);
                                }
                                c.berry_consumed = true;
                            }
                            c.stage = BerryCrushStage::Crushing;
                            c.frames_left = 90;
                            c.message = "Press the A Button repeatedly!".into();
                        }
                    }
                    BerryCrushStage::Crushing => {
                        if input.is_just_pressed(GbButton::A) {
                            c.local_presses = c.local_presses.saturating_add(1);
                            self.sfx.play(songs::SE_BALL_BOUNCE_1);
                        }
                        if c.frames_left > 1 {
                            c.frames_left -= 1;
                            if c.frames_left % 10 == 0 {
                                let mut rec = self.base_peer_record();
                                rec.wireless = true;
                                rec.wireless_group = 5;
                                rec.crush_berry = c.chosen_berry.clone();
                                rec.crush_presses = c.local_presses;
                                self.link.write_peer(rec);
                            }
                        } else {
                            let mut rec = self.base_peer_record();
                            rec.wireless = true;
                            rec.wireless_group = 5;
                            rec.crush_berry = c.chosen_berry.clone();
                            rec.crush_presses = c.local_presses;
                            rec.minigame_done = true;
                            self.link.write_peer(rec);

                            let peers: Vec<PeerRecord> = self
                                .link
                                .read_peers()
                                .into_iter()
                                .filter(|p| p.wireless && p.wireless_group == 5)
                                .collect();
                            let total_presses: u32 = peers
                                .iter()
                                .map(|p| u32::from(p.crush_presses))
                                .sum::<u32>()
                                .max(u32::from(c.local_presses));
                            // Base powder per berry (50) * players + press bonus!
                            let powder = (50 * c.players as u32 + total_presses * 5).max(50);
                            let speed = ((total_presses * 100) / (c.players as u32).max(1))
                                .clamp(100, 9999) as u16;
                            c.powder_gained = powder;
                            c.speed_hundredths = speed;
                            c.stage = BerryCrushStage::Results;
                            c.frames_left = 30;
                            c.message = format!("Got {powder} BERRY POWDER!");
                        }
                    }
                    BerryCrushStage::Results => {
                        if c.frames_left > 1 && !input.is_just_pressed(GbButton::A) {
                            c.frames_left -= 1;
                        } else {
                            let powder = c.powder_gained;
                            let speed = c.speed_hundredths;
                            let players = c.players;
                            self.finish_berry_crush(players, powder, speed);
                            return;
                        }
                    }
                }
                self.link.screen = Some(screen);
            }
            LinkScreen::UnionRoomBoard(u) => {
                if self.tick_union_room_board(u, input) {
                    return;
                }
                self.link.screen = Some(screen);
            }
            LinkScreen::WirelessStatus(ws) => {
                ws.tally_peers(&self.link.read_peers());
                if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                    self.sfx.play(songs::SE_SELECT);
                    self.help.enable(self.quest_log_playback.is_some());
                    if self.script_run.is_some() {
                        let native = self
                            .script_run
                            .as_ref()
                            .is_some_and(|r| r.engine == ScriptEngine::Native);
                        self.resume_script_from_link(native);
                    } else {
                        self.dialogue = Some(Dialogue::new(
                            "Participants are asked to step up\nto the reception counter.",
                        ));
                    }
                    return;
                }
                ws.tick_palette();
                self.link.screen = Some(screen);
            }
            LinkScreen::UnionRoomChat(chat) => {
                if self.tick_union_room_chat(chat, input) {
                    return;
                }
                self.link.screen = Some(screen);
            }
        }
    }

    pub(super) fn draw_link_owner(&self, fb: &mut FrameBuffer) -> bool {
        let Some(screen) = &self.link.screen else {
            return false;
        };
        let icons = self.pokedex.preview_icons_ref().unwrap_or(&self.icons);
        let name = if self.player_name.is_empty() {
            "RED"
        } else {
            &self.player_name
        };
        draw_link_screen(screen, fb, &self.party, name, icons, &self.items);
        true
    }

    pub(super) fn begin_link_trade_scene(
        &mut self,
        slot: usize,
        mut incoming: Mon,
        partner_name: String,
    ) {
        let outgoing_nick = self
            .party
            .get(slot)
            .map(|m| m.display_name().to_string())
            .unwrap_or_default();
        let incoming_nick = incoming.display_name().to_string();
        incoming.traded = incoming.ot_id != self.trainer_id || incoming.ot_name != self.player_name;
        self.script_strings[0] = partner_name;
        self.script_strings[1] = outgoing_nick;
        self.script_strings[2] = incoming_nick;
        self.trade_mon = Some(super::npc_services::InGameTrade {
            mon: incoming,
            mail: None,
        });
        self.begin_in_game_trade(u16::MAX, slot);
    }

    fn auto_save_link(&mut self) {
        self.different_save_file = false;
        let state = self.to_save();
        let _ = self.save_slot.write_state(&state);
    }

    /// Called by `TradeScene` at the end of a Link Trade (`id == u16::MAX`).
    pub(super) fn finish_link_trade_scene(&mut self, slot: usize) {
        self.game_stats.increment("GAME_STAT_POKEMON_TRADES");
        let nat_dex = self.national_dex_enabled();
        let evo = if let Some(mon) = self.party.get_mut(slot) {
            let old_sp = mon.species.clone();
            self.pokedex
                .growth()
                .evolve_trade_scene(mon, nat_dex)
                .map(|target| (old_sp, target))
        } else {
            None
        };
        if let Some((from, to)) = evo {
            let mut ev = EvolutionScene::new(slot, from, to, true, None, None);
            ev.phase = EVO_FADE_IN;
            self.evolution_scene = Some(Box::new(ev));
        } else {
            self.complete_link_trade_after_evolution();
        }
    }

    pub(super) fn complete_link_trade_after_evolution(&mut self) {
        let Some(_slot) = self.link.pending_trade_return_slot.take() else {
            return;
        };
        if std::mem::take(&mut self.link.pending_union_board_trade) {
            self.game_stats
                .increment("GAME_STAT_NUM_UNION_ROOM_BATTLES");
            self.link.union_board_offer = None;
            let mut rec = self.base_peer_record();
            rec.wireless = true;
            rec.union_room = true;
            self.link.write_peer(rec);
            self.auto_save_link();
            self.script_lock = false;
            self.script_lock_all = false;
            return;
        }
        self.auto_save_link();
        if let Some(resumed) = self.link.pending_trade_resume.take() {
            let mut rec = self.base_peer_record();
            rec.in_seat = true;
            rec.trade_epoch = resumed.trade_epoch;
            self.link.write_peer(rec);
            self.link.screen = Some(LinkScreen::TradeRoom(*resumed));
        }
        self.script_lock = false;
    }

    /// `Special_UpdateTrainerFansAfterLinkBattle` (`src/trainer_fan_club.c:45-52, 312-327`).
    pub(super) fn update_trainer_fans_after_link_battle(&mut self, outcome: u16) {
        if self.fan_club_scene() != 2 {
            return;
        }
        let mut counter = self.fan_counter();
        if firered_data::fan_club::got_initial_fans(counter) {
            let play_hours = self.play_hours();
            let lose_timer = self.vars.get(firered_data::fan_club::LOSE_FAN_TIMER_VAR);
            let _ = firered_data::fan_club::try_lose_from_play_time(
                &mut counter,
                play_hours,
                lose_timer,
                &mut self.rng,
            );
            self.vars
                .set(firered_data::fan_club::LOSE_FAN_TIMER_VAR, play_hours);
        }
        if outcome == 1 {
            firered_data::fan_club::gain_random_fan(&mut counter, &mut self.rng);
        } else {
            firered_data::fan_club::lose_random_fan(&mut counter, &mut self.rng);
        }
        self.set_fan_counter(counter);
    }

    fn finish_colosseum_battle(
        &mut self,
        mode: LinkBattleMode,
        outcome: u16,
        opp_info: Option<(String, u16, u8)>,
    ) {
        // Restore pre-battle party (0 EXP, 0 item loss, full HP/PP/order restored!).
        if !self.saved_player_party.is_empty() {
            self.load_player_party_from_bank();
        }
        self.battle_outcome = outcome as u8;
        self.vars.set("VAR_RESULT", outcome);
        self.update_trainer_fans_after_link_battle(outcome);
        if std::mem::take(&mut self.link.union_battle_active) {
            let mut rec = self.base_peer_record();
            rec.wireless = true;
            rec.union_room = true;
            rec.union_battle_ready = false;
            self.link.write_peer(rec);
            self.auto_save_link();
            self.play_special_map_music();
            return;
        }
        // `CB2_ReturnFromCableClubBattle` (`src/cable_club.c:784-787`, `src/battle_records.c:366-405`):
        // 2P Single & Double update `GAME_STAT_LINK_BATTLE_WINS/LOSSES/DRAWS` AND `LinkBattleRecords`!
        if mode != LinkBattleMode::Multi4P {
            if let Some((opp_name, opp_tid, opp_lang)) = opp_info {
                firered_data::save::add_opponent_link_battle_record(
                    &mut self.link_battle_records,
                    &mut self.game_stats,
                    &opp_name,
                    opp_tid,
                    outcome,
                    opp_lang,
                );
            } else {
                let stat = match outcome {
                    1 => Some("GAME_STAT_LINK_BATTLE_WINS"),
                    2 => Some("GAME_STAT_LINK_BATTLE_LOSSES"),
                    3 => Some("GAME_STAT_LINK_BATTLE_DRAWS"),
                    _ => None,
                };
                if let Some(stat) = stat {
                    if self.game_stats.get(stat) < 9999 {
                        self.game_stats.increment(stat);
                    }
                }
            }
        }
        let mut rec = self.base_peer_record();
        rec.in_seat = false;
        self.link.write_peer(rec);
        self.auto_save_link();
        self.play_special_map_music();
    }

    fn finish_pokemon_jump(&mut self, jumps: u16, score: u32, excellents: u16) {
        self.pokemon_jump_best = self.pokemon_jump_best.max(jumps);
        self.game_corner_scores.jump_score = self.game_corner_scores.jump_score.max(score);
        self.game_corner_scores.excellents_in_row =
            self.game_corner_scores.excellents_in_row.max(excellents);
        if jumps >= 200 {
            self.bag.add("LEPPA_BERRY", 1);
        }
        self.auto_save_link();
        self.return_from_link_room_immediate();
    }

    fn finish_berry_picking(
        &mut self,
        picked: u16,
        score: u32,
        five_streak: u16,
        reward: Option<&'static str>,
    ) {
        self.berry_picking_best = self.berry_picking_best.max(picked);
        self.game_corner_scores.picking_score = self.game_corner_scores.picking_score.max(score);
        self.game_corner_scores.berries_in_row =
            self.game_corner_scores.berries_in_row.max(five_streak);
        if let Some(item) = reward {
            self.bag.add(item, 1);
        }
        self.auto_save_link();
        self.return_from_link_room_immediate();
    }

    fn finish_berry_crush(&mut self, players: usize, powder: u32, speed: u16) {
        self.berry_powder = (self.berry_powder + powder).min(99_999);
        self.game_stats.increment("GAME_STAT_BERRY_CRUSH_POINTS");
        let idx = players.saturating_sub(2).min(3);
        self.berry_speeds[idx] = self.berry_speeds[idx].max(speed);
        self.auto_save_link();
        self.return_from_link_room_immediate();
    }

    pub(super) fn cleanup_link_room_state(&mut self) {
        let state = self.vars.get("VAR_CABLE_CLUB_STATE");
        if matches!(state, 1 | 2 | 5) && !self.saved_player_party.is_empty() {
            self.load_player_party_from_bank();
        }
    }

    pub(super) fn exit_link_room_special(&mut self) {
        let mut rec = self.base_peer_record();
        rec.exit_room = true;
        rec.in_seat = false;
        self.link.write_peer(rec);
        let mut room = self.link.read_room().unwrap_or_default();
        room.result_code = 99;
        self.link.write_room(&room);
        self.cleanup_link_room_state();
        self.return_from_link_room();
    }

    pub(super) fn return_from_link_room(&mut self) {
        self.native_hide_field_message();
        self.dialogue = None;
        self.script_lock = false;
        self.script_lock_all = false;
        if let Some((m, x, y, id)) = self.dynamic_warp_target() {
            self.sfx.play(songs::SE_EXIT);
            self.warp_anim = Some(WarpAnim {
                kind: WarpKind::Fade,
                stage: 0,
                frame: 0,
                door: self.actor.tile(),
                dest: (m, x, y),
                dest_warp_id: id,
                offset: (0, 0),
                forest: None,
                weather_fade: None,
            });
        }
    }

    fn return_from_link_room_immediate(&mut self) {
        self.link.clear_local_peer();
        self.script_lock = false;
        self.script_lock_all = false;
        if let Some((m, x, y, id)) = self.dynamic_warp_target() {
            self.enter_map_at_warp(&m, x, y, id);
        }
    }

    pub(super) fn close_link_special(&mut self) {
        self.link.union_room_active = false;
        self.link.union_peers.clear();
        self.link.handshake = None;
        self.link.clear_local_peer();
    }

    // ── Union Room (`src/union_room.c`) ────────────────────────────────────
    pub(super) fn init_union_room(&mut self) {
        self.link.union_room_active = false;
    }

    pub(super) fn run_union_room(&mut self) {
        self.link.union_room_active = true;
        self.tick_union_room();
    }

    pub(super) fn tick_union_room(&mut self) {
        if !self.link.union_room_active || self.map.name() != "UnionRoom" {
            return;
        }
        if matches!(
            self.link.screen,
            Some(LinkScreen::UnionRoomChat(_) | LinkScreen::ColosseumBattle(_))
        ) {
            return;
        }
        let mut rec = self.base_peer_record();
        rec.wireless = true;
        rec.union_room = true;
        self.link.write_peer(rec);

        let remotes: Vec<PeerRecord> = self
            .link
            .read_peers()
            .into_iter()
            .filter(|p| p.union_room && p.slot != self.link.player_slot)
            .take(8)
            .collect();
        self.link.union_peers = remotes.clone();

        for idx in 0..8 {
            let flag = format!("FLAG_HIDE_UNION_ROOM_PLAYER_{}", idx + 1);
            let local_id = format!("LOCALID_UNION_ROOM_PLAYER_{}", idx + 1);
            if let Some(peer) = remotes.get(idx) {
                self.clear_flag(&flag);
                let gfx_var = format!("VAR_OBJ_GFX_ID_{idx}");
                // 0 = RED_NORMAL, 2 = GREEN_NORMAL (female)
                self.vars.set(&gfx_var, if peer.female { 2 } else { 0 });
                self.add_object(&local_id);
            } else {
                self.set_flag(&flag);
            }
        }

        // If standing free in UnionRoom and a peer just invited our slot into chat, join!
        if self.link.screen.is_none() && self.link.handshake.is_none() && self.script_run.is_none()
        {
            if let Some(inviter) = remotes.iter().find(|p| {
                p.union_chat_room.is_some()
                    && p.union_chat_room != self.link.last_left_union_chat_room
                    && p.union_chat_invited_slot == Some(self.link.player_slot)
            }) {
                if let Some(hub) = self.link.read_chat_hub() {
                    if !hub.disbanded
                        && Some(hub.active_room_id) == inviter.union_chat_room
                        && hub.members.len() < 5
                    {
                        self.start_or_join_union_room_chat(Some(inviter));
                    }
                }
            }
        }
    }

    fn handle_union_room_waitstate(&mut self, code: u16, caller: ScriptEngine) -> bool {
        self.vars.set("VAR_RESULT", 0);
        let text = if code == 9 {
            "Welcome to the UNION ROOM!\nStep onto the warp mat below to exit.".to_string()
        } else {
            let idx = (code - 1) as usize;
            if let Some(peer) = self.link.union_peers.get(idx).cloned() {
                let color = match peer.stars {
                    0 => "NORMAL",
                    1 => "BRONZE",
                    2 => "COPPER",
                    3 => "SILVER",
                    _ => "GOLD",
                };
                self.script_strings[0] = peer.name.clone();
                self.script_strings[1] = color.to_string();
                self.link.union_dialog_peer = Some(Box::new(peer.clone()));
                format!(
                    "{}: {}\nScore! Looked at {}'s {} CARD! (ID:{:05})",
                    peer.name,
                    peer.greeting,
                    peer.name,
                    color,
                    peer.trainer_id & 0xFFFF
                )
            } else {
                "This TRAINER seems busy right now…".to_string()
            }
        };
        if let Ok(raw) = firered_data::field_text_native::authored_source(&text) {
            let _ = self.show_script_field_message(raw, false, caller, None);
        }
        self.link.handshake = Some(HandshakeState {
            kind: HandshakeKind::UnionRoomDialog,
            frames: 0,
            prompted_ready: true,
            confirm_stage: false,
            min_players: 1,
            max_players: 1,
            caller_native: caller == ScriptEngine::Native,
            wait_taken: true,
        });
        true
    }

    fn cable_trade_progress_result(master: &PeerRecord, partner: &PeerRecord) -> u16 {
        let m_frlg = matches!(master.game_version, 4 | 5);
        let p_frlg = matches!(partner.game_version, 4 | 5);
        if m_frlg && p_frlg {
            return 1; // TRADE_BOTH_PLAYERS_READY
        }
        let m_rs = matches!(master.game_version, 1 | 2);
        let p_rs = matches!(partner.game_version, 1 | 2);
        if !m_rs && !master.can_link_with_rs {
            return 6; // LINKUP_PLAYER_NOT_READY
        }
        if !p_rs && !partner.can_link_with_rs {
            return 7; // LINKUP_PARTNER_NOT_READY
        }
        1
    }

    fn open_peer_trainer_card(&mut self, peer: &PeerRecord) {
        let card = crate::trainer_card_data::CardData::generate(
            crate::trainer_card_data::CardInput {
                player_name: peer.name.clone(),
                female: peer.female,
                trainer_id: peer.trainer_id,
                money: 0,
                play_time: crate::trainer_card_data::PlayTime {
                    hours: peer.play_time_hours,
                    minutes: u16::from(peer.play_time_minutes),
                },
                has_pokedex: true,
                national_dex_enabled: peer.has_national_dex,
                caught_national: std::array::from_fn(|i| (i as u16) < peer.pokedex_caught),
                badges: [peer.stars >= 1; 8],
                stats: crate::trainer_card_data::CardStats {
                    entered_hof: u32::from(peer.stars >= 1),
                    first_hof_play_time: 0,
                    link_battle_wins: 0,
                    link_battle_losses: 0,
                    pokemon_trades: 0,
                    berry_crush_points: 0,
                    union_room_battles: 0,
                },
                easy_chat_profile: [peer.greeting.clone(), String::new(), String::new(), String::new()],
                stickers: [0, 0, 0],
                mon_icon_tint: 0,
                mon_species: [0; 6],
                berries_picked: if peer.stars >= 4 { 200 } else { 0 },
                jumps_in_row: if peer.stars >= 4 { 200 } else { 0 },
            },
        );
        self.trainer_card = Some(Box::new(crate::trainer_card::TrainerCard::new(card)));
    }

    fn try_start_union_room_battle(
        &mut self,
        peer: &PeerRecord,
        caller_native: bool,
        caller: ScriptEngine,
    ) -> bool {
        let eligible: Vec<Mon> = self
            .party
            .iter()
            .filter(|m| !m.is_egg && !m.is_bad_egg && m.level <= 30)
            .take(2)
            .cloned()
            .collect();
        if eligible.len() < 2 {
            self.sfx.play(songs::SE_BOO);
            let msg = "For a battle in the UNION ROOM, at least two\nPOKéMON under Lv. 30 are required.";
            if let Ok(raw) = firered_data::field_text_native::authored_source(msg) {
                let _ = self.show_script_field_message(raw, false, caller, None);
            }
            return false;
        }
        let mut rec = self.base_peer_record();
        rec.wireless = true;
        rec.union_room = true;
        rec.union_battle_ready = true;
        rec.party = eligible.clone();
        self.link.write_peer(rec);

        let partner_live = self
            .link
            .read_peers()
            .into_iter()
            .find(|p| p.slot == peer.slot && p.union_room)
            .unwrap_or_else(|| peer.clone());
        let partner_eligible: Vec<Mon> = partner_live
            .party
            .iter()
            .filter(|m| !m.is_egg && !m.is_bad_egg && m.level <= 30)
            .take(2)
            .cloned()
            .collect();
        if partner_eligible.len() < 2 {
            self.sfx.play(songs::SE_BOO);
            let msg = "That TRAINER doesn't have two POKéMON\nunder Lv. 30 for a battle.";
            if let Ok(raw) = firered_data::field_text_native::authored_source(msg) {
                let _ = self.show_script_field_message(raw, false, caller, None);
            }
            return false;
        }
        let mut ready_partner = partner_live;
        ready_partner.party = partner_eligible;
        self.launch_union_room_battle_with(&ready_partner, eligible, caller_native);
        true
    }

    fn launch_union_room_battle_with(
        &mut self,
        partner: &PeerRecord,
        mut my_two: Vec<Mon>,
        caller_native: bool,
    ) {
        let mut their_two: Vec<Mon> = partner
            .party
            .iter()
            .filter(|m| !m.is_egg && !m.is_bad_egg && m.level <= 30)
            .take(2)
            .cloned()
            .collect();
        for m in &mut my_two {
            m.hp = m.max_hp;
            m.status = None;
        }
        for m in &mut their_two {
            m.hp = m.max_hp;
            m.status = None;
        }
        self.save_player_party_to_bank();
        self.party = my_two.clone();
        let mut rec = self.base_peer_record();
        rec.wireless = true;
        rec.union_room = true;
        rec.union_battle_ready = true;
        rec.party = my_two.clone();
        self.link.write_peer(rec);

        self.game_stats.increment("GAME_STAT_NUM_UNION_ROOM_BATTLES");
        self.link.union_battle_active = true;
        self.resume_script_from_link(caller_native);
        self.script_lock = false;
        self.script_lock_all = false;
        self.dialogue = None;

        let local_spot = u8::from(self.link.player_slot > partner.slot);
        let (names, parties) = if local_spot == 0 {
            (
                vec![self.player_name.clone(), partner.name.clone()],
                vec![my_two, their_two],
            )
        } else {
            (
                vec![partner.name.clone(), self.player_name.clone()],
                vec![their_two, my_two],
            )
        };
        let seed = 0x55AA_3030 ^ self.trainer_id.min(partner.trainer_id);
        self.link.screen = Some(LinkScreen::ColosseumBattle(LinkColosseumBattle::new(
            LinkBattleMode::Single2P,
            local_spot,
            names,
            parties,
            seed,
        )));
    }

    pub(super) fn open_union_room_trading_board(&mut self) {
        self.sfx.play(songs::SE_PC_ON);
        self.link.screen = Some(LinkScreen::UnionRoomBoard(UnionRoomBoardScreen {
            stage: UnionBoardStage::RootMenu { cursor: 0 },
            notice: None,
        }));
    }

    /// Returns `true` if `UnionRoomBoard` closed itself or handed off to `TradeScene`.
    fn tick_union_room_board(&mut self, u: &mut UnionRoomBoardScreen, input: &InputState) -> bool {
        const TYPE_CHOICES: &[Option<u8>] = &[
            None,       // ANY
            Some(0),    // NORMAL
            Some(1),    // FIGHTING
            Some(2),    // FLYING
            Some(10),   // FIRE
            Some(11),   // WATER
            Some(12),   // GRASS
            Some(13),   // ELECTRIC
            Some(14),   // PSYCHIC
        ];
        // Check if our posted offer was accepted by a peer!
        if let UnionBoardStage::WaitingPosterSwap { party_slot } = u.stage {
            let peers = self.link.read_peers();
            if let Some(accepter) = peers.into_iter().find(|p| {
                p.slot != self.link.player_slot
                    && p.union_board_offer
                        .as_ref()
                        .is_some_and(|o| o.accepted_by == Some(self.link.player_slot) && o.counter_mon.is_some())
            }) {
                let off = accepter.union_board_offer.unwrap();
                let incoming = off.counter_mon.unwrap();
                let partner_name = accepter.name;
                self.link.pending_trade_return_slot = Some(party_slot);
                self.link.pending_union_board_trade = true;
                self.link.union_board_offer = None;
                self.begin_link_trade_scene(party_slot, incoming, partner_name);
                return true;
            }
            if input.is_just_pressed(GbButton::B) {
                self.link.union_board_offer = None;
                let mut rec = self.base_peer_record();
                rec.wireless = true;
                rec.union_room = true;
                self.link.write_peer(rec);
                u.stage = UnionBoardStage::RootMenu { cursor: 0 };
                u.notice = Some("Registration canceled.".into());
            }
            return false;
        }

        match &mut u.stage {
            UnionBoardStage::RootMenu { cursor } => {
                // 0 = REGISTER, 1 = VIEW BOARD, 2 = CLEAR OFFER / EXIT
                if input.is_just_pressed(GbButton::Up) && *cursor > 0 {
                    *cursor -= 1;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::Down) && *cursor < 2 {
                    *cursor += 1;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::B) {
                    self.sfx.play(songs::SE_PC_OFF);
                    return true;
                } else if input.is_just_pressed(GbButton::A) {
                    self.sfx.play(songs::SE_SELECT);
                    match *cursor {
                        0 => {
                            u.stage = UnionBoardStage::PickRegisterMon { cursor: 0 };
                            u.notice = Some("Choose a POKéMON to register.".into());
                        }
                        1 => {
                            u.stage = UnionBoardStage::ViewOffers { cursor: 0 };
                            u.notice = None;
                        }
                        _ => {
                            self.link.union_board_offer = None;
                            let mut rec = self.base_peer_record();
                            rec.wireless = true;
                            rec.union_room = true;
                            self.link.write_peer(rec);
                            return true;
                        }
                    }
                }
            }
            UnionBoardStage::PickRegisterMon { cursor } => {
                if input.is_just_pressed(GbButton::Up) && *cursor > 0 {
                    *cursor -= 1;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::Down)
                    && *cursor + 1 < self.party.len()
                {
                    *cursor += 1;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::B) {
                    u.stage = UnionBoardStage::RootMenu { cursor: 0 };
                    u.notice = None;
                } else if input.is_just_pressed(GbButton::A) {
                    let chosen = *cursor;
                    if let Err(msg) = self.can_trade_selected_mon(chosen, None) {
                        self.sfx.play(songs::SE_BOO);
                        u.notice = Some(msg.to_string());
                    } else {
                        self.sfx.play(songs::SE_SELECT);
                        u.stage = UnionBoardStage::PickWantedType {
                            party_slot: chosen,
                            type_cursor: 0,
                        };
                        u.notice = Some("Request which TYPE? (0=ANY)".into());
                    }
                }
            }
            UnionBoardStage::PickWantedType {
                party_slot,
                type_cursor,
            } => {
                if input.is_just_pressed(GbButton::Up) && *type_cursor > 0 {
                    *type_cursor -= 1;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::Down)
                    && *type_cursor + 1 < TYPE_CHOICES.len()
                {
                    *type_cursor += 1;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::B) {
                    u.stage = UnionBoardStage::PickRegisterMon {
                        cursor: *party_slot,
                    };
                } else if input.is_just_pressed(GbButton::A) {
                    let pslot = *party_slot;
                    let wanted = TYPE_CHOICES[*type_cursor];
                    if let Some(mon) = self.party.get(pslot).cloned() {
                        self.link.union_board_offer = Some(Box::new(UnionBoardOffer {
                            party_slot: pslot,
                            mon,
                            wanted_type: wanted,
                            accepted_by: None,
                            counter_mon: None,
                            counter_trainer: None,
                        }));
                        let mut rec = self.base_peer_record();
                        rec.wireless = true;
                        rec.union_room = true;
                        self.link.write_peer(rec);
                        self.sfx.play(songs::SE_SELECT);
                        u.stage = UnionBoardStage::WaitingPosterSwap { party_slot: pslot };
                        u.notice = Some("Offer posted! Waiting for partner (B: Cancel)…".into());
                    }
                }
            }
            UnionBoardStage::ViewOffers { cursor } => {
                let offers: Vec<PeerRecord> = self
                    .link
                    .read_peers()
                    .into_iter()
                    .filter(|p| {
                        p.slot != self.link.player_slot
                            && p.union_room
                            && p.union_board_offer
                                .as_ref()
                                .is_some_and(|o| o.accepted_by.is_none())
                    })
                    .collect();
                if input.is_just_pressed(GbButton::B) {
                    u.stage = UnionBoardStage::RootMenu { cursor: 1 };
                    u.notice = None;
                } else if offers.is_empty() {
                    u.notice = Some("No trainers have registered an offer.".into());
                } else if input.is_just_pressed(GbButton::Up) && *cursor > 0 {
                    *cursor -= 1;
                } else if input.is_just_pressed(GbButton::Down) && *cursor + 1 < offers.len() {
                    *cursor += 1;
                } else if input.is_just_pressed(GbButton::A) {
                    let peer = &offers[(*cursor).min(offers.len() - 1)];
                    // Cross-version RS/Emerald gate in Union Room (`UR_TRADE_MSG_CANT_TRADE_WITH_PARTNER_1`)!
                    if Self::cable_trade_progress_result(&self.base_peer_record(), peer) != 1 {
                        self.sfx.play(songs::SE_BOO);
                        u.notice = Some("You can't trade with that TRAINER now.".into());
                    } else {
                        self.sfx.play(songs::SE_SELECT);
                        u.stage = UnionBoardStage::PickCounterMon {
                            peer_slot: peer.slot,
                            cursor: 0,
                        };
                        u.notice = Some("Choose a POKéMON to offer.".into());
                    }
                }
            }
            UnionBoardStage::PickCounterMon { peer_slot, cursor } => {
                let target_peer = *peer_slot;
                if input.is_just_pressed(GbButton::Up) && *cursor > 0 {
                    *cursor -= 1;
                } else if input.is_just_pressed(GbButton::Down) && *cursor + 1 < self.party.len() {
                    *cursor += 1;
                } else if input.is_just_pressed(GbButton::B) {
                    u.stage = UnionBoardStage::ViewOffers { cursor: 0 };
                } else if input.is_just_pressed(GbButton::A) {
                    let chosen = *cursor;
                    let partner_opt = self
                        .link
                        .read_peers()
                        .into_iter()
                        .find(|p| p.slot == target_peer && p.union_room);
                    let Some(partner) = partner_opt else {
                        u.notice = Some("Partner left the board.".into());
                        u.stage = UnionBoardStage::ViewOffers { cursor: 0 };
                        return false;
                    };
                    let Some(their_offer) = partner.union_board_offer.clone() else {
                        u.notice = Some("Offer was withdrawn.".into());
                        u.stage = UnionBoardStage::ViewOffers { cursor: 0 };
                        return false;
                    };
                    if let Err(msg) = self.can_trade_selected_mon(chosen, Some(&partner)) {
                        self.sfx.play(songs::SE_BOO);
                        u.notice = Some(msg.to_string());
                        return false;
                    }
                    let my_mon = self.party[chosen].clone();
                    if let Some(req_type) = their_offer.wanted_type {
                        if my_mon.is_egg || !my_mon.type_ids.contains(&req_type) {
                            self.sfx.play(songs::SE_BOO);
                            u.notice = Some("That's not the TYPE the TRAINER wants!".into());
                            return false;
                        }
                    }
                    // Notify poster via `accepted_by = Some(partner.slot)` + `counter_mon`!
                    self.link.union_board_offer = Some(Box::new(UnionBoardOffer {
                        party_slot: chosen,
                        mon: my_mon.clone(),
                        wanted_type: None,
                        accepted_by: Some(partner.slot),
                        counter_mon: Some(my_mon),
                        counter_trainer: Some(self.player_name.clone()),
                    }));
                    let mut rec = self.base_peer_record();
                    rec.wireless = true;
                    rec.union_room = true;
                    self.link.write_peer(rec);

                    self.link.pending_trade_return_slot = Some(chosen);
                    self.link.pending_union_board_trade = true;
                    self.begin_link_trade_scene(chosen, their_offer.mon, partner.name);
                    return true;
                }
            }
            UnionBoardStage::WaitingPosterSwap { .. } => {}
        }
        false
    }

    // ── Wireless Communication Status Screen (`src/wireless_communication_status_screen.c`) ──
    pub(super) fn open_wireless_communication_status_screen(&mut self) {
        self.sfx.play(songs::SE_PC_ON);
        self.help.disable();
        let mut ws = WirelessStatusScreen::default();
        ws.tally_peers(&self.link.read_peers());
        self.link.screen = Some(LinkScreen::WirelessStatus(ws));
    }

    // ── Union Room Real-Time Chat (`src/union_room_chat.c`) ─────────────────
    pub(super) fn enter_union_room_chat_special(&mut self) {
        let peer = self.link.union_dialog_peer.clone();
        self.start_or_join_union_room_chat(peer.as_deref());
    }

    pub(super) fn start_or_join_union_room_chat(&mut self, dialog_peer: Option<&PeerRecord>) {
        let my_slot = self.link.player_slot;
        let my_name = if self.player_name.is_empty() {
            "RED".to_string()
        } else {
            self.player_name.clone()
        };

        // Check if an active non-disbanded chat room exists that we should join (`< 5` members).
        let existing_hub = self.link.read_chat_hub();
        let join_existing = existing_hub.as_ref().and_then(|hub| {
            if hub.active_room_id != 0
                && !hub.disbanded
                && hub.leader_slot != my_slot
                && (hub.members.contains(&my_slot) || hub.members.len() < 5)
            {
                let partner_in_room = dialog_peer.is_none_or(|p| {
                    p.slot == hub.leader_slot
                        || hub.members.contains(&p.slot)
                        || p.union_chat_room == Some(hub.active_room_id)
                });
                partner_in_room.then_some(hub.clone())
            } else {
                None
            }
        });

        self.link.last_left_union_chat_room = None;
        self.help.r_toggle_disabled = 1;
        self.dialogue = None;

        if let Some(mut hub) = join_existing {
            let room_id = hub.active_room_id;
            if !hub.members.contains(&my_slot) {
                hub.members.push(my_slot);
                let seq = hub.next_seq.max(1);
                hub.next_seq = seq + 1;
                hub.events.push(ChatEvent {
                    seq,
                    room_id,
                    slot: my_slot,
                    name: my_name.clone(),
                    kind: "join".to_string(),
                    text: format!("{my_name} joined the chat."),
                });
                if hub.events.len() > 64 {
                    let drop_n = hub.events.len() - 64;
                    hub.events.drain(0..drop_n);
                }
                self.link.write_chat_hub(&hub);
            }
            let mut rec = self.base_peer_record();
            rec.wireless = true;
            rec.union_room = true;
            rec.union_chat_room = Some(room_id);
            rec.union_chat_invited_slot = None;
            self.link.write_peer(rec);

            let mut screen = UnionRoomChatScreen::new(
                room_id,
                false,
                hub.leader_slot,
                hub.leader_name.clone(),
                (*self.union_room_registered_texts).clone(),
            );
            screen.active_members = hub.members.clone();
            screen.had_remote_member = true;
            self.sync_union_chat_hub(&mut screen);
            self.link.screen = Some(LinkScreen::UnionRoomChat(Box::new(screen)));
        } else {
            let prev_room = existing_hub.map_or(0, |h| h.active_room_id);
            let room_id = prev_room.wrapping_add(1).max(1);
            let invited = dialog_peer.map(|p| p.slot);
            let hub = ChatHubState {
                next_seq: 1,
                active_room_id: room_id,
                leader_slot: my_slot,
                leader_name: my_name.clone(),
                disbanded: false,
                members: vec![my_slot],
                events: Vec::new(),
            };
            self.link.write_chat_hub(&hub);

            let mut rec = self.base_peer_record();
            rec.wireless = true;
            rec.union_room = true;
            rec.union_chat_room = Some(room_id);
            rec.union_chat_invited_slot = invited;
            self.link.write_peer(rec);

            let mut screen = UnionRoomChatScreen::new(
                room_id,
                true,
                my_slot,
                my_name,
                (*self.union_room_registered_texts).clone(),
            );
            screen.active_members = vec![my_slot];
            screen.had_remote_member = false;
            self.link.screen = Some(LinkScreen::UnionRoomChat(Box::new(screen)));
        }
    }

    fn sync_union_chat_hub(&mut self, chat: &mut UnionRoomChatScreen) {
        let Some(mut hub) = self.link.read_chat_hub() else {
            return;
        };
        if hub.active_room_id != chat.room_id {
            return;
        }
        for ev in &hub.events {
            if ev.room_id != chat.room_id || ev.seq <= chat.last_seen_seq {
                continue;
            }
            chat.last_seen_seq = ev.seq;
            if ev.slot != self.link.player_slot {
                chat.had_remote_member = true;
            }
            match ev.kind.as_str() {
                "join" | "chat" | "leave" => {
                    chat.messages.push(ev.text.clone());
                }
                "disband" => {
                    if !chat.is_leader
                        && !matches!(
                            chat.stage,
                            ChatUiStage::ExitingNotice { .. } | ChatUiStage::SavePrompt { .. }
                        )
                    {
                        chat.stage = ChatUiStage::ExitingNotice {
                            text: format!("The LEADER, {}, has\nleft, ending the chat.", ev.name),
                            timer: 24,
                        };
                    }
                }
                _ => {}
            }
        }
        chat.active_members = hub.members.clone();
        if chat.active_members.iter().any(|&s| s != self.link.player_slot) {
            chat.had_remote_member = true;
        }
        if hub.disbanded
            && !chat.is_leader
            && !matches!(
                chat.stage,
                ChatUiStage::ExitingNotice { .. } | ChatUiStage::SavePrompt { .. }
            )
        {
            chat.stage = ChatUiStage::ExitingNotice {
                text: format!(
                    "The LEADER, {}, has\nleft, ending the chat.",
                    chat.leader_name
                ),
                timer: 24,
            };
        } else if chat.is_leader
            && chat.had_remote_member
            && chat.active_members.len() < 2
            && !matches!(
                chat.stage,
                ChatUiStage::ExitingNotice { .. } | ChatUiStage::SavePrompt { .. }
            )
        {
            hub.disbanded = true;
            self.link.write_chat_hub(&hub);
            chat.stage = ChatUiStage::ExitingNotice {
                text: "Exiting the chat‥".to_string(),
                timer: 24,
            };
        }
    }

    fn append_union_chat_event(&mut self, room_id: u32, kind: &str, text: String, disband: bool) {
        let my_slot = self.link.player_slot;
        let my_name = if self.player_name.is_empty() {
            "RED".to_string()
        } else {
            self.player_name.clone()
        };
        let mut hub = self.link.read_chat_hub().unwrap_or_else(|| ChatHubState {
            next_seq: 1,
            active_room_id: room_id,
            leader_slot: my_slot,
            leader_name: my_name.clone(),
            disbanded: false,
            members: vec![my_slot],
            events: Vec::new(),
        });
        if hub.active_room_id != room_id {
            return;
        }
        let seq = hub.next_seq.max(1);
        hub.next_seq = seq + 1;
        if kind == "leave" {
            hub.members.retain(|&s| s != my_slot);
        }
        if disband {
            hub.disbanded = true;
            hub.members.clear();
        }
        hub.events.push(ChatEvent {
            seq,
            room_id,
            slot: my_slot,
            name: my_name,
            kind: kind.to_string(),
            text,
        });
        if hub.events.len() > 64 {
            let drop_n = hub.events.len() - 64;
            hub.events.drain(0..drop_n);
        }
        self.link.write_chat_hub(&hub);
    }

    fn begin_exit_union_room_chat(&mut self, chat: &mut UnionRoomChatScreen) -> bool {
        self.link.last_left_union_chat_room = Some(chat.room_id);
        let mut rec = self.base_peer_record();
        rec.wireless = self.link.wireless_adapter || self.link.union_room_active;
        rec.union_room = self.link.union_room_active;
        rec.union_chat_room = None;
        rec.union_chat_invited_slot = None;
        self.link.write_peer(rec);

        if chat.changed_registered {
            chat.stage = ChatUiStage::SavePrompt { cursor: 1 };
            false
        } else {
            self.finish_close_union_room_chat();
            true
        }
    }

    fn finish_close_union_room_chat(&mut self) {
        self.help.r_toggle_disabled = 0;
        if self.script_run.is_some() {
            let native = self
                .script_run
                .as_ref()
                .is_some_and(|r| r.engine == ScriptEngine::Native);
            self.resume_script_from_link(native);
        }
    }

    /// Returns `true` when `UnionRoomChat` exits completely.
    fn tick_union_room_chat(&mut self, chat: &mut UnionRoomChatScreen, input: &InputState) -> bool {
        self.help.r_toggle_disabled = 1;
        self.sync_union_chat_hub(chat);

        match &mut chat.stage {
            ChatUiStage::Typing => {
                if input.is_just_pressed(GbButton::Select) {
                    self.sfx.play(songs::SE_SELECT);
                    chat.stage = ChatUiStage::SwapMenu {
                        cursor: usize::from(chat.page.min(3)),
                    };
                } else if input.is_just_pressed(GbButton::Start) {
                    if !chat.buffer.is_empty() {
                        let sender = if self.player_name.is_empty() {
                            "RED"
                        } else {
                            &self.player_name
                        };
                        let msg = format!("{sender}: {}", chat.buffer);
                        let room_id = chat.room_id;
                        chat.buffer.clear();
                        self.sfx.play(songs::SE_SELECT);
                        self.append_union_chat_event(room_id, "chat", msg, false);
                        self.sync_union_chat_hub(chat);
                    }
                } else if input.is_just_pressed(GbButton::R) {
                    if chat.page < 3 {
                        if chat.toggle_last_char_case() {
                            self.sfx.play(songs::SE_SELECT);
                        }
                    } else if chat.buffer.is_empty() {
                        self.sfx.play(songs::SE_BOO);
                        chat.stage = ChatUiStage::InputTextNotice;
                    } else {
                        self.sfx.play(songs::SE_SELECT);
                        chat.stage = ChatUiStage::RegisterWhere { row: chat.row };
                    }
                } else if input.is_just_pressed(GbButton::B) {
                    self.sfx.play(songs::SE_SELECT);
                    if !chat.backspace() {
                        chat.stage = ChatUiStage::AskQuit { cursor: 1 };
                    }
                } else if input.is_just_pressed(GbButton::A) {
                    self.sfx.play(songs::SE_SELECT);
                    chat.append_selected();
                } else if input.is_just_pressed(GbButton::Up) {
                    chat.row = (chat.row + 9) % 10;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::Down) {
                    chat.row = (chat.row + 1) % 10;
                    self.sfx.play(songs::SE_SELECT);
                } else if chat.page < 3 && input.is_just_pressed(GbButton::Left) {
                    chat.col = (chat.col + 4) % 5;
                    self.sfx.play(songs::SE_SELECT);
                } else if chat.page < 3 && input.is_just_pressed(GbButton::Right) {
                    chat.col = (chat.col + 1) % 5;
                    self.sfx.play(songs::SE_SELECT);
                }
            }
            ChatUiStage::SwapMenu { cursor } => {
                if input.is_just_pressed(GbButton::Up) {
                    *cursor = (*cursor + KB_SWAP_OPTIONS.len() - 1) % KB_SWAP_OPTIONS.len();
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::Down)
                    || input.is_just_pressed(GbButton::Select)
                {
                    *cursor = (*cursor + 1) % KB_SWAP_OPTIONS.len();
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::B) {
                    self.sfx.play(songs::SE_SELECT);
                    chat.stage = ChatUiStage::Typing;
                } else if input.is_just_pressed(GbButton::A) {
                    self.sfx.play(songs::SE_SELECT);
                    let chosen = *cursor;
                    if chosen < 4 {
                        chat.page = chosen as u8;
                        if chat.page == 3 {
                            chat.col = 0;
                        }
                        chat.stage = ChatUiStage::Typing;
                    } else {
                        chat.stage = ChatUiStage::AskQuit { cursor: 1 };
                    }
                }
            }
            ChatUiStage::InputTextNotice => {
                if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                    self.sfx.play(songs::SE_SELECT);
                    chat.stage = ChatUiStage::Typing;
                }
            }
            ChatUiStage::RegisterWhere { row } => {
                if input.is_just_pressed(GbButton::Up) {
                    *row = (*row + 9) % 10;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::Down) {
                    *row = (*row + 1) % 10;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::B) {
                    self.sfx.play(songs::SE_SELECT);
                    chat.stage = ChatUiStage::Typing;
                } else if input.is_just_pressed(GbButton::A) {
                    let target_row = *row;
                    self.sfx.play(songs::SE_SELECT);
                    chat.register_buffer_at_row(target_row);
                    chat.row = target_row;
                    chat.stage = ChatUiStage::Typing;
                }
            }
            ChatUiStage::AskQuit { cursor } => {
                if input.is_just_pressed(GbButton::Up)
                    || input.is_just_pressed(GbButton::Down)
                    || input.is_just_pressed(GbButton::Left)
                    || input.is_just_pressed(GbButton::Right)
                {
                    *cursor ^= 1;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::B) {
                    self.sfx.play(songs::SE_SELECT);
                    chat.stage = ChatUiStage::Typing;
                } else if input.is_just_pressed(GbButton::A) {
                    self.sfx.play(songs::SE_SELECT);
                    if *cursor == 0 {
                        if chat.is_leader {
                            chat.stage = ChatUiStage::ConfirmLeaderLeave { cursor: 1 };
                        } else {
                            let my_name = if self.player_name.is_empty() {
                                "RED"
                            } else {
                                &self.player_name
                            };
                            let msg = format!("{my_name} left the chat.");
                            let room_id = chat.room_id;
                            self.append_union_chat_event(room_id, "leave", msg, false);
                            return self.begin_exit_union_room_chat(chat);
                        }
                    } else {
                        chat.stage = ChatUiStage::Typing;
                    }
                }
            }
            ChatUiStage::ConfirmLeaderLeave { cursor } => {
                if input.is_just_pressed(GbButton::Up)
                    || input.is_just_pressed(GbButton::Down)
                    || input.is_just_pressed(GbButton::Left)
                    || input.is_just_pressed(GbButton::Right)
                {
                    *cursor ^= 1;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::B) {
                    self.sfx.play(songs::SE_SELECT);
                    chat.stage = ChatUiStage::Typing;
                } else if input.is_just_pressed(GbButton::A) {
                    self.sfx.play(songs::SE_SELECT);
                    if *cursor == 0 {
                        let my_name = if self.player_name.is_empty() {
                            "RED"
                        } else {
                            &self.player_name
                        };
                        let msg = format!("The LEADER, {my_name}, has\nleft, ending the chat.");
                        let room_id = chat.room_id;
                        self.append_union_chat_event(room_id, "disband", msg, true);
                        return self.begin_exit_union_room_chat(chat);
                    } else {
                        chat.stage = ChatUiStage::Typing;
                    }
                }
            }
            ChatUiStage::ExitingNotice { timer, .. } => {
                if *timer > 1
                    && !input.is_just_pressed(GbButton::A)
                    && !input.is_just_pressed(GbButton::B)
                {
                    *timer -= 1;
                } else {
                    return self.begin_exit_union_room_chat(chat);
                }
            }
            ChatUiStage::SavePrompt { cursor } => {
                if input.is_just_pressed(GbButton::Up)
                    || input.is_just_pressed(GbButton::Down)
                    || input.is_just_pressed(GbButton::Left)
                    || input.is_just_pressed(GbButton::Right)
                {
                    *cursor ^= 1;
                    self.sfx.play(songs::SE_SELECT);
                } else if input.is_just_pressed(GbButton::B) {
                    self.sfx.play(songs::SE_SELECT);
                    self.finish_close_union_room_chat();
                    return true;
                } else if input.is_just_pressed(GbButton::A) {
                    if *cursor == 0 {
                        *self.union_room_registered_texts = chat.registered_texts.clone();
                        self.sfx.play(songs::SE_SAVE);
                        self.auto_save_link();
                    } else {
                        self.sfx.play(songs::SE_SELECT);
                    }
                    self.finish_close_union_room_chat();
                    return true;
                }
            }
        }
        false
    }
}
