//! Rack: ordered chain of components, processed in place on the host buffer.

use std::sync::Arc;

use nih_plug::prelude::*;

use crate::components::{
    cabinet::Cabinet,
    delay::{Delay, DelayParams},
    gain::{Gain, GainParams},
    overdrive::{Overdrive, OverdriveParams},
    AudioComponent,
};

/// Bypass crossfade length.
const BYPASS_FADE_MS: f32 = 10.0;

/// Parameter tree for the Rack. The `id_prefix`es make parameter ids unique and stable
/// (`gain_gain`, `od_drive`, `dly_time`, ...): hosts store automation by these ids, so they
/// must never change once released.
#[derive(Params, Default)]
pub struct RackParams {
    #[nested(id_prefix = "gain", group = "Gain")]
    pub gain: Arc<GainParams>,
    #[nested(id_prefix = "od", group = "Overdrive")]
    pub overdrive: Arc<OverdriveParams>,
    #[nested(id_prefix = "dly", group = "Delay")]
    pub delay: Arc<DelayParams>,
}

struct Slot {
    component: Box<dyn AudioComponent>,
    /// Current wet amount of the bypass crossfade: 1 = active, 0 = fully bypassed.
    wet: f32,
}

pub struct Rack {
    slots: Vec<Slot>,
    /// One pre-allocated scratch buffer per channel: holds the dry input of the current
    /// component while it writes its output into the host buffer.
    scratch: Vec<Vec<f32>>,
    fade_step: f32,
}

impl Rack {
    /// Default MVP chain. Built on a non-RT thread; the chain shape is fixed at runtime
    /// (bypass per slot is supported, reordering is out of scope for the MVP).
    pub fn new_default(params: &RackParams) -> Self {
        Self::from_components(vec![
            Box::new(Gain::new(params.gain.clone())),
            Box::new(Overdrive::new(params.overdrive.clone())),
            Box::new(Cabinet::default()),
            Box::new(Delay::new(params.delay.clone())),
        ])
    }

    /// Non-RT. Arbitrary chain (used by tests; later by presets that change the chain).
    pub fn from_components(components: Vec<Box<dyn AudioComponent>>) -> Self {
        Self {
            slots: components
                .into_iter()
                .map(|component| {
                    let wet = if component.is_bypassed() { 0.0 } else { 1.0 };
                    Slot { component, wet }
                })
                .collect(),
            scratch: Vec::new(),
            fade_step: 1.0,
        }
    }

    /// Non-RT.
    pub fn prepare(&mut self, sample_rate: f32, max_block_size: usize, num_channels: usize) {
        self.scratch = vec![vec![0.0; max_block_size]; num_channels];
        self.fade_step = 1.0 / (BYPASS_FADE_MS * 0.001 * sample_rate).max(1.0);
        for s in &mut self.slots {
            s.component.prepare(sample_rate, max_block_size, num_channels);
        }
    }

    /// RT-safe.
    pub fn reset(&mut self) {
        for s in &mut self.slots {
            s.component.reset();
            s.wet = if s.component.is_bypassed() { 0.0 } else { 1.0 };
        }
    }

    /// RT-safe. `channels[ch][..num_samples]`, all channels equally long.
    pub fn process(&mut self, channels: &mut [&mut [f32]]) {
        let n = channels.first().map_or(0, |c| c.len());
        let step = self.fade_step;

        for slot in &mut self.slots {
            let target = if slot.component.is_bypassed() { 0.0 } else { 1.0 };
            let start = slot.wet;

            if start == 0.0 && target == 0.0 {
                continue; // fully bypassed: buffer passes through untouched
            }
            if start == 0.0 {
                // Waking up from full bypass: drop stale state (old delay tail, filter memory).
                slot.component.reset();
            }

            let comp = &mut slot.component;
            comp.begin_block(n);
            for (ch, (buf, scratch)) in channels.iter_mut().zip(&mut self.scratch).enumerate() {
                let dry = &mut scratch[..n];
                dry.copy_from_slice(buf);
                comp.process(ch, dry, buf);

                if start != 1.0 || target != 1.0 {
                    // Linear crossfade dry <-> wet; identical ramp for every channel.
                    let delta = if target > start { step } else { -step };
                    let mut w = start;
                    for (o, &d) in buf.iter_mut().zip(dry.iter()) {
                        w = (w + delta).clamp(0.0, 1.0);
                        *o = d + w * (*o - d);
                    }
                }
            }
            if start != target {
                let delta = if target > start { step } else { -step };
                slot.wet = (start + delta * n as f32).clamp(0.0, 1.0);
            }
        }
    }

    pub fn latency_samples(&self) -> u32 {
        self.slots.iter().map(|s| s.component.latency_samples()).sum()
    }
}
