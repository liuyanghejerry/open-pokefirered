//! Read-only test observations. No setters, advancement or production hooks.
use super::*;
use serde_json::{json, Value};

fn input(game: &FireRedGame, state: &TutorState, res: &Resources, input: &InputState) -> Value {
    json!({"new_keys":input.pressed_mask(),"held_keys":input.raw_current(),
        "repeated_keys":super::super::repeated_keys(),"button_mode":game.button_mode,
        "fade_active":res.fade_active(),"printer_active":state.printer_active(),
        "fanfare_active":game.sfx.fanfare_task_active()})
}

fn move_id(game: &FireRedGame, name: &str) -> u16 {
    if name.is_empty() || name == "NONE" {
        return 0;
    }
    game.pokedex
        .all_moves()
        .position(|m| m.name == name)
        .unwrap_or_else(|| panic!("unmapped original tutor observation move {name}")) as u16
}

fn state(game: &FireRedGame, tutor: &TutorState) -> Value {
    let mon = game.party.get(usize::from(tutor.slot)).map(|mon| {
        let moves: [u16; 4] =
            std::array::from_fn(|i| mon.moves.get(i).map_or(0, |m| move_id(game, &m.0)));
        let pp: [u8; 4] = std::array::from_fn(|i| mon.moves.get(i).map_or(0, |m| m.1));
        let pp_bonus = mon
            .pp_ups
            .iter()
            .enumerate()
            .fold(0u8, |bits, (i, n)| bits | ((n & 3) << (i * 2)));
        json!({"species":game.pokedex.native_species_id(mon.species_data()).unwrap_or(0),
            "moves":moves,"pp":pp,"pp_bonus":pp_bonus})
    });
    json!({"task":tutor.task.name(),"result":game.vars.get("VAR_RESULT"),
        "tutor_var":game.vars.get("VAR_0x8005"),"var8006":game.vars.get("VAR_0x8006"),
        "var8007":game.vars.get("VAR_0x8007"),"party_slot":tutor.slot,
        "move":move_id(game,&tutor.move_name),"method":if tutor.tm_item.is_some(){1}else{2},"mon":mon})
}

pub(super) fn task_before(
    game: &FireRedGame,
    tutor: &TutorState,
    res: &Resources,
    keys: &InputState,
) -> Value {
    let mut result = state(game, tutor);
    result["input"] = input(game, tutor, res, keys);
    result
}

pub(super) fn task_after(
    game: &FireRedGame,
    tutor: &TutorState,
    before: Value,
    action: &Action,
) -> Value {
    let mut after = state(game, tutor);
    after["outcome"] = json!(if matches!(action, Action::CloseParty) {
        if tutor.close_for_summary {
            "close_summary"
        } else {
            "close_field"
        }
    } else {
        "continue"
    });
    after["yes_no"] = json!({"cursor":tutor.yesno_cursor,"visible":tutor.yesno_visible.is_some(),
        "pending":tutor.yesno_queued.is_some()});
    json!({"invoked":true,"skip_reason":null,"before":before,"after":after})
}

pub(super) fn callback_before(
    game: &FireRedGame,
    host: &mut FieldTutorHost,
    keys: &InputState,
) -> Value {
    host.state.task_observation = None;
    host.summary_return_event = None;
    json!({"scene":format!("{:?}",host.scene),"owner_callback":format!("{:?}",host.owner.callback),
        "owner_task":format!("{:?}",host.owner.task),
        "loader_complete":host.scene == Scene::Party && host.resources.initialized && host.owner.callback == Callback::RunParty,
        "input":input(game,&host.state,&host.resources,keys)})
}

pub(super) fn callback_after(
    game: &FireRedGame,
    host: &FieldTutorHost,
    before: Value,
    retired: bool,
) -> Value {
    let mut after = state(game, &host.state);
    after["scene"] = json!(format!("{:?}", host.scene));
    after["owner_callback"] = json!(format!("{:?}", host.owner.callback));
    after["owner_task"] = json!(format!("{:?}", host.owner.task));
    after["owner_retired"] = json!(retired);
    after["summary_return"] =
        json!({"delivered":host.summary_return_event.is_some(),"index":host.summary_return_event});
    let skipped = match before["scene"].as_str() {
        Some("Summary" | "SummaryReturn") => "summary",
        Some("FieldReturn") => "fieldreturn",
        _ if host.state.error.is_some() || host.resources.error.is_some() => "error",
        _ if before["owner_callback"] == "InitParty" || before["loader_complete"] == false => {
            "loader"
        }
        _ if before["input"]["fade_active"] == true => "fade",
        _ => "parent_close",
    };
    let task = host.state.task_observation.clone().unwrap_or_else(
        || json!({"invoked":false,"skip_reason":skipped,"before":null,"after":null}),
    );
    json!({"seq":game.field_tutor_task_trace.len()+1,"host_callback":host.callbacks,
        "before":before,"task":task,"after":after})
}

impl FireRedGame {
    pub(crate) fn field_tutor_task_observations(&self) -> &[Value] {
        &self.field_tutor_task_trace
    }
}
