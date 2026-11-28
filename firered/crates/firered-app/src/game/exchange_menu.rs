use super::*;

/// Where a counter's exchange stands (`…_PrizeClerk*` / `…_CoinsClerk`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum CounterStage {
    /// The clerk's opening line; A goes on.
    Greeting,
    /// The counter's list is up (`multichoice`).
    Choose,
    /// "So, you want the …?" YES/NO (the prize counters only).
    Confirm,
    /// The result is printed; A/B closes the exchange.
    Result,
}

/// The Game Corner prize counter's exchange, one clerk at a time: the coins
/// box rides for the whole visit (`showcoinsbox 0, 0`), the clerk names his
/// list, the pick gets one YES/NO and `checkcoins` decides.
pub(crate) struct PrizeMenu {
    pub(super) kind: PrizeKind,
    /// The ids and coin prices each row hands over (the menu rows carry the
    /// labels the screen prints).
    pub(super) rows: Vec<(String, u32)>,
    pub(super) menu: MultichoiceMenu,
    pub(super) stage: CounterStage,
}

impl PrizeMenu {
    pub(super) fn new(kind: PrizeKind, prizes: &firered_data::prizes::PrizeEntry) -> Self {
        let rows=prizes.rows(match kind {PrizeKind::Mons=>"mons",PrizeKind::Tms=>"tms",PrizeKind::Items=>"items"});
        let menu_rows=prize_rows(kind,&rows);
        Self {
            kind,
            rows,
            // `multichoice 11, 0` for the monsters and TMs, 10 for the items.
            menu: MultichoiceMenu::new(
                if kind == PrizeKind::Items { 10 } else { 11 },
                0,
                menu_rows,
            ),
            stage: CounterStage::Greeting,
        }
    }

    #[cfg(test)]
    pub fn debug_rows(&self) -> Vec<(String, u32)> {
        self.rows.clone()
    }

    #[cfg(test)]
    pub fn debug_cursor(&self) -> usize {
        self.menu.cursor
    }

