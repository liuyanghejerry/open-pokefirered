use super::*;
use crate::movement::{Dir,Instruction,Speed};
#[test]
fn original_avatar_raw_action_identity_and_timing_are_preserved() {
    for (offset,dir,name) in [(0,Dir::Down,"down"),(1,Dir::Up,"up"),(2,Dir::Left,"left"),(3,Dir::Right,"right")] {
        let slow=Action::from_id(0x41+offset).unwrap();
        assert_eq!(slow.id,0x41+offset);assert_eq!(slow.instruction,Instruction::PlayerRunSlow(dir));
        assert_eq!(slow.instruction.frames(),11);
        assert_eq!(Action::parse(&format!("player_run_{name}_slow")).unwrap(),slow);
        let fast=Action::from_id(0x3d+offset).unwrap();assert_eq!(fast.instruction,Instruction::PlayerRun(dir));
        assert_eq!(fast.instruction.frames(),8);assert_ne!(fast,slow);
        let current=Action::from_id(0x31+offset).unwrap();assert_eq!(current.id,0x31+offset);
        assert_eq!(current.instruction,Instruction::Walk{dir,speed:Speed::Fast2});
        assert_eq!(current.instruction.frames(),6);
    }
    assert_eq!(Action::from_id(4).unwrap().id,4,"FACE_FAST retains its original byte despite sharing a facing value");
    assert!(Action::from_id(0xff).is_err());
}
