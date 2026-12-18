//! Rack components (effects). Every component implements [`AudioComponent`].
//!
//! ## Parameters
//! Each component owns an `Arc<XxxParams>` (a nih-plug `#[derive(Params)]` group). The same
//! `Arc` is nested into the plugin's parameter tree, so the host/GUI write values atomically
//! and the audio thread reads them lock-free. Smoothed values are pulled once per block in
//! `begin_block` into pre-allocated buffers, so every channel sees identical values.

use nih_plug::prelude::*;

pub mod cabinet;
pub mod delay;
pub mod gain;
pub mod overdrive;

/// A single effect in the Rack.
///
/// ## Threading contract
/// * [`prepare`](Self::prepare) runs on a non-RT thread (host `initialize()`): allocate here.
/// * Everything else runs on the audio thread and must be RT-safe:
///   no allocation, no locks, no I/O, no logging.
///
/// ## Why `channel` is passed explicitly
/// The `(input, output)` slice signature from the spec is kept, but stateful effects
/// (delay lines, filter state) need separate state per channel. The Rack calls
/// `begin_block` once, then `process` once per channel with the same `num_samples`.
pub trait AudioComponent: Send {
    /// Stable identifier used by presets.
    fn id(&self) -> &'static str;

    /// Non-RT. Pre-allocate every buffer the component will ever need.
    fn prepare(&mut self, sample_rate: f32, max_block_size: usize, num_channels: usize);

    /// RT-safe. Clear internal state (e.g. on transport stop) without freeing memory.
    fn reset(&mut self);

    /// RT-safe. Whether the user bypassed this slot (the Rack crossfades around it).
    fn is_bypassed(&self) -> bool {
        false
    }

    /// RT-safe. Called once per block before the per-channel `process` calls.
    /// Read parameters / advance smoothers here so all channels see identical values.
    fn begin_block(&mut self, _num_samples: usize) {}

    /// RT-safe. `input.len() == output.len() <= max_block_size`.
    fn process(&mut self, channel: usize, input: &[f32], output: &mut [f32]);

    /// Latency introduced by this component, reported to the host.
    fn latency_samples(&self) -> u32 {
        0
    }
}

/// Gain parameter stored as a *linear* factor (smoothed in that domain, no per-sample
/// `powf`), displayed and entered in dB.
pub(crate) fn gain_param(name: &str, default_db: f32, min_db: f32, max_db: f32) -> FloatParam {
    FloatParam::new(
        name,
        util::db_to_gain(default_db),
        FloatRange::Skewed {
            min: util::db_to_gain(min_db),
            max: util::db_to_gain(max_db),
            factor: FloatRange::gain_skew_factor(min_db, max_db),
        },
    )
    .with_smoother(SmoothingStyle::Logarithmic(50.0))
    .with_unit(" dB")
    .with_value_to_string(formatters::v2s_f32_gain_to_db(1))
    .with_string_to_value(formatters::s2v_f32_gain_to_db())
}

pub(crate) fn bypass_param() -> BoolParam {
    BoolParam::new("Bypass", false)
}

/// Non-RT. Snap smoothers to the parameters' current values, so processing starts at the
/// right value instead of gliding from 0 (also makes components usable outside a host).
pub(crate) fn snap_smoothers(params: &[&FloatParam]) {
    for p in params {
        p.smoothed.reset(p.value());
    }
}

/// Fill `buf[..n]` with the next `n` smoothed values of `param`, mapped through `f`.
/// When the parameter is not moving, `f` is evaluated once instead of `n` times.
#[inline]
pub(crate) fn fill_mapped(param: &FloatParam, buf: &mut [f32], n: usize, f: impl Fn(f32) -> f32) {
    let s = &param.smoothed;
    if s.is_smoothing() {
        s.next_block(buf, n);
        buf[..n].iter_mut().for_each(|v| *v = f(*v));
    } else {
        buf[..n].fill(f(s.next()));
    }
}
