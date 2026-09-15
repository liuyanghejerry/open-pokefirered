//! `applymovement` sequences, extracted from pret/pokefirered by
//! `scripts/extract_movements.py` (`data/scripts/movement.inc` for the shared
//! `Common_Movement_*` set, `data/maps/<Map>/scripts.inc` for each map's own
//! `*_Movement_*` labels).
//!
//! The executor lives in `firered-app`; this module is the table plus the
//! per-instruction timing, which comes from `src/event_object_movement.c`:
//!
//! * a walk step is `sStepTimes[speed]` frames — `sSpeedNormalStepFuncs` has
//!   **16** entries, Fast1 **8**, Fast2 **6**, Faster **4**, Fastest **2**
//!   (`src/event_object_movement.c:8925-8931`, the tables above it);
//! * `delay_N` is exactly N frames (`MovementAction_Delay*`, one per macro);
//! * an emote only *spawns* the bubble (the movement runs on — the scripts
//!   that want a pause chain `Common_Movement_Delay48` themselves), so it
//!   costs no frames here.

/// A walk speed, in the ROM's own `MOVE_SPEED_*` order
/// (`src/event_object_movement.c:158-165`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speed {
    Slowest,
    Slower,
    Slow,
    Normal,
    Fast,
    Faster,
    Fastest,
}

impl Speed {
    /// Frames one tile takes (`sStepTimes`, `src/event_object_movement.c:
    /// 8925-8931`). The two-table speeds the port does not model yet (the
    /// bike's Fast2 = 6, Faster = 4, Fastest = 2) are spelled out for
    /// completeness — the executor only drives NPCs, which walk.
    pub fn frames(self) -> u32 {
        match self {
            Speed::Slowest => 32,
            Speed::Slower => 24,
            Speed::Slow => 20,
            // `sSpeedNormalStepFuncs` = 16 × Step1 (…:8866-8883).
            Speed::Normal => 16,
            // `sSpeedFast1StepFuncs` = 8 × Step2 (…:8885-8895).
            Speed::Fast => 8,
            // `sSpeedFast2StepFuncs` = 6 (…:8897-8904).
            Speed::Faster => 6,
            // `sSpeedFastestStepFuncs` = 2 (…:8913-8917).
            Speed::Fastest => 2,
        }
    }
}

/// The four cardinal directions the movement macros spell out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Down,
    Up,
    Left,
    Right,
}

/// The emotes the executor can raise (`MovementAction_Emote*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emote {
    Exclamation,
    Question,
    X,
    DoubleExclamation,
    Smile,
}

/// One movement instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    /// `face_<dir>` / `face_<dir>_fast`: turn, no motion.
    Face(Dir),
    /// `walk_<dir>` and its speed variants: one tile in that direction.
    Walk { dir: Dir, speed: Speed },
    /// `walk_in_place_<dir>` and its variants: the step animation with no
    /// tile crossed.
    WalkInPlace { dir: Dir, speed: Speed },
    /// `delay_N`: N frames of nothing (`Common_Movement_Delay48` is three
    /// `delay_16`s).
    Delay(u8),
    /// `emote_*`: the bubble goes up; the sequence runs on.
    Emote(Emote),
    /// `face_player` / `face_away_player` / `face_original_direction`.
    FacePlayer,
    FaceAwayPlayer,
    FaceOriginalDirection,
    /// `set_invisible` / `set_visible`.
    SetVisible(bool),
    /// `step_end`: the sequence is over.
    StepEnd,
}

impl Instruction {
    /// How many frames this instruction takes. A walk is one tile at the
    /// instruction's speed, everything else is instant except the delays.
    pub fn frames(self) -> u32 {
        match self {
            Instruction::Walk { speed, .. } | Instruction::WalkInPlace { speed, .. } => {
                speed.frames()
            }
            Instruction::Delay(n) => n as u32,
            _ => 0,
        }
    }

