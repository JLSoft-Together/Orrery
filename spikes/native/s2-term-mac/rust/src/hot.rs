use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::gen::fill_chunk;

pub type ByteCb = extern "C" fn(ctx: *mut c_void, pane: u64, ptr: *const u8, len: usize);

#[derive(Clone, Copy)]
struct Sink {
    ctx: usize,
    cb: ByteCb,
}

fn sink() -> &'static Mutex<Option<Sink>> {
    static S: OnceLock<Mutex<Option<Sink>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(None))
}

struct Stream {
    stop: Arc<AtomicBool>,
    handle: JoinHandle<()>,
}

fn streams() -> &'static Mutex<HashMap<u64, Stream>> {
    static S: OnceLock<Mutex<HashMap<u64, Stream>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(HashMap::new()))
}

fn emit(pane: u64, data: &[u8]) {
    let s = *sink().lock().unwrap();
    if let Some(s) = s {
        (s.cb)(s.ctx as *mut c_void, pane, data.as_ptr(), data.len());
    }
}

#[no_mangle]
pub extern "C" fn orrery_term_set_byte_cb(ctx: *mut c_void, cb: ByteCb) {
    *sink().lock().unwrap() = Some(Sink { ctx: ctx as usize, cb });
}

#[no_mangle]
pub extern "C" fn orrery_term_clear_byte_cb() {
    *sink().lock().unwrap() = None;
}

#[no_mangle]
pub extern "C" fn orrery_spike_start_stream(pane: u64, total: u64, chunk: usize, bytes_per_sec: u64) {
    orrery_spike_stop_stream(pane);
    let stop = Arc::new(AtomicBool::new(false));
    let st = stop.clone();
    let handle = std::thread::spawn(move || {
        let mut buf = Vec::with_capacity(chunk);
        let mut seed = pane.wrapping_add(7);
        let mut sent = 0u64;
        let t0 = Instant::now();
        while !st.load(Ordering::Relaxed) && (total == 0 || sent < total) {
            let n = if total == 0 { chunk } else { chunk.min((total - sent) as usize) };
            fill_chunk(&mut buf, n, &mut seed);
            emit(pane, &buf);
            sent += n as u64;
            if bytes_per_sec > 0 {
                let due = Duration::from_secs_f64(sent as f64 / bytes_per_sec as f64);
                let el = t0.elapsed();
                if due > el {
                    std::thread::sleep(due - el);
                }
            }
        }
    });
    streams().lock().unwrap().insert(pane, Stream { stop, handle });
}

#[no_mangle]
pub extern "C" fn orrery_spike_stop_stream(pane: u64) {
    let s = streams().lock().unwrap().remove(&pane);
    if let Some(s) = s {
        s.stop.store(true, Ordering::Relaxed);
        let _ = s.handle.join();
    }
}

#[no_mangle]
pub extern "C" fn orrery_spike_stream_running(pane: u64) -> bool {
    streams().lock().unwrap().get(&pane).map(|s| !s.handle.is_finished()).unwrap_or(false)
}

#[no_mangle]
pub extern "C" fn orrery_term_write(pane: u64, ptr: *const u8, len: usize) {
    let data = unsafe { std::slice::from_raw_parts(ptr, len) }.to_vec();
    std::thread::spawn(move || emit(pane, &data));
}

#[no_mangle]
pub extern "C" fn orrery_bench_c_push(pane: u64, n: u64, len: usize) {
    let mut buf = Vec::with_capacity(len);
    let mut seed = 1u64;
    fill_chunk(&mut buf, len, &mut seed);
    for _ in 0..n {
        emit(pane, &buf);
    }
}
