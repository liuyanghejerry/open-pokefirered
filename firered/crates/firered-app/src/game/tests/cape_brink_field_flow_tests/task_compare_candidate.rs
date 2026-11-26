//! UNREGISTERED. Register as a child of cape_brink_field_flow_tests only after
//! Root implements observation-schema.json's read-only cfg(test) export.
//! The four courses use the frozen physical Game drivers, never a C-fed state.
use super::*;
use std::io::{BufRead, Read, Write};
use std::process::{Command, Stdio};

#[path = "task_compare_candidate/runner_support.rs"]
mod runner_support;

fn stream_seed(full: bool, duplicate: bool) -> Value {
    // Independent fixture/native constants, not any observed Game after-state.
    json!({"event":"init", "species":6, "tutor":16, "initial_result":1,
        "party_slot":0, "moves":if full {[53,163,108,184]} else if duplicate {[53,307,0,0]} else {[53,0,0,0]},
        "pp":if full {[1,2,3,4]} else if duplicate {[1,2,0,0]} else {[1,0,0,0]},
        "pp_bonus":158, "compatibility":if duplicate {2} else {0}})
}

fn stream_payload_compare(actual: &Value, expected: &Value) -> Result<(), String> {
    for key in ["result", "mon", "party_slot", "tutor_var"] {
        if actual[key] != expected[key] {
            return Err(format!(
                "{key}: actual={} expected={}",
                actual[key], expected[key]
            ));
        }
    }
    // The portable host knows move_name before native TryTutor sets learnMove.
    // Compare once the independently running original C has initialized it.
    if expected["move"].as_u64().unwrap_or(0) > 0 {
        for key in ["move", "method"] {
            if actual[key] != expected[key] {
                return Err(format!(
                    "{key}: actual={} expected={}",
                    actual[key], expected[key]
                ));
            }
        }
    }
    Ok(())
}

fn stream_callback_compare(actual: &Value, prior: &Value, expected: &Value) -> Result<(), String> {
    let invoked = actual["task"]["invoked"] == true;
    let got = if invoked {
        &actual["task"]["after"]
    } else {
        &actual["after"]
    };
    stream_payload_compare(got, expected)?;
    if invoked {
        // Product pre-state is comparison-only: it never enters a C request.
        stream_payload_compare(&actual["task"]["before"], prior)?;
        if actual["task"]["before"]["task"] != expected["task_before"] {
            return Err("persistent native pre-task differs".into());
        }
        if got["outcome"] != expected["outcome"] {
            return Err("original close outcome differs".into());
        }
        // Original C changes to Task_ClosePartyMenuAndSetCB2. The portable
        // host returns CloseParty to its parent and retains the lesson enum.
        // Only that declared close boundary is projected, not ordinary tasks.
        if expected["outcome"] == "continue" && got["task"] != expected["task_after"] {
            return Err("native post-task differs".into());
        }
        if expected["yes_no_open"] == true && got["yes_no"]["cursor"] != expected["yes_no_cursor"] {
            return Err("independent native YESNO cursor differs".into());
        }
    } else {
        // Loaded original TryTutor/ReturnSummary explicitly no-op during fade.
        // No blanket permission for a parent gate to omit other native tasks.
        if actual["before"]["input"]["fade_active"] != true
            || actual["task"]["skip_reason"] != "fade"
            || !matches!(
                expected["task_before"].as_str(),
                Some("TryTutorSelectedMon" | "Task_ReturnToPartyMenuWhileLearningMove")
            )
            || expected["task_before"] != expected["task_after"]
            || expected["outcome"] != "continue"
        {
            return Err("loaded original task was omitted without a native fade-noop".into());
        }
        if got["task"] != expected["task_after"] {
            return Err("fade-noop changed lesson task".into());
        }
    }
    Ok(())
}

