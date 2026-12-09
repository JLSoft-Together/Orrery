use std::sync::{Arc, Mutex};

use crate::gen::fill_chunk;

#[uniffi::export(with_foreign)]
pub trait ByteSink: Send + Sync {
    fn on_bytes(&self, pane: u64, data: Vec<u8>);
}

fn cached(len: usize) -> &'static Vec<u8> {
    static C: std::sync::OnceLock<Mutex<std::collections::HashMap<usize, &'static Vec<u8>>>> = std::sync::OnceLock::new();
    let m = C.get_or_init(|| Mutex::new(std::collections::HashMap::new()));
    let mut g = m.lock().unwrap();
    g.entry(len).or_insert_with(|| {
        let mut buf = Vec::with_capacity(len);
        let mut seed = 1u64;
        fill_chunk(&mut buf, len, &mut seed);
        Box::leak(Box::new(buf))
    })
}

#[uniffi::export]
pub fn bench_chunk(len: u64) -> Vec<u8> {
    cached(len as usize).clone()
}

#[uniffi::export]
pub fn bench_push(sink: Arc<dyn ByteSink>, pane: u64, n: u64, len: u64) {
    let mut buf = Vec::with_capacity(len as usize);
    let mut seed = 1u64;
    fill_chunk(&mut buf, len as usize, &mut seed);
    for _ in 0..n {
        sink.on_bytes(pane, buf.clone());
    }
}

#[uniffi::export]
pub fn bench_write(data: Vec<u8>) -> u64 {
    data.len() as u64
}
