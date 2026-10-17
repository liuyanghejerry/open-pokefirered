//! Retained FieldCameraGetPixelOffsetAtGround state used by Teachy Slice.
//!
//! Observe main Sprite x/y around an actual callback, never the smoothed world
//! Camera. Physical sprite IDs choose which side of the followed callback the
//! invisible helper sees. Tilemap counters and helper retargeting are distinct.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CameraSample {
    pub helper_id: u8,
    pub followed_id: u8,
    pub position: (i16, i16),
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct TeachyCamera {
    pixels: (u8, u8),
    baseline: Option<(i16, i16)>,
    helper_id: Option<u8>,
    followed_id: Option<u8>,
    before: Option<CameraSample>,
    known: bool,
}
impl Default for TeachyCamera {
    fn default() -> Self {
        Self {
            pixels: (0, 0),
            baseline: None,
            helper_id: None,
            followed_id: None,
            before: None,
            known: true,
        }
    }
}
impl TeachyCamera {
    /// move_tilemap_camera_to_upper_left_corner changes the BG offsets, not
    /// the helper sprite's baseline. Map loaders invoke both native services.
    pub(crate) fn reset_ground(&mut self) {
        self.pixels = (0, 0);
        self.known = true;
    }
    /// AddCameraObject creates data[1]=0. Its first sprite callback establishes
    /// a baseline and emits zero speed, after the followed callback if earlier.
    pub(crate) fn new_helper(&mut self) {
        self.baseline = None;
        self.helper_id = None;
        self.followed_id = None;
        self.before = None;
    }
    /// CameraObjectSetFollowedObjectId immediately runs CameraObject_0/1.
    /// This resets speed/baseline while retaining accumulated BG pixel offsets.
    pub(crate) fn retarget(&mut self, sample: Option<CameraSample>) {
        if let Some(sample) = sample {
            self.baseline = Some(sample.position);
            self.helper_id = Some(sample.helper_id);
            self.followed_id = Some(sample.followed_id);
            self.before = Some(sample);
        } else {
            self.baseline = None;
            self.before = None;
            self.known = false;
        }
    }
    /// A map connection changes the port's coordinate basis. Native main
    /// Sprite x/y is retained across that logical-coordinate transformation.
    pub(crate) fn rebase(&mut self, delta: (i16, i16)) {
        let shift = |p: (i16, i16)| (p.0.wrapping_add(delta.0), p.1.wrapping_add(delta.1));
        if let Some(p) = &mut self.baseline {
            *p = shift(*p);
        }
        if let Some(sample) = &mut self.before {
            sample.position = shift(sample.position);
        }
    }
    pub(crate) fn begin_callback(&mut self, sample: Option<CameraSample>) {
        self.before = sample;
    }
    /// OverworldBasic: AnimateSprites (ascending IDs), then CameraUpdate.
    /// Missing retained/dead Sprite RAM is explicit unknown state, not a
    /// substitute derived from world coordinates or a guessed movement speed.
    pub(crate) fn finish_callback(&mut self, after: Option<CameraSample>) {
        let before = self.before.take();
        let Some(after) = after else {
            if before.is_some() {
                self.known = false;
            }
            return;
        };
        if after.helper_id >= 64 || after.followed_id >= 64 {
            self.known = false;
            return;
        }
        if self.helper_id != Some(after.helper_id) {
            self.helper_id = Some(after.helper_id);
            self.followed_id = Some(after.followed_id);
            self.baseline = None;
        }
        if self.followed_id != Some(after.followed_id) {
            // Real retargets must call retarget at their callback boundary.
            self.known = false;
            self.followed_id = Some(after.followed_id);
            self.baseline = Some(after.position);
            return;
        }
        let position = if after.followed_id < after.helper_id {
            after.position
        } else if let Some(before) =
            before.filter(|s| s.helper_id == after.helper_id && s.followed_id == after.followed_id)
        {
            before.position
        } else {
            self.known = false;
            return;
        };
        if let Some(previous) = self.baseline {
            let speed = (
                position.0.wrapping_sub(previous.0),
                position.1.wrapping_sub(previous.1),
            );
            // coords8_add takes unsigned arguments, assigning back into u8.
            self.pixels.0 = self.pixels.0.wrapping_add(speed.0 as u8);
            self.pixels.1 = self.pixels.1.wrapping_add(speed.1 as u8);
        }
        self.baseline = Some(position);
    }
    pub(crate) fn ground_offset(&self, pan: (i16, i16)) -> Option<(i16, i16)> {
        self.known.then(|| {
            (
                i16::from(self.pixels.0).wrapping_add(pan.0),
                i16::from(self.pixels.1).wrapping_add(pan.1).wrapping_add(8),
            )
        })
    }
    pub(crate) fn debug_snapshot(&self) -> serde_json::Value {
        serde_json::json!({
        "known":self.known,"pixels":self.pixels,"baseline":self.baseline,
        "helper_sprite":self.helper_id,"followed_sprite":self.followed_id})
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-teachy-tv/tests/battle-camera.rs"]
mod tests;
