//! Original PP command leaf. Caller owns actual attackcanceler/script/controller
//! scheduling. No global move-name guess, timer, or parallel PP storage lives here.
pub(super) const NO_PP:u32=1<<11;
pub(super) const NO_ATTACK_STRING:u32=1<<9;
#[derive(Clone,Copy,Debug,Default)]
pub(super) struct Battler {pub pressure:bool,pub side:u8}
#[derive(Clone,Copy,Debug)]
pub(super) struct Request<'a> {
    pub battlers:&'a [Battler],pub attacker:usize,pub target:usize,pub move_target:u8,
    pub slot:u8,pub pp:u8,pub permanent:bool,pub ignore_pressure:bool,
    pub hit_marker:u32,pub controller_exec:u32,pub not_first_strike:bool,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct Result {
    pub pp:u8,pub marker:u32,pub not_first_strike:bool,
    pub write_party:bool,pub advanced:bool,pub pressure_count:u8,
}
pub(super) fn command(input:Request<'_>)->Result {
    let mut result=Result{pp:input.pp,marker:input.hit_marker,not_first_strike:input.not_first_strike,
        write_party:false,advanced:false,pressure_count:0};
    // Original first test; a busy command does not consume NO_PP or script PC.
    if input.controller_exec!=0{return result;}
    assert!(input.attacker<input.battlers.len()&&input.target<input.battlers.len()&&input.slot<4);
    if !input.ignore_pressure {
        result.pressure_count=match input.move_target {
            0x20=>input.battlers.iter().enumerate().filter(|(i,b)|*i!=input.attacker&&b.pressure).count()as u8,
            8|0x40=>input.battlers.iter().filter(|b|b.side!=input.battlers[input.attacker].side&&b.pressure).count()as u8,
            _=>u8::from(input.attacker!=input.target&&input.battlers[input.target].pressure),
        };
    }
    if input.hit_marker&(NO_PP|NO_ATTACK_STRING)==0&&input.pp!=0 {
        result.pp=input.pp.saturating_sub(1+result.pressure_count);
        result.not_first_strike=true;result.write_party=input.permanent;
    }
    result.marker&=!NO_PP;result.advanced=true;result
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct PerishResult {pub pp:u8,pub write_party:bool,pub pressure_count:u8}
/// PressurePPLoseOnUsingPerishSong is a separate effect leaf, not the target
/// class of Cmd_ppreduce. It ignores both marker suppressions, SOUNDPROOF,
/// existing Perish status and HP, and looks up the PERISH_SONG slot itself.
pub(super) fn perish_pressure(battlers:&[Battler],attacker:usize,slot_present:bool,pp:u8,permanent:bool)->PerishResult {
    assert!(attacker<battlers.len());
    let count=battlers.iter().enumerate().filter(|(i,b)|*i!=attacker&&b.pressure).count()as u8;
    PerishResult {pp:if slot_present{pp.saturating_sub(count)}else{pp},
        write_party:slot_present&&count!=0&&permanent,pressure_count:count}
}

#[cfg(test)]
#[path="../../../../assets/recreation-battle-pp/drafts/shared-status-pp-next-001/core_original_tests.rs"]
mod original_control;
