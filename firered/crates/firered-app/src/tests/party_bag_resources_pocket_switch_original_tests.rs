//! Actual Resources + Adapter + Owner against frozen original-C callbacks.
//! Register as a cfg(test) child of game::party_bag_resources. Only startup
//! fixtures set stored row/scroll/policy and the existing initial icon. After
//! that every transition/row/list rebuild/OAM/BG publication is production code.
//! New/repeated key channels are explicit C fixture leaves, not physical Game
//! acceptance. Actual offline Adapter cannot represent link=true: that one C
//! case remains preserved and is excluded here. No original C data is edited.
use super::*;
use dotzuki_engine::render_config::RenderConfig;
use serde_json::Value;

fn originals() -> Vec<Value> {
    include_str!("../../../../../assets/recreation-mailbox/oracle/bag-pocket-switch-original-001/trace.jsonl")
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}
fn number(row: &Value, key: &str) -> u16 {
    row[key].as_u64().unwrap() as u16
}
fn ops(row: &Value) -> Vec<&str> {
    row["ops"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap())
        .collect()
}
struct Recorded<'a> {
    real: Adapter<'a>,
    effects: Vec<Effect>,
}
impl Services for Recorded<'_> {
    fn query(&mut self, query: Query) -> i32 {
        self.real.query(query)
    }
    fn effect(&mut self, effect: Effect) {
        self.effects.push(effect);
        self.real.effect(effect);
    }
    fn run_ready_task(&mut self, task: Task) -> Action {
        self.real.run_ready_task(task)
    }
    fn should_yield_init(&mut self) -> bool {
        self.real.should_yield_init()
    }
}
fn source_tail(effects: &[Effect]) -> Vec<&'static str> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::RunTasks => Some("RunTasks"),
            Effect::AnimateSprites => Some("AnimateSprites"),
            Effect::BuildOamBuffer => Some("BuildOamBuffer"),
            Effect::DoScheduledBgCopies => Some("DoScheduledBgTilemapCopiesToVram"),
            Effect::UpdatePaletteFade => Some("UpdatePaletteFade"),
            Effect::LoadOam => Some("LoadOam"),
            Effect::ProcessSpriteCopyRequests => Some("ProcessSpriteCopyRequests"),
            Effect::TransferPlttBuffer => Some("TransferPlttBuffer"),
            _ => None,
        })
        .collect()
}
fn c_tail(row: &Value) -> Vec<&str> {
    ops(row)
        .into_iter()
        .filter(|op| {
            matches!(
                *op,
                "RunTasks"
                    | "AnimateSprites"
                    | "BuildOamBuffer"
                    | "DoScheduledBgTilemapCopiesToVram"
                    | "UpdatePaletteFade"
                    | "LoadOam"
                    | "ProcessSpriteCopyRequests"
                    | "TransferPlttBuffer"
            )
        })
        .collect()
}
fn fixture(first: &Value) -> (FireRedGame, Resources, Owner) {
    super::super::init_keys();
    let mut game = FireRedGame::new("PalletTown_PlayersHouse_2F").unwrap();
    game.button_mode = number(first, "mode") as u8;
    game.bag = firered_data::Bag::default();
    let cancel = first["case"] == "cancel_icon";
    for (pocket, selected) in [
        ("ITEMS", "ANTIDOTE"),
        ("KEY_ITEMS", "BERRY_POUCH"),
        ("POKE_BALLS", "POKE_BALL"),
    ]
    .into_iter()
    .enumerate()
    {
        let (native_pocket, selected_name) = selected;
        let count = if cancel { pocket + 2 } else { 10 };
        let mut seen = std::collections::BTreeSet::new();
        let mut names = game
            .items
            .iter()
            .filter(|item| {
                item.pocket.as_deref() == Some(native_pocket)
                    && item.name != selected_name
                    && item.name != "NONE"
                    && seen.insert(item.name.clone())
            })
            .map(|item| item.name.clone())
            .take(if cancel { count } else { count - 1 })
            .collect::<Vec<_>>();
        if !cancel {
            names.insert(pocket + 2, selected_name.to_string());
        }
        assert_eq!(
            names.len(),
            count,
            "source inventory fixture has enough unique native items"
        );
        for name in names {
            assert!(game.bag.add(&name, 1));
        }
    }
    let mut context = Context::default();
    context.bag.pocket = number(first, "pocket") as u8;
    context.bag.cursor = [1, 1, 1];
    context.bag.scroll = [1, 2, 3];
    if first["tutorial"] == 1 {
        context.bag.location = BagLocation::OldMan;
    }
    game.menu = Some(game.new_start_menu());
    game.menu
        .as_mut()
        .unwrap()
        .adopt_give_parent_screen(MenuState::Bag);
    let mut resources = Resources::new(Screen::Bag, context);
    resources.pocket_switch_mode = number(first, "lock") as u8;
    resources.adopt_existing_screen(&game);
    // The independent C fixture starts with item14 in the existing icon slot.
    // This is initial resource state, never an in-flight icon repair.
    resources.sprites.as_mut().unwrap().item_initialized(14);
    resources.visible_sprites = resources.sprites.clone();
    let owner = Owner::new(context, Callback::RunBag);
    (game, resources, owner)
}
fn assert_state(resources: &Resources, owner: &Owner, c: &Value) {
    assert_eq!(
        resources.bag_pocket,
        number(c, "pocket") as u8,
        "{} persistent pocket",
        c["case"]
    );
    assert_eq!(
        resources.visual_pocket,
        number(c, "visual") as u8,
        "{} visual pocket",
        c["case"]
    );
    let switching = c["task"] == "Task_AnimateSwitchPockets";
    assert_eq!(
        owner.task,
        if switching {
            Task::BagPocketSwitch
        } else {
            Task::BagInput
        },
        "{} callback{} task",
        c["case"],
        c["callback"]
    );
    if switching {
        let actual = resources.pocket_switch.expect("actual source switch state");
        assert_eq!(
            i64::from(actual.direction),
            c["direction"].as_i64().unwrap()
        );
        assert_eq!(i64::from(actual.counter), c["counter"].as_i64().unwrap());
        assert_eq!(u64::from(actual.state), c["state"].as_u64().unwrap());
    } else {
        assert!(resources.pocket_switch.is_none());
    }
    assert_eq!(resources.scroll_arrows, c["arrows"].as_bool().unwrap());
    assert_eq!(
        resources.switch_arrows,
        c["switch_arrows"].as_bool().unwrap()
    );
    assert!(
        resources.error.is_none(),
        "actual resource failure: {:?}",
        resources.error
    );
}
fn expected_revealed(c: &Value) -> Option<u8> {
    if c["task"] != "Task_AnimateSwitchPockets" {
        None
    } else {
        Some(if c["counter"] == i16::MAX {
            12
        } else {
            number(c, "counter") as u8
        })
    }
}
fn assert_projection(actual: &BagProjection, c: &Value) {
    assert_eq!(actual.pocket, number(c, "pocket") as u8);
    assert_eq!(actual.visual_pocket, number(c, "visual") as u8);
    assert_eq!(actual.revealed_rows, expected_revealed(c));
    assert_eq!(actual.scroll_arrows, c["arrows"].as_bool().unwrap());
    assert_eq!(actual.switch_arrows, c["switch_arrows"].as_bool().unwrap());
}
fn assert_icon_region(resources: &Resources, game: &FireRedGame, c: &Value) {
    let mut actual = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    let mut expected = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
    assert!(resources.draw_bag_or_pouch(game, &mut actual));
    let projected = resources.published_bag.as_ref().unwrap();
    let view = projected.view(
        game.player_female,
        resources.frame,
        resources.visible_fade,
        resources.visible_win0_v,
    );
    let mut sprites = BagSprites::new(&view);
    if c["icon"] == true {
        sprites.item_initialized(number(c, "icon_id"));
    } else {
        sprites.pocket_changed(number(c, "visual") as u8);
    }
    render::draw(&mut expected, &view, &sprites, &game.items);
    // Independent original C chooses icon visibility/item; the existing asset
    // renderer is reused only to compare this fixed24x24 icon rectangle.
    for y in 124..148 {
        for x in 8..32 {
            assert_eq!(
                actual.get_pixel(x, y),
                expected.get_pixel(x, y),
                "{} callback{} item icon pixel({x},{y})",
                c["case"],
                c["callback"]
            );
        }
    }
}

