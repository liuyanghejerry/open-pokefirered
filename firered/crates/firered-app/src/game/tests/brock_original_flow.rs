/// A declared starting-party fixture for flow tests. Both opponents keep
/// their original teams and every live battle value stays controller-owned.
fn brock_original_starting_party() -> FireRedGame {
    let mut g = game_on("PewterCity_Gym", 6, 6);
    let mut lead = Mon::new(&g.pokedex, "MEWTWO", 100, &["PSYCHIC"]);
    lead.ot_id = g.trainer_id;
    lead.ot_name = g.player_name.clone();
    lead.ot_female = Some(g.player_female);
    g.party = vec![lead];
    assert!(!g.defeated_trainers.iter().any(|t| t == "CAMPER_LIAM"));
    press(&mut g, GbButton::Up);
    field029_tap(&mut g, GbButton::A);
    for _ in 0..6000 {
        if g.battle.is_some() { break; }
        field082_text_step(&mut g);
    }
    let battle = g.battle.as_ref().expect("original introduction must hand off to Brock battle");
    assert_eq!(battle.trainer_id.as_deref(), Some("LEADER_BROCK"));
    assert_eq!((battle.enemy.species.as_str(), battle.enemy.level), ("GEODUDE", 12));
    g
}

/// Physical A input during battle; field input only acknowledges actual
/// printer/terminal waits. The collected reward transcript is the expanded
/// original raw text, independent of the retired Dialogue representation.
fn brock_original_battle_and_reward(g: &mut FireRedGame) -> (Vec<String>, Vec<String>) {
    let mut battle_text = Vec::new();
    let mut field_text = Vec::new();
    let mut enemies = std::collections::BTreeSet::new();
    let mut complete = false;
    for _ in 0..20000 {
        if let Some(b) = &g.battle {
            enemies.insert((b.enemy.species.clone(), b.enemy.level));
            let text = b.message.join(" ");
            if !text.is_empty() && battle_text.last() != Some(&text) { battle_text.push(text); }
        }
        if let Some(text) = field082_registered_text(g) {
            if field_text.last() != Some(&text) { field_text.push(text); }
        }
        if g.battle.is_some() || g.trainer_intro.is_some() {
            field029_tap(g, GbButton::A);
        } else {
            field082_text_step(g);
        }
        if g.battle.is_none() && g.trainer_intro.is_none() && g.script_run.is_none()
            && g.dialogue.is_none() && !g.script_lock
            && g.native_field_message.debug()["frame_visible"].is_null() {
            complete = true;
            break;
        }
    }
    assert!(complete, "original battle/reward must return control: {}", field082_diagnostic(g));
    assert_eq!(enemies, [("GEODUDE".to_string(), 12), ("ONIX".to_string(), 14)].into());
    assert!(g.defeated_trainers.iter().any(|t|t == "LEADER_BROCK"));
    (battle_text, field_text)
}
