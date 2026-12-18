//! Gain: smoothed linear gain, -24..+24 dB.

use std::sync::Arc;

use nih_plug::prelude::*;

use super::{bypass_param, gain_param, AudioComponent};

#[derive(Params)]
pub struct GainParams {
    #[id = "bypass"]
    pub bypass: BoolParam,
    #[id = "gain"]
    pub gain: FloatParam,
}

impl Default for GainParams {
    fn default() -> Self {
        Self { bypass: bypass_param(), gain: gain_param("Gain", 0.0, -24.0, 24.0) }
    }
}

pub struct Gain {
    params: Arc<GainParams>,
    gain: Vec<f32>,
}

impl Gain {
    pub fn new(params: Arc<GainParams>) -> Self {
        Self { params, gain: Vec::new() }
    }
}

impl AudioComponent for Gain {
    fn id(&self) -> &'static str {
        "gain"
    }

    fn prepare(&mut self, _sample_rate: f32, max_block_size: usize, _channels: usize) {
        super::snap_smoothers(&[&self.params.gain]);
        self.gain = vec![1.0; max_block_size];
    }

    fn reset(&mut self) {}

    fn is_bypassed(&self) -> bool {
        self.params.bypass.value()
    }

    fn begin_block(&mut self, n: usize) {
        super::fill_mapped(&self.params.gain, &mut self.gain, n, |g| g);
    }

    fn process(&mut self, _ch: usize, input: &[f32], output: &mut [f32]) {
        for ((o, &x), &g) in output.iter_mut().zip(input).zip(&self.gain) {
            *o = x * g;
        }
    }
}
