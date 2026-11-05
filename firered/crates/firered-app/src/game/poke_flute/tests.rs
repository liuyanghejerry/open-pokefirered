use super::*;

#[test]
fn poke_flute_callbacks_and_status_masks_match_original_c() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../../../assets/poke_flute_native/cases.json")).unwrap();
    for (case_id, case) in cases.iter().enumerate() {
        let count = case["count"].as_u64().unwrap() as usize;
        let field = u32::from(case["field"].as_u64().unwrap() != 0);
        let playback = case["playback"] == 2;
        let delay = case["delay"].as_u64().unwrap() as u32;
        let mut status: Vec<u32> = serde_json::from_value(case["status"].clone()).unwrap();
        let mut woke = false;
        for s in &mut status[..count] { let (next, changed) = awaken_status(*s); *s = next; woke |= changed; }
        let (mut task, first) = Task::new(woke);
        let mut message = match first { Message::Played => 1, _ => 0 };
        let (mut left, mut counter) = (delay, 0u32);
        let (mut prints, records, mut stops, mut starts, mut resumes, mut closed) = (1, u32::from(woke), 0, 0, 0, 0);
        let mut hash = 14695981039346656037u64;
        let mut frames = 0;
        loop {
            let phase = match task.phase { Phase::Played => 1, Phase::Fanfare => 2, Phase::Final => 3, Phase::Done => 4 };
            for n in [phase,message,field,left,counter,prints,records,stops,starts,resumes,closed,count as u32]
                .into_iter().chain(status.iter().copied()) {
                for b in n.to_le_bytes() { hash = (hash ^ u64::from(b)).wrapping_mul(1099511628211); }
            }
            frames += 1;
            if task.phase == Phase::Done { break; }
            assert!(frames < 2000);
            let active = if task.printing() { left = left.saturating_sub(1); left != 0 } else { false };
            let ready = if task.phase == Phase::Fanfare {
                if counter != 0 { counter -= 1; false } else { resumes += 1; true }
            } else { false };
            match task.step(active, ready) {
                Action::PlayFanfare => {
                    counter = if playback { 255 } else { stops += 1; starts += 1; 450 };
                }
                Action::PrintAwakened => { message = 2; prints += 1; left = delay; }
                Action::Finish => closed = if field == 0 { 1 } else { 2 },
                Action::None => {},
            }
        }
        let actual = serde_json::json!({"frames":frames,"hash":format!("{hash:016x}"),"status":status,
            "records":records,"prints":prints,"starts":starts,"resumes":resumes,"closed":closed});
        assert_eq!(actual, case["expected"], "original case {case_id}: {case}");
    }
}

#[test]
fn poke_flute_fanfare_service_uses_original_poll_count_and_playback_branch() {
    for (playback, polls) in [(false, 450), (true, 255)] {
        let mut bus = crate::sfx::SfxBus::default();
        bus.bgm(firered_data::sfx::MUS_PALLET);
        bus.take_audio_commands();
        bus.play_polled_fanfare_context(11, playback);
        assert_eq!(bus.music_paused(), !playback);
        if playback { assert!(bus.take_audio_commands().is_empty()); }
        for _ in 0..polls { assert!(!bus.wait_polled_fanfare()); }
        assert!(bus.wait_polled_fanfare());
        assert!(!bus.music_paused());
    }
}
