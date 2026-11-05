//! Non-link single wild BufferStringBattle intro, including concealed ghosts.
pub(crate) enum GhostPage {
    Appeared,
    Unveiled,
    Identity,
}

pub(crate) fn ghost_page(page: GhostPage) -> super::double_intro::Text {
    let (raw, display, id): (&[u8], &str, u16) = match page {
        GhostPage::Appeared => (
            include_bytes!("../../../../assets/battle_native_text/intro_ghost.bin"),
            "The GHOST appeared!",
            0,
        ),
        GhostPage::Unveiled => (
            include_bytes!("../../../../assets/battle_native_text/ghost_unveiled.bin"),
            "SILPH SCOPE unveiled the GHOST's\nidentity!",
            380,
        ),
        GhostPage::Identity => (
            include_bytes!("../../../../assets/battle_native_text/ghost_marowak.bin"),
            "The GHOST was MAROWAK!",
            381,
        ),
    };
    super::double_intro::Text {
        raw: raw.to_vec(),
        display: display.into(),
        id,
        battler: 0,
    }
}

pub(crate) fn concealed_ghost() -> super::double_intro::Text {
    super::double_intro::Text {
        raw: include_bytes!("../../../../assets/battle_native_text/intro_ghost_concealed.bin")
            .to_vec(),
        display: "The GHOST appeared!\nDarn!\nThe GHOST can't be ID'd!".into(),
        id: 0,
        battler: 0,
    }
}

pub(crate) fn text(enemy: &str) -> super::double_intro::Text {
    let template = include_bytes!("../../../../assets/battle_native_text/intro_wild.bin");
    let name = firered_data::quest_log::text::encode_name(enemy);
    let end = name
        .iter()
        .position(|&b| b == 0xff)
        .unwrap_or(name.len())
        .min(10);
    let mut raw = Vec::new();
    let mut at = 0;
    while at < template.len() {
        if template[at] == 0xfd {
            assert_eq!(template[at + 1], 6);
            raw.extend_from_slice(&name[..end]);
            at += 2;
        } else {
            raw.push(template[at]);
            at += 1;
        }
    }
    super::double_intro::Text {
        raw,
        display: format!(
            "Wild {} appeared!",
            enemy.chars().take(10).collect::<String>()
        ),
        id: 0,
        battler: 0,
    }
}

/// Original battle strings 378/379; the ellipsis is the native glyph twice.
pub(crate) fn ghost_turn(player: bool, name: &str) -> super::double_intro::Text {
    let (raw, display, id) = if player {
        let template=include_bytes!("../../../../assets/battle_native_text/ghost_scared.bin");
        assert_eq!(&template[..2], &[0xfd, 0x0f]);
        let mut raw=super::expanded(name);raw.extend_from_slice(&template[2..]);
        (raw,format!("{name} is too scared to move!"),378)
    } else {
        (include_bytes!("../../../../assets/battle_native_text/ghost_get_out.bin").to_vec(),
         "GHOST: Get out…… Get out……".into(),379)
    };
    super::double_intro::Text {raw,display,id,battler:u8::from(!player)}
}
