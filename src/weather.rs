//! Deterministic cosmetic weather parameters; no effect on world simulation.
pub const MAX_RAIN: usize = 96;
#[derive(Clone, Copy, Debug)]
pub struct Weather {
    pub rain: bool,
    pub fog: bool,
    pub reduced: bool,
}
impl Default for Weather {
    fn default() -> Self {
        Self {
            rain: true,
            fog: true,
            reduced: false,
        }
    }
}
impl Weather {
    pub fn rain_count(&self, time: f64) -> usize {
        if !self.rain {
            return 0;
        }
        let intensity = 0.65 + 0.25 * (time * 0.035).sin();
        ((if self.reduced { MAX_RAIN / 3 } else { MAX_RAIN }) as f64 * intensity) as usize
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_and_configurable() {
        let mut w = Weather::default();
        for t in 0..10000 {
            assert!(w.rain_count(t as f64) <= MAX_RAIN);
        }
        w.reduced = true;
        assert!(w.rain_count(0.0) < MAX_RAIN / 3);
        w.rain = false;
        assert_eq!(w.rain_count(0.0), 0);
    }
}
