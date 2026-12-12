use super::{sync_raw_palette, RawBgPalettes};

/// AnimTask_BlendMonInAndOut_Step blends the fifteen opaque OBJ colors.
pub(super) struct MonBlend {
    slot: usize,
    color: [i32; 3],
    amount: i16,
    target: i16,
    counter: i16,
    delay: i16,
    descending: bool,
    repetitions: i16,
}

impl MonBlend {
    pub fn new(slot: usize, color: [i32; 3], target: i16, delay: i16, repetitions: i16) -> Self {
        Self { slot, color, amount: 0, target, counter: 0, delay, descending: false, repetitions }
    }

    pub fn step(&mut self, palettes: &mut [Option<(u8, [i32; 3])>; 4]) -> bool {
        self.counter = self.counter.wrapping_add(1);
        if self.counter < self.delay { return true; }
        self.counter = 0;
        self.amount = self.amount.wrapping_add(if self.descending { -1 } else { 1 });
        palettes[self.slot] = Some(((self.amount as u8).min(16), self.color));
        if !self.descending && self.amount == self.target {
            self.descending = true;
        } else if self.descending && self.amount == 0 {
            self.repetitions = self.repetitions.wrapping_sub(1);
            self.descending = false;
            return self.repetitions != 0;
        }
        true
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct PaletteWrite {
    pub mask: u32,
    pub amount: u8,
    pub color: [i32; 3],
}

impl PaletteWrite {
    pub(super) fn apply(
        self, bg: &mut [Option<(u8, [i32; 3])>; 16], mons: &mut [Option<(u8, [i32; 3])>; 4],
        base: &RawBgPalettes, faded: &mut RawBgPalettes,
    ) {
        let value = Some((self.amount, self.color));
        for (bank, slot) in bg.iter_mut().enumerate() {
            if self.mask & (1 << bank) != 0 {
                *slot = value;
                sync_raw_palette(bank, value, base, faded);
            }
        }
        for (id, slot) in mons.iter_mut().enumerate() {
            if self.mask & (1 << (16 + id)) != 0 {
                *slot = value;
            }
        }
    }
}

/// AnimComplexPaletteBlend installs Step2 on one callback and restores the
/// original colours on the following callback once the software fade is idle.
#[derive(Clone, Debug)]
pub(super) struct ComplexBlend {
    pub wait: i32,
    pub delay: i32,
    pub blends: i32,
    pub colors: [PaletteWrite; 2],
    pub next: usize,
    pub restoring: bool,
}

impl ComplexBlend {
    pub(super) fn step(&mut self, fade_active: bool) -> (bool, Option<PaletteWrite>) {
        if self.wait > 0 {
            self.wait -= 1;
            return (true, None);
        }
        if fade_active {
            return (true, None);
        }
        if self.restoring {
            return (false, Some(PaletteWrite { amount: 0, color: [0; 3], ..self.colors[0] }));
        }
        if self.blends == 0 {
            self.restoring = true;
            return (true, None);
        }
        let write = self.colors[self.next];
        self.next ^= 1;
        self.wait = self.delay & 255;
        self.blends -= 1;
        (true, Some(write))
    }
}

/// StartBlendAnimSpriteColor / AnimTask_BlendSpriteColor_Step2.
#[derive(Clone, Debug)]
pub(super) struct BattlePaletteTask {
    pub mask: u32,
    pub tag: Option<i32>,
    pub delay: u16,
    pub counter: u16,
    pub amount: i16,
    pub target: i16,
    pub color: [i32; 3],
}

impl BattlePaletteTask {
    pub(super) fn step(
        &mut self,
        bg: &mut [Option<(u8, [i32; 3])>; 16],
        mons: &mut [Option<(u8, [i32; 3])>; 4],
        base: &RawBgPalettes,
        faded: &mut RawBgPalettes,
        tags: &mut super::TagPalette,
    ) -> bool {
        if self.counter != self.delay {
            self.counter = self.counter.wrapping_add(1);
            return true;
        }
        self.counter = 0;
        let amount = self.amount.clamp(0, 16) as u8;
        if let Some(tag) = self.tag {
            tags.pending = (amount != 0).then_some((tag, amount, self.color));
        } else {
            PaletteWrite { mask: self.mask, amount, color: self.color }.apply(bg, mons, base, faded);
        }
        if self.amount == self.target {
            return false;
        }
        self.amount += if self.amount < self.target { 1 } else { -1 };
        true
    }
}

impl super::MonBgCopy {
    pub(super) fn follow_palette(
        &mut self,
        mons: &[Option<(u8, [i32; 3])>; 4],
        bg: &mut [Option<(u8, [i32; 3])>; 16],
    ) {
        self.palette = mons[self.id];
        bg[self.bank] = self.palette;
    }
}

impl super::MoveAnim<'_> {
    /// The combined tick has already run the preceding tasks when it
    /// encounters a Main command. Run newborn palette tasks together so a
    /// priority-ten monbg copy samples the correct intervening write.
    pub(super) fn finish_new_palette_callbacks(&mut self, previous_serial: u64, new_sprite_palette: bool) {
        use super::TaskMachine;
        if self.next_task_serial == previous_serial && !new_sprite_palette {
            return;
        }
        let mut order: Vec<_> = self
            .visual_tasks
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                t.serial > previous_serial && matches!(t.machine, TaskMachine::BattlePal(_) | TaskMachine::BlendMon(_))
            })
            .map(|(i, t)| (t.priority, t.serial, false, i))
            .collect();
        if order.is_empty() && !new_sprite_palette {
            return;
        }
        for (i, copy) in self.mon_bg_copies.iter().enumerate() {
            if let Some(copy) = copy.as_ref().filter(|copy| copy.follow) {
                order.push((10, copy.task_serial, true, i));
            }
        }
        order.sort_unstable();
        let mut retired = Vec::new();
        for (_, serial, background, i) in order {
            if background {
                if let Some(copy) = &mut self.mon_bg_copies[i] {
                    copy.follow_palette(&self.mon_palette_blend, &mut self.bg_palette_blend);
                }
            } else if let TaskMachine::BlendMon(task) = &mut self.visual_tasks[i].machine {
                if !task.step(&mut self.mon_palette_blend) {
                    retired.push(serial);
                }
            } else if let TaskMachine::BattlePal(task) = &mut self.visual_tasks[i].machine {
                if !task.step(
                    &mut self.bg_palette_blend,
                    &mut self.mon_palette_blend,
                    &self.raw_bg_base,
                    &mut self.raw_bg_faded,
                    &mut self.tag_palette,
                ) {
                    retired.push(serial);
                }
            }
        }
        self.visual_tasks
            .retain(|task| !retired.contains(&task.serial));
    }
}

#[derive(Clone, Debug)]
pub(super) struct PaletteCycle {
    pub delay: u16,
    pub counter: u16,
    pub remaining: u16,
}

impl PaletteCycle {
    pub(super) fn step(&mut self, rotation: &mut u8) -> bool {
        if self.counter == self.delay {
            self.counter = 0;
            *rotation = (*rotation + 1) & 7;
        } else {
            self.counter = self.counter.wrapping_add(1);
        }
        self.remaining = self.remaining.wrapping_sub(1);
        self.remaining != 0
    }
}