    #[cfg(test)]
    pub fn debug_stage(&self) -> &'static str {
        counter_stage_name(self.stage)
    }

    /// The last row of every counter is the way out (`gText_NoThanks_2`).
    pub(super) fn thanks_row(&self) -> usize {
        self.rows.len()
    }

    /// The multichoice takes input while it is up; every other stage rides the
    /// ordinary field dialogue (see `FireRedGame::update`).
    pub(super) fn choose_input(&mut self, input: &InputState, game: &mut FireRedGame) {
        if input.is_just_pressed(GbButton::Up) {
            self.menu.up();
        }
        if input.is_just_pressed(GbButton::Down) {
            self.menu.down();
        }
        if input.is_just_pressed(GbButton::B) {
            // VAR_RESULT 127: the script's CANCEL branch ends the exchange.
            self.stage = CounterStage::Result;
            game.dialogue = None;
            return;
        }
        if input.is_just_pressed(GbButton::A) {
            let cursor = self.menu.cursor;
            if cursor == self.thanks_row() {
                // "NO THANKS" -> `…_EndPrizeExchange`.
                self.stage = CounterStage::Result;
                game.dialogue = None;
                return;
            }
            let key = self.rows[cursor].0.clone();
            let label = self.menu.rows[cursor].label.clone();
            let text = match self.kind {
                // "So, you want the {PRIZE}?" (`…_Text_YouWantPrize`).
                PrizeKind::Mons | PrizeKind::Items => format!("So, you want the {label}?"),
                // "Okay, a TM of {MOVE}\nis what you want?"
                // (`…_Text_YouWantTM`, the move's own name).
                PrizeKind::Tms => {
                    let mv = firered_data::ItemDb::shared()
                        .get(&key)
                        .and_then(|d| d.teach.clone())
                        .unwrap_or_default();
                    let mv = crate::battle::move_label(&mv);
                    format!("Okay, a TM of {mv}\\nis what you want?")
                }
            };
            self.stage = CounterStage::Confirm;
            game.pending_choice = Some(ChoiceAction::PrizeConfirm);
            game.dialogue = Some(Dialogue::with_choice(&text, &["YES", "NO"]));
        }
    }

    /// The confirm came back (the dialogue machinery answers it): pay and hand
    /// the prize over, or print the clerk's refusal.
    pub(super) fn answer_confirm(&mut self, yes: bool, game: &mut FireRedGame) {
        self.stage = CounterStage::Result;
        if !yes {
            // `goto_if_eq VAR_RESULT, NO, …_EndPrizeExchange`.
            return;
        }
        let cursor = self.menu.cursor;
        let (key, coins) = self.rows[cursor].clone();
        let label = self.menu.rows[cursor].label.clone();
        // `checkcoins` -> `goto_if_lt … VAR_TEMP_2, …_NotEnoughCoins`.
        if game.coins < coins {
            game.dialogue = Some(Dialogue::new(
                "Sorry, you'll need more COINS\\nthan that.",
            ));
            return;
        }
        match self.kind {
            PrizeKind::Mons => {
                if game.party.len() >= 6 {
                    // The port has no PC box system: the counter refuses
                    // (`…_PartyFull` reads `Text_NoMoreRoomForPokemon`).
                    game.dialogue = Some(Dialogue::new(
                        "There's no more room for POKéMON!\\nThe POKéMON BOXES are full and\\ncan't accept any more!",
                    ));
                    return;
                }
                let level = game
                    .prizes
                    .get(&game.map.name().to_string())
                    .and_then(|p| p.mons.get(&key).copied())
                    .map(|m| m.level)
                    .unwrap_or(5);
                game.coins -= coins;
                // The prize counters are `givemon VAR_TEMP_1, <level>` scripts
                // (`data/maps/CeladonCity_GameCorner_PrizeRoom/scripts.inc:124`,
                // ABRA 9 / CLEFAIRY 8 / DRATINI 18 / SCYTHER 25 / PORYGON 26),
                // so the mon arrives through `ScriptGiveMon`'s own `CreateMon`
                // — the level's initial moveset (TELEPORT for the L9 ABRA),
                // not a placeholder TACKLE.
                let growth = game.pokedex.growth();
                let moves = growth.initial_moveset_at_level(&key, level);
                let mut mon =
                    firered_data::Mon::new(&game.pokedex, &key, level, &moves);
                game.roll_gift_personality(&mut mon);
                game.party.push(mon);
                // `Text_PlayerObtainedTheMon`: "{PLAYER} obtained\nthe {MON}!"
                let name = game.player_name.clone();
                game.dialogue = Some(Dialogue::new(&format!("{name} obtained\\nthe {label}!")));
            }
            PrizeKind::Tms | PrizeKind::Items => {
                if !game.bag.can_add(&key,1) {
                    game.dialogue=Some(Dialogue::new("There is no room in the BAG."));
                    return;
                }
                game.add_bag_item(&key, 1);
                game.coins -= coins;
                // `giveitem`'s own line (`Text_ObtainedTheX`).
                game.dialogue = Some(Dialogue::new(&format!("Obtained the {label}!")));
            }
        }
    }

    pub(super) fn draw(&self, fb: &mut FrameBuffer, coins: u32) {
        // `showcoinsbox 0, 0`.
        draw_coins_box(fb, 0, 0, coins);
        if self.stage == CounterStage::Choose {
            self.menu.draw(fb);
        }
    }
}

/// The rooftop vending machines (`CeladonCity_DepartmentStore_Roof/
/// scripts.inc:200-283`): the three cans and their prices
/// (`sMultichoiceList_CeladonVendingMachine`, src/script_menu.c:162-167 —
/// `gText_FreshWater_200` "FRESH WATER{CLEAR_TO 0x57}¥200" and friends,
/// src/strings.c:422-424), `multichoice 12, 0`, a `showmoneybox 0, 0` that
/// rides the whole visit, and the script's own `checkmoney` / `SE_VEND` /
/// `hidemoneybox` steps. Each bought can returns to the menu
/// (`…_ChooseNewDrink`), so only EXIT takes the money box away.
pub(crate) struct VendingMachine {
    pub(super) stage: CounterStage,
    pub(super) menu: MultichoiceMenu,
}

impl VendingMachine {
    /// label, item id, price — the order the multichoice lists them in.
    pub(super) const CANS: [(&'static str, &'static str, u32); 3] = [
        ("FRESH WATER", "FRESH_WATER", 200),
        ("SODA POP", "SODA_POP", 300),
        ("LEMONADE", "LEMONADE", 350),
    ];

