use super::*;

struct Trace {
    screen: Screen,
    tasks: FieldTasks,
    grid: [[u16; 3]; 3],
    enables: u32,
    sounds: u32,
    last_sound: u32,
    redraws: u32,
    hash: u64,
}

impl Trace {
    fn new() -> Self {
        Self {
            screen: Screen::default(), tasks: FieldTasks::default(),
            grid: std::array::from_fn(|y| std::array::from_fn(|x| (((y*3+x+1) as u16) << 12) | 0x123)),
            enables: 0, sounds: 0, last_sound: 0, redraws: 0, hash: 14695981039346656037,
        }
    }
    fn start(&mut self, kind: u64, vars: [u16; 4]) {
        if kind == 0 {
            self.screen.shake(&mut self.tasks, ScriptEngine::Legacy, vars);
            self.last_sound = u32::from(firered_data::sfx::SE_M_STRENGTH);
        } else {
            self.screen.elevator(&mut self.tasks, ScriptEngine::Legacy, vars[1], vars[2]);
            self.last_sound = u32::from(firered_data::sfx::SE_ELEVATOR);
        }
        self.sounds += 1;
    }
    fn run_tasks(&mut self) {
        let mut id = self.tasks.pool.first_active();
        if usize::from(id) == CAPACITY { return; }
        loop {
            match self.screen.callback(&mut self.tasks, id) {
                Some(Effect::Complete { caller, elevator }) => {
                    assert_eq!(caller, ScriptEngine::Legacy);
                    self.enables += 1;
                    if elevator { self.sounds += 1; self.last_sound = u32::from(firered_data::sfx::SE_DING_DONG); }
                }
                Some(Effect::Window(rows)) => {
                    self.redraws += 1;
                    for (y, row) in rows.into_iter().enumerate() {
                        for cell in &mut self.grid[y] { *cell = (*cell & 0xf000) | row; }
                    }
                }
                None => {}
            }
            id = self.tasks.pool.slots[usize::from(id)].next;
            if id == crate::field_tasks::TAIL { break; }
        }
    }
    fn snapshot(&mut self) {
        let mut words = vec![self.screen.pan.0 as u32, self.screen.pan.1 as u32,
            self.enables, self.sounds, self.last_sound, self.redraws];
        words.extend(self.grid.iter().flatten().map(|&v| u32::from(v)));
        for t in &self.tasks.pool.slots {
            words.extend([u32::from(t.active), match t.function {
                Function::ScreenShake => 1, Function::ElevatorShake => 2, Function::ElevatorWindow => 3, _ => 0,
            }, u32::from(t.priority), u32::from(t.prev), u32::from(t.next)]);
            words.extend(t.data.map(|v| v as u32));
        }
        for byte in words.into_iter().flat_map(u32::to_le_bytes) {
            self.hash = (self.hash ^ u64::from(byte)).wrapping_mul(1099511628211);
        }
    }
}

#[test]
fn field_shake_matches_original_c_tasks_camera_tiles_and_sound_trace() {
    let original: serde_json::Value = serde_json::from_str(include_str!("original.json")).unwrap();
    for case in original["cases"].as_array().unwrap() {
        let vars: [u16; 4] = std::array::from_fn(|i| case["vars"][i].as_u64().unwrap() as u16);
        let kind = case["kind"].as_u64().unwrap();
        let mut trace = Trace::new();
        trace.start(kind, vars);
        trace.snapshot();
        for frame in 1..=case["frames"].as_u64().unwrap() {
            if frame == case["repeat"].as_u64().unwrap() {
                trace.start(kind, [vars[0], vars[2], vars[1], vars[3]]);
            }
            trace.run_tasks();
            trace.snapshot();
        }
        assert_eq!(format!("{:016x}", trace.hash), case["hash"].as_str().unwrap(), "{case}");
        assert_eq!(u64::from(trace.enables), case["enables"].as_u64().unwrap(), "{case}");
        assert_eq!(u64::from(trace.redraws), case["redraws"].as_u64().unwrap(), "{case}");
    }
}

#[test]
fn elevator_window_updates_the_real_map_without_changing_elevation_or_neighbours() {
    for (from, to, expected) in [(4, 5, [0x2e9,0x2f1,0x2f9]), (5, 4, [0x2ea,0x2f2,0x2fa])] {
        let mut game = FireRedGame::new("SilphCo_Elevator").unwrap();
        let before: Vec<_> = (0..3).flat_map(|y| (0..5).map(move |x| (x,y)))
            .map(|(x,y)| (x,y,game.map.block_at(x,y))).collect();
        game.vars.set("VAR_0x8005", from); game.vars.set("VAR_0x8006", to);
        game.begin_field_shake(ScriptEngine::Legacy, true);
        for _ in 0..6 { game.tick_native_field_tasks(); }
        for &(x,y,word) in &before { assert_eq!(game.map.block_at(x,y), word); }
        game.tick_native_field_tasks();
        for &(x,y,word) in &before {
            let want = if (1..=3).contains(&x) { (word&0xf000)|0xc00|expected[y as usize] } else { word };
            assert_eq!(game.map.block_at(x,y), want, "{from}->{to} ({x},{y})");
        }
        assert_eq!(game.field_shake.pan(), (0,1));
        for _ in 7..48 { game.tick_native_field_tasks(); }
        assert_eq!(game.field_shake.pan(), (0,0));
        assert!(!game.field_shake.active(&game.native_field_tasks));
        assert_eq!(game.sfx.recent().iter().filter(|e| e.name=="SE_ELEVATOR").count(), 1);
        assert_eq!(game.sfx.recent().iter().filter(|e| e.name=="SE_DING_DONG").count(), 1);
    }
}
