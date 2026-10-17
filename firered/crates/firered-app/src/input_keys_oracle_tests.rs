//! SourceKeys parity against frozen, independently executed original C bodies.
//! These controlled states and physical traces do not prove transport, options
//! rendering, HELP content, or the global Game callback integration.

use super::{SourceFrame, SourceKeys};

const MATRIX: &str =
    include_str!("../../../../assets/recreation-input-platform/oracle/fixtures/matrix-hashes.csv");
const BOUNDARIES: &str =
    include_str!("../../../../assets/recreation-input-platform/oracle/fixtures/boundaries.csv");
const PROBES: &str =
    include_str!("../../../../assets/recreation-input-platform/oracle/fixtures/seeded-probes.csv");
const PHYSICAL: &str = include_str!(
    "../../../../assets/recreation-input-platform/oracle/fixtures/physical-traces.csv"
);
const HANDOFF: &str =
    include_str!("../../../../assets/recreation-input-platform/oracle/fixtures/mode-handoff.csv");
const INIT: &str =
    include_str!("../../../../assets/recreation-input-platform/oracle/fixtures/init-ownership.csv");
const FNV_OFFSET: u64 = 14_695_981_039_346_656_037;
const FNV_PRIME: u64 = 1_099_511_628_211;

fn columns<const N: usize>(line: &str) -> [&str; N] {
    let mut fields = line.split(',');
    let result = std::array::from_fn(|_| fields.next().expect("complete original CSV row"));
    assert!(fields.next().is_none(), "unexpected original CSV columns");
    result
}

fn numbers<const N: usize>(line: &str) -> [u16; N] {
    columns::<N>(line).map(|field| field.parse().expect("original u16 CSV field"))
}

fn data<'a>(fixture: &'a str, expected_header: &str) -> impl Iterator<Item = &'a str> {
    let mut lines = fixture.lines();
    assert_eq!(lines.next(), Some(expected_header));
    lines
}

fn stored(keys: &SourceKeys) -> [u16; 7] {
    [
        keys.held_raw,
        keys.new_raw,
        keys.held,
        keys.new_keys,
        keys.repeated,
        keys.counter,
        u16::from(keys.watched_pressed),
    ]
}

fn returned(frame: SourceFrame, keys: &SourceKeys) -> [u16; 7] {
    [
        frame.held_raw,
        frame.new_raw,
        frame.held,
        frame.new_keys,
        frame.repeated,
        keys.counter,
        u16::from(keys.watched_pressed),
    ]
}

fn assert_frame(keys: &SourceKeys, frame: SourceFrame, previous_held: u16, expected: [u16; 7]) {
    assert_eq!(frame.previous_held, previous_held);
    assert_eq!(returned(frame, keys), expected, "returned source channels");
    assert_eq!(stored(keys), expected, "stored source globals");
}

fn append_u16(mut hash: u64, value: u16) -> u64 {
    for byte in value.to_le_bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
    }
    hash
}

fn hash_frame(mut hash: u64, frame: SourceFrame, keys: &SourceKeys) -> u64 {
    for value in returned(frame, keys) {
        hash = append_u16(hash, value);
    }
    hash
}

fn seed(fields: [u16; 9]) -> SourceKeys {
    assert!(fields[0] < 3);
    assert!(fields[1] < 1024 && fields[2] < 1024 && fields[3] < 1024);
    assert!(fields[8] <= 1);
    SourceKeys {
        held_raw: fields[2],
        held: fields[3],
        // ReadKeys overwrites all three channels before any branch. Their
        // incoming values are intentionally irrelevant controlled state.
        new_raw: 0xffff,
        new_keys: 0xa5a5,
        repeated: 0x5a5a,
        counter: fields[4],
        start_delay: fields[5],
        continue_delay: fields[6],
        watched_mask: fields[7],
        watched_pressed: fields[8] != 0,
    }
}