fn stream_course(name: &str, g: &FireRedGame, seed: Value, required: &[(&str, usize)]) {
    let directory = runner_support::audit_course(name);
    let observations = g.field_tutor_task_observations();
    // Preserve the entire actual Game course before any replay/assertion.
    std::fs::write(
        directory.join("actual.json"),
        serde_json::to_vec_pretty(observations).unwrap(),
    )
    .unwrap();
    assert!(!observations.is_empty(), "no actual observation export");
    for pair in observations.windows(2) {
        assert_eq!(
            pair[1]["seq"].as_u64(),
            pair[0]["seq"].as_u64().map(|n| n + 1),
            "all actual owner callbacks must survive including skipped invocations"
        );
    }
    assert_eq!(
        observations.last().unwrap()["after"]["owner_retired"],
        true,
        "final owner-retirement callback must be retained on Game"
    );
    let oracle = runner_support::selected_oracle();
    std::fs::write(
        directory.join("oracle.json"),
        serde_json::to_vec_pretty(&oracle.provenance).unwrap(),
    )
    .unwrap();
    let binary = &oracle.binary;
    let mut child = Command::new(binary)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("actual native-C oracle launch");
    let mut input = child.stdin.take().unwrap();
    let mut output = std::io::BufReader::new(child.stdout.take().unwrap());
    let mut stderr = child.stderr.take().unwrap();
    let mut raw_in = std::fs::File::create_new(directory.join("stdin.raw.jsonl")).unwrap();
    let mut raw_out = std::fs::File::create_new(directory.join("stdout.raw.jsonl")).unwrap();
    let mut requests = Vec::<Value>::new();
    let mut responses = Vec::<Value>::new();
    let mut failures = Vec::<Value>::new();
    let mut callbacks = 0usize;
    let mut invocations = std::collections::BTreeMap::<String, usize>::new();
    let protocol = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut send = |request: Value| -> Value {
            let line = format!("{request}\n");
            raw_in.write_all(line.as_bytes()).unwrap();
            raw_in.flush().unwrap();
            requests.push(request.clone());
            input.write_all(line.as_bytes()).unwrap();
            input.flush().unwrap();
            let mut line = String::new();
            let count = output.read_line(&mut line).unwrap();
            raw_out.write_all(line.as_bytes()).unwrap();
            raw_out.flush().unwrap();
            assert_ne!(count, 0, "original C EOF before response to {request}");
            let response: Value =
                serde_json::from_str(&line).expect("strict native C JSON response");
            responses.push(response.clone());
            assert_eq!(
                response["ok"], true,
                "original C rejected input: {response}"
            );
            response
        };
        let mut expected = send(seed);
        let mut loaded = false;
        for actual in observations {
            let before = &actual["before"];
            if expected["phase"] == "loader"
                && before["scene"] == "Party"
                && before["loader_complete"] == true
            {
                expected = send(json!({"event":"party_loader_complete"}));
                loaded = true;
            }
            if expected["phase"] == "active" {
                assert_eq!(
                    before["scene"], "Party",
                    "actual scene left before original close"
                );
                let invoked = actual["task"]["invoked"] == true;
                let leaf = if invoked {
                    &actual["task"]["before"]["input"]
                } else {
                    &before["input"]
                };
                // Explicit allowlist: no actual task/RESULT/cursor/Mon/method or
                // replacement slot is ever transmitted with a callback.
                let response = send(json!({"event":"callback","seq":actual["seq"],
                    "new_keys":leaf["new_keys"],"held_keys":leaf["held_keys"],
                    "repeated_keys":leaf["repeated_keys"],"button_mode":leaf["button_mode"],
                    "fade_active":leaf["fade_active"],"printer_active":leaf["printer_active"],
                    "fanfare_active":leaf["fanfare_active"]}));
                callbacks += 1;
                if invoked {
                    let task = actual["task"]["before"]["task"].as_str().unwrap();
                    *invocations.entry(task.to_owned()).or_default() += 1;
                }
                if let Err(error) = stream_callback_compare(actual, &expected, &response) {
                    failures.push(json!({"seq":actual["seq"],"error":error,"actual":actual,
                        "prior_expected":expected,"expected":response}));
                }
                expected = response;
            } else if expected["phase"] == "caller" {
                expected = send(json!({"event":"query"}));
                if actual["task"]["invoked"] == true {
                    failures.push(json!({"seq":actual["seq"],"error":"residual lesson invoked after original close", "actual":actual}));
                }
                // Summary is a declared external service. Its 8005 selection
                // latch can precede its final answer; compare that var again
                // after explicit summary_return, within resumed lesson leaves.
                for key in ["result", "mon", "party_slot"] {
                    if actual["after"][key] != expected[key] {
                        failures.push(json!({"seq":actual["seq"],"error":format!("caller boundary mutated {key}"),
                            "actual":actual["after"][key],"expected":expected[key]}));
                    }
                }
            } else {
                assert_eq!(
                    actual["task"]["invoked"], false,
                    "task ran before C loader completion"
                );
            }
            let answer = &actual["after"]["summary_return"];
            if answer["delivered"] == true {
                assert_eq!(expected["phase"], "caller");
                assert_eq!(expected["outcome"], "close_summary");
                let index = answer["index"]
                    .as_u64()
                    .expect("native Summary return index");
                assert!(index <= 4);
                expected = send(json!({"event":"summary_return","index":index}));
            }
        }
        assert!(loaded && callbacks >= 8, "refuse empty/unarmed replay");
        assert_eq!(expected["phase"], "caller");
        assert_eq!(expected["outcome"], "close_field");
        send(json!({"event":"finish"}));
        drop(send);
        for &(task, minimum) in required {
            assert!(
                invocations.get(task).copied().unwrap_or(0) >= minimum,
                "actual native task {task} needs >= {minimum} calls, got {invocations:?}"
            );
            assert!(
                responses
                    .iter()
                    .filter(|row| row["event"] == "callback" && row["task_before"] == task)
                    .count()
                    >= minimum,
                "independent C task coverage incomplete: {task}"
            );
        }
    }));
    drop(input);
    // Runner stderr is bounded to one protocol error; it has no verbose logs.
    // The Root outer actual command must impose its recorded process deadline.
    let status = child.wait().unwrap();
    let mut errors = String::new();
    stderr.read_to_string(&mut errors).unwrap();
    std::fs::write(directory.join("stderr.log"), errors).unwrap();
    std::fs::write(
        directory.join("requests.json"),
        serde_json::to_vec_pretty(&requests).unwrap(),
    )
    .unwrap();
    std::fs::write(
        directory.join("responses.json"),
        serde_json::to_vec_pretty(&responses).unwrap(),
    )
    .unwrap();
    std::fs::write(directory.join("result.json"),serde_json::to_vec_pretty(&json!({
        "actual_exit_code":status.code(),"actual_wait":true,"protocol_completed":protocol.is_ok(),
        "observations":observations.len(),"callbacks":callbacks,"actual_invocations":invocations,
        "failures":failures,"scope":"persistent original Tutor task leaf; native loader/Summary/fieldreturn external"})).unwrap()).unwrap();
    std::fs::write(
        directory.join("failures.json"),
        serde_json::to_vec_pretty(&failures).unwrap(),
    )
    .unwrap();
    if let Err(payload) = protocol {
        std::panic::resume_unwind(payload);
    }
    assert!(status.success(), "actual native C process exit {status}");
    let first_seq = failures.first().map(|row| &row["seq"]);
    let first_key = failures
        .first()
        .and_then(|row| row["error"].as_str())
        .and_then(|error| error.split(':').next())
        .unwrap_or("none");
    assert!(
        failures.is_empty(),
        "actual Game/C divergence: count={} first_seq={} key={} audit={}",
        failures.len(),
        first_seq.map_or(String::from("none"), ToString::to_string),
        first_key,
        directory.display()
    );
}

