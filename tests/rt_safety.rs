//! RT-safety: `Rack::process` must never touch the heap.
//!
//! A counting global allocator records allocations made on *this* thread while armed.
//! (Each integration test file is its own binary, so the allocator affects only this file.)

mod common;
use common::*;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use guitar_rack::components::AudioComponent;
use guitar_rack::rack::{Rack, RackParams};

struct Counting;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
thread_local!(static ARMED: Cell<bool> = const { Cell::new(false) });

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if ARMED.with(|a| a.get()) {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if ARMED.with(|a| a.get()) {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        if ARMED.with(|a| a.get()) {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn no_alloc<R>(f: impl FnOnce() -> R) -> R {
    ALLOCS.store(0, Ordering::Relaxed);
    ARMED.with(|a| a.set(true));
    let r = f();
    ARMED.with(|a| a.set(false));
    assert_eq!(ALLOCS.load(Ordering::Relaxed), 0, "heap activity on the audio path");
    r
}

const MAX_BLOCK: usize = 512;

fn drive_stereo(rack: &mut Rack, blocks: &[usize]) {
    let mut l = sine(MAX_BLOCK, 110.0, 0.9);
    let mut r = sine(MAX_BLOCK, 165.0, 0.9);
    no_alloc(|| {
        for &n in blocks {
            let mut chans: [&mut [f32]; 2] = [&mut l[..n], &mut r[..n]];
            rack.process(&mut chans);
        }
        rack.reset();
    });
    assert!(l.iter().chain(&r).all(|v| v.is_finite()));
}

#[test]
fn default_rack_process_does_not_allocate() {
    let params = RackParams::default();
    let mut rack = Rack::new_default(&params);
    rack.prepare(SR, MAX_BLOCK, 2);
    drive_stereo(&mut rack, &[512, 1, 64, 511, 512, 7, 300, 512, 512]);
}

/// Test component whose bypass is flipped from "the GUI thread" via an atomic.
struct Toggle(Arc<AtomicBool>, f32);
impl AudioComponent for Toggle {
    fn id(&self) -> &'static str {
        "toggle"
    }
    fn prepare(&mut self, _: f32, _: usize, _: usize) {}
    fn reset(&mut self) {}
    fn is_bypassed(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
    fn process(&mut self, _: usize, i: &[f32], o: &mut [f32]) {
        o.iter_mut().zip(i).for_each(|(o, i)| *o = i * self.1);
    }
}

#[test]
fn bypass_crossfades_without_clicks_or_allocations() {
    let bypass = Arc::new(AtomicBool::new(false));
    let mut rack = Rack::from_components(vec![Box::new(Toggle(bypass.clone(), 0.0))]);
    rack.prepare(SR, 64, 1);

    // Active mute component: constant 1.0 in -> 0.0 out.
    let mut out = Vec::new();
    let run = |rack: &mut Rack, blocks: usize, out: &mut Vec<f32>| {
        for _ in 0..blocks {
            let mut b = [1.0f32; 64];
            no_alloc(|| rack.process(&mut [&mut b[..]]));
            out.extend_from_slice(&b);
        }
    };
    run(&mut rack, 4, &mut out);
    bypass.store(true, Ordering::Relaxed);
    run(&mut rack, 12, &mut out); // 10 ms fade = 480 samples < 12*64
    bypass.store(false, Ordering::Relaxed);
    run(&mut rack, 12, &mut out);

    assert!(out[..256].iter().all(|&v| v == 0.0));
    assert_eq!(out[256 + 11 * 64], 1.0, "fully bypassed after the fade");
    assert_eq!(*out.last().unwrap(), 0.0, "active again after the fade");
    let max_jump = out.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0f32, f32::max);
    assert!(max_jump <= 1.0 / 480.0 + 1e-6, "step {max_jump} => click");
}
