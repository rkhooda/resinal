//! Renderer-independent presentation state. Animation never changes collision positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Idle,
    Walk,
}
#[derive(Clone, Copy, Debug)]
pub struct CharacterView {
    pub entity: u64,
    pub position: [f32; 2],
    pub direction: u8,
    pub motion: Motion,
    pub phase: f32,
    pub lantern: bool,
    pub appearance: u8,
    distance: f32,
}
impl CharacterView {
    pub fn new(entity: u64, position: [f32; 2]) -> Self {
        Self {
            entity,
            position,
            direction: 0,
            motion: Motion::Idle,
            phase: 0.0,
            lantern: true,
            appearance: 0,
            distance: 0.0,
        }
    }
    /// Returns the number of actual distance-based foot contacts this update.
    /// Teleports reset presentation rather than generating spurious footsteps.
    pub fn update(&mut self, position: [f32; 2], facing: [f32; 2], dt: f32) -> u32 {
        let traveled = (position[0] - self.position[0]).hypot(position[1] - self.position[1]);
        self.position = position;
        if facing[0].hypot(facing[1]) > 0.001 {
            self.direction = ((facing[0].atan2(facing[1]) / std::f32::consts::FRAC_PI_4).round()
                as i32)
                .rem_euclid(8) as u8;
        }
        if !traveled.is_finite() || traveled > 1.0 {
            self.distance = 0.0;
            self.motion = Motion::Idle;
            return 0;
        }
        if traveled < 0.00001 {
            self.motion = Motion::Idle;
            self.phase = (self.phase + dt.clamp(0.0, 0.1) * 0.2).fract();
            return 0;
        }
        self.motion = Motion::Walk;
        self.phase = (self.phase + traveled / 1.2).fract();
        self.distance += traveled;
        let contacts = ((self.distance + 0.000001) / 0.6).floor() as u32;
        self.distance = (self.distance - contacts as f32 * 0.6).max(0.0);
        contacts
    }
    pub fn frame(&self) -> usize {
        match self.motion {
            Motion::Idle => 0,
            Motion::Walk => 1 + (self.phase * 4.0) as usize,
        }
    }
}
/// Stable world-space contact ordering, independent of camera and insertion order.
pub fn depth_key(y: f32, entity: u64) -> (i32, u64) {
    ((y * 4096.0).round() as i32, entity)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distance_contacts_and_obstacle_stops() {
        let mut c = CharacterView::new(1, [0.0, 0.0]);
        let mut n = 0;
        for i in 1..=60 {
            n += c.update([i as f32 * 0.02, 0.0], [1.0, 0.0], 0.016);
        }
        assert_eq!(n, 2);
        assert_eq!(c.direction, 2);
        assert_eq!(c.update(c.position, [1.0, 0.0], 0.1), 0);
        assert_eq!(c.motion, Motion::Idle);
    }
    #[test]
    fn eight_directions_and_independent_entities() {
        let mut a = CharacterView::new(1, [0.0, 0.0]);
        let b = CharacterView::new(2, [3.0, 2.0]);
        for d in 0..8 {
            let t = d as f32 * std::f32::consts::FRAC_PI_4;
            a.update(a.position, [t.sin(), t.cos()], 0.016);
            assert_eq!(a.direction, d);
        }
        assert_eq!(b.position, [3.0, 2.0]);
        assert!(depth_key(1.0, 9) < depth_key(2.0, 1));
        assert!(depth_key(1.0, 1) < depth_key(1.0, 2));
    }
    #[test]
    fn teleports_do_not_emit_steps() {
        let mut c = CharacterView::new(1, [0.0, 0.0]);
        assert_eq!(c.update([30.0, 30.0], [0.0, 1.0], 0.016), 0);
    }
}
