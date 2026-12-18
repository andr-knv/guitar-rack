//! Rack: ordered chain of components, processed in place on the host buffer.

use crate::components::{
    cabinet::Cabinet, delay::Delay, gain::Gain, overdrive::Overdrive, AudioComponent,
};

pub struct Rack {
    components: Vec<Box<dyn AudioComponent>>,
    /// One pre-allocated scratch buffer per channel: lets each component read `input`
    /// while writing `output` (the host buffer) without aliasing.
    scratch: Vec<Vec<f32>>,
}

impl Rack {
    /// Default MVP chain. Built on a non-RT thread; the chain shape is fixed at runtime
    /// in the MVP (per-slot bypass comes later, reordering is out of scope).
    pub fn new_default() -> Self {
        Self {
            components: vec![
                Box::new(Gain::default()),
                Box::new(Overdrive::default()),
                Box::new(Cabinet::default()),
                Box::new(Delay::default()),
            ],
            scratch: Vec::new(),
        }
    }

    /// Non-RT.
    pub fn prepare(&mut self, sample_rate: f32, max_block_size: usize, num_channels: usize) {
        self.scratch = vec![vec![0.0; max_block_size]; num_channels];
        for c in &mut self.components {
            c.prepare(sample_rate, max_block_size, num_channels);
        }
    }

    /// RT-safe.
    pub fn reset(&mut self) {
        self.components.iter_mut().for_each(|c| c.reset());
    }

    /// RT-safe. `channels[ch][..num_samples]`, all channels equally long.
    pub fn process(&mut self, channels: &mut [&mut [f32]]) {
        let n = channels.first().map_or(0, |c| c.len());
        for comp in &mut self.components {
            comp.begin_block(n);
            for (ch, (buf, scratch)) in channels.iter_mut().zip(&mut self.scratch).enumerate() {
                let tmp = &mut scratch[..n];
                tmp.copy_from_slice(buf);
                comp.process(ch, tmp, buf);
            }
        }
    }

    pub fn latency_samples(&self) -> u32 {
        self.components.iter().map(|c| c.latency_samples()).sum()
    }
}
