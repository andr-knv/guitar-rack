//! Behavioural tests for stage-2 components at their default parameter values.
//! (Outside a host, nih-plug smoothers sit at the default value, so these are exact.)

mod common;
use common::*;

use guitar_rack::components::{
    delay::{Delay, DelayParams},
    gain::{Gain, GainParams},
    overdrive::{Overdrive, OverdriveParams},
};

#[test]
fn gain_at_0db_is_transparent() {
    let x = sine(1_000, 440.0, 0.5);
    let y = run_mono(&mut Gain::new(arc::<GainParams>()), &x, 64);
    assert!(x.iter().zip(&y).all(|(a, b)| (a - b).abs() < 1e-6));
}

#[test]
fn delay_impulse_response() {
    // Defaults: 350 ms, feedback 35 %, level 30 %, dry at unity.
    let len = (SR * 1.2) as usize;
    let y = run_mono(&mut Delay::new(arc::<DelayParams>()), &impulse(len), 128);
    let d = 350 * (SR as usize / 1000); // 16800 samples

    assert_eq!(y[0], 1.0, "dry passes at unity");
    assert!(y[1..d].iter().all(|&v| v == 0.0), "nothing before the first echo");
    assert!((y[d] - 0.30).abs() < 1e-6, "1st echo = level");
    assert!((y[2 * d] - 0.30 * 0.35).abs() < 1e-6, "2nd echo = level * feedback");
    assert!((y[3 * d] - 0.30 * 0.35 * 0.35).abs() < 1e-6);
}

#[test]
fn delay_block_size_does_not_change_output() {
    let x = sine(40_000, 220.0, 0.8);
    let a = run_mono(&mut Delay::new(arc::<DelayParams>()), &x, 512);
    let b = run_mono(&mut Delay::new(arc::<DelayParams>()), &x, 37);
    assert_eq!(a, b);
}

#[test]
fn overdrive_is_bounded_finite_and_dc_free() {
    let x = sine(48_000, 110.0, 1.0);
    let y = run_mono(&mut Overdrive::new(arc::<OverdriveParams>()), &x, 256);
    assert!(y.iter().all(|v| v.is_finite()));
    // tanh output <= 1, DC blocker overshoot is small, level default -6 dB (~0.5).
    let peak = y.iter().fold(0f32, |m, v| m.max(v.abs()));
    assert!(peak < 0.75, "peak {peak}");
    let tail = &y[24_000..];
    let mean = tail.iter().sum::<f32>() / tail.len() as f32;
    assert!(mean.abs() < 1e-3, "DC {mean}");
}

#[test]
fn overdrive_adds_harmonics() {
    // Energy at 3rd harmonic (330 Hz) of a 110 Hz sine must appear after clipping.
    let x = sine(48_000, 110.0, 0.8);
    let y = run_mono(&mut Overdrive::new(arc::<OverdriveParams>()), &x, 256);
    let mag = |sig: &[f32], hz: f32| {
        let (mut re, mut im) = (0f64, 0f64);
        for (n, &v) in sig.iter().enumerate() {
            let ph = std::f64::consts::TAU * hz as f64 * n as f64 / SR as f64;
            re += v as f64 * ph.cos();
            im += v as f64 * ph.sin();
        }
        (re * re + im * im).sqrt() / sig.len() as f64
    };
    let h1 = mag(&y[4_800..], 110.0);
    let h3 = mag(&y[4_800..], 330.0);
    assert!(h3 / h1 > 0.05, "h3/h1 = {}", h3 / h1);
    assert!(mag(&x, 330.0) / mag(&x, 110.0) < 1e-3);
}
