use super::*;

struct Host {
    printer: bool,
    fade: bool,
    fanfare: bool,
    a: bool,
    answer: i8,
    give: bool,
    slot: u8,
    result: u16,
    strings: [u16; 2],
    moves: [u16; 4],
    pp: [u16; 4],
    events: Vec<u16>,
}
impl Services for Host {
    fn printer_active(&self) -> bool {
        self.printer
    }
    fn fade_active(&self) -> bool {
        self.fade
    }
    fn fanfare_active(&self) -> bool {
        self.fanfare
    }
    fn new_a(&self) -> bool {
        self.a
    }
    fn summary_slot(&self) -> u8 {
        self.slot
    }
    fn yes_no(&mut self) -> i8 {
        self.events.push(4);
        self.answer
    }
    fn list_input(&mut self) -> Option<Choice> {
        None
    }
    fn give_move(&mut self) -> bool {
        self.events.push(5);
        self.give
    }
    fn effect(&mut self, effect: Effect) {
        match effect {
            Effect::FadeIn => self.events.push(1),
            Effect::FadeOut => self.events.push(2),
            Effect::SetupList { resume: false } | Effect::RefreshList => self.events.push(100),
            Effect::SetupList { resume: true } => {}
            Effect::YesNo => self.events.push(3),
            Effect::Print(text) => self.events.push(100 + text as u16),
            Effect::SelectMove(_) => unreachable!("separate original list oracle"),
            Effect::Result(value) => self.result = u16::from(value),
            Effect::Summary => self.events.extend([6, 7]),
            Effect::Field => self.events.extend([6, 8, 9]),
            Effect::Overwrite => {
                let slot = usize::from(self.slot);
                self.events.extend([10, 11, 12]);
                self.strings[1] = self.moves[slot];
                self.moves[slot] = 102;
                self.pp[slot] = 0;
                self.strings[0] = 102;
            }
            Effect::Fanfare => self.events.push(13),
            Effect::SelectSound => self.events.push(14),
        }
    }
}

#[test]
fn relearner_controller_gates_and_side_effect_order_match_original_c() {
    let fixtures: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/relearner_flow/states.json"
    ))
    .unwrap();
    for fixture in fixtures.as_array().unwrap() {
        let stage = fixture["stage"].as_u64().unwrap() as u8;
        let (mut hash, mut count) = (2166136261u32, 0u64);
        for printer in [false, true] {
            for fade in [false, true] {
                for fanfare in [false, true] {
                    for a in [false, true] {
                        for answer in -2..=1 {
                            for give in [false, true] {
                                for slot in [0, 3, 4] {
                                    let mut h = Host {
                                        printer,
                                        fade,
                                        fanfare,
                                        a,
                                        answer,
                                        give,
                                        slot,
                                        result: 85,
                                        strings: [255; 2],
                                        moves: [10, 11, 12, 13],
                                        pp: [0, 1, 2, 3],
                                        events: vec![],
                                    };
                                    let mut flow = Flow { stage };
                                    flow.step(&mut h);
                                    let values = [
                                        vec![
                                            u16::from(flow.stage),
                                            h.result,
                                            h.strings[0],
                                            h.strings[1],
                                        ],
                                        h.moves.to_vec(),
                                        h.pp.to_vec(),
                                        vec![h.events.len() as u16],
                                        h.events,
                                    ]
                                    .concat();
                                    for value in values {
                                        for byte in value.to_le_bytes() {
                                            hash = (hash ^ u32::from(byte)).wrapping_mul(16777619);
                                        }
                                    }
                                    count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(count, fixture["cases"].as_u64().unwrap());
        assert_eq!(
            format!("{hash:08x}"),
            fixture["fnv1a32"].as_str().unwrap(),
            "source state {stage}"
        );
    }
}
