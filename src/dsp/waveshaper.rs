//! `tanh` soft clipper with first-order antiderivative anti-aliasing (ADAA).
//!
//! Plain `tanh` at high drive produces harmonics far above Nyquist that fold back as
//! inharmonic aliasing. ADAA replaces `f(x[n])` with the average of `f` over the segment
//! `[x[n-1], x[n]]`:  `y = (F(x[n]) - F(x[n-1])) / (x[n] - x[n-1])`, where
//! `F(x) = ln(cosh(x))`. This suppresses aliasing noticeably at the cost of a half-sample
//! delay and no oversampling buffers. Computed in f64: the difference quotient suffers from
//! cancellation in f32 at high drive.

const EPS: f64 = 1e-6;

#[derive(Default, Clone, Copy)]
pub struct TanhAdaa {
    x1: f64,
    f1: f64, // F(x1), cached
}

/// Numerically stable `ln(cosh(x))`.
#[inline]
fn log_cosh(x: f64) -> f64 {
    let ax = x.abs();
    ax + (-2.0 * ax).exp().ln_1p() - std::f64::consts::LN_2
}

impl TanhAdaa {
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let x = x as f64;
        let f = log_cosh(x);
        let d = x - self.x1;
        let y = if d.abs() < EPS {
            (0.5 * (x + self.x1)).tanh()
        } else {
            (f - self.f1) / d
        };
        self.x1 = x;
        self.f1 = f;
        y as f32
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_and_finite_at_extreme_drive() {
        let mut s = TanhAdaa::default();
        for n in 0..10_000 {
            let x = 1_000.0 * (n as f32 * 0.37).sin();
            let y = s.process(x);
            assert!(y.is_finite() && y.abs() <= 1.0 + 1e-6, "y={y} at n={n}");
        }
    }

    #[test]
    fn matches_tanh_for_slow_signals() {
        let mut s = TanhAdaa::default();
        let mut last = 0.0;
        for n in 0..1_000 {
            last = s.process(n as f32 * 0.002); // slow ramp to 2.0
        }
        // Half-sample delay: compare against tanh at the segment midpoint.
        assert!((last - (1.997f32).tanh()).abs() < 1e-4);
    }
}
