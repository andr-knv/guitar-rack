#![allow(dead_code)]
use std::sync::Arc;

use guitar_rack::components::AudioComponent;

pub const SR: f32 = 48_000.0;

/// Run a component over a whole mono signal in blocks of `block`.
pub fn run_mono(c: &mut dyn AudioComponent, input: &[f32], block: usize) -> Vec<f32> {
    c.prepare(SR, block, 1);
    let mut out = vec![0.0; input.len()];
    for (i, o) in input.chunks(block).zip(out.chunks_mut(block)) {
        c.begin_block(i.len());
        c.process(0, i, o);
    }
    out
}

pub fn impulse(len: usize) -> Vec<f32> {
    let mut v = vec![0.0; len];
    v[0] = 1.0;
    v
}

pub fn sine(len: usize, hz: f32, amp: f32) -> Vec<f32> {
    (0..len).map(|n| amp * (std::f32::consts::TAU * hz * n as f32 / SR).sin()).collect()
}

pub fn arc<T: Default>() -> Arc<T> {
    Arc::new(T::default())
}