#[test]
fn tutor_stream_actual_free_slot_held_then_fresh_key() {
    let mut g = fixture(vec![mon("CHARIZARD", 255, &["FLAMETHROWER"])]);
    let before = payload(&g);
    enter(&mut g, &before);
    learned_after_real_loader(&mut g, &before);
    step(&mut g, &[GbButton::A]);
    for _ in 0..2400 {
        if host(&g)["task"] == FANFARE && !g.sfx.fanfare_task_active() {
            break;
        }
        step(&mut g, &[GbButton::A]);
    }
    assert_eq!(host(&g)["task"], FANFARE);
    assert!(!g.sfx.fanfare_task_active());
    for _ in 0..8 {
        step(&mut g, &[GbButton::A]);
    }
    assert_eq!(
        g.vars.get("VAR_RESULT"),
        0,
        "held A cannot complete original fresh-key gate"
    );
    idle(&mut g);
    step(&mut g, &[GbButton::A]);
    finish(&mut g);
    expect_payload(&g, &free_payload(&before, 0, "BLAST_BURN"));
    stream_course(
        "free",
        &g,
        stream_seed(false, false),
        &[("TryTutorSelectedMon", 1), (LEARNED, 2), (FANFARE, 9)],
    );
}

#[test]
fn tutor_stream_actual_slot_two_replacement() {
    let mut g = full_fixture();
    let before = payload(&g);
    enter(&mut g, &before);
    summary(&mut g);
    summary_down(&mut g);
    summary_down(&mut g);
    tap(&mut g, GbButton::A);
    drive(&mut g, "actual forgot printer", |g| {
        host(g)["task"] == FORGOT
    });
    learned(&mut g);
    close_success(&mut g);
    expect_payload(&g, &taught_payload(&before, 0, 2, "BLAST_BURN", 5));
    stream_course(
        "replace-slot2",
        &g,
        stream_seed(true, false),
        &[
            ("TryTutorSelectedMon", 1),
            (REPLACE, 1),
            ("Task_ShowSummaryScreenToForgetMove", 1),
            ("Task_ReturnToPartyMenuWhileLearningMove", 1),
            (FORGOT, 2),
            (LEARNED, 1),
            (FANFARE, 1),
        ],
    );
}

