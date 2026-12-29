//! Bounded, coherent cosmetic animation signals, independent of rendering.
use crate::environment::hash;
pub fn wind(p: [f32; 2], time: f64) -> f32 {
    (time as f32 * 0.73 + p[0] * 0.21 + p[1] * 0.13).sin() * 0.7
        + (time as f32 * 0.31 + p[0] * 0.09).sin() * 0.3
}
pub fn water_phase(p: [f32; 2], time: f64) -> f32 {
    (p[0] * 2.3 + p[1] * 0.7 - time as f32 * 0.65).sin()
}
/// At most one ripple per sampled cell. Position remains fixed for a complete cycle.
pub fn ripple(tile: [i32; 2], time: f64) -> ([f32; 2], f32, f32) {
    let h = hash(tile[0], tile[1], 91);
    let phase = (time as f32 * 0.48 + (h % 1000) as f32 / 1000.0).fract();
    let position = [
        0.25 + (h % 47) as f32 / 100.0,
        0.25 + ((h / 47) % 47) as f32 / 100.0,
    ];
    (
        position,
        0.04 + phase * 0.23,
        (std::f32::consts::PI * phase).sin() * (1.0 - phase),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signals_are_bounded_continuous_and_world_anchored() {
        for t in 0..1000 {
            let time = t as f64 * 0.1;
            let p = [21.4, 49.7];
            assert!(wind(p, time).abs() <= 1.0);
            assert!((wind(p, time + 0.001) - wind(p, time)).abs() < 0.001);
            assert!((water_phase(p, time + 0.001) - water_phase(p, time)).abs() < 0.001);
            let (a, r, opacity) = ripple([21, 49], time);
            assert_eq!(a, ripple([21, 49], time + 0.001).0);
            assert!((0.04..=0.27).contains(&r));
            assert!((0.0..=1.0).contains(&opacity));
        }
    }
}