#[test]
fn all_ten_key_transitions_and_mode_pairs_match_original_c() {
    let header = "prev_mode,mode,prev_raw,prev_held,counter_in,start_delay,continue_delay,watch_mask,watch_in,cases,fnv64";
    let counters = [1, 5, 0];
    let mut rows = 0;
    let mut cases = 0_u64;
    let mut coverage = [[[0_u32; 3]; 3]; 3];
    for line in data(MATRIX, header) {
        let fields = columns::<11>(line);
        let values: [u16; 10] = std::array::from_fn(|i| fields[i].parse().unwrap());
        let before = usize::from(values[0]);
        let mode = usize::from(values[1]);
        let previous = values[2];
        assert!(before < 3 && mode < 3 && previous < 1024);
        let boundary = counters
            .iter()
            .position(|&counter| counter == values[4])
            .expect("all original repeat counter boundaries");
        // Exact ordering proves every previous mask occurs once for each
        // mode pair and boundary, rather than checking only a total count.
        assert_eq!(
            rows,
            ((before * 3 + mode) * 3 + boundary) * 1024 + usize::from(previous)
        );
        assert_eq!(&values[5..10], &[40, 5, 1023, 0, 1024]);
        let mut prior = SourceKeys::default();
        prior.read_raw(previous, before as u8);
        assert_eq!(prior.held, values[3], "original previous remapped held");
        let template = seed([
            mode as u16,
            0,
            previous,
            values[3],
            values[4],
            values[5],
            values[6],
            values[7],
            values[8],
        ]);
        let mut actual = FNV_OFFSET;
        for physical in 0..1024_u16 {
            let mut keys = template;
            let frame = keys.read_raw(physical, mode as u8);
            assert_eq!(frame.previous_held, values[3]);
            actual = hash_frame(actual, frame, &keys);
        }
        let expected = u64::from_str_radix(fields[10], 16).unwrap();
        assert_eq!(
            actual, expected,
            "original C row {rows}: previous mode {before}, mode {mode}, physical previous {previous}, counter {}",
            values[4]
        );
        coverage[before][mode][boundary] += 1;
        cases += u64::from(values[9]);
        rows += 1;
    }
    assert_eq!(coverage, [[[1024; 3]; 3]; 3]);
    assert_eq!(rows, 27_648);
    assert_eq!(cases, 28_311_552);
}

const SEEDED_HEADER: &str = "mode,physical,prev_raw,prev_held,counter_in,start_delay,continue_delay,watch_mask,watch_in,held_raw,new_raw,held,new,repeated,counter,watched";

#[test]
fn all_masks_and_repeat_boundaries_match_original_c() {
    let counters = [0, 1, 2, 5, 40, 65535];
    let starts = [40, 20, 16];
    let mut rows = 0;
    let mut coverage = [[[0_u32; 6]; 3]; 3];
    for line in data(BOUNDARIES, SEEDED_HEADER) {
        let fields = numbers::<16>(line);
        let mode = usize::from(fields[0]);
        let delay = starts.iter().position(|&start| start == fields[5]).unwrap();
        let boundary = counters
            .iter()
            .position(|&counter| counter == fields[4])
            .unwrap();
        assert!(mode < 3 && fields[1] < 1024);
        assert_eq!(fields[1], fields[2]);
        assert_eq!(&fields[6..9], &[5, 1, 0]);
        assert_eq!(
            rows,
            (((mode * 3 + delay) * 1024 + usize::from(fields[1])) * 6) + boundary
        );
        let mut keys = seed(fields[..9].try_into().unwrap());
        let frame = keys.read_raw(fields[1], fields[0] as u8);
        assert_frame(&keys, frame, fields[3], fields[9..].try_into().unwrap());
        coverage[mode][delay][boundary] += 1;
        rows += 1;
    }
    assert_eq!(coverage, [[[1024; 6]; 3]; 3]);
    assert_eq!(rows, 55_296);
}

