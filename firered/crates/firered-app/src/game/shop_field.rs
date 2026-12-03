//! shop.c's field task and its handoff to the independent BUY/SELL callbacks.
use super::{shop_menu::ShopPhase, FireRedGame, InputState, ScriptEngine, ScriptWait, ShopMenu};
use crate::field_tasks::Function;

impl FireRedGame {
    pub(super) fn open_shop(&mut self, stock: Vec<String>, caller: Option<ScriptEngine>) {
        let mut shop = ShopMenu::new(stock, self.map.name(), self.shop_message_font());
        shop.caller = caller;
        shop.field_task = Some(self.native_field_tasks.pool.create(Function::ShopMenu, 8));
        self.shop = Some(Box::new(shop));
    }

    /// Entry, handoff and message continuation in the shared RunTasks pass.
    pub(super) fn run_shop_field_task(&mut self, id: u8) {
        let Some(mut shop) = self.shop.take() else {
            self.note_script_gap("shop task lost its menu owner");
            return;
        };
        if shop.field_task != Some(id) {
            self.note_script_gap("shop task does not own the current menu");
            self.shop = Some(shop);
            return;
        }
        if self.native_field_tasks.pool.slots[usize::from(id)].function
            == Function::ShopReturnMessage
        {
            if self
                .native_item_message_run_printer(0)
                .expect("original shop return field printer")
            {
                shop.frame = shop.frame.wrapping_add(1);
            } else {
                // Original ShowShopMenuAfterExitingBuyOrSellMenu creates
                // task8 BEFORE destroying the message task. RunTasks follows
                // that new next link and reads the same global NEW keys.
                shop.entry_cursor = 0;
                shop.phase = ShopPhase::Entry;
                shop.field_task = Some(self.native_field_tasks.pool.create(Function::ShopMenu, 8));
                self.native_field_tasks.pool.destroy(id);
            }
            self.shop = Some(shop);
            return;
        }
        let input = self.native_field_message_keys().clone();
        if !shop.update(&input, self) {
            // Task_HandleShopMenuQuit records the session before DestroyTask,
            // then calls the saved ScriptContext_Enable callback.
            self.native_field_tasks.pool.destroy(id);
            if let Some(caller) = shop.caller {
                if let Some(run) = self.script_run.as_mut().filter(|r| r.engine == caller) {
                    if run.wait.context_stopped() {
                        run.wait = ScriptWait::None;
                    }
                    self.script_lock = true;
                    if caller == ScriptEngine::Native {
                        self.native_script_enable();
                    }
                } else {
                    self.note_script_gap("shop quit task lost its script caller");
                }
            }
            return;
        }
        match shop.phase {
            ShopPhase::Entry => {}
            ShopPhase::EntryFade => {
                self.native_field_tasks.pool.slots[usize::from(id)].function =
                    Function::ShopGoToBuyOrSell;
            }
            ShopPhase::BuyInit | ShopPhase::SellInit => {
                // Changing CB2 does not run the loader recursively. This
                // field callback still finishes its sprites/palette tail.
                self.native_field_tasks.pool.destroy(id);
                shop.field_task = None;
            }
            _ => unreachable!("non-field shop phase in the field task"),
        }
        self.shop = Some(shop);
    }

    /// The field's held movement pass has already run. Finish its remaining
    /// sprite/camera/palette work once, without a second held-movement pass.
    pub(super) fn finish_shop_field_callback(&mut self) {
        self.tick_npcs();
        self.tick_pending_grass();
        self.tick_pending_dust();
        self.tick_pending_ground_sprites();
        self.tick_field_shadows();
        self.center_camera();
        self.camera.update(0.0);
        if let Some(shop) = self.shop.as_mut() {
            if shop.phase != ShopPhase::ReturnMessage {
                shop.video.tick();
            }
        }
        self.queue_return_field_tileset_copies();
    }

    pub(super) fn shop_owns_scene_callback(&self) -> bool {
        self.shop.as_ref().is_some_and(|shop| match shop.phase {
            ShopPhase::Entry | ShopPhase::EntryFade => false,
            ShopPhase::ReturnMessage => {
                shop.returning.is_some()
                    || shop.return_callback_pending
                    || !shop.return_message_started
            }
            _ => true,
        })
    }

    /// BUY, native Bag SELL and ReturnToFieldLocal own CB2, so the suspended
    /// field script/tasks/objects must not receive an additional frame pass.
    pub(super) fn tick_shop_scene(&mut self, input: &InputState) {
        let Some(mut shop) = self.shop.take() else {
            return;
        };
        assert!(
            shop.field_task.is_none(),
            "shop scene retained a field task"
        );
        let keep = shop.update(input, self);
        assert!(keep, "only Task_HandleShopMenuQuit closes the shop");
        self.shop = Some(shop);
    }
}

#[cfg(test)]
mod tests;
