use super::*;

#[test]
fn teachy_tm_case_native_text_is_split_into_physical_font_male_rows() {
    let mut bag = Bag::default();
    assert!(bag.add("TEACHY_TV", 1));
    assert!(bag.add("TM_CASE", 1));
    let mut owner = TeachyBag::new(Kind::TmCase, false, &bag, 366, 2);
    let items = ItemDb::load();
    let mut sfx = SfxBus::default();
    let mut input = InputState::new();
    let mut found = false;
    for _ in 0..4000 {
        input.begin_frame();
        let done = owner.callback(&input, &items, &mut sfx);
        assert!(
            done.is_none(),
            "TM printer must retain its owner at a native paragraph"
        );
        if let Some(text) = owner.text.as_ref() {
            for line in text.lines() {
                assert!(
                    !line.contains('\n'),
                    "TM printer row contains unparsed native LF: {line:?}"
                );
            }
            if owner.script.state == 9 && text.native_prompt_waiting() {
                assert_eq!(
                    text.lines(),
                    [
                        "POKé DUDE: NORMAL, WATER, GRASS…",
                        "TMs also come in types."
                    ]
                );
                found = true;
                break;
            }
        }
    }
    assert!(
        found,
        "actual TM owner must reach its state9 first paragraph naturally"
    );
    let mut fb = dotzuki_engine::render::FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        dotzuki_engine::render::Rgba::BLACK,
    );
    owner.draw(&mut fb, &items);
    let Some(root) = std::env::var_os("FIRERED_TEACHY_CAPTURE") else {
        return;
    };
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let out = std::path::PathBuf::from(root)
        .join(format!("tm-native-lines-{}-{nonce}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    fb.save_png(&out.join("tm-two-native-rows.png")).unwrap();
    std::fs::write(
        out.join("state.json"),
        serde_json::to_vec_pretty(&owner.debug()).unwrap(),
    )
    .unwrap();
}