    fn parse(name: &str) -> Option<Instruction> {
        use crate::movement::Emote as EmoteKind;
        use Instruction::*;
        let dir = |d: &str| match d {
            "down" => Some(Dir::Down),
            "up" => Some(Dir::Up),
            "left" => Some(Dir::Left),
            "right" => Some(Dir::Right),
            _ => None,
        };
        if let Some(rest) = name.strip_prefix("face_") {
            let rest = rest.strip_suffix("_fast").unwrap_or(rest);
            if let Some(d) = dir(rest) {
                return Some(Face(d));
            }
            return match name {
                "face_player" => Some(FacePlayer),
                "face_away_player" => Some(FaceAwayPlayer),
                "face_original_direction" => Some(FaceOriginalDirection),
                _ => None,
            };
        }
        if name == "step_end" {
            return Some(StepEnd);
        }
        if let Some(rest) = name.strip_prefix("delay_") {
            return rest.parse::<u8>().ok().map(Delay);
        }
        if let Some(rest) = name.strip_prefix("emote_") {
            return match rest {
                "exclamation_mark" => Some(Emote(EmoteKind::Exclamation)),
                "question_mark" => Some(Emote(EmoteKind::Question)),
                "x" => Some(Emote(EmoteKind::X)),
                "double_exclamation_mark" => Some(Emote(EmoteKind::DoubleExclamation)),
                "smile" => Some(Emote(EmoteKind::Smile)),
                _ => None,
            };
        }
        if name == "set_invisible" {
            return Some(SetVisible(false));
        }
        if name == "set_visible" {
            return Some(SetVisible(true));
        }
        if let Some(rest) = name.strip_prefix("walk_in_place_") {
            // `walk_in_place_slow_down`, `..._normal_up`, `..._fast_left`,
            // `..._faster_right`.
            let (speed, tail) = if let Some(t) = rest.strip_prefix("slowest_") {
                (Speed::Slowest, t)
            } else if let Some(t) = rest.strip_prefix("slower_") {
                (Speed::Slower, t)
            } else if let Some(t) = rest.strip_prefix("slow_") {
                (Speed::Slow, t)
            } else if let Some(t) = rest.strip_prefix("normal_") {
                (Speed::Normal, t)
            } else if let Some(t) = rest.strip_prefix("faster_") {
                (Speed::Faster, t)
            } else if let Some(t) = rest.strip_prefix("fast_") {
                (Speed::Fast, t)
            } else {
                (Speed::Fast, rest)
            };
            return dir(tail).map(|dir| WalkInPlace { dir, speed });
        }
        if let Some(rest) = name.strip_prefix("walk_") {
            let (speed, tail) = if let Some(t) = rest.strip_prefix("slowest_") {
                (Speed::Slowest, t)
            } else if let Some(t) = rest.strip_prefix("slower_") {
                (Speed::Slower, t)
            } else if let Some(t) = rest.strip_prefix("slow_") {
                (Speed::Slow, t)
            } else if let Some(t) = rest.strip_prefix("fast_") {
                (Speed::Fast, t)
            } else if let Some(t) = rest.strip_prefix("faster_") {
                (Speed::Faster, t)
            } else {
                (Speed::Normal, rest)
            };
            return dir(tail).map(|dir| Walk { dir, speed });
        }
        None
    }
}

/// The extracted table: the shared `Common_Movement_*` sequences plus each
/// map's own labels.
pub struct MovementSet {
    common: std::collections::HashMap<String, Vec<Instruction>>,
    maps: std::collections::HashMap<String, std::collections::HashMap<String, Vec<Instruction>>>,
}

const MOVEMENTS_JSON: &str = include_str!("../../../assets/movements.json");

impl MovementSet {
    pub fn load() -> Self {
        #[derive(serde::Deserialize)]
        struct Raw {
            common: std::collections::HashMap<String, Vec<String>>,
            maps: std::collections::HashMap<
                String,
                std::collections::HashMap<String, Vec<String>>,
            >,
        }
        let raw: Raw = serde_json::from_str(MOVEMENTS_JSON).expect("movements parse");
        let parse = |names: &Vec<String>| -> Vec<Instruction> {
            names.iter().filter_map(|n| Instruction::parse(n)).collect()
        };
        Self {
            common: raw.common.iter().map(|(k, v)| (k.clone(), parse(v))).collect(),
            maps: raw
                .maps
                .iter()
                .map(|(m, seqs)| {
                    (
                        m.clone(),
                        seqs.iter().map(|(k, v)| (k.clone(), parse(v))).collect(),
                    )
                })
                .collect(),
        }
    }

