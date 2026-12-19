//! Renderer-independent light sources and smooth falloff.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub id: u64,
    pub position: [f32; 2],
    pub radius: f32,
    pub intensity: f32,
    pub enabled: bool,
}
impl Light {
    pub fn strength(&self, point: [f32; 2]) -> f32 {
        if !self.enabled || self.radius <= 0.0 {
            return 0.0;
        }
        let d = (point[0] - self.position[0]).hypot(point[1] - self.position[1]);
        let t = (1.0 - d / self.radius).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t) * self.intensity.max(0.0)
    }
}
pub fn combined(lights: &[Light], point: [f32; 2]) -> f32 {
    lights
        .iter()
        .map(|light| light.strength(point))
        .sum::<f32>()
        .clamp(0.0, 1.0)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn light(id: u64) -> Light {
        Light {
            id,
            position: [0.0, 0.0],
            radius: 4.0,
            intensity: 0.5,
            enabled: true,
        }
    }
    #[test]
    fn falloff_and_state() {
        let mut l = light(1);
        assert_eq!(l.strength([0.0, 0.0]), 0.5);
        assert!(l.strength([2.0, 0.0]) < 0.5);
        assert_eq!(l.strength([4.0, 0.0]), 0.0);
        l.enabled = false;
        assert_eq!(l.strength([0.0, 0.0]), 0.0);
    }
    #[test]
    fn multiple_lights() {
        assert_eq!(combined(&[light(1), light(2)], [0.0, 0.0]), 1.0);
    }
}
