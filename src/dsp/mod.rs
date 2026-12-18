//! Reusable, allocation-free DSP building blocks (filled in from stage 2 on).
//!
//! * `ring_buffer` — fixed-capacity circular delay line (Delay).
//! * `convolver`   — uniformly-partitioned FFT convolver (Cabinet IR).
//! * `limiter`     — look-ahead-free peak limiter with fast attack (Global FX).
//! * `util`        — dB <-> gain, denormal flushing, etc.
