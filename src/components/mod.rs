//! Rack components (effects). Every component implements [`AudioComponent`].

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
/// (delay lines, convolution history) need separate state per channel. The Rack calls
/// `begin_block` once, then `process` once per channel with the same `num_samples`.
pub trait AudioComponent: Send {
    /// Stable identifier used by presets.
    fn id(&self) -> &'static str;

    /// Non-RT. Pre-allocate every buffer the component will ever need.
    fn prepare(&mut self, sample_rate: f32, max_block_size: usize, num_channels: usize);

    /// RT-safe. Clear internal state (e.g. on transport stop) without freeing memory.
    fn reset(&mut self);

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
