//! Multi-instance Cable Link & GBA Wireless Adapter subsystem (`src/cable_club.c`,
//! `src/trade.c`, `src/union_room.c`, `src/pokemon_jump.c`, `src/dodrio_berry_picking.c`,
//! `src/berry_crush.c`).
//!
//! Coordinates 2–5 local `firered-app` instances over an atomic JSON hub directory
//! on native hosts while compiling cleanly with zero filesystem dependencies on `wasm32`.

use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::GbButton;
use firered_data::{EncounterRng, IconDb, ItemDb, Mon, Pokedex};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Exact 100-entry `sPokeJumpMons` eligibility table from `src/pokemon_jump.c:766-868`
/// (`(species, jump_type)`: `0 = NORMAL`, `1 = FAST`, `2 = SLOW`).
pub const POKE_JUMP_SPECIES: &[(&str, u8)] = &[
    ("BULBASAUR", 2), ("CHARMANDER", 1), ("SQUIRTLE", 0), ("CATERPIE", 1), ("METAPOD", 1),
    ("WEEDLE", 1), ("KAKUNA", 1), ("RATTATA", 1), ("RATICATE", 1), ("PIKACHU", 0),
    ("SANDSHREW", 0), ("NIDORAN_F", 0), ("NIDORAN_M", 0), ("CLEFAIRY", 0), ("VULPIX", 0),
    ("JIGGLYPUFF", 2), ("ODDISH", 2), ("PARAS", 1), ("MEOWTH", 0), ("PSYDUCK", 2),
    ("MANKEY", 1), ("GROWLITHE", 1), ("POLIWAG", 2), ("BELLSPROUT", 2), ("SHELLDER", 1),
    ("KRABBY", 1), ("EXEGGCUTE", 2), ("CUBONE", 0), ("DITTO", 2), ("EEVEE", 0),
    ("OMANYTE", 1), ("KABUTO", 1), ("CHIKORITA", 2), ("CYNDAQUIL", 1), ("TOTODILE", 0),
    ("SPINARAK", 1), ("PICHU", 0), ("CLEFFA", 0), ("IGGLYBUFF", 2), ("TOGEPI", 2),
    ("MAREEP", 0), ("BELLOSSOM", 2), ("MARILL", 2), ("SUNKERN", 2), ("WOOPER", 2),
    ("PINECO", 2), ("SNUBBULL", 0), ("SHUCKLE", 2), ("TEDDIURSA", 0), ("SLUGMA", 2),
    ("SWINUB", 0), ("HOUNDOUR", 1), ("PHANPY", 0), ("PORYGON2", 0), ("TYROGUE", 1),
    ("SMOOCHUM", 2), ("ELEKID", 1), ("MAGBY", 1), ("LARVITAR", 1), ("TREECKO", 1),
    ("TORCHIC", 2), ("MUDKIP", 0), ("MARSHTOMP", 0), ("POOCHYENA", 1), ("ZIGZAGOON", 0),
    ("LINOONE", 0), ("WURMPLE", 1), ("SILCOON", 2), ("CASCOON", 2), ("LOTAD", 2),
    ("SEEDOT", 1), ("RALTS", 0), ("KIRLIA", 0), ("SURSKIT", 2), ("SHROOMISH", 2),
    ("NINCADA", 1), ("WHISMUR", 0), ("AZURILL", 2), ("SKITTY", 0), ("SABLEYE", 0),
    ("MAWILE", 0), ("ARON", 1), ("MEDITITE", 2), ("ELECTRIKE", 1), ("PLUSLE", 1),
    ("MINUN", 1), ("VOLBEAT", 0), ("ILLUMISE", 0), ("ROSELIA", 2), ("GULPIN", 2),
    ("NUMEL", 2), ("TORKOAL", 2), ("SPOINK", 0), ("TRAPINCH", 2), ("CACNEA", 2),
    ("ANORITH", 1), ("WYNAUT", 0), ("SNORUNT", 0), ("CLAMPERL", 1), ("BAGON", 1),
];

pub fn is_poke_jump_species(species: &str) -> bool {
    POKE_JUMP_SPECIES.iter().any(|(name, _)| *name == species)
}

pub fn poke_jump_type(species: &str) -> u8 {
    POKE_JUMP_SPECIES
        .iter()
        .find(|(name, _)| *name == species)
        .map_or(0, |(_, kind)| *kind)
}

fn default_game_version() -> u8 {
    4 // VERSION_FIRE_RED
}

fn default_wireless_group() -> u16 {
    u16::MAX
}

