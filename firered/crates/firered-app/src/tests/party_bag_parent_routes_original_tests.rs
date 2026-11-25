//! Twenty-four parent routes against the frozen, independently executed C trace.
//! UI actions are the original fixture's inputs, not inferred production results.
//! Writer/receipt/context/printer bodies remain declared child leaves; their task
//! pointers are compared at entry, then normalized only at the controlled handoff.
//! The direct writer is an internal Owner callback projection of a direct C call;
//! no native SetMainCallback2(WriteMail) is claimed at that boundary.
use super::{
    Action, BagLocation, Callback, Context, Effect, Owner, PouchKind, Query, Screen, Services, Task,
};
use serde_json::Value;
use std::collections::BTreeMap;

const ITEMS: &[u8] = include_bytes!("../../../../../assets/recreation-mailbox/drafts/bag-quantity-001/gitems-retail-records.bin");

const TRACE: &str = include_str!("../../../../../assets/recreation-mailbox/oracle/party-bag-parent-original-001/trace.jsonl");

#[derive(Clone, Debug, PartialEq, Eq)]
enum Mark {
    Callback(Callback),
    VBlank(Option<Screen>),
    NullVideo,
    Tail(&'static str),
    Fade(i8, u8, u8),
    MonSprite(u8),
    MonBox(u8),
    WinV(u16),
    Query(&'static str, i32),
    Free(&'static str),
    DestroyList,
    Writer,
    Message(&'static str),
    Child(&'static str),
}

fn callback(name: &str) -> Callback {
    match name {
        "NULL" => Callback::Host(0),
        "CB2_Host0" => Callback::Host(1),
        "CB2_Host1" => Callback::Host(2),
        "CB2_InitPartyMenu" => Callback::InitParty,
        "CB2_UpdatePartyMenu" => Callback::RunParty,
        "CB2_OpenBagMenu" => Callback::InitBag,
        "CB2_BagMenuRun" => Callback::RunBag,
        "CB2_InitBerryPouch" => Callback::InitPouch,
        "CB2_BerryPouchIdle" => Callback::RunPouch,
        "CB2_SelectBagItemToGive" => Callback::SelectBagItemToGive,
        "CB2_GiveHoldItem" => Callback::GiveHoldItem,
        "CB2_ChooseMonToGiveItem" => Callback::ChooseMonToGiveItem,
        "CB2_ReturnToBagMenu" => Callback::ReturnToBag,
        "CB2_ReturnToBerryPouchMenu" => Callback::ReturnToBerryPouch,
        "ReturnToBagMenuFromSubmenu_Give" => Callback::ReturnToSelectingBag,
        "GoToBerryPouch_Give" => Callback::GoToBerryPouchGive,
        other => panic!("unexpected native callback {other}"),
    }
}

fn vblank(name: &str) -> Option<Screen> {
    match name {
        "NULL" => None,
        "VBlankCB_PartyMenu" => Some(Screen::Party),
        "VBlankCB_BagMenuRun" => Some(Screen::Bag),
        "VBlankCB_BerryPouchIdle" => Some(Screen::BerryPouch),
        other => panic!("unexpected native VBlank {other}"),
    }
}

fn in_loader(cb: Callback) -> bool {
    matches!(
        cb,
        Callback::InitParty | Callback::InitBag | Callback::InitPouch
    )
}

fn expected_marks(rows: &[&Value], loader: bool) -> Vec<Mark> {
    rows.iter()
        .filter_map(|r| {
            let op = r.get("op")?.as_str()?;
            let a = r["v"][0].as_i64().unwrap();
            let arg = r["args"].as_str().unwrap();
            Some(match op {
                "Free" if arg == "PartyInternal" => Mark::Free("Party"),
                "Free" if arg == "BagDisplay" => Mark::Free("Bag"),
                "Free" if arg == "PouchResources" => Mark::Free("Pouch"),
                "DestroyListMenuTask" => Mark::DestroyList,
                "ChildHandoff" if arg == "CB2_WriteMailToGiveMon" => Mark::Writer,
                "ChildHandoff" if arg.starts_with("DisplayGaveHeldItemMessage:") => {
                    Mark::Child("GiveHoldItem")
                }
                "ChildHandoff" if arg.starts_with("DisplayAlreadyHoldingItemSwitchMessage:") => {
                    Mark::Child("SwitchHoldItemsPrompt")
                }
                "ChildHandoff" if arg == "CreateSelectionWindow" => Mark::Child("SelectionWindow"),
                "MessageHandoff" if arg.contains("CantWriteMailHere") => {
                    Mark::Message("CantWriteMail")
                }
                "MessageHandoff" if arg.contains("ThereIsNoPokemon") => Mark::Message("NoPokemon"),
                "MessageHandoff"
                    if arg == "Task_PrintItemCantBeHeld" || arg.contains("gStringVar4") =>
                {
                    Mark::Message("ItemCantBeHeld")
                }
                "SetMainCallback2" => Mark::Callback(callback(arg)),
                "SetVBlankCallback" => Mark::VBlank(vblank(arg)),
                "SetVBlankHBlankCallbacksToNull" => Mark::NullVideo,
                "BeginNormalPaletteFade" => Mark::Fade(
                    r["v"][1].as_i64().unwrap() as i8,
                    r["v"][2].as_u64().unwrap() as u8,
                    r["v"][3].as_u64().unwrap() as u8,
                ),
                "CreatePartyMonSprites" => Mark::MonSprite(a as u8),
                "RenderPartyMenuBox" => Mark::MonBox(a as u8),
                "SetGpuReg" if arg == "REG_OFFSET_WIN0V" => Mark::WinV(a as u16),
                "RunTasks" => Mark::Tail("RunTasks"),
                "AnimateSprites" => Mark::Tail("AnimateSprites"),
                "BuildOamBuffer" => Mark::Tail("BuildOamBuffer"),
                "DoScheduledBgTilemapCopiesToVram" => Mark::Tail("BgCopies"),
                "UpdatePaletteFade" => Mark::Tail("UpdatePaletteFade"),
                "LoadOam" => Mark::Tail("LoadOam"),
                "ProcessSpriteCopyRequests" => Mark::Tail("SpriteCopies"),
                "TransferPlttBuffer" => Mark::Tail("PaletteTransfer"),
                "MenuHelpers_ShouldWaitForLinkRecv" if loader => Mark::Query("recv", a as i32),
                "MenuHelpers_IsLinkActive" if loader => Mark::Query("link", a as i32),
                "IsActiveOverworldLinkBusy" if loader => Mark::Query("busy", a as i32),
                "IsDma3ManagerBusyWithBgCopy" if loader => Mark::Query("dma", a as i32),
                "FreeTempTileDataBuffersIfPossible" if loader => Mark::Query("temp", a as i32),
                _ => return None,
            })
        })
        .collect()
}

struct Leaves {
    profile: u8,
    step: u32,
    loader: bool,
    dma: u8,
    temp: u8,
    fade_left: u8,
    fade: bool,
    palette_disabled: bool,
    marks: Vec<Mark>,
    pending: Option<Action>,
    held: u16,
    party_count: i32,
    holding_allowed: bool,
    writing_allowed: bool,
    cancel_picker: bool,
}
impl Leaves {
    fn new(profile: u8) -> Self {
        Self {
            profile,
            step: 0,
            loader: false,
            dma: if profile == 4 { 3 } else { 0 },
            temp: if profile == 4 { 2 } else { 0 },
            fade_left: 0,
            fade: false,
            palette_disabled: false,
            marks: Vec::new(),
            pending: None,
            held: 0,
            party_count: 2,
            holding_allowed: true,
            writing_allowed: true,
            cancel_picker: false,
        }
    }
    fn poll(&mut self, name: &'static str, value: i32) -> i32 {
        if self.loader {
            self.marks.push(Mark::Query(name, value));
        }
        value
    }
}
impl Services for Leaves {
    fn effect(&mut self, effect: Effect) {
        let mark = match effect {
            Effect::SetMainCallback(Callback::WriteMailToGiveMon) => None,
            Effect::SetMainCallback(c) => Some(Mark::Callback(c)),
            Effect::EnterWriteMail { from_picker: false } => Some(Mark::Writer),
            Effect::FreePartyPointers => Some(Mark::Free("Party")),
            Effect::DestroyBagResources => Some(Mark::Free("Bag")),
            Effect::DestroyPouchResources => Some(Mark::Free("Pouch")),
            Effect::DestroyBagList | Effect::DestroyPouchList => Some(Mark::DestroyList),
            Effect::PrintBagCantWriteMail => Some(Mark::Message("CantWriteMail")),
            Effect::PrintBagNoPokemon | Effect::PrintPouchNoPokemon => {
                Some(Mark::Message("NoPokemon"))
            }
            Effect::PrintBagItemCantBeHeld | Effect::PrintPouchItemCantBeHeld => {
                Some(Mark::Message("ItemCantBeHeld"))
            }
            Effect::RunReadyTask(Task::GiveHoldItem) => Some(Mark::Child("GiveHoldItem")),
            Effect::RunReadyTask(Task::SwitchHoldItemsPrompt) => {
                Some(Mark::Child("SwitchHoldItemsPrompt"))
            }
            Effect::RunReadyTask(Task::TryCreateSelectionWindow) => {
                Some(Mark::Child("SelectionWindow"))
            }
            Effect::SetVBlankCallback(v) => Some(Mark::VBlank(v)),
            Effect::NullVideoCallbacks => Some(Mark::NullVideo),
            Effect::CreatePartyMonSprites(slot) => Some(Mark::MonSprite(slot)),
            Effect::RenderPartyBox(slot) => Some(Mark::MonBox(slot)),
            Effect::SetWin0V(y) => Some(Mark::WinV(y)),
            Effect::BeginPaletteFade { delay, start, end } => {
                self.fade = start != end;
                self.fade_left = if self.fade { 2 } else { 0 };
                Some(Mark::Fade(delay, start, end))
            }
            Effect::ResetPaletteFade => {
                self.fade = false;
                self.fade_left = 0;
                None
            }
            Effect::SetPaletteTransferDisabled(disabled) => {
                self.palette_disabled = disabled;
                None
            }
            Effect::RunTasks => Some(Mark::Tail("RunTasks")),
            Effect::AnimateSprites => Some(Mark::Tail("AnimateSprites")),
            Effect::BuildOamBuffer => Some(Mark::Tail("BuildOamBuffer")),
            Effect::DoScheduledBgCopies => Some(Mark::Tail("BgCopies")),
            Effect::UpdatePaletteFade => {
                if self.fade_left > 0 {
                    self.fade_left -= 1;
                    if self.fade_left == 0 {
                        self.fade = false;
                    }
                }
                Some(Mark::Tail("UpdatePaletteFade"))
            }
            Effect::LoadOam => Some(Mark::Tail("LoadOam")),
            Effect::ProcessSpriteCopyRequests => Some(Mark::Tail("SpriteCopies")),
            Effect::TransferPlttBuffer => Some(Mark::Tail("PaletteTransfer")),
            _ => None, // Opaque resource/child effects are explicitly not compared.
        };
        if let Some(mark) = mark {
            self.marks.push(mark);
        }
    }
    fn query(&mut self, query: Query) -> i32 {
        match query {
            Query::MenuHelpersShouldWaitForLinkRecv => {
                self.poll("recv", i32::from(self.profile == 6 && self.step <= 2))
            }
            Query::MenuHelpersIsLinkActive => self.poll("link", i32::from(self.profile == 5)),
            Query::IsActiveOverworldLinkBusy => {
                self.poll("busy", i32::from(self.profile == 6 && self.step <= 2))
            }
            Query::IsDma3ManagerBusyWithBgCopy => {
                let busy = self.dma > 0;
                if busy {
                    self.dma -= 1;
                }
                self.poll("dma", i32::from(busy))
            }
            Query::FreeTempTileDataBuffersIfPossible => {
                let busy = self.temp > 0;
                if busy {
                    self.temp -= 1;
                }
                self.poll("temp", i32::from(busy))
            }
            Query::AllocPartyInternal | Query::AllocBagDisplay | Query::AllocPouchResources => {
                i32::from(self.profile != 7)
            }
            Query::AllocPartyBg | Query::AllocBagBg => i32::from(self.profile != 8),
            Query::AllocBagListBuffers => i32::from(self.profile != 9),
            Query::AllocPouchListBuffers => i32::from(self.profile != 8 && self.profile != 9),
            Query::PaletteFadeActive => i32::from(self.fade),
            Query::PartySlotHasSpecies(slot) => i32::from(slot < 2),
            Query::PartyCount => self.party_count,
            Query::BagIsTutorial => i32::from((self.profile >> 1) & 1),
            Query::PlayerGender => i32::from(self.profile & 1),
            Query::PouchItemCount | Query::BagItemCount(_) => 10,
            Query::BagListRow(_) | Query::BagListScroll(_) => 0,
            Query::PouchListRow => 5,
            Query::PouchListScroll => 4,
            Query::HeldItem(_) => i32::from(self.held),
            Query::ItemImportance(item) => i32::from(ITEMS[usize::from(item.min(374)) * 44 + 24]),
            Query::ItemIsMail(item) => i32::from((121..=132).contains(&item)),
            Query::ItemPocket(item) => i32::from(ITEMS[usize::from(item.min(374)) * 44 + 26]),
            Query::IsWritingMailAllowed(_) => i32::from(self.writing_allowed),
            Query::IsHoldingItemAllowed(_) => i32::from(self.holding_allowed),
        }
    }
    fn run_ready_task(&mut self, task: Task) -> Action {
        if let Some(action) = self.pending.take() {
            return action;
        }
        match task {
            Task::TryCreateSelectionWindow => Action::SelectionWindowReady,
            Task::GiveHoldItem | Task::SwitchHoldItemsPrompt => Action::ChildContinue,
            Task::ChooseMon if self.cancel_picker => {
                self.cancel_picker = false;
                Action::CancelParty
            }
            _ => Action::None,
        }
    }
}

fn assert_snapshot(owner: &Owner, leaves: &Leaves, state: &Value, case: &str) {
    let n = |v: &Value| v.as_u64().unwrap();
    assert_eq!(
        owner.callback,
        if owner.callback == Callback::WriteMailToGiveMon {
            // Original CB2_GiveHoldItem calls controlled writer directly; the
            // C leaf leaves callback2 unchanged. Owner keeps the child marker.
            assert!(case.starts_with("party-bag-mail-direct"));
            assert_eq!(state["callback"], "CB2_GiveHoldItem");
            Callback::WriteMailToGiveMon
        } else {
            callback(state["callback"].as_str().unwrap())
        },
        "CB2 {case} step{}",
        leaves.step
    );
    assert_eq!(
        u64::from(owner.main_state),
        n(&state["state"]),
        "main.state {case} step{}",
        leaves.step
    );
    assert_eq!(
        owner.vblank,
        vblank(state["vblank"].as_str().unwrap()),
        "VBlank {case} step{}",
        leaves.step
    );
    assert_eq!(
        leaves.fade,
        n(&state["fade_active"]) != 0,
        "fade gate {case} step{}",
        leaves.step
    );
    assert_eq!(
        leaves.palette_disabled,
        n(&state["palette_disabled"]) != 0,
        "palette transfer {case} step{}",
        leaves.step
    );
    assert_eq!(
        u64::from(owner.context.selected_item),
        n(&state["selected_item"])
    );
    let p = &state["party"];
    assert_eq!(
        (
            owner.context.party.menu_type,
            owner.context.party.layout,
            owner.context.party.action,
            owner.context.party.slot,
            owner.context.party.bag_item
        ),
        (
            n(&p["type"]) as u8,
            n(&p["layout"]) as u8,
            n(&p["action"]) as u8,
            n(&p["slot"]) as u8,
            n(&p["bag_item"]) as u16
        ),
        "persistent Party {case}"
    );
    assert_eq!(
        owner.context.party.exit_callback,
        callback(p["exit"].as_str().unwrap())
    );
    let b = &state["bag"];
    assert_eq!(owner.context.bag.pocket, n(&b["pocket"]) as u8);
    assert_eq!(owner.context.bag.bag_open, n(&b["open"]) != 0);
    assert_eq!(
        owner.context.bag.callback,
        callback(b["callback"].as_str().unwrap())
    );
    let location = match n(&b["location"]) {
        0 => BagLocation::Field,
        1 => BagLocation::Party,
        3 => BagLocation::ItemPc,
        6 => BagLocation::OldMan,
        v => BagLocation::Other(v as u8),
    };
    assert_eq!(owner.context.bag.location, location);
    for i in 0..3 {
        assert_eq!(owner.context.bag.scroll[i], n(&b["scroll"][i]) as u16);
        assert_eq!(owner.context.bag.cursor[i], n(&b["row"][i]) as u16);
    }
    let p = &state["pouch"];
    let kind = match n(&p["type"]) {
        0 => PouchKind::Normal,
        1 => PouchKind::FromPartyGive,
        v => PouchKind::Other(v as u8),
    };
    assert_eq!(owner.context.pouch.kind, kind);
    assert_eq!(owner.context.pouch.allow_select, n(&p["allow_select"]) != 0);
    assert_eq!(owner.context.pouch.row, n(&p["row"]) as u16);
    assert_eq!(owner.context.pouch.scroll, n(&p["scroll"]) as u16);
    assert_eq!(
        owner.context.pouch.saved_callback,
        callback(p["saved_callback"].as_str().unwrap())
    );
    let tasks = state["tasks"].as_array().unwrap();
    let native_win = tasks.iter().find(|t| t["fn"] == "Task_AnimateWin0v");
    assert_eq!(
        owner.win0.is_some(),
        native_win.is_some(),
        "WIN0 task {case} step{}",
        leaves.step
    );
    if let Some(w) = native_win {
        let win = owner.win0.unwrap();
        assert_eq!(i64::from(win.position), w["data"][0].as_i64().unwrap());
        assert_eq!(i64::from(win.speed), w["data"][1].as_i64().unwrap());
    }
    if !in_loader(owner.callback) {
        let native = tasks.iter().find(|t| t["fn"] != "Task_AnimateWin0v");
        let native_name = native.map(|t| t["fn"].as_str().unwrap());
        let task = match native_name {
            None => Task::None,
            Some("CursorCB_Give" | "Task_HandleSelectionMenuInput") => Task::SelectionInput,
            Some("Task_HandleChooseMonInput") => Task::ChooseMon,
            Some("Task_BagMenu_HandleInput") => Task::BagInput,
            Some("Task_BerryPouchMain") => Task::PouchInput,
            Some("Task_ClosePartyMenuAndSetCB2") => Task::CloseParty,
            Some("ItemMenu_StartFadeToExitCallback") => Task::StartBagExit,
            Some("Task_ItemMenu_WaitFadeAndSwitchToExitCallback") => Task::WaitBagExit,
            Some("BerryPouch_StartFadeToExitCallback") => Task::StartPouchExit,
            Some("Task_BerryPouchFadeToExitCallback") => Task::WaitPouchExit,
            Some("Task_ItemContextMenuByLocation" | "Task_ItemMenuAction_Give") => Task::BagContext,
            Some(
                "Task_NormalContextMenu"
                | "Task_BerryPouch_Give"
                | "Task_ContextMenu_FromPartyGiveMenu",
            ) => Task::PouchContext,
            Some("Task_GiveHoldItem") => Task::GiveHoldItem,
            Some("Task_SwitchHoldItemsPrompt") => Task::SwitchHoldItemsPrompt,
            Some("Task_TryCreateSelectionWindow") => Task::TryCreateSelectionWindow,
            Some("Task_UpdateHeldItemSprite" | "Task_SwitchItemsYesNo") => Task::ItemChild,
            other => panic!("unexpected native route task {other:?}"),
        };
        // Print helpers are controlled leaves. Native pointers stay in the
        // caller until their real printer callback would finish. Owner exposes
        // the child ownership explicitly; no printer timing is asserted here.
        let message_leaf = match owner.task {
            Task::BagWaitMessage => matches!(
                native_name,
                Some("Task_ItemContextMenuByLocation" | "Task_ItemMenuAction_Give")
            ),
            Task::PouchWaitMessage => matches!(
                native_name,
                Some("Task_ContextMenu_FromPartyGiveMenu" | "Task_BerryPouch_Give")
            ),
            _ => false,
        };
        assert!(
            message_leaf || owner.task == task,
            "native task {case} step{}: actual {:?}, original {native_name:?} projected {task:?}",
            leaves.step,
            owner.task
        );
    }
    let compare_sub = match owner.callback {
        Callback::InitParty => matches!(owner.main_state, 8 | 15 | 16),
        Callback::InitBag | Callback::InitPouch => owner.main_state == 8,
        _ => false,
    };
    if compare_sub {
        assert_eq!(
            u64::from(owner.sub_state),
            n(&state["loader_sub_state"]),
            "active loader substate {case}"
        );
    }
}

/// This uses the same declared inputs as oracle.c's party_routes and
/// normal_give_routes. Fixture operations record inputs between CB2 calls;
/// no production result supplies an action or the expected state.
fn fixture_action(row: &Value) -> Option<Action> {
    match row["op"].as_str()? {
        "FixtureListResult" => {
            let source = row["args"].as_str().unwrap();
            Some(match source {
                "bag" if row["v"][0] == -2 => Action::CancelBag,
                "bag" => Action::SelectBagItem(row["v"][1].as_u64().unwrap() as u16),
                "pouch" if row["v"][0] == -2 => Action::CancelPouch,
                "pouch" => Action::SelectPouchItem(row["v"][1].as_u64().unwrap() as u16),
                "normal-bag" => Action::SelectBagItem(13),
                "normal-pouch" => Action::SelectPouchItem(142),
                other => panic!("unexpected original fixture input {other}"),
            })
        }
        "FixtureContextGive" => Some(match row["args"].as_str().unwrap() {
            "bag" => Action::NormalBagGive,
            "pouch" => Action::NormalPouchGive,
            other => panic!("unexpected original fixture context {other}"),
        }),
        _ => None,
    }
}

#[test]
fn party_bag_parent_original_all24_routes_keep_selected_mon_callbacks_context_and_exit_order() {
    let mut cases: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for line in TRACE.lines() {
        let row: Value = serde_json::from_str(line).unwrap();
        let name = row["case"].as_str().unwrap();
        if !name.starts_with("loader-") {
            cases.entry(name.to_owned()).or_default().push(row);
        }
    }
    assert_eq!(cases.len(), 24);
    let mut compared_steps = 0;
    for (name, rows) in cases {
        let from_party = name.starts_with("party-");
        let normal_pouch = name.starts_with("normal-pouch-");
        let profile = if name.ends_with("busy1") { 4 } else { 0 };
        let mut context = Context::default();
        context.party.slot = 1;
        context.party.exit_callback = Callback::Host(1);
        context.bag.location = BagLocation::Field;
        context.bag.pocket = if from_party {
            u8::from(name.contains("-pouch-") || name.contains("-key-"))
        } else {
            1
        };
        context.bag.callback = Callback::Host(2);
        context.pouch.saved_callback = Callback::Host(2);
        context.pouch.scroll = 4;
        context.pouch.row = 5;
        context.pouch.allow_select = true;
        let mut owner = Owner::new(context, Callback::Host(0));
        let mut host = Leaves::new(profile);
        host.held = if name.contains("-switch-") { 14 } else { 0 };
        host.holding_allowed = !name.contains("-forbidden-");
        host.writing_allowed = !name.contains("-mail-refuse-");
        host.party_count = if name.ends_with("party0") { 0 } else { 2 };
        host.cancel_picker = name.ends_with("party2");
        if from_party {
            owner.callback = Callback::RunParty;
            owner.task = Task::SelectionInput;
            owner.vblank = Some(Screen::Party);
            host.pending = Some(Action::PartyItemGive);
        } else if normal_pouch {
            owner.init_pouch(
                Some(PouchKind::Normal),
                Some(Callback::Host(2)),
                Some(true),
                &mut host,
            );
        } else {
            owner.init_bag(
                Some(BagLocation::Field),
                None,
                Some(Callback::Host(2)),
                &mut host,
            );
        }
        let initial: Vec<_> = rows.iter().filter(|r| r["step"] == 0).collect();
        assert_eq!(host.marks, expected_marks(&initial, false), "entry {name}");
        host.marks.clear();
        let mut steps: BTreeMap<u32, Vec<&Value>> = BTreeMap::new();
        for row in &rows {
            let step = row["step"].as_u64().unwrap() as u32;
            if step > 0 {
                steps.entry(step).or_default().push(row);
            }
        }
        for (step, records) in steps {
            let Some(before) = records.iter().find(|r| r["snapshot"] == "before") else {
                continue;
            };
            let after = records.iter().find(|r| r["snapshot"] == "after").unwrap();
            host.step = step;
            host.loader = in_loader(owner.callback);
            assert_snapshot(&owner, &host, before, &name);
            host.marks.clear();
            owner.main_callback(&mut host);
            assert_snapshot(&owner, &host, after, &name);
            owner.vblank_callback(&mut host);
            assert_eq!(
                host.marks,
                expected_marks(&records, host.loader),
                "ordered original ops {name} callback{step}"
            );
            for row in records {
                if let Some(action) = fixture_action(row) {
                    assert!(host.pending.is_none(), "unconsumed original input {name}");
                    host.pending = Some(action);
                }
            }
            compared_steps += 1;
        }
        assert!(host.pending.is_none(), "unused fixture input {name}");
    }
    assert_eq!(compared_steps, 640);
}
