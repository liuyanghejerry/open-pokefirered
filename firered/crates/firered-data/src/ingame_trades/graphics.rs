//! Wireless Game Boy Advance backgrounds, trade sprites and animation tables (BPRE v1.0).
const GRAPHICS: &[u8] = include_bytes!("../../../../assets/trade_animation.bin");

#[derive(Clone, Copy)]
pub enum Art {
    AffineTiles,
    AffineMap,
    ConsoleMap,
    CloseupMap,
    SignalTiles,
    SignalMap,
    OutboundPalette,
    InboundPalette,
    BallTiles,
    BallPalette,
    GlowTiles,
    CoreTiles,
    ScreenTiles,
    LinkPalette,
    ScreenPalette,
    CoreFlashPalette,
    BallVelocity,
    SignalSteps,
}

impl Art {
    pub fn bytes(self) -> &'static [u8] {
        let offset = |section: usize| {
            u32::from_le_bytes(GRAPHICS[section * 4..section * 4 + 4].try_into().unwrap()) as usize
        };
        let section = self as usize;
        &GRAPHICS[offset(section)..offset(section + 1)]
    }
}
