//! Standalone mode.
//!
//! Audio I/O is driven by nih-plug's standalone wrapper (CPAL: WASAPI on Windows,
//! ALSA on Linux, CoreAudio on macOS — or JACK). Device selection is done via its CLI:
//!
//! ```text
//! guitar_rack_standalone --backend wasapi \
//!     --input-device "Line 1/2 (Focusrite USB)" --output-device "Speakers (Focusrite USB)" \
//!     --sample-rate 48000 --period-size 128
//! ```
//!
//! We add one flag of our own, handled *before* nih-plug parses the arguments:
//! `--list-devices` prints every CPAL host and its input/output devices, then exits.

use cpal::traits::{DeviceTrait, HostTrait};

use crate::GuitarRack;

pub fn run() {
    if std::env::args().skip(1).any(|a| a == "--list-devices") {
        list_devices();
        return;
    }
    nih_plug::wrapper::standalone::nih_export_standalone::<GuitarRack>();
}

/// Non-RT, prints to stdout. Names printed here are exactly what `--input-device` /
/// `--output-device` expect.
pub fn list_devices() {
    for host_id in cpal::available_hosts() {
        println!("== Host: {} ==", host_id.name());
        let host = match cpal::host_from_id(host_id) {
            Ok(h) => h,
            Err(e) => {
                println!("   (unavailable: {e})");
                continue;
            }
        };
        let default_in = host.default_input_device().and_then(|d| d.name().ok());
        let default_out = host.default_output_device().and_then(|d| d.name().ok());

        print_group("Inputs", host.input_devices().ok(), default_in.as_deref(), true);
        print_group("Outputs", host.output_devices().ok(), default_out.as_deref(), false);
    }
}

fn print_group(
    title: &str,
    devices: Option<impl Iterator<Item = cpal::Device>>,
    default: Option<&str>,
    input: bool,
) {
    println!("  {title}:");
    let Some(devices) = devices else {
        println!("    (none)");
        return;
    };
    for dev in devices {
        let Ok(name) = dev.name() else { continue };
        let cfg = if input { dev.default_input_config() } else { dev.default_output_config() };
        let info = cfg
            .map(|c| format!("{} ch, {} Hz, {:?}", c.channels(), c.sample_rate().0, c.sample_format()))
            .unwrap_or_else(|_| "no default config".into());
        let mark = if Some(name.as_str()) == default { " [default]" } else { "" };
        println!("    \"{name}\"{mark}  ({info})");
    }
}