    /// The drink scripts a successful buy reaches (`…_BuyFreshWater` and
    /// friends, each `setvar VAR_TEMP_0, ITEM_x` + `checkmoney` +
    /// `goto …_TryBuyDrink`).
    pub(super) const BUY_SCRIPTS: [&'static str; 3] = [
        "CeladonCity_DepartmentStore_Roof_EventScript_BuyFreshWater",
        "CeladonCity_DepartmentStore_Roof_EventScript_BuySodaPop",
        "CeladonCity_DepartmentStore_Roof_EventScript_BuyLemonade",
    ];

    pub(super) fn new() -> Self {
        let mut rows: Vec<MultichoiceRow> = Self::CANS
            .iter()
            .map(|(label, _, price)| MultichoiceRow::new(label, 0x57, &format!("¥{price}")))
            .collect();
        // `gOtherText_Exit` closes the list (`multichoice 12, 0`).
        rows.push(MultichoiceRow::new("EXIT", 0, ""));
        Self { stage: CounterStage::Greeting, menu: MultichoiceMenu::new(12, 0, rows) }
    }

    #[cfg(test)]
    pub fn debug_stage(&self) -> &'static str {
        counter_stage_name(self.stage)
    }

    #[cfg(test)]
    pub fn debug_cursor(&self) -> usize {
        self.menu.cursor
    }

    pub(super) fn choose_input(&mut self, input: &InputState, game: &mut FireRedGame) {
        let last = self.menu.rows.len().saturating_sub(1);
        if input.is_just_pressed(GbButton::Up) {
            self.menu.cursor = if self.menu.cursor == 0 { last } else { self.menu.cursor - 1 };
            game.sfx.play(firered_data::sfx::SE_SELECT);
        }
        if input.is_just_pressed(GbButton::Down) {
            self.menu.cursor = if self.menu.cursor >= last { 0 } else { self.menu.cursor + 1 };
            game.sfx.play(firered_data::sfx::SE_SELECT);
        }
        let mut pick = None;
        if input.is_just_pressed(GbButton::A) {
            game.sfx.play(firered_data::sfx::SE_SELECT);
            pick = Some(self.menu.cursor);
        }
        // EXIT (or B, the list's own cancel) is `VAR_RESULT` 127: the script
        // copies it into VAR_TEMP_1 and prints `…_Text_NotThirsty`.
        if input.is_just_pressed(GbButton::B) || pick == Some(Self::CANS.len()) {
            self.stage = CounterStage::Result;
            game.vars.set("VAR_TEMP_1", 127);
            game.say_branch_line(
                "CeladonCity_DepartmentStore_Roof_EventScript_VendingMachine",
            );
            return;
        }
        let Some(row) = pick else {
            return;
        };
        let (label, item, price) = Self::CANS[row];
        // `checkmoney` -> VAR_RESULT FALSE -> `…_NotEnoughMoney`.
        if game.money < price {
            self.stage = CounterStage::Result;
            game.vars.set("VAR_RESULT", 0);
            game.say_branch_line("CeladonCity_DepartmentStore_Roof_EventScript_TryBuyDrink");
            return;
        }
        // `removemoney` + `updatemoneybox` + `playse SE_VEND` + the can line,
        // then `…_ChooseNewDrink` brings the list back for another round.
        // `checkitemspace VAR_TEMP_0` -> `…_NoRoomForDrink`: the drink stays
        // in the machine and the money stays in the wallet.
        if !game.give_item_or(
            item,
            1,
            "CeladonCity_DepartmentStore_Roof_EventScript_NoRoomForDrink",
        ) {
            self.stage = CounterStage::Result;
            return;
        }
        game.money -= price;
        game.sfx.play(firered_data::sfx::SE_VEND);
        game.vars.set("VAR_TEMP_1", row as u16);
        self.menu.cursor = 0;
        self.stage = CounterStage::Greeting;
        game.say_branch_line_buffers(
            Self::BUY_SCRIPTS[row],
            &[("STR_VAR_1", label)],
        );
    }

    pub(super) fn draw(&self, fb: &mut FrameBuffer, money: u32) {
        let panel = Rgba::rgb(0xF8, 0xF8, 0xF8);
        let border = Rgba::rgb(0x40, 0x40, 0x40);
        let ink = Rgba::rgb(0x58, 0x58, 0x58);
        // `showmoneybox 0, 0`.
        crate::battle::draw_panel(fb, 8, 8, 64, 24, panel, border);
        crate::battle::draw_text(fb, 13, 14, &format!("¥{}", money), ink);
        if self.stage == CounterStage::Choose {
            self.menu.draw(fb);
        }
    }
}