fn default_language() -> u8 {
    2 // LANGUAGE_ENGLISH
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnionBoardOffer {
    pub party_slot: usize,
    pub mon: Mon,
    pub wanted_type: Option<u8>,
    #[serde(default)]
    pub accepted_by: Option<u8>,
    #[serde(default)]
    pub counter_mon: Option<Mon>,
    #[serde(default)]
    pub counter_trainer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerRecord {
    pub slot: u8,
    pub name: String,
    pub trainer_id: u32,
    pub female: bool,
    pub stars: u8,
    #[serde(default = "default_game_version")]
    pub game_version: u8,
    #[serde(default = "default_language")]
    pub language: u8,
    #[serde(default)]
    pub has_national_dex: bool,
    #[serde(default)]
    pub can_link_with_rs: bool,
    #[serde(default)]
    pub play_time_hours: u16,
    #[serde(default)]
    pub play_time_minutes: u8,
    #[serde(default)]
    pub pokedex_caught: u16,
    pub wireless: bool,
    /// Cable service (`USING_*`: 1=Single, 2=Double, 3=Trade, 5=Multi) or 0.
    pub cable_service: u16,
    /// Wireless group (`LINK_GROUP_*`: 0=Single, 1=Double, 2=Multi, 3=Trade, 4=Jump, 5=Crush, 6=Pick) or u16::MAX.
    #[serde(default = "default_wireless_group")]
    pub wireless_group: u16,
    pub is_leader: bool,
    pub awaiting_linkup: bool,
    pub canceled: bool,
    pub in_seat: bool,
    pub seat_id: u8,
    pub exit_room: bool,
    pub union_room: bool,
    #[serde(default)]
    pub union_battle_ready: bool,
    #[serde(default)]
    pub union_chat_room: Option<u32>,
    #[serde(default)]
    pub union_chat_invited_slot: Option<u8>,
    #[serde(default)]
    pub union_board_offer: Option<UnionBoardOffer>,
    pub map: String,
    pub x: i32,
    pub y: i32,
    pub greeting: String,
    pub party: Vec<Mon>,
    /// Trade state
    pub trade_epoch: u32,
    pub trade_offer: Option<usize>,
    pub trade_confirm: Option<bool>,
    pub trade_exit: bool,
    /// Battle state
    pub battle_turn: u32,
    pub battle_actions: Vec<BattleTurnAction>,
    /// Minigame / Berry Crush state
    pub minigame_mon_species: String,
    pub minigame_ready: bool,
    pub minigame_aborted: bool,
    pub minigame_done: bool,
    pub minigame_jumps: u16,
    pub minigame_excellents: u16,
    pub minigame_berries: u16,
    pub minigame_score: u32,
    pub crush_berry: Option<String>,
    pub crush_presses: u16,
    pub seq: u64,
}

impl Default for PeerRecord {
    fn default() -> Self {
        Self {
            slot: 0,
            name: String::new(),
            trainer_id: 0,
            female: false,
            stars: 0,
            game_version: default_game_version(),
            language: default_language(),
            has_national_dex: false,
            can_link_with_rs: false,
            play_time_hours: 0,
            play_time_minutes: 0,
            pokedex_caught: 0,
            wireless: false,
            cable_service: 0,
            wireless_group: default_wireless_group(),
            is_leader: false,
            awaiting_linkup: false,
            canceled: false,
            in_seat: false,
            seat_id: 0,
            exit_room: false,
            union_room: false,
            union_battle_ready: false,
            union_chat_room: None,
            union_chat_invited_slot: None,
            union_board_offer: None,
            map: String::new(),
            x: 0,
            y: 0,
            greeting: String::new(),
            party: Vec::new(),
            trade_epoch: 0,
            trade_offer: None,
            trade_confirm: None,
            trade_exit: false,
            battle_turn: 0,
            battle_actions: Vec::new(),
            minigame_mon_species: String::new(),
            minigame_ready: false,
            minigame_aborted: false,
            minigame_done: false,
            minigame_jumps: 0,
            minigame_excellents: 0,
            minigame_berries: 0,
            minigame_score: 0,
            crush_berry: None,
            crush_presses: 0,
            seq: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RoomRecord {
    pub session_id: u32,
    pub wireless: bool,
    pub service_or_group: u16,
    pub leader_slot: u8,
    pub result_code: u16,
    pub participants: Vec<u8>,
    pub seat_started: bool,
    pub rng_seed: u32,
    pub trade_epoch: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BattleTurnAction {
    Move { move_slot: usize, target: usize },
    Switch { party_slot: usize },
    Forfeit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandshakeKind {
    CableTrade,
    CableBattle(u16),
    WirelessLead(u16),
    WirelessJoin(u16),
    TradeSeat(u8),
    ColosseumSpot(u8),
    UnionRoomDialog,
}

#[derive(Debug, Clone)]
pub struct HandshakeState {
    pub kind: HandshakeKind,
    pub frames: u32,
    pub prompted_ready: bool,
    pub confirm_stage: bool,
    pub min_players: usize,
    pub max_players: usize,
    pub caller_native: bool,
    pub wait_taken: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WirelessPickKind {
    PokemonJump,
    DodrioBerryPicking,
}

#[derive(Debug, Clone)]
pub struct WirelessPartyPicker {
    pub kind: WirelessPickKind,
    pub cursor: usize,
    pub notice: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TradeUiStage {
    Browse,
    ActionMenu,
    Summary { partner: bool, slot: usize },
    WaitingPartnerPick,
    ConfirmTrade { yes: bool },
    WaitingPartnerConfirm,
    ConfirmExit { yes: bool },
    WaitingPartnerExit,
}

#[derive(Debug, Clone)]
pub struct LinkTradeRoom {
    pub partner_slot: u8,
    pub partner_name: String,
    pub partner_party: Vec<Mon>,
    /// 0..6 = local party, 6..12 = partner party, 12 = CANCEL
    pub cursor: usize,
    pub action_cursor: usize,
    pub stage: TradeUiStage,
    pub local_offer: Option<usize>,
    pub trade_epoch: u32,
    pub notice: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkBattleMode {
    Single2P,
    Double2P,
    Multi4P,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleUiStage {
    RootMenu { cursor: usize },
    FightMenu { sub_slot: usize, move_cursor: usize, target_cursor: Option<usize> },
    PartyMenu { sub_slot: usize, cursor: usize, forced: bool },
    ConfirmForfeit { yes: bool },
    WaitingPeers,
    AnimatingTurn { idx: usize, timer: u16 },
    Finished { outcome: u16, timer: u16 },
}

#[derive(Debug, Clone)]
pub struct LinkColosseumBattle {
    pub mode: LinkBattleMode,
    pub local_spot: u8,
    /// Indexed by spot (`0..2` for 2P, `0..4` for 4P Multi).
    pub trainer_names: Vec<String>,
    pub trainer_ids: Vec<u16>,
    pub trainer_languages: Vec<u8>,
    pub parties: Vec<Vec<Mon>>,
    /// Active party index per battler position:
    /// - Single2P: 2 battler positions (`[spot0_lead, spot1_lead]`)
    /// - Double2P: 4 battler positions (`[spot0_a, spot1_a, spot0_b, spot1_b]`)
    /// - Multi4P:  4 battler positions (`[spot0, spot1, spot2, spot3]`, Team A = 0&2, Team B = 1&3)
    pub active_mon_idx: Vec<Option<usize>>,
    pub destiny_bond: Vec<bool>,
    pub perish_timers: Vec<u8>,
    pub helping_hand: Vec<bool>,
    pub turn_number: u32,
    pub rng: EncounterRng,
    pub queued_local: Vec<BattleTurnAction>,
    pub stage: BattleUiStage,
    pub log_lines: Vec<String>,
    pub banner: String,
}

#[derive(Debug, Clone)]
pub struct PokemonJumpGame {
    pub mon_species: String,
    pub jump_type: u8,
    pub players: usize,
    pub frame: u32,
    pub rope_phase: u16,
    pub jump_air_frames: u8,
    pub jumps_in_row: u16,
    pub excellents_in_row: u16,
    pub current_excellent_streak: u16,
    pub score: u32,
    pub sync_bonuses: u16,
    pub finished: bool,
    pub finish_timer: u16,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct DodrioBerryPickingGame {
    pub mon_species: String,
    pub players: usize,
    pub frame: u32,
    /// `0 = Left`, `1 = Up/Center`, `2 = Right`
    pub head_dir: u8,
    /// `(lane 0..3, y 0..120, kind 0..3)`
    pub falling: Vec<(u8, i32, u8)>,
    pub berries_picked: u16,
    pub streak: u16,
    pub best_five_streak: u16,
    pub misses: u8,
    pub score: u32,
    pub reward_berry: Option<&'static str>,
    pub finished: bool,
    pub finish_timer: u16,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BerryCrushStage {
    SelectBerry,
    WaitingBerries,
    Crushing,
    Results,
}

#[derive(Debug, Clone)]
pub struct BerryCrushGame {
    pub players: usize,
    pub stage: BerryCrushStage,
    pub available_berries: Vec<(String, u16)>,
    pub cursor: usize,
    pub chosen_berry: Option<String>,
    pub berry_consumed: bool,
    pub frames_left: u16,
    pub local_presses: u16,
    pub powder_gained: u32,
    pub speed_hundredths: u16,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnionBoardStage {
    RootMenu { cursor: usize },
    PickRegisterMon { cursor: usize },
    PickWantedType { party_slot: usize, type_cursor: usize },
    ViewOffers { cursor: usize },
    PickCounterMon { peer_slot: u8, cursor: usize },
    WaitingPosterSwap { party_slot: usize },
}

#[derive(Debug, Clone)]
pub struct UnionRoomBoardScreen {
    pub stage: UnionBoardStage,
    pub notice: Option<String>,
}

#[derive(Debug, Clone)]
pub enum LinkScreen {
    WirelessPartyPick(WirelessPartyPicker),
    TradeRoom(LinkTradeRoom),
    ColosseumBattle(LinkColosseumBattle),
    PokemonJump(PokemonJumpGame),
    BerryPicking(DodrioBerryPickingGame),
    BerryCrush(BerryCrushGame),
    UnionRoomBoard(UnionRoomBoardScreen),
    WirelessStatus(crate::union_room_chat::WirelessStatusScreen),
    UnionRoomChat(Box<crate::union_room_chat::UnionRoomChatScreen>),
}

pub struct LinkSubsystem {
    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    pub hub_dir: Option<std::path::PathBuf>,
    pub wireless_adapter: bool,
    pub player_slot: u8,
    pub game_version: u8,
    pub peer_seq: u64,
    pub active_wireless_group: Option<u16>,
    pub chosen_minigame_slot: Option<usize>,
    pub pending_trade_return_slot: Option<usize>,
    pub pending_trade_resume: Option<Box<LinkTradeRoom>>,
    pub pending_union_board_trade: bool,
    pub union_room_active: bool,
    pub union_battle_active: bool,
    pub union_board_offer: Option<Box<UnionBoardOffer>>,
    pub last_left_union_chat_room: Option<u32>,
    pub union_peers: Vec<PeerRecord>,
    pub union_dialog_peer: Option<Box<PeerRecord>>,
    pub handshake: Option<HandshakeState>,
    pub screen: Option<LinkScreen>,
}

impl Default for LinkSubsystem {
    fn default() -> Self {
        #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
        let env_hub = std::env::var("FIRERED_LINK_DIR")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(std::path::PathBuf::from);
        #[cfg(feature = "std")]
        let env_wireless = std::env::var("FIRERED_WIRELESS_ADAPTER")
            .ok()
            .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "TRUE"));
        #[cfg(not(feature = "std"))]
        let env_wireless = false;
        #[cfg(feature = "std")]
        let env_slot = std::env::var("FIRERED_LINK_SLOT")
            .ok()
            .and_then(|v| v.parse::<u8>().ok())
            .unwrap_or(0);
        #[cfg(not(feature = "std"))]
        let env_slot = 0;
        #[cfg(feature = "std")]
        let env_version = std::env::var("FIRERED_GAME_VERSION")
            .ok()
            .and_then(|v| v.parse::<u8>().ok())
            .filter(|&v| (1..=5).contains(&v))
            .unwrap_or(4);
        #[cfg(not(feature = "std"))]
        let env_version = 4;
        Self {
            #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
            hub_dir: env_hub,
            wireless_adapter: env_wireless,
            player_slot: env_slot,
            game_version: env_version,
            peer_seq: 0,
            active_wireless_group: None,
            chosen_minigame_slot: None,
            pending_trade_return_slot: None,
            pending_trade_resume: None,
            pending_union_board_trade: false,
            union_room_active: false,
            union_battle_active: false,
            union_board_offer: None,
            last_left_union_chat_room: None,
            union_peers: Vec::new(),
            union_dialog_peer: None,
            handshake: None,
            screen: None,
        }
    }
}

impl LinkSubsystem {
    pub fn configure(&mut self, hub_dir: Option<String>, wireless_adapter: bool, player_slot: Option<u8>) {
        #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
        {
            self.hub_dir = hub_dir.filter(|s| !s.is_empty()).map(|s| {
                let p = std::path::PathBuf::from(s);
                let _ = std::fs::create_dir_all(&p);
                p
            });
        }
        #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
        let _ = hub_dir;
        self.wireless_adapter = wireless_adapter;
        if let Some(slot) = player_slot {
            self.player_slot = slot;
        }
    }

    pub fn has_hub(&self) -> bool {
        #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
        {
            self.hub_dir.is_some()
        }
        #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
        {
            false
        }
    }

    pub fn owns_callback(&self) -> bool {
        self.screen.is_some()
    }

    pub fn mode_name(&self) -> Option<&'static str> {
        match &self.screen {
            Some(LinkScreen::WirelessPartyPick(_)) => Some("wireless_party_pick"),
            Some(LinkScreen::TradeRoom(_)) => Some("link_trade_room"),
            Some(LinkScreen::ColosseumBattle(_)) => Some("link_battle"),
            Some(LinkScreen::PokemonJump(_)) => Some("pokemon_jump"),
            Some(LinkScreen::BerryPicking(_)) => Some("dodrio_berry_picking"),
            Some(LinkScreen::BerryCrush(_)) => Some("berry_crush"),
            Some(LinkScreen::UnionRoomBoard(_)) => Some("union_room_board"),
            Some(LinkScreen::WirelessStatus(_)) => Some("wireless_status"),
            Some(LinkScreen::UnionRoomChat(_)) => Some("union_room_chat"),
            None => None,
        }
    }

    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    pub fn write_peer(&mut self, mut rec: PeerRecord) {
        let Some(dir) = &self.hub_dir else { return };
        let _ = std::fs::create_dir_all(dir);
        self.peer_seq = self.peer_seq.wrapping_add(1);
        rec.slot = self.player_slot;
        rec.seq = self.peer_seq;
        let final_path = dir.join(format!("peer_{}.json", self.player_slot));
        let tmp_path = dir.join(format!(
            ".peer_{}.{}.{}.tmp",
            self.player_slot,
            std::process::id(),
            self.peer_seq
        ));
        if let Ok(bytes) = serde_json::to_vec(&rec) {
            if std::fs::write(&tmp_path, bytes).is_ok() {
                let _ = std::fs::rename(&tmp_path, &final_path);
            }
        }
    }

    #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
    pub fn write_peer(&mut self, _rec: PeerRecord) {}

    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    pub fn read_peers(&self) -> Vec<PeerRecord> {
        let Some(dir) = &self.hub_dir else { return Vec::new() };
        let mut out = Vec::new();
        for slot in 0..16u8 {
            let p = dir.join(format!("peer_{slot}.json"));
            if let Ok(raw) = std::fs::read_to_string(&p) {
                if let Ok(rec) = serde_json::from_str::<PeerRecord>(&raw) {
                    out.push(rec);
                }
            }
        }
        out.sort_by_key(|r| r.slot);
        out
    }

    #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
    pub fn read_peers(&self) -> Vec<PeerRecord> {
        Vec::new()
    }

    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    pub fn write_chat_hub(&mut self, hub: &crate::union_room_chat::ChatHubState) {
        let Some(dir) = &self.hub_dir else { return };
        let _ = std::fs::create_dir_all(dir);
        self.peer_seq = self.peer_seq.wrapping_add(1);
        let final_path = dir.join("chat.json");
        let tmp_path = dir.join(format!(".chat.{}.{}.tmp", std::process::id(), self.peer_seq));
        if let Ok(bytes) = serde_json::to_vec(hub) {
            if std::fs::write(&tmp_path, bytes).is_ok() {
                let _ = std::fs::rename(&tmp_path, &final_path);
            }
        }
    }

    #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
    pub fn write_chat_hub(&mut self, _hub: &crate::union_room_chat::ChatHubState) {}

    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    pub fn read_chat_hub(&self) -> Option<crate::union_room_chat::ChatHubState> {
        let dir = self.hub_dir.as_ref()?;
        let raw = std::fs::read_to_string(dir.join("chat.json")).ok()?;
        serde_json::from_str::<crate::union_room_chat::ChatHubState>(&raw).ok()
    }

    #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
    pub fn read_chat_hub(&self) -> Option<crate::union_room_chat::ChatHubState> {
        None
    }

    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    pub fn write_room(&mut self, room: &RoomRecord) {
        let Some(dir) = &self.hub_dir else { return };
        let _ = std::fs::create_dir_all(dir);
        self.peer_seq = self.peer_seq.wrapping_add(1);
        let final_path = dir.join("room.json");
        let tmp_path = dir.join(format!(".room.{}.{}.tmp", std::process::id(), self.peer_seq));
        if let Ok(bytes) = serde_json::to_vec(room) {
            if std::fs::write(&tmp_path, bytes).is_ok() {
                let _ = std::fs::rename(&tmp_path, &final_path);
            }
        }
    }

    #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
    pub fn write_room(&mut self, _room: &RoomRecord) {}

    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    pub fn read_room(&self) -> Option<RoomRecord> {
        let dir = self.hub_dir.as_ref()?;
        let raw = std::fs::read_to_string(dir.join("room.json")).ok()?;
        serde_json::from_str::<RoomRecord>(&raw).ok()
    }

    #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
    pub fn read_room(&self) -> Option<RoomRecord> {
        None
    }

    #[cfg(all(feature = "std", not(target_arch = "wasm32")))]
    pub fn clear_local_peer(&self) {
        if let Some(dir) = &self.hub_dir {
            let _ = std::fs::remove_file(dir.join(format!("peer_{}.json", self.player_slot)));
        }
    }

    #[cfg(any(not(feature = "std"), target_arch = "wasm32"))]
    pub fn clear_local_peer(&self) {}

    pub fn group_bounds(group: u16) -> (usize, usize) {
        match group {
            0 | 1 | 3 => (2, 2), // Single, Double, Trade
            2 => (4, 4),         // Multi Battle
            4 | 5 => (2, 5),     // Pokemon Jump, Berry Crush
            6 => (3, 5),         // Dodrio Berry-Picking (3-5P!)
            _ => (2, 5),
        }
    }

    pub fn debug_state(&self) -> Value {
        let peers = self.read_peers();
        let peer_names: Vec<Value> = peers
            .iter()
            .map(|p| {
                json!({
                    "slot": p.slot,
                    "name": p.name,
                    "game_version": p.game_version,
                    "has_national_dex": p.has_national_dex,
                    "can_link_with_rs": p.can_link_with_rs,
                    "cable_service": p.cable_service,
                    "wireless_group": p.wireless_group,
                    "in_seat": p.in_seat,
                    "seat_id": p.seat_id,
                    "union_room": p.union_room,
                    "union_battle_ready": p.union_battle_ready,
                    "union_chat_room": p.union_chat_room,
                    "has_board_offer": p.union_board_offer.is_some(),
                })
            })
            .collect();
        let screen = match &self.screen {
            Some(LinkScreen::WirelessPartyPick(w)) => json!({
                "kind": "wireless_party_pick",
                "game": format!("{:?}", w.kind),
                "cursor": w.cursor,
                "notice": w.notice,
            }),
            Some(LinkScreen::TradeRoom(t)) => json!({
                "kind": "trade_room",
                "stage": format!("{:?}", t.stage),
                "cursor": t.cursor,
                "action_cursor": t.action_cursor,
                "local_offer": t.local_offer,
                "partner_name": t.partner_name,
                "partner_party_len": t.partner_party.len(),
                "trade_epoch": t.trade_epoch,
                "notice": t.notice,
            }),
            Some(LinkScreen::ColosseumBattle(b)) => json!({
                "kind": "colosseum_battle",
                "mode": format!("{:?}", b.mode),
                "local_spot": b.local_spot,
                "turn": b.turn_number,
                "stage": format!("{:?}", b.stage),
                "banner": b.banner,
                "active_mon_idx": b.active_mon_idx,
                "hp": b.parties.iter().map(|team| team.iter().map(|m| m.hp).collect::<Vec<_>>()).collect::<Vec<_>>(),
            }),
            Some(LinkScreen::PokemonJump(j)) => json!({
                "kind": "pokemon_jump",
                "species": j.mon_species,
                "players": j.players,
                "jumps_in_row": j.jumps_in_row,
                "excellents_in_row": j.excellents_in_row,
                "score": j.score,
                "sync_bonuses": j.sync_bonuses,
                "finished": j.finished,
                "message": j.message,
            }),
            Some(LinkScreen::BerryPicking(d)) => json!({
                "kind": "dodrio_berry_picking",
                "players": d.players,
                "head_dir": d.head_dir,
                "berries_picked": d.berries_picked,
                "best_five_streak": d.best_five_streak,
                "score": d.score,
                "reward_berry": d.reward_berry,
                "finished": d.finished,
                "message": d.message,
            }),
            Some(LinkScreen::BerryCrush(c)) => json!({
                "kind": "berry_crush",
                "players": c.players,
                "stage": format!("{:?}", c.stage),
                "cursor": c.cursor,
                "chosen_berry": c.chosen_berry,
                "berry_consumed": c.berry_consumed,
                "local_presses": c.local_presses,
                "powder_gained": c.powder_gained,
                "speed_hundredths": c.speed_hundredths,
                "message": c.message,
            }),
            Some(LinkScreen::UnionRoomBoard(u)) => json!({
                "kind": "union_room_board",
                "stage": format!("{:?}", u.stage),
                "notice": u.notice,
            }),
            Some(LinkScreen::WirelessStatus(w)) => w.debug_state(),
            Some(LinkScreen::UnionRoomChat(c)) => c.debug_state(),
            None => Value::Null,
        };
        let handshake = self.handshake.as_ref().map(|h| {
            json!({
                "kind": format!("{:?}", h.kind),
                "frames": h.frames,
                "prompted_ready": h.prompted_ready,
                "confirm_stage": h.confirm_stage,
                "min_players": h.min_players,
                "max_players": h.max_players,
            })
        });
        json!({
            "wireless_adapter": self.wireless_adapter,
            "has_hub": self.has_hub(),
            "player_slot": self.player_slot,
            "peers": peer_names,
            "union_room_active": self.union_room_active,
            "union_peers_count": self.union_peers.len(),
            "handshake": handshake,
            "screen": screen,
        })
    }
}

impl LinkColosseumBattle {
    pub fn new(
        mode: LinkBattleMode,
        local_spot: u8,
        trainer_names: Vec<String>,
        parties: Vec<Vec<Mon>>,
        seed: u32,
    ) -> Self {
        let active_mon_idx = match mode {
            LinkBattleMode::Single2P => vec![
                parties.first().and_then(|p| p.iter().position(|m| !m.is_egg && m.hp > 0)),
                parties.get(1).and_then(|p| p.iter().position(|m| !m.is_egg && m.hp > 0)),
            ],
            LinkBattleMode::Double2P => {
                let s0_first = parties.first().and_then(|p| p.iter().position(|m| !m.is_egg && m.hp > 0));
                let s0_second = parties.first().and_then(|p| {
                    p.iter()
                        .enumerate()
                        .position(|(i, m)| Some(i) != s0_first && !m.is_egg && m.hp > 0)
                });
                let s1_first = parties.get(1).and_then(|p| p.iter().position(|m| !m.is_egg && m.hp > 0));
                let s1_second = parties.get(1).and_then(|p| {
                    p.iter()
                        .enumerate()
                        .position(|(i, m)| Some(i) != s1_first && !m.is_egg && m.hp > 0)
                });
                vec![s0_first, s1_first, s0_second, s1_second]
            }
            LinkBattleMode::Multi4P => (0..4)
                .map(|spot| {
                    parties
                        .get(spot)
                        .and_then(|p| p.iter().position(|m| !m.is_egg && m.hp > 0))
                })
                .collect(),
        };
        let banner = match mode {
            LinkBattleMode::Single2P => format!(
                "LINK SINGLE: {} vs {}!",
                trainer_names.first().map(String::as_str).unwrap_or("P1"),
                trainer_names.get(1).map(String::as_str).unwrap_or("P2"),
            ),
            LinkBattleMode::Double2P => format!(
                "LINK DOUBLE: {} vs {}!",
                trainer_names.first().map(String::as_str).unwrap_or("P1"),
                trainer_names.get(1).map(String::as_str).unwrap_or("P2"),
            ),
            LinkBattleMode::Multi4P => format!(
                "MULTI: {}&{} vs {}&{}!",
                trainer_names.first().map(String::as_str).unwrap_or("P1"),
                trainer_names.get(2).map(String::as_str).unwrap_or("P3"),
                trainer_names.get(1).map(String::as_str).unwrap_or("P2"),
                trainer_names.get(3).map(String::as_str).unwrap_or("P4"),
            ),
        };
        let n_battlers = active_mon_idx.len();
        let n_spots = trainer_names.len();
        Self {
            mode,
            local_spot,
            trainer_names,
            trainer_ids: vec![0; n_spots],
            trainer_languages: vec![2; n_spots],
            parties,
            active_mon_idx,
            destiny_bond: vec![false; n_battlers],
            perish_timers: vec![0; n_battlers],
            helping_hand: vec![false; n_battlers],
            turn_number: 1,
            rng: EncounterRng::new(seed.max(1)),
            queued_local: Vec::new(),
            stage: BattleUiStage::RootMenu { cursor: 0 },
            log_lines: Vec::new(),
            banner,
        }
    }

    pub fn with_trainer_meta(
        mut self,
        trainer_ids: Vec<u16>,
        trainer_languages: Vec<u8>,
    ) -> Self {
        self.trainer_ids = trainer_ids;
        self.trainer_languages = trainer_languages;
        self
    }

    pub fn owner_spot_of_battler(&self, battler: usize) -> usize {
        match self.mode {
            LinkBattleMode::Single2P => battler,
            LinkBattleMode::Double2P => battler % 2,
            LinkBattleMode::Multi4P => battler,
        }
    }

    pub fn team_of_battler(&self, battler: usize) -> usize {
        battler % 2
    }

    pub fn local_battler_positions(&self) -> Vec<usize> {
        let spot = usize::from(self.local_spot);
        (0..self.active_mon_idx.len())
            .filter(|&b| {
                self.owner_spot_of_battler(b) == spot
                    && self.battler_mon(b).is_some_and(|m| m.hp > 0)
            })
            .collect()
    }

    pub fn spot_has_alive_battler(&self, spot: usize) -> bool {
        (0..self.active_mon_idx.len()).any(|b| {
            self.owner_spot_of_battler(b) == spot
                && self.battler_mon(b).is_some_and(|m| m.hp > 0)
        })
    }

    pub fn battler_mon(&self, battler: usize) -> Option<&Mon> {
        let owner = self.owner_spot_of_battler(battler);
        let idx = (*self.active_mon_idx.get(battler)?)?;
        self.parties.get(owner)?.get(idx)
    }

    pub fn battler_mon_mut(&mut self, battler: usize) -> Option<&mut Mon> {
        let owner = self.owner_spot_of_battler(battler);
        let idx = (*self.active_mon_idx.get(battler)?)?;
        self.parties.get_mut(owner)?.get_mut(idx)
    }

    pub fn default_foe_for(&self, attacker: usize) -> usize {
        let my_team = self.team_of_battler(attacker);
        (0..self.active_mon_idx.len())
            .find(|&b| {
                self.team_of_battler(b) != my_team
                    && self.battler_mon(b).is_some_and(|m| m.hp > 0)
            })
            .unwrap_or(attacker ^ 1)
    }

    fn refill_fainted(&mut self) {
        for b in 0..self.active_mon_idx.len() {
            let needs_replace = self.battler_mon(b).is_none_or(|m| m.hp == 0);
            if !needs_replace {
                continue;
            }
            let owner = self.owner_spot_of_battler(b);
            let already_out: Vec<usize> = self
                .active_mon_idx
                .iter()
                .enumerate()
                .filter(|&(other_b, _)| other_b != b && self.owner_spot_of_battler(other_b) == owner)
                .filter_map(|(_, &slot)| slot)
                .collect();
            let next_slot = self.parties.get(owner).and_then(|party| {
                party.iter().enumerate().position(|(idx, m)| {
                    !m.is_egg && m.hp > 0 && !already_out.contains(&idx)
                })
            });
            self.active_mon_idx[b] = next_slot;
            if b < self.destiny_bond.len() {
                self.destiny_bond[b] = false;
            }
            if b < self.perish_timers.len() {
                self.perish_timers[b] = 0;
            }
            if let Some(slot) = next_slot {
                let mon_name = self.parties[owner][slot].display_name().to_string();
                let trainer = self
                    .trainer_names
                    .get(owner)
                    .cloned()
                    .unwrap_or_else(|| format!("P{}", owner + 1));
                self.log_lines.push(format!("{trainer} sent out {mon_name}!"));
            }
        }
    }

    fn team_alive(&self, team: usize) -> bool {
        for spot in 0..self.parties.len() {
            let spot_team = match self.mode {
                LinkBattleMode::Single2P | LinkBattleMode::Double2P => spot,
                LinkBattleMode::Multi4P => spot % 2,
            };
            if spot_team == team
                && self.parties[spot].iter().any(|m| !m.is_egg && m.hp > 0)
            {
                return true;
            }
        }
        false
    }

    /// Resolve one deterministic lockstep turn across all spots.
    pub fn resolve_turn(&mut self, pokedex: &Pokedex, spot_actions: &[Vec<BattleTurnAction>]) {
        self.log_lines.clear();
        self.helping_hand.fill(false);
        let type_chart = firered_data::battle::TypeChart::load();
        let local_team = usize::from(self.local_spot) % 2;

        // 0. Check forfeits (`RUN` in Link Colosseum).
        let mut team_forfeit = [false, false];
        for (spot, actions) in spot_actions.iter().enumerate() {
            if actions.iter().any(|a| *a == BattleTurnAction::Forfeit) {
                let t = spot % 2;
                team_forfeit[t] = true;
                let who = self
                    .trainer_names
                    .get(spot)
                    .cloned()
                    .unwrap_or_else(|| format!("P{}", spot + 1));
                self.log_lines.push(format!("{who} forfeited the match!"));
            }
        }
        if team_forfeit[0] || team_forfeit[1] {
            let outcome = if team_forfeit[0] && team_forfeit[1] {
                3 // B_OUTCOME_DREW
            } else if team_forfeit[local_team] {
                2 // B_OUTCOME_LOST
            } else {
                1 // B_OUTCOME_WON
            };
            self.banner = self.log_lines.first().cloned().unwrap_or_default();
            self.stage = BattleUiStage::Finished { outcome, timer: 45 };
            return;
        }

        // Map each battler position to its owner's chosen action.
        let mut battler_acts: Vec<(usize, BattleTurnAction)> = Vec::new();
        let mut per_spot_cursor = vec![0usize; self.parties.len()];
        for b in 0..self.active_mon_idx.len() {
            if self.battler_mon(b).is_none_or(|m| m.hp == 0) {
                continue;
            }
            let owner = self.owner_spot_of_battler(b);
            let sub = per_spot_cursor[owner];
            per_spot_cursor[owner] += 1;
            let act = spot_actions
                .get(owner)
                .and_then(|v| v.get(sub))
                .cloned()
                .unwrap_or(BattleTurnAction::Move {
                    move_slot: 0,
                    target: self.default_foe_for(b),
                });
            battler_acts.push((b, act));
        }

        // 1. Execute switches first.
        for (b, act) in &battler_acts {
            if let BattleTurnAction::Switch { party_slot } = act {
                let owner = self.owner_spot_of_battler(*b);
                if self
                    .parties
                    .get(owner)
                    .and_then(|p| p.get(*party_slot))
                    .is_some_and(|m| !m.is_egg && m.hp > 0)
                {
                    self.active_mon_idx[*b] = Some(*party_slot);
                    if *b < self.destiny_bond.len() {
                        self.destiny_bond[*b] = false;
                    }
                    if *b < self.perish_timers.len() {
                        self.perish_timers[*b] = 0;
                    }
                    let trainer = self
                        .trainer_names
                        .get(owner)
                        .cloned()
                        .unwrap_or_else(|| format!("P{}", owner + 1));
                    let mon_name = self.parties[owner][*party_slot].display_name().to_string();
                    self.log_lines
                        .push(format!("{trainer} sent out {mon_name}!"));
                }
            }
        }

        // 2. Sort moves by (priority DESC, speed DESC, battler index ASC).
        let mut move_order: Vec<(usize, usize, usize, i8, u16)> = Vec::new();
        for (b, act) in &battler_acts {
            if let BattleTurnAction::Move { move_slot, target } = act {
                let Some(mon) = self.battler_mon(*b) else { continue };
                let mv_name = mon
                    .moves
                    .get(*move_slot)
                    .filter(|(_, pp)| *pp > 0)
                    .map(|(n, _)| n.as_str())
                    .unwrap_or("STRUGGLE");
                let prio = pokedex.move_(mv_name).map_or(0, |d| {
                    if d.effect == "EFFECT_HELPING_HAND" && d.priority == 0 {
                        5
                    } else {
                        d.priority
                    }
                });
                let mut spd = mon.speed;
                if mon.status == Some(firered_data::battle::StatusCondition::Paralysis) {
                    spd = (spd / 4).max(1);
                }
                move_order.push((*b, *move_slot, *target, prio, spd));
            }
        }
        move_order.sort_by(|a, b| {
            b.3.cmp(&a.3)
                .then_with(|| b.4.cmp(&a.4))
                .then_with(|| a.0.cmp(&b.0))
        });

        // 3. Execute moves.
        for (attacker, move_slot, requested_target, _, _) in move_order {
            let Some(atk_mon) = self.battler_mon(attacker).cloned() else { continue };
            if atk_mon.hp == 0 {
                continue;
            }
            let (mv_name, has_pp) = atk_mon
                .moves
                .get(move_slot)
                .map(|(n, pp)| (n.clone(), *pp > 0))
                .unwrap_or_else(|| ("STRUGGLE".to_string(), false));
            let used_move = if has_pp { mv_name } else { "STRUGGLE".to_string() };
            if has_pp {
                if let Some(m) = self.battler_mon_mut(attacker) {
                    if let Some(slot) = m.moves.get_mut(move_slot) {
                        slot.1 = slot.1.saturating_sub(1);
                    }
                }
            }
            let mv_data = pokedex.move_(&used_move);
            let power = mv_data.map_or(50, |m| m.power);
            let move_type_id = mv_data.map_or(0, |m| m.type_id);
            let accuracy = mv_data.map_or(100, |m| m.accuracy);
            let raw_target_mask = mv_data.map_or(0, |m| m.target);

            // Determine targets (spread moves in Double/Multi hit both foes!).
            let targets: Vec<usize> = if mv_data.is_some_and(|m| m.target_user)
                || raw_target_mask == firered_data::pokedex::TARGET_USER
            {
                vec![attacker]
            } else if raw_target_mask == firered_data::pokedex::TARGET_BOTH {
                let my_team = self.team_of_battler(attacker);
                (0..self.active_mon_idx.len())
                    .filter(|&b| {
                        self.team_of_battler(b) != my_team
                            && self.battler_mon(b).is_some_and(|m| m.hp > 0)
                    })
                    .collect()
            } else if raw_target_mask == firered_data::pokedex::TARGET_FOES_AND_ALLY {
                (0..self.active_mon_idx.len())
                    .filter(|&b| b != attacker && self.battler_mon(b).is_some_and(|m| m.hp > 0))
                    .collect()
            } else {
                let valid = self
                    .battler_mon(requested_target)
                    .is_some_and(|m| m.hp > 0 && requested_target != attacker);
                vec![if valid {
                    requested_target
                } else {
                    self.default_foe_for(attacker)
                }]
            };

            let shown_move = crate::battle::move_label(&used_move);
            self.log_lines
                .push(format!("{} used {shown_move}!", atk_mon.display_name()));

            if attacker < self.destiny_bond.len() {
                self.destiny_bond[attacker] = false;
            }
            let effect_str = mv_data.map(|m| m.effect.as_str()).unwrap_or("");

            if effect_str == "EFFECT_EXPLOSION" {
                let damp_present = (0..self.active_mon_idx.len()).any(|b| {
                    self.battler_mon(b)
                        .is_some_and(|m| m.hp > 0 && m.ability.as_deref() == Some("DAMP"))
                });
                if damp_present {
                    self.log_lines
                        .push(format!("{} cannot use {shown_move}!", atk_mon.display_name()));
                    continue;
                }
                if let Some(a) = self.battler_mon_mut(attacker) {
                    a.hp = 0;
                }
            } else if effect_str == "EFFECT_HELPING_HAND" {
                let partner = attacker ^ 2;
                let partner_mon =
                    if self.mode == LinkBattleMode::Single2P || partner >= self.active_mon_idx.len()
                    {
                        None
                    } else {
                        self.battler_mon(partner).filter(|m| m.hp > 0).cloned()
                    };
                if let Some(pm) = partner_mon {
                    if self.helping_hand.get(partner).copied().unwrap_or(false) {
                        self.log_lines.push("But it failed!".into());
                    } else {
                        if partner < self.helping_hand.len() {
                            self.helping_hand[partner] = true;
                        }
                        self.log_lines.push(format!(
                            "{} is ready to help {}!",
                            atk_mon.display_name(),
                            pm.display_name()
                        ));
                    }
                } else {
                    self.log_lines.push("But it failed!".into());
                }
                continue;
            } else if effect_str == "EFFECT_DESTINY_BOND" {
                if attacker < self.destiny_bond.len() {
                    self.destiny_bond[attacker] = true;
                }
                self.log_lines.push(format!(
                    "{} is trying to take its foe with it!",
                    atk_mon.display_name()
                ));
                continue;
            } else if effect_str == "EFFECT_PERISH_SONG" {
                let mut any_hit = false;
                for b in 0..self.active_mon_idx.len() {
                    if let Some(m) = self.battler_mon(b) {
                        if m.hp > 0
                            && m.ability.as_deref() != Some("SOUNDPROOF")
                            && self.perish_timers.get(b).copied().unwrap_or(0) == 0
                        {
                            self.perish_timers[b] = 4;
                            any_hit = true;
                        }
                    }
                }
                if any_hit {
                    self.log_lines
                        .push("All POKéMON hearing the song will faint in three turns!".into());
                } else {
                    self.log_lines.push("But it failed!".into());
                }
                continue;
            }

            if targets.is_empty() {
                if effect_str == "EFFECT_EXPLOSION" {
                    self.log_lines
                        .push(format!("{} fainted!", atk_mon.display_name()));
                } else {
                    self.log_lines.push("But there was no target!".into());
                }
                continue;
            }
            // Gen III (`src/pokemon.c:CalculateBaseDamage`): ONLY `MOVE_TARGET_BOTH` halves power
            // when >1 foe is targeted; `MOVE_TARGET_FOES_AND_ALLY` (Earthquake) deals 1.0x full power!
            let spread_divisor =
                if raw_target_mask == firered_data::pokedex::TARGET_BOTH && targets.len() > 1 {
                    2u32
                } else {
                    1u32
                };

            for tgt in targets {
                let Some(def_mon) = self.battler_mon(tgt).cloned() else { continue };
                if def_mon.hp == 0 {
                    continue;
                }
                if used_move != "STRUGGLE"
                    && power > 0
                    && move_type_id == 4
                    && def_mon.ability.as_deref() == Some("LEVITATE")
                {
                    self.log_lines.push(format!(
                        "{} makes GROUND moves miss with LEVITATE!",
                        def_mon.display_name()
                    ));
                    continue;
                }
                let roll = (self.rng.next(100)) as u8;
                if accuracy > 0 && roll >= accuracy {
                    self.log_lines
                        .push(format!("{}'s attack missed!", atk_mon.display_name()));
                    continue;
                }
                if power == 0 {
                    let effect = effect_str;
                    if effect.contains("PARALYZE") {
                        if let Some(d) = self.battler_mon_mut(tgt) {
                            if d.status.is_none() {
                                d.status = Some(firered_data::battle::StatusCondition::Paralysis);
                                self.log_lines
                                    .push(format!("{} is paralyzed!", def_mon.display_name()));
                            }
                        }
                    } else if effect.contains("POISON") || effect.contains("TOXIC") {
                        if let Some(d) = self.battler_mon_mut(tgt) {
                            if d.status.is_none() {
                                d.status = Some(firered_data::battle::StatusCondition::Poison);
                                self.log_lines
                                    .push(format!("{} was poisoned!", def_mon.display_name()));
                            }
                        }
                    } else if effect.contains("BURN") {
                        if let Some(d) = self.battler_mon_mut(tgt) {
                            if d.status.is_none() {
                                d.status = Some(firered_data::battle::StatusCondition::Burn);
                                self.log_lines
                                    .push(format!("{} was burned!", def_mon.display_name()));
                            }
                        }
                    } else if effect.contains("RESTORE_HP") || effect.contains("MORNING_SUN") {
                        let healed_name = if let Some(d) = self.battler_mon_mut(tgt) {
                            let heal = (d.max_hp / 2).max(1);
                            d.hp = (d.hp + heal).min(d.max_hp);
                            Some(d.display_name().to_string())
                        } else {
                            None
                        };
                        if let Some(n) = healed_name {
                            self.log_lines.push(format!("{n} regained health!"));
                        }
                    } else {
                        self.log_lines.push("Status move took effect!".into());
                    }
                    continue;
                }

                let eff = if used_move == "STRUGGLE" {
                    10
                } else {
                    type_chart.effectiveness(pokedex, move_type_id, &def_mon)
                };
                if eff == 0 {
                    self.log_lines
                        .push(format!("It doesn't affect {}…", def_mon.display_name()));
                    continue;
                }
                let special = move_type_id >= 10;
                let (atk_stat, def_stat) = if special {
                    (u32::from(atk_mon.sp_atk.max(1)), u32::from(def_mon.sp_def.max(1)))
                } else {
                    let mut a = u32::from(atk_mon.attack.max(1));
                    if atk_mon.status == Some(firered_data::battle::StatusCondition::Burn) {
                        a = (a / 2).max(1);
                    }
                    let mut d = u32::from(def_mon.defense.max(1));
                    if effect_str == "EFFECT_EXPLOSION" {
                        d = (d / 2).max(1);
                    }
                    (a, d)
                };
                let lv_term = (2 * u32::from(atk_mon.level)) / 5 + 2;
                let mut base = ((lv_term * u32::from(power) * atk_stat) / def_stat) / 50
                    / spread_divisor
                    + 2;
                if self.helping_hand.get(attacker).copied().unwrap_or(false) {
                    base = base * 3 / 2;
                }
                let stab = if atk_mon.type_ids.contains(&move_type_id) {
                    3u32
                } else {
                    2u32
                };
                let rand_pct = 85 + self.rng.next(16);
                let dmg = (((base * stab / 2) * u32::from(eff) / 10) * rand_pct / 100).max(1) as u16;
                let actual_dmg = def_mon.hp.min(dmg);
                if let Some(d) = self.battler_mon_mut(tgt) {
                    d.hp = d.hp.saturating_sub(dmg);
                }
                if eff >= 20 {
                    self.log_lines.push("It's super effective!".into());
                } else if eff < 10 {
                    self.log_lines.push("It's not very effective…".into());
                }
                if used_move == "STRUGGLE"
                    || effect_str == "EFFECT_RECOIL"
                    || effect_str == "EFFECT_DOUBLE_EDGE"
                {
                    let recoil = if effect_str == "EFFECT_DOUBLE_EDGE" {
                        (actual_dmg / 3).max(1)
                    } else if used_move == "STRUGGLE" {
                        (dmg / 4).max(1)
                    } else {
                        (actual_dmg / 4).max(1)
                    };
                    if atk_mon.ability.as_deref() != Some("ROCK_HEAD") || used_move == "STRUGGLE" {
                        if let Some(a) = self.battler_mon_mut(attacker) {
                            a.hp = a.hp.saturating_sub(recoil);
                        }
                    }
                }
                if self.battler_mon(tgt).is_some_and(|m| m.hp == 0) {
                    self.log_lines
                        .push(format!("{} fainted!", def_mon.display_name()));
                    if tgt != attacker
                        && self.destiny_bond.get(tgt).copied().unwrap_or(false)
                        && self.battler_mon(attacker).is_some_and(|m| m.hp > 0)
                    {
                        if let Some(a) = self.battler_mon_mut(attacker) {
                            a.hp = 0;
                        }
                        self.log_lines.push(format!(
                            "{} took {} down with it!",
                            def_mon.display_name(),
                            atk_mon.display_name()
                        ));
                    }
                }
            }
            if effect_str == "EFFECT_EXPLOSION" {
                self.log_lines
                    .push(format!("{} fainted!", atk_mon.display_name()));
            }
            if !self.team_alive(0) || !self.team_alive(1) {
                break;
            }
        }

        // 3b. End-of-turn Perish Song countdown (sorted by speed DESC, all simultaneous 0s faint before team check!).
        if self.team_alive(0) && self.team_alive(1) {
            let mut perish_order: Vec<(usize, u16)> = (0..self.active_mon_idx.len())
                .filter_map(|b| {
                    let m = self.battler_mon(b)?;
                    (m.hp > 0 && self.perish_timers.get(b).copied().unwrap_or(0) > 0)
                        .then_some((b, m.speed))
                })
                .collect();
            perish_order.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            for (b, _) in perish_order {
                let next_cnt = self.perish_timers[b].saturating_sub(1);
                self.perish_timers[b] = next_cnt;
                let m_name = self
                    .battler_mon(b)
                    .map(|m| m.display_name().to_string())
                    .unwrap_or_default();
                self.log_lines
                    .push(format!("{m_name}'s perish count fell to {next_cnt}!"));
                if next_cnt == 0 {
                    if let Some(m) = self.battler_mon_mut(b) {
                        m.hp = 0;
                    }
                    self.log_lines.push(format!("{m_name} fainted!"));
                }
            }
        }

        // 4. Check victory / draw or refill fainted slots!
        let t0 = self.team_alive(0);
        let t1 = self.team_alive(1);
        if !t0 || !t1 {
            let outcome = match (t0, t1) {
                (false, false) => 3, // Draw
                (true, false) => {
                    if local_team == 0 { 1 } else { 2 }
                }
                (false, true) => {
                    if local_team == 1 { 1 } else { 2 }
                }
                (true, true) => unreachable!(),
            };
            let end_msg = match outcome {
                1 => "Player won the link battle!",
                2 => "Player lost the link battle!",
                _ => "The link battle ended in a draw!",
            };
            self.log_lines.push(end_msg.to_string());
            self.banner = end_msg.to_string();
            self.stage = BattleUiStage::Finished { outcome, timer: 45 };
            return;
        }

        self.refill_fainted();
        self.turn_number += 1;
        self.queued_local.clear();
        self.banner = self
            .log_lines
            .last()
            .cloned()
            .unwrap_or_else(|| format!("Turn {} — What will you do?", self.turn_number));
        self.stage = BattleUiStage::AnimatingTurn { idx: 0, timer: 18 };
    }
}

/// Draw a 64×64 front/back icon sprite into `fb` centered at `(cx, cy)`.
fn blit_icon(fb: &mut FrameBuffer, icons: &IconDb, species: &str, pid: u32, back: bool, cx: i32, cy: i32) {
    let front_cow = icons.front_for(species, pid);
    let art: Option<&[u8]> = if back {
        icons.back_for(species, pid).or(front_cow.as_deref())
    } else {
        front_cow.as_deref()
    };
    let Some(art) = art else { return };
    for sy in 0..64i32 {
        let dy = cy - 32 + sy;
        if !(0..160).contains(&dy) {
            continue;
        }
        for sx in 0..64i32 {
            let dx = cx - 32 + sx;
            if !(0..240).contains(&dx) {
                continue;
            }
            let idx = ((sy * 64 + sx) * 4) as usize;
            if art[idx + 3] != 0 {
                fb.set_pixel(
                    dx as u32,
                    dy as u32,
                    Rgba::rgb(art[idx], art[idx + 1], art[idx + 2]),
                );
            }
        }
    }
}

pub fn draw_link_screen(
    screen: &LinkScreen,
    fb: &mut FrameBuffer,
    party: &[Mon],
    player_name: &str,
    icons: &IconDb,
    items: &ItemDb,
) {
    let bg = Rgba::rgb(224, 240, 248);
    let panel = Rgba::rgb(248, 248, 248);
    let border = Rgba::rgb(56, 64, 80);
    let ink = Rgba::rgb(48, 48, 48);
    let accent = Rgba::rgb(32, 112, 200);
    fb.clear(bg);

    match screen {
        LinkScreen::WirelessPartyPick(w) => {
            crate::battle::draw_panel(fb, 4, 4, 232, 22, panel, border);
            let title = match w.kind {
                WirelessPickKind::PokemonJump => "POKéMON JUMP — Choose POKéMON",
                WirelessPickKind::DodrioBerryPicking => "DODRIO BERRY-PICKING — Choose",
            };
            crate::battle::draw_text(fb, 10, 9, title, accent);
            for (i, mon) in party.iter().enumerate() {
                let y = 30 + (i as i32) * 18;
                let eligible = !mon.is_egg
                    && match w.kind {
                        WirelessPickKind::PokemonJump => is_poke_jump_species(&mon.species),
                        WirelessPickKind::DodrioBerryPicking => mon.species == "DODRIO",
                    };
                crate::battle::draw_panel(fb, 8, y, 224, 16, panel, border);
                if w.cursor == i {
                    crate::battle::draw_cursor(fb, 12, y + 2);
                }
                let status = if eligible { "ABLE" } else { "NOT ABLE" };
                let row = format!("{} Lv{}  [{}]", mon.display_name(), mon.level, status);
                crate::battle::draw_text(fb, 22, y + 2, &row, ink);
            }
            if let Some(msg) = &w.notice {
                crate::battle::draw_panel(fb, 6, 138, 228, 18, panel, border);
                crate::battle::draw_text(fb, 12, 141, msg, ink);
            }
        }
        LinkScreen::TradeRoom(t) => {
            crate::battle::draw_panel(fb, 4, 2, 232, 18, panel, border);
            let header = format!("{player_name}   <->   {}", t.partner_name);
            crate::battle::draw_text(fb, 14, 5, &header, accent);
            for i in 0..6 {
                let y = 22 + (i as i32) * 16;
                crate::battle::draw_panel(fb, 4, y, 112, 15, panel, border);
                if t.cursor == i {
                    crate::battle::draw_cursor(fb, 6, y + 1);
                }
                if let Some(m) = party.get(i) {
                    let mark = if t.local_offer == Some(i) { "*" } else { "" };
                    crate::battle::draw_text(
                        fb,
                        15,
                        y + 1,
                        &format!("{mark}{} L{}", m.display_name(), m.level),
                        ink,
                    );
                }
                crate::battle::draw_panel(fb, 124, y, 112, 15, panel, border);
                if t.cursor == 6 + i {
                    crate::battle::draw_cursor(fb, 126, y + 1);
                }
                if let Some(m) = t.partner_party.get(i) {
                    crate::battle::draw_text(
                        fb,
                        135,
                        y + 1,
                        &format!("{} L{}", m.display_name(), m.level),
                        ink,
                    );
                }
            }
            crate::battle::draw_panel(fb, 172, 119, 64, 15, panel, border);
            if t.cursor == 12 {
                crate::battle::draw_cursor(fb, 175, 121);
            }
            crate::battle::draw_text(fb, 185, 121, "CANCEL", ink);

            crate::battle::draw_panel(fb, 4, 136, 232, 22, panel, border);
            let footer = match t.stage {
                TradeUiStage::Browse => t
                    .notice
                    .as_deref()
                    .unwrap_or("Choose a POKéMON, or CANCEL."),
                TradeUiStage::ActionMenu => {
                    if t.action_cursor == 0 {
                        "> SUMMARY    TRADE"
                    } else {
                        "  SUMMARY  > TRADE"
                    }
                }
                TradeUiStage::Summary { partner, slot } => {
                    let src = if partner { &t.partner_party } else { party };
                    if let Some(m) = src.get(slot) {
                        let item = m.held_item.as_deref().unwrap_or("NONE");
                        let info = format!(
                            "{} OT:{} ITEM:{}",
                            m.species, m.ot_name, item
                        );
                        crate::battle::draw_text(fb, 10, 140, &info, ink);
                    }
                    ""
                }
                TradeUiStage::WaitingPartnerPick => "Communication standby… (B: Cancel)",
                TradeUiStage::ConfirmTrade { yes } => {
                    if yes {
                        "Trade these POKéMON?  > YES   NO"
                    } else {
                        "Trade these POKéMON?    YES > NO"
                    }
                }
                TradeUiStage::WaitingPartnerConfirm => "Waiting for partner's decision…",
                TradeUiStage::ConfirmExit { yes } => {
                    if yes {
                        "Cancel this trade?  > YES   NO"
                    } else {
                        "Cancel this trade?    YES > NO"
                    }
                }
                TradeUiStage::WaitingPartnerExit => "Ending link trade…",
            };
            if !footer.is_empty() {
                crate::battle::draw_text(fb, 10, 140, footer, ink);
            }
        }
        LinkScreen::ColosseumBattle(b) => {
            fb.clear(Rgba::rgb(216, 240, 216));
            let local_team = usize::from(b.local_spot) % 2;
            // Draw active foes at top-right, allies at bottom-left.
            let mut ally_idx = 0i32;
            let mut foe_idx = 0i32;
            for pos in 0..b.active_mon_idx.len() {
                let Some(mon) = b.battler_mon(pos) else { continue };
                let is_ally = b.team_of_battler(pos) == local_team;
                if is_ally {
                    let cx = 54 + ally_idx * 48;
                    blit_icon(fb, icons, &mon.species, mon.personality, true, cx, 88);
                    crate::battle::draw_panel(fb, 126, 74 + ally_idx * 22, 110, 20, panel, border);
                    crate::battle::draw_text(
                        fb,
                        130,
                        77 + ally_idx * 22,
                        &format!("{} {}/{}", mon.display_name(), mon.hp, mon.max_hp),
                        ink,
                    );
                    ally_idx += 1;
                } else {
                    let cx = 152 + foe_idx * 44;
                    blit_icon(fb, icons, &mon.species, mon.personality, false, cx, 42);
                    crate::battle::draw_panel(fb, 6, 8 + foe_idx * 22, 110, 20, panel, border);
                    crate::battle::draw_text(
                        fb,
                        10,
                        11 + foe_idx * 22,
                        &format!("{} {}/{}", mon.display_name(), mon.hp, mon.max_hp),
                        ink,
                    );
                    foe_idx += 1;
                }
            }
            crate::battle::draw_panel(fb, 4, 118, 232, 38, panel, border);
            match &b.stage {
                BattleUiStage::RootMenu { cursor } => {
                    crate::battle::draw_text(fb, 10, 123, &b.banner, ink);
                    let opts = ["FIGHT", "BAG", "POKéMON", "RUN"];
                    for (i, label) in opts.iter().enumerate() {
                        let ox = 132 + (i as i32 % 2) * 52;
                        let oy = 122 + (i as i32 / 2) * 15;
                        if *cursor == i {
                            crate::battle::draw_cursor(fb, ox - 8, oy);
                        }
                        crate::battle::draw_text(fb, ox, oy, label, ink);
                    }
                }
                BattleUiStage::FightMenu {
                    sub_slot,
                    move_cursor,
                    ..
                } => {
                    let positions = b.local_battler_positions();
                    if let Some(&pos) = positions.get(*sub_slot) {
                        if let Some(mon) = b.battler_mon(pos) {
                            for slot in 0..4 {
                                let ox = 14 + (slot as i32 % 2) * 110;
                                let oy = 122 + (slot as i32 / 2) * 15;
                                if *move_cursor == slot {
                                    crate::battle::draw_cursor(fb, ox - 8, oy);
                                }
                                let label = mon
                                    .moves
                                    .get(slot)
                                    .map(|(n, pp)| format!("{} ({pp})", crate::battle::move_label(n)))
                                    .unwrap_or_else(|| "-".into());
                                crate::battle::draw_text(fb, ox, oy, &label, ink);
                            }
                        }
                    }
                }
                BattleUiStage::PartyMenu { cursor, .. } => {
                    let owner = usize::from(b.local_spot);
                    if let Some(team) = b.parties.get(owner) {
                        for (i, m) in team.iter().take(6).enumerate() {
                            let ox = 14 + (i as i32 % 3) * 74;
                            let oy = 122 + (i as i32 / 3) * 15;
                            if *cursor == i {
                                crate::battle::draw_cursor(fb, ox - 8, oy);
                            }
                            crate::battle::draw_text(
                                fb,
                                ox,
                                oy,
                                &format!("{} {}", m.display_name(), m.hp),
                                ink,
                            );
                        }
                    }
                }
                BattleUiStage::ConfirmForfeit { yes } => {
                    let line = if *yes {
                        "Give up on this battle?  > YES   NO"
                    } else {
                        "Give up on this battle?    YES > NO"
                    };
                    crate::battle::draw_text(fb, 10, 130, line, ink);
                }
                BattleUiStage::WaitingPeers => {
                    crate::battle::draw_text(fb, 10, 130, "Communication standby…", ink);
                }
                BattleUiStage::AnimatingTurn { .. } | BattleUiStage::Finished { .. } => {
                    crate::battle::draw_text(fb, 10, 130, &b.banner, ink);
                }
            }
        }
        LinkScreen::PokemonJump(j) => {
            fb.clear(Rgba::rgb(176, 232, 168));
            crate::battle::draw_panel(fb, 4, 4, 232, 22, panel, border);
            crate::battle::draw_text(
                fb,
                10,
                8,
                &format!(
                    "POKéMON JUMP ({}P)  Jumps:{}  Score:{}",
                    j.players, j.jumps_in_row, j.score
                ),
                ink,
            );
            let jump_y = 92 - i32::from(j.jump_air_frames) * 2;
            blit_icon(fb, icons, &j.mon_species, 0, false, 120, jump_y);
            // Draw swinging vine rope
            let rope_y = 60 + ((i32::from(j.rope_phase) * 60) / 100);
            for x in 32..208u32 {
                fb.set_pixel(x, rope_y.clamp(40, 125) as u32, Rgba::rgb(40, 120, 40));
            }
            crate::battle::draw_panel(fb, 4, 134, 232, 22, panel, border);
            crate::battle::draw_text(fb, 10, 138, &j.message, ink);
        }
        LinkScreen::BerryPicking(d) => {
            fb.clear(Rgba::rgb(200, 236, 184));
            crate::battle::draw_panel(fb, 4, 4, 232, 22, panel, border);
            crate::battle::draw_text(
                fb,
                10,
                8,
                &format!(
                    "DODRIO BERRY-PICKING ({}P)  Picked:{}  Score:{}",
                    d.players, d.berries_picked, d.score
                ),
                ink,
            );
            blit_icon(fb, icons, "DODRIO", 0, false, 120, 104);
            let head_x = [84, 120, 156][usize::from(d.head_dir).min(2)];
            crate::battle::draw_cursor(fb, head_x - 4, 68);
            for &(lane, y, _) in &d.falling {
                let lx = [84, 120, 156][usize::from(lane).min(2)];
                crate::battle::draw_panel(
                    fb,
                    lx - 4,
                    y.clamp(28, 124),
                    8,
                    8,
                    Rgba::rgb(232, 72, 72),
                    border,
                );
            }
            crate::battle::draw_panel(fb, 4, 134, 232, 22, panel, border);
            crate::battle::draw_text(fb, 10, 138, &d.message, ink);
        }
        LinkScreen::BerryCrush(c) => {
            fb.clear(Rgba::rgb(240, 228, 200));
            crate::battle::draw_panel(fb, 4, 4, 232, 22, panel, border);
            crate::battle::draw_text(
                fb,
                10,
                8,
                &format!("BERRY CRUSH ({}P) — {}", c.players, c.message),
                ink,
            );
            match c.stage {
                BerryCrushStage::SelectBerry => {
                    for (i, (berry, qty)) in c.available_berries.iter().take(5).enumerate() {
                        let y = 32 + (i as i32) * 18;
                        crate::battle::draw_panel(fb, 12, y, 216, 16, panel, border);
                        if c.cursor == i {
                            crate::battle::draw_cursor(fb, 16, y + 2);
                        }
                        let shown = items.display_name(berry);
                        crate::battle::draw_text(fb, 28, y + 2, &format!("{shown}  x{qty}"), ink);
                    }
                    crate::battle::draw_panel(fb, 4, 134, 232, 22, panel, border);
                    crate::battle::draw_text(fb, 10, 138, "A: Choose BERRY   B: Cancel", ink);
                }
                _ => {
                    crate::battle::draw_panel(fb, 24, 48, 192, 64, panel, border);
                    crate::battle::draw_text(
                        fb,
                        36,
                        60,
                        &format!("Presses: {}   Powder: +{}", c.local_presses, c.powder_gained),
                        ink,
                    );
                    crate::battle::draw_text(
                        fb,
                        36,
                        82,
                        &format!(
                            "Pressing Speed: {}.{:02}/sec",
                            c.speed_hundredths / 100,
                            c.speed_hundredths % 100
                        ),
                        ink,
                    );
                }
            }
        }
        LinkScreen::UnionRoomBoard(u) => {
            fb.clear(Rgba::rgb(216, 232, 248));
            crate::battle::draw_panel(fb, 4, 4, 232, 22, panel, border);
            crate::battle::draw_text(fb, 10, 8, "UNION ROOM TRADING BOARD", ink);
            crate::battle::draw_panel(fb, 12, 32, 216, 94, panel, border);
            let status_line = format!("{:?}", u.stage);
            crate::battle::draw_text(fb, 20, 44, &status_line, ink);
            crate::battle::draw_panel(fb, 4, 132, 232, 24, panel, border);
            let bottom = u
                .notice
                .as_deref()
                .unwrap_or("A: Select   B: Cancel");
            crate::battle::draw_text(fb, 10, 136, bottom, ink);
        }
        LinkScreen::WirelessStatus(w) => {
            crate::union_room_chat::draw_wireless_status_screen(w, fb);
        }
        LinkScreen::UnionRoomChat(c) => {
            crate::union_room_chat::draw_union_room_chat_screen(c, fb);
        }
    }
}
