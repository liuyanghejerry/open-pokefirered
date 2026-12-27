use super::super::{GbButton, ScriptRun};
use super::*;

#[test]
fn shop_entry_and_return_eos_match_all_original_c_input_and_task_rows() {
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../assets/shop_field_native.json")).unwrap();
    let rows = fixture["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3072);
    let mut g = FireRedGame::new("CeruleanCity_Mart").unwrap();
    for row in rows {
        let r = row
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap())
            .collect::<Vec<_>>();
        // Declared task/menu/printer service boundaries, not ordinary play.
        g.native_field_tasks.reset();
        g.native_init_field_message_box();
        *g.sfx = crate::sfx::SfxBus::new();
        g.script_run = Some(ScriptRun {
            ram: Default::default(),
            engine: ScriptEngine::Legacy,
            label: "ShopTaskFixture".into(),
            owner: None,
            frames: vec![("ShopTaskFixture".into(), 0)],
            last_trainer: None,
            text_pointer: None,
            wait: ScriptWait::Shop,
            delay: 0,
        });
        g.script_lock = true;
        if r[3] != 0 {
            for priority in [5, 8, 80] {
                g.native_field_tasks.pool.create(Function::Dummy, priority);
            }
        }
        if r[0] == 0 {
            g.open_shop(vec!["POKE_BALL".into()], Some(ScriptEngine::Legacy));
        } else {
            let mut shop = ShopMenu::new(vec!["POKE_BALL".into()], "CeruleanCity_Mart", 4);
            shop.caller = Some(ScriptEngine::Legacy);
            shop.phase = ShopPhase::ReturnMessage;
            shop.return_message_started = true;
            shop.field_task = Some(
                g.native_field_tasks
                    .pool
                    .create(Function::ShopReturnMessage, 8),
            );
            g.shop = Some(Box::new(shop));
            // The production printer reads its real EOS byte on this pass.
            g.native_item_message_draw_and_print(vec![255], 4).unwrap();
        }
        g.shop.as_mut().unwrap().entry_cursor = r[1] as usize;
        let mut input = InputState::new();
        for button in [
            GbButton::A,
            GbButton::B,
            GbButton::Select,
            GbButton::Start,
            GbButton::Right,
            GbButton::Left,
            GbButton::Up,
            GbButton::Down,
        ] {
            if r[2] as u16 & button.bit_mask() != 0 {
                input.press(button);
            }
        }
        g.native_capture_field_message_input(&input);
        g.tick_native_field_tasks();
        let (id, phase, fade) = if let Some(shop) = &g.shop {
            assert_eq!(shop.entry_cursor as u64, r[6], "cursor {row}");
            let id = shop.field_task.unwrap();
            let task = &g.native_field_tasks.pool.slots[usize::from(id)];
            assert!(task.active);
            assert_eq!(task.priority, 8);
            let phase = match task.function {
                Function::ShopMenu => 1,
                Function::ShopGoToBuyOrSell => {
                    if shop.sell {
                        3
                    } else {
                        2
                    }
                }
                other => panic!("unexpected task {other:?}, {row}"),
            };
            (u64::from(id), phase, u64::from(shop.video.active()))
        } else {
            (255, 0, 0)
        };
        assert_eq!((id, phase, fade), (r[4], r[5], r[9]), "task/fade {row}");
        assert_eq!(
            u64::from(g.script_input_context_enabled()),
            r[7],
            "enable {row}"
        );
        assert_eq!(
            g.sfx
                .recent()
                .iter()
                .filter(|s| s.name == "SE_SELECT")
                .count() as u64,
            r[8],
            "sound {row}"
        );
        assert_eq!(
            g.native_field_message.debug()["printer_runs"],
            r[10],
            "printer {row}"
        );
        assert_eq!(
            g.script_run.as_ref().unwrap().frames,
            vec![("ShopTaskFixture".into(), 0)]
        );
    }
}
