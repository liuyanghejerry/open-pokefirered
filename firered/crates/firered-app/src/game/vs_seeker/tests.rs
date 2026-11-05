use super::*;
fn word(hash: &mut u64, value: u32) {
    for byte in value.to_le_bytes() {
        *hash = (*hash ^ u64::from(byte)).wrapping_mul(1099511628211);
    }
}
#[test]
fn vs_seeker_gate_and_task_callbacks_match_original_c() {
    let data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../assets/vs_seeker_native/cases.json"
    ))
    .unwrap();
    for c in data["gates"].as_array().unwrap() {
        assert_eq!(
            u8::from(map_allowed(
                c["type_name"].as_str().unwrap(),
                c["map_name"].as_str().unwrap()
            )),
            c["expected"][0].as_u64().unwrap() as u8,
            "{c}"
        );
    }
    for (case, c) in data["flows"].as_array().unwrap().iter().enumerate() {
        let n = |key: &str| c[key].as_u64().unwrap() as u32;
        let can = n("charge") == 100 && n("eligible") != 0;
        let mut flow = if can { Flow::new() } else { Flow::message() };
        let mut charge = n("charge");
        let mut message = if can {
            0
        } else if charge != 100 {
            1
        } else {
            2
        };
        let mut printer = if can { 0 } else { n("printer") };
        let (mut held, mut held_left, mut wait) = (0, 0, 0);
        let records = u32::from(can);
        let gfx = u32::from(can && n("ql") == 1);
        let (mut beeps, mut closed, mut idles, mut prevent, mut cleared, mut freed) =
            (0, 0, 0, u32::from(can), 0, u32::from(!can));
        let mut hash = 14695981039346656037u64;
        let mut frames = 0;
        loop {
            for value in [
                u32::from(flow.phase),
                u32::from(flow.effect),
                u32::from(flow.delay),
                u32::from(flow.beep_delay),
                u32::from(flow.beeps),
                charge,
                message,
                printer,
                held,
                held_left,
                wait,
                records,
                gfx,
                beeps,
                closed,
                idles,
                prevent,
                cleared,
                freed,
            ] {
                word(&mut hash, value);
            }
            frames += 1;
            if flow.phase == 4 {
                break;
            }
            assert!(frames < 4000);
            if flow.phase == 3 && printer > 0 {
                printer -= 1;
            }
            let phase = flow.phase;
            let (beep, action) = flow.item(wait == 0, n("response") as u8, printer != 0);
            beeps += u32::from(beep);
            match action {
                Action::Respond => {
                    charge = 0;
                    wait = n("wait");
                }
                Action::Message => {
                    message = 3;
                    printer = n("printer");
                    freed += 1;
                }
                Action::Finish => {
                    closed += 1;
                    cleared += 1;
                    if held == 2 {
                        held = 0;
                    }
                    if phase == 2 {
                        idles += u32::from(n("response") == 2);
                        freed += 1;
                    }
                }
                Action::None => {}
            }
            match flow.effect(held != 0, held == 2) {
                Effect::StartAnimation => {
                    held = 1;
                    held_left = n("anim");
                }
                Effect::RestoreFacing => {
                    held = 1;
                    held_left = n("face");
                }
                Effect::Finish => {
                    held = 0;
                    prevent = 0;
                }
                Effect::None => {}
            }
            if held == 1 {
                held_left = held_left.saturating_sub(1);
                if held_left == 0 {
                    held = 2;
                }
            }
            wait = wait.saturating_sub(1);
        }
        assert_eq!(
            frames,
            c["expected"]["frames"].as_u64().unwrap(),
            "case {case}: {c}"
        );
        assert_eq!(
            format!("{hash:016x}"),
            c["expected"]["hash"].as_str().unwrap(),
            "case {case}: {c}"
        );
    }
}
