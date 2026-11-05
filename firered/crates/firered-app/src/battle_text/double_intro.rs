//! BufferStringBattle's non-link trainer-double opening templates.
//! Names are native byte strings and are never recursively interpreted.
use super::expanded;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Page {
    Challenge,
    Opponent,
    Player,
}
pub(crate) struct Text {
    pub raw: Vec<u8>,
    pub display: String,
    pub id: u16,
    pub battler: u8,
}

fn nickname(name: &str) -> Vec<u8> {
    let bytes = firered_data::quest_log::text::encode_name(name);
    bytes[..bytes
        .iter()
        .position(|&b| b == 0xff)
        .unwrap_or(bytes.len())
        .min(10)]
        .to_vec()
}

pub(crate) fn text(page: Page, trainer: &str, player: [&str; 2], enemy: [&str; 2]) -> Text {
    let template: &[u8] = match page {
        Page::Challenge => {
            include_bytes!("../../../../assets/battle_native_text/intro_trainer.bin")
        }
        Page::Opponent => {
            include_bytes!("../../../../assets/battle_native_text/go_opponent_double.bin")
        }
        Page::Player => {
            include_bytes!("../../../../assets/battle_native_text/go_player_double.bin")
        }
    };
    let names = [
        nickname(player[0]),
        nickname(enemy[0]),
        nickname(player[1]),
        nickname(enemy[1]),
    ];
    let mut raw = Vec::new();
    let mut i = 0;
    while i < template.len() {
        if template[i..].starts_with(&[0xfd, 0x1c, 0, 0xfd, 0x1d]) {
            // The field boundary already resolves the trainer's CLASS+NAME,
            // including save-dependent rival names and authored class text.
            raw.extend(expanded(trainer));
            i += 5;
        } else if template[i] == 0xfd {
            raw.extend_from_slice(&names[usize::from(template[i + 1] - 5)]);
            i += 2;
        } else {
            raw.push(template[i]);
            i += 1;
        }
    }
    let short = |s: &str| s.chars().take(10).collect::<String>();
    let display = match page {
        Page::Challenge => format!("{trainer}\nwould like to battle!"),
        Page::Opponent => format!(
            "{trainer} sent\nout {} and {}!",
            short(enemy[0]),
            short(enemy[1])
        ),
        Page::Player => format!("Go! {} and\n{}!", short(player[0]), short(player[1])),
    };
    Text {
        raw,
        display,
        id: if page == Page::Challenge { 0 } else { 1 },
        battler: if page == Page::Player { 0 } else { 1 },
    }
}
