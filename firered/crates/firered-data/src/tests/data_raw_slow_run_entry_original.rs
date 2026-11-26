use super::*;
#[test]
fn raw_slow_run_names_retain_ids_and_execute_original_step0_directions() {
    use crate::movement::{Instruction,Dir};
    use crate::movement_native::{Action,compile_instructions};
    for (raw,name,symbolic,executed) in [
        (0x41,"player_run_down_slow",Dir::Down,Dir::Down),
        (0x42,"player_run_up_slow",Dir::Up,Dir::Up),
        (0x43,"player_run_left_slow",Dir::Left,Dir::Left),
        (0x44,"player_run_right_slow",Dir::Right,Dir::Down),
    ] {
        let action=Action::from_id(raw).unwrap();
        assert_eq!(Action::parse(name).unwrap(),action);
        assert_eq!(action.instruction,Instruction::PlayerRunSlow(symbolic));
        assert_eq!(action.execution_instruction(),Instruction::PlayerRunSlow(executed));
        let typed=compile_instructions(&[Instruction::PlayerRunSlow(symbolic)]).unwrap();
        assert_eq!(typed.len(),1);assert_eq!(typed[0].id,raw);
        assert_eq!(typed[0].execution_instruction(),Instruction::PlayerRunSlow(executed));
    }
    // This correction does not remap canonical bytes, FaceFast aliases, or
    // the ordinary RUN_RIGHT action; only the known original0x44 entry differs.
    for raw in [0,3,4,7,0x10,0x13,0x3d,0x40] {
        let action=Action::from_id(raw).unwrap();assert_eq!(action.execution_instruction(),action.instruction);
    }
}