/// The rooftop's thirsty girl (`CeladonCity_DepartmentStore_Roof/scripts.inc:
/// 3-190`): `CheckPlayerHasDrinks` packs what the player carries into
/// VAR_TEMP_1 (FRESH WATER 1, SODA POP 2, LEMONADE 4), the ask is a
/// `MSGBOX_YESNO`, and "Give her which drink?" is a `multichoice 0, 0` whose
/// rows are only the drinks actually held (`MULTICHOICE_THIRSTY_GIRL_*`,
/// src/script_menu.c:211-248) plus EXIT. Each drink is worth a TM
/// (FRESH WATER → TM16, SODA POP → TM20, LEMONADE → TM33) and each TM is
/// handed over once (`FLAG_GOT_TM*_FROM_THIRSTY_GIRL`).
pub(crate) struct ThirstyGirl {
    pub(super) stage: CounterStage,
    pub(super) menu: MultichoiceMenu,
    /// The cans the player is carrying, in the vending machine's own order —
    /// the menu row `i` is drink `drinks[i]`.
    pub(super) drinks: Vec<usize>,
}

impl ThirstyGirl {
    /// drink, the TM it is worth, the decomp's `FLAG_GOT_TM*_FROM_THIRSTY_GIRL`.
    pub(super) const REWARDS: [(&'static str, &'static str, &'static str); 3] = [
        ("FRESH_WATER", "TM16", "got_tm16_from_thirsty_girl"),
        ("SODA_POP", "TM20", "got_tm20_from_thirsty_girl"),
        ("LEMONADE", "TM33", "got_tm33_from_thirsty_girl"),
    ];

    /// `…_EventScript_Give<Drink>` — the branch line each one reaches when its
    /// TM has already been given (`goto_if_set FLAG_GOT_TM*, …_NotThirstyAfterAll`).
    pub(super) const GIVE_SCRIPTS: [&'static str; 3] = [
        "CeladonCity_DepartmentStore_Roof_EventScript_GiveFreshWater",
        "CeladonCity_DepartmentStore_Roof_EventScript_GiveSodaPop",
        "CeladonCity_DepartmentStore_Roof_EventScript_GiveLemonade",
    ];

    /// `CheckPlayerHasDrinks`: bit 0 FRESH WATER, bit 1 SODA POP, bit 2 LEMONADE.
    pub(super) fn drinks_mask(bag: &firered_data::Bag) -> u16 {
        let mut mask = 0u16;
        for (i, (item, _, _)) in Self::REWARDS.iter().enumerate() {
            if bag.count(item) > 0 {
                mask |= 1 << i;
            }
        }
        mask
    }

    pub(super) fn new(bag: &firered_data::Bag) -> Self {
        let drinks: Vec<usize> = (0..Self::REWARDS.len())
            .filter(|i| bag.count(Self::REWARDS[*i].0) > 0)
            .collect();
        let mut rows: Vec<MultichoiceRow> = drinks
            .iter()
            .map(|i| MultichoiceRow::new(Self::REWARDS[*i].0.replace('_', " ").as_str(), 0, ""))
            .collect();
        // `gOtherText_Exit` closes the list.
        rows.push(MultichoiceRow::new("EXIT", 0, ""));
        Self { stage: CounterStage::Choose, menu: MultichoiceMenu::new(0, 0, rows), drinks }
    }

    #[cfg(test)]
    pub fn debug_stage(&self) -> &'static str {
        counter_stage_name(self.stage)
    }

    #[cfg(test)]
    pub fn debug_cursor(&self) -> usize {
        self.menu.cursor
    }

    #[cfg(test)]
    pub fn debug_rows(&self) -> Vec<String> {
        self.menu.rows.iter().map(|r| r.label.clone()).collect()
    }

