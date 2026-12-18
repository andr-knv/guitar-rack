# guitar-rack
Modular guitar processor MVP in Rust (nih-plug): Rack of components → Global FX.
Builds as VST3 / CLAP plugin and as a standalone app (CPAL: WASAPI on Windows, or JACK).

## Build

```bash
# VST3 + CLAP bundles -> target/bundled/
cargo xtask bundle guitar_rack --release

# Standalone: list audio devices, then run with a chosen device
cargo run --release --features standalone -- --list-devices
cargo run --release --features standalone -- --backend wasapi \
    --input-device "<name>" --output-device "<name>" --period-size 128
```

Features: `standalone`, `asio` (device listing only for now; needs ASIO SDK + LLVM),
`rt-alloc-check` (panics on heap allocation inside `process()` in debug builds).

Status: stage 2 — Gain, Overdrive (tanh + ADAA), Delay with smoothed params and click-free
per-slot bypass; temporary slider GUI. Cabinet IR and Global FX are still pass-through.

```bash
cargo test   # DSP checks + RT-safety test (counting allocator around Rack::process)
```