#[test]
fn tutor_stream_actual_summary_cancel_stop_no_b() {
    let mut g = full_fixture();
    let before = payload(&g);
    enter(&mut g, &before);
    for by_b in [false, true] {
        summary(&mut g);
        stop_after_summary(&mut g, false);
        if by_b {
            tap(&mut g, GbButton::B);
        } else {
            no(&mut g);
        }
        question(&mut g, REPLACE);
    }
    no(&mut g);
    question(&mut g, STOP);
    tap(&mut g, GbButton::A);
    finish(&mut g);
    expect_payload(&g, &before);
    stream_course(
        "cancel-loops",
        &g,
        stream_seed(true, false),
        &[
            ("TryTutorSelectedMon", 1),
            (REPLACE, 3),
            ("Task_ShowSummaryScreenToForgetMove", 2),
            ("Task_ReturnToPartyMenuWhileLearningMove", 2),
            (STOP, 3),
            ("Task_ClosePartyMenuAfterText", 1),
        ],
    );
}

#[test]
fn tutor_stream_actual_duplicate_failure() {
    let mut g = fixture(vec![mon("CHARIZARD", 255, &["FLAMETHROWER", "BLAST_BURN"])]);
    let before = payload(&g);
    enter(&mut g, &before);
    drive(&mut g, "actual duplicate native printer", |g| {
        native_contains(g, "AERO already knows\nBLAST BURN.")
    });
    finish(&mut g);
    expect_payload(&g, &before);
    stream_course(
        "duplicate",
        &g,
        stream_seed(false, true),
        &[
            ("TryTutorSelectedMon", 1),
            ("Task_ClosePartyMenuAfterText", 2),
        ],
    );
}
