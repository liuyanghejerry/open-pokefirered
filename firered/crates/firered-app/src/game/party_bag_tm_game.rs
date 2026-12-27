//! Actual Game services for the native TM CASE give leaf.
use super::*;
use crate::party_bag_tm::{
    Effect as TmEffect, Input as TmInput, Outcome, Query as TmQuery, Services as TmServices,
    TmCaseLeaf, TmContext,
};
use crate::storage_item_bag::{sort_physical, BagRow};
use firered_data::ItemDb;
use std::collections::{BTreeMap, VecDeque};

macro_rules! tm_asset {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../../../../assets/recreation-storage-items/effects/baggraphics/assets/",
            $name
        ))
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Resource {
    Dynamic,
    Bg0Map,
    Bg1Map,
    Bg2Map,
    BgTiles,
    BgPalette,
    DiscTiles,
    DiscPalettes,
    Window(u8),
    ListItems,
    ListStrings,
}
#[derive(Clone, Debug)]
struct CopyJob {
    resource: Resource,
    bytes: Vec<u8>,
}

/// Host allocation roles use host data representation. Their lengths are not
/// claims about sizeof an ARM pointer-bearing original struct.
#[derive(Default)]
struct TmRuntime {
    memory: BTreeMap<Resource, Vec<u8>>,
    committed: BTreeMap<Resource, Vec<u8>>,
    pending: VecDeque<CopyJob>,
    scheduled: [bool; 3],
    temporary: Option<Vec<u8>>,
    rows: Vec<BagRow>,
    failure: Option<String>,
    callback: Option<crate::party_bag_parent::Callback>,
    use_party_callback: bool,
    effects: u64,
    dma_copies: u64,
    dma_bytes: u64,
    last_effects: VecDeque<String>,
}
impl TmRuntime {
    fn allocate(&mut self, resource: Resource, length: usize) -> bool {
        let mut bytes = Vec::new();
        if let Err(error) = bytes.try_reserve_exact(length) {
            self.failure = Some(format!("{resource:?}: {error}"));
            return false;
        }
        bytes.resize(length, 0);
        self.memory.insert(resource, bytes);
        true
    }
    fn set_bytes(&mut self, resource: Resource, bytes: &[u8]) {
        if self.allocate(resource, bytes.len()) {
            self.memory
                .get_mut(&resource)
                .unwrap()
                .copy_from_slice(bytes);
        }
    }
    fn queue(&mut self, resource: Resource, bytes: &[u8]) {
        let mut data = Vec::new();
        if let Err(error) = data.try_reserve_exact(bytes.len()) {
            self.failure = Some(format!("queued {resource:?}: {error}"));
            return;
        }
        data.extend_from_slice(bytes);
        self.pending.push_back(CopyJob {
            resource,
            bytes: data,
        });
    }
    fn record(&mut self, effect: TmEffect) {
        self.effects = self.effects.wrapping_add(1);
        self.last_effects.push_back(format!("{effect:?}"));
        if self.last_effects.len() > 48 {
            self.last_effects.pop_front();
        }
    }
    fn interrupt_copies(&mut self) {
        while let Some(job) = self.pending.pop_front() {
            self.dma_copies += 1;
            self.dma_bytes += job.bytes.len() as u64;
            self.committed.insert(job.resource, job.bytes);
        }
    }
    fn graphics_committed(&self) -> bool {
        self.failure.is_none()
            && [
                Resource::BgTiles,
                Resource::Bg1Map,
                Resource::Bg2Map,
                Resource::BgPalette,
                Resource::DiscTiles,
                Resource::DiscPalettes,
            ]
            .into_iter()
            .all(|resource| self.committed.contains_key(&resource))
    }
    fn sort_tm(&mut self, game: &mut FireRedGame, operation: u8) {
        let positions: Vec<usize> = game
            .bag
            .slots
            .iter()
            .enumerate()
            .filter(|(_, (name, _))| {
                game.items.get(name).and_then(|item| item.pocket.as_deref()) == Some("TM_CASE")
            })
            .map(|(index, _)| index)
            .collect();
        if positions.len() > 58 {
            self.failure = Some("TM pocket exceeds the original58 physical slots".into());
            return;
        }
        let mut pool: Vec<(BagRow, (String, u16))> = positions
            .iter()
            .map(|&index| {
                let pair = game.bag.slots[index].clone();
                (
                    BagRow {
                        item_id: game.items.index_of(&pair.0).unwrap_or(0) as u16,
                        quantity: pair.1,
                    },
                    pair,
                )
            })
            .collect();
        let mut holes: Vec<usize> = game
            .bag
            .physical_holes
            .iter()
            .filter(|hole| hole.pocket == "TM_CASE")
            .map(|hole| hole.index)
            .collect();
        holes.sort_unstable();
        holes.dedup();
        if holes.iter().any(|index| *index >= 58) || pool.len() + holes.len() > 58 {
            self.failure = Some(
                "TM entries/physical holes exceed the original58-slot domain; Bag preserved".into(),
            );
            return;
        }
        let mut cursor = 0;
        let mut physical = Vec::with_capacity(58);
        for index in 0..58 {
            let row = if holes.contains(&index) {
                None
            } else {
                let row = pool.get(cursor).map(|entry| entry.0);
                cursor += usize::from(row.is_some());
                row
            };
            physical.push(row.unwrap_or(BagRow {
                item_id: 0,
                quantity: 0,
            }));
        }
        if !sort_physical(&mut physical, operation) {
            self.failure =
                Some("Original full TM/no-HM sort has undefined negative-copy seed".into());
            return;
        }
        let reordered: Vec<(String, u16)> = physical
            .iter()
            .filter(|row| row.item_id != 0)
            .filter_map(|row| {
                let found = pool.iter().position(|(before, _)| before == row)?;
                Some(pool.remove(found).1)
            })
            .collect();
        for (index, pair) in positions.iter().copied().zip(reordered.iter().cloned()) {
            game.bag.slots[index] = pair;
        }
        for &index in positions.iter().skip(reordered.len()).rev() {
            game.bag.slots.remove(index);
        }
        game.bag.clear_pocket_holes("TM_CASE");
        self.rows = physical
            .into_iter()
            .take_while(|row| row.item_id != 0)
            .collect();
    }
}

