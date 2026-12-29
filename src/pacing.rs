//! Feedback for presentation-aware frame limits. Pure state, independent of the window API.
pub struct FramePacer {
    budget: f64,
    target: f64,
}
impl FramePacer {
    pub fn new(fps: u32) -> Self {
        let target = 1.0 / fps.max(1) as f64;
        Self {
            budget: target,
            target,
        }
    }
    pub fn update(&mut self, fps: u32, observed: f64) -> f64 {
        let target = 1.0 / fps.max(1) as f64;
        if (target - self.target).abs() > f64::EPSILON {
            self.target = target;
            self.budget = target;
        }
        // Presentation can block independently of CPU rendering. Correct the sleep budget,
        // rather than adding a full frame's sleep before every blocking presentation.
        if observed.is_finite() && observed > 0.0 && observed < 0.1 {
            self.budget = (self.budget + (target - observed) * 0.5).clamp(0.0, target);
        }
        self.budget
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accounts_for_blocking_presentation_and_rate_changes() {
        let mut p = FramePacer::new(60);
        for _ in 0..30 {
            let observed = p.budget + 0.010;
            p.update(60, observed);
        }
        assert!((p.budget + 0.010 - 1.0 / 60.0).abs() < 0.00001);
        for _ in 0..30 {
            let observed = p.budget + 0.010;
            p.update(30, observed);
        }
        assert!((p.budget + 0.010 - 1.0 / 30.0).abs() < 0.00001);
        assert!(p.update(60, f64::NAN).is_finite());
    }
}
