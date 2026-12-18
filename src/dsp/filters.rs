//! Simple first-order filters.

use std::f32::consts::TAU;

/// One-pole low-pass: `y += a * (x - y)`. Coefficient is passed per sample so it can follow
/// a smoothed cutoff without recomputing state.
#[derive(Default, Clone, Copy)]
pub struct OnePoleLowpass {
    y: f32,
}

impl OnePoleLowpass {
    /// Coefficient for cutoff `hz` at `sample_rate` (exact for the impulse-invariant one-pole).
    #[inline]
    pub fn coef(hz: f32, sample_rate: f32) -> f32 {
        1.0 - (-TAU * hz / sample_rate).exp()
    }

    #[inline]
    pub fn process(&mut self, x: f32, coef: f32) -> f32 {
        self.y += coef * (x - self.y);
        self.y
    }

    pub fn reset(&mut self) {
        self.y = 0.0;
    }
}

/// DC blocker: `y[n] = x[n] - x[n-1] + r * y[n-1]`, ~20 Hz corner.
#[derive(Clone, Copy)]
pub struct DcBlocker {
    r: f32,
    x1: f32,
    y1: f32,
}

impl Default for DcBlocker {
    fn default() -> Self {
        Self { r: 0.995, x1: 0.0, y1: 0.0 }
    }
}

impl DcBlocker {
    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        self.r = 1.0 - TAU * 20.0 / sample_rate;
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let y = x - self.x1 + self.r * self.y1;
        self.x1 = x;
        self.y1 = y;
        y
    }

    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.y1 = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dc_blocker_removes_offset() {
        let mut dc = DcBlocker::default();
        dc.set_sample_rate(48_000.0);
        let mut y = 0.0;
        for _ in 0..48_000 {
            y = dc.process(0.5);
        }
        assert!(y.abs() < 1e-3, "residual DC {y}");
    }

    #[test]
    fn lowpass_converges_to_input() {
        let mut lp = OnePoleLowpass::default();
        let a = OnePoleLowpass::coef(1_000.0, 48_000.0);
        let mut y = 0.0;
        for _ in 0..4_800 {
            y = lp.process(1.0, a);
        }
        assert!((y - 1.0).abs() < 1e-4);
    }
}
