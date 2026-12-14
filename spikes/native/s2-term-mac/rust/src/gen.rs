pub fn fill_chunk(buf: &mut Vec<u8>, len: usize, seed: &mut u64) {
    buf.clear();
    let mut line = 0u64;
    while buf.len() < len {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let c = 31 + (*seed >> 60) % 7;
        let w = 20 + (*seed >> 40) % 100;
        buf.extend_from_slice(format!("\x1b[{}m", c).as_bytes());
        for i in 0..w {
            buf.push(b'a' + ((i + line + (*seed >> 33)) % 26) as u8);
        }
        buf.extend_from_slice(b"\x1b[0m\r\n");
        line += 1;
    }
    buf.truncate(len);
}
