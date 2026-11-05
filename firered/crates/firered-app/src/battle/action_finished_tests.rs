use super::*;
use std::{
    collections::VecDeque,
    fs::File,
    io::{BufRead, BufReader},
};

/// These are owner/service admission tests, not a substitute for Battle's
/// real queued damage/faint/EXP/lesson/replacement integration tests.
#[derive(Default)]
struct Host {
    busy: bool,
    children: VecDeque<&'static str>,
    current_child: Option<&'static str>,
    started: Vec<&'static str>,
    try_calls: usize,
    finish_calls: Vec<(usize, Terminal)>,
    receipt: Value,
    issue_controller_on_done: bool,
}

impl Host {
    fn acknowledge_child(&mut self, expected: &str) {
        assert_eq!(self.current_child.take(), Some(expected));
        self.busy = false;
    }
}

impl Services for Host {
    fn script_or_controller_busy(&self) -> bool {
        self.busy
    }
    fn try_finish(&mut self) -> TryFinish {
        self.try_calls += 1;
        assert!(self.current_child.is_none());
        if let Some(child) = self.children.pop_front() {
            self.started.push(child);
            self.current_child = Some(child);
            self.busy = true;
            TryFinish::Busy
        } else {
            if std::mem::take(&mut self.issue_controller_on_done) {
                self.busy = true;
            }
            TryFinish::Done
        }
    }
    fn action_finished(&mut self, attacker: usize, terminal: Terminal) -> Value {
        assert!(!self.busy || terminal == Terminal::Outcome);
        self.finish_calls.push((attacker, terminal));
        if self.receipt.is_null() {
            json!({})
        } else {
            self.receipt.clone()
        }
    }
}

#[test]
fn an_outcome_overrides_the_script_and_finishes_each_slot_without_controller_waits() {
    let mut owner = Owner::default();
    let mut host = Host {
        busy: true,
        ..Host::default()
    };
    owner.begin(0, Kind::Item);
    owner.actor(0);
    owner.finish_outcome(0, &mut host);
    assert_eq!(owner.completed(), 1);
    assert!(owner.pending().is_none());
    assert_eq!(owner.projection()["last"]["kind"], "Item");
    owner.finish_outcome(1, &mut host);
    assert_eq!(owner.completed(), 2);
    assert_eq!(owner.projection()["last"]["scheduled_actor"], 1);
    assert_eq!(owner.projection()["last"]["native_attacker"], 0);
    assert_eq!(owner.projection()["last"]["kind"], "ForcedFinished");
    assert_eq!(
        host.finish_calls,
        [(0, Terminal::Outcome), (0, Terminal::Outcome)]
    );
    assert_eq!(host.try_calls, 0);
}

#[test]
fn a_moveend_or_nested_return_does_not_complete_a_selected_ticket() {
    let mut owner = Owner::default();
    let mut host = Host::default();
    owner.begin(0, Kind::Move);
    owner.actor(0);
    let serial = owner.pending().unwrap().serial;
    // A called command and two native interception handoffs remain inside
    // this selected script. None has executed end/end2.
    for actual in [0, 1, 0, 1] {
        owner.actor(actual);
        assert!(!owner.poll(&mut host));
        assert_eq!(owner.pending().unwrap().serial, serial);
    }
    assert_eq!(host.try_calls, 0);
    assert!(host.finish_calls.is_empty());
    owner.script_end(Terminal::End);
    assert!(owner.poll(&mut host));
    assert_eq!(host.finish_calls, [(1, Terminal::End)]);
    assert_eq!(owner.completed(), 1);
    assert_eq!(owner.projection()["last"]["scheduled_actor"], 0);
    assert_eq!(owner.projection()["last"]["native_attacker"], 1);
    for _ in 0..3 {
        assert!(owner.poll(&mut host));
    }
    assert_eq!(host.finish_calls.len(), 1);
}

#[test]
fn end_and_end2_wait_real_children_and_do_not_skip_a_lesson_or_replacement() {
    for terminal in [Terminal::End, Terminal::End2] {
        let mut owner = Owner::default();
        let mut host = Host {
            busy: true,
            children: [
                "GiveExp",
                "MoveLesson",
                "RequiredReplacement",
                "EntryAbility",
            ]
            .into_iter()
            .collect(),
            ..Host::default()
        };
        owner.begin(1, Kind::Move);
        owner.actor(1);
        owner.script_end(terminal);
        assert!(!owner.poll(&mut host), "move controller has not ACKed");
        assert_eq!(host.try_calls, 0);
        host.busy = false;
        for child in [
            "GiveExp",
            "MoveLesson",
            "RequiredReplacement",
            "EntryAbility",
        ] {
            assert!(!owner.poll(&mut host));
            assert_eq!(owner.pending().unwrap().stage, Stage::TryFinish);
            let calls = host.try_calls;
            assert!(!owner.poll(&mut host), "{child} has not returned");
            assert_eq!(host.try_calls, calls, "do not redispatch an owned child");
            assert!(host.finish_calls.is_empty());
            host.acknowledge_child(child);
        }
        assert!(owner.poll(&mut host));
        assert_eq!(
            host.started,
            [
                "GiveExp",
                "MoveLesson",
                "RequiredReplacement",
                "EntryAbility"
            ]
        );
        assert_eq!(host.finish_calls, [(1, terminal)]);
    }
}

#[test]
fn try_finish_done_is_not_reentered_while_its_final_controller_is_pending() {
    let mut owner = Owner::default();
    let mut host = Host {
        issue_controller_on_done: true,
        ..Host::default()
    };
    owner.begin(0, Kind::Switch);
    owner.actor(0);
    owner.script_end(Terminal::End2);
    assert!(!owner.poll(&mut host));
    assert_eq!(owner.pending().unwrap().stage, Stage::Ready);
    assert_eq!(host.try_calls, 1);
    assert!(!owner.poll(&mut host));
    host.busy = false;
    assert!(owner.poll(&mut host));
    assert_eq!(host.try_calls, 1);
    assert_eq!(host.finish_calls, [(0, Terminal::End2)]);
}

