//! Original primary ScriptContext ownership at the compiled/RAM boundary.
//! pret/pokefirered 037335f4c725d7c9aecdac87066f2002b4bd7e14:
//! script.c ScriptPush/Pop/Call/Return:142-179 (19 return positions);
//! scrcmd.c callstd:221-228, returnram:256-260, endram:262-267,
//! trywondercardscript:275-284. The RAM return address is independent of
//! the ordinary mixed-address call stack; EndRam clears only the RAM bank.
//! Admission is the host's explicit refusal boundary for unsafe programs,
//! rather than an assertion that original ScriptPush faults on overflow.
use super::*;
use firered_data::mystery_gift_native::{MysteryGiftSave876, Wc3Receipt};
use firered_data::ram_script_native::RamScript1004;

const AURORA: &[u8; 1420] = include_bytes!("../../../assets/recreation-mystery-gift/native/aurora-eng-us.wc3");
const ROOT: &str = "CableClub_EventScript_MysteryGiftMan";
const BASE: u32 = 0x0800_0000;

fn game() -> FireRedGame {
    let mut game = FireRedGame::new("PalletTown").unwrap();
    let mut gift = MysteryGiftSave876::cleared();
    let mut ram = RamScript1004::cleared();
    assert!(Wc3Receipt::parse(AURORA).unwrap().receive(&mut gift, &mut ram));
    game.mystery_gift = Some(gift);
    game.ram_script = Some(ram);
    game
}

fn script_run(frames: Vec<(String, usize)>) -> ScriptRun {
    ScriptRun {
        ram: RamExecution::default(), engine: ScriptEngine::Native,
        label: ROOT.into(), owner: None, frames, last_trainer: None,
        text_pointer: None, wait: ScriptWait::None, delay: 0,
    }
}

fn install(game: &mut FireRedGame, script: &[u8]) {
    game.ram_script.as_mut().unwrap().init_no_object_event(script);
    assert!(game.saved_wonder_card_valid(), "valid real card header and fresh native RAM CRC");
}

fn nested_standard_script(depth: usize) -> Vec<u8> {
    let mut code = vec![0xb8]; // setvaddress BASE at byte 0
    code.extend(BASE.to_le_bytes());
    // If executed, the same Std_ObtainItem path would award an AuroraTicket.
    code.extend([0x1a, 0x00, 0x80, 0x73, 0x01]);
    code.extend([0x1a, 0x01, 0x80, 0x01, 0x00]);
    for level in 0..depth {
        code.push(0xba);
        code.extend((BASE + 15 + 6 * (level as u32 + 1)).to_le_bytes());
        code.push(if level == 0 { 0x02 } else { 0x03 });
    }
    code.extend([0x09, 0x00, 0x03]); // callstd 0; return through the raw chain
    code
}

#[test]
fn sixteen_raw_calls_are_rejected_before_the_standard_can_partially_award() {
    // 16 raw return positions + CallStd + three nested standard calls =20.
    // additem precedes those nested calls, so rejection must happen at entry.
    let mut game = game();
    install(&mut game, &nested_standard_script(16));
    let vars = game.vars.clone();
    let flags = game.flags.native_snapshot();
    let story = game.story_flags.clone();
    let bag = game.bag.clone();
    let ram = game.ram_script.clone();
    let mut run = script_run(vec![(ROOT.into(), 3)]);

    assert!(matches!(game.enter_saved_wonder_card(&mut run), ScriptFlow::Done));

    assert!(game.native_script.error.is_some(), "admission reports the unsafe combined depth");
    assert!(!run.ram.active);
    assert_eq!(game.vars, vars);
    assert_eq!(game.flags.native_snapshot(), flags);
    assert_eq!(game.story_flags, story);
    assert_eq!(game.bag, bag);
    assert_eq!(game.ram_script, ram, "refusal does not discard or repair the valid bank");
}

#[test]
fn fifteen_raw_calls_fit_the_original_nineteen_position_stack_with_standard_zero() {
    let mut game = game();
    install(&mut game, &nested_standard_script(15));
    let mut run = script_run(vec![(ROOT.into(), 3)]);

    assert!(matches!(game.enter_saved_wonder_card(&mut run), ScriptFlow::Continue));

    assert!(game.native_script.error.is_none());
    assert!(run.ram.active);
    assert_eq!(run.ram.pc, Some(0));
    assert_eq!(game.bag.count("AURORA_TICKET"), 0, "admission itself never executes an award");
}

#[test]
fn actual_aurora_card_counts_the_existing_compiled_caller_depth_before_mutation() {
    let mut game = game();
    let vars = game.vars.clone();
    let flags = game.flags.native_snapshot();
    let story = game.story_flags.clone();
    let bag = game.bag.clone();
    let gift = game.mystery_gift.clone();
    let ram = game.ram_script.clone();
    // Sixteen ordinary compiled return addresses plus one active caller.
    let frames = (0..17).map(|i| (format!("Compiled{i}"), i)).collect();
    let mut run = script_run(frames);

    assert!(matches!(game.enter_saved_wonder_card(&mut run), ScriptFlow::Done));

    assert!(game.native_script.error.is_some());
    assert!(!run.ram.active);
    assert_eq!(game.vars, vars);
    assert_eq!(game.flags.native_snapshot(), flags);
    assert_eq!(game.story_flags, story);
    assert_eq!(game.bag, bag);
    assert_eq!(game.mystery_gift, gift);
    assert_eq!(game.ram_script, ram);
}

