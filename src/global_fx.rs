//! Global FX after the Rack: master volume + output limiter (stage 4).

#[derive(Default)]
pub struct GlobalFx;

impl GlobalFx {
    /// Non-RT.
    pub fn prepare(&mut self, _sample_rate: f32, _max_block_size: usize, _num_channels: usize) {}
    /// RT-safe.
    pub fn reset(&mut self) {}
    /// RT-safe, in place. TODO(stage 4): master gain + limiter (linked stereo).
    pub fn process(&mut self, _channels: &mut [&mut [f32]]) {}
}
