//! nih-plug `Plugin` implementation: owns the Rack and Global FX.

use std::num::NonZeroU32;
use std::sync::Arc;

use nih_plug::prelude::*;
use nih_plug_egui::EguiState;

use crate::{
    global_fx::GlobalFx,
    gui,
    rack::{Rack, RackParams},
};

pub struct GuitarRack {
    params: Arc<GuitarRackParams>,
    rack: Rack,
    global_fx: GlobalFx,
}

#[derive(Params)]
pub struct GuitarRackParams {
    /// Editor window size, persisted with the host project.
    #[persist = "editor-state"]
    pub editor_state: Arc<EguiState>,

    /// Rack component parameters (nested without prefix: ids come from `RackParams`).
    #[nested(group = "Rack")]
    pub rack: Arc<RackParams>,
}

impl Default for GuitarRack {
    fn default() -> Self {
        let rack_params = Arc::new(RackParams::default());
        Self {
            rack: Rack::new_default(&rack_params),
            params: Arc::new(GuitarRackParams {
                editor_state: gui::default_state(),
                rack: rack_params,
            }),
            global_fx: GlobalFx::default(),
        }
    }
}

impl Plugin for GuitarRack {
    const NAME: &'static str = "Guitar Rack";
    const VENDOR: &'static str = "Guitar Rack Project";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    // Stereo first (default), mono second. Standalone picks layout via `--audio-layout`.
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        gui::create(self.params.clone())
    }

    /// Non-RT: the only place where audio-side memory is allocated.
    fn initialize(
        &mut self,
        layout: &AudioIOLayout,
        config: &BufferConfig,
        context: &mut impl InitContext<Self>,
    ) -> bool {
        let channels = layout.main_output_channels.map_or(0, NonZeroU32::get) as usize;
        let max_block = config.max_buffer_size as usize;
        self.rack.prepare(config.sample_rate, max_block, channels);
        self.global_fx.prepare(config.sample_rate, max_block, channels);
        context.set_latency_samples(self.rack.latency_samples());
        true
    }

    fn reset(&mut self) {
        self.rack.reset();
        self.global_fx.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let channels = buffer.as_slice();
        self.rack.process(channels);
        self.global_fx.process(channels);
        ProcessStatus::Normal
    }
}

impl ClapPlugin for GuitarRack {
    const CLAP_ID: &'static str = "dev.guitar-rack.guitar-rack";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Modular guitar processor");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Stereo,
        ClapFeature::Mono,
        ClapFeature::Distortion,
    ];
}

impl Vst3Plugin for GuitarRack {
    const VST3_CLASS_ID: [u8; 16] = *b"GuitarRackMVP001";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Distortion];
}