#[test]
fn native_bag_pocket_switch_actual_resources_match_original_c_callbacks() {
    let rows = originals();
    let mut compared_cases = 0;
    let mut compared_callbacks = 0;
    let mut excluded = Vec::new();
    let mut offset = 0;
    while offset < rows.len() {
        let name = rows[offset]["case"].clone();
        let end = (offset..rows.len())
            .find(|&n| rows[n]["case"] != name)
            .unwrap_or(rows.len());
        let frames = &rows[offset..end];
        offset = end;
        if frames[0]["link"] == 1 {
            excluded.push(name);
            continue;
        }
        let (mut game, mut resources, mut owner) = fixture(&frames[0]);
        compared_cases += 1;
        for native in frames.chunks_exact(3) {
            let (before, after, vblank) = (&native[0], &native[1], &native[2]);
            let new = number(before, "new");
            // Exact controlled native channels, not ReadKeys replay claims.
            super::super::SOURCE_KEYS.with(|cell| {
                let mut keys = cell.get();
                keys.repeated = number(before, "repeat");
                cell.set(keys);
            });
            let input = InputState::from_explicit_channels(new, 0, new);
            let old_published = resources.published_bag.clone();
            let mut service = Recorded {
                real: Adapter {
                    game: &mut game,
                    res: &mut resources,
                    input: &input,
                },
                effects: Vec::new(),
            };
            owner.main_callback(&mut service);
            assert_eq!(
                source_tail(&service.effects),
                c_tail(after),
                "{name} callback{} native tail",
                after["callback"]
            );
            drop(service);
            assert_state(&resources, &owner, after);
            assert_eq!(resources.bag_scroll, [1, 2, 3]);
            assert_eq!(resources.bag_row, [1, 1, 1]);
            assert!(
                resources.published_bag == old_published,
                "CB2 cannot publish queued BG before global VBlank"
            );
            if after["queued_bg"].as_u64().unwrap() != 0 {
                assert_projection(
                    resources
                        .queued_bag
                        .as_ref()
                        .expect("scheduled BG copy queued"),
                    after,
                );
            }
            let mut service = Recorded {
                real: Adapter {
                    game: &mut game,
                    res: &mut resources,
                    input: &input,
                },
                effects: Vec::new(),
            };
            owner.vblank_callback(&mut service);
            assert_eq!(
                source_tail(&service.effects),
                c_tail(vblank),
                "{name} callback{} native scene VBlank",
                after["callback"]
            );
            drop(service);
            // Actual production global-DMA service after the native scene
            // VBlank, matching the C fixture's explicit external main-IRQ leaf.
            resources.vblank_dma();
            assert!(resources.queued_bag.is_none());
            assert_projection(resources.published_bag.as_ref().unwrap(), after);
            assert_icon_region(&resources, &game, after);
            compared_callbacks += 1;
        }
    }
    assert_eq!(compared_cases, 17);
    assert_eq!(compared_callbacks, 185);
    assert_eq!(excluded, [Value::from("link_blocks_chain")]);
}
