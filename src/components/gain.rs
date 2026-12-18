//! Gain: smoothed linear gain (stage 2).
use super::AudioComponent;

#[derive(Default)]
pub struct Gain;

impl AudioComponent for Gain {
    fn id(&self) -> &'static str { "gain" }
    fn prepare(&mut self, _sr: f32, _max_block: usize, _channels: usize) {}
    fn reset(&mut self) {}
    fn process(&mut self, _ch: usize, input: &[f32], output: &mut [f32]) {
        output.copy_from_slice(input); // TODO(stage 2): smoothed gain
    }
}
