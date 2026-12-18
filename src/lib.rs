//! Guitar Rack — modular guitar processor MVP.
//!
//! Signal flow:  Input -> Rack [Gain -> Overdrive -> Cabinet IR -> Delay] -> Global FX [Master, Limiter] -> Output

pub mod components;
pub mod dsp;
pub mod global_fx;
pub mod gui;
pub mod plugin;
pub mod preset;
pub mod rack;

#[cfg(feature = "standalone")]
pub mod standalone;

pub use plugin::GuitarRack;

nih_plug::nih_export_clap!(plugin::GuitarRack);
nih_plug::nih_export_vst3!(plugin::GuitarRack);