struct TmAdapter<'a> {
    game: &'a mut FireRedGame,
    runtime: &'a mut TmRuntime,
}
impl TmServices for TmAdapter<'_> {
    fn query(&mut self, query: TmQuery) -> i32 {
        match query {
            TmQuery::AllocDynamicResources => i32::from(self.runtime.allocate(
                Resource::Dynamic,
                std::mem::size_of::<TmContext>() + 4 * std::mem::size_of::<i16>(),
            )),
            // Link content is deferred; this production game has no active
            // overworld-link receiver. The controlled C oracle tests both gates.
            TmQuery::IsActiveOverworldLinkBusy | TmQuery::MenuHelpersIsLinkActive => 0,
            TmQuery::FreeTempTileDataBuffersIfPossible => {
                if self
                    .runtime
                    .pending
                    .iter()
                    .any(|copy| copy.resource == Resource::BgTiles)
                {
                    1
                } else {
                    self.runtime.temporary = None;
                    0
                }
            }
            TmQuery::PlayerGender => i32::from(self.game.player_female),
            TmQuery::TextSpeed => i32::from(self.game.text_speed),
            TmQuery::PartyCount => self.game.party.len() as i32,
            TmQuery::InUnionRoom => i32::from(self.game.map.name().contains("UnionRoom")),
            TmQuery::WindowFrame => i32::from(self.game.frame_type),
            TmQuery::ItemCount => self.runtime.rows.len() as i32,
            TmQuery::ItemAt(index) => self
                .runtime
                .rows
                .get(index)
                .map_or(0, |row| i32::from(row.item_id)),
            TmQuery::QuantityAt(index) => self
                .runtime
                .rows
                .get(index)
                .map_or(0, |row| i32::from(row.quantity)),
        }
    }
    fn effect(&mut self, effect: TmEffect) {
        use TmEffect::*;
        self.runtime.record(effect);
        match effect {
            ResetBufferPointersNoFree => {
                self.runtime.memory.clear();
                self.runtime.pending.clear();
                self.runtime.scheduled = [false; 3];
                self.runtime.temporary = None;
                self.runtime.rows.clear();
                self.runtime.failure = None;
                self.runtime.callback = None;
                self.runtime.use_party_callback = false;
            }
            LoadBgTemplates => {
                for resource in [Resource::Bg0Map, Resource::Bg1Map, Resource::Bg2Map] {
                    self.runtime.allocate(resource, 0x800);
                }
                self.runtime.scheduled[1] = true;
                self.runtime.scheduled[2] = true;
            }
            InitWindowTemplatesAndPals => {
                // Original nine WindowTemplates, each tile consumes32 bytes.
                for (index, tiles) in [
                    19 * 10,
                    18 * 8,
                    15 * 4,
                    10 * 2,
                    5 * 6,
                    5 * 6,
                    26 * 4,
                    12 * 4,
                    8 * 3,
                ]
                .into_iter()
                .enumerate()
                {
                    self.runtime
                        .allocate(Resource::Window(index as u8), tiles * 32);
                }
                self.runtime.set_bytes(
                    Resource::BgPalette,
                    tm_asset!("standard_menu_palette.gbapal"),
                );
            }
            ResetTempTileDataBuffers => self.runtime.temporary = None,
            DecompressTilesToVram => {
                let raw = tm_asset!("gTMCase_Gfx.4bpp");
                self.runtime.temporary = Some(raw.to_vec());
                self.runtime.queue(Resource::BgTiles, raw);
            }
            DecompressBackgroundTilemap => self
                .runtime
                .set_bytes(Resource::Bg2Map, tm_asset!("gTMCaseMenu_Tilemap.bin")),
            DecompressForegroundTilemap => self
                .runtime
                .set_bytes(Resource::Bg1Map, tm_asset!("gTMCase_Tilemap.bin")),
            LoadBgPalette { female } => {
                let raw = if female {
                    &tm_asset!("gTMCaseMenu_Female_Pal.gbapal")[..]
                } else {
                    &tm_asset!("gTMCaseMenu_Male_Pal.gbapal")[..]
                };
                self.runtime.set_bytes(Resource::BgPalette, raw);
                self.runtime.queue(Resource::BgPalette, raw);
            }
            LoadDiscSpriteSheet => self
                .runtime
                .queue(Resource::DiscTiles, tm_asset!("gTMCaseDisc_Gfx.4bpp")),
            LoadDiscTypePalettes => {
                let mut palettes = tm_asset!("gTMCaseDiscTypes1_Pal.gbapal").to_vec();
                palettes.extend_from_slice(tm_asset!("gTMCaseDiscTypes2_Pal.gbapal"));
                self.runtime.queue(Resource::DiscPalettes, &palettes);
            }
            SortPocketAndPlaceHmsFirst => self.runtime.sort_tm(self.game, 2),
            CountTms => self.runtime.sort_tm(self.game, 0),
            CreateListBuffers => {
                self.runtime.allocate(
                    Resource::ListItems,
                    (58 + 1) * std::mem::size_of::<BagRow>(),
                );
                self.runtime
                    .allocate(Resource::ListStrings, self.runtime.rows.len() * 29);
            }
            InitListItems => {
                if let Some(bytes) = self.runtime.memory.get_mut(&Resource::ListItems) {
                    for (row, out) in self.runtime.rows.iter().zip(bytes.chunks_exact_mut(4)) {
                        out[..2].copy_from_slice(&row.item_id.to_le_bytes());
                        out[2..4].copy_from_slice(&row.quantity.to_le_bytes());
                    }
                }
            }
            InitList { .. } | PrintTitle | DrawMoveInfoLabels => self.runtime.scheduled[0] = true,
            PrintErrorItemCantBeHeld(_) => {
                self.game.native_enable_text_speedup();
                self.runtime.scheduled[1] = true
            }
            ClearMessageAndRestoreList | SetDescriptionShade(_) => {
                self.runtime.scheduled[1] = true
            }
            PrintErrorNoPokemon => self.game.native_enable_text_speedup(),
            DoScheduledBgCopies => {
                for index in 0..3 {
                    if self.runtime.scheduled[index] {
                        let resource =
                            [Resource::Bg0Map, Resource::Bg1Map, Resource::Bg2Map][index];
                        if let Some(data) = self.runtime.memory.get(&resource).cloned() {
                            self.runtime.queue(resource, &data);
                        }
                        self.runtime.scheduled[index] = false;
                    }
                }
            }
            PlaySelect => {
                self.game.sfx.play(firered_data::sfx::SE_SELECT);
            }
            SetParentCallback(callback) => self.runtime.callback = Some(callback),
            SetUsePartyCallback => self.runtime.use_party_callback = true,
            DestroyBuffers => {
                self.runtime.memory.clear();
                self.runtime.temporary = None;
                self.runtime.pending.clear();
                self.runtime.scheduled = [false; 3];
            }
            // These services are performed by TmCaseLeaf's real portable
            // sprite, palette, list and MailMessage owners. Do not duplicate
            // their clocks or claim this decoded-asset binding is a GBA PPU.
            ResetDynamicResources
            | SetMainCallback(_)
            | NullVideoCallbacks
            | ClearScheduledBgCopies
            | ScanlineEffectStop
            | FreeAllSpritePalettes
            | ResetPaletteFade
            | ResetSpriteData
            | ResetTasks
            | InitListPositions
            | UpdateVisualOffset
            | CreateListInputTask
            | CreateScrollArrows
            | RemoveScrollArrows
            | CreateDiscSprite(_)
            | BlendAllBlack
            | BeginPaletteFade { .. }
            | SetVBlankCallback(_)
            | RunTasks
            | AnimateSprites
            | BuildOamBuffer
            | UpdatePaletteFade
            | LoadOam
            | ProcessSpriteCopyRequests
            | TransferPlttBuffer
            | PrintSelectedCursor
            | ChangeTask(_)
            | DestroyListAndSavePosition
            | DestroyTask
            | SetExitOverride(_)
            | RunTextPrinters
            | DelegateSelected { .. }
            | OpenFieldContext { .. }
            | CloseFieldContext
            | SetTmHmUseCallback => {}
        }
    }
    fn should_yield_init(&mut self) -> bool {
        !self.runtime.pending.is_empty()
    }
}

