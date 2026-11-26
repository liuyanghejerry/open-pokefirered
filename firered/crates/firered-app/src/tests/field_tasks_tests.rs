use super::*;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;

const ORIGINAL: &str = include_str!("../../../../../assets/recreation-navel-rock/oracle/wing-task-original-001/oracle.c");
const FUNCTIONS: &[&str] = &[
    include_str!("../../../../../assets/recreation-navel-rock/oracle/wing-task-original-001/original/ResetTasks.c"),
    include_str!("../../../../../assets/recreation-navel-rock/oracle/wing-task-original-001/original/CreateTask.c"),
    include_str!("../../../../../assets/recreation-navel-rock/oracle/wing-task-original-001/original/InsertTask.c"),
    include_str!("../../../../../assets/recreation-navel-rock/oracle/wing-task-original-001/original/DestroyTask.c"),
    include_str!("../../../../../assets/recreation-navel-rock/oracle/wing-task-original-001/original/RunTasks.c"),
    include_str!("../../../../../assets/recreation-navel-rock/oracle/wing-task-original-001/original/FindFirstActiveTask.c"),
    include_str!("../../../../../assets/recreation-navel-rock/oracle/wing-task-original-001/original/TaskDummy.c"),
    include_str!("../../../../../assets/recreation-navel-rock/oracle/wing-task-original-001/original/LoopWingFlapSound.c"),
    include_str!("../../../../../assets/recreation-navel-rock/oracle/wing-task-original-001/original/Task_WingFlapSound.c"),
];

#[derive(Clone, Copy, Default)]
enum FunctionId {
    #[default]
    Dummy,
    Wing,
    Marker,
}

struct Trace {
    case: &'static str,
    frame: u32,
    phase: u32,
    sounds: u32,
    events: u32,
    vars: [u16; 2],
    rows: Vec<Value>,
}

impl Trace {
    fn sound(&mut self) {
        self.sounds += 1;
        self.rows.push(
            json!({"case":self.case,"frame":self.frame,"phase":self.phase,
            "event":"SE","sequence":self.events,"id":150}),
        );
        self.events += 1;
    }

    fn start(&mut self, pool: &mut TaskPool<FunctionId>) {
        pool.create(FunctionId::Wing, 8);
        self.sound();
    }

    fn snapshot(&mut self, pool: &TaskPool<FunctionId>) {
        let tasks: Vec<Value> = pool
            .slots
            .iter()
            .enumerate()
            .map(|(id, t)| {
                let kind = match t.function {
                    FunctionId::Dummy => "dummy",
                    FunctionId::Wing => "wing",
                    FunctionId::Marker => "marker",
                };
                json!({"id":id,"active":u8::from(t.active),"kind":kind,
                "priority":t.priority,"prev":t.prev,"next":t.next,"data":t.data})
            })
            .collect();
        self.rows.push(
            json!({"case":self.case,"frame":self.frame,"phase":self.phase,
            "event":"state","vars":self.vars,"sounds":self.sounds,"tasks":tasks}),
        );
    }

    fn run(&mut self, pool: &mut TaskPool<FunctionId>) {
        pool.run(|pool, id| match pool.slots[id as usize].function {
            FunctionId::Dummy => {}
            FunctionId::Wing => {
                if pool.wing_callback(id, self.vars[0], self.vars[1]).is_some() {
                    self.sound();
                }
            }
            FunctionId::Marker => {
                self.rows.push(
                    json!({"case":self.case,"frame":self.frame,"phase":self.phase,
                    "event":"marker","sequence":self.events,"id":id,
                    "priority":pool.slots[id as usize].priority}),
                );
                self.events += 1;
                let data = &mut pool.slots[id as usize].data;
                if data[5] == 3 && data[6] == 0 && self.frame == 2 {
                    data[6] = 1;
                    self.start(pool);
                }
            }
        });
    }
}

