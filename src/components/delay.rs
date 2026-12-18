//! Delay: fractional ring-buffer delay with feedback. Dry stays at unity (pedal-style),
//! `Level` sets the wet amount. Smoothed time changes glide like a tape delay.

use std::sync::Arc;

use nih_plug::prelude::*;

use super::{bypass_param, fill_mapped, AudioComponent};
use crate::dsp::ring_buffer::DelayLine;

pub const MAX_DELAY_MS: f32 = 2_000.0;

#[derive(Params)]
pub struct DelayParams {
    #[id = "bypass"]
    pub bypass: BoolParam,
    #[id = "time"]
    pub time_ms: FloatParam,
    #[id = "feedback"]
    pub feedback: FloatParam,
    #[id = "level"]
    pub level: FloatParam,
}

impl Default for DelayParams {
    fn default() -> Self {
        Self {
            bypass: bypass_param(),
            time_ms: FloatParam::new(
                "Time",
                350.0,
                FloatRange::Skewed { min: 1.0, max: MAX_DELAY_MS, factor: FloatRange::skew_factor(-1.5) },
            )
            .with_smoother(SmoothingStyle::Linear(150.0))
            .with_unit(" ms")
            .with_value_to_string(formatters::v2s_f32_rounded(0)),
            feedback: FloatParam::new("Feedback", 0.35, FloatRange::Linear { min: 0.0, max: 0.95 })
                .with_smoother(SmoothingStyle::Linear(50.0))
                .with_unit("%")
                .with_value_to_string(formatters::v2s_f32_percentage(0))
                .with_string_to_value(formatters::s2v_f32_percentage()),
            level: FloatParam::new("Level", 0.3, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_smoother(SmoothingStyle::Linear(50.0))
                .with_unit("%")
                .with_value_to_string(formatters::v2s_f32_percentage(0))
                .with_string_to_value(formatters::s2v_f32_percentage()),
        }
    }
}

pub struct Delay {
    params: Arc<DelayParams>,
    sample_rate: f32,
    lines: Vec<DelayLine>,
    time_samples: Vec<f32>,
    feedback: Vec<f32>,
    level: Vec<f32>,
}

impl Delay {
    pub fn new(params: Arc<DelayParams>) -> Self {
        Self {
            params,
            sample_rate: 48_000.0,
            lines: Vec::new(),
            time_samples: Vec::new(),
            feedback: Vec::new(),
            level: Vec::new(),
        }
    }
}

impl AudioComponent for Delay {
    fn id(&self) -> &'static str {
        "delay"
    }

    fn prepare(&mut self, sample_rate: f32, max_block_size: usize, num_channels: usize) {
        let p = &self.params;
        super::snap_smoothers(&[&p.time_ms, &p.feedback, &p.level]);
        self.sample_rate = sample_rate;
        let cap = (MAX_DELAY_MS * 0.001 * sample_rate).ceil() as usize + 1;
        self.lines = (0..num_channels).map(|_| DelayLine::new(cap)).collect();
        self.time_samples = vec![0.0; max_block_size];
        self.feedback = vec![0.0; max_block_size];
        self.level = vec![0.0; max_block_size];
    }

    fn reset(&mut self) {
        self.lines.iter_mut().for_each(DelayLine::clear);
    }

    fn is_bypassed(&self) -> bool {
        self.params.bypass.value()
    }

    fn begin_block(&mut self, n: usize) {
        let p = &self.params;
        let ms_to_samples = self.sample_rate / 1000.0; // exact for 44.1k/48k/96k
        fill_mapped(&p.time_ms, &mut self.time_samples, n, |ms| ms * ms_to_samples);
        fill_mapped(&p.feedback, &mut self.feedback, n, |v| v);
        fill_mapped(&p.level, &mut self.level, n, |v| v);
    }

    fn process(&mut self, ch: usize, input: &[f32], output: &mut [f32]) {
        let line = &mut self.lines[ch];
        for (i, (o, &x)) in output.iter_mut().zip(input).enumerate() {
            let wet = line.read(self.time_samples[i]);
            line.write(x + wet * self.feedback[i]);
            *o = x + wet * self.level[i];
        }
    }
}