fn mixed_bank() -> Vec<u8> {
    let mut code = vec![0xb8];
    code.extend(BASE.to_le_bytes());
    code.push(0xba); code.extend((BASE + 11).to_le_bytes());
    code.extend([0x0d, 0x0c]); // return to EndRam at10; subroutine ReturnRam at11
    code
}

#[test]
fn returnram_preserves_raw_and_compiled_return_order_then_endram_stops_primary() {
    let mut game = game();
    install(&mut game, &mixed_bank());
    let gift = game.mystery_gift.clone();
    let mut run = script_run(vec![("Caller".to_string(), 7)]);
    assert!(matches!(game.enter_saved_wonder_card(&mut run), ScriptFlow::Continue));
    for _ in 0..3 { assert!(matches!(game.step_ram_script(&mut run), ScriptFlow::Continue)); }
    assert_eq!(run.frames, [("Caller".to_string(), 7)]);
    assert!(run.ram.pc.is_none());
    assert_eq!(run.ram.stack.len(), 1, "ReturnRam jumps without popping the raw VCall return");

    run.call_compiled("NestedCompiled".to_string()).unwrap();
    assert_eq!(run.ram.stack.len(), 2);
    assert!(matches!(run.script_return(), ScriptFlow::Continue));
    assert_eq!(run.frames, [("Caller".to_string(), 7)]);
    assert!(matches!(run.script_return(), ScriptFlow::Continue));
    assert_eq!(run.ram.pc, Some(10), "compiled return next pops the older raw address");
    assert!(run.frames.is_empty());
    assert!(matches!(run.ram.return_address.as_ref(), Some(Address::Compiled(label,7)) if label=="Caller"));

    assert!(matches!(game.step_ram_script(&mut run), ScriptFlow::Done));
    assert_eq!(game.ram_script.as_ref().unwrap(), &RamScript1004::cleared());
    assert_eq!(game.mystery_gift, gift, "EndRam does not discard the Wonder Card");
}

#[test]
fn ordinary_ram_return_uses_the_normal_parent_not_the_independent_ram_return_address() {
    let mut game = game();
    install(&mut game, &[0x03]);
    let bank = game.ram_script.clone();
    let mut run = script_run(vec![("Outer".to_string(), 4), ("Caller".to_string(), 7)]);
    assert!(matches!(game.enter_saved_wonder_card(&mut run), ScriptFlow::Continue));

    assert!(matches!(game.step_ram_script(&mut run), ScriptFlow::Continue));

    assert_eq!(run.frames, [("Outer".to_string(), 4)]);
    assert!(run.ram.pc.is_none());
    assert!(run.ram.stack.is_empty());
    assert!(matches!(run.ram.return_address.as_ref(), Some(Address::Compiled(label,7)) if label=="Caller"));
    assert_eq!(game.ram_script, bank);
}

#[test]
fn returnram_is_a_repeatable_jump_that_leaves_the_normal_parent_on_the_stack() {
    let mut game = game();
    install(&mut game, &[0x0c]);
    let bank = game.ram_script.clone();
    let mut run = script_run(vec![("Outer".to_string(), 4), ("Caller".to_string(), 7)]);
    assert!(matches!(game.enter_saved_wonder_card(&mut run), ScriptFlow::Continue));
    for _ in 0..2 {
        assert!(matches!(game.step_ram_script(&mut run), ScriptFlow::Continue));
        assert_eq!(run.frames, [("Caller".to_string(), 7)]);
        assert_eq!(run.ram.stack.len(), 1);
        run.jump_address(Address::Ram(0));
    }
    assert_eq!(game.ram_script, bank);
    // Return from compiled code still reaches the original ordinary parent.
    run.jump_address(Address::Compiled("Caller".to_string(),7));
    assert!(matches!(run.script_return(), ScriptFlow::Continue));
    assert_eq!(run.frames, [("Outer".to_string(),4)]);
}

#[test]
fn nested_trywondercardscript_does_not_reset_an_already_active_primary_stack() {
    let mut game = game();
    install(&mut game, &mixed_bank());
    let mut run = script_run(vec![("Caller".to_string(),7)]);
    assert!(matches!(game.enter_saved_wonder_card(&mut run), ScriptFlow::Continue));
    for _ in 0..3 { assert!(matches!(game.step_ram_script(&mut run), ScriptFlow::Continue)); }
    assert!(matches!(run.ram.stack.as_slice(), [Address::Ram(10)]));

    assert!(matches!(game.enter_saved_wonder_card(&mut run), ScriptFlow::Continue));

    assert_eq!(run.ram.pc, Some(0));
    assert!(matches!(run.ram.stack.as_slice(), [Address::Ram(10)]), "CF is a jump, never a stack reset");
}

#[test]
fn end_and_endram_both_stop_primary_but_only_endram_clears_the_bank() {
    for opcode in [0x02, 0x0d] {
        let mut game = game();
        install(&mut game, &[opcode]);
        let bank = game.ram_script.clone();
        let gift = game.mystery_gift.clone();
        let mut run = script_run(vec![("Outer".to_string(),4),("Caller".to_string(),7)]);
        assert!(matches!(game.enter_saved_wonder_card(&mut run), ScriptFlow::Continue));

        assert!(matches!(game.step_ram_script(&mut run), ScriptFlow::Done));

        assert_eq!(run.ram.stack.len(), 1, "stopping is not an ordinary return");
        assert!(matches!(run.ram.return_address.as_ref(), Some(Address::Compiled(label,7)) if label=="Caller"));
        assert_eq!(game.mystery_gift, gift);
        if opcode==0x0d {assert_eq!(game.ram_script.as_ref().unwrap(), &RamScript1004::cleared());}
        else {assert_eq!(game.ram_script, bank);}
    }
}
