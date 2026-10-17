//! Native signed16 coordinate triples, including MAP_OFFSET (7).
use crate::object_events::ObjectEvent;
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ObjectCoordinates {
    pub initial: (i16, i16),
    pub current: (i16, i16),
    pub previous: (i16, i16),
}
impl ObjectCoordinates {
    fn native(p: (i32, i32)) -> (i16, i16) {
        ((p.0.wrapping_add(7)) as i16, (p.1.wrapping_add(7)) as i16)
    }
    pub fn port(p: (i16, i16)) -> (i32, i32) {
        (i32::from(p.0) - 7, i32::from(p.1) - 7)
    }
    pub fn from_port(initial: (i32, i32), current: (i32, i32), previous: (i32, i32)) -> Self {
        Self {
            initial: Self::native(initial),
            current: Self::native(current),
            previous: Self::native(previous),
        }
    }
    pub fn from_native(e: ObjectEvent) -> Self {
        Self {
            initial: e.initial_coords(),
            current: e.current_coords(),
            previous: e.previous_coords(),
        }
    }
    pub fn write_native(self, e: &mut ObjectEvent) {
        e.set_initial_coords(self.initial.0, self.initial.1);
        e.set_current_coords(self.current.0, self.current.1);
        e.set_previous_coords(self.previous.0, self.previous.1);
    }
    pub fn shift(&mut self, p: (i16, i16)) {
        self.previous = self.current;
        self.current = p;
    }
    pub fn set(&mut self, p: (i16, i16)) {
        self.current = p;
        self.previous = p;
    }
    pub fn still(&mut self) {
        self.shift(self.current);
    }
    /// Camera delta subtraction applies to all three pairs, only while active.
    pub fn camera_shift(&mut self, delta: (i16, i16), camera: bool, active: bool) {
        if camera && active {
            for p in [&mut self.initial, &mut self.current, &mut self.previous] {
                p.0 = p.0.wrapping_sub(delta.0);
                p.1 = p.1.wrapping_sub(delta.1);
            }
        }
    }
    /// Compatibility bridge for the port's already-shifted movement endpoints.
    pub fn set_port_pair(&mut self, current: (i32, i32), previous: (i32, i32)) {
        self.current = Self::native(current);
        self.previous = Self::native(previous);
    }
    pub fn reposition_port(&mut self, p: (i32, i32)) {
        self.set(Self::native(p));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_cpu_full_records_shift_set_still_and_camera_active_gates() {
        let values = [-32768, -32767, -8, -7, 0, 7, 32760, 32767];
        let mut count = 0;
        for line in include_str!("../../../docs/regression-object-coordinates-rom/coordinates.csv")
            .lines()
            .skip(1)
        {
            let row: Vec<&str> = line.split(',').collect();
            let v: Vec<usize> = row[..8].iter().map(|s| s.parse().unwrap()).collect();
            let (mode, ix, iy, tx, ty, active, camera) = (v[0], v[1], v[2], v[3], v[4], v[6], v[7]);
            let mut bytes = std::array::from_fn(|b| ((b * 13 + ix * 7 + iy * 3) & 255) as u8);
            bytes[0] = (bytes[0] & !1) | active as u8;
            let mut event = ObjectEvent::from_bytes(bytes);
            let mut coords = ObjectCoordinates {
                initial: (3210, -6543),
                current: (values[ix], values[iy]),
                previous: (-17, 23),
            };
            match mode {
                0 => coords.shift((values[tx], values[ty])),
                1 => coords.set((values[tx], values[ty])),
                2 => coords.still(),
                _ => coords.camera_shift((values[tx], values[ty]), camera != 0, active != 0),
            }
            coords.write_native(&mut event);
            let expected: Vec<u8> = row[8]
                .as_bytes()
                .chunks(2)
                .map(|s| u8::from_str_radix(std::str::from_utf8(s).unwrap(), 16).unwrap())
                .collect();
            assert_eq!(event.bytes().as_slice(), expected.as_slice(), "{line}");
            count += 1;
        }
        assert_eq!(count, 12352);
    }
    #[test]
    fn port_offset_is_applied_once_and_native_halfword_wraps() {
        let mut c = ObjectCoordinates::from_port((0, 0), (32767, -8), (-7, -7));
        assert_eq!(c.initial, (7, 7));
        assert_eq!(c.current, (-32762, -1));
        assert_eq!(c.previous, (0, 0));
        assert_eq!(ObjectCoordinates::port(c.previous), (-7, -7));
        c.reposition_port((10, 20));
        assert_eq!(c.current, (17, 27));
        assert_eq!(c.previous, c.current);
        assert_eq!(c.initial, (7, 7));
    }
}
