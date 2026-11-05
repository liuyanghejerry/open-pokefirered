//! TryRunFromBattle for a single player battler. This command does not run
//! IsRunningFromBattleImpossible: faint-replacement NO bypasses that screen.
use crate::Mon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Speed,
    Item,
    Ability,
    Ghost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attempt {
    pub escaped: bool,
    pub tries: u8,
    pub method: Method,
}

pub fn attempt(
    player: &Mon,
    enemy: &Mon,
    tries: u8,
    ghost_without_scope: bool,
    mut random: impl FnMut() -> u32,
) -> Attempt {
    let method = if player.held_behavior() == Some("SMOKE_BALL") {
        Method::Item
    } else if player.ability.as_deref() == Some("RUN_AWAY") {
        Method::Ability
    } else if ghost_without_scope {
        Method::Ghost
    } else {
        Method::Speed
    };
    if method != Method::Speed {
        return Attempt {
            escaped: true,
            tries,
            method,
        };
    }
    let escaped = if player.speed >= enemy.speed {
        true
    } else {
        // Original speedVar and runTries are u8, including their wraparound.
        let threshold =
            (u32::from(player.speed) * 128 / u32::from(enemy.speed) + u32::from(tries) * 30) as u8;
        u32::from(threshold) > (random() & 0xff)
    };
    Attempt {
        escaped,
        tries: tries.wrapping_add(1),
        method,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn speed_items_ability_and_ghost_match_original_c_command() {
        let dex = crate::Pokedex::shared();
        let mut checked = 0;
        for line in include_str!("../../tests/fixtures/escape/trace.csv").lines() {
            let r: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
            let mut player = Mon::new(dex, "EEVEE", 30, &["TACKLE"]);
            let mut enemy = Mon::new(dex, "RATTATA", 30, &["TACKLE"]);
            player.ability = (r[0] == 2 || r[0] == 4).then(|| "RUN_AWAY".into());
            player.held_item = (r[0] == 1 || r[0] == 4).then(|| "SMOKE_BALL".into());
            player.speed = r[1] as u16;
            enemy.speed = r[2] as u16;
            let mut calls = 0;
            let actual = attempt(&player, &enemy, r[3] as u8, r[0] == 3, || {
                calls += 1;
                r[4]
            });
            assert_eq!(
                (actual.escaped, actual.tries, calls),
                (r[5] != 0, r[6] as u8, r[7]),
                "{line}"
            );
            assert_eq!(
                match actual.method {
                    Method::Item => 1,
                    Method::Ability => 2,
                    _ => 0,
                },
                r[8],
                "{line}"
            );
            checked += 1;
        }
        assert_eq!(checked, 1050);
    }
}
