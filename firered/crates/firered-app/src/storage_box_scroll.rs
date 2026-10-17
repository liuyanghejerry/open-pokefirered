//! Original SetUpScrollToBox/ScrollToBox control, with explicit software leaves.
//!
//! The storage owner supplies the actual graphics column scheduler's busy
//! result. The standalone `tick` retains an immediately-ready service leaf
//! for the independent original control fixture.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ScrollActions {
    pub load_wallpaper: bool,
    pub start_icons_title_arrows: bool,
    pub cycle_title_stop_arrows: bool,
}

pub(crate) struct BoxScroll {
    from: u8,
    to: u8,
    direction: i8,
    speed: i16,
    state: u8,
    remaining: u16,
    bg2_x: u16,
    offset: i16,
    actions: ScrollActions,
}

impl BoxScroll {
    pub(crate) fn new(from: u8, to: u8) -> Self {
        assert!(
            from < 14 && to < 14,
            "original box scroll requires physical box ids"
        );
        let forward = (to + 14 - from) % 14;
        let direction = if forward < 7 { 1 } else { -1 };
        Self {
            from,
            to,
            direction,
            speed: i16::from(direction) * 6,
            state: 0,
            remaining: 32,
            bg2_x: 0,
            offset: 0,
            actions: ScrollActions::default(),
        }
    }

    /// Original bg2_X is a u16 accumulator, not a signed screen coordinate.
    pub(crate) fn set_bg2_x(&mut self, x: u16) {
        self.bg2_x = x;
    }
    pub(crate) fn target_box(&self) -> u8 {
        self.to
    }
    pub(crate) fn state(&self) -> u8 {
        self.state
    }
    pub(crate) fn direction(&self) -> i8 {
        self.direction
    }
    pub(crate) fn bg2_x(&self) -> u16 {
        self.bg2_x
    }
    pub(crate) fn offset(&self) -> i16 {
        self.offset
    }
    pub(crate) fn actions(&self) -> ScrollActions {
        self.actions
    }

    pub(crate) fn tick(&mut self) -> bool {
        self.tick_with_readiness(false, false)
    }

    /// FALSE is the exact ScrollToBox completion result. DMA busy pauses
    /// state1 before icon/title setup. The icon result cannot finish a moving
    /// wallpaper early, and may keep state2 alive after its 32 steps end.
    pub(crate) fn tick_with_readiness(&mut self, dma_busy: bool, icons_busy: bool) -> bool {
        self.actions = ScrollActions::default();
        match self.state {
            0 | 1 => {
                if self.state == 0 {
                    self.actions.load_wallpaper = true;
                    self.state = 1;
                }
                if dma_busy {
                    return true;
                }
                self.actions.start_icons_title_arrows = true;
                self.state = 2;
                true
            }
            2 => {
                if self.remaining != 0 {
                    self.bg2_x = self.bg2_x.wrapping_add_signed(self.speed);
                    self.offset += self.speed;
                    self.remaining -= 1;
                    if self.remaining != 0 {
                        return true;
                    }
                    self.actions.cycle_title_stop_arrows = true;
                }
                icons_busy
            }
            _ => unreachable!("original ScrollToBox has only states0..2"),
        }
    }

    pub(crate) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"from":self.from,"to":self.to,"direction":self.direction,"speed":self.speed,
            "state":self.state,"remaining":self.remaining,"bg2_x":self.bg2_x,"offset":self.offset,
            "load_wallpaper":self.actions.load_wallpaper,"start_icons_title_arrows":self.actions.start_icons_title_arrows,
            "cycle_title_stop_arrows":self.actions.cycle_title_stop_arrows,
            "backend":"caller-supplied-wallpaper-and-icon-readiness"})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    #[test]
    fn complete_original_c_scroll_body_matches_all_box_pairs_dma_and_icon_readiness() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../assets/recreation-storage-motion/oracle/choose/scroll.csv");
        let csv = std::fs::read_to_string(path).unwrap();
        let mut lines = csv.lines();
        let headers: Vec<_> = lines.next().unwrap().split(',').collect();
        let mut model = BoxScroll::new(0, 0);
        let mut scenario = None;
        let mut count = 0;
        for line in lines {
            let row: HashMap<_, _> = headers.iter().copied().zip(line.split(',')).collect();
            let n = |key: &str| row[key].parse::<i64>().unwrap();
            let id = (n("from"), n("to"), n("dma_delay"), n("icon_busy_steps"));
            if scenario != Some(id) {
                model = BoxScroll::new(id.0 as u8, id.1 as u8);
                model.set_bg2_x(n("start_bg2") as u16);
                scenario = Some(id);
            }
            let busy = model.tick_with_readiness(n("dma_busy") != 0, n("icons_busy") != 0);
            assert_eq!(i64::from(busy), n("busy"), "{row:?}");
            for (key, value) in [
                ("direction", i64::from(model.direction)),
                ("speed", i64::from(model.speed)),
                ("state", i64::from(model.state)),
                ("timer", i64::from(model.remaining)),
                ("bg2_x", i64::from(model.bg2_x)),
                ("load_wallpaper", i64::from(model.actions.load_wallpaper)),
                (
                    "start_icons",
                    i64::from(model.actions.start_icons_title_arrows),
                ),
                (
                    "cycle_title",
                    i64::from(model.actions.cycle_title_stop_arrows),
                ),
            ] {
                assert_eq!(value, n(key), "{key}: {row:?}");
            }
            count += 1;
        }
        assert_eq!(count, 14 * 14 * 3 * 3 * 40);
    }
}
