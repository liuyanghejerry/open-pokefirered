//! Original PC release services. One scanner call and one sprite pass are
//! separate operations: the task observes the preceding sprite pass.
use firered_data::Mon;

pub(crate) const UNDETERMINED: i8 = -1;
pub(crate) const NOT_ALLOWED: i8 = 0;
pub(crate) const ALLOWED: i8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReleaseOrigin {
    Party(u8),
    Box(u8, u8),
    Held,
}

impl ReleaseOrigin {
    pub(crate) fn coordinates(self) -> (i16, i16) {
        match self {
            Self::Party(slot) => (14, i16::from(slot)),
            Self::Box(box_id, slot) => (i16::from(box_id), i16::from(slot)),
            Self::Held => (-1, -1),
        }
    }

    pub(crate) fn debug(self) -> serde_json::Value {
        let (box_id, slot) = self.coordinates();
        let area = match self { Self::Party(_) => "party", Self::Box(_, _) => "box", Self::Held => "held" };
        serde_json::json!({"area":area,"box":box_id,"slot":slot})
    }
}

/// MON_DATA_KNOWN_MOVES uses species, the raw egg bit and four current move
/// slots. Fainted providers and moves with zero PP still count; eggs do not.
pub(crate) fn known_move_flags(mon: &Mon) -> u8 {
    if mon.species.is_empty() || mon.species == "NONE" || mon.is_egg {
        return 0;
    }
    mon.moves.iter().take(4).fold(0, |flags, (name, _)| {
        flags | match name.as_str() { "SURF" => 1, "DIVE" => 2, _ => 0 }
    })
}

#[derive(Clone, Debug)]
pub(crate) struct ReleaseCheck {
    pub(crate) origin: ReleaseOrigin,
    pub(crate) is_surf: bool,
    pub(crate) is_dive: bool,
    pub(crate) state: u8,
    pub(crate) box_id: u8,
    pub(crate) pos: u8,
    pub(crate) resolved: bool,
    pub(crate) status: i8,
}

impl ReleaseCheck {
    pub(crate) fn new(required: u8, origin: ReleaseOrigin) -> Self {
        let mut check = Self { origin, is_surf:false, is_dive:false, state:0,
            box_id:0, pos:0, resolved:false, status:0 };
        check.initialize(required, origin);
        check
    }

    /// InitCanReleaseMonVars deliberately retains status and box/position
    /// history unless a source branch explicitly writes those fields.
    pub(crate) fn initialize(&mut self, required: u8, origin: ReleaseOrigin) {
        self.origin = origin;
        self.is_surf = required & 1 != 0;
        self.is_dive = required & 2 != 0;
        self.resolved = !(self.is_surf || self.is_dive);
        if self.resolved { self.status = ALLOWED; }
        self.state = 0;
    }

    fn observe(&mut self, flags: u8) {
        if flags & 1 != 0 { self.is_surf = false; }
        if flags & 2 != 0 { self.is_dive = false; }
    }

    pub(crate) fn run(&mut self, party_flags: [u8; 6], mut box_flags: impl FnMut(u8, u8) -> u8) -> i8 {
        if self.resolved { return self.status; }
        match self.state {
            0 => {
                for (slot, flags) in party_flags.into_iter().enumerate() {
                    if self.origin != ReleaseOrigin::Party(slot as u8) { self.observe(flags); }
                }
                if !(self.is_surf || self.is_dive) {
                    self.resolved = true;
                    self.status = ALLOWED;
                } else {
                    self.box_id = 0;
                    self.pos = 0;
                    self.state = 1;
                }
            }
            1 => {
                // The original checks five physical cells even after finding
                // a provider. Resolution at the final cell may be overridden
                // by ALLOWED below; this call still returns UNDETERMINED.
                for _ in 0..5 {
                    let flags = box_flags(self.box_id, self.pos);
                    if flags != 0 && self.origin != ReleaseOrigin::Box(self.box_id, self.pos) {
                        self.observe(flags);
                    }
                    self.pos += 1;
                    if self.pos >= 30 {
                        self.pos = 0;
                        self.box_id += 1;
                        if self.box_id >= 14 {
                            self.resolved = true;
                            self.status = NOT_ALLOWED;
                            break;
                        }
                    }
                }
                if !(self.is_surf || self.is_dive) {
                    self.resolved = true;
                    self.status = ALLOWED;
                }
            }
            _ => {}
        }
        UNDETERMINED
    }

    pub(crate) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"origin":self.origin.debug(),"is_surf":self.is_surf,
            "is_dive":self.is_dive,"state":self.state,"box":self.box_id,
            "pos":self.pos,"resolved":self.resolved,"status":self.status,
            "restricted_moves":[57,291,355]})
    }
}

