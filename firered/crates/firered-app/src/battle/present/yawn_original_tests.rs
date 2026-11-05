//! Original command bodies and script order, at the post-canceller boundary.
use super::*;
use crate::battle::Mon;

#[test]
fn yawn_prefix_matches_original_c_rejections_flags_and_drowsiness_without_rng() {
    let dex = Pokedex::shared();
    let chart = TypeChart::load();
    let mut rows = 0;
    for line in include_str!("../../../tests/fixtures/yawn_prefix/trace.csv").lines() {
        let r: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let actor = r[0] as usize;
        let target = actor ^ 1;
        let profile = r[1];
        let protected = r[2] != 0;
        let locked = r[3] != 0;
        let hidden = match r[4] {
            0 => None,
            1 => Some("FLY"),
            2 => Some("DIG"),
            _ => Some("DIVE"),
        };
        let mut b = Battle::new_trainer(
            dex,
            vec![Mon::new(dex, "ALAKAZAM", 30, &["YAWN"])],
            vec![Mon::new(dex, "PORYGON", 30, &["YAWN"])],
            "TRAINER".into(),
            0,
        );
        b.player.ability = None;
        b.enemy.ability = None;
        let mon = if target == 0 {
            &mut b.player
        } else {
            &mut b.enemy
        };
        mon.hp = if r[5] != 0 { 100 } else { 0 };
        mon.ability = match profile {
            1 => Some("VITAL_SPIRIT".into()),
            2 => Some("INSOMNIA".into()),
            7 => Some("SOUNDPROOF".into()),
            _ => None,
        };
        let status = match profile {
            1..=4 | 8 => StatusCondition::Burn,
            9 => StatusCondition::Sleep(3),
            10 => StatusCondition::Poison,
            _ => StatusCondition::None,
        };
        let sub = if (1..=3).contains(&profile) { 40 } else { 0 };
        let safeguard = if (1..=4).contains(&profile) { 5 } else { 0 };
        let yawn = match profile {
            12 => 1,
            13 => 3,
            _ => 0,
        };
        let toxic = if matches!(profile, 10 | 11) { 1 } else { 0 };
        if target == 0 {
            b.player_status = status;
            b.player_sub = sub;
            b.player_safeguard = safeguard;
            b.player_yawn = yawn;
            b.player_toxic_turns = toxic;
            b.invuln_lock = hidden.map(str::to_string);
            b.invuln_phase = 1;
            b.enemy_lock_player = u8::from(locked) * 2;
            b.player_last_hit_type = (!protected).then_some(10);
        } else {
            b.enemy_status = status;
            b.enemy_sub = sub;
            b.enemy_safeguard = safeguard;
            b.enemy_yawn = yawn;
            b.enemy_toxic_turns = toxic;
            b.enemy_chargeup = hidden.map(str::to_string);
            b.player_lock_enemy = u8::from(locked) * 2;
            b.enemy_last_hit_type = (!protected).then_some(10);
        }
        b.player_uproar = u8::from((1..=5).contains(&profile) || profile == 7) * 2;
        b.enemy_uproar = u8::from(matches!(profile, 6 | 7)) * 2;
        b.single_history.landed[target] = (!protected).then(|| "TACKLE".into());
        b.native_last_used_ability = 77;
        b.native_single_move_result(u8::from(protected));
        let mut context =
            native_action::ActionContext::selected(&b, actor == 0, "YAWN".into(), false);
        context.protected = protected;
        let mut p = Present::direct_status(&b, context, Kind::Yawn);
        let rng = (b.rng.state(), b.rng.calls());
        let mut message = 182;
        let mut checked = 0;
        for &check in checks(Kind::Yawn) {
            checked += 1;
            if let Some(failure) = b.direct_status_check(&mut p, dex, &chart, check) {
                p.flags |= failure.flags();
                b.native_single_move_result(p.flags);
                message = b.direct_status_caption(&p, failure).0;
                break;
            }
        }
        assert_eq!(u32::from(message), r[6], "message: {line}");
        assert_eq!(checked, r[7], "check boundary: {line}");
        assert_eq!(
            u32::from(b.single_move_registers.result),
            r[8],
            "flags: {line}"
        );
        assert_eq!(
            u32::from(if target == 0 {
                b.player_yawn
            } else {
                b.enemy_yawn
            }),
            r[9],
            "drowsiness: {line}"
        );
        assert_eq!(
            u32::from(b.native_last_used_ability),
            r[10],
            "ability: {line}"
        );
        assert_eq!(
            if b.single_history.landed[target].is_some() {
                33
            } else {
                0
            },
            r[11],
            "landed: {line}"
        );
        assert_eq!(
            u32::from(
                if target == 0 {
                    b.player_last_hit_type
                } else {
                    b.enemy_last_hit_type
                }
                .unwrap_or(0)
            ),
            r[12],
            "type: {line}"
        );
        assert_eq!(
            (b.rng.state(), b.rng.calls()),
            rng,
            "no accuracy RNG: {line}"
        );
        rows += 1;
    }
    assert_eq!(rows, 896);
}
