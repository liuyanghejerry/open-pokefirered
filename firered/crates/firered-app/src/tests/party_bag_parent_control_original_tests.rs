//! Thirty native loader cases replayed against independently executed C.
//! The fixture also contains 24 parent-route cases; this driver does NOT claim
//! those route cases are production-compared. Their raw traces remain evidence.
use super::{
    Action, BagLocation, Callback, Context, Effect, Owner, PouchKind, Query, Screen, Services, Task,
};
use serde_json::Value;
use std::collections::BTreeMap;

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
        other => panic!("unexpected loader callback {other}"),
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
            Effect::SetMainCallback(c) => Some(Mark::Callback(c)),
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
            Query::PartyCount => 2,
            Query::BagIsTutorial => i32::from((self.profile >> 1) & 1),
            Query::PlayerGender => i32::from(self.profile & 1),
            Query::PouchItemCount | Query::BagItemCount(_) => 10,
            Query::BagListRow(_) | Query::BagListScroll(_) => 0,
            Query::PouchListRow => 5,
            Query::PouchListScroll => 4,
            Query::HeldItem(_) | Query::ItemImportance(_) => 0,
            Query::ItemIsMail(_) => 0,
            Query::ItemPocket(_) => 1,
            Query::IsWritingMailAllowed(_) | Query::IsHoldingItemAllowed(_) => 1,
        }
    }
    fn run_ready_task(&mut self, _task: Task) -> Action {
        Action::None
    }
}

fn assert_snapshot(owner: &Owner, leaves: &Leaves, state: &Value, case: &str) {
    let n = |v: &Value| v.as_u64().unwrap();
    assert_eq!(
        owner.callback,
        callback(state["callback"].as_str().unwrap()),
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
        let task = match native.map(|t| t["fn"].as_str().unwrap()) {
            None => Task::None,
            Some("Task_HandleChooseMonInput") => Task::ChooseMon,
            Some("Task_BagMenu_HandleInput") => Task::BagInput,
            Some("Task_BerryPouchMain") => Task::PouchInput,
            Some("Task_ExitPartyMenu") => Task::ExitPartyFailure,
            Some("Task_WaitFadeOutOfBagMenu") => Task::ExitBagFailure,
            Some("Task_AbortBerryPouchLoading_WaitFade") => Task::ExitPouchFailure,
            other => panic!("unexpected loader task {other:?}"),
        };
        assert_eq!(owner.task, task, "native task {case} step{}", leaves.step);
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

#[test]
fn party_bag_parent_original_all30_loader_cases_keep_callback_boundaries_context_busy_and_tail_order(
) {
    let mut cases: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for line in TRACE.lines() {
        let row: Value = serde_json::from_str(line).unwrap();
        let name = row["case"].as_str().unwrap();
        if name.starts_with("loader-") {
            cases.entry(name.to_owned()).or_default().push(row);
        }
    }
    assert_eq!(cases.len(), 30);
    let mut compared_steps = 0;
    for (name, rows) in cases {
        let parts: Vec<_> = name.split('-').collect();
        let screen = parts[1].parse::<u8>().unwrap();
        let profile = parts[3].parse::<u8>().unwrap();
        let mut context = Context::default();
        context.party.slot = 1;
        context.party.exit_callback = Callback::Host(1);
        context.bag.location = BagLocation::Field;
        context.bag.pocket = 1;
        context.bag.callback = Callback::Host(2);
        context.pouch.saved_callback = Callback::Host(2);
        context.pouch.scroll = 4;
        context.pouch.row = 5;
        context.pouch.allow_select = true;
        let mut owner = Owner::new(context, Callback::Host(0));
        let mut host = Leaves::new(profile);
        match screen {
            0 => owner.init_party(
                0,
                Some(0),
                0,
                true,
                0,
                Task::ChooseMon,
                Callback::Host(1),
                &mut host,
            ),
            1 => owner.init_bag(
                Some(BagLocation::Party),
                None,
                Some(Callback::Host(2)),
                &mut host,
            ),
            2 => owner.init_pouch(None, None, None, &mut host),
            _ => unreachable!(),
        }
        let initial: Vec<_> = rows.iter().filter(|r| r["step"] == 0).collect();
        assert_eq!(
            host.marks,
            expected_marks(&initial, false),
            "initial native entry {name}"
        );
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
            compared_steps += 1;
        }
    }
    assert!(compared_steps > 100);
}