fn rust_trace() -> Vec<Value> {
    let cases = [
        ("canonical_5x3", 5, 3, 20, 0),
        ("one_1x0", 1, 0, 4, 0),
        ("zero_count", 0, 1, 64, 0),
        ("zero_delay", 5, 0, 64, 0),
        ("max_count", 65535, 1, 64, 0),
        ("max_delay", 5, 65535, 64, 0),
        ("live_delay_up", 5, 3, 30, 1),
        ("live_delay_down_missed", 5, 3, 30, 2),
        ("live_count", 8, 2, 12, 3),
        ("priority_owners", 4, 2, 12, 4),
        ("spawn_from_early_task", 4, 2, 12, 5),
        ("spawn_from_late_task", 4, 2, 12, 6),
        ("full_pool", 4, 2, 12, 7),
        ("reset_tasks", 8, 3, 12, 8),
        ("duplicate_tasks", 5, 3, 18, 9),
        ("signed_delay_wrap", 2, 0, 4, 10),
        ("signed_count_wrap", 0, 1, 4, 11),
    ];
    let mut rows = Vec::new();
    for (case, count, delay, frames, mode) in cases {
        let mut t = Trace {
            case,
            frame: 0,
            phase: 0,
            sounds: 0,
            events: 0,
            vars: [count, delay],
            rows: Vec::new(),
        };
        let mut pool = TaskPool::default();
        if mode == 4 {
            for priority in [80, 50, 8, 0] {
                pool.create(FunctionId::Marker, priority);
            }
        }
        if mode == 5 || mode == 6 {
            let id = pool.create(FunctionId::Marker, if mode == 5 { 0 } else { 80 });
            pool.slots[id as usize].data[5] = 3;
        }
        if mode == 7 {
            for _ in 0..16 {
                pool.create(FunctionId::Dummy, 80);
            }
        }
        if mode != 5 && mode != 6 {
            t.start(&mut pool);
        }
        if mode == 10 {
            pool.slots[0].data[1] = -2;
        }
        if mode == 11 {
            pool.slots[0].data[0] = -2;
        }
        t.snapshot(&pool);
        for frame in 1..=frames {
            t.frame = frame;
            t.phase = 0;
            if mode == 1 && frame == 2 {
                t.vars[1] = 5;
            }
            if mode == 2 && frame == 2 {
                t.vars[1] = 1;
            }
            if mode == 3 && frame == 5 {
                t.vars[0] = 3;
            }
            if mode == 8 && frame == 5 {
                pool.reset();
            }
            if mode == 9 && frame == 3 {
                t.start(&mut pool);
            }
            t.phase = 1;
            t.run(&mut pool);
            t.snapshot(&pool);
        }
        rows.extend(t.rows);
    }
    rows
}

fn run_child(directory: &Path, label: &str, command: &mut Command) -> std::process::Output {
    let argv = format!("{command:?}");
    let child = command.spawn().expect("start original C command");
    let pid = child.id();
    let output = child.wait_with_output().expect("wait for actual C child");
    std::fs::write(directory.join(format!("{label}.stdout")), &output.stdout).unwrap();
    std::fs::write(directory.join(format!("{label}.stderr")), &output.stderr).unwrap();
    std::fs::write(
        directory.join(format!("{label}.json")),
        serde_json::to_vec_pretty(&json!({
            "command":argv,"pid":pid,"actual_child_wait":true,"exit_code":output.status.code(),
            "success":output.status.success(),
        }))
        .unwrap(),
    )
    .unwrap();
    assert!(
        output.status.success(),
        "original C {label} failed; inspect {}",
        directory.display()
    );
    output
}

#[test]
fn field_task_callbacks_match_original_c_all_slots_and_live_variables() {
    for function in FUNCTIONS {
        assert!(
            ORIGINAL.contains(function),
            "oracle must retain original function body"
        );
    }
    let directory = std::env::var_os("FIRERED_WING_TASK_AUDIT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!(
                "firered-wing-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ))
        });
    std::fs::create_dir(&directory).expect("new, isolated original C audit directory");
    let source = directory.join("oracle.c");
    let binary = directory.join("oracle");
    std::fs::write(&source, ORIGINAL).unwrap();
    let mut compile = Command::new("cc");
    compile
        .args([
            "-std=c99",
            "-O0",
            "-Wall",
            "-Wextra",
            "-Wno-unused-parameter",
        ])
        .arg(&source)
        .arg("-o")
        .arg(&binary)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    run_child(&directory, "compile", &mut compile);
    let mut command = Command::new(&binary);
    command
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let output = run_child(&directory, "original", &mut command);
    let expected: Vec<Value> = std::str::from_utf8(&output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let actual = rust_trace();
    std::fs::write(
        directory.join("rust.json"),
        serde_json::to_vec(&actual).unwrap(),
    )
    .unwrap();
    let first_difference = expected.iter().zip(&actual).position(|(e, a)| e != a);
    let result = json!({"expected_rows":expected.len(),"actual_rows":actual.len(),
        "first_difference":first_difference,"equal":expected==actual,
        "scope":"original 16-slot task-list state, sounds/order and controlled live variables; not all Game task owners or device audio"});
    std::fs::write(
        directory.join("comparison.json"),
        serde_json::to_vec_pretty(&result).unwrap(),
    )
    .unwrap();
    assert_eq!(expected.len(), 703, "qualified original C trace row count");
    assert!(
        expected == actual,
        "original C task comparison differs at {first_difference:?}; inspect {}",
        directory.display()
    );
}

#[test]
fn field_task_production_wrapper_uses_current_variables_and_full_pool_sound() {
    let mut tasks = FieldTasks::default();
    assert_eq!(tasks.loop_wing_flap_sound(), 150);
    assert!(tasks.tick(5, 3).is_empty());
    assert!(tasks.tick(5, 5).is_empty());
    assert!(tasks.tick(5, 5).is_empty());
    assert!(tasks.tick(5, 5).is_empty());
    assert_eq!(tasks.tick(5, 5), [150]);
    tasks.reset();
    assert_eq!(tasks.active_count(), 0);
    for _ in 0..16 {
        assert_eq!(tasks.loop_wing_flap_sound(), 150);
    }
    assert_eq!(tasks.active_count(), 16);
    assert_eq!(tasks.loop_wing_flap_sound(), 150);
    assert_eq!(tasks.active_count(), 16);
    assert_eq!(tasks.tick(2, 1), vec![150; 16]);
    assert_eq!(tasks.active_count(), 0);
}
