use std::ffi::c_void;
use std::hint::black_box;
use std::time::Instant;

use ffi_swift::hot;
use ffi_swift::*;

const CHUNK: usize = 64 * 1024;
const ROUNDS: usize = 10_000;
const RUNS: usize = 3;

extern "C" fn sink(ctx: *mut c_void, pane: u64, ptr: *const u8, len: usize) {
    let sum = unsafe { &mut *(ctx as *mut u64) };
    *sum = sum.wrapping_add(pane).wrapping_add(len as u64).wrapping_add(unsafe { *ptr.add(len - 1) } as u64);
}

fn main() {
    let mut buf = vec![0u8; CHUNK];
    for (i, b) in buf.iter_mut().enumerate() {
        *b = (i % 251) as u8;
    }
    let mut sum = 0u64;
    orrery_term_set_byte_cb(&mut sum as *mut u64 as *mut c_void, Some(sink));
    assert!(hot::register(1));
    println!("bench term hot path: {ROUNDS} x {CHUNK} bytes, {RUNS} runs");
    for run in 0..RUNS {
        let t = Instant::now();
        for _ in 0..ROUNDS {
            black_box(hot::deliver(1, black_box(&buf)));
        }
        let c_ms = t.elapsed().as_secs_f64() * 1000.0 / ROUNDS as f64;
        let t = Instant::now();
        for _ in 0..ROUNDS {
            let dto = TermEventDto::Data { bytes: black_box(buf.clone()) };
            let TermEventDto::Data { bytes } = dto else { unreachable!() };
            let raw = <Vec<u8> as uniffi::Lower<UniFfiTag>>::lower(bytes);
            let back = <Vec<u8> as uniffi::Lift<UniFfiTag>>::try_lift(raw).unwrap();
            black_box(back);
        }
        let u_ms = t.elapsed().as_secs_f64() * 1000.0 / ROUNDS as f64;
        println!("run {run}: c_abi {c_ms:.5} ms/call, uniffi_vec_u8 (clone + lower + lift) {u_ms:.5} ms/call, ratio {:.1}x", u_ms / c_ms);
        assert!(c_ms < 0.1, "c abi over 0.1 ms");
    }
    hot::unregister(1);
    orrery_term_clear_byte_cb();
    black_box(sum);
}
