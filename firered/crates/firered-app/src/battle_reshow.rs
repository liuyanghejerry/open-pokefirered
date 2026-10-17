//! Native Summary saved callback/Reshow resources; complete MoveEnd is separate.
pub(crate) mod hardware;mod control;pub(crate) use control::{Reshow,ReshowServices};
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub(crate) enum VBlank{#[default] Summary,None,Battle}
#[derive(Default)]
pub(crate) struct Video{pub vblank:VBlank,pub hblank:bool,pub help_context:&'static str}
