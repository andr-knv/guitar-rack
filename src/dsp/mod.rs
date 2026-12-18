//! Reusable, allocation-free DSP building blocks.
//!
//! Every type here allocates only in its constructor / `prepare`-style method;
//! per-sample methods are RT-safe (no allocation, no locks, no I/O).
//!
//! Denormals: nih-plug's process wrapper (VST3, CLAP *and* standalone) enables the CPU's
//! flush-to-zero flag around `process()`, so decaying feedback paths don't stall the CPU.

pub mod filters;
pub mod ring_buffer;
pub mod waveshaper;

// Stage 3: `convolver` (partitioned FFT convolution). Stage 4: `limiter`.