    pub fn shared() -> &'static MovementSet {
        static SET: std::sync::OnceLock<MovementSet> = std::sync::OnceLock::new();
        SET.get_or_init(MovementSet::load)
    }

    /// The instructions of `label` on `map`, falling back to the shared
    /// `Common_Movement_*` set (scripts apply both from the same namespace).
    pub fn sequence(&self, map: &str, label: &str) -> Option<&[Instruction]> {
        if let Some(seq) = self.maps.get(map).and_then(|m| m.get(label)) {
            return Some(seq);
        }
        self.common.get(label).map(|v| v.as_slice())
    }

    /// Every label of a map (audit/tests).
    pub fn map_labels(&self, map: &str) -> Vec<&str> {
        self.maps
            .get(map)
            .map(|m| m.keys().map(String::as_str).collect())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The walk timings are the ROM's own step tables
    /// (`src/event_object_movement.c:8866-8931`).
    #[test]
    fn walk_speeds_are_the_roms_step_tables() {
        assert_eq!(Speed::Normal.frames(), 16, "16 × Step1");
        assert_eq!(Speed::Fast.frames(), 8, "8 × Step2");
        assert_eq!(Speed::Faster.frames(), 6, "Fast2's 6 steps");
        assert_eq!(Speed::Fastest.frames(), 2);
        let walk = Instruction::Walk { dir: Dir::Left, speed: Speed::Normal };
        assert_eq!(walk.frames(), 16);
        assert_eq!(Instruction::Delay(16).frames(), 16);
        assert_eq!(Instruction::Delay(48).frames(), 48);
        assert_eq!(Instruction::Face(Dir::Up).frames(), 0, "a turn is instant");
    }

    /// The instruction names parse the way `asm/macros/movement.inc` spells
    /// them (the speed prefix sits between `walk_` and the direction).
    #[test]
    fn instructions_parse_the_macros() {
        use crate::movement::Emote as EmoteKind;
        use Instruction::*;
        assert_eq!(
            Instruction::parse("walk_left"),
            Some(Walk { dir: Dir::Left, speed: Speed::Normal })
        );
        assert_eq!(
            Instruction::parse("walk_fast_down"),
            Some(Walk { dir: Dir::Down, speed: Speed::Fast })
        );
        assert_eq!(
            Instruction::parse("walk_slower_right"),
            Some(Walk { dir: Dir::Right, speed: Speed::Slower })
        );
        assert_eq!(
            Instruction::parse("walk_in_place_faster_down"),
            Some(WalkInPlace { dir: Dir::Down, speed: Speed::Faster })
        );
        assert_eq!(
            Instruction::parse("walk_in_place_up"),
            Some(WalkInPlace { dir: Dir::Up, speed: Speed::Fast })
        );
        assert_eq!(Instruction::parse("face_down_fast"), Some(Face(Dir::Down)));
        assert_eq!(Instruction::parse("face_original_direction"), Some(FaceOriginalDirection));
        assert_eq!(Instruction::parse("emote_exclamation_mark"), Some(Emote(EmoteKind::Exclamation)));
        assert_eq!(Instruction::parse("set_invisible"), Some(SetVisible(false)));
        assert_eq!(Instruction::parse("step_end"), Some(StepEnd));
        assert_eq!(Instruction::parse("acro_wheelie_face_down"), None, "unsupported family");
    }

    /// The extracted table carries the sequences the port's cutscenes use —
    /// and the map-file macros (PewterCity's `walk_to_gym`) came out inlined.
    #[test]
    fn the_extracted_table_has_the_cutscene_sequences() {
        let set = MovementSet::shared();
        assert_eq!(
            set.sequence("PewterCity", "Common_Movement_ExclamationMark"),
            Some(
                [Instruction::Emote(super::Emote::Exclamation), Instruction::StepEnd].as_slice()
            ),
            "the shared set is reachable from a map lookup"
        );
        assert_eq!(
            set.sequence("SaffronCity_PokemonTrainerFanClub", "SaffronCity_PokemonTrainerFanClub_Movement_FanApproachPlayer"),
            Some(
                [
                    Instruction::Delay(16),
                    Instruction::Delay(8),
                    Instruction::Walk { dir: Dir::Down, speed: Speed::Normal },
                    Instruction::Delay(16),
                    Instruction::Walk { dir: Dir::Down, speed: Speed::Normal },
                    Instruction::Delay(8),
                    Instruction::Walk { dir: Dir::Left, speed: Speed::Normal },
                    Instruction::StepEnd,
                ]
                .as_slice()
            )
        );
        let lead = set
            .sequence("PewterCity", "PewterCity_Movement_GuideMoveToLeadEast")
            .expect("the gym guide's lead-in");
        assert_eq!(lead[0], Instruction::Walk { dir: Dir::Down, speed: Speed::Normal });
        assert_eq!(lead.last(), Some(&Instruction::StepEnd));
        // The inlined `walk_to_gym` macro: 63 instructions, ending in the
        // eight right steps before `step_end` (PewterCity/scripts.inc:58-116,
        // 171-174).
        let gym = set
            .sequence("PewterCity", "PewterCity_Movement_PlayerWalkToGymEast")
            .expect("the player's walk to the gym");
        assert_eq!(gym.len(), 63);
        assert_eq!(gym[0], Instruction::Walk { dir: Dir::Down, speed: Speed::Normal });
        assert_eq!(
            gym[gym.len() - 2],
            Instruction::Walk { dir: Dir::Right, speed: Speed::Normal }
        );
        assert_eq!(gym.last(), Some(&Instruction::StepEnd));
        // A label the extractor dropped (unsupported family) stays out.
        assert!(set.sequence("ViridianCity", "ViridianCity_Movement_WalkDown").is_some());
    }
}
