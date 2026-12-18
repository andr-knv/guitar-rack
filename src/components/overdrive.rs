//! Overdrive: drive -> (+bias) -> tanh (ADAA) -> DC blocker -> tone low-pass -> level.

use std::sync::Arc;

use nih_plug::prelude::*;

use super::{bypass_param, fill_mapped, gain_param, AudioComponent};
use crate::dsp::filters::{DcBlocker, OnePoleLowpass};
use crate::dsp::waveshaper::TanhAdaa;

#[derive(Params)]
pub struct OverdriveParams {
    #[id = "bypass"]
    pub bypass: BoolParam,
    /// Pre-gain into the clipper.
    #[id = "drive"]
    pub drive: FloatParam,
    /// Post-clip low-pass cutoff.
    #[id = "tone"]
    pub tone: FloatParam,
    /// DC offset before the clipper -> asymmetric clipping -> even harmonics.
    #[id = "bias"]
    pub bias: FloatParam,
    #[id = "level"]
    pub level: FloatParam,
}

impl Default for OverdriveParams {
    fn default() -> Self {
        Self {
            bypass: bypass_param(),
            drive: gain_param("Drive", 12.0, 0.0, 40.0),
            tone: FloatParam::new(
                "Tone",
                4_000.0,
                FloatRange::Skewed { min: 500.0, max: 12_000.0, factor: FloatRange::skew_factor(-1.5) },
            )
            .with_smoother(SmoothingStyle::Logarithmic(50.0))
            .with_value_to_string(formatters::v2s_f32_hz_then_khz(1))
            .with_string_to_value(formatters::s2v_f32_hz_then_khz()),
            bias: FloatParam::new("Bias", 0.0, FloatRange::Linear { min: 0.0, max: 0.5 })
                .with_smoother(SmoothingStyle::Linear(50.0))
                .with_value_to_string(formatters::v2s_f32_rounded(2)),
            level: gain_param("Level", -6.0, -36.0, 6.0),
        }
    }
}

#[derive(Default, Clone, Copy)]
struct ChannelState {
    shaper: TanhAdaa,
    dc: DcBlocker,
    tone: OnePoleLowpass,
}

pub struct Overdrive {
    params: Arc<OverdriveParams>,
    sample_rate: f32,
    channels: Vec<ChannelState>,
    // Per-block parameter buffers (shared by all channels).
    drive: Vec<f32>,
    tone_coef: Vec<f32>,
    bias: Vec<f32>,
    level: Vec<f32>,
}

impl Overdrive {
    pub fn new(params: Arc<OverdriveParams>) -> Self {
        Self {
            params,
            sample_rate: 48_000.0,
            channels: Vec::new(),
            drive: Vec::new(),
            tone_coef: Vec::new(),
            bias: Vec::new(),
            level: Vec::new(),
        }
    }
}

impl AudioComponent for Overdrive {
    fn id(&self) -> &'static str {
        "overdrive"
    }

    fn prepare(&mut self, sample_rate: f32, max_block_size: usize, num_channels: usize) {
        let p = &self.params;
        super::snap_smoothers(&[&p.drive, &p.tone, &p.bias, &p.level]);
        self.sample_rate = sample_rate;
        let mut st = ChannelState::default();
        st.dc.set_sample_rate(sample_rate);
        self.channels = vec![st; num_channels];
        self.drive = vec![0.0; max_block_size];
        self.tone_coef = vec![0.0; max_block_size];
        self.bias = vec![0.0; max_block_size];
        self.level = vec![0.0; max_block_size];
    }

    fn reset(&mut self) {
        for c in &mut self.channels {
            c.shaper.reset();
            c.dc.reset();
            c.tone.reset();
        }
    }

    fn is_bypassed(&self) -> bool {
        self.params.bypass.value()
    }

    fn begin_block(&mut self, n: usize) {
        let p = &self.params;
        let sr = self.sample_rate;
        fill_mapped(&p.drive, &mut self.drive, n, |g| g);
        fill_mapped(&p.tone, &mut self.tone_coef, n, |hz| OnePoleLowpass::coef(hz, sr));
        fill_mapped(&p.bias, &mut self.bias, n, |b| b);
        fill_mapped(&p.level, &mut self.level, n, |g| g);
    }

    fn process(&mut self, ch: usize, input: &[f32], output: &mut [f32]) {
        let st = &mut self.channels[ch];
        for (i, (o, &x)) in output.iter_mut().zip(input).enumerate() {
            let y = st.shaper.process(x * self.drive[i] + self.bias[i]);
            let y = st.dc.process(y);
            let y = st.tone.process(y, self.tone_coef[i]);
            *o = y * self.level[i];
        }
    }
}
