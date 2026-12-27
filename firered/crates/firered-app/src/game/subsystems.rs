//! Cohesive domain subsystem state owners extracted from [`FireRedGame`].
//!
//! Groups tightly coupled domain fields (Studio authoring overrides, script debugger/tracer,
//! out-of-process debug harness input queue, and handwritten Move Maniac state) into typed,
//! heap-allocated subsystem structs so `FireRedGame` avoids scattering transient flags and
//! cold authoring buffers across its root struct layout.

use super::*;

/// Compatibility state for handwritten Move Maniac content (`move_relearner.rs`).
/// Original BPRE script specials own their state in `native_move_relearner` instead.
#[derive(Clone, Debug, Default)]
pub(crate) struct HandwrittenManiacState {
    pub(crate) pick: Option<usize>,
    pub(crate) list: Vec<String>,
    pub(crate) pending: Option<(usize, String)>,
    pub(crate) pending_summary: bool,
    pub(crate) learned: Option<(usize, String)>,
}

/// Interactive script debugger, trace ring-buffer, watch list, and breakpoint state.
#[derive(Clone, Debug, Default)]
pub(crate) struct ScriptDebuggerState {
    pub(crate) trace: Option<std::collections::VecDeque<serde_json::Value>>,
    pub(crate) trace_watch: Vec<String>,
    pub(crate) trace_sequence: u64,
    pub(crate) trace_branch: Option<bool>,
    pub(crate) paused: bool,
    pub(crate) step: bool,
    pub(crate) advance: Option<(&'static str, usize)>,
    pub(crate) skip_breakpoint: bool,
    pub(crate) breakpoints: Vec<(String, String, usize)>,
}

/// Out-of-process TCP debug-server input queue and `--save` target path.
#[derive(Clone, Debug, Default)]
pub struct DebugHarnessState {
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) inputs: Vec<Vec<GbButton>>,
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) last_input: u16,
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub(crate) pressing: bool,
    #[cfg(feature = "std")]
    #[cfg_attr(not(feature = "debug-server"), allow(dead_code))]
    pub save_path: Option<std::path::PathBuf>,
}

/// Studio content-editor draft overrides, live UI state, and preview asset bindings.
#[derive(Default)]
pub(crate) struct StudioOverrides {
    pub(crate) scene_draft: Option<std::sync::Arc<studio_scene_preview::DraftScene>>,
    pub(crate) scene_error: Option<String>,
    pub(crate) interface: Option<crate::studio_ui::InterfaceState>,
    pub(crate) map_music: std::collections::BTreeMap<String, Option<String>>,
    pub(crate) card_layout: Option<std::sync::Arc<crate::studio_ui::CardLayout>>,
    pub(crate) card_assets: Option<std::sync::Arc<firered_data::studio_graphics::PreviewSprites>>,
    pub(crate) npc_assets: Option<std::sync::Arc<firered_data::studio_graphics::PreviewSprites>>,
    pub(crate) map_events: std::collections::BTreeMap<String, MapEvents>,
}
