//! Ordinary single-trainer templates from BufferStringBattle. The challenge
//! is shared with doubles; player Go retains the existing native expansion.
pub(crate) use super::double_intro::{Page, Text};

pub(crate) fn single(page: Page, trainer: &str, player: &str, enemy: &str) -> Text {
    match page {
        Page::Challenge => super::double_intro::text(page, trainer, [player, ""], [enemy, ""]),
        Page::Player => {
            let text = super::intro_player_single(8, player);
            Text {
                raw: text.raw,
                display: text.display,
                id: 1,
                battler: 0,
            }
        }
        Page::Opponent => {
            let template =
                include_bytes!("../../../../assets/battle_native_text/go_opponent_single.bin");
            let name = firered_data::quest_log::text::encode_name(enemy);
            let end = name
                .iter()
                .position(|&b| b == 0xff)
                .unwrap_or(name.len())
                .min(10);
            let mut raw = Vec::new();
            let mut i = 0;
            while i < template.len() {
                if template[i..].starts_with(&[0xfd, 0x1c, 0, 0xfd, 0x1d]) {
                    raw.extend(super::expanded(trainer));
                    i += 5;
                } else if template[i] == 0xfd {
                    assert_eq!(template[i + 1], 6);
                    raw.extend_from_slice(&name[..end]);
                    i += 2;
                } else {
                    raw.push(template[i]);
                    i += 1;
                }
            }
            Text {
                raw,
                display: format!(
                    "{trainer} sent\nout {}!",
                    enemy.chars().take(10).collect::<String>()
                ),
                id: 1,
                battler: 1,
            }
        }
    }
}
