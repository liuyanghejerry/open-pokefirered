//! Native field-object sprite animation state, separate from coordinates.
//! ObjectEvent.inanimate gates SetStepAnim, not AnimateSprite. Rendering and
//! physical sprite scheduling are separate runtime integration responsibilities.
include!(concat!(env!("OUT_DIR"), "/static_object_animations.rs"));

#[derive(Debug)]
pub struct ObjectAnimations;

static SHARED_OBJECT_ANIMATIONS: ObjectAnimations = ObjectAnimations;

#[cfg(target_os = "none")]
struct SyncAnimCache(core::cell::UnsafeCell<[(u8, u8, u16); 64]>);
#[cfg(target_os = "none")]
unsafe impl Sync for SyncAnimCache {}
#[cfg(target_os = "none")]
static GBA_ANIM_PROG_CACHE: SyncAnimCache =
    SyncAnimCache(core::cell::UnsafeCell::new([(0xFF, 0xFF, 0); 64]));

impl ObjectAnimations {
    pub fn shared() -> &'static Self {
        &SHARED_OBJECT_ANIMATIONS
    }
    pub fn table_for_graphics(&self, id: u8, vars: &crate::vars::VarStore) -> &str {
        let id = crate::object_graphics::ObjectGraphics::shared().info_id(id, vars);
        STATIC_OBJ_ANIM_GRAPHICS[usize::from(id)]
    }
    pub fn program_for_graphics(
        &self,
        id: u8,
        vars: &crate::vars::VarStore,
        number: u8,
    ) -> Result<&'static [[i16; 2]], AnimationError> {
        let info_id = crate::object_graphics::ObjectGraphics::shared().info_id(id, vars);
        #[cfg(target_os = "none")]
        unsafe {
            let slot_idx = ((usize::from(info_id) * 13) ^ usize::from(number)) & 63;
            let cache = &mut *GBA_ANIM_PROG_CACHE.0.get();
            let entry = cache[slot_idx];
            if entry.0 == info_id && entry.1 == number {
                return Ok(STATIC_OBJ_ANIMS[usize::from(entry.2)].1);
            }
            let table = STATIC_OBJ_ANIM_GRAPHICS[usize::from(info_id)];
            let ti = STATIC_OBJ_ANIM_TABLES
                .binary_search_by_key(&table, |&(k, _)| k)
                .map_err(|_| AnimationError::MissingAnimation(number))?;
            let name = STATIC_OBJ_ANIM_TABLES[ti]
                .1
                .get(usize::from(number))
                .copied()
                .flatten()
                .ok_or(AnimationError::MissingAnimation(number))?;
            let ai = STATIC_OBJ_ANIMS
                .binary_search_by_key(&name, |&(k, _)| k)
                .map_err(|_| AnimationError::MissingAnimation(number))?;
            cache[slot_idx] = (info_id, number, ai as u16);
            return Ok(STATIC_OBJ_ANIMS[ai].1);
        }
        #[cfg(not(target_os = "none"))]
        {
            let table = STATIC_OBJ_ANIM_GRAPHICS[usize::from(info_id)];
            self.program(table, number)
        }
    }
    pub fn program(&self, table: &str, number: u8) -> Result<&'static [[i16; 2]], AnimationError> {
        let ti = STATIC_OBJ_ANIM_TABLES
            .binary_search_by_key(&table, |&(k, _)| k)
            .map_err(|_| AnimationError::MissingAnimation(number))?;
        let name = STATIC_OBJ_ANIM_TABLES[ti]
            .1
            .get(usize::from(number))
            .copied()
            .flatten()
            .ok_or(AnimationError::MissingAnimation(number))?;
        let ai = STATIC_OBJ_ANIMS
            .binary_search_by_key(&name, |&(k, _)| k)
            .map_err(|_| AnimationError::MissingAnimation(number))?;
        Ok(STATIC_OBJ_ANIMS[ai].1)
    }
    pub fn step_positions(&self, table: &str) -> Option<[u8; 4]> {
        STATIC_OBJ_STEP_POSITIONS
            .binary_search_by_key(&table, |&(k, _)| k)
            .ok()
            .map(|i| STATIC_OBJ_STEP_POSITIONS[i].1)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationError { MissingAnimation(u8), MissingCommand(u8), InvalidCommand(i16), ControlCycle }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectAnimation {
    pub number: u8,
    pub command: u8,
    pub delay: u8,
    pub loop_counter: u8,
    pub beginning: bool,
    pub ended: bool,
    pub paused: bool,
    /// Array-image index or sheet tile offset, depending on the native sprite.
    pub image: u16,
    /// Object sprite flip flags XOR the animation command into OAM.
    pub sprite_h_flip: bool,
    pub sprite_v_flip: bool,
    pub h_flip: bool,
    pub v_flip: bool,
}
impl Default for ObjectAnimation {
    fn default() -> Self {
        Self { number: 0, command: 0, delay: 0, loop_counter: 0,
            beginning: true, ended: false, paused: false, image: 0, sprite_h_flip: false, sprite_v_flip: false, h_flip: false, v_flip: false }
    }
}
impl ObjectAnimation {
    /// StartSpriteAnim leaves the live command, delay, loop counter and image.
    pub fn start(&mut self, number: u8) { self.number = number; self.beginning = true; self.ended = false; }
    pub fn start_if_different(&mut self, number: u8) { if self.number != number { self.start(number); } }
    fn read(program: &[[i16; 2]], index: u8) -> Result<[i16; 2], AnimationError> {
        program.get(usize::from(index)).copied().ok_or(AnimationError::MissingCommand(index))
    }
    fn flips(&mut self, word: i16, affine: bool) {
        if !affine { self.h_flip = (word & 64 != 0) ^ self.sprite_h_flip; self.v_flip = (word & 128 != 0) ^ self.sprite_v_flip; }
    }
    fn image_command(&mut self, command: [i16; 2], affine: bool) {
        self.delay = ((command[1] & 63) as u8).saturating_sub(1);
        self.flips(command[1], affine);
        self.image = command[0] as u16;
    }
    /// AnimateSprite after the object callback. Begin ignores paused; Continue
    /// with a live delay reapplies flips even when paused stops its decrement.
    pub fn advance(&mut self, program: &[[i16; 2]], affine: bool) -> Result<(), AnimationError> {
        if self.beginning {
            self.command = 0; self.ended = false; self.loop_counter = 0;
            let command = Self::read(program, 0)?;
            if command[0] != -1 { self.beginning = false; self.image_command(command, affine); }
            Ok(())
        } else { self.continue_anim(program, affine) }
    }
    fn continue_anim(&mut self, program: &[[i16; 2]], affine: bool) -> Result<(), AnimationError> {
        // Valid retail programs finish their control hops. Reject malformed
        // infinite control cycles rather than hanging the host thread.
        for _ in 0..4096 {
            if self.delay != 0 {
                if !self.paused { self.delay -= 1; }
                self.flips(Self::read(program, self.command)?[1], affine);
                return Ok(());
            }
            if self.paused { return Ok(()); }
            self.command = self.command.wrapping_add(1);
            let command = Self::read(program, self.command)?;
            match command[0] {
                image if image >= 0 => { self.image_command(command, affine); return Ok(()); }
                -1 => { self.command = self.command.wrapping_sub(1); self.ended = true; return Ok(()); }
                -2 => {
                    self.command = (command[1] & 63) as u8;
                    self.image_command(Self::read(program, self.command)?, affine);
                    return Ok(());
                }
                -3 => {
                    if self.loop_counter != 0 { self.loop_counter -= 1; }
                    else { self.loop_counter = (command[1] & 63) as u8; }
                    if self.loop_counter != 0 {
                        self.command = self.command.wrapping_sub(1);
                        while self.command != 0 {
                            if Self::read(program, self.command - 1)?[0] == -3 { break; }
                            self.command -= 1;
                        }
                        self.command = self.command.wrapping_sub(1);
                    }
                    // Native Begin/ContinueAnimLoop re-enter ContinueAnim now.
                }
                other => return Err(AnimationError::InvalidCommand(other)),
            }
        }
        Err(AnimationError::ControlCycle)
    }
    pub fn seek(&mut self, program: &[[i16; 2]], command: u8, affine: bool) -> Result<(), AnimationError> {
        let paused = self.paused;
        self.command = command.wrapping_sub(1); self.delay = 0;
        self.beginning = false; self.ended = false; self.paused = false;
        let result = self.continue_anim(program, affine);
        if result.is_ok() && self.delay != 0 { self.delay = (self.delay + 1) & 63; }
        self.paused = paused;
        result
    }
    /// SetStepAnim[HandleAlternation]. The bit skips selection and Seek only;
    /// it does not pause an existing program or block an explicit start.
    pub fn set_step(&mut self, tables: &ObjectAnimations, table: &str, number: u8,
        inanimate: bool, alternate: bool, affine: bool) -> Result<(), AnimationError> {
        if inanimate { return Ok(()); }
        self.number = number;
        let positions = tables.step_positions(table);
        if alternate {
            if let Some([a, b, c, d]) = positions {
                if self.command == a { self.command = d; }
                else if self.command == b { self.command = c; }
            }
            self.seek(tables.program(table, number)?, self.command, affine)
        } else if let Some([a, b, ..]) = positions {
            self.seek(tables.program(table, number)?, if self.command <= a { a } else { b }, affine)
        } else { Ok(()) }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_standard_pause_seek_and_inanimate_are_independent() {
        let tables = ObjectAnimations::shared();
        let table = tables.table_for_graphics(55, &crate::vars::VarStore::new());
        assert_eq!(table, "sAnimTable_Standard");
        assert_eq!(tables.step_positions(table), Some([1, 3, 0, 2]));
        let mut a = ObjectAnimation::default(); a.paused = true; a.start(3);
        a.advance(tables.program(table, 3).unwrap(), false).unwrap();
        assert_eq!((a.image, a.delay, a.h_flip, a.beginning), (2, 15, true, false));
        let prior = a; a.set_step(tables, table, 4, true, true, false).unwrap();
        assert_eq!(a, prior);
        a.advance(tables.program(table, 3).unwrap(), false).unwrap(); assert_eq!(a.delay, 15);
        a.paused = false; a.set_step(tables, table, 4, false, true, false).unwrap();
        assert_eq!((a.number, a.command, a.image, a.delay), (4, 0, 3, 8));
        a.advance(tables.program(table, 4).unwrap(), false).unwrap();
        assert_eq!((a.command, a.image, a.delay), (0, 3, 7));
        for _ in 0..8 { a.advance(tables.program(table, 4).unwrap(), false).unwrap(); }
        assert_eq!((a.command, a.image, a.delay), (1, 0, 7));
        a.set_step(tables, table, 4, false, true, false).unwrap();
        assert_eq!((a.command, a.image, a.delay), (2, 4, 8));
        a.set_step(tables, table, 7, true, true, false).unwrap();
        for _ in 0..9 { a.advance(tables.program(table, a.number).unwrap(), false).unwrap(); }
        assert_eq!((a.number, a.command, a.image), (4, 3, 0));
        a.start(1); a.advance(tables.program(table, 1).unwrap(), false).unwrap(); assert_eq!(a.image, 1);
    }
    #[test]
    fn native_end_jump_loop_zero_duration_and_affine_flip_rules() {
        let mut a = ObjectAnimation::default();
        let program = [[7, 193], [9, 2], [-3, 1], [11, 0], [-1, 0]];
        a.advance(&program, false).unwrap();
        assert_eq!((a.image, a.delay, a.h_flip, a.v_flip), (7, 0, true, true));
        a.advance(&program, true).unwrap();
        assert_eq!((a.image, a.delay, a.h_flip, a.v_flip), (9, 1, true, true));
        a.advance(&program, false).unwrap(); assert!(!a.h_flip && !a.v_flip);
        a.advance(&program, false).unwrap();
        assert_eq!((a.command, a.image, a.loop_counter), (0, 7, 1));
        for _ in 0..3 { a.advance(&program, false).unwrap(); }
        assert_eq!((a.command, a.image, a.loop_counter), (3, 11, 0));
        a.advance(&program, false).unwrap(); assert_eq!((a.command, a.image, a.ended), (3, 11, true));
        a.start(0); a.advance(&[[-1, 0]], false).unwrap(); assert!(a.beginning && !a.ended);
        assert_eq!(a.image, 11);
        a.start(0); for _ in 0..4 { a.advance(&[[1, 1], [2, 1], [-2, 0]], false).unwrap(); }
        assert_eq!((a.command, a.image), (1, 2));
        a.paused = true; a.seek(&[[4, 0], [5, 63]], 1, false).unwrap();
        assert_eq!((a.delay, a.image, a.paused), (63, 5, true));
    }
    #[test]
    fn all_clock_fields_match_original_rom_cpu_calls() {
        #[derive(serde::Deserialize)]
        struct Case { name: String, program: Vec<[i16; 2]>, initial: serde_json::Value,
            operations: Vec<[u8; 2]> }
        let cases: Vec<Case> = serde_json::from_str(include_str!(
            "../../../docs/regression-object-animation-rom/cases.json")).unwrap();
        let rows: Vec<_> = include_str!("../../../docs/regression-object-animation-rom/trace.csv")
            .lines().skip(1).map(|line| line.split(',').collect::<Vec<_>>()).collect();
        assert_eq!((cases.len(), rows.len()), (11, 264));
        for case in cases {
            let value = |key: &str, default: u16| -> u16 {
                case.initial.get(key).map(|v| v.as_u64().map(|v| v as u16)
                    .or_else(|| v.as_bool().map(u16::from)).unwrap()).unwrap_or(default)
            };
            let mut a = ObjectAnimation {
                number: value("number", 0) as u8, command: value("command", 0) as u8,
                delay: value("delay", 0) as u8, loop_counter: value("loop_counter", 0) as u8,
                beginning: value("beginning", 1) != 0, ended: value("ended", 0) != 0,
                paused: value("paused", 0) != 0, image: value("image", 0),
                h_flip: value("h_flip", 0) != 0, v_flip: value("v_flip", 0) != 0,
                sprite_h_flip: value("sprite_h_flip", 0) != 0,
                sprite_v_flip: value("sprite_v_flip", 0) != 0,
            };
            let mut affine = value("affine", 0) != 0;
            let expected: Vec<_> = rows.iter().filter(|r| r[0] == case.name).collect();
            assert_eq!(expected.len(), case.operations.len() + 1);
            for phase in 0..=case.operations.len() {
                if phase > 0 {
                    let [operation, parameter] = case.operations[phase - 1];
                    match operation {
                        0 => a.advance(&case.program, affine).unwrap(),
                        1 => a.seek(&case.program, parameter, affine).unwrap(),
                        2 => a.start(parameter),
                        3 => a.paused = parameter != 0,
                        4 => { a.sprite_h_flip = parameter & 1 != 0; a.sprite_v_flip = parameter & 2 != 0; }
                        5 => affine = parameter != 0,
                        _ => panic!("unknown probe operation"),
                    }
                }
                let row = expected[phase];
                assert_eq!(row[1].parse::<usize>().unwrap(), phase);
                let native: Vec<u16> = row[2..].iter().map(|v| v.parse().unwrap()).collect();
                let actual = [u16::from(a.number), u16::from(a.command), u16::from(a.delay),
                    u16::from(a.loop_counter), u16::from(a.beginning), u16::from(a.ended),
                    u16::from(a.paused), a.image, u16::from(a.h_flip), u16::from(a.v_flip)];
                assert_eq!(actual.as_slice(), native.as_slice(), "{} phase {}", case.name, phase);
            }
        }
    }

    #[test]
    fn vs_seeker_foot_bike_and_pauses_match_original_cpu() {
        let tables = ObjectAnimations::shared();
        let vars = crate::vars::VarStore::new();
        let rows: Vec<_> = include_str!("../../../docs/regression-vs-seeker-animation-rom/trace.csv")
            .lines().skip(1).map(|line| line.split(',').collect::<Vec<_>>()).collect();
        assert_eq!(rows.len(), 960);
        for graphics in [5, 6, 12, 13] {
            let program = tables.program(tables.table_for_graphics(graphics, &vars), 0).unwrap();
            for paused in [false, true] {
                let name = format!("gfx{graphics}_{}", if paused { "pause" } else { "normal" });
                let selected: Vec<_> = rows.iter().filter(|r| r[0] == name).collect();
                let mut a = ObjectAnimation::default();
                for (phase, row) in selected.iter().enumerate() {
                    match phase {
                        0 => {},
                        1 => a.start(0),
                        27 if paused => a.paused = true,
                        45 if paused => a.paused = false,
                        _ => a.advance(program, false).unwrap(),
                    }
                    assert_eq!(row[1].parse::<usize>().unwrap(), phase);
                    let native: Vec<u16> = row[2..].iter().map(|v| v.parse().unwrap()).collect();
                    let actual = [u16::from(a.number), u16::from(a.command), u16::from(a.delay),
                        u16::from(a.loop_counter), u16::from(a.beginning), u16::from(a.ended),
                        u16::from(a.paused), a.image, u16::from(a.h_flip), u16::from(a.v_flip)];
                    assert_eq!(actual.as_slice(), native.as_slice(), "{name} phase {phase}");
                }
                // These are sprite clocks, not total field-effect lifetimes.
                let ended_phase = selected.iter().position(|r| r[7] == "1").unwrap();
                assert_eq!(ended_phase, if graphics == 5 || graphics == 12 { 86 } else { 90 }
                    + if paused { 19 } else { 0 });
            }
        }
    }

    #[test]
    fn all_extracted_programs_have_valid_control_paths_and_bindings() {
        let tables = ObjectAnimations::shared();
        assert_eq!((STATIC_OBJ_ANIMS.len(), STATIC_OBJ_ANIM_TABLES.len(), STATIC_OBJ_ANIM_GRAPHICS.len()), (124, 16, 152));
        for &(name, program) in STATIC_OBJ_ANIMS {
            let mut a = ObjectAnimation::default();
            for _ in 0..2048 { a.advance(program, false).unwrap_or_else(|e| panic!("{name}: {e:?}")); }
        }
        let vars = crate::vars::VarStore::new();
        for id in 0..152 { assert!(tables.program(tables.table_for_graphics(id, &vars), 0).is_ok()); }
        assert_eq!(tables.table_for_graphics(200, &vars), tables.table_for_graphics(16, &vars));
    }
}