    pub(super) fn choose_input(&mut self, input: &InputState, game: &mut FireRedGame) {
        if input.is_just_pressed(GbButton::Up) {
            self.menu.up();
            game.sfx.play(firered_data::sfx::SE_SELECT);
        }
        if input.is_just_pressed(GbButton::Down) {
            self.menu.down();
            game.sfx.play(firered_data::sfx::SE_SELECT);
        }
        let mut pick = None;
        if input.is_just_pressed(GbButton::A) {
            game.sfx.play(firered_data::sfx::SE_SELECT);
            pick = Some(self.menu.cursor);
        }
        // EXIT, or B, is `…_EventScript_DontGiveDrink`: `release` and nothing
        // else — no message at all.
        if input.is_just_pressed(GbButton::B) || pick == Some(self.drinks.len()) {
            self.stage = CounterStage::Result;
            game.dialogue = None;
            return;
        }
        let Some(row) = pick else {
            return;
        };
        let drink = self.drinks[row];
        let (item, tm, flag) = Self::REWARDS[drink];
        let script = Self::GIVE_SCRIPTS[drink];
        self.stage = CounterStage::Result;
        // Already given that drink's TM: the girl changes her mind
        // (`goto_if_set FLAG_GOT_TM*, …_NotThirstyAfterAll`).
        if game.story_flags.iter().any(|f| f == flag) {
            game.say_branch_line(script);
            return;
        }
        // Otherwise `removeitem` + `additem` + the fanfare, then the "received"
        // and the TM's own explanation — one run of message boxes.
        // `checkitemspace VAR_0x8009` -> `…_NoRoomForReward`: the drink stays
        // in the bag and the TM stays with her.
        if !game.give_item_or(
            tm,
            1,
            "CeladonCity_DepartmentStore_Roof_EventScript_NoRoomForReward",
        ) {
            return;
        }
        game.bag.take(item);
        game.story_flags.push(flag.to_string());
        game.sfx.fanfare(firered_data::sfx::MUS_LEVEL_UP);
        let (yay, explain) = match drink {
            0 => (
                "Yay!\\pFRESH WATER!\\pThank you!\\nYou can have this from me!",
                "TM16 contains LIGHT SCREEN.\\pIt's a move that weakens the power\\nof special attacks by your foe.",
            ),
            1 => (
                "Yay!\\pSODA POP!\\pThank you!\\nYou can have this from me!",
                "TM20 contains SAFEGUARD.\\pIt's a move that prevents status\\nproblems among your POKéMON.",
            ),
            _ => (
                "Yay!\\pLEMONADE!\\pThank you!\\nYou can have this from me!",
                "TM33 contains REFLECT.\\pIt's a move that weakens the power\\nof physical attacks by your foe.",
            ),
        };
        game.dialogue = Some(Dialogue::new(&format!(
            "{yay}\\p{player} received a {tm}\\nfrom the little girl.\\p{explain}",
            player = game.player_name,
        )));
    }

    pub(super) fn draw(&self, fb: &mut FrameBuffer) {
        if self.stage == CounterStage::Choose {
            self.menu.draw(fb);
        }
    }
}

/// MAX_COINS (include/constants/coins.h): the coin case tops out at 9,999.
pub(super) const MAX_COINS: u32 = 9999;

/// The Game Corner's coin counter (`…_EventScript_CoinsClerk`): the clerk shows
/// the money box and the coin case, offers 50 or 500 coins (`multichoice 13, 0,
/// MULTICHOICE_GAME_CORNER_COIN_PURCHASE_COUNTER`) and the script's own
/// `checkcoins` / `checkmoney` gates answer.
pub(crate) struct CoinCounter {
    pub(super) menu: MultichoiceMenu,
    pub(super) stage: CounterStage,
}

impl CoinCounter {
    pub(super) fn new() -> Self {
        let mut rows = vec![
            MultichoiceRow {
                // `gText_50Coins_1000` = "{FONT_SMALL} 50 COINS{CLEAR_TO 0x45}¥1,000".
                label: " 50 COINS".into(),
                small_label: true,
                clear_to: 0x45,
                tail: "¥1,000".into(),
            },
            MultichoiceRow {
                // `gText_500Coins_10000` = "{FONT_SMALL}500 COINS{CLEAR_TO 0x40}¥10,000".
                label: "500 COINS".into(),
                small_label: true,
                clear_to: 0x40,
                tail: "¥10,000".into(),
            },
        ];
        rows.push(MultichoiceRow::new("EXIT", 0, ""));
        Self {
            menu: MultichoiceMenu::new(13, 0, rows),
            stage: CounterStage::Greeting,
        }
    }

