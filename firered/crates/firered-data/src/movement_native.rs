//! Raw movement bytes and original terminal callbacks, shared by the real Game
//! Task50 driver. No script pointer or held-action clock is stored in this data.
use crate::movement::Instruction;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Terminal { Finish, PauseSpriteAnim, Unsupported }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Action { pub id:u8, pub instruction:Instruction, pub terminal:Terminal }
impl Action {
    /// The symbolic macro retains its raw byte/name. Native execution follows
    /// the original Step0 body, including RunRightSlow's DIR_SOUTH call. Typed
    /// programs compiled to this byte inherit the same original entry behavior;
    /// direct standalone Instruction execution is a separate port-only domain.
    pub fn execution_instruction(self)->Instruction {
        if self.id==0x44 {Instruction::PlayerRunSlow(crate::movement::Dir::Down)}
        else {self.instruction}
    }
    /// Preserve the raw action chosen by an original direction table. This
    /// never reconstructs FACE_FAST or RUN_SLOW identity from Instruction.
    pub fn from_id(id:u8)->Result<Self,String> {
        let name=ACTIONS.iter().find(|row|row.1==id).map(|row|row.0)
            .ok_or_else(||format!("unknown original movement byte 0x{id:02x}"))?;
        Self::parse(name)
    }
    pub fn parse(name:&str)->Result<Self,String> {
        let &(name,id,terminal)=ACTIONS.iter().find(|row|row.0==name)
            .ok_or_else(||format!("unknown original movement macro: {name}"))?;
        let instruction=Instruction::parse(name)
            .ok_or_else(||format!("unimplemented movement leaf {name} (0x{id:02x})"))?;
        if terminal==Terminal::Unsupported {
            return Err(format!("unimplemented persistent terminal callback for {name}"));
        }
        Ok(Self{id,instruction,terminal})
    }
    /// For engine-created typed actions only. Compiled scripts use their raw
    /// macro directly so FACE_FAST and other aliases are never collapsed.
    pub fn from_instruction(instruction:Instruction)->Result<Self,String> {
        ACTIONS.iter().filter_map(|(name,_,_)|Self::parse(name).ok())
            .find(|action|action.instruction==instruction)
            .ok_or_else(||format!("no supported original held action: {instruction:?}"))
    }
}
/// Compile port-authored typed movement programs to legal original action
/// bytes. A typed Delay(N) is a duration, whereas the ROM has only 1/2/4/8/16
/// delay actions. Original Step0 immediately executes Step1 and decrements on
/// its first Sprite callback. Task50 starts the next action on the following
/// callback, so concatenated delay actions preserve exactly the requested N
/// Sprite callbacks. Compiled original labels never pass through this bridge.
/// Zero-duration/unsupported actions remain explicit errors; no byte is silently
/// dropped and no synthetic action id or parallel timer is introduced.
pub fn compile_instructions(instructions:&[Instruction])->Result<Vec<Action>,String> {
    let mut actions=Vec::new();
    for &instruction in instructions {
        if let Instruction::Delay(mut remaining)=instruction {
            if remaining==0 {return Err("zero-duration typed delay has no original held action".into());}
            for duration in [16u8,8,4,2,1] {
                while remaining>=duration {
                    actions.push(Action::from_instruction(Instruction::Delay(duration))?);
                    remaining-=duration;
                }
            }
        }else {actions.push(Action::from_instruction(instruction)?);}
    }
    Ok(actions)
}
#[derive(serde::Deserialize)]
struct Raw {
    common:std::collections::HashMap<String,Vec<String>>,
    maps:std::collections::HashMap<String,std::collections::HashMap<String,Vec<String>>>,
}
/// Immutable original movement programs retain their raw identity; unsupported
/// bytes are errors rather than silently removed from the pointer stream.
pub fn sequence(map:&str,label:&str)->Result<Option<Vec<Action>>,String> {
    static RAW:std::sync::OnceLock<Raw>=std::sync::OnceLock::new();
    let raw=RAW.get_or_init(||serde_json::from_str(include_str!("../../../assets/movements.json"))
        .expect("original movement scripts parse"));
    raw.maps.get(map).and_then(|m|m.get(label)).or_else(||raw.common.get(label))
        .map(|names|names.iter().map(|name|Action::parse(name)).collect()).transpose()
}
const ACTIONS:&[(&str,u8,Terminal)]=&[
    ("face_down",0x00,Terminal::PauseSpriteAnim),
    ("face_up",0x01,Terminal::PauseSpriteAnim),
    ("face_left",0x02,Terminal::PauseSpriteAnim),
    ("face_right",0x03,Terminal::PauseSpriteAnim),
    ("face_down_fast",0x04,Terminal::Finish),
    ("face_up_fast",0x05,Terminal::Finish),
    ("face_left_fast",0x06,Terminal::Finish),
    ("face_right_fast",0x07,Terminal::Finish),
    ("walk_slower_down",0x08,Terminal::PauseSpriteAnim),
    ("walk_slower_up",0x09,Terminal::PauseSpriteAnim),
    ("walk_slower_left",0x0a,Terminal::PauseSpriteAnim),
    ("walk_slower_right",0x0b,Terminal::PauseSpriteAnim),
    ("walk_slow_down",0x0c,Terminal::PauseSpriteAnim),
    ("walk_slow_up",0x0d,Terminal::PauseSpriteAnim),
    ("walk_slow_left",0x0e,Terminal::PauseSpriteAnim),
    ("walk_slow_right",0x0f,Terminal::PauseSpriteAnim),
    ("walk_down",0x10,Terminal::PauseSpriteAnim),
    ("walk_up",0x11,Terminal::PauseSpriteAnim),
    ("walk_left",0x12,Terminal::PauseSpriteAnim),
    ("walk_right",0x13,Terminal::PauseSpriteAnim),
    ("jump_2_down",0x14,Terminal::PauseSpriteAnim),
    ("jump_2_up",0x15,Terminal::PauseSpriteAnim),
    ("jump_2_left",0x16,Terminal::PauseSpriteAnim),
    ("jump_2_right",0x17,Terminal::PauseSpriteAnim),
    ("delay_1",0x18,Terminal::Finish),
    ("delay_2",0x19,Terminal::Finish),
    ("delay_4",0x1a,Terminal::Finish),
    ("delay_8",0x1b,Terminal::Finish),
    ("delay_16",0x1c,Terminal::Finish),
    ("walk_fast_down",0x1d,Terminal::PauseSpriteAnim),
    ("walk_fast_up",0x1e,Terminal::PauseSpriteAnim),
    ("walk_fast_left",0x1f,Terminal::PauseSpriteAnim),
    ("walk_fast_right",0x20,Terminal::PauseSpriteAnim),
    ("walk_in_place_slow_down",0x21,Terminal::PauseSpriteAnim),
    ("walk_in_place_slow_up",0x22,Terminal::PauseSpriteAnim),
    ("walk_in_place_slow_left",0x23,Terminal::PauseSpriteAnim),
    ("walk_in_place_slow_right",0x24,Terminal::PauseSpriteAnim),
    ("walk_in_place_down",0x25,Terminal::PauseSpriteAnim),
    ("walk_in_place_up",0x26,Terminal::PauseSpriteAnim),
    ("walk_in_place_left",0x27,Terminal::PauseSpriteAnim),
    ("walk_in_place_right",0x28,Terminal::PauseSpriteAnim),
    ("walk_in_place_fast_down",0x29,Terminal::PauseSpriteAnim),
    ("walk_in_place_fast_up",0x2a,Terminal::PauseSpriteAnim),
    ("walk_in_place_fast_left",0x2b,Terminal::PauseSpriteAnim),
    ("walk_in_place_fast_right",0x2c,Terminal::PauseSpriteAnim),
    ("walk_in_place_faster_down",0x2d,Terminal::PauseSpriteAnim),
    ("walk_in_place_faster_up",0x2e,Terminal::PauseSpriteAnim),
    ("walk_in_place_faster_left",0x2f,Terminal::PauseSpriteAnim),
    ("walk_in_place_faster_right",0x30,Terminal::PauseSpriteAnim),
    ("ride_water_current_down",0x31,Terminal::PauseSpriteAnim),
    ("ride_water_current_up",0x32,Terminal::PauseSpriteAnim),
    ("ride_water_current_lefft",0x33,Terminal::PauseSpriteAnim),
    ("ride_water_current_right",0x34,Terminal::PauseSpriteAnim),
    ("walk_faster_down",0x35,Terminal::PauseSpriteAnim),
    ("walk_faster_up",0x36,Terminal::PauseSpriteAnim),
    ("walk_faster_left",0x37,Terminal::PauseSpriteAnim),
    ("walk_faster_right",0x38,Terminal::PauseSpriteAnim),
    ("slide_down",0x39,Terminal::PauseSpriteAnim),
    ("slide_up",0x3a,Terminal::PauseSpriteAnim),
    ("slide_left",0x3b,Terminal::PauseSpriteAnim),
    ("slide_right",0x3c,Terminal::PauseSpriteAnim),
    ("player_run_down",0x3d,Terminal::PauseSpriteAnim),
    ("player_run_up",0x3e,Terminal::PauseSpriteAnim),
    ("player_run_left",0x3f,Terminal::PauseSpriteAnim),
    ("player_run_right",0x40,Terminal::PauseSpriteAnim),
    ("player_run_down_slow",0x41,Terminal::PauseSpriteAnim),
    ("player_run_up_slow",0x42,Terminal::PauseSpriteAnim),
    ("player_run_left_slow",0x43,Terminal::PauseSpriteAnim),
    ("player_run_right_slow",0x44,Terminal::PauseSpriteAnim),
    ("start_anim_in_direction",0x45,Terminal::PauseSpriteAnim),
    ("jump_special_down",0x46,Terminal::PauseSpriteAnim),
    ("jump_special_up",0x47,Terminal::PauseSpriteAnim),
    ("jump_special_left",0x48,Terminal::PauseSpriteAnim),
    ("jump_special_right",0x49,Terminal::PauseSpriteAnim),
    ("face_player",0x4a,Terminal::PauseSpriteAnim),
    ("face_away_player",0x4b,Terminal::PauseSpriteAnim),
    ("lock_facing_direction",0x4c,Terminal::PauseSpriteAnim),
    ("unlock_facing_direction",0x4d,Terminal::PauseSpriteAnim),
    ("jump_down",0x4e,Terminal::PauseSpriteAnim),
    ("jump_up",0x4f,Terminal::PauseSpriteAnim),
    ("jump_left",0x50,Terminal::PauseSpriteAnim),
    ("jump_right",0x51,Terminal::PauseSpriteAnim),
    ("jump_in_place_down",0x52,Terminal::PauseSpriteAnim),
    ("jump_in_place_up",0x53,Terminal::PauseSpriteAnim),
    ("jump_in_place_left",0x54,Terminal::PauseSpriteAnim),
    ("jump_in_place_right",0x55,Terminal::PauseSpriteAnim),
    ("jump_in_place_down_up",0x56,Terminal::PauseSpriteAnim),
    ("jump_in_place_up_down",0x57,Terminal::PauseSpriteAnim),
    ("jump_in_place_left_right",0x58,Terminal::PauseSpriteAnim),
    ("jump_in_place_right_left",0x59,Terminal::PauseSpriteAnim),
    ("face_original_direction",0x5a,Terminal::PauseSpriteAnim),
    ("nurse_joy_bow",0x5b,Terminal::PauseSpriteAnim),
    ("enable_jump_landing_ground_effect",0x5c,Terminal::Finish),
    ("disable_jump_landing_ground_effect",0x5d,Terminal::Finish),
    ("disable_anim",0x5e,Terminal::Finish),
    ("restore_anim",0x5f,Terminal::Finish),
    ("set_invisible",0x60,Terminal::Finish),
    ("set_visible",0x61,Terminal::Finish),
    ("emote_exclamation_mark",0x62,Terminal::Finish),
    ("emote_question_mark",0x63,Terminal::Finish),
    ("emote_x",0x64,Terminal::Finish),
    ("emote_double_exclamation_mark",0x65,Terminal::Finish),
    ("emote_smile",0x66,Terminal::Finish),
    ("reveal_trainer",0x67,Terminal::Finish),
    ("rock_smash_break",0x68,Terminal::Finish),
    ("cut_tree",0x69,Terminal::Finish),
    ("set_fixed_priority",0x6a,Terminal::Finish),
    ("clear_fixed_priority",0x6b,Terminal::Finish),
    ("init_affine_anim",0x6c,Terminal::Finish),
    ("clear_affine_anim",0x6d,Terminal::Finish),
    ("walk_down_start_affine",0x6e,Terminal::PauseSpriteAnim),
    ("walk_down_affine",0x6f,Terminal::PauseSpriteAnim),
    ("acro_wheelie_face_down",0x70,Terminal::PauseSpriteAnim),
    ("acro_wheelie_face_up",0x71,Terminal::PauseSpriteAnim),
    ("acro_wheelie_face_left",0x72,Terminal::PauseSpriteAnim),
    ("acro_wheelie_face_right",0x73,Terminal::PauseSpriteAnim),
    ("acro_pop_wheelie_down",0x74,Terminal::PauseSpriteAnim),
    ("acro_pop_wheelie_up",0x75,Terminal::PauseSpriteAnim),
    ("acro_pop_wheelie_left",0x76,Terminal::PauseSpriteAnim),
    ("acro_pop_wheelie_right",0x77,Terminal::PauseSpriteAnim),
    ("acro_end_wheelie_face_down",0x78,Terminal::PauseSpriteAnim),
    ("acro_end_wheelie_face_up",0x79,Terminal::PauseSpriteAnim),
    ("acro_end_wheelie_face_left",0x7a,Terminal::PauseSpriteAnim),
    ("acro_end_wheelie_face_right",0x7b,Terminal::PauseSpriteAnim),
    ("acro_wheelie_hop_face_down",0x7c,Terminal::PauseSpriteAnim),
    ("acro_wheelie_hop_face_up",0x7d,Terminal::PauseSpriteAnim),
    ("acro_wheelie_hop_face_left",0x7e,Terminal::PauseSpriteAnim),
    ("acro_wheelie_hop_face_right",0x7f,Terminal::PauseSpriteAnim),
    ("acro_wheelie_hop_down",0x80,Terminal::PauseSpriteAnim),
    ("acro_wheelie_hop_up",0x81,Terminal::PauseSpriteAnim),
    ("acro_wheelie_hop_left",0x82,Terminal::PauseSpriteAnim),
    ("acro_wheelie_hop_right",0x83,Terminal::PauseSpriteAnim),
    ("acro_wheelie_jump_down",0x84,Terminal::PauseSpriteAnim),
    ("acro_wheelie_jump_up",0x85,Terminal::PauseSpriteAnim),
    ("acro_wheelie_jump_left",0x86,Terminal::PauseSpriteAnim),
    ("acro_wheelie_jump_right",0x87,Terminal::PauseSpriteAnim),
    ("acro_wheelie_in_place_down",0x88,Terminal::PauseSpriteAnim),
    ("acro_wheelie_in_place_up",0x89,Terminal::PauseSpriteAnim),
    ("acro_wheelie_in_place_left",0x8a,Terminal::PauseSpriteAnim),
    ("acro_wheelie_in_place_right",0x8b,Terminal::PauseSpriteAnim),
    ("acro_pop_wheelie_move_down",0x8c,Terminal::PauseSpriteAnim),
    ("acro_pop_wheelie_move_up",0x8d,Terminal::PauseSpriteAnim),
    ("acro_pop_wheelie_move_left",0x8e,Terminal::PauseSpriteAnim),
    ("acro_pop_wheelie_move_right",0x8f,Terminal::PauseSpriteAnim),
    ("acro_wheelie_move_down",0x90,Terminal::PauseSpriteAnim),
    ("acro_wheelie_move_up",0x91,Terminal::PauseSpriteAnim),
    ("acro_wheelie_move_left",0x92,Terminal::PauseSpriteAnim),
    ("acro_wheelie_move_right",0x93,Terminal::PauseSpriteAnim),
    ("spin_down",0x94,Terminal::PauseSpriteAnim),
    ("spin_up",0x95,Terminal::PauseSpriteAnim),
    ("spin_left",0x96,Terminal::PauseSpriteAnim),
    ("spin_right",0x97,Terminal::PauseSpriteAnim),
    ("raise_hand_and_stop",0x98,Terminal::Unsupported),
    ("raise_hand_and_jump",0x99,Terminal::Unsupported),
    ("raise_hand_and_swim",0x9a,Terminal::Unsupported),
    ("walk_slowest_down",0x9b,Terminal::PauseSpriteAnim),
    ("walk_slowest_up",0x9c,Terminal::PauseSpriteAnim),
    ("walk_slowest_left",0x9d,Terminal::PauseSpriteAnim),
    ("walk_slowest_right",0x9e,Terminal::PauseSpriteAnim),
    ("shake_head_or_walk_in_place",0x9f,Terminal::Unsupported),
    ("glide_down",0xa0,Terminal::Finish),
    ("glide_up",0xa1,Terminal::Finish),
    ("glide_left",0xa2,Terminal::Finish),
    ("glide_right",0xa3,Terminal::Finish),
    ("fly_up",0xa4,Terminal::Unsupported),
    ("fly_down",0xa5,Terminal::Unsupported),
    ("jump_special_with_effect_down",0xa6,Terminal::PauseSpriteAnim),
    ("jump_special_with_effect_up",0xa7,Terminal::PauseSpriteAnim),
    ("jump_special_with_effect_left",0xa8,Terminal::PauseSpriteAnim),
    ("jump_special_with_effect_right",0xa9,Terminal::PauseSpriteAnim),
    ("step_end",0xfe,Terminal::Finish),
];

#[cfg(test)]
#[path="../../../../assets/recreation-navel-rock/drafts/avatar-action-leaves-next-001/data_avatar_action_leaves_original_001.rs"]
mod data_avatar_action_leaves_original_001;