/// The two original release affine programs, using their 8.8 scales and
/// inverse OBJ matrices. Allocation is a controlled service, not GPU state.
#[derive(Clone, Debug)]
pub(crate) struct ReleaseAffine {
    pub(crate) present: bool,
    pub(crate) pointer_set: bool,
    pub(crate) invisible: bool,
    pub(crate) beginning: bool,
    pub(crate) ended: bool,
    pub(crate) anim: u8,
    pub(crate) cmd: u8,
    pub(crate) delay: u8,
    pub(crate) x_scale: i16,
    pub(crate) y_scale: i16,
    pub(crate) pa: i16,
    pub(crate) pd: i16,
    pub(crate) matrix: u8,
    pub(crate) allocation_bitmap: u32,
}

impl ReleaseAffine {
    pub(crate) fn new(present: bool) -> Self { Self::with_environment(present, false, 0) }

    pub(crate) fn with_environment(present: bool, invisible: bool, allocation_bitmap: u32) -> Self {
        let matrix = (!allocation_bitmap).trailing_zeros().min(31) as u8;
        Self { present, pointer_set:true, invisible, beginning:present, ended:false,
            anim:0, cmd:0, delay:0, x_scale:if present {256} else {0},
            y_scale:if present {256} else {0}, pa:0, pd:0,
            matrix, allocation_bitmap:allocation_bitmap | if present {1u32 << matrix} else {0} }
    }

    pub(crate) fn sprite_present(&self) -> bool { self.present }

    pub(crate) fn view(&self) -> (i16, i16, bool, bool) {
        (self.pa, self.pd, self.invisible, self.pointer_set)
    }

    /// TryHideReleaseMonSprite reports busy on the call that sets invisible.
    pub(crate) fn try_hide(&mut self) -> bool {
        if !self.present || self.invisible { return false; }
        if self.ended { self.invisible = true; }
        true
    }

    pub(crate) fn destroy(&mut self) {
        if self.present {
            self.allocation_bitmap &= !(1u32 << self.matrix);
            self.pa = 256;
            self.pd = 256;
        }
        self.present = false;
        // DestroyReleaseMonIcon clears the pointee, not the outer pointer.
    }

    pub(crate) fn come_back(&mut self) {
        if !self.present { return; }
        self.invisible = false;
        self.anim = 1;
        self.cmd = 0;
        self.delay = 0;
        self.x_scale = 256;
        self.y_scale = 256;
        self.beginning = true;
        self.ended = false;
        // StartSpriteAffineAnim leaves the old matrix until AnimateSprites.
    }

    /// ResetReleaseMonSpritePtr reports busy on the call clearing the pointer.
    pub(crate) fn reset_pointer(&mut self) -> bool {
        if !self.pointer_set { return false; }
        // A NULL pointee here is undefined in C. Guard malformed port state.
        if !self.present { self.pointer_set = false; return false; }
        if self.ended { self.pointer_set = false; }
        true
    }

    fn matrix_update(&mut self) {
        self.pa = (65536i32 / i32::from(self.x_scale)) as i16;
        self.pd = (65536i32 / i32::from(self.y_scale)) as i16;
    }

    pub(crate) fn animate(&mut self) { self.animate_with_gates(false, false); }

    pub(crate) fn animate_with_gates(&mut self, globally_disabled: bool, paused: bool) {
        if !self.present || globally_disabled { return; }
        if self.beginning {
            self.beginning = false;
            self.ended = false;
            self.cmd = 0;
            if self.anim == 0 {
                self.x_scale -= 2;
                self.y_scale -= 2;
                self.delay = 119;
            } else {
                self.x_scale = 16;
                self.y_scale = 16;
                self.delay = 0;
            }
            self.matrix_update();
        } else if self.delay != 0 {
            if paused { return; }
            self.delay -= 1;
            let delta = if self.anim == 0 { -2 } else { 16 };
            self.x_scale += delta;
            self.y_scale += delta;
            self.matrix_update();
        } else if !paused {
            if self.anim == 1 && self.cmd == 0 {
                self.cmd = 1;
                self.x_scale += 16;
                self.y_scale += 16;
                self.delay = 14;
                self.matrix_update();
            } else {
                // AffineAnimCmd_end increments and then decrements the index.
                self.ended = true;
            }
        }
    }

    pub(crate) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"sprite_present":self.present,"pointer_set":self.pointer_set,
            "invisible":self.invisible,"beginning":self.beginning,"ended":self.ended,
            "anim":self.anim,"cmd":self.cmd,"delay":self.delay,"x_scale":self.x_scale,
            "y_scale":self.y_scale,"pa":self.pa,"pd":self.pd,
            "matrix":if self.present {i16::from(self.matrix)} else {-1},
            "allocation_bitmap":self.allocation_bitmap})
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-storage-release/pure-tests.rs"]
mod original_c_pure_tests;