#[test]
fn sticky_watched_keys_and_zero_continue_delay_match_original_c() {
    let masks = [0, 1, 512, 513, 256, 768, 64, 576];
    let counters = [0, 1, 2];
    let continues = [0, 1, 5];
    let mut rows = 0;
    let mut coverage = [[[0_u32; 2]; 3]; 3];
    for line in data(PROBES, SEEDED_HEADER) {
        let fields = numbers::<16>(line);
        let mode = usize::from(fields[0]);
        let prior = masks.iter().position(|&mask| mask == fields[2]).unwrap();
        let current = masks.iter().position(|&mask| mask == fields[1]).unwrap();
        let counter = counters
            .iter()
            .position(|&counter| counter == fields[4])
            .unwrap();
        let cont = continues
            .iter()
            .position(|&delay| delay == fields[6])
            .unwrap();
        let watched = usize::from(fields[8]);
        assert!(mode < 3 && watched < 2);
        assert_eq!(fields[5], 40);
        assert_eq!(fields[7], 513);
        assert_eq!(
            rows,
            (((((mode * 8 + prior) * 8 + current) * 3 + counter) * 3 + cont) * 2) + watched
        );
        let mut keys = seed(fields[..9].try_into().unwrap());
        let frame = keys.read_raw(fields[1], fields[0] as u8);
        assert_frame(&keys, frame, fields[3], fields[9..].try_into().unwrap());
        coverage[mode][cont][watched] += 1;
        rows += 1;
    }
    assert_eq!(coverage, [[[192; 2]; 3]; 3]);
    assert_eq!(rows, 3_456);
}

#[test]
fn continuous_physical_input_and_both_la_edges_match_original_c() {
    let header = "scenario,frame,mode,physical,start_delay,continue_delay,held_raw,new_raw,held,new,repeated,counter,watched";
    let starts = [40, 20, 16];
    let mut keys = SourceKeys::default();
    let mut rows = 0;
    let mut a_while_l = 0;
    let mut l_while_a = 0;
    for line in data(PHYSICAL, header) {
        let fields = numbers::<13>(line);
        let scenario = usize::from(fields[0]);
        let frame_number = usize::from(fields[1]);
        assert_eq!(rows, scenario * 96 + frame_number);
        assert_eq!(usize::from(fields[2]), scenario / 24);
        assert_eq!(fields[4], starts[(scenario / 8) % 3]);
        assert_eq!(fields[5], 5);
        if frame_number == 0 {
            keys = SourceKeys {
                start_delay: fields[4],
                continue_delay: fields[5],
                watched_mask: 1,
                ..SourceKeys::default()
            };
        }
        let prior_raw = keys.held_raw;
        let prior_held = keys.held;
        let frame = keys.read_raw(fields[3], fields[2] as u8);
        assert_frame(&keys, frame, prior_held, fields[6..].try_into().unwrap());
        if fields[2] == 2 && prior_raw == 512 && fields[3] == 513 {
            assert_eq!(frame.previous_held, frame.held);
            assert_eq!(frame.new_raw, 1);
            assert_eq!(frame.new_keys, 1);
            a_while_l += 1;
        }
        if fields[2] == 2 && prior_raw == 1 && fields[3] == 513 {
            assert_eq!(frame.new_raw, 512);
            assert_eq!(frame.new_keys, 513);
            assert_eq!(frame.repeated, 512);
            l_while_a += 1;
        }
        rows += 1;
    }
    assert_eq!(rows, 6_912);
    assert_eq!(a_while_l, 24);
    assert_eq!(l_while_a, 24);
}

