#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
}
impl Camera {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    fn bound(value: f32, view: f32, world: f32) -> f32 {
        if view >= world {
            world / 2.0
        } else {
            value.clamp(view / 2.0, world - view / 2.0)
        }
    }
    pub fn update(&mut self, target: [f32; 2], view: [f32; 2], world: [f32; 2], dt: f32) {
        let alpha = 1.0 - (-crate::config::CAMERA_RESPONSE * dt.max(0.0)).exp();
        self.x = Self::bound(self.x + (target[0] - self.x) * alpha, view[0], world[0]);
        self.y = Self::bound(self.y + (target[1] - self.y) * alpha, view[1], world[1]);
    }
    pub fn origin(&self, screen: [f32; 2], cell: [f32; 2]) -> [f32; 2] {
        [
            (screen[0] / 2.0 - self.x * cell[0]).round(),
            (screen[1] / 2.0 - self.y * cell[1]).round(),
        ]
    }
    pub fn world_to_screen(&self, p: [f32; 2], screen: [f32; 2], cell: [f32; 2]) -> [f32; 2] {
        let o = self.origin(screen, cell);
        [o[0] + p[0] * cell[0], o[1] + p[1] * cell[1]]
    }
    pub fn screen_to_world(&self, p: [f32; 2], screen: [f32; 2], cell: [f32; 2]) -> [f32; 2] {
        let o = self.origin(screen, cell);
        [(p[0] - o[0]) / cell[0], (p[1] - o[1]) / cell[1]]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_and_small_world() {
        let mut c = Camera::new(0.0, 0.0);
        c.update([0.0, 0.0], [20.0, 20.0], [100.0, 10.0], 1.0);
        assert_eq!(c.x, 10.0);
        assert_eq!(c.y, 5.0);
    }
    #[test]
    fn transform_round_trip() {
        let c = Camera::new(15.5, 8.0);
        let p = [22.0, 3.0];
        let s = [800.0, 600.0];
        let cell = [12.0, 18.0];
        let q = c.screen_to_world(c.world_to_screen(p, s, cell), s, cell);
        assert!((p[0] - q[0]).abs() < 0.001 && (p[1] - q[1]).abs() < 0.001);
    }
}