    #[cfg(test)]
    pub fn debug_stage(&self) -> &'static str {
        counter_stage_name(self.stage)
    }

    #[cfg(test)]
    pub fn debug_cursor(&self) -> usize {
        self.menu.cursor
    }

    pub(super) fn choose_input(&mut self, input: &InputState, game: &mut FireRedGame) {
        // The coin exchange's rows are a `Menu_ProcessInput` list
        // (src/menu.c:343-372: SE_SELECT on a real move, on A and on B).
        if input.is_just_pressed(GbButton::Up) {
            self.menu.up();
            game.sfx.play(firered_data::sfx::SE_SELECT);
        }
        if input.is_just_pressed(GbButton::Down) {
            self.menu.down();
            game.sfx.play(firered_data::sfx::SE_SELECT);
        }
        let mut pick = None;
        if input.is_just_pressed(GbButton::A) {
            game.sfx.play(firered_data::sfx::SE_SELECT);
            pick = Some(self.menu.cursor);
        }
        // B is the script's CANCEL (VAR_RESULT 127) and ends the visit the way
        // EXIT does.
        if input.is_just_pressed(GbButton::B) || pick == Some(2) {
            self.stage = CounterStage::Result;
            game.dialogue = Some(Dialogue::new("No?\\nPlease come play sometime!"));
            return;
        }
        let Some(row) = pick else {
            return;
        };
        let (amount, price) = if row == 0 { (50u32, 1000u32) } else { (500, 10000) };
        self.stage = CounterStage::Result;
        // `goto_if_unset FLAG_GOT_COIN_CASE, …_ClerkNoCoinCase`.
        if game.bag.count("COIN_CASE") == 0 {
            game.dialogue =
                Some(Dialogue::new("Oh, I'm sorry.\\nYou don't have a COIN CASE."));
            return;
        }
        // `goto_if_ge VAR_TEMP_1, (MAX_COINS + 1) - amount, …_ClerkNoRoomForCoins`.
        if game.coins >= MAX_COINS + 1 - amount {
            game.dialogue = Some(Dialogue::new("Whoops!\\nYour COIN CASE is full."));
            return;
        }
        // `checkmoney` -> `goto_if_eq VAR_RESULT, FALSE, …_ClerkNotEnoughMoney`.
        if game.money < price {
            game.dialogue = Some(Dialogue::new("You can't afford the COINS."));
            return;
        }
        game.coins += amount;
        game.money -= price;
        game.dialogue = Some(Dialogue::new("Thank you.\\nHere are your COINS!"));
    }

    pub(super) fn draw(&self, fb: &mut FrameBuffer, money: u32, coins: u32) {
        // `showmoneybox 0, 0` and `showcoinsbox 0, 5`.
        crate::money_box::draw(fb, 0, 0, money);
        draw_coins_box(fb, 0, 5, coins);
        if self.stage == CounterStage::Choose {
            self.menu.draw(fb);
        }
    }
}

pub(super) fn counter_stage_name(stage: CounterStage) -> &'static str {
    match stage {
        CounterStage::Greeting => "greeting",
        CounterStage::Choose => "choose",
        CounterStage::Confirm => "confirm",
        CounterStage::Result => "result",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vending_machine_wraps_four_rows_and_resets_cursor_after_purchase() {
        let mut g = FireRedGame::new("CeladonCity_DepartmentStore_Roof").unwrap();
        g.money = 1000;
        let mut vm = VendingMachine::new();
        vm.stage = CounterStage::Choose;
        assert_eq!(vm.debug_cursor(), 0);

        // Up on row 0 wraps to EXIT (row 3), and Down on row 3 wraps back to row 0.
        let mut up = InputState::new();
        up.press(GbButton::Up);
        vm.choose_input(&up, &mut g);
        assert_eq!(vm.debug_cursor(), 3);

        let mut down = InputState::new();
        down.press(GbButton::Down);
        vm.choose_input(&down, &mut g);
        assert_eq!(vm.debug_cursor(), 0);

        // Move to LEMONADE (row 2) and purchase; cursor resets to 0 for ChooseNewDrink.
        vm.choose_input(&down, &mut g);
        vm.choose_input(&down, &mut g);
        assert_eq!(vm.debug_cursor(), 2);
        let mut confirm = InputState::new();
        confirm.press(GbButton::A);
        vm.choose_input(&confirm, &mut g);
        assert_eq!(vm.debug_cursor(), 0);
        assert_eq!(g.money, 650);
        assert_eq!(g.bag.count("LEMONADE"), 1);
    }
}
