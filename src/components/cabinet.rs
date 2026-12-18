//! Cabinet IR: uniformly-partitioned FFT convolution (stage 3).
//! IR files are decoded and resampled off the audio thread, then handed over via SPSC.
use super::AudioComponent;

#[derive(Default)]
pub struct Cabinet;

impl AudioComponent for Cabinet {
    fn id(&self) -> &'static str { "cabinet" }
    fn prepare(&mut self, _sr: f32, _max_block: usize, _channels: usize) {}
    fn reset(&mut self) {}
    fn process(&mut self, _ch: usize, input: &[f32], output: &mut [f32]) {
        output.copy_from_slice(input); // TODO(stage 3): partitioned convolution
    }
}