#[test]
fn a_pursuit_later_try_finish_slot_keeps_actual_attacker_without_a_use_move() {
    let mut owner = Owner::default();
    let mut host = Host::default();
    owner.actor(0); // Switch returned with its actual attacker restored.
    owner.begin(1, Kind::TryFinish);
    owner.script_end(Terminal::TryFinish);
    assert!(owner.poll(&mut host));
    assert_eq!(host.try_calls, 1);
    assert_eq!(host.finish_calls, [(0, Terminal::TryFinish)]);
    assert_eq!(owner.projection()["last"]["scheduled_actor"], 1);
    assert_eq!(owner.projection()["last"]["kind"], "TryFinish");
}

#[test]
fn non_script_terminals_do_not_execute_try_finish_or_assign_scheduled_attacker() {
    for (kind, terminal) in [
        (Kind::Item, Terminal::FinishAction),
        (Kind::Run, Terminal::Outcome),
        (Kind::NothingIsFainted, Terminal::NothingIsFainted),
        (Kind::ForcedFinished, Terminal::ForcedFinished),
    ] {
        let mut owner = Owner::default();
        let mut host = Host {
            busy: true,
            ..Host::default()
        };
        owner.actor(1);
        owner.begin(0, kind);
        owner.script_end(terminal);
        assert!(!owner.poll(&mut host));
        host.busy = false;
        assert!(owner.poll(&mut host));
        assert_eq!(host.try_calls, 0);
        assert_eq!(host.finish_calls, [(1, terminal)]);
        assert_eq!(owner.projection()["last"]["scheduled_actor"], 0);
    }
}

#[test]
fn each_selected_kind_has_one_monotonic_completion_and_preserves_service_snapshot() {
    let mut owner = Owner::default();
    let mut host = Host {
        receipt: json!({"before":{"chosen":"PRESENT","slot":2},
        "after":{"chosen":"PRESENT","slot":2},"serial":900,"native_attacker":900}),
        ..Host::default()
    };
    for (index, kind) in [Kind::Move, Kind::Switch, Kind::Item, Kind::Run]
        .into_iter()
        .enumerate()
    {
        owner.begin(index % 2, kind);
        owner.actor(index % 2);
        owner.script_end(Terminal::FinishAction);
        assert!(owner.poll(&mut host));
        let projection = owner.projection();
        assert!(projection["pending"].is_null());
        assert_eq!(projection["completed"], (index + 1) as u64);
        assert_eq!(projection["last"]["serial"], (index + 1) as u64);
        assert_eq!(projection["last"]["native_attacker"], index % 2);
        assert_eq!(projection["last"]["before"], host.receipt["before"]);
        assert_eq!(projection["last"]["after"], host.receipt["after"]);
    }
    assert_eq!(host.finish_calls.len(), 4);
}

fn original_row(kind: &str) -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/recreation-battle-pp/action-finished-native/trace-strict.jsonl"
    );
    for line in BufReader::new(File::open(path).unwrap()).lines() {
        let row: Value = serde_json::from_str(&line.unwrap()).unwrap();
        if row["kind"] == kind
            && row["actor"] == 1
            && row["initial_turn"] == 0
            && row["suite"] == "action-all-marker-bits"
        {
            return row;
        }
    }
    panic!("missing literal C row {kind}");
}

#[test]
fn original_c_receipts_route_full_vs_absent_cleanup_to_actual_attacker() {
    // The frozen C fixture executes the original two full handlers. This test
    // proves routing and receipt preservation, not Battle service cleanup.
    for (original, terminal) in [
        ("ActionFinished", Terminal::FinishAction),
        ("NothingIsFainted", Terminal::NothingIsFainted),
    ] {
        let row = original_row(original);
        assert_eq!(row["before"]["attacker"], 1);
        assert_eq!(row["before"]["last_landed"][1], 65535);
        assert_eq!(
            row["after"]["last_landed"][1],
            if terminal == Terminal::NothingIsFainted {
                65535
            } else {
                0
            }
        );
        assert_eq!(row["after"]["chosen"], row["before"]["chosen"]);
        assert_eq!(
            row["after"]["physical_slot"],
            row["before"]["physical_slot"]
        );
        assert_eq!(row["after"]["last_by"], row["before"]["last_by"]);
        let mut owner = Owner::default();
        let mut host = Host {
            receipt: json!({"before":row["before"],"after":row["after"]}),
            ..Host::default()
        };
        owner.actor(1);
        owner.begin(
            0,
            if terminal == Terminal::NothingIsFainted {
                Kind::NothingIsFainted
            } else {
                Kind::Move
            },
        );
        owner.script_end(terminal);
        assert!(owner.poll(&mut host));
        assert_eq!(host.finish_calls, [(1, terminal)]);
        assert_eq!(owner.projection()["last"]["after"], row["after"]);
    }
}

#[test]
#[should_panic(expected = "selected action is still pending")]
fn a_child_cannot_replace_its_selected_ticket() {
    let mut owner = Owner::default();
    owner.begin(0, Kind::Move);
    owner.begin(1, Kind::Move);
}

#[test]
#[should_panic(expected = "selected script already ended")]
fn a_nested_terminal_cannot_finish_the_selected_script_twice() {
    let mut owner = Owner::default();
    owner.begin(0, Kind::Move);
    owner.script_end(Terminal::End);
    owner.script_end(Terminal::End2);
}
