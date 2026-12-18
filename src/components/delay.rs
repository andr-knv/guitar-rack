//! Delay: ring-buffer delay with feedback and mix (stage 2).
use super::AudioComponent;

#[derive(Default)]
pub struct Delay;

impl AudioComponent for Delay {
    fn id(&self) -> &'static str { "delay" }
    fn prepare(&mut self, _sr: f32, _max_block: usize, _channels: usize) {}
    fn reset(&mut self) {}
    fn process(&mut self, _ch: usize, input: &[f32], output: &mut [f32]) {
        output.copy_from_slice(input); // TODO(stage 2): ring buffer delay
    }
}