#[test]
fn continuous_mode_handoffs_preserve_history_until_next_read_keys() {
    let header = "scenario,frame,phase,read_mode,saved_mode,physical,start_delay,continue_delay,held_raw,new_raw,held,new,repeated,counter,watched";
    let starts = [40, 20, 16];
    let mut keys = SourceKeys::default();
    let mut active_mode = 0;
    let mut current_scenario = None;
    let mut frames = 0;
    let mut commits = 0;
    let mut scenarios = 0;
    let mut rows = 0;
    let mut all_commits = 0;
    for line in data(HANDOFF, header) {
        let fields = columns::<15>(line);
        let scenario: usize = fields[0].parse().unwrap();
        let frame_number: usize = fields[1].parse().unwrap();
        let phase = fields[2];
        let values: [u16; 12] = std::array::from_fn(|i| fields[i + 3].parse().unwrap());
        assert!(scenario < 108);
        assert_eq!(values[3], starts[(scenario / 4) % 3]);
        assert_eq!(values[4], 5);
        if current_scenario != Some(scenario) {
            if current_scenario.is_some() {
                assert_eq!(frames, 96);
                assert_eq!(commits, 1);
            }
            assert_eq!(scenario, scenarios);
            assert_eq!(phase, "read");
            assert_eq!(frame_number, 0);
            active_mode = (scenario / 36) as u8;
            keys = SourceKeys {
                start_delay: values[3],
                continue_delay: values[4],
                watched_mask: 1,
                ..SourceKeys::default()
            };
            current_scenario = Some(scenario);
            frames = 0;
            commits = 0;
            scenarios += 1;
        }
        let expected = values[5..].try_into().unwrap();
        match phase {
            "read" => {
                assert_eq!(frame_number, frames);
                assert_eq!(values[0], u16::from(active_mode));
                assert_eq!(values[1], u16::from(active_mode));
                let prior_held = keys.held;
                let frame = keys.read_raw(values[2], active_mode);
                assert_frame(&keys, frame, prior_held, expected);
                frames += 1;
            }
            "commit" => {
                assert_eq!(frame_number, 24);
                assert_eq!(frames, 25);
                assert_eq!(commits, 0);
                assert_eq!(values[0], u16::from(active_mode));
                assert_eq!(values[1], ((scenario / 12) % 3) as u16);
                // This tests the key model's lifetime only. The real option
                // commit is covered by separate original option task tests.
                active_mode = values[1] as u8;
                assert_eq!(
                    stored(&keys),
                    expected,
                    "commit leaves input globals intact"
                );
                commits += 1;
                all_commits += 1;
            }
            _ => panic!("unknown original handoff phase {phase}"),
        }
        rows += 1;
    }
    assert_eq!(frames, 96);
    assert_eq!(commits, 1);
    assert_eq!(scenarios, 108);
    assert_eq!(all_commits, 108);
    assert_eq!(rows, 10_476);
}

fn init_state(fields: [&str; 11]) -> SourceKeys {
    let values: [u16; 10] = std::array::from_fn(|i| fields[i + 1].parse().unwrap());
    assert!(values[9] <= 1);
    SourceKeys {
        start_delay: values[0],
        continue_delay: values[1],
        held_raw: values[2],
        new_raw: values[3],
        held: values[4],
        new_keys: values[5],
        repeated: values[6],
        counter: values[7],
        watched_mask: values[8],
        watched_pressed: values[9] != 0,
    }
}

#[test]
fn init_keys_preserves_original_counter_and_watched_ownership() {
    let header = "phase,start_delay,continue_delay,held_raw,new_raw,held,new,repeated,counter,watch_mask,watched";
    let mut rows = data(INIT, header);
    let before = columns::<11>(rows.next().unwrap());
    let after = columns::<11>(rows.next().unwrap());
    assert_eq!(before[0], "before");
    assert_eq!(after[0], "after");
    assert!(rows.next().is_none());
    let mut keys = init_state(before);
    assert_ne!(keys.counter, 0);
    assert_ne!(keys.watched_mask, 0);
    assert!(keys.watched_pressed);
    keys.init_keys();
    assert_eq!(keys, init_state(after));
    // Cold construction additionally receives the original zero-initialized
    // gMain storage, which is separate from InitKeys' ownership contract.
    let cold = SourceKeys::default();
    assert_eq!(stored(&cold), [0; 7]);
    assert_eq!(cold.watched_mask, 0);
    assert_eq!(cold.start_delay, keys.start_delay);
    assert_eq!(cold.continue_delay, keys.continue_delay);
}