pub(super) struct GameTm {
    leaf: TmCaseLeaf,
    runtime: TmRuntime,
}
impl GameTm {
    pub(super) fn enter(game: &mut FireRedGame, context: TmContext, selected: u16) -> Self {
        game.native_set_text_auto_scroll(false); // InitTMCase
        let mut result = Self {
            leaf: TmCaseLeaf::new(context),
            runtime: TmRuntime::default(),
        };
        result.leaf.set_selected_item(selected);
        result.leaf.enter(&mut TmAdapter {
            game,
            runtime: &mut result.runtime,
        });
        // Field Bag already set BAG help context; retain that exact owner.
        game.help.set_context(9);
        result
    }
    pub(super) fn mode(&self) -> crate::party_bag_tm::Mode { self.leaf.context().mode }
    pub(super) fn take_sale_selection(&mut self) -> Option<u16> { self.leaf.take_sale_selection() }
    pub(super) fn refresh_after_sale(&mut self, game: &mut FireRedGame) {
        self.leaf.refresh_after_sale(&mut TmAdapter { game, runtime: &mut self.runtime });
        game.bag_menu_memory.tm=self.leaf.context().position;
    }
    pub(super) fn resume_sale_list(&mut self, game: &mut FireRedGame) {
        self.leaf.resume_sale_list(&mut TmAdapter { game, runtime: &mut self.runtime });
        game.bag_menu_memory.tm=self.leaf.context().position;
    }
    pub(super) fn reopen(&mut self, game: &mut FireRedGame) {
        game.native_set_text_auto_scroll(false);
        self.leaf.reopen(
            None,
            None,
            None,
            &mut TmAdapter {
                game,
                runtime: &mut self.runtime,
            },
        );
    }
    pub(super) fn tick(&mut self, game: &mut FireRedGame, input: &InputState) -> Option<Outcome> {
        let outcome=self.leaf.main_callback(
            TmInput {
                new_keys: input.pressed_mask(),
                repeated_keys: repeated_keys(),
                held_keys: input.raw_current(),
            },
            &mut TmAdapter {
                game,
                runtime: &mut self.runtime,
            },
        );
        game.bag_menu_memory.tm=self.leaf.context().position;
        outcome
    }
    pub(super) fn vblank(&mut self, game: &mut FireRedGame) {
        // DMA/temp-tile completion is an interrupt service even while the menu
        // loader installed NULL video callbacks. It is driven by real pending
        // byte copies, not a fixed number of guessed loader frames.
        self.leaf.vblank_callback(&mut TmAdapter {
            game,
            runtime: &mut self.runtime,
        });
        self.runtime.interrupt_copies();
    }
    pub(super) fn draw(&self, fb: &mut FrameBuffer, items: &ItemDb) {
        if self.runtime.graphics_committed() {
            self.leaf.draw(fb, items);
        } else {
            fb.clear(Rgba::BLACK);
        }
    }
    pub(super) fn context(&self) -> TmContext {
        self.leaf.context()
    }
    pub(super) fn ready(&self) -> bool {
        self.leaf.ready() && self.runtime.failure.is_none() && self.runtime.pending.is_empty()
    }
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"leaf":self.leaf.debug(),"resources":{
            "allocated_roles":self.runtime.memory.keys().map(|key|format!("{key:?}")).collect::<Vec<_>>(),
            "committed_roles":self.runtime.committed.keys().map(|key|format!("{key:?}")).collect::<Vec<_>>(),
            "pending_jobs":self.runtime.pending.len(),"temp_bytes":self.runtime.temporary.as_ref().map_or(0,Vec::len),
            "dma_copies":self.runtime.dma_copies,"dma_bytes":self.runtime.dma_bytes,
            "effects":self.runtime.effects,"last_effects":self.runtime.last_effects,
            "graphics_committed":self.runtime.graphics_committed(),"failure":self.runtime.failure,
            "parent_callback":if self.runtime.use_party_callback {Some("CB2_ShowPartyMenuForItemUse".into())}
                else {self.runtime.callback.map(|callback|format!("{callback:?}"))},
            "scope":"portable decoded assets with actual allocation/copy queues; no ARM/PPU-cycle timing claim"}})
    }
}
