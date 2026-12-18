//! Fixed-capacity circular delay line with fractional (linear-interpolated) reads.

pub struct DelayLine {
    buf: Vec<f32>,
    mask: usize,
    write: usize,
}

impl DelayLine {
    /// Non-RT. Capacity is rounded up to a power of two so wrapping is a bit-mask.
    /// The longest usable delay is `capacity - 2` samples (room for the interpolation tap).
    pub fn new(min_capacity: usize) -> Self {
        let cap = (min_capacity + 2).next_power_of_two();
        Self { buf: vec![0.0; cap], mask: cap - 1, write: 0 }
    }

    /// Longest delay (in samples) that [`read`](Self::read) accepts without clamping.
    #[inline]
    pub fn max_delay(&self) -> f32 {
        (self.buf.len() - 2) as f32
    }

    /// RT-safe. Zero the contents without freeing memory.
    pub fn clear(&mut self) {
        self.buf.fill(0.0);
        self.write = 0;
    }

    /// RT-safe. Sample written `delay` samples ago; `delay` is clamped to `[1, max_delay]`.
    #[inline]
    pub fn read(&self, delay: f32) -> f32 {
        let d = delay.clamp(1.0, self.max_delay());
        let whole = d as usize; // d >= 1, so truncation == floor
        let frac = d - whole as f32;
        let a = self.buf[self.write.wrapping_sub(whole) & self.mask];
        let b = self.buf[self.write.wrapping_sub(whole + 1) & self.mask];
        a + frac * (b - a)
    }

    /// RT-safe. Append one sample.
    #[inline]
    pub fn write(&mut self, x: f32) {
        self.buf[self.write] = x;
        self.write = (self.write + 1) & self.mask;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_delay_returns_impulse_at_right_time() {
        let mut d = DelayLine::new(16);
        let mut out = Vec::new();
        for n in 0..10 {
            out.push(d.read(4.0));
            d.write(if n == 0 { 1.0 } else { 0.0 });
        }
        assert_eq!(out, [0., 0., 0., 0., 1., 0., 0., 0., 0., 0.]);
    }

    #[test]
    fn fractional_delay_interpolates() {
        let mut d = DelayLine::new(16);
        d.write(1.0);
        d.write(0.0);
        // impulse is 2 samples ago, 2.5 -> halfway between 2 (1.0) and 3 (0.0)
        assert!((d.read(2.5) - 0.5).abs() < 1e-6);
        assert!((d.read(1.5) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn wraps_around_capacity() {
        let mut d = DelayLine::new(8); // capacity 16
        for n in 0..100 {
            let y = d.read(5.0);
            if n >= 5 {
                assert_eq!(y, (n - 5) as f32);
            }
            d.write(n as f32);
        }
    }
}
